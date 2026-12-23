//! A per-profile lock and local inbox route Explorer launches into the active window.
//! A Win32 auto-reset event avoids polling the disk while the reader is idle.
use anyhow::{Result, ensure};
use std::{
    fs::{self, File},
    io::Write,
    os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle},
    path::{Path, PathBuf},
};
use windows_sys::Win32::System::Threading::{
    CreateEventW, INFINITE, SetEvent, WaitForSingleObject,
};

pub struct Instance {
    _lock: File,
    event: OwnedHandle,
    inbox: PathBuf,
}
impl Instance {
    pub fn acquire(dir: &Path, files: &[PathBuf]) -> Result<Option<Self>> {
        let inbox = dir.join("requests");
        fs::create_dir_all(&inbox)?;
        use std::hash::{Hash, Hasher};
        let mut profile = std::hash::DefaultHasher::new();
        dir.hash(&mut profile);
        let name: Vec<u16> = format!(r"Local\GlassReader.Request.8380C7DB.{:x}", profile.finish())
            .encode_utf16()
            .chain([0])
            .collect();
        let raw = unsafe { CreateEventW(std::ptr::null(), 0, 0, name.as_ptr()) };
        ensure!(!raw.is_null(), "无法创建窗口通知");
        let event = unsafe { OwnedHandle::from_raw_handle(raw) };
        let lock = File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(dir.join("window.lock"))?;
        match lock.try_lock() {
            Ok(()) => Ok(Some(Self {
                _lock: lock,
                event,
                inbox,
            })),
            Err(std::fs::TryLockError::WouldBlock) => {
                let mut request = tempfile::NamedTempFile::new_in(&inbox)?;
                request.write_all(&serde_json::to_vec(files)?)?;
                let target = request.path().with_extension("json");
                drop(request.persist_noclobber(&target)?);
                ensure!(
                    unsafe { SetEvent(event.as_raw_handle()) } != 0,
                    "无法通知已有阅读窗口"
                );
                // A launch during the last window's teardown races the lock.
                // Wait for acceptance or take over once that process exits.
                let start = std::time::Instant::now();
                let mut last_signal = start;
                while target.try_exists()? {
                    match lock.try_lock() {
                        Ok(()) => {
                            let _ = fs::remove_file(&target);
                            return Ok(Some(Self {
                                _lock: lock,
                                event,
                                inbox,
                            }));
                        }
                        Err(std::fs::TryLockError::WouldBlock) => {}
                        Err(std::fs::TryLockError::Error(e)) => return Err(e.into()),
                    }
                    if last_signal.elapsed().as_secs() >= 1 {
                        // If a state write failed during close, the reader has
                        // returned to service and can now accept this launch.
                        unsafe {
                            SetEvent(event.as_raw_handle());
                        }
                        last_signal = std::time::Instant::now();
                    }
                    if start.elapsed().as_secs() >= 8 {
                        // A blocked WebView must not swallow the open request.
                        // Retract only requests that are still unclaimed.
                        if fs::remove_file(&target).is_ok() {
                            return Err(anyhow::anyhow!("原有窗口尚未响应，请稍后重试"));
                        }
                        break;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(30));
                }
                Ok(None)
            }
            Err(std::fs::TryLockError::Error(e)) => Err(e.into()),
        }
    }
    pub fn listen(self, notify: impl Fn(Vec<PathBuf>, PathBuf) -> bool) {
        loop {
            if let Ok(entries) = fs::read_dir(&self.inbox) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.extension().is_none_or(|e| e != "json")
                        || !entry.file_type().is_ok_and(|t| t.is_file())
                    {
                        continue;
                    }
                    let Ok(data) = fs::read(&path) else { continue };
                    let Ok(files) = serde_json::from_slice::<Vec<PathBuf>>(&data) else {
                        continue;
                    };
                    if !notify(files, path) {
                        return;
                    }
                }
            }
            if unsafe { WaitForSingleObject(self.event.as_raw_handle(), INFINITE) } != 0 {
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn relaunch_takes_lock_when_old_window_exits_before_delivery() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let old = Instance::acquire(dir.path(), &[])?.unwrap();
        std::thread::scope(|scope| -> Result<()> {
            let next = scope.spawn(|| Instance::acquire(dir.path(), &[]));
            let start = std::time::Instant::now();
            while old.inbox.read_dir()?.next().is_none() && start.elapsed().as_secs() < 2 {
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            drop(old);
            let replacement = next.join().unwrap()?.unwrap();
            assert!(replacement.inbox.read_dir()?.next().is_none());
            Ok(())
        })
    }
}
