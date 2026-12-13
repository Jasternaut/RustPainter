use eframe::egui::{Color32, Painter, Pos2, Rect, Stroke, Vec2};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Polygon {
    points: Vec<[f32; 2]>,
    color: [u8; 4],
}

impl Polygon {
    pub fn new(mut points: Vec<[f32; 2]>, color: [u8; 4]) -> Option<Self> {
        if points
            .iter()
            .any(|point| !point[0].is_finite() || !point[1].is_finite())
        {
            return None;
        }

        points.dedup_by(|left, right| {
            (left[0] - right[0]).abs() < f32::EPSILON && (left[1] - right[1]).abs() < f32::EPSILON
        });
        if points.len() > 2
            && points
                .first()
                .zip(points.last())
                .is_some_and(|(first, last)| {
                    (first[0] - last[0]).abs() < f32::EPSILON
                        && (first[1] - last[1]).abs() < f32::EPSILON
                })
        {
            points.pop();
        }
        if points.len() < 3 || signed_area(&points).abs() <= f32::EPSILON {
            return None;
        }

        Some(Self { points, color })
    }

    #[cfg(test)]
    pub fn contains(&self, point: [f32; 2]) -> bool {
        if self.points.len() < 3 || !point[0].is_finite() || !point[1].is_finite() {
            return false;
        }

        let mut inside = false;
        let mut previous = self.points.len() - 1;
        for current in 0..self.points.len() {
            let [x1, y1] = self.points[current];
            let [x2, y2] = self.points[previous];
            if (y1 > point[1]) != (y2 > point[1])
                && point[0] < (x2 - x1) * (point[1] - y1) / (y2 - y1) + x1
            {
                inside = !inside;
            }
            previous = current;
        }
        inside
    }

    pub fn transform(&mut self, canvas_size: Vec2, angle_degrees: f32, dx: f32, dy: f32) {
        if self.points.is_empty()
            || canvas_size.x <= 0.0
            || canvas_size.y <= 0.0
            || !angle_degrees.is_finite()
            || !dx.is_finite()
            || !dy.is_finite()
        {
            return;
        }

        let center = self.points.iter().fold(Vec2::ZERO, |sum, point| {
            sum + Vec2::new(point[0] * canvas_size.x, point[1] * canvas_size.y)
        }) / self.points.len() as f32;
        let radians = angle_degrees.to_radians();
        let (sin, cos) = radians.sin_cos();

        for point in &mut self.points {
            let relative = Vec2::new(point[0] * canvas_size.x, point[1] * canvas_size.y) - center;
            let rotated = Vec2::new(
                relative.x * cos - relative.y * sin,
                relative.x * sin + relative.y * cos,
            ) + center
                + Vec2::new(dx, dy);
            point[0] = rotated.x / canvas_size.x;
            point[1] = rotated.y / canvas_size.y;
        }
    }

    pub fn show(&self, painter: &Painter, canvas: Rect, selected: bool) {
        if self.points.len() < 3 || canvas.width() <= 0.0 || canvas.height() <= 0.0 {
            return;
        }

        let screen_points = self
            .points
            .iter()
            .map(|point| {
                Pos2::new(
                    canvas.left() + point[0] * canvas.width(),
                    canvas.top() + point[1] * canvas.height(),
                )
            })
            .collect::<Vec<_>>();
        if screen_points
            .iter()
            .any(|point| !point.x.is_finite() || !point.y.is_finite())
        {
            return;
        }

        self.fill(painter, canvas, &screen_points);

        let outline = if selected {
            Color32::from_rgb(39, 111, 220)
        } else {
            Color32::from_rgb(
                (self.color[0] as f32 * 0.65) as u8,
                (self.color[1] as f32 * 0.65) as u8,
                (self.color[2] as f32 * 0.65) as u8,
            )
        };
        let stroke = Stroke::new(if selected { 3.0_f32 } else { 1.5_f32 }, outline);
        for index in 0..screen_points.len() {
            painter.line_segment(
                [
                    screen_points[index],
                    screen_points[(index + 1) % screen_points.len()],
                ],
                stroke,
            );
        }
    }

