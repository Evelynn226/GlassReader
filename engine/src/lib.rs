//! PDF and local OCR. All WinRT blocking waits run on an MTA worker.
use anyhow::{Context, Result, ensure};
use std::path::Path;
use windows::{
    Data::Pdf::{PdfDocument, PdfPageRenderOptions},
    Globalization::Language,
    Graphics::Imaging::BitmapDecoder,
    Media::Ocr::OcrEngine,
    Storage::{
        StorageFile,
        Streams::{DataReader, DataWriter, InMemoryRandomAccessStream},
    },
    Win32::System::WinRT::{RO_INIT_MULTITHREADED, RoInitialize, RoUninitialize},
    core::HSTRING,
};

pub struct Apartment(std::marker::PhantomData<*mut ()>);
impl Apartment {
    pub fn enter() -> Result<Self> {
        unsafe {
            RoInitialize(RO_INIT_MULTITHREADED)?;
        }
        Ok(Self(std::marker::PhantomData))
    }
}
impl Drop for Apartment {
    fn drop(&mut self) {
        unsafe { RoUninitialize() }
    }
}

pub struct Pdf(PdfDocument);
impl Pdf {
    pub fn open(path: &Path) -> Result<Self> {
        let path = std::path::absolute(path)?;
        let file = StorageFile::GetFileFromPathAsync(&HSTRING::from(path.as_os_str()))?.join()?;
        Ok(Self(
            PdfDocument::LoadFromFileAsync(&file)?
                .join()
                .context("PDF 打开失败，请确认文件完整且未加密")?,
        ))
    }
    pub fn count(&self) -> Result<u32> {
        Ok(self.0.PageCount()?)
    }
    pub fn aspect(&self, index: u32) -> Result<f32> {
        let page = self.0.GetPage(index)?;
        let size = page.Size()?;
        page.Close()?;
        let aspect = size.Width / size.Height;
        ensure!(aspect.is_finite() && aspect > 0., "无效页面尺寸");
        Ok(aspect)
    }
    fn render(&self, index: u32, edge: u32) -> Result<InMemoryRandomAccessStream> {
        let page = self.0.GetPage(index)?;
        let size = page.Size()?;
        let scale = edge.clamp(32, 4096) as f32 / size.Width.max(size.Height);
        ensure!(scale.is_finite() && scale > 0., "页面尺寸无效");
        let opts = PdfPageRenderOptions::new()?;
        opts.SetDestinationWidth(((size.Width * scale).round() as u32).max(1))?;
        opts.SetDestinationHeight(((size.Height * scale).round() as u32).max(1))?;
        let buf = InMemoryRandomAccessStream::new()?;
        page.RenderWithOptionsToStreamAsync(&buf, &opts)?.join()?;
        page.Close()?;
        buf.Seek(0)?;
        Ok(buf)
    }
    pub fn png(&self, index: u32, edge: u32) -> Result<Vec<u8>> {
        let buf = self.render(index, edge)?;
        let n = u32::try_from(buf.Size()?)?;
        let reader = DataReader::CreateDataReader(&buf.GetInputStreamAt(0)?)?;
        ensure!(reader.LoadAsync(n)?.join()? == n, "页面渲染不完整");
        let mut data = vec![0; n as usize];
        reader.ReadBytes(&mut data)?;
        Ok(data)
    }
    pub fn ocr(&self, index: u32, en: bool) -> Result<String> {
        let tag = if en { "en-US" } else { "zh-Hans-CN" };
        let lang = Language::CreateLanguage(&HSTRING::from(tag))?;
        let engine = OcrEngine::TryCreateFromLanguage(&lang)
            .with_context(|| format!("请在 Windows 语言设置中安装 {tag} 的 OCR 功能"))?;
        let stream = self.render(index, 2400.min(OcrEngine::MaxImageDimension()?))?;
        let bitmap = BitmapDecoder::CreateAsync(&stream)?
            .join()?
            .GetSoftwareBitmapAsync()?
            .join()?;
        let lines = engine.RecognizeAsync(&bitmap)?.join()?.Lines()?;
        let mut text = Vec::new();
        for i in 0..lines.Size()? {
            text.push(lines.GetAt(i)?.Text()?.to_string());
        }
        Ok(text.join("\n"))
    }
}

/// The shell owns the original STA stream. Only plain bytes cross apartments.
pub fn cover(bytes: Vec<u8>, edge: u32) -> Result<Vec<u8>> {
    std::thread::spawn(move || {
        let _apt = Apartment::enter()?;
        let stream = InMemoryRandomAccessStream::new()?;
        let writer = DataWriter::CreateDataWriter(&stream.GetOutputStreamAt(0)?)?;
        writer.WriteBytes(&bytes)?;
        writer.StoreAsync()?.join()?;
        writer.DetachStream()?;
        stream.Seek(0)?;
        let doc = Pdf(PdfDocument::LoadFromStreamAsync(&stream)?.join()?);
        doc.png(0, edge.min(1024))
    })
    .join()
    .map_err(|_| anyhow::anyhow!("封面渲染线程退出"))?
}
