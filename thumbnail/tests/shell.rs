//! Integration test against the registered Windows Shell. Run after --register.
use windows::{
    core::HSTRING,
    Win32::{
        Foundation::SIZE,
        Graphics::Gdi::{DeleteObject, GetObjectW, BITMAP},
        System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED},
        UI::Shell::{IShellItemImageFactory, SHCreateItemFromParsingName, SIIGBF_THUMBNAILONLY},
    },
};
#[test]
#[ignore = "requires local GlassReader integration"]
fn registered_covers() {
    unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok().unwrap() }
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    let mut failures = 0;
    for name in ["渡口与灯.epub", "旷野来信.pdf", "阅读札记.md"] {
        let copy = dir
            .join(".work")
            .join(format!("{}-{}", std::process::id(), name));
        std::fs::create_dir_all(copy.parent().unwrap()).unwrap();
        std::fs::copy(dir.join("books").join(name), &copy).unwrap();
        unsafe {
            let item: IShellItemImageFactory =
                SHCreateItemFromParsingName(&HSTRING::from(copy.as_os_str()), None).unwrap();
            match item.GetImage(SIZE { cx: 256, cy: 256 }, SIIGBF_THUMBNAILONLY) {
                Ok(bitmap) => {
                    let mut meta = BITMAP::default();
                    GetObjectW(
                        bitmap.into(),
                        std::mem::size_of::<BITMAP>() as i32,
                        Some(std::ptr::addr_of_mut!(meta).cast()),
                    );
                    println!("{name} {}x{}", meta.bmWidth, meta.bmHeight);
                    assert!(meta.bmWidth > 100 && meta.bmHeight > 100);
                    let _ = DeleteObject(bitmap.into());
                }
                Err(e) => {
                    eprintln!("{name}: {e}");
                    failures += 1;
                }
            }
        }
        std::fs::remove_file(copy).unwrap();
    }
    unsafe { CoUninitialize() }
    assert_eq!(failures, 0);
}

#[test]
#[ignore = "run after registering the current build"]
fn selectable_in_open_with() {
    use windows::Win32::{
        System::Com::CoTaskMemFree,
        UI::Shell::{SHAssocEnumHandlers, ASSOC_FILTER_NONE},
    };
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok().unwrap();
        for ext in [".pdf", ".epub", ".md", ".markdown"] {
            let items = SHAssocEnumHandlers(&HSTRING::from(ext), ASSOC_FILTER_NONE).unwrap();
            let mut found = false;
            loop {
                let mut slot = [None];
                let mut count = 0;
                items.Next(&mut slot, Some(&mut count)).unwrap();
                if count == 0 {
                    break;
                }
                let app = slot[0].take().unwrap();
                if let Ok(ptr) = app.GetName() {
                    let name = ptr.to_string().unwrap_or_default();
                    CoTaskMemFree(Some(ptr.0.cast()));
                    if name.to_lowercase().contains("glassreader") {
                        println!("{ext} {name}");
                        found = true;
                        break;
                    }
                }
            }
            assert!(
                found,
                "GlassReader missing from Windows Shell handlers for {ext}"
            );
        }
        CoUninitialize()
    }
}
