<h1 align="center">
  <img src="assets/app.png" alt="" width="76"><br>
  GlassReader
</h1>

<p align="center">
  A lightweight, Rust-powered Windows app for reading PDFs and EPUB ebooks and editing Markdown. GlassReader pairs a modern interface with smooth animations and polished visuals, all in an installer of just about 7 MB.
</p>
<p align="center">
  One app, three ways to work with documents. Simple, fast, and lightweight.
</p>
<p align="center">
  <a href="#quick-start">Quick Start</a> ·
  <a href="#recreate-the-glass-effect">Glass Settings</a> ·
  <a href="#reading-and-editing">Interface Preview</a> ·
  <a href="docs/guide.zh-CN.md">User Guide (Chinese)</a> ·
  <a href="#build-from-source">Build from Source</a> ·
  <a href="./README.md">简体中文</a>
</p>

![GlassReader's dark glass bookshelf, with teal light showing through the sidebar and four sample documents below a lakeside illustration](docs/images/glass.webp)

## Quick Start

1. Run the Windows x64 installer, `GlassReader-Setup-x64.exe`, and choose a drive and installation folder. Leave File Explorer integration enabled to see document cover thumbnails. Alternatively, extract the entire portable archive before running the app. If you downloaded the source code, [build the app](#build-from-source) first.
2. Launch `GlassReader.exe`. Press <kbd>Ctrl</kbd> + <kbd>O</kbd> to open a file, or drag it into the window. If you drop multiple documents at once, the first opens immediately and the remaining supported files are added to your bookshelf.
3. Try the included ebook *The Ferry Crossing and the Lantern* (《渡口与灯》). Press <kbd>Esc</kbd> to return to the bookshelf. The next time you open the book, you can pick up where you left off.

**Windows 11 x64** is recommended. GlassReader requires the [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/) and the [Visual C++ x64 Redistributable](https://learn.microsoft.com/zh-cn/cpp/windows/latest-supported-vc-redist). To use OCR, install the **Optical character recognition** component for Simplified Chinese or English (United States) in Windows language settings.

## Recreate the Glass Effect

The default charcoal background is designed for long reading sessions. To let the desktop show through, open **Reading Settings → Appearance & Glass**, enable **Dark Mode** and **rf-glass**, then lower **Base Color Opacity from 82 to 24**. Move the window over an area where light and dark colors meet. You'll see background lines bend at the edges and soften inside the window.

![The same area of the bookshelf with the default charcoal background on the left, the banner settings in the center, and the five glass controls on the right](docs/images/comparison.webp)

| Look | Frosting | Tint | Saturation | Refraction | Base Color Opacity |
| :--- | ---: | ---: | ---: | ---: | ---: |
| Default charcoal (left) | 55 | 65 | 50 | 52 | 82 |
| Bookshelf banner (center) | 32 | 42 | 68 | 82 | 24 |

If background details make reading harder, increase **Frosting** first to soften their outlines. If the text still doesn't have enough contrast, increase **Base Color Opacity**. Use the sun or moon icon in the upper-right corner to switch between light and dark themes.

[Download the wallpaper](docs/images/wallpaper.jpg) · [View the glass rendering engine](https://github.com/gelenmedya/rustyfiles/tree/ef1bb6a6e28c8a36db47745cf823df3bd2cbafc5/crates/rf-glass)

> The showcase images combine the actual GlassReader 0.2.0 interface with a glass layer rendered offline by rf-glass over an original wallpaper. The effect varies with desktop content, display scaling, and graphics hardware. On some systems, the glass window may be hidden in screenshots or during screen sharing. If that happens, temporarily disable **rf-glass**.

## Reading and Editing

### EPUB · Pages that reflow as you resize the window

Use **Typography** to pick a system font and adjust the font size, line height, and letter spacing. On a wide window, read two pages side by side or switch to three columns. GlassReader automatically reduces the number of columns as the window narrows. It supports reflowable, DRM-free EPUB 2 and EPUB 3 books.

![Two-page view of The Ferry Crossing and the Lantern, with text in two columns and quotes and the next-chapter link highlighted in mint green](docs/images/epub.webp)

### PDF · Check OCR text against the scanned page

You can use **Two-Page View** and **Continuous Scrolling** together. GlassReader preloads nearby pages, and you can turn on **Dark Paper** independently. Open *Letters from the Wilderness* (《旷野来信》) and try Simplified Chinese OCR on page 2 and English OCR on page 3. OCR runs locally, one page at a time. Review and correct the results in the right-hand pane before copying them.

![Two-page view of the scanned PDF Letters from the Wilderness, with Chinese OCR results for page 2 in the right-hand pane](docs/images/pdf.webp)

### Markdown · Write on the left, preview on the right

Enable **Split View Editing** to scroll the Markdown source and preview in sync. An image reference such as `![Cover](./图片/封面.png)` loads relative to the document's folder. Windows absolute paths and `file:///` URLs are also supported. The preview supports local images with explicit dimensions, such as `<img src="assets/icon.png" width="84" alt="">`, but does not load remote images. Press <kbd>Ctrl</kbd> + <kbd>S</kbd> to save, or turn off split view to focus on reading.

![Reading Notes in the light theme, with Markdown source on the left and a live preview of headings, task lists, and tables on the right](docs/images/markdown.webp)

## Windows Integration

- **Context menu and thumbnails.** Choose a permanent location for the app, then make sure **Context Menu and File Thumbnails** is enabled in **Reading Settings**. File Explorer can display the first page of a PDF, an EPUB's embedded cover, and a dedicated icon for Markdown files. On Windows 11, **Open with GlassReader** may appear under **Show more options**.
- **Default apps.** Click **Set Default Apps**, then select GlassReader for `.pdf`, `.epub`, `.md`, and `.markdown` in Windows Settings.
- **Moving and uninstalling.** Your bookshelf and preferences are stored in `%LOCALAPPDATA%\GlassReader`. To remove the installed version, use **Installed apps** in Windows Settings. Before moving or deleting the portable version, unregister any enabled integrations while the app is still in its original location. See [Moving and unregistering integrations (Chinese)](docs/guide.zh-CN.md#windows-集成).

> Clear the existing File Explorer thumbnail cache so PDF and EPUB cover thumbnails can appear.

## Why I Build These Apps

Take image viewers, for example. I still haven't found one I'm completely happy with.

Open-source viewers often have incomplete support for newer image formats such as AVIF and JPEG XL, especially when it comes to HDR display. Some also fall short in interface design, interaction details, or animation smoothness, while packing in features I rarely need.

Some proprietary apps handle HDR well, but their closed ecosystems and pricing models don't work for me.

So I decided to rebuild a series of apps I use regularly from scratch in Rust. My approach is simple: keep the features that matter in everyday use, and spend more time on performance, interactions, visual design, and the small details.

I want these apps to be simple, smooth, and beautiful. Fewer unnecessary features, more attention to how the apps feel to use.

## 🎉 More Lightweight Apps Rebuilt in Rust

These projects are still being refined:

- [GlassClip](https://github.com/Evelynn226/GlassClip) — Clipboard utility
- [GlassZip](https://github.com/Evelynn226/GlassZip) — Archive extraction utility
- [GlassPulse](https://github.com/Evelynn226/GlassPulse) — Floating performance monitor
- [GlassNote](https://github.com/Evelynn226/GlassNote) — Text and code editor
- 🌟 [GlassImage](https://github.com/Evelynn226/GlassImage) — All-purpose image viewer

## Build from Source

On Windows x64, install the stable Rust MSVC toolchain, Visual Studio C++ Build Tools, and the Windows SDK. Run the following commands in PowerShell from the project root. The UI dependencies and sample books are included in the source tree, so you don't need to install Node.js.

```powershell
cargo build --release --workspace --locked
Copy-Item .\vendor\reader_pdfium.dll .\target\release\ -Force
cargo test --release --workspace --locked
.\target\release\GlassReader.exe
```

To package the app, run `python -X utf8 tools/pack.py` with Python 3. To also generate an installer, append `--iscc "path to ISCC.exe from Inno Setup 6.7"` to the command. Output files are written to `dist`. For more test commands, see [Build and Test (Chinese)](docs/guide.zh-CN.md#构建和测试).

## Components and Acknowledgments

[rf-glass](https://github.com/gelenmedya/rustyfiles/tree/ef1bb6a6e28c8a36db47745cf823df3bd2cbafc5/crates/rf-glass), from RustyFiles, handles desktop glass compositing. GlassReader uses Tao, Wry, and WebView2 for its window and document layout, and Windows.Data.Pdf and Windows.Media.Ocr for PDF rendering and OCR. PDF covers are loaded on demand through [PDFium](notices/pdfium.txt).

Thanks to Folio, GlassNote, Lucide, Marked, and DOMPurify. See [Component Credits](notices/credits.txt) and [Third-Party Licenses](notices/) for details.