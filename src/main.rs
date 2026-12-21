#![windows_subsystem = "windows"]
mod associations;
#[cfg(feature = "qa")]
mod capture;
mod glass;
mod library;
mod resources;
mod shell;
use anyhow::{Context, Result};
use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use std::{env, fs, sync::mpsc, thread};
use tao::{
    dpi::LogicalSize,
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder},
    platform::windows::{IconExtWindows, WindowBuilderExtWindows, WindowExtWindows},
    window::{Icon, ResizeDirection, WindowBuilder},
};
use wry::{DragDropEvent, NewWindowResponse, WebContext, WebViewBuilder, WebViewBuilderExtWindows};
enum Msg {
    Call(Value),
    Send(Value),
}
fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v[key].as_str().unwrap_or("")
}
fn reply(v: &Value, r: Result<Value>) -> Value {
    match r {
        Ok(data) => json!({"id":v["id"],"data":data}),
        Err(e) => json!({"id":v["id"],"error":format!("{e:#}")}),
    }
}
fn main() {
    if let Err(e) = run() {
        rfd::MessageDialog::new()
            .set_title("GlassReader")
            .set_level(rfd::MessageLevel::Error)
            .set_description(format!("{e:#}"))
            .show();
        std::process::exit(1)
    }
}
fn run() -> Result<()> {
    let arg = env::args_os().nth(1).unwrap_or_default();
    if arg == "--register" || arg == "--unregister" {
        return shell::set(arg == "--register");
    }
    #[cfg(not(feature = "qa"))]
    let dir = std::path::PathBuf::from(env::var_os("LOCALAPPDATA").context("找不到本地目录")?)
        .join("GlassReader");
    #[cfg(feature = "qa")]
    let report = env::current_dir()
        .context("测试目录")?
        .join(".work")
        .join("QA");
    #[cfg(feature = "qa")]
    let dir = report.join(format!("run-{}", std::process::id()));

    fs::create_dir_all(&dir)?;
    let initial = json!({"prefs":library::read(&dir.join("preferences.json")),"shelf":library::read(&dir.join("shelf.json")),
        "samples":library::samples(&dir)?,"file":if cfg!(feature="qa")||arg.is_empty(){None}else{Some(std::path::absolute(arg)?)},
        "shell":shell::active()});
    #[cfg(feature = "qa")]
    {
        fs::write(
            dir.join("示例/测试 图.png"),
            include_bytes!("../assets/app.png"),
        )?;
        fs::write(dir.join("other.png"), include_bytes!("../assets/md.png"))?;
    }
    let events = EventLoopBuilder::<Msg>::with_user_event().build();
    let win = WindowBuilder::new()
        .with_visible(false)
        .with_title("GlassReader")
        .with_decorations(false)
        .with_transparent(true)
        .with_no_redirection_bitmap(true)
        .with_drag_and_drop(true)
        .with_window_icon(Icon::from_resource(1, None).ok())
        .with_inner_size(LogicalSize::new(1160., 764.))
        .with_min_inner_size(LogicalSize::new(780., 540.))
        .build(&events)?;
    if let Some(m) = win.current_monitor() {
        let sz = m.size();
        let pos = m.position();
        let sc = m.scale_factor();
        let w = (sz.width as f64 / sc - 36.).clamp(780., 1160.);
        let h = (sz.height as f64 / sc - 94.).clamp(540., 764.);
        win.set_inner_size(LogicalSize::new(w, h));
        win.set_outer_position(tao::dpi::PhysicalPosition::new(
            pos.x + (sz.width as i32 - (w * sc) as i32) / 2,
            pos.y + ((sz.height as i32 - (h * sc) as i32) / 2 - 18).max(0),
        ));
    }
    let ipc = events.create_proxy();
    let dropper = ipc.clone();
    let mut ctx = WebContext::new(Some(dir.join("WebView2")));
    let html = include_str!("../ui/index.html")
        .replace("/*css*/", include_str!("../ui/style.css"))
        .replace(
            "LAKE_IMAGE",
            &STANDARD.encode(include_bytes!("../assets/lake.jpg")),
        )
        .replace("<!--logo-->", include_str!("../assets/app.svg"))
        .replace("<!--md-->", include_str!("../assets/md.svg"))
        .replace("/*icons*/", include_str!("../ui/icons.js"))
        .replace(
            "/*vendor*/",
            concat!(
                include_str!("../ui/marked.js"),
                "\n",
                include_str!("../ui/purify.js"),
                "\n"
            ),
        )
        .replace("/*app*/", include_str!("../ui/app.js"));
    let first = std::cell::Cell::new(true);
    let resources = resources::Resources::default();
    let web = WebViewBuilder::new_with_web_context(&mut ctx)
        .with_transparent(true)
        .with_navigation_handler(move |url| {
            url == "about:blank" || (url.starts_with("data:text/html") && first.replace(false))
        })
        .with_new_window_req_handler(|_, _| NewWindowResponse::Deny)
        .with_asynchronous_custom_protocol("grasset".into(), resources.handler())
        .with_html(html)
        .with_hotkeys_zoom(false)
        .with_browser_accelerator_keys(false)
        .with_general_autofill_enabled(false)
        .with_drag_drop_handler(move |e| {
            let v = match e {
                DragDropEvent::Enter { .. } => json!({"event":"drag"}),
                DragDropEvent::Leave => json!({"event":"leave"}),
                DragDropEvent::Drop { paths, .. } => json!({"event":"drop","paths":paths}),
                _ => return true,
            };
            let _ = dropper.send_event(Msg::Send(v));
            true
        })
        .with_ipc_handler(move |r| {
            if let Ok(v) = serde_json::from_str(r.body()) {
                let _ = ipc.send_event(Msg::Call(v));
            }
        })
        .build(&win)?;
    let (tx, rx) = mpsc::channel::<Value>();
    let proxy = events.create_proxy();
    let folder = dir.clone();
    thread::spawn(move || {
        let _apt = paper::Apartment::enter();
        let mut lib = library::Library::new(resources);
        for v in rx {
            let result = lib.work(&folder, &v);
            if proxy.send_event(Msg::Send(reply(&v, result))).is_err() {
                break;
            }
        }
    });
    // UI state must not wait for thumbnails, OCR or page decoding on close.
    let (state_tx, state_rx) = mpsc::channel::<Value>();
    let storage = events.create_proxy();
    thread::spawn(move || {
        let mut state = library::Library::default();
        for v in state_rx {
            let result = state.work(&dir, &v);
            if storage.send_event(Msg::Send(reply(&v, result))).is_err() {
                break;
            }
        }
    });
    let hwnd = win.hwnd();
    let mut closing = false;
    events.run(move |event, _, flow| {
        *flow = ControlFlow::Wait;
        let _keep = &ctx;
        let send = |v: Value| {
            let _ = web.evaluate_script(&format!("window.receive?.({v})"));
        };
        let mut v = match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                send(json!({"event":"close"}));
                return;
            }
            Event::WindowEvent {
                event: WindowEvent::DroppedFile(path),
                ..
            } => {
                send(json!({"event":"drop","paths":[path]}));
                return;
            }
            Event::WindowEvent {
                event: WindowEvent::HoveredFile(_),
                ..
            } => {
                send(json!({"event":"drag"}));
                return;
            }
            Event::WindowEvent {
                event: WindowEvent::HoveredFileCancelled,
                ..
            } => {
                send(json!({"event":"leave"}));
                return;
            }
            Event::UserEvent(Msg::Send(r)) => {
                send(r);
                return;
            }
            Event::UserEvent(Msg::Call(v)) => v,
            _ => return,
        };
        let data = match s(&v, "op") {
            "init" => {
                win.set_visible(true);
                #[cfg(feature = "qa")]
                let _ = web.evaluate_script(include_str!("../tools/qa.js"));
                initial.clone()
            }
            "min" => {
                win.set_minimized(true);
                return;
            }
            "max" => {
                win.set_maximized(!win.is_maximized());
                return;
            }
            "drag" => {
                let _ = win.drag_window();
                return;
            }
            "resize" => {
                use ResizeDirection::*;
                let d = match s(&v, "dir") {
                    "n" => North,
                    "s" => South,
                    "e" => East,
                    "w" => West,
                    "ne" => NorthEast,
                    "nw" => NorthWest,
                    "sw" => SouthWest,
                    _ => SouthEast,
                };
                if !win.is_maximized() {
                    let _ = win.drag_resize_window(d);
                }
                return;
            }
            "preferences" | "shelf" => {
                let _ = state_tx.send(v);
                return;
            }
            "defaults" => {
                send(reply(&v, associations::choose().map(|_| Value::Null)));
                return;
            }
            "hide" => {
                closing = true;
                #[cfg(feature = "qa")]
                let hide_time = std::time::Instant::now();
                win.set_visible(false);
                #[cfg(feature = "qa")]
                {
                    let visible = unsafe {
                        windows_sys::Win32::UI::WindowsAndMessaging::IsWindowVisible(hwnd as _)
                    } != 0;
                    let _ = fs::write(
                        report.join("close.json"),
                        json!({"visible":visible,"hideMicros":hide_time.elapsed().as_micros()})
                            .to_string(),
                    );
                }
                rf_glass::detach(hwnd);
                return;
            }
            "restore" => {
                closing = false;
                win.set_visible(true);
                glass::look(hwnd, &v);
                return;
            }
            "quit" => {
                if !closing {
                    win.set_visible(false);
                    rf_glass::detach(hwnd);
                }
                *flow = ControlFlow::Exit;
                return;
            }
            "look" => {
                glass::look(hwnd, &v);
                glass::status(hwnd)
            }
            "status" => {
                let mut st = glass::status(hwnd);
                st["visible"] = json!(win.is_visible());
                st["min"] = json!(win.is_minimized());
                st["focus"] = json!(win.is_focused());
                st
            }
            "fonts" => json!(glass::fonts()),
            "shell" => {
                send(reply(
                    &v,
                    shell::set(v["on"] == true).map(|_| json!(shell::active())),
                ));
                return;
            }
            "pick" => json!(
                rfd::FileDialog::new()
                    .set_parent(&win)
                    .add_filter("阅读文件", &["pdf", "epub", "md", "markdown"])
                    .pick_file()
            ),
            "save" => {
                if v["as"] == true {
                    let Some(dest) = rfd::FileDialog::new()
                        .set_parent(&win)
                        .set_file_name(s(&v, "name"))
                        .add_filter("Markdown", &["md", "markdown"])
                        .save_file()
                    else {
                        send(reply(&v, Ok(Value::Null)));
                        return;
                    };
                    v["path"] = json!(dest)
                } else {
                    v["path"] = Value::Null
                }
                let _ = tx.send(v);
                return;
            }
            "title" => {
                win.set_title(s(&v, "text"));
                return;
            }
            #[cfg(feature = "qa")]
            "shot" => {
                let _ = capture::snapshot(&web, &report, s(&v, "name"));
                return;
            }
            #[cfg(feature = "qa")]
            "report" => {
                let _ = fs::write(report.join("qa.json"), v["data"].to_string());
                return;
            }
            _ => {
                let _ = tx.send(v);
                return;
            }
        };
        send(reply(&v, Ok(data)))
    })
}
