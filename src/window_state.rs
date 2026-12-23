//! Keep the normal window dimensions in logical pixels, even while maximized.
use serde_json::{Value, json};
use tao::{
    dpi::{LogicalSize, PhysicalPosition},
    platform::windows::WindowExtWindows,
    window::Window,
};
use windows_sys::Win32::{
    Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow},
    UI::{HiDpi::GetDpiForWindow, WindowsAndMessaging::*},
};

pub const MIN: LogicalSize<f64> = LogicalSize::new(780., 540.);

pub fn capture(hwnd: isize) -> Value {
    let mut p = WINDOWPLACEMENT {
        length: size_of::<WINDOWPLACEMENT>() as u32,
        ..Default::default()
    };
    // The WebView's close IPC runs on the UI thread before teardown.
    let dpi = unsafe { GetDpiForWindow(hwnd as _) };
    if dpi == 0 || unsafe { GetWindowPlacement(hwnd as _, &mut p) } == 0 {
        return Value::Null;
    }
    snapshot(&p, dpi)
}

fn snapshot(p: &WINDOWPLACEMENT, dpi: u32) -> Value {
    let r = p.rcNormalPosition;
    if r.right <= r.left || r.bottom <= r.top {
        return Value::Null;
    }
    let maximized = p.showCmd == SW_SHOWMAXIMIZED as u32
        || (p.showCmd == SW_SHOWMINIMIZED as u32 && p.flags & WPF_RESTORETOMAXIMIZED != 0);
    let scale = dpi as f64 / 96.;
    json!({
        "width": (r.right - r.left) as f64 / scale,
        "height": (r.bottom - r.top) as f64 / scale,
        "maximized": maximized
    })
}

fn dimensions(v: &Value, w: f64, h: f64) -> Option<(LogicalSize<f64>, bool)> {
    let x = v["width"].as_f64()?;
    let y = v["height"].as_f64()?;
    if x <= 0. || y <= 0. {
        return None;
    }
    let size = LogicalSize::new(
        x.clamp(MIN.width, w.max(MIN.width)),
        y.clamp(MIN.height, h.max(MIN.height)),
    );
    Some((size, v["maximized"] == true))
}

pub fn place(win: &Window, saved: Option<&Value>) -> bool {
    let mut monitor = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    let handle = unsafe { MonitorFromWindow(win.hwnd() as _, MONITOR_DEFAULTTONEAREST) };
    if unsafe { GetMonitorInfoW(handle, &mut monitor) } == 0 {
        return false;
    }
    let work = monitor.rcWork;
    let (w, h) = (work.right - work.left, work.bottom - work.top);
    let scale = win.scale_factor();
    let (width, height) = (w as f64 / scale, h as f64 / scale);
    let mut maximized = false;
    if let Some((size, max)) = saved.and_then(|v| dimensions(v, width, height)) {
        // rcNormalPosition already includes the invisible resize border.
        // Passing this to set_inner_size would grow the window on every launch.
        let px = size.to_physical::<i32>(scale);
        unsafe {
            SetWindowPos(
                win.hwnd() as _,
                std::ptr::null_mut(),
                0,
                0,
                px.width,
                px.height,
                SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOZORDER,
            );
        }
        maximized = max;
    } else {
        win.set_inner_size(LogicalSize::new(
            (width - 36.).clamp(MIN.width, 1160.),
            (height - 54.).clamp(MIN.height, 764.),
        ));
    }
    let outer = win.outer_size();
    win.set_outer_position(PhysicalPosition::new(
        work.left + (w - outer.width as i32).max(0) / 2,
        work.top + (h - outer.height as i32).max(0) / 2,
    ));
    maximized
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normal_bounds_survive_maximize_minimize_and_dpi_change() {
        let mut p = WINDOWPLACEMENT {
            showCmd: SW_SHOWMAXIMIZED as u32,
            ..Default::default()
        };
        p.rcNormalPosition.left = -1600;
        p.rcNormalPosition.right = -100;
        p.rcNormalPosition.bottom = 900;
        let saved = snapshot(&p, 144);
        assert_eq!(
            dimensions(&saved, 1920., 1080.),
            Some((LogicalSize::new(1000., 600.), true))
        );
        p.showCmd = SW_SHOWMINIMIZED as u32;
        p.flags = WPF_RESTORETOMAXIMIZED;
        assert_eq!(snapshot(&p, 144), saved);
        p.flags = 0;
        assert_eq!(snapshot(&p, 144)["maximized"], false);
    }

    #[test]
    fn invalid_or_oversized_state_fits_the_current_work_area() {
        let invalid = json!({"width":-5,"height":200,"maximized":true});
        assert!(dimensions(&invalid, 1920., 1080.).is_none());
        let huge = json!({"width":3000,"height":2000});
        assert_eq!(
            dimensions(&huge, 1280., 720.),
            Some((LogicalSize::new(1280., 720.), false))
        );
    }
}
