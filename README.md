<h1 align="center">
  <img src="assets/app.png" alt="" width="76"><br>
  GlassReader
</h1>

<p align="center">
  一款基于 Rust 打造的 Windows 轻量级三合一阅读器，将 PDF 阅读、EPUB 电子书阅读与 Markdown 编辑整合于一体。采用现代化 UI 设计，拥有流畅细腻的动画与精致的视觉效果 ，安装包仅约 7 MB，小巧轻盈，却不妥协于体验。
</p>
<p align="center">
  一个软件，三种体验。简洁、高效、轻盈<br>
</p>
<p align="center">
  <a href="./README.en.md">English</a> ·
  <a href="#快速开始">快速开始</a> ·
  <a href="#调出封面里的玻璃效果">玻璃设置</a> ·
  <a href="#阅读与编辑">界面预览</a> ·
  <a href="docs/guide.zh-CN.md">使用指南</a> ·
  <a href="#从源码构建">从源码构建</a>
</p>

![GlassReader 的深色玻璃书架，青色光线透过侧栏，四本示例文档排列在湖面插画下方](docs/images/glass.webp)

### 📚 文本、代码类编辑需求的朋友请使用这款产品！ [GlassNote](https://github.com/Evelynn226/GlassNote) 

> 喜欢Glass项目的朋友，恳请帮忙右上角点个Star，感谢🙏

## 调出封面里的玻璃效果

默认的炭黑底色适合长时间阅读。想让桌面透出来，打开 **阅读设置 → 外观与玻璃**，勾选「深色模式」和「rf-glass」，先把 **底色浓度从 82 降到 24**。把窗口移到有明暗交界的地方，就能看见背景线条在边缘弯折，在窗口内变得柔和。

![同一位置的书架局部对照，左为默认炭黑，中为主图效果，右为实际的五项玻璃调节控件](docs/images/comparison.webp)

| 效果 | 磨砂 | 染色 | 饱和度 | 折射 | 底色浓度 |
| :--- | ---: | ---: | ---: | ---: | ---: |
| 默认炭黑（左） | 55 | 65 | 50 | 52 | 82 |
| 书架主图（中） | 32 | 42 | 68 | 82 | 24 |

背景细节干扰阅读时，可以先提高磨砂，让轮廓变柔和。若文字对比度仍然偏低，再提高底色浓度。右上角的太阳或月亮图标可以切换明暗主题。

