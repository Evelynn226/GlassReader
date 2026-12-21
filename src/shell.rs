use anyhow::{Result, ensure};
use std::{env, io::ErrorKind};
use windows_sys::Win32::UI::Shell::*;
use winreg::{RegKey, enums::HKEY_CURRENT_USER};
const BOOK: &str = "{B2E3AB61-9378-41D4-9223-864B39FE2719}";
const MD: &str = "{189AC473-50E9-4EC8-9E58-3C06AF2523FC}";
const THUMB: &str = "{e357fccd-a995-4576-b01f-234630154e96}";
pub(crate) const TYPES: [&str; 4] = [".pdf", ".epub", ".md", ".markdown"];
fn menu(ext: &str) -> String {
    format!(r"Software\Classes\SystemFileAssociations\{ext}\shell\GlassReader")
}
fn thumb(ext: &str) -> String {
    format!(r"Software\Classes\{ext}\ShellEx\{THUMB}")
}
fn class(id: &str) -> String {
    format!(r"Software\Classes\CLSID\{id}")
}
pub(crate) fn get(root: &RegKey, path: &str) -> Option<String> {
    root.open_subkey(path).ok()?.get_value("").ok()
}
pub(crate) fn remove(root: &RegKey, path: &str) -> Result<()> {
    if let Err(e) = root.delete_subkey_all(path)
        && e.kind() != ErrorKind::NotFound
    {
        return Err(e.into());
    }
    Ok(())
}
pub(crate) fn cmd() -> Result<String> {
    Ok(format!("\"{}\" \"%1\"", env::current_exe()?.display()))
}
pub fn active() -> bool {
    let root = RegKey::predef(HKEY_CURRENT_USER);
    TYPES.iter().all(|ext| {
        get(&root, &(menu(ext) + r"\command")) == cmd().ok()
            && get(&root, &thumb(ext)).is_some_and(|id| id == MD || id == BOOK)
    })
}
pub fn set(on: bool) -> Result<()> {
    let root = RegKey::predef(HKEY_CURRENT_USER);
    let exe = env::current_exe()?;
    let dll = exe.with_file_name("reader_thumbnail.dll");
    let backup = root
        .create_subkey(r"Software\GlassReader\PreviousHandlers")?
        .0;
    if on {
        ensure!(
            dll.is_file(),
            "请将 reader_thumbnail.dll 与程序放在同一目录"
        );
        for id in [BOOK, MD] {
            let k = root
                .create_subkey(format!(r"{}\InprocServer32", class(id)))?
                .0;
            k.set_value("", &dll.to_string_lossy().as_ref())?;
            k.set_value("ThreadingModel", &"Apartment")?;
        }
    }
    for ext in TYPES {
        let id = if matches!(ext, ".md" | ".markdown") {
            MD
        } else {
            BOOK
        };
        let path = thumb(ext);
        let old = get(&root, &path);
        if on {
            let k = root.create_subkey(menu(ext))?.0;
            k.set_value("", &"用GlassReader打开")?;
            k.set_value("Icon", &format!("\"{}\",0", exe.display()))?;
            k.set_value("MultiSelectModel", &"Document")?;
            k.create_subkey("command")?.0.set_value("", &cmd()?)?;
            if old.as_deref() != Some(id) {
                backup.set_value(ext, &old.unwrap_or_default())?;
                root.create_subkey(path)?.0.set_value("", &id)?;
            }
        } else {
            if get(&root, &(menu(ext) + r"\command")) == Some(cmd()?) {
                remove(&root, &menu(ext))?;
            }
            if old.as_deref() == Some(id)
                && get(&root, &(class(id) + r"\InprocServer32")).as_deref()
                    == Some(dll.to_string_lossy().as_ref())
            {
                let old: String = backup.get_value(ext).unwrap_or_default();
                let k = root.create_subkey(&path)?.0;
                if old.is_empty() {
                    k.delete_value("")?;
                    drop(k);
                    let _ = root.delete_subkey(&path);
                } else {
                    k.set_value("", &old)?;
                }
                let _ = backup.delete_value(ext);
            }
        }
    }
    if !on {
        for id in [BOOK, MD] {
            if get(&root, &(class(id) + r"\InprocServer32")).as_deref()
                != Some(dll.to_string_lossy().as_ref())
            {
                continue;
            }
            remove(&root, &class(id))?;
        }
    }
    crate::associations::update(&root, on)?;
    notify();
    Ok(())
}
pub(crate) fn notify() {
    unsafe {
        SHChangeNotify(
            SHCNE_ASSOCCHANGED as i32,
            SHCNF_IDLIST,
            std::ptr::null(),
            std::ptr::null(),
        )
    }
}
