use eframe::egui::{Color32, Painter, Pos2, Rect, Vec2};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct CircleSquareCutout {
    bounds: [[f32; 2]; 2],
    color: [u8; 4],
}

impl CircleSquareCutout {
    pub fn from_drag(canvas: Rect, start: Pos2, end: Pos2, color: [u8; 4]) -> Self {
        let selection = Rect::from_two_pos(start, end);
        let diameter = selection.width().min(selection.height());

        Self::from_center(canvas, selection.center(), diameter, color)
    }

    pub fn from_center(canvas: Rect, center: Pos2, diameter: f32, color: [u8; 4]) -> Self {
        let diameter = diameter.clamp(1.0, canvas.width().min(canvas.height()));
        let radius = diameter / 2.0;
        let center = Pos2::new(
            center
                .x
                .clamp(canvas.left() + radius, canvas.right() - radius),
            center
                .y
                .clamp(canvas.top() + radius, canvas.bottom() - radius),
        );
        let top_left = Pos2::new(center.x - radius, center.y - radius);
        let bottom_right = Pos2::new(center.x + radius, center.y + radius);

        Self {
            bounds: [normalize(canvas, top_left), normalize(canvas, bottom_right)],
            color,
        }
    }

    pub fn get_region(&self, canvas: Rect) -> Rect {
        let point = |position: [f32; 2]| {
            Pos2::new(
                canvas.left() + position[0] * canvas.width(),
                canvas.top() + position[1] * canvas.height(),
            )
        };

        Rect::from_two_pos(point(self.bounds[0]), point(self.bounds[1]))
    }

    pub fn show(&self, painter: &Painter, canvas: Rect) {
        let region = self.get_region(canvas);
        let diameter = region.width().min(region.height());
        if diameter <= 0.0 {
            return;
        }

        let center = region.center();
        painter.circle_filled(
            center,
            diameter / 2.0,
            Color32::from_rgba_unmultiplied(
                self.color[0],
                self.color[1],
                self.color[2],
                self.color[3],
            ),
        );
        painter.rect_filled(
            Rect::from_center_size(center, Vec2::splat(diameter * 0.64)),
            0.0,
            Color32::WHITE,
        );
    }
}

fn normalize(canvas: Rect, point: Pos2) -> [f32; 2] {
    [
        ((point.x - canvas.left()) / canvas.width()).clamp(0.0, 1.0),
        ((point.y - canvas.top()) / canvas.height()).clamp(0.0, 1.0),
    ]
}

#[cfg(test)]
mod tests {
    use eframe::egui::{Pos2, Rect, Vec2};

    use super::CircleSquareCutout;

    #[test]
    fn drag_creates_a_circle_inscribed_in_the_selection() {
        let canvas = Rect::from_min_size(Pos2::new(0.0, 0.0), Vec2::new(200.0, 100.0));
        let figure = CircleSquareCutout::from_drag(
            canvas,
            Pos2::new(20.0, 10.0),
            Pos2::new(120.0, 80.0),
            [218, 66, 66, 255],
        );

        let region = figure.get_region(canvas);
        assert!((region.width() - 70.0).abs() < 0.001);
        assert!((region.height() - 70.0).abs() < 0.001);
        assert_eq!(region.center(), Pos2::new(70.0, 45.0));
    }

    #[test]
    fn figure_is_kept_inside_the_canvas() {
        let canvas = Rect::from_min_size(Pos2::new(0.0, 0.0), Vec2::splat(100.0));
        let figure = CircleSquareCutout::from_center(canvas, Pos2::new(0.0, 0.0), 40.0, [0; 4]);

        assert_eq!(
            figure.get_region(canvas),
            Rect::from_min_size(Pos2::ZERO, Vec2::splat(40.0))
        );
    }
}
