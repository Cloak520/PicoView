use std::fs;
use std::io::Cursor;
use std::path::Path;
use std::sync::Arc;

use anyhow::{anyhow, Result};
use gpui::{Image, ImageFormat, RenderImage};
use image::codecs::gif::GifDecoder;
use image::codecs::webp::WebPDecoder;
use image::imageops::FilterType;
use image::{AnimationDecoder, DynamicImage, Frame, ImageBuffer, ImageEncoder, Rgba, RgbaImage};
use picoview_core::ExifParser;
use smallvec::SmallVec;

/// Default display decode cap (pixels on longest edge) to avoid uploading massive 24-100MP
/// bitmaps into CPU/GPU memory at 1x fit-to-screen. Full 1:1 resolution is loaded on zoom.
pub const DEFAULT_DISPLAY_MAX_DIM: u32 = 2400;

#[derive(Clone)]
pub struct LoadedPhoto {
    pub original_width: u32,
    pub original_height: u32,
    pub is_downsampled: bool,
    pub ambient_bg: Arc<RenderImage>,
    /// Cached BGRA RenderImages for 0, 90, 180, 270 degree clockwise rotations.
    rotations: [Option<Arc<RenderImage>>; 4],
}

impl LoadedPhoto {
    /// Returns the RenderImage for `quarter_turns` (0..4) clockwise, computing and caching on demand.
    pub fn render_image_for_rotation(&mut self, quarter_turns: usize) -> Arc<RenderImage> {
        let idx = quarter_turns % 4;
        if let Some(existing) = &self.rotations[idx] {
            return existing.clone();
        }
        let base = self.rotations[0]
            .as_ref()
            .expect("base 0-degree RenderImage must always exist");
        let rotated = Arc::new(rotate_render_image(base, idx));
        self.rotations[idx] = Some(rotated.clone());
        rotated
    }

    pub fn display_dimensions(&self, quarter_turns: usize) -> (u32, u32) {
        if quarter_turns % 2 == 1 {
            (self.original_height, self.original_width)
        } else {
            (self.original_width, self.original_height)
        }
    }

    #[cfg(not(target_os = "macos"))]
    pub fn all_render_images(&self) -> Vec<Arc<RenderImage>> {
        let mut imgs = Vec::with_capacity(5);
        imgs.push(self.ambient_bg.clone());
        for rot in self.rotations.iter().flatten() {
            imgs.push(rot.clone());
        }
        imgs
    }
}

/// Decodes an image file into BGRA RenderImage + small blurred ambient backdrop.
/// When `max_dim` is `Some(limit)`, static images larger than `limit` on their longest edge
/// are downsampled before creating GPU textures to keep memory footprint minimal.
pub fn decode_photo(path: &Path, max_dim: Option<u32>) -> Result<LoadedPhoto> {
    let bytes = fs::read(path)?;
    let format = image::guess_format(&bytes).map_err(|e| anyhow!("无法识别图片格式: {e}"))?;

    let orientation = ExifParser::parse(path)
        .ok()
        .and_then(|ex| ex.orientation)
        .unwrap_or(1);

    let (mut bgra_frames, original_width, original_height, is_downsampled, ambient_bg) = match format
    {
        image::ImageFormat::Gif => {
            let decoder = GifDecoder::new(Cursor::new(&bytes))?;
            let mut frames = SmallVec::new();
            let mut orig_dims = None;
            let mut ambient = None;
            for frame in decoder.into_frames() {
                let mut frame = frame?;
                if orig_dims.is_none() {
                    orig_dims = Some(frame.buffer().dimensions());
                    ambient = Some(Arc::new(build_ambient_backdrop(frame.buffer())));
                }
                rgba_to_bgra_in_place(frame.buffer_mut());
                frames.push(frame);
            }
            drop(bytes);
            let (w, h) = orig_dims.ok_or_else(|| anyhow!("空 GIF 文件"))?;
            (frames, w, h, false, ambient.unwrap())
        }
        image::ImageFormat::WebP => {
            let mut decoder = WebPDecoder::new(Cursor::new(&bytes))?;
            if decoder.has_animation() {
                let _ = decoder.set_background_color(Rgba([0, 0, 0, 0]));
                let mut frames = SmallVec::new();
                let mut orig_dims = None;
                let mut ambient = None;
                for frame in decoder.into_frames() {
                    let mut frame = frame?;
                    if orig_dims.is_none() {
                        orig_dims = Some(frame.buffer().dimensions());
                        ambient = Some(Arc::new(build_ambient_backdrop(frame.buffer())));
                    }
                    rgba_to_bgra_in_place(frame.buffer_mut());
                    frames.push(frame);
                }
                drop(bytes);
                let (w, h) = orig_dims.ok_or_else(|| anyhow!("空 WebP 动画文件"))?;
                (frames, w, h, false, ambient.unwrap())
            } else {
                let dyn_img =
                    apply_exif_orientation(DynamicImage::from_decoder(decoder)?, orientation);
                drop(bytes);
                finish_static_image(dyn_img, max_dim)
            }
        }
        _ => {
            let dyn_img = apply_exif_orientation(
                image::load_from_memory_with_format(&bytes, format)?,
                orientation,
            );
            drop(bytes);
            finish_static_image(dyn_img, max_dim)
        }
    };

    bgra_frames.shrink_to_fit();
    let base_render = Arc::new(RenderImage::new(bgra_frames));

    Ok(LoadedPhoto {
        original_width,
        original_height,
        is_downsampled,
        ambient_bg,
        rotations: [Some(base_render), None, None, None],
    })
}

