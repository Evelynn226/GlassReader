//! High-zoom scan cache. Keep at most two decoded pages for a facing-page
//! spread, share the decode across tile workers and release on document switch.
use image::{ImageEncoder, RgbImage, codecs::png::PngEncoder};
use std::{
    fs::File,
    path::Path,
    sync::{Arc, Mutex},
};

type CachedPage = (u32, Option<Arc<RgbImage>>);
pub(super) struct Scans(Mutex<(File, Vec<CachedPage>)>);
impl Scans {
    pub fn open(path: &Path) -> Option<Self> {
        let file = File::open(path).ok()?;
        if file.metadata().ok()?.len() > u32::MAX.into() {
            return None;
        }
        Some(Self(Mutex::new((file, Vec::new()))))
    }
    fn page(&self, index: u32) -> Option<Arc<RgbImage>> {
        let mut state = self.0.lock().ok()?;
        let (file, pages) = &mut *state;
        let page = if let Some(at) = pages.iter().position(|(n, _)| *n == index) {
            pages.remove(at).1
        } else {
            if pages.len() == 2 {
                pages.remove(0);
            }
            // Also cache negative results for text/vector pages.
            super::pdfium::render(file, index, None).map(|bgra| {
                Arc::new(RgbImage::from_fn(bgra.width(), bgra.height(), |x, y| {
                    let [b, g, r, _] = bgra.get_pixel(x, y).0;
                    image::Rgb([r, g, b])
                }))
            })
        };
        pages.push((index, page.clone()));
        page
    }
    pub fn tile(&self, index: u32, edge: u32, [grid, x, y]: [u32; 3]) -> Option<Vec<u8>> {
        let page = self.page(index)?;
        let size = |n: u32| {
            ((n as f64 * edge as f64 / page.width().max(page.height()) as f64 / grid as f64).round()
                as u32)
                .max(1)
        };
        let (w, h) = (size(page.width()), size(page.height()));
        let tile = resample(&page, [grid, x, y], w, h);
        let mut png = Vec::new();
        PngEncoder::new(&mut png)
            .write_image(&tile, w, h, image::ExtendedColorType::Rgb8)
            .ok()?;
        Some(png)
    }
}

// Lanczos-3 with a shared page origin. Each tile samples across its boundaries
// so fractional pixel positions and strokes are continuous at the joins.
fn weights(src: u32, dst: u32, start: u32, count: u32) -> Vec<Vec<(usize, f32)>> {
    let scale = src as f32 / dst as f32;
    let width = scale.max(1.);
    (start..start + count)
        .map(|i| {
            let center = (i as f32 + 0.5) * scale - 0.5;
            let first = (center - 3. * width).ceil().max(0.) as u32;
            let last = ((center + 3. * width).floor() as u32).min(src - 1);
            let mut row: Vec<_> = (first..=last)
                .map(|j| {
                    let a = (j as f32 - center) * std::f32::consts::PI / width;
                    let weight = if a.abs() < 1e-6 {
                        1.
                    } else {
                        a.sin() * (a / 3.).sin() * 3. / (a * a)
                    };
                    (j as usize, weight)
                })
                .collect();
            let sum: f32 = row.iter().map(|v| v.1).sum();
            for v in &mut row {
                v.1 /= sum
            }
            row
        })
        .collect()
}
fn resample(page: &RgbImage, [grid, x, y]: [u32; 3], w: u32, h: u32) -> RgbImage {
    let xs = weights(page.width(), w * grid, x * w, w);
    let ys = weights(page.height(), h * grid, y * h, h);
    let top = ys[0][0].0;
    let bottom = ys.last().unwrap().last().unwrap().0;
    let mut rows = Vec::with_capacity((bottom - top + 1) * w as usize);
    for j in top..=bottom {
        let row = &page.as_raw()[j * page.width() as usize * 3..];
        for taps in &xs {
            let mut v = [0f32; 3];
            for &(i, a) in taps {
                for c in 0..3 {
                    v[c] += row[i * 3 + c] as f32 * a
                }
            }
            rows.push(v);
        }
    }
    let mut out = RgbImage::new(w, h);
    for (j, taps) in ys.iter().enumerate() {
        for i in 0..w as usize {
            let mut v = [0f32; 3];
            for &(k, a) in taps {
                let px = rows[(k - top) * w as usize + i];
                for c in 0..3 {
                    v[c] += px[c] * a
                }
            }
            out.put_pixel(i as u32, j as u32, image::Rgb(v.map(|n| (n + 0.5) as u8)));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fractional_tile_boundaries_are_seamless() {
        let src = RgbImage::from_fn(127, 155, |x, y| {
            image::Rgb([(x * 13) as u8, (y * 77) as u8, ((x ^ y) * 23) as u8])
        });
        for (w, h) in [(35, 42), (90, 112)] {
            let full = resample(&src, [1, 0, 0], w * 2, h * 2);
            for y in 0..2 {
                for x in 0..2 {
                    assert_eq!(
                        resample(&src, [2, x, y], w, h),
                        image::imageops::crop_imm(&full, x * w, y * h, w, h).to_image()
                    );
                }
            }
        }
    }
}