    fn fill(&self, painter: &Painter, canvas: Rect, points: &[Pos2]) {
        let min_y = points
            .iter()
            .map(|point| point.y)
            .fold(f32::INFINITY, f32::min)
            .max(canvas.top())
            .floor() as i32;
        let max_y = points
            .iter()
            .map(|point| point.y)
            .fold(f32::NEG_INFINITY, f32::max)
            .min(canvas.bottom())
            .ceil() as i32;
        let fill = Color32::from_rgba_unmultiplied(
            self.color[0],
            self.color[1],
            self.color[2],
            self.color[3],
        );

        for y in min_y..max_y {
            let scan_y = y as f32 + 0.5;
            let mut intersections = Vec::new();
            let mut previous = points.len() - 1;
            for current in 0..points.len() {
                let start = points[current];
                let end = points[previous];
                if (start.y <= scan_y && end.y > scan_y) || (end.y <= scan_y && start.y > scan_y) {
                    let x = start.x + (scan_y - start.y) * (end.x - start.x) / (end.y - start.y);
                    intersections.push(x);
                }
                previous = current;
            }
            intersections.sort_by(f32::total_cmp);

            for pair in intersections.as_chunks::<2>().0 {
                let left = pair[0].max(canvas.left());
                let right = pair[1].min(canvas.right());
                if left < right {
                    painter.rect_filled(
                        Rect::from_min_max(
                            Pos2::new(left, y as f32),
                            Pos2::new(right, (y + 1) as f32),
                        ),
                        0.0,
                        fill,
                    );
                }
            }
        }
    }
}

fn signed_area(points: &[[f32; 2]]) -> f32 {
    if points.len() < 3 {
        return 0.0;
    }

    let mut twice_area = 0.0;
    for index in 0..points.len() {
        let current = points[index];
        let next = points[(index + 1) % points.len()];
        twice_area += current[0] * next[1] - next[0] * current[1];
    }
    twice_area / 2.0
}

#[cfg(test)]
mod tests {
    use eframe::egui::Vec2;

    use super::Polygon;

    fn square() -> Polygon {
        Polygon::new(
            vec![[0.25, 0.25], [0.75, 0.25], [0.75, 0.75], [0.25, 0.75]],
            [218, 66, 66, 255],
        )
        .unwrap()
    }

    #[test]
    fn rejects_polygons_with_fewer_than_three_non_collinear_points() {
        assert!(Polygon::new(vec![[0.0, 0.0], [1.0, 1.0]], [0; 4]).is_none());
        assert!(Polygon::new(vec![[0.0, 0.0], [0.5, 0.5], [1.0, 1.0]], [0; 4]).is_none());
    }

    #[test]
    fn contains_points_inside_but_not_outside_the_shape() {
        let polygon = square();

        assert!(polygon.contains([0.5, 0.5]));
        assert!(!polygon.contains([0.1, 0.5]));
    }

    #[test]
    fn contains_points_in_the_arms_but_not_the_notch_of_a_concave_polygon() {
        let polygon = Polygon::new(
            vec![
                [0.1, 0.1],
                [0.9, 0.1],
                [0.9, 0.4],
                [0.4, 0.4],
                [0.4, 0.9],
                [0.1, 0.9],
            ],
            [218, 66, 66, 255],
        )
        .unwrap();

        assert!(polygon.contains([0.2, 0.7]));
        assert!(!polygon.contains([0.7, 0.7]));
    }

    #[test]
    fn rotates_around_its_center_then_applies_pixel_translation() {
        let mut polygon = square();
        polygon.transform(Vec2::new(200.0, 100.0), 90.0, 10.0, -5.0);

        let center = polygon.points.iter().fold(Vec2::ZERO, |sum, point| {
            sum + Vec2::new(point[0] * 200.0, point[1] * 100.0)
        }) / polygon.points.len() as f32;
        assert!((center.x - 110.0).abs() < 0.001);
        assert!((center.y - 45.0).abs() < 0.001);
    }
}