fn finish_static_image(
    dyn_img: DynamicImage,
    max_dim: Option<u32>,
) -> (
    SmallVec<[Frame; 1]>,
    u32,
    u32,
    bool,
    Arc<RenderImage>,
) {
    let orig_w = dyn_img.width();
    let orig_h = dyn_img.height();

    // Build 96x96 ambient backdrop directly from DynamicImage without cloning the full buffer
    let ambient_bg = Arc::new(build_ambient_from_dynamic(&dyn_img));

    let (display_img, is_downsampled) = match max_dim {
        Some(limit) if orig_w.max(orig_h) > limit => {
            (dyn_img.resize(limit, limit, FilterType::Triangle), true)
        }
        _ => (dyn_img, false),
    };

    let mut rgba = display_img.into_rgba8();
    rgba_to_bgra_in_place(&mut rgba);
    let frames = SmallVec::from_elem(Frame::new(rgba), 1);

    (frames, orig_w, orig_h, is_downsampled, ambient_bg)
}

/// Decodes a compact thumbnail (up to `max_dim` x `max_dim`) in BGRA format.
pub fn decode_thumbnail(path: &Path, max_dim: u32) -> Result<Arc<RenderImage>> {
    let bytes = fs::read(path)?;
    let format = image::guess_format(&bytes)?;
    let orientation = ExifParser::parse(path)
        .ok()
        .and_then(|ex| ex.orientation)
        .unwrap_or(1);

    let dyn_img = image::load_from_memory_with_format(&bytes, format)?;
    drop(bytes);
    let dyn_img = apply_exif_orientation(dyn_img, orientation);
    let thumb = dyn_img.resize(max_dim, max_dim, FilterType::Triangle);
    let mut rgba = thumb.into_rgba8();
    rgba_to_bgra_in_place(&mut rgba);
    Ok(Arc::new(RenderImage::new(SmallVec::from_elem(
        Frame::new(rgba),
        1,
    ))))
}

/// Encodes the currently displayed (rotated) RenderImage frame 0 as a PNG for clipboard export.
pub fn render_image_to_gpui_image(render_image: &RenderImage) -> Result<Image> {
    let size = render_image.size(0);
    let bgra = render_image
        .as_bytes(0)
        .ok_or_else(|| anyhow!("图像帧为空"))?;
    let mut rgba = bgra.to_vec();
    for pixel in rgba.chunks_exact_mut(4) {
        pixel.swap(0, 2);
    }

    let mut png_bytes = Vec::new();
    let encoder = image::codecs::png::PngEncoder::new(&mut png_bytes);
    encoder.write_image(
        &rgba,
        size.width.0 as u32,
        size.height.0 as u32,
        image::ExtendedColorType::Rgba8,
    )?;

    Ok(Image::from_bytes(ImageFormat::Png, png_bytes))
}