[下载同款壁纸](docs/images/wallpaper.jpg) · [查看玻璃引擎](https://github.com/gelenmedya/rustyfiles/tree/ef1bb6a6e28c8a36db47745cf823df3bd2cbafc5/crates/rf-glass)

> 展示图由 GlassReader 0.2.0 的真实界面前景与 rf-glass 在原创壁纸上离线渲染的玻璃层合成。实际效果随桌面内容、缩放和显卡环境变化。部分系统在共享屏幕或截图时会隐藏玻璃窗口，可临时关闭「rf-glass」。

## 阅读与编辑

### EPUB · 随窗口重排的书页

在「排版」里选择系统字体，调整字号、行高和字间距。宽屏可以并排读两页，或切到三栏。窗口收窄时，栏数会自动减少。支持可重排、无 DRM 的 EPUB 2 和 EPUB 3。

![《渡口与灯》双页阅读，正文分为左右两栏，引用与下一章链接以薄荷绿标出](docs/images/epub.webp)

### PDF · 对照原页校对扫描文字

「双页」和「连续」可以同时开启。阅读器会预读相邻页面，也可以单独开启深色纸张。打开《旷野来信》，在第 2 页试简体中文 OCR，在第 3 页试英文 OCR。识别在本机逐页完成，复制前可以直接在右侧校对。

![扫描版 PDF《旷野来信》的双页视图，右侧显示第二页中文 OCR 结果](docs/images/pdf.webp)

### Markdown · 左边写，右边看

打开「双栏编辑」，源码和预览会同步滚动。文稿里的 `![封面](./图片/封面.png)` 会从文稿所在目录加载，也支持 Windows 绝对路径和 `file:///`。预览支持 `<img src="assets/icon.png" width="84" alt="">` 等带尺寸的本地图片，不会加载网络图片。按 <kbd>Ctrl</kbd> + <kbd>S</kbd> 保存，关闭双栏即可专心阅读。

![浅色主题下的《阅读札记》，左侧是 Markdown 源码，右侧实时显示标题、任务列表和表格](docs/images/markdown.webp)

## Windows 集成

- **右键菜单和缩略图**　选好长期存放程序的目录，在「阅读设置」中确认已开启「右键菜单与文件缩略图」。资源管理器可显示 PDF 首页、EPUB 内嵌封面和 Markdown 专用图标。Windows 11 的「用GlassReader打开」可能位于「显示更多选项」。
- **默认应用**　点击「设置默认应用」，在 Windows 设置中分别确认 `.pdf`、`.epub`、`.md` 和 `.markdown` 的打开方式。
- **迁移与卸载**　书架和偏好保存在 `%LOCALAPPDATA%\GlassReader`。安装版请通过 Windows「已安装的应用」卸载。移动或删除便携版前，请在原目录注销已启用的集成。详见[迁移与注销步骤](docs/guide.zh-CN.md#windows-集成)。
> 资源管理器PDF、EPUB封面显示，需清除原始缩略图缓存数据。

## 项目初衷

>以图片查看器为例，市面上始终没有一款真正让我满意的软件。
开源软件往往对 AVIF、JXL 等新一代图像格式的支持不够完善，尤其缺乏对 HDR 显示特性的完整支持。同时，部分软件在界面设计、交互细节和动画流畅度上也不尽如人意，还堆砌了许多日常高频使用中并不需要的功能。
另一方面，一些闭源商业软件虽然具备不错的 HDR 显示能力，却让我难以接受其封闭的生态和收费模式。
因此，我决定尝试使用 Rust，从零开始重新打造一系列自己高频使用的软件。
我的理念很简单：不追求大而全，不盲目堆砌功能，只保留真正高频、实用的核心需求。 把更多精力放在性能、交互、视觉设计和细节打磨上。
我希望做出来的软件足够简洁、足够流畅、足够美观。
少一些不必要的功能，多一些恰到好处的体验。

## 🎉同类轻量级Rust重写软件（完善中）
- 🌟 [GlassImage](https://github.com/Evelynn226/GlassImage) 全能图片查看器
- 🌟 [GlassReader](https://github.com/Evelynn226/GlassReader) PDF、MD、EPUB三合一阅读器
- 🌟 [GlassPlayer](https://github.com/Evelynn226/GlassPlayer) 现代视频播放器
- [GlassClip](https://github.com/Evelynn226/GlassClip) 剪贴板 
- [GlassZip](https://github.com/Evelynn226/GlassZip) 解压缩软件 
- [GlassPulse](https://github.com/Evelynn226/GlassPulse) 性能监控浮窗
- [GlassNote](https://github.com/Evelynn226/GlassNote) 文本代码编辑器
  
## 😊Glass系列产品小Q&A
<details>
<summary>📌为什么要做Glass？</summary>

> 作为一个注重视觉设计的人，我过去常年使用 Mac 系统。随着 AI 技术的发展，我逐渐转向了 Windows 平台。但习惯了苹果简洁、优雅的设计美学后，总觉得 Windows 上很难找到一款真正符合自己审美的软件。
于是，我决定亲自动手，打造一款自己喜欢的软件。
特别感谢 [Rustyfiles](https://github.com/gelenmedya/rustyfiles)，为本项目提供了宝贵的开发灵感。

</details>

<details>
<summary>📌会不会做全平台？</summary>

> 项目最初只是为了满足自己的使用需求，因此暂时不会投入额外精力进行跨平台适配或兼容性测试。
目前，所有项目均基于我自己的使用环境进行开发和测试：Windows 11 最新版本、NVIDIA 40系显卡，以及 4K 160Hz HDR 显示器。

</details>

<details>
<summary>📌用什么工具写的？</summary>

> 设计方面，所有产品均由我绘制原型图；开发方面，则采用 O&A 两家顶尖商业大模型协同完成编写，结合各自的优势进行开发与优化。

</details>

<details>
<summary>📌后续计划？</summary>

> 目前，我的个人电脑已经全面换装 Glass 系列产品。现有产品在后续修复一些小 Bug 后，便会进入相对稳定的维护阶段。除非有特别值得加入的新功能，否则不会再进行大规模更新。如果有好的功能建议，欢迎通过 Issues 提出。当然，这并不意味着 Glass 系列就此停下脚步，未来也有可能推出全新的 Glass 系列产品。

</details>

## 从源码构建

在 Windows x64 上安装 Rust stable（MSVC）、Visual Studio C++ Build Tools 和 Windows SDK。在项目根目录用 PowerShell 运行以下命令。界面依赖和样书已随源码提供，无需安装 Node.js。

```powershell
cargo build --release --workspace --locked
Copy-Item .\vendor\reader_pdfium.dll .\target\release\ -Force
cargo test --release --workspace --locked
.\target\release\GlassReader.exe
```

需要打包时，使用 Python 3 运行 `python -X utf8 tools/pack.py`。需要额外生成安装包时，在命令后附加 `--iscc "Inno Setup 6.7 的 ISCC.exe 路径"`。输出位于 `dist`。更多测试命令见[构建和测试](docs/guide.zh-CN.md#构建和测试)。

## 组件与致谢

[rf-glass](https://github.com/gelenmedya/rustyfiles/tree/ef1bb6a6e28c8a36db47745cf823df3bd2cbafc5/crates/rf-glass) 来自 RustyFiles，负责桌面玻璃合成。GlassReader 使用 Tao、Wry 和 WebView2 构建窗口与排版界面，使用 Windows.Data.Pdf 和 Windows.Media.Ocr 渲染和识别 PDF。PDF 封面通过 [PDFium](notices/pdfium.txt) 按需读取。感谢 Folio、GlassNote、Lucide、Marked 与 DOMPurify。详见[组件来源](notices/credits.txt)和[第三方许可](notices/)。
