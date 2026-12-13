use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Pattern {
    #[default]
    Solid,
    Dots,
    Dashed,
    Crosshatch,
}

impl Pattern {
    pub const ALL: [Self; 4] = [Self::Solid, Self::Dots, Self::Dashed, Self::Crosshatch];

    pub fn label(self) -> &'static str {
        match self {
            Self::Solid => "Сплошная",
            Self::Dots => "Точки",
            Self::Dashed => "Штриховая",
            Self::Crosshatch => "Крестики",
        }
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Stroke {
    pub points: Vec<[f32; 2]>,
    pub pattern: Pattern,
    pub color: [u8; 4],
    pub width: f32,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct Project {
    pub strokes: Vec<Stroke>,
    #[serde(default)]
    pub lab1_figures: Vec<crate::lab1::CircleSquareCutout>,
    #[serde(default)]
    pub lab2_polygons: Vec<crate::lab2::Polygon>,
    #[serde(default)]
    pub lab3_splines: Vec<crate::lab3::Spline>,
    #[serde(default)]
    pub lab4_rasters: Vec<crate::lab4::RasterImage>,
    #[serde(default)]
    pub raster_brushes: Vec<crate::lab4::RasterBrush>,
}

#[cfg(test)]
mod tests {
    use eframe::egui::{Pos2, Rect, Vec2};

    use crate::lab1::CircleSquareCutout;

    use super::{Pattern, Project, Stroke};

    #[test]
    fn project_round_trips_through_json() {
        let canvas = Rect::from_min_size(Pos2::ZERO, Vec2::splat(100.0));
        let project = Project {
            strokes: vec![Stroke {
                points: vec![[0.1, 0.2], [0.8, 0.9]],
                pattern: Pattern::Crosshatch,
                color: [30, 120, 210, 255],
                width: 4.0,
            }],
            lab1_figures: vec![CircleSquareCutout::from_drag(
                canvas,
                Pos2::new(10.0, 10.0),
                Pos2::new(80.0, 80.0),
                [218, 66, 66, 255],
            )],
            lab2_polygons: vec![
                crate::lab2::Polygon::new(
                    vec![[0.1, 0.1], [0.5, 0.1], [0.5, 0.5]],
                    [30, 120, 210, 255],
                )
                .unwrap(),
            ],
            lab3_splines: vec![
                crate::lab3::Spline::new(
                    vec![[0.2, 0.2], [0.8, 0.2], [0.5, 0.8]],
                    [147, 83, 190, 255],
                )
                .unwrap(),
            ],
            lab4_rasters: vec![
                crate::lab4::RasterImage::patterned_polygon(
                    vec![[0.1, 0.1], [0.5, 0.1], [0.3, 0.5]],
                    [100, 100],
                    &crate::lab4::RasterBrush::built_ins()[0],
                    [25, 155, 170, 255],
                )
                .unwrap(),
            ],
            raster_brushes: vec![
                crate::lab4::RasterBrush::new(
                    "custom".to_owned(),
                    crate::lab4::RasterBitmap::new(1, 1, vec![1, 2, 3, 255]).unwrap(),
                )
                .unwrap(),
            ],
        };

        let json = serde_json::to_string(&project).unwrap();
        let decoded: Project = serde_json::from_str(&json).unwrap();

        assert_eq!(decoded, project);
    }

    #[test]
    fn project_without_lab1_figures_still_loads() {
        let decoded: Project = serde_json::from_str(r#"{"strokes":[]}"#).unwrap();

        assert!(decoded.lab1_figures.is_empty());
        assert!(decoded.lab2_polygons.is_empty());
        assert!(decoded.lab3_splines.is_empty());
        assert!(decoded.lab4_rasters.is_empty());
        assert!(decoded.raster_brushes.is_empty());
    }
}
