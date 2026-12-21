# GlassReader 0.2.1 使用指南

Windows x64 上的本地阅读器。Rust 负责文件读写、书架、PDF 渲染、OCR、系统集成和玻璃合成，WebView2 负责阅读排版与交互。书架初始提供两本 EPUB、一份扫描版 PDF 和一份 Markdown，便于试读。默认使用炭黑主题。

## 安装和卸载

- **安装版**　运行 `GlassReader-0.2.1-Setup-x64.exe`，选择当前用户可写的本地目录，例如 `D:\应用\GlassReader`。文件管理器集成默认勾选，桌面快捷方式可选。可以通过 Windows「设置 → 应用 → 已安装的应用」卸载，书架、阅读进度和设置仍会保留。
- **便携版**　完整解压到独立目录，保留 `reader_thumbnail.dll` 和 `reader_pdfium.dll`。从便携版迁移到安装版时，先退出旧版，在旧目录运行 `Unregister.cmd`，然后安装到新目录。
- **默认应用**　安装不会强制替换原来的默认阅读器。需要更改时请在「阅读设置」里选择「设置默认应用」。

## 打开文件

运行 `GlassReader.exe`。可通过文件选择、从文件管理器拖入窗口、命令行路径打开文档。一次拖入多个文件时，打开首个支持的文件，其余支持的文件加入书架。请以普通用户权限运行，Windows 会阻止从低权限窗口拖入管理员窗口。设置、书架记录、WebView2 配置及示例副本位于 `%LOCALAPPDATA%\GlassReader`。移除书架条目会清除该条目的进度与收藏，保留原文件。多个文档可从资源管理器分别打开到独立窗口。

## 快捷键与常用操作

| 操作 | 快捷键或入口 |
| --- | --- |
| 打开 | Ctrl+O |
| 搜索书架 | Ctrl+K |
| 切换页或章节 | ← / →、Page Up / Page Down、滚轮，输入页码或章节号后回车 |
| 缩放 | Ctrl+滚轮、Ctrl+加减号、Ctrl+0 复位 |
| 返回书架 | Ctrl+W 或 Esc |
| Markdown 保存 / 另存为 | Ctrl+S / Ctrl+Shift+S |
| 玻璃、明暗主题、动画 | 右上角设置 |
| EPUB 字体、字号、行高、字间距和 1–3 栏 | 工具栏「排版」 |
| PDF 文字识别 | 工具栏 OCR，选语言和页码，再点「识别本页」 |

## PDF 与离线文字识别

点击工具栏「连续」切换逐屏翻页与纵向连续滚动，可同时启用「双页」。连续模式按首页比例分配行高，不同比例的页面会保留空白。放大后可以横向滚动，也可以在阅读设置里单独开启「PDF 深色纸张」。

GlassReader 使用 Windows.Data.Pdf 双线程按需渲染，预读并缓存相邻页面。页面按位图显示，长边最多 4096 像素，不提供原生文字选择、编辑或批注。

用《旷野来信》试一下 Windows.Media.Ocr 离线识别。

1. 翻到第 2 页，打开「OCR」，选择「简体中文」和「第 2 页」。
2. 点击「识别本页」，对照原文校对错字，再点「复制文字」。换页前请先复制需要保留的内容。
3. 要试英文识别，翻到第 3 页，选择「English」和「第 3 页」。

## EPUB 排版

点击「排版」，选择系统字体，调整字号、行高、字间距和每屏栏数（1–3 栏）。

支持常见未加密、可重排的 EPUB 2/3，支持目录、章节内锚点和常见位图。列数随可用宽度收窄。为保证本地排版和阅读安全，会重建正文，不执行书内脚本，不保留出版方 CSS 和嵌入字体。不支持 DRM 和固定版式精确还原。每章内容、图像和压缩包设有安全上限。

## Markdown 与本地图片

支持 UTF-8 编码的 `.md` 和 `.markdown` 文件，单文件最大 16 MiB。双栏编辑会同步预览和滚动，关闭双栏可单独阅读。保存保留原有 UTF-8 BOM 与常见 CRLF，检查磁盘内容后在原目录用临时文件替换。关闭含未保存更改的文档时会询问。

预览支持文稿所在目录的相对路径、上级目录、Windows 绝对路径、file:///、图片数据和 HTML img。切换另存为路径后自动更新相对路径的基准目录。支持 PNG、JPEG、WebP、GIF、BMP 和 SVG。本地图片最大 24 MiB，位图最多 4800 万像素。请只打开可信文稿，本地图片可指向其他文件夹。网络 URL 和 UNC 路径不加载。

HTML 图片可以设置宽、高、百分比宽度和段落居中。也支持行内样式中的像素和百分比尺寸。只设宽度时会按原始比例显示，过大的图片受预览区宽度和窗口高度限制。其他行内样式和脚本会被过滤。

~~~markdown
<p align="center">
  <img src="assets/icon.png" alt="" width="84">
</p>

<img src="图片/山林.jpg" width="50%" alt="山林">

