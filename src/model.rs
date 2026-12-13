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
}

#[cfg(test)]
mod tests {
    use super::{Pattern, Project, Stroke};

    #[test]
    fn project_round_trips_through_json() {
        let project = Project {
            strokes: vec![Stroke {
                points: vec![[0.1, 0.2], [0.8, 0.9]],
                pattern: Pattern::Crosshatch,
                color: [30, 120, 210, 255],
                width: 4.0,
            }],
        };

        let json = serde_json::to_string(&project).unwrap();
        let decoded: Project = serde_json::from_str(&json).unwrap();

        assert_eq!(decoded, project);
    }
}