fn build_ambient_from_dynamic(dyn_img: &DynamicImage) -> RenderImage {
    let small = dyn_img.resize_exact(96, 96, FilterType::Triangle);
    let blurred = small.blur(12.0);
    let mut out = blurred.into_rgba8();
    dim_rgba_to_bgra_opaque(&mut out);
    RenderImage::new(SmallVec::from_elem(Frame::new(out), 1))
}

fn build_ambient_backdrop(rgba: &RgbaImage) -> RenderImage {
    let small = image::imageops::resize(rgba, 96, 96, FilterType::Triangle);
    let blurred = image::imageops::blur(&small, 12.0);
    let mut out = blurred;
    dim_rgba_to_bgra_opaque(&mut out);
    RenderImage::new(SmallVec::from_elem(Frame::new(out), 1))
}

fn dim_rgba_to_bgra_opaque(out: &mut RgbaImage) {
    for pixel in out.chunks_exact_mut(4) {
        let r = (pixel[0] as f32 * 0.32).min(255.0) as u8;
        let g = (pixel[1] as f32 * 0.32).min(255.0) as u8;
        let b = (pixel[2] as f32 * 0.32).min(255.0) as u8;
        pixel[0] = b;
        pixel[1] = g;
        pixel[2] = r;
        pixel[3] = 255;
    }
}

fn rotate_render_image(src: &RenderImage, quarter_turns: usize) -> RenderImage {
    let turns = quarter_turns % 4;
    let mut out_frames: SmallVec<[Frame; 1]> = SmallVec::with_capacity(src.frame_count());
    for i in 0..src.frame_count() {
        let size = src.size(i);
        let w = size.width.0 as u32;
        let h = size.height.0 as u32;
        let bytes = src.as_bytes(i).unwrap_or(&[]).to_vec();
        let delay = src.delay(i);
        let buf: RgbaImage = ImageBuffer::from_raw(w, h, bytes).expect("valid BGRA frame buffer");
        let rotated = match turns {
            1 => image::imageops::rotate90(&buf),
            2 => image::imageops::rotate180(&buf),
            3 => image::imageops::rotate270(&buf),
            _ => buf,
        };
        out_frames.push(Frame::from_parts(rotated, 0, 0, delay));
    }
    RenderImage::new(out_frames)
}

fn rgba_to_bgra_in_place(buf: &mut RgbaImage) {
    for pixel in buf.chunks_exact_mut(4) {
        pixel.swap(0, 2);
    }
}

fn apply_exif_orientation(img: DynamicImage, orientation: u32) -> DynamicImage {
    match orientation {
        2 => img.fliph(),
        3 => img.rotate180(),
        4 => img.flipv(),
        5 => img.rotate90().fliph(),
        6 => img.rotate90(),
        7 => img.rotate270().fliph(),
        8 => img.rotate270(),
        _ => img,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn test_decode_rotate_thumbnail_and_clipboard_png() {
        let tmp = std::env::temp_dir().join(format!(
            "picoview_img_test_{}.png",
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));

        let img = RgbaImage::from_pixel(40, 20, Rgba([255, 80, 40, 255]));
        img.save(&tmp).unwrap();

        let mut loaded = decode_photo(&tmp, Some(DEFAULT_DISPLAY_MAX_DIM)).unwrap();
        assert_eq!(loaded.original_width, 40);
        assert_eq!(loaded.original_height, 20);
        assert!(!loaded.is_downsampled);
        assert_eq!(loaded.display_dimensions(0), (40, 20));
        assert_eq!(loaded.display_dimensions(1), (20, 40));

        let r0 = loaded.render_image_for_rotation(0);
        assert_eq!(r0.size(0).width.0, 40);
        assert_eq!(r0.size(0).height.0, 20);

        let r90 = loaded.render_image_for_rotation(1);
        assert_eq!(r90.size(0).width.0, 20);
        assert_eq!(r90.size(0).height.0, 40);

        let gpui_img = render_image_to_gpui_image(&r90).unwrap();
        assert!(!gpui_img.bytes.is_empty());

        let thumb = decode_thumbnail(&tmp, 16).unwrap();
        assert_eq!(thumb.size(0).width.0, 16);
        assert_eq!(thumb.size(0).height.0, 8);

        let _ = fs::remove_file(&tmp);
    }
}
