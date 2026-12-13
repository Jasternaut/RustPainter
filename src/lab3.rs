use eframe::egui::{Color32, Painter, Pos2, Rect, Stroke};
use serde::{Deserialize, Serialize};

const SAMPLES_PER_SEGMENT: usize = 16;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Spline {
    points: Vec<[f32; 2]>,
    color: [u8; 4],
}

impl Spline {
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
        if points.len() < 3 {
            return None;
        }

        Some(Self { points, color })
    }

    pub fn show(&self, painter: &Painter, canvas: Rect) {
        if self.points.len() < 3 || canvas.width() <= 0.0 || canvas.height() <= 0.0 {
            return;
        }

        let points = self.sampled_points();
        if points
            .iter()
            .any(|point| !point[0].is_finite() || !point[1].is_finite())
        {
            return;
        }

        let screen_points = points
            .iter()
            .map(|point| {
                Pos2::new(
                    canvas.left() + point[0] * canvas.width(),
                    canvas.top() + point[1] * canvas.height(),
                )
            })
            .collect::<Vec<_>>();
        let color = Color32::from_rgba_unmultiplied(
            self.color[0],
            self.color[1],
            self.color[2],
            self.color[3],
        );
        let stroke = Stroke::new(2.5_f32, color);

        for pair in screen_points.windows(2) {
            painter.line_segment([pair[0], pair[1]], stroke);
        }
    }

    fn sampled_points(&self) -> Vec<[f32; 2]> {
        let mut sampled = Vec::with_capacity(self.points.len() * SAMPLES_PER_SEGMENT + 1);
        for index in 0..self.points.len() {
            let previous = self.points[(index + self.points.len() - 1) % self.points.len()];
            let start = self.points[index];
            let end = self.points[(index + 1) % self.points.len()];
            let next = self.points[(index + 2) % self.points.len()];

            for step in 0..SAMPLES_PER_SEGMENT {
                let t = step as f32 / SAMPLES_PER_SEGMENT as f32;
                sampled.push(catmull_rom(previous, start, end, next, t));
            }
        }
        sampled.push(sampled[0]);
        sampled
    }
}

fn catmull_rom(
    previous: [f32; 2],
    start: [f32; 2],
    end: [f32; 2],
    next: [f32; 2],
    t: f32,
) -> [f32; 2] {
    let t_squared = t * t;
    let t_cubed = t_squared * t;
    let mut point = [0.0; 2];

    for axis in 0..2 {
        point[axis] = 0.5
            * (2.0 * start[axis]
                + (-previous[axis] + end[axis]) * t
                + (2.0 * previous[axis] - 5.0 * start[axis] + 4.0 * end[axis] - next[axis])
                    * t_squared
                + (-previous[axis] + 3.0 * start[axis] - 3.0 * end[axis] + next[axis]) * t_cubed);
    }

    point
}

#[cfg(test)]
mod tests {
    use super::{SAMPLES_PER_SEGMENT, Spline};

    #[test]
    fn rejects_too_few_or_non_finite_points() {
        assert!(Spline::new(vec![[0.0, 0.0], [1.0, 1.0]], [0; 4]).is_none());
        assert!(Spline::new(vec![[0.0, 0.0], [f32::NAN, 1.0], [1.0, 0.0]], [0; 4]).is_none());
    }

    #[test]
    fn samples_a_closed_curve_through_every_anchor_point() {
        let anchors = vec![[0.2, 0.2], [0.8, 0.2], [0.5, 0.8]];
        let spline = Spline::new(anchors.clone(), [147, 83, 190, 255]).unwrap();
        let sampled = spline.sampled_points();

        assert_eq!(sampled.len(), anchors.len() * SAMPLES_PER_SEGMENT + 1);
        assert_eq!(sampled.first(), sampled.last());
        for (index, anchor) in anchors.iter().enumerate() {
            assert_eq!(sampled[index * SAMPLES_PER_SEGMENT], *anchor);
        }
    }

    #[test]
    fn removes_repeated_adjacent_and_closing_anchor_points() {
        let spline = Spline::new(
            vec![[0.2, 0.2], [0.2, 0.2], [0.8, 0.2], [0.5, 0.8], [0.2, 0.2]],
            [0; 4],
        )
        .unwrap();

        assert_eq!(spline.points, vec![[0.2, 0.2], [0.8, 0.2], [0.5, 0.8]]);
    }
}
