use std::path::Path;

use eframe::egui::{Color32, ColorImage, Painter, Pos2, Rect, TextureHandle, Vec2};
use image::ImageReader;
use serde::{Deserialize, Serialize};

use crate::lab2::Polygon;

const MAX_BITMAP_PIXELS: u64 = 16_777_216;
const BRUSH_SIZE: u32 = 8;
pub const BUILTIN_BRUSH_COUNT: usize = 2;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct RasterBitmap {
    width: u32,
    height: u32,
    rgba: Vec<u8>,
}

impl RasterBitmap {
    pub fn new(width: u32, height: u32, rgba: Vec<u8>) -> Option<Self> {
        let pixel_count = u64::from(width).checked_mul(u64::from(height))?;
        if width == 0
            || height == 0
            || pixel_count > MAX_BITMAP_PIXELS
            || rgba.len() as u64 != pixel_count.checked_mul(4)?
        {
            return None;
        }

        Some(Self {
            width,
            height,
            rgba,
        })
    }

    pub fn load(path: &Path) -> Result<Self, String> {
        let image = ImageReader::open(path)
            .map_err(|error| error.to_string())?
            .with_guessed_format()
            .map_err(|error| error.to_string())?
            .decode()
            .map_err(|error| error.to_string())?
            .to_rgba8();
        let (width, height) = image.dimensions();
        Self::new(width, height, image.into_raw())
            .ok_or_else(|| "Изображение слишком большое или повреждено".to_owned())
    }

    pub fn color_image(&self) -> Option<ColorImage> {
        if !self.is_valid() {
            return None;
        }

        Some(ColorImage::from_rgba_unmultiplied(
            [self.width as usize, self.height as usize],
            &self.rgba,
        ))
    }

    pub fn dimensions(&self) -> [u32; 2] {
        [self.width, self.height]
    }

    fn is_valid(&self) -> bool {
        let pixel_count = u64::from(self.width) * u64::from(self.height);
        self.width > 0
            && self.height > 0
            && pixel_count <= MAX_BITMAP_PIXELS
            && self.rgba.len() as u64 == pixel_count * 4
    }

