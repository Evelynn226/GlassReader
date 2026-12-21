use paper::{Apartment, Pdf};
#[test]
fn pdf_and_cover() -> anyhow::Result<()> {
    let _apt = Apartment::enter()?;
    let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .join("books/旷野来信.pdf");
    let pdf = Pdf::open(&file)?;
    assert_eq!(pdf.count()?, 4);
    let cover = paper::cover(std::fs::read(&file)?, 256)?;
    assert!(cover.starts_with(b"\x89PNG"));
    assert!(pdf.png(4, 200).is_err());
    Ok(())
}
#[test]
#[ignore = "requires both zh-Hans-CN and en-US OCR capabilities"]
fn bilingual() -> anyhow::Result<()> {
    let _apt = Apartment::enter()?;
    let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .join("books/旷野来信.pdf");
    let pdf = Pdf::open(&file)?;
    let zh = pdf.ocr(1, false)?;
    let en = pdf.ocr(2, true)?;
    println!("{zh}\n{en}");
    assert!(zh.replace(' ', "").contains("太阳"));
    assert!(en.contains("morning light"));
    Ok(())
}
