use crate::{
    resources::{Resources, Source},
    s,
};
use anyhow::{Context, Result, bail, ensure};
use base64::{Engine, engine::general_purpose::STANDARD};
use folio_epub::Book;
use paper::Pdf;
use serde_json::{Value, json};
use std::sync::Arc;
use std::{
    fs::{self, File},
    io::{BufReader, Cursor, Write},
    path::{Path, PathBuf},
};

pub fn atomic(path: &Path, data: &[u8]) -> Result<()> {
    let mut tmp = tempfile::NamedTempFile::new_in(path.parent().context("路径无效")?)?;
    tmp.write_all(data)?;
    tmp.as_file().sync_all()?;
    tmp.persist(path)
        .context("无法替换文件，可能只读或正被占用")?;
    Ok(())
}
pub fn read(p: &Path) -> Value {
    fs::read(p)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or(Value::Null)
}
pub fn samples(dir: &Path) -> Result<Vec<PathBuf>> {
    let books = dir.join("示例");
    fs::create_dir_all(&books)?;
    let mut files = vec![];
    for (name, bytes) in [
        (
            "渡口与灯.epub",
            include_bytes!("../books/渡口与灯.epub").as_slice(),
        ),
        ("旷野来信.pdf", include_bytes!("../books/旷野来信.pdf")),
        ("夜空漫游.epub", include_bytes!("../books/夜空漫游.epub")),
        ("阅读札记.md", include_bytes!("../books/阅读札记.md")),
    ] {
        let p = books.join(name);
        if !p.exists() {
            atomic(&p, bytes)?;
        }
        files.push(p);
    }
    Ok(files)
}
type Epub = Book<BufReader<File>>;
enum Doc {
    Pdf(Arc<Pdf>),
    Epub(Box<Epub>),
    Md { path: PathBuf, original: String },
}
#[derive(Default)]
pub struct Library {
    doc: Option<Doc>,
    token: u64,
    resources: Resources,
}
fn kind(p: &Path) -> String {
    p.extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_ascii_lowercase()
}
fn png(bytes: &[u8]) -> Value {
    json!(format!("data:image/png;base64,{}", STANDARD.encode(bytes)))
}
fn book(path: &Path) -> Result<Epub> {
    Book::open(BufReader::new(File::open(path)?))
}
fn cover(p: &Path) -> Result<Value> {
    match kind(p).as_str() {
        "epub" => {
            let b = book(p)?;
            let Some(c) = b.cover() else {
                return Ok(Value::Null);
            };
            let mut img = image::ImageReader::new(Cursor::new(&c.bytes)).with_guessed_format()?;
            let mut limits = image::Limits::default();
            limits.max_alloc = Some(96 << 20);
            limits.max_image_height = Some(7500);
            limits.max_image_width = Some(7500);
            img.limits(limits);
            let mut out = Cursor::new(Vec::new());
            img.decode()?
                .thumbnail(330, 460)
                .write_to(&mut out, image::ImageFormat::Png)?;
            Ok(png(out.get_ref()))
        }
        "pdf" => Ok(png(&Pdf::open(p)?.png(0, 460)?)),
        _ => Ok(Value::Null),
    }
}
impl Library {
    pub fn new(resources: Resources) -> Self {
        Self {
            resources,
            ..Self::default()
        }
    }
    pub fn work(&mut self, dir: &Path, v: &Value) -> Result<Value> {
        let p = Path::new(s(v, "path"));
        let index = v["index"].as_u64().unwrap_or_default() as u32;
        match s(v, "op") {
            "preferences" | "shelf" => {
                let file = dir.join(format!("{}.json", s(v, "op")));
                if v["op"] == "shelf" {
                    let _lock = lock(dir)?;
                    let mut all = read(&file);
                    if !all.is_object() {
                        all = json!({})
                    }
                    all[s(v, "path")] = v["data"].clone();
                    atomic(&file, &serde_json::to_vec(&all)?)?;
                } else {
                    atomic(&file, &serde_json::to_vec(&v["data"])?)?;
                }
                return Ok(Value::Null);
            }
            "cover" => return cover(p),
            "open" => {
                let (doc, mut meta) = match kind(p).as_str() {
                    "pdf" => {
                        let b = Pdf::open(p)?;
                        let n = b.count()?;
                        ensure!(n > 0, "PDF 没有页面");
                        let aspect = b.aspect(0)?.clamp(0.12, 8.0);
                        (
                            Doc::Pdf(Arc::new(b)),
                            json!({"type":"pdf","count":n,"aspect":aspect}),
                        )
                    }
                    "epub" => {
                        let b = book(p)?;
                        let meta = json!({"type":"epub","title":b.title,"author":b.author,"toc":b.toc,"chapters":b.chapters,"count":b.chapters.len()});
                        (Doc::Epub(Box::new(b)), meta)
                    }
                    "md" | "markdown" => {
                        ensure!(fs::metadata(p)?.len() <= 16 << 20, "Markdown 大于 16 MiB");
                        let original =
                            fs::read_to_string(p).context("请使用 UTF-8 编码的 Markdown")?;
                        let meta =
                            json!({"type":"md","text":original.trim_start_matches('\u{feff}')});
                        (
                            Doc::Md {
                                path: p.to_owned(),
                                original,
                            },
                            meta,
                        )
                    }
                    _ => bail!("支持 PDF、EPUB、MD 和 Markdown 文件"),
                };
                self.token += 1;
                meta["token"] = json!(self.token);
                self.resources.set(
                    self.token,
                    match &doc {
                        Doc::Pdf(pdf) => Some(Source::Pdf(pdf.clone())),
                        Doc::Md { path, .. } => Some(Source::Markdown(path.clone())),
                        _ => None,
                    },
                );
                self.doc = Some(doc);
                return Ok(meta);
            }
            "release" => {
                self.resources.set(self.token, None);
                self.doc = None;
                return Ok(Value::Null);
            }
            _ => {}
        }
        ensure!(v["token"] == self.token, "文档已切换");
        match (s(v, "op"), self.doc.as_mut()) {
            ("chapter", Some(Doc::Epub(b))) => Ok(json!(b.chapter(index as usize)?)),
            ("ocr", Some(Doc::Pdf(b))) => Ok(json!(b.ocr(index, v["lang"] == "en")?)),
            ("save", Some(Doc::Md { path, original })) => {
                let dest = if p.as_os_str().is_empty() {
                    path.as_path()
                } else {
                    p
                };
                ensure!(
                    matches!(kind(dest).as_str(), "md" | "markdown"),
                    "请选择 .md 或 .markdown 文件"
                );
                if dest == path {
                    ensure!(
                        fs::read_to_string(dest).ok().as_ref() == Some(original),
                        "磁盘文件已经改变，请另存为以保留更改"
                    );
                }
                let mut text = s(v, "text").to_owned();
                if original.contains("\r\n") {
                    text = text.replace("\r\n", "\n").replace('\n', "\r\n");
                }
                if original.starts_with('\u{feff}') {
                    text.insert(0, '\u{feff}');
                }
                atomic(dest, text.as_bytes())?;
                *path = dest.to_owned();
                self.resources
                    .set(self.token, Some(Source::Markdown(path.clone())));
                *original = text;
                Ok(json!(path))
            }
            _ => bail!("此操作不适用于当前文档"),
        }
    }
}
fn lock(dir: &Path) -> Result<File> {
    let f = File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(dir.join("shelf.lock"))?;
    f.lock()?;
    Ok(f)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn markdown_preserves_bom_and_crlf_and_checks_disk() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let dir = temp.path();
        let path = dir.join("笔记 01.md");
        fs::write(&path, "\u{feff}# 原文\r\n")?;
        let mut lib = Library::default();
        let meta = lib.work(dir, &json!({"op":"open","path":path}))?;
        let req = json!({"op":"save","text":"# 修改\n","token":meta["token"]});
        lib.work(dir, &req)?;
        assert_eq!(fs::read_to_string(&path)?, "\u{feff}# 修改\r\n");
        fs::write(&path, "外部修改")?;
        assert!(lib.work(dir, &req).is_err());
        assert_eq!(fs::read_to_string(path)?, "外部修改");
        Ok(())
    }
    #[test]
    fn stale_save_cannot_overwrite_a_new_document() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let dir = temp.path();
        let a = dir.join("a.md");
        let b = dir.join("b.markdown");
        fs::write(&a, "a")?;
        fs::write(&b, "b")?;
        let mut lib = Library::default();
        let old = lib.work(dir, &json!({"op":"open","path":a}))?;
        lib.work(dir, &json!({"op":"open","path":b}))?;
        assert!(
            lib.work(
                dir,
                &json!({"op":"save","token":old["token"],"text":"wrong"})
            )
            .is_err()
        );
        assert_eq!(fs::read_to_string(b)?, "b");
        Ok(())
    }
}