    fn pixel(&self, x: u32, y: u32) -> [u8; 4] {
        let offset = ((y % self.height) * self.width + (x % self.width)) as usize * 4;
        self.rgba[offset..offset + 4].try_into().unwrap_or([0; 4])
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct RasterBrush {
    name: String,
    bitmap: RasterBitmap,
    tint_with_color: bool,
}

impl RasterBrush {
    pub fn new(name: String, bitmap: RasterBitmap) -> Option<Self> {
        let name = name.trim();
        if name.is_empty() || name.chars().count() > 64 || !bitmap.is_valid() {
            return None;
        }

        Some(Self {
            name: name.to_owned(),
            bitmap,
            tint_with_color: false,
        })
    }

    pub fn built_ins() -> [Self; BUILTIN_BRUSH_COUNT] {
        let dots = Self::mask_pattern("Точки", |x, y| x % 4 == 1 && y % 4 == 1);
        let diagonal = Self::mask_pattern("Диагональ", |x, y| (x + y) % 5 == 0);
        [dots, diagonal]
    }

    fn mask_pattern(name: &str, is_marked: impl Fn(u32, u32) -> bool) -> Self {
        let size = BRUSH_SIZE;
        let mut rgba = Vec::with_capacity((size * size * 4) as usize);
        for y in 0..size {
            for x in 0..size {
                rgba.extend([255, 255, 255, if is_marked(x, y) { 255 } else { 0 }]);
            }
        }
        Self {
            name: name.to_owned(),
            bitmap: RasterBitmap {
                width: size,
                height: size,
                rgba,
            },
            tint_with_color: true,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn bitmap(&self) -> &RasterBitmap {
        &self.bitmap
    }

    pub fn is_valid(&self) -> bool {
        self.bitmap.is_valid() && !self.name.trim().is_empty()
    }

    pub fn preview_color(&self, x: u32, y: u32, tint_color: [u8; 4]) -> Color32 {
        if !self.is_valid() {
            return Color32::TRANSPARENT;
        }
        let pixel = self.pixel(x, y, tint_color);
        Color32::from_rgba_unmultiplied(pixel[0], pixel[1], pixel[2], pixel[3])
    }

    fn pixel(&self, x: u32, y: u32, tint_color: [u8; 4]) -> [u8; 4] {
        let pixel = self.bitmap.pixel(x, y);
        if self.tint_with_color {
            [
                tint_color[0],
                tint_color[1],
                tint_color[2],
                (u16::from(pixel[3]) * u16::from(tint_color[3]) / 255) as u8,
            ]
        } else {
            pixel
        }
    }

    fn copy_pixel_to(&self, x: u32, y: u32, color: [u8; 4], target: &mut [u8]) {
        target.copy_from_slice(&self.pixel(x, y, color));
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct RasterImage {
    bitmap: RasterBitmap,
    bounds: [[f32; 2]; 2],
}

impl RasterImage {
    pub fn from_drag(bitmap: RasterBitmap, canvas: Rect, start: Pos2, end: Pos2) -> Option<Self> {
        if canvas.width() <= 0.0 || canvas.height() <= 0.0 || !bitmap.is_valid() {
            return None;
        }

        let start = clamp_to_canvas(canvas, start);
        let end = clamp_to_canvas(canvas, end);
        let selection = Rect::from_two_pos(start, end);
        if selection.width() < 1.0 || selection.height() < 1.0 {
            return None;
        }

        let aspect_ratio = bitmap.width as f32 / bitmap.height as f32;
        let mut size = selection.size();
        if size.x / size.y > aspect_ratio {
            size.x = size.y * aspect_ratio;
        } else {
            size.y = size.x / aspect_ratio;
        }
        let region = Rect::from_center_size(selection.center(), size);
        Self::from_screen_rect(bitmap, canvas, region)
    }

    pub fn at_center(bitmap: RasterBitmap, canvas: Rect, center: Pos2) -> Option<Self> {
        if canvas.width() <= 0.0 || canvas.height() <= 0.0 || !bitmap.is_valid() {
            return None;
        }

        let scale = (canvas.width() * 0.35 / bitmap.width as f32)
            .min(canvas.height() * 0.35 / bitmap.height as f32);
        let size = Vec2::new(bitmap.width as f32 * scale, bitmap.height as f32 * scale);
        let center = clamp_to_canvas(canvas, center);
        let center = Pos2::new(
            center
                .x
                .clamp(canvas.left() + size.x / 2.0, canvas.right() - size.x / 2.0),
            center
                .y
                .clamp(canvas.top() + size.y / 2.0, canvas.bottom() - size.y / 2.0),
        );
        Self::from_screen_rect(bitmap, canvas, Rect::from_center_size(center, size))
    }

    pub fn patterned_polygon(
        points: Vec<[f32; 2]>,
        canvas_size: [u32; 2],
        brush: &RasterBrush,
        color: [u8; 4],
    ) -> Option<Self> {
        let [canvas_width, canvas_height] = canvas_size;
        if canvas_width == 0 || canvas_height == 0 || !brush.is_valid() {
            return None;
        }
        Polygon::new(points.clone(), color)?;
        let canvas_width = canvas_width as f32;
        let canvas_height = canvas_height as f32;
        let screen_points = points
            .iter()
            .map(|point| [point[0] * canvas_width, point[1] * canvas_height])
            .collect::<Vec<_>>();
        let left = screen_points
            .iter()
            .map(|point| point[0])
            .fold(f32::INFINITY, f32::min)
            .floor()
            .clamp(0.0, canvas_width) as u32;
        let top = screen_points
            .iter()
            .map(|point| point[1])
            .fold(f32::INFINITY, f32::min)
            .floor()
            .clamp(0.0, canvas_height) as u32;
        let right = screen_points
            .iter()
            .map(|point| point[0])
            .fold(f32::NEG_INFINITY, f32::max)
            .ceil()
            .clamp(0.0, canvas_width) as u32;
        let bottom = screen_points
            .iter()
            .map(|point| point[1])
            .fold(f32::NEG_INFINITY, f32::max)
            .ceil()
            .clamp(0.0, canvas_height) as u32;
        let width = right.saturating_sub(left);
        let height = bottom.saturating_sub(top);
        let pixel_count = u64::from(width) * u64::from(height);
        if width == 0 || height == 0 || pixel_count > MAX_BITMAP_PIXELS {
            return None;
        }

        let mut rgba = vec![0; pixel_count as usize * 4];
        for y in top..bottom {
            let scan_y = y as f32 + 0.5;
            let mut intersections = Vec::new();
            let mut previous = screen_points.len() - 1;
            for current in 0..screen_points.len() {
                let start = screen_points[current];
                let end = screen_points[previous];
                if (start[1] <= scan_y && end[1] > scan_y)
                    || (end[1] <= scan_y && start[1] > scan_y)
                {
                    intersections.push(
                        start[0] + (scan_y - start[1]) * (end[0] - start[0]) / (end[1] - start[1]),
                    );
                }
                previous = current;
            }
            intersections.sort_by(f32::total_cmp);

            for pair in intersections.as_chunks::<2>().0 {
                let first_x = pair[0].floor().max(left as f32) as u32;
                let last_x = pair[1].ceil().min(right as f32) as u32;
                for x in first_x..last_x {
                    let pixel_x = (x - left) as usize;
                    let pixel_y = (y - top) as usize;
                    let offset = (pixel_y * width as usize + pixel_x) * 4;
                    brush.copy_pixel_to(x, y, color, &mut rgba[offset..offset + 4]);
                }
            }
        }

        let bitmap = RasterBitmap::new(width, height, rgba)?;
        let bounds = [
            [left as f32 / canvas_width, top as f32 / canvas_height],
            [right as f32 / canvas_width, bottom as f32 / canvas_height],
        ];
        Some(Self { bitmap, bounds })
    }

    pub fn bitmap(&self) -> &RasterBitmap {
        &self.bitmap
    }

    pub fn get_region(&self, canvas: Rect) -> Option<Rect> {
        if !self.bitmap.is_valid() || canvas.width() <= 0.0 || canvas.height() <= 0.0 {
            return None;
        }

        let min = self.bounds[0];
        let max = self.bounds[1];
        if min.iter().chain(max.iter()).any(|value| !value.is_finite())
            || min[0] >= max[0]
            || min[1] >= max[1]
        {
            return None;
        }
        Some(Rect::from_min_max(
            Pos2::new(
                canvas.left() + min[0] * canvas.width(),
                canvas.top() + min[1] * canvas.height(),
            ),
            Pos2::new(
                canvas.left() + max[0] * canvas.width(),
                canvas.top() + max[1] * canvas.height(),
            ),
        ))
    }

    pub fn show(&self, painter: &Painter, canvas: Rect, texture: &TextureHandle) {
        if let Some(region) = self.get_region(canvas) {
            painter.image(
                texture.id(),
                region,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                Color32::WHITE,
            );
        }
    }

    fn from_screen_rect(bitmap: RasterBitmap, canvas: Rect, region: Rect) -> Option<Self> {
        if !bitmap.is_valid()
            || region.width() <= 0.0
            || region.height() <= 0.0
            || canvas.width() <= 0.0
            || canvas.height() <= 0.0
        {
            return None;
        }

        let bounds = [
            [
                ((region.left() - canvas.left()) / canvas.width()).clamp(0.0, 1.0),
                ((region.top() - canvas.top()) / canvas.height()).clamp(0.0, 1.0),
            ],
            [
                ((region.right() - canvas.left()) / canvas.width()).clamp(0.0, 1.0),
                ((region.bottom() - canvas.top()) / canvas.height()).clamp(0.0, 1.0),
            ],
        ];
        if bounds[0][0] >= bounds[1][0] || bounds[0][1] >= bounds[1][1] {
            return None;
        }
        Some(Self { bitmap, bounds })
    }
}

fn clamp_to_canvas(canvas: Rect, point: Pos2) -> Pos2 {
    Pos2::new(
        point.x.clamp(canvas.left(), canvas.right()),
        point.y.clamp(canvas.top(), canvas.bottom()),
    )
}

#[cfg(test)]
mod tests {
    use eframe::egui::{Pos2, Rect, Vec2};

    use super::{RasterBitmap, RasterBrush, RasterImage};

    fn bitmap(width: u32, height: u32) -> RasterBitmap {
        RasterBitmap::new(
            width,
            height,
            vec![255; width as usize * height as usize * 4],
        )
        .unwrap()
    }

    #[test]
    fn rejects_invalid_bitmap_dimensions_and_pixel_data() {
        assert!(RasterBitmap::new(0, 1, Vec::new()).is_none());
        assert!(RasterBitmap::new(2, 2, vec![255; 15]).is_none());
    }

    #[test]
    fn drag_placement_preserves_the_bitmap_aspect_ratio() {
        let canvas = Rect::from_min_size(Pos2::ZERO, Vec2::new(200.0, 100.0));
        let image = RasterImage::from_drag(
            bitmap(2, 1),
            canvas,
            Pos2::new(20.0, 10.0),
            Pos2::new(120.0, 80.0),
        )
        .unwrap();
        let region = image.get_region(canvas).unwrap();

        assert!((region.width() - 100.0).abs() < 0.001);
        assert!((region.height() - 50.0).abs() < 0.001);
        assert_eq!(region.center(), Pos2::new(70.0, 45.0));
    }

    #[test]
    fn patterned_fill_keeps_pixels_outside_a_polygon_transparent() {
        let brush = RasterBrush::new(
            "solid".to_owned(),
            RasterBitmap::new(1, 1, vec![25, 155, 170, 255]).unwrap(),
        )
        .unwrap();
        let fill = RasterImage::patterned_polygon(
            vec![[0.2, 0.2], [0.8, 0.2], [0.5, 0.8]],
            [100, 100],
            &brush,
            [218, 66, 66, 255],
        )
        .unwrap();

        assert_eq!([fill.bitmap.width, fill.bitmap.height], [60, 60]);
        let alpha_at = |x: usize, y: usize| fill.bitmap.rgba[(y * 60 + x) * 4 + 3];
        assert_eq!(alpha_at(30, 10), 255);
        assert_eq!(alpha_at(0, 59), 0);
        assert_eq!(
            &fill.bitmap.rgba[(10 * 60 + 30) * 4..(10 * 60 + 30) * 4 + 3],
            &[25, 155, 170]
        );
    }

    #[test]
    fn built_in_raster_brushes_are_tinted_by_the_selected_color() {
        let brushes = RasterBrush::built_ins();

        assert_eq!(
            brushes.iter().map(|brush| brush.name()).collect::<Vec<_>>(),
            ["Точки", "Диагональ"]
        );
        assert_eq!(
            brushes[0].preview_color(1, 1, [218, 66, 66, 255]),
            eframe::egui::Color32::from_rgb(218, 66, 66)
        );
        assert_eq!(
            brushes[0].preview_color(0, 0, [218, 66, 66, 255]),
            eframe::egui::Color32::TRANSPARENT
        );
    }
}