![封面](./图片/封面.png)
![插图](<../旅行照片/山林 01.jpg>)
![地图](D:/资料/地图.png)
![示意](file:///D:/资料/示意图.svg)
~~~

## Windows 集成

**设置默认应用**　可将完整目录放在任意盘符，选择好位置后打开右上角「阅读设置 → 设置默认应用」。GlassReader 会为当前用户声明 .pdf、.epub、.md、.markdown 支持并打开 Windows 默认应用设置。逐项选择 GlassReader 并确认。旧版系统若停留在列表页，请搜索 GlassReader。也可从文件右键「打开方式 → 选择其他应用」选择并设为始终使用。Windows 负责确认最终选择。

- 在要长期保留的目录里运行 `Register.cmd` 或在设置中打开「右键菜单与文件缩略图」。请保留同目录的 `reader_thumbnail.dll` 和 `reader_pdfium.dll`。注册只影响当前 Windows 账户，不修改默认打开程序。Windows 11 经典菜单项「用GlassReader打开」可在「显示更多选项」内找到。
- 资源管理器使用中图标或更大视图，并启用缩略图。PDF 用首页，EPUB 用内嵌位图封面，Markdown 用专门绘制的图标。没有可用封面、加密或超出限额时可能显示系统图标。PDF 封面使用 PDFium 直接按需读取首页，文件须小于 4 GiB，单次提取最多读取 256 MiB。EPUB 缩略图文件上限为 512 MiB。以上限制与主阅读器分开。
- 若仍显示旧图标，请在文件夹中按 F5，或退出并重新打开文件管理器。RustyFiles 会缓存缩略图处理程序的检测结果，安装后建议完全退出再启动一次。
- 注册前会在 `HKCU\Software\GlassReader\PreviousHandlers` 记录原处理程序。移动或删除程序前，在原目录运行 `Unregister.cmd` 或关闭集成，可还原仍由此副本接管的缩略图处理程序，并移除其应用声明。如果已经设为默认应用，请先在系统中选择其他阅读器。DLL 被占用时请退出账户后重试。删除程序文件不删除阅读数据。
- 命令行也可运行 `GlassReader.exe --register` 和 `GlassReader.exe --unregister`。运行其他目录中的版本时，设置开关显示该副本的注册状态。

## 环境和玻璃

推荐 Windows 11 x64、Microsoft Edge WebView2 Runtime、Microsoft Visual C++ 2015–2022 x64 运行库，以及支持 Direct3D 的显卡驱动。OCR 需要 Windows 语言可选功能中的简体中文和英语（美国）OCR 组件。没有对应语言包时仍可阅读。

使用 [RustyFiles rf-glass](https://github.com/gelenmedya/rustyfiles/tree/ef1bb6a6e28c8a36db47745cf823df3bd2cbafc5/crates/rf-glass)，固定到提交 `ef1bb6a6e28c8a36db47745cf823df3bd2cbafc5`。状态栏只显示阅读信息。磨砂、染色、折射和饱和度直连引擎，底色浓度控制前景覆盖。降低底色浓度会使桌面更明显。桌面捕获用于本地实时合成，应用不保存桌面画面。部分机器上引擎回退到 Affinity 模式会让窗口从截图和共享屏幕消失，可暂时关闭玻璃。引擎等待或失败时使用纯色底。

## 构建和测试

安装 Rust stable MSVC x64、Visual Studio C++ Build Tools 与 Windows SDK。构建时 Cargo 会拉取锁定的依赖，界面依赖和样书已经内嵌，无需 npm 或 Python 即可编译。建议在项目目录运行以下 PowerShell 命令。

```powershell
cargo build --release --workspace --locked
Copy-Item .\vendor\reader_pdfium.dll .\target\release\ -Force
cargo test --workspace --release --locked
cargo clippy --workspace --release --all-targets --locked -- -D warnings
python -X utf8 tools/pack.py
```

使用 Inno Setup 6.7 编译中文安装向导时，运行 `python -X utf8 tools/pack.py --iscc "C:\Program Files (x86)\Inno Setup 6\ISCC.exe"`，按实际路径替换编译器位置。

程序和 DLL 在 `target\release`。打包脚本使用 Python 标准库并逐文件校验两个 ZIP。Rust 链接器可能对两个 COM 导出给出 LNK4104 提示。要验证实际加载与 Shell 缩略图，在注册并装好 OCR 语言包后运行以下额外测试。

```powershell
$env:READER_THUMBNAIL_DLL = (Resolve-Path target/release/reader_thumbnail.dll).Path
$env:READER_THUMBNAIL_FIXTURE = (Resolve-Path books/旷野来信.pdf).Path
cargo test --release --workspace --locked -- --include-ignored --nocapture
```

执行 `cargo run --release --locked --features qa` 可在独立测试目录中运行真实窗口交互检查，输出 `.work\QA\qa.json` 与 WebView2 前景截图。截图不包含实时桌面玻璃。QA 版本会自动关闭，发布前需重新运行普通构建。

| 目录 | 内容 |
| --- | --- |
| src | 主窗口、系统集成、文件和书架管理 |
| engine | Windows PDF 渲染、OCR、测试 |
| epub-core | EPUB 解析、封面和安全正文 |
| installer、vendor | 中文安装向导、PDFium x64 运行库 |
| thumbnail | Windows COM 缩略图 DLL 及接口测试 |
| ui | 内嵌排版、交互、离线 Markdown 依赖 |
| assets、books | 矢量与多尺寸图标、背景和示例文件 |
| docs | 使用指南、界面展示图、壁纸与 GitHub 社交预览图 |
| tools | 打包、测试和可选素材生成脚本 |

图标和书封资源已包含在源码内。可选重绘脚本使用 Pillow、NumPy 和 resvg-py 以及 Windows 字体。Lucide 图标生成脚本使用 `.work/node_modules/lucide-static`。有关上游和本地复用代码请见 notices。

