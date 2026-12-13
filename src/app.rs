use std::fs::File;
use std::io::{BufReader, BufWriter, Write};
use std::path::PathBuf;

use eframe::egui::{self, Color32, Pos2, Rect, Sense, Vec2};
use rfd::FileDialog;

use crate::lab1::CircleSquareCutout;
use crate::lab2::Polygon;
use crate::lab3::Spline;
use crate::lab4::{BUILTIN_BRUSH_COUNT, RasterBitmap, RasterBrush, RasterImage};
use crate::model::{Pattern, Project, Stroke as BrushStroke};

const INK_COLORS: [[u8; 4]; 8] = [
    [35, 40, 48, 255],
    [218, 66, 66, 255],
    [49, 112, 220, 255],
    [36, 155, 105, 255],
    [240, 160, 45, 255],
    [147, 83, 190, 255],
    [25, 155, 170, 255],
    [245, 245, 245, 255],
];

pub struct PainterApp {
    project: Project,
    selected_pattern: Pattern,
    selected_color: [u8; 4],
    eraser_active: bool,
    lab1_tool_active: bool,
    lab2_polygon_tool_active: bool,
    lab3_spline_tool_active: bool,
    lab4_image_tool_active: bool,
    lab4_fill_tool_active: bool,
    selected_raster_brush: usize,
    fill_dialog_open: bool,
    fill_dialog_selection: usize,
    fill_dialog_brushes: Option<Vec<RasterBrush>>,
    active_stroke: Option<BrushStroke>,
    active_figure_start: Option<Pos2>,
    active_figure: Option<CircleSquareCutout>,
    active_polygon_points: Vec<[f32; 2]>,
    active_spline_points: Vec<[f32; 2]>,
    active_fill_points: Vec<[f32; 2]>,
    active_raster_start: Option<Pos2>,
    pending_raster: Option<RasterBitmap>,
    pending_raster_texture: Option<egui::TextureHandle>,
    raster_textures: Vec<Option<egui::TextureHandle>>,
    selected_polygon: Option<usize>,
    polygon_rotation_degrees: f32,
    polygon_shift_x: f32,
    polygon_shift_y: f32,
    canvas_size: Vec2,
    current_file: Option<PathBuf>,
    status: String,
}

impl Default for PainterApp {
    fn default() -> Self {
        Self {
            project: Project::default(),
            selected_pattern: Pattern::Solid,
            selected_color: INK_COLORS[0],
            eraser_active: false,
            lab1_tool_active: false,
            lab2_polygon_tool_active: false,
            lab3_spline_tool_active: false,
            lab4_image_tool_active: false,
            lab4_fill_tool_active: false,
            selected_raster_brush: 0,
            fill_dialog_open: false,
            fill_dialog_selection: 0,
            fill_dialog_brushes: None,
            active_stroke: None,
            active_figure_start: None,
            active_figure: None,
            active_polygon_points: Vec::new(),
            active_spline_points: Vec::new(),
            active_fill_points: Vec::new(),
            active_raster_start: None,
            pending_raster: None,
            pending_raster_texture: None,
            raster_textures: Vec::new(),
            selected_polygon: None,
            polygon_rotation_degrees: 0.0,
            polygon_shift_x: 0.0,
            polygon_shift_y: 0.0,
            canvas_size: Vec2::splat(1.0),
            current_file: None,
            status: "Готово к рисованию".to_owned(),
        }
    }
}

impl eframe::App for PainterApp {
    fn update(&mut self, context: &egui::Context, _frame: &mut eframe::Frame) {
        self.show_toolbar(context);
        self.show_pattern_palette(context);
        self.show_raster_fill_settings(context);
        self.show_status(context);
        self.show_canvas(context);
    }
}

impl PainterApp {
    fn show_toolbar(&mut self, context: &egui::Context) {
        egui::TopBottomPanel::top("toolbar")
            .frame(
                egui::Frame::new()
                    .fill(Color32::from_rgb(37, 40, 47))
                    .inner_margin(10.0),
            )
            .show(context, |ui| {
                ui.horizontal(|ui| {
                    ui.heading("RustPainter");
                    ui.separator();

                    if ui.button("Новый проект").clicked() {
                        self.new_project();
                    }
                    if ui.button("Открыть").clicked() {
                        self.open_project();
                    }
                    if ui.button("Сохранить").clicked() {
                        self.save_project();
                    }
                    if ui.button("Импорт изображения").clicked() {
                        self.load_raster_image(context);
                    }
                    if ui.button("Очистить холст").clicked() {
                        self.clear_canvas();
                    }
                    ui.separator();
                    let file_name = self
                        .current_file
                        .as_ref()
                        .and_then(|path| path.file_name())
                        .and_then(|name| name.to_str())
                        .unwrap_or("Без названия");
                    ui.label(egui::RichText::new(file_name).color(Color32::LIGHT_GRAY));
                });
            });
    }

    fn show_pattern_palette(&mut self, context: &egui::Context) {
        egui::SidePanel::left("pattern_palette")
            .default_width(190.0)
            .resizable(false)
            .frame(
                egui::Frame::new()
                    .fill(Color32::from_rgb(43, 46, 54))
                    .inner_margin(14.0),
            )
            .show(context, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                ui.heading("Инструменты");
                ui.add_space(8.0);

                egui::Frame::new()
                    .fill(Color32::from_rgb(37, 40, 47))
                    .corner_radius(10.0)
                    .inner_margin(8.0)
                    .show(ui, |ui| {
                for pattern in Pattern::ALL {
                    let response = pattern_button(
                        ui,
                        pattern,
                        self.selected_pattern == pattern,
                    );
                    if response.clicked() {
                        self.selected_pattern = pattern;
                        self.eraser_active = false;
                        self.lab1_tool_active = false;
                        self.lab2_polygon_tool_active = false;
                        self.lab3_spline_tool_active = false;
                        self.lab4_image_tool_active = false;
                        self.lab4_fill_tool_active = false;
                        self.active_polygon_points.clear();
                        self.active_spline_points.clear();
                        self.active_fill_points.clear();
                        self.active_raster_start = None;
                        self.selected_polygon = None;
                    }
                }

                let response = eraser_tool_button(ui, self.eraser_active);
                if response.clicked() {
                    self.eraser_active = !self.eraser_active;
                    self.lab1_tool_active = false;
                    self.lab2_polygon_tool_active = false;
                    self.lab3_spline_tool_active = false;
                    self.lab4_image_tool_active = false;
                    self.lab4_fill_tool_active = false;
                    self.active_polygon_points.clear();
                    self.active_spline_points.clear();
                    self.active_fill_points.clear();
                    self.active_raster_start = None;
                    self.selected_polygon = None;
                    self.status = if self.eraser_active {
                        "Стёрка включена".to_owned()
                    } else {
                        "Стёрка выключена".to_owned()
                    };
                }

                ui.add_space(8.0);
                let response = polygon_tool_button(
                    ui,
                    self.lab2_polygon_tool_active,
                    self.selected_color,
                );
                if response.clicked() {
                    self.lab2_polygon_tool_active = true;
                    self.lab1_tool_active = false;
                    self.lab3_spline_tool_active = false;
                    self.lab4_image_tool_active = false;
                    self.lab4_fill_tool_active = false;
                    self.eraser_active = false;
                    self.active_polygon_points.clear();
                    self.active_spline_points.clear();
                    self.active_fill_points.clear();
                    self.active_raster_start = None;
                    self.selected_polygon = None;
                    self.status = "Щёлкните на холсте, чтобы добавить вершины полигона".to_owned();
                }

                let response = spline_tool_button(
                    ui,
                    self.lab3_spline_tool_active,
                    self.selected_color,
                )
                .on_hover_text("Замкнутая сплайновая кривая");
                if response.clicked() {
                    self.lab3_spline_tool_active = true;
                    self.lab1_tool_active = false;
                    self.lab2_polygon_tool_active = false;
                    self.lab4_image_tool_active = false;
                    self.lab4_fill_tool_active = false;
                    self.eraser_active = false;
                    self.active_polygon_points.clear();
                    self.active_spline_points.clear();
                    self.active_fill_points.clear();
                    self.active_raster_start = None;
                    self.selected_polygon = None;
                    self.status = "Щёлкните на холсте, чтобы добавить опорные точки сплайна".to_owned();
                }

                let response = shape_tool_button(ui, self.lab1_tool_active, self.selected_color)
                    .on_hover_text("Круг с квадратным вырезом");
                if response.clicked() {
                    self.lab1_tool_active = true;
                    self.lab2_polygon_tool_active = false;
                    self.lab3_spline_tool_active = false;
                    self.lab4_image_tool_active = false;
                    self.lab4_fill_tool_active = false;
                    self.eraser_active = false;
                    self.active_polygon_points.clear();
                    self.active_spline_points.clear();
                    self.active_fill_points.clear();
                    self.active_raster_start = None;
                    self.selected_polygon = None;
                }

                let response = raster_tool_button(ui, self.lab4_image_tool_active)
                    .on_hover_text("Импортировать, разместить и масштабировать изображение");
                if response.clicked() {
                    self.lab4_image_tool_active = true;
                    self.lab1_tool_active = false;
                    self.lab2_polygon_tool_active = false;
                    self.lab3_spline_tool_active = false;
                    self.lab4_fill_tool_active = false;
                    self.eraser_active = false;
                    self.active_polygon_points.clear();
                    self.active_spline_points.clear();
                    self.active_fill_points.clear();
                    self.active_raster_start = None;
                    self.selected_polygon = None;
                    self.status = if self.pending_raster.is_some() {
                        "Перетащите мышь по холсту, чтобы разместить изображение".to_owned()
                    } else {
                        "Сначала импортируйте изображение с панели инструментов".to_owned()
                    };
                }

                ui.horizontal(|ui| {
                    let fill_width = (ui.available_width() - 40.0).max(0.0);
                    let response = raster_fill_tool_button(
                        ui,
                        self.lab4_fill_tool_active,
                        fill_width,
                    )
                    .on_hover_text("Залить замкнутый контур выбранным растром");
                if response.clicked() {
                    self.lab4_fill_tool_active = true;
                    self.lab1_tool_active = false;
                    self.lab2_polygon_tool_active = false;
                    self.lab3_spline_tool_active = false;
                    self.lab4_image_tool_active = false;
                    self.eraser_active = false;
                    self.active_polygon_points.clear();
                    self.active_spline_points.clear();
                    self.active_fill_points.clear();
                    self.active_raster_start = None;
                    self.selected_polygon = None;
                    self.status = "Щёлкните на холсте, чтобы задать вершины контура заливки".to_owned();
                }
                    if ui
                        .add_sized([32.0, 40.0], egui::Button::new("⚙"))
                        .on_hover_text("Параметры заливки")
                        .clicked()
                    {
                        self.open_raster_fill_settings();
                    }
                });
                    });

                if self.lab2_polygon_tool_active {
                    ui.add_space(6.0);
                    if ui
                        .add_enabled(
                            self.active_polygon_points.len() >= 3,
                            egui::Button::new("Завершить полигон"),
                        )
                        .clicked()
                    {
                        self.finish_polygon();
                    }
                    ui.label("Добавляйте вершины щелчками по холсту.");
                }
                if self.lab3_spline_tool_active {
                    ui.add_space(6.0);
                    if ui
                        .add_enabled(
                            self.active_spline_points.len() >= 3,
                            egui::Button::new("Завершить сплайн"),
                        )
                        .clicked()
                    {
                        self.finish_spline();
                    }
                    ui.label("Добавьте не менее трёх опорных точек; контур замкнётся автоматически.");
                }
                if self.lab4_fill_tool_active {
                    ui.add_space(6.0);
                    if ui
                        .add_enabled(
                            self.active_fill_points.len() >= 3,
                            egui::Button::new("Залить контур"),
                        )
                        .clicked()
                    {
                        self.finish_raster_fill();
                    }
                    ui.label("Добавьте не менее трёх вершин, затем примените пиксельную заливку.");
                }

                ui.add_space(12.0);
                egui::Frame::new()
                    .fill(Color32::from_rgb(37, 40, 47))
                    .corner_radius(10.0)
                    .inner_margin(8.0)
                    .show(ui, |ui| {
                        ui.heading("Цвет");
                        ui.add_space(8.0);
                        for row in INK_COLORS.chunks(4) {
                            ui.horizontal(|ui| {
                                for color in row {
                                    let selected = self.selected_color == *color;
                                    let response = ui.add(
                                        egui::Button::new(if selected { "●" } else { " " })
                                            .fill(color32(*color))
                                            .min_size(Vec2::splat(30.0)),
                                    );
                                    if response.clicked() {
                                        self.selected_color = *color;
                                    }
                                }
                            });
                        }
                    });

                if !self.project.lab2_polygons.is_empty() {
                    ui.add_space(16.0);
                    ui.heading("Полигоны");
                    for index in 0..self.project.lab2_polygons.len() {
                        if ui
                            .selectable_label(
                                self.selected_polygon == Some(index),
                                format!("Полигон {}", index + 1),
                            )
                            .clicked()
                        {
                            self.selected_polygon = Some(index);
                            self.lab1_tool_active = false;
                            self.lab2_polygon_tool_active = false;
                            self.lab3_spline_tool_active = false;
                            self.lab4_image_tool_active = false;
                            self.lab4_fill_tool_active = false;
                            self.eraser_active = false;
                            self.active_polygon_points.clear();
                            self.active_spline_points.clear();
                            self.active_fill_points.clear();
                            self.active_raster_start = None;
                        }
                    }
                }

                if let Some(index) = self
                    .selected_polygon
                    .filter(|index| *index < self.project.lab2_polygons.len())
                {
                    ui.add_space(12.0);
                    ui.heading("Поворот и перенос");
                    ui.label("Угол");
                    ui.add(
                        egui::DragValue::new(&mut self.polygon_rotation_degrees)
                            .speed(1.0)
                            .suffix("°"),
                    );
                    ui.label("Смещение X");
                    ui.add(
                        egui::DragValue::new(&mut self.polygon_shift_x)
                            .speed(1.0)
                            .suffix(" px"),
                    );
                    ui.label("Смещение Y");
                    ui.add(
                        egui::DragValue::new(&mut self.polygon_shift_y)
                            .speed(1.0)
                            .suffix(" px"),
                    );
                    if ui.button("Применить преобразование").clicked() {
                        self.project.lab2_polygons[index].transform(
                            self.canvas_size,
                            self.polygon_rotation_degrees,
                            self.polygon_shift_x,
                            self.polygon_shift_y,
                        );
                        self.status = "Преобразование полигона применено".to_owned();
                        self.polygon_rotation_degrees = 0.0;
                        self.polygon_shift_x = 0.0;
                        self.polygon_shift_y = 0.0;
                    }
                }

                ui.add_space(20.0);
                ui.label(if self.lab1_tool_active {
                    "Перетащите мышь, чтобы задать размер фигуры; щелчок добавит фигуру стандартного размера."
                } else if self.lab2_polygon_tool_active {
                    "Добавьте не менее трёх вершин и завершите полигон кнопкой выше."
                } else if self.lab3_spline_tool_active {
                    "Добавьте не менее трёх опорных точек и завершите сплайн кнопкой выше."
                } else if self.lab4_image_tool_active {
                    "Импортируйте изображение и перетащите мышь по холсту, чтобы задать его размер."
                } else if self.lab4_fill_tool_active {
                    "Задайте вершины замкнутого контура и нажмите «Залить контур»."
                } else {
                    "Зажмите левую кнопку мыши и ведите курсор по холсту."
                });
                });
            });
    }

    fn show_status(&self, context: &egui::Context) {
        egui::TopBottomPanel::bottom("status_bar")
            .frame(
                egui::Frame::new()
                    .fill(Color32::from_rgb(37, 40, 47))
                    .inner_margin(8.0),
            )
            .show(context, |ui| {
                ui.horizontal(|ui| {
                    ui.label(&self.status);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(format!(
                            "Штрихов: {} · фигур: {} · полигонов: {} · сплайнов: {} · растров: {}",
                            self.project.strokes.len(),
                            self.project.lab1_figures.len()
                                + self.project.lab2_polygons.len()
                                + self.project.lab3_splines.len(),
                            self.project.lab2_polygons.len(),
                            self.project.lab3_splines.len(),
                            self.project.lab4_rasters.len()
                        ));
                    });
                });
            });
    }

    fn show_canvas(&mut self, context: &egui::Context) {
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(Color32::from_rgb(31, 33, 39))
                    .inner_margin(16.0),
            )
            .show(context, |ui| {
                let canvas_size = ui.available_size();
                let (canvas_rect, response) =
                    ui.allocate_exact_size(canvas_size, Sense::click_and_drag());
                self.canvas_size = canvas_rect.size();
                while self.raster_textures.len() < self.project.lab4_rasters.len() {
                    let index = self.raster_textures.len();
                    let texture =
                        self.project.lab4_rasters[index]
                            .bitmap()
                            .color_image()
                            .map(|image| {
                                context.load_texture(
                                    format!("project-raster-{index}"),
                                    image,
                                    egui::TextureOptions::LINEAR,
                                )
                            });
                    self.raster_textures.push(texture);
                }
                let painter = ui.painter_at(canvas_rect);

                painter.rect_filled(canvas_rect, 6.0, Color32::WHITE);
                painter.rect_stroke(
                    canvas_rect,
                    6.0,
                    egui::Stroke::new(1.0_f32, Color32::from_rgb(120, 125, 135)),
                    egui::StrokeKind::Inside,
                );

                if self.lab1_tool_active {
                    if response.drag_started() {
                        let position = response
                            .interact_pointer_pos()
                            .unwrap_or(canvas_rect.center());
                        self.active_figure_start = Some(position);
                        self.active_figure = Some(CircleSquareCutout::from_drag(
                            canvas_rect,
                            position,
                            position,
                            self.selected_color,
                        ));
                    }

                    if response.dragged()
                        && let (Some(start), Some(position)) =
                            (self.active_figure_start, response.interact_pointer_pos())
                    {
                        self.active_figure = Some(CircleSquareCutout::from_drag(
                            canvas_rect,
                            start,
                            position,
                            self.selected_color,
                        ));
                    }

                    let mut finished_drag = false;
                    if response.drag_stopped() {
                        self.active_figure_start = None;
                        if let Some(figure) = self.active_figure.take() {
                            self.project.lab1_figures.push(figure);
                            self.status = "Фигура добавлена".to_owned();
                            finished_drag = true;
                        }
                    }

                    if !finished_drag
                        && response.clicked()
                        && let Some(position) = response.interact_pointer_pos()
                    {
                        self.project
                            .lab1_figures
                            .push(CircleSquareCutout::from_center(
                                canvas_rect,
                                position,
                                48.0,
                                self.selected_color,
                            ));
                        self.status = "Фигура добавлена".to_owned();
                    }
                } else if self.lab2_polygon_tool_active {
                    if response.clicked()
                        && let Some(position) = response.interact_pointer_pos()
                    {
                        self.active_polygon_points
                            .push(normalized_position(canvas_rect, position));
                        self.selected_polygon = None;
                        self.status =
                            format!("Вершин полигона: {}", self.active_polygon_points.len());
                    }
                } else if self.lab3_spline_tool_active {
                    if response.clicked()
                        && let Some(position) = response.interact_pointer_pos()
                    {
                        self.active_spline_points
                            .push(normalized_position(canvas_rect, position));
                        self.selected_polygon = None;
                        self.status =
                            format!("Опорных точек сплайна: {}", self.active_spline_points.len());
                    }
                } else if self.lab4_image_tool_active {
                    if response.drag_started() {
                        self.active_raster_start = response.interact_pointer_pos();
                    }

                    let mut finished_drag = false;
                    if response.drag_stopped() {
                        if let (Some(bitmap), Some(start), Some(end)) = (
                            self.pending_raster.as_ref(),
                            self.active_raster_start,
                            response.interact_pointer_pos(),
                        ) && let Some(image) =
                            RasterImage::from_drag(bitmap.clone(), canvas_rect, start, end)
                        {
                            self.project.lab4_rasters.push(image);
                            self.pending_raster = None;
                            self.pending_raster_texture = None;
                            self.lab4_image_tool_active = false;
                            self.status = "Изображение размещено".to_owned();
                            finished_drag = true;
                        }
                        self.active_raster_start = None;
                    }

                    if !finished_drag
                        && response.clicked()
                        && let (Some(bitmap), Some(position)) = (
                            self.pending_raster.as_ref(),
                            response.interact_pointer_pos(),
                        )
                        && let Some(image) =
                            RasterImage::at_center(bitmap.clone(), canvas_rect, position)
                    {
                        self.project.lab4_rasters.push(image);
                        self.pending_raster = None;
                        self.pending_raster_texture = None;
                        self.lab4_image_tool_active = false;
                        self.active_raster_start = None;
                        self.status = "Изображение размещено".to_owned();
                    }
                } else if self.lab4_fill_tool_active {
                    if response.clicked()
                        && let Some(position) = response.interact_pointer_pos()
                    {
                        self.active_fill_points
                            .push(normalized_position(canvas_rect, position));
                        self.status = format!("Вершин контура: {}", self.active_fill_points.len());
                    }
                } else {
                    if response.drag_started() {
                        let position = response
                            .interact_pointer_pos()
                            .unwrap_or(canvas_rect.center());
                        self.active_stroke = Some(self.create_stroke(canvas_rect, position));
                    }

                    if response.dragged()
                        && let (Some(stroke), Some(position)) =
                            (&mut self.active_stroke, response.interact_pointer_pos())
                    {
                        let point = normalized_position(canvas_rect, position);
                        if stroke.points.last().is_none_or(|last| {
                            let dx = last[0] - point[0];
                            let dy = last[1] - point[1];
                            dx * dx + dy * dy > 0.00001
                        }) {
                            stroke.points.push(point);
                        }
                    }

                    if response.drag_stopped()
                        && let Some(stroke) = self.active_stroke.take()
                    {
                        self.project.strokes.push(stroke);
                    }

                    if response.clicked()
                        && let Some(position) = response.interact_pointer_pos()
                    {
                        self.project
                            .strokes
                            .push(self.create_stroke(canvas_rect, position));
                    }
                }

                for stroke in &self.project.strokes {
                    paint_stroke(&painter, canvas_rect, stroke);
                }
                for figure in &self.project.lab1_figures {
                    figure.show(&painter, canvas_rect);
                }
                for (index, polygon) in self.project.lab2_polygons.iter().enumerate() {
                    polygon.show(&painter, canvas_rect, self.selected_polygon == Some(index));
                }
                for spline in &self.project.lab3_splines {
                    spline.show(&painter, canvas_rect);
                }
                for (image, texture) in self.project.lab4_rasters.iter().zip(&self.raster_textures)
                {
                    if let Some(texture) = texture {
                        image.show(&painter, canvas_rect, texture);
                    }
                }
                if let Some(stroke) = &self.active_stroke {
                    paint_stroke(&painter, canvas_rect, stroke);
                }
                if let Some(figure) = &self.active_figure {
                    figure.show(&painter, canvas_rect);
                }
                if let (Some(start), Some(bitmap), Some(texture)) = (
                    self.active_raster_start,
                    self.pending_raster.as_ref(),
                    self.pending_raster_texture.as_ref(),
                ) && response.hovered()
                    && let Some(end) = response.interact_pointer_pos()
                    && let Some(preview) =
                        RasterImage::from_drag(bitmap.clone(), canvas_rect, start, end)
                {
                    preview.show(&painter, canvas_rect, texture);
                }
                if !self.active_polygon_points.is_empty() {
                    let mut points = self
                        .active_polygon_points
                        .iter()
                        .map(|point| canvas_position(canvas_rect, *point))
                        .collect::<Vec<_>>();
                    if response.hovered()
                        && let Some(position) = response.interact_pointer_pos()
                        && points
                            .last()
                            .is_none_or(|last| last.distance(position) > 2.0)
                    {
                        points.push(position);
                    }
                    for pair in points.windows(2) {
                        painter.line_segment(
                            [pair[0], pair[1]],
                            egui::Stroke::new(1.5_f32, color32(self.selected_color)),
                        );
                    }
                    for point in points.iter().take(self.active_polygon_points.len()) {
                        painter.circle_filled(*point, 3.0, color32(self.selected_color));
                    }
                }
                if !self.active_spline_points.is_empty() {
                    let mut preview_points = self.active_spline_points.clone();
                    let mut screen_points = preview_points
                        .iter()
                        .map(|point| canvas_position(canvas_rect, *point))
                        .collect::<Vec<_>>();
                    if response.hovered()
                        && let Some(position) = response.interact_pointer_pos()
                        && screen_points
                            .last()
                            .is_none_or(|last| last.distance(position) > 2.0)
                    {
                        screen_points.push(position);
                        preview_points.push(normalized_position(canvas_rect, position));
                    }
                    if let Some(spline) = Spline::new(preview_points, self.selected_color) {
                        spline.show(&painter, canvas_rect);
                    } else {
                        for pair in screen_points.windows(2) {
                            painter.line_segment(
                                [pair[0], pair[1]],
                                egui::Stroke::new(1.5_f32, color32(self.selected_color)),
                            );
                        }
                    }
                    for point in screen_points.iter().take(self.active_spline_points.len()) {
                        painter.circle_filled(*point, 3.0, color32(self.selected_color));
                    }
                }
                if !self.active_fill_points.is_empty() {
                    let mut points = self
                        .active_fill_points
                        .iter()
                        .map(|point| canvas_position(canvas_rect, *point))
                        .collect::<Vec<_>>();
                    if response.hovered()
                        && let Some(position) = response.interact_pointer_pos()
                        && points
                            .last()
                            .is_none_or(|last| last.distance(position) > 2.0)
                    {
                        points.push(position);
                    }
                    for pair in points.windows(2) {
                        painter.line_segment(
                            [pair[0], pair[1]],
                            egui::Stroke::new(1.5_f32, color32(self.selected_color)),
                        );
                    }
                    for point in points.iter().take(self.active_fill_points.len()) {
                        painter.circle_filled(*point, 3.0, color32(self.selected_color));
                    }
                }
            });
    }

    fn finish_polygon(&mut self) {
        let points = std::mem::take(&mut self.active_polygon_points);
        if let Some(polygon) = Polygon::new(points.clone(), self.selected_color) {
            self.project.lab2_polygons.push(polygon);
            self.selected_polygon = Some(self.project.lab2_polygons.len() - 1);
            self.status = "Полигон добавлен".to_owned();
        } else {
            self.active_polygon_points = points;
            self.status = "Для полигона нужны три неколлинеарные вершины".to_owned();
        }
    }

    fn finish_spline(&mut self) {
        let points = std::mem::take(&mut self.active_spline_points);
        if let Some(spline) = Spline::new(points.clone(), self.selected_color) {
            self.project.lab3_splines.push(spline);
            self.status = "Сплайн добавлен".to_owned();
        } else {
            self.active_spline_points = points;
            self.status = "Для сплайна нужны три различные опорные точки".to_owned();
        }
    }

    fn open_raster_fill_settings(&mut self) {
        self.fill_dialog_brushes = Some(self.project.raster_brushes.clone());
        self.fill_dialog_selection = self.selected_raster_brush;
        self.fill_dialog_open = true;
    }

    fn show_raster_fill_settings(&mut self, context: &egui::Context) {
        if !self.fill_dialog_open {
            return;
        }

        let built_ins = RasterBrush::built_ins();
        let mut selected = self.fill_dialog_selection;
        let mut add_brush = false;
        let mut remove_brush = false;
        let mut apply = false;
        let mut cancel = false;
        let mut is_open = self.fill_dialog_open;

        egui::Window::new("Параметры заливки")
            .id(egui::Id::new("raster_fill_settings"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(false)
            .default_width(400.0)
            .show(context, |ui| {
                ui.label("Выберите текстуру для заливки контура.");
                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    for (index, brush) in built_ins.iter().enumerate() {
                        if raster_brush_card(ui, brush, selected == index, self.selected_color)
                            .clicked()
                        {
                            selected = index;
                        }
                    }
                    if let Some(brushes) = self.fill_dialog_brushes.as_ref() {
                        for (custom_index, brush) in brushes.iter().enumerate() {
                            let index = BUILTIN_BRUSH_COUNT + custom_index;
                            if raster_brush_card(ui, brush, selected == index, self.selected_color)
                                .clicked()
                            {
                                selected = index;
                            }
                        }
                    }
                });
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button("Добавить из файла…").clicked() {
                        add_brush = true;
                    }
                    let can_remove = selected >= BUILTIN_BRUSH_COUNT
                        && self
                            .fill_dialog_brushes
                            .as_ref()
                            .is_some_and(|brushes| selected - BUILTIN_BRUSH_COUNT < brushes.len());
                    if ui
                        .add_enabled(can_remove, egui::Button::new("Удалить выбранный"))
                        .clicked()
                    {
                        remove_brush = true;
                    }
                });
                ui.separator();
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Применить").clicked() {
                        apply = true;
                    }
                    if ui.button("Отмена").clicked() {
                        cancel = true;
                    }
                });
            });

        self.fill_dialog_selection = selected;
        if remove_brush
            && let Some(brushes) = self.fill_dialog_brushes.as_mut()
            && let Some(index) = selected.checked_sub(BUILTIN_BRUSH_COUNT)
            && index < brushes.len()
        {
            brushes.remove(index);
            self.fill_dialog_selection = selected.min(BUILTIN_BRUSH_COUNT + brushes.len() - 1);
        }
        if add_brush {
            self.add_custom_raster_brush();
        }
        if apply {
            self.project.raster_brushes = self.fill_dialog_brushes.take().unwrap_or_default();
            self.selected_raster_brush = self
                .fill_dialog_selection
                .min(BUILTIN_BRUSH_COUNT + self.project.raster_brushes.len() - 1);
            self.fill_dialog_open = false;
            self.status = format!(
                "Шаблон заливки: {}",
                self.raster_brush_name(self.selected_raster_brush)
            );
        } else if cancel || !is_open {
            self.fill_dialog_brushes = None;
            self.fill_dialog_open = false;
        } else {
            self.fill_dialog_open = true;
        }
    }

    fn add_custom_raster_brush(&mut self) {
        let Some(path) = FileDialog::new()
            .add_filter("Растровое изображение", &["png", "jpg", "jpeg", "bmp"])
            .pick_file()
        else {
            return;
        };
        let name = path
            .file_stem()
            .and_then(|name| name.to_str())
            .unwrap_or("Мой растр")
            .chars()
            .take(64)
            .collect::<String>();
        let result = RasterBitmap::load(&path)
            .map(|bitmap| RasterBrush::new(name, bitmap))
            .map_err(|error| error.to_owned());
        match result {
            Ok(Some(brush)) => {
                if let Some(brushes) = self.fill_dialog_brushes.as_mut() {
                    self.fill_dialog_selection = BUILTIN_BRUSH_COUNT + brushes.len();
                    brushes.push(brush);
                    self.status =
                        "Растр добавлен в палитру; нажмите «Применить», чтобы сохранить".to_owned();
                }
            }
            Ok(None) => self.status = "Не удалось добавить растр: некорректное имя".to_owned(),
            Err(error) => self.status = format!("Не удалось загрузить растр: {error}"),
        }
    }

    fn raster_brush_name(&self, index: usize) -> String {
        let built_ins = RasterBrush::built_ins();
        if index < BUILTIN_BRUSH_COUNT {
            built_ins[index].name().to_owned()
        } else {
            self.project
                .raster_brushes
                .get(index - BUILTIN_BRUSH_COUNT)
                .map_or_else(|| "Точки".to_owned(), |brush| brush.name().to_owned())
        }
    }

    fn finish_raster_fill(&mut self) {
        let points = std::mem::take(&mut self.active_fill_points);
        let canvas_size = [
            self.canvas_size.x.round() as u32,
            self.canvas_size.y.round() as u32,
        ];
        let built_ins = RasterBrush::built_ins();
        let brush = if self.selected_raster_brush < BUILTIN_BRUSH_COUNT {
            built_ins.get(self.selected_raster_brush)
        } else {
            self.project
                .raster_brushes
                .get(self.selected_raster_brush - BUILTIN_BRUSH_COUNT)
        };
        if let Some(fill) = brush.and_then(|brush| {
            RasterImage::patterned_polygon(points.clone(), canvas_size, brush, self.selected_color)
        }) {
            self.project.lab4_rasters.push(fill);
            self.status = format!(
                "Контур заполнен: {}",
                self.raster_brush_name(self.selected_raster_brush)
            );
        } else {
            self.active_fill_points = points;
            self.status =
                "Для заливки нужны три неколлинеарные вершины и корректный шаблон".to_owned();
        }
    }

    fn load_raster_image(&mut self, context: &egui::Context) {
        let Some(path) = FileDialog::new()
            .add_filter("Растровое изображение", &["png", "jpg", "jpeg", "bmp"])
            .pick_file()
        else {
            return;
        };

        match RasterBitmap::load(&path) {
            Ok(bitmap) => {
                self.pending_raster_texture = bitmap.color_image().map(|image| {
                    context.load_texture(
                        "pending-raster-image",
                        image,
                        egui::TextureOptions::LINEAR,
                    )
                });
                self.pending_raster = Some(bitmap);
                self.lab4_image_tool_active = true;
                self.lab4_fill_tool_active = false;
                self.lab1_tool_active = false;
                self.lab2_polygon_tool_active = false;
                self.lab3_spline_tool_active = false;
                self.eraser_active = false;
                self.active_polygon_points.clear();
                self.active_spline_points.clear();
                self.active_fill_points.clear();
                self.active_raster_start = None;
                self.selected_polygon = None;
                self.status = format!(
                    "Изображение загружено: {}; перетащите его на холст",
                    path.file_name()
                        .and_then(|name| name.to_str())
                        .unwrap_or("растр")
                );
            }
            Err(error) => self.status = format!("Не удалось загрузить изображение: {error}"),
        }
    }

    fn new_project(&mut self) {
        let raster_brushes = std::mem::take(&mut self.project.raster_brushes);
        self.project = Project::default();
        self.project.raster_brushes = raster_brushes;
        self.lab4_image_tool_active = false;
        self.lab4_fill_tool_active = false;
        self.fill_dialog_open = false;
        self.fill_dialog_brushes = None;
        self.active_stroke = None;
        self.active_figure_start = None;
        self.active_figure = None;
        self.active_polygon_points.clear();
        self.active_spline_points.clear();
        self.active_fill_points.clear();
        self.active_raster_start = None;
        self.pending_raster = None;
        self.pending_raster_texture = None;
        self.raster_textures.clear();
        self.selected_polygon = None;
        self.current_file = None;
        self.status = "Создан новый проект".to_owned();
    }

    fn clear_canvas(&mut self) {
        self.project.strokes.clear();
        self.project.lab1_figures.clear();
        self.project.lab2_polygons.clear();
        self.project.lab3_splines.clear();
        self.project.lab4_rasters.clear();
        self.active_stroke = None;
        self.active_figure_start = None;
        self.active_figure = None;
        self.active_polygon_points.clear();
        self.active_spline_points.clear();
        self.active_fill_points.clear();
        self.active_raster_start = None;
        self.pending_raster = None;
        self.pending_raster_texture = None;
        self.raster_textures.clear();
        self.lab4_image_tool_active = false;
        self.lab4_fill_tool_active = false;
        self.selected_polygon = None;
        self.status = "Холст очищен".to_owned();
    }

    fn create_stroke(&self, canvas_rect: Rect, position: Pos2) -> BrushStroke {
        BrushStroke {
            points: vec![normalized_position(canvas_rect, position)],
            pattern: if self.eraser_active {
                Pattern::Solid
            } else {
                self.selected_pattern
            },
            color: if self.eraser_active {
                [255, 255, 255, 255]
            } else {
                self.selected_color
            },
            width: if self.eraser_active { 20.0 } else { 4.0 },
        }
    }

    fn open_project(&mut self) {
        let Some(path) = FileDialog::new()
            .add_filter("Проект RustPainter", &["rpaint"])
            .pick_file()
        else {
            return;
        };

        match File::open(&path).map(BufReader::new).and_then(|reader| {
            serde_json::from_reader::<_, Project>(reader).map_err(std::io::Error::other)
        }) {
            Ok(mut project) => {
                project.raster_brushes.retain(RasterBrush::is_valid);
                self.project = project;
                self.lab4_image_tool_active = false;
                self.lab4_fill_tool_active = false;
                self.fill_dialog_open = false;
                self.fill_dialog_brushes = None;
                self.selected_raster_brush = 0;
                self.active_stroke = None;
                self.active_figure_start = None;
                self.active_figure = None;
                self.active_polygon_points.clear();
                self.active_spline_points.clear();
                self.active_fill_points.clear();
                self.active_raster_start = None;
                self.pending_raster = None;
                self.pending_raster_texture = None;
                self.raster_textures.clear();
                self.selected_polygon = None;
                self.current_file = Some(path.clone());
                self.status = format!("Открыт проект: {}", path.display());
            }
            Err(error) => self.status = format!("Не удалось открыть проект: {error}"),
        }
    }

    fn save_project(&mut self) {
        let path = self.current_file.clone().or_else(|| {
            FileDialog::new()
                .add_filter("Проект RustPainter", &["rpaint"])
                .set_file_name("Без названия.rpaint")
                .save_file()
        });
        let Some(path) = path else {
            return;
        };

        let result = File::create(&path)
            .map(BufWriter::new)
            .and_then(|mut writer| {
                serde_json::to_writer_pretty(&mut writer, &self.project)
                    .map_err(std::io::Error::other)?;
                writer.flush()
            });

        match result {
            Ok(()) => {
                self.current_file = Some(path.clone());
                self.status = format!("Проект сохранён: {}", path.display());
            }
            Err(error) => self.status = format!("Не удалось сохранить проект: {error}"),
        }
    }
}

fn normalized_position(rect: Rect, position: Pos2) -> [f32; 2] {
    [
        ((position.x - rect.left()) / rect.width()).clamp(0.0, 1.0),
        ((position.y - rect.top()) / rect.height()).clamp(0.0, 1.0),
    ]
}

fn canvas_position(rect: Rect, position: [f32; 2]) -> Pos2 {
    Pos2::new(
        rect.left() + position[0] * rect.width(),
        rect.top() + position[1] * rect.height(),
    )
}

fn pattern_button(ui: &mut egui::Ui, pattern: Pattern, selected: bool) -> egui::Response {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 40.0), Sense::click());
    let fill = if selected {
        Color32::from_rgb(65, 78, 100)
    } else if response.hovered() {
        Color32::from_rgb(56, 59, 68)
    } else {
        Color32::from_rgb(48, 51, 59)
    };
    let icon_color = Color32::from_rgb(225, 228, 235);
    let painter = ui.painter();
    painter.rect_filled(rect, 10.0, fill);
    painter.rect_stroke(
        rect,
        10.0,
        egui::Stroke::new(
            1.0_f32,
            if selected {
                Color32::from_rgb(115, 153, 215)
            } else {
                Color32::from_rgb(70, 73, 82)
            },
        ),
        egui::StrokeKind::Inside,
    );

    let center = Pos2::new(rect.left() + 22.0, rect.center().y);
    let stroke = egui::Stroke::new(2.0_f32, icon_color);
    match pattern {
        Pattern::Solid => {
            painter.line_segment(
                [center - Vec2::new(10.0, 0.0), center + Vec2::new(10.0, 0.0)],
                stroke,
            );
        }
        Pattern::Dots => {
            for offset in [-9.0, -3.0, 3.0, 9.0] {
                painter.circle_filled(center + Vec2::new(offset, 0.0), 2.0, icon_color);
            }
        }
        Pattern::Dashed => {
            for offset in [-8.0, 0.0, 8.0] {
                painter.line_segment(
                    [
                        center + Vec2::new(offset - 2.5, 0.0),
                        center + Vec2::new(offset + 2.5, 0.0),
                    ],
                    stroke,
                );
            }
        }
        Pattern::Crosshatch => {
            for offset in [-6.0, 0.0, 6.0] {
                let mark_center = center + Vec2::new(offset, 0.0);
                let radius = 2.5;
                painter.line_segment(
                    [
                        mark_center - Vec2::splat(radius),
                        mark_center + Vec2::splat(radius),
                    ],
                    stroke,
                );
                painter.line_segment(
                    [
                        mark_center + Vec2::new(-radius, radius),
                        mark_center + Vec2::new(radius, -radius),
                    ],
                    stroke,
                );
            }
        }
    }

    painter.text(
        Pos2::new(rect.left() + 44.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        pattern.label(),
        egui::FontId::proportional(14.0),
        icon_color,
    );
    response
}

fn shape_tool_button(ui: &mut egui::Ui, selected: bool, color: [u8; 4]) -> egui::Response {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 40.0), Sense::click());
    let fill = if selected {
        Color32::from_rgb(65, 78, 100)
    } else if response.hovered() {
        Color32::from_rgb(56, 59, 68)
    } else {
        Color32::from_rgb(48, 51, 59)
    };
    let painter = ui.painter();
    painter.rect_filled(rect, 10.0, fill);
    painter.rect_stroke(
        rect,
        10.0,
        egui::Stroke::new(
            1.0_f32,
            if selected {
                Color32::from_rgb(115, 153, 215)
            } else {
                Color32::from_rgb(70, 73, 82)
            },
        ),
        egui::StrokeKind::Inside,
    );

    let center = Pos2::new(rect.left() + 22.0, rect.center().y);
    painter.circle_filled(center, 11.0, color32(color));
    painter.circle_stroke(
        center,
        11.0,
        egui::Stroke::new(1.0_f32, Color32::from_rgb(225, 228, 235)),
    );
    painter.rect_filled(
        Rect::from_center_size(center, Vec2::splat(9.0)),
        0.0,
        Color32::WHITE,
    );
    painter.text(
        Pos2::new(rect.left() + 44.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        "Круг с вырезом",
        egui::FontId::proportional(14.0),
        Color32::from_rgb(225, 228, 235),
    );
    response
}

fn polygon_tool_button(ui: &mut egui::Ui, selected: bool, color: [u8; 4]) -> egui::Response {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 40.0), Sense::click());
    let fill = if selected {
        Color32::from_rgb(65, 78, 100)
    } else if response.hovered() {
        Color32::from_rgb(56, 59, 68)
    } else {
        Color32::from_rgb(48, 51, 59)
    };
    let painter = ui.painter();
    painter.rect_filled(rect, 10.0, fill);
    painter.rect_stroke(
        rect,
        10.0,
        egui::Stroke::new(
            1.0_f32,
            if selected {
                Color32::from_rgb(115, 153, 215)
            } else {
                Color32::from_rgb(70, 73, 82)
            },
        ),
        egui::StrokeKind::Inside,
    );

    let center = Pos2::new(rect.left() + 22.0, rect.center().y);
    let points = (0..5)
        .map(|index| {
            let angle = std::f32::consts::TAU * index as f32 / 5.0 - std::f32::consts::FRAC_PI_2;
            center + Vec2::new(angle.cos(), angle.sin()) * 11.0
        })
        .collect();
    painter.add(egui::Shape::convex_polygon(
        points,
        color32(color),
        egui::Stroke::new(1.0_f32, Color32::from_rgb(225, 228, 235)),
    ));
    painter.text(
        Pos2::new(rect.left() + 44.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        "Полигон",
        egui::FontId::proportional(14.0),
        Color32::from_rgb(225, 228, 235),
    );
    response
}

fn spline_tool_button(ui: &mut egui::Ui, selected: bool, color: [u8; 4]) -> egui::Response {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 40.0), Sense::click());
    let fill = if selected {
        Color32::from_rgb(65, 78, 100)
    } else if response.hovered() {
        Color32::from_rgb(56, 59, 68)
    } else {
        Color32::from_rgb(48, 51, 59)
    };
    let painter = ui.painter();
    painter.rect_filled(rect, 10.0, fill);
    painter.rect_stroke(
        rect,
        10.0,
        egui::Stroke::new(
            1.0_f32,
            if selected {
                Color32::from_rgb(115, 153, 215)
            } else {
                Color32::from_rgb(70, 73, 82)
            },
        ),
        egui::StrokeKind::Inside,
    );

    let curve_points = (0..=12)
        .map(|index| {
            let t = index as f32 / 12.0;
            Pos2::new(
                rect.left() + 11.0 + t * 22.0,
                rect.center().y + (t * std::f32::consts::TAU).sin() * 5.0,
            )
        })
        .collect::<Vec<_>>();
    painter.add(egui::Shape::line(
        curve_points,
        egui::Stroke::new(2.0_f32, color32(color)),
    ));
    painter.text(
        Pos2::new(rect.left() + 44.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        "Сплайн",
        egui::FontId::proportional(14.0),
        Color32::from_rgb(225, 228, 235),
    );
    response
}

fn raster_tool_button(ui: &mut egui::Ui, selected: bool) -> egui::Response {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 40.0), Sense::click());
    let fill = if selected {
        Color32::from_rgb(65, 78, 100)
    } else if response.hovered() {
        Color32::from_rgb(56, 59, 68)
    } else {
        Color32::from_rgb(48, 51, 59)
    };
    let painter = ui.painter();
    painter.rect_filled(rect, 10.0, fill);
    painter.rect_stroke(
        rect,
        10.0,
        egui::Stroke::new(
            1.0_f32,
            if selected {
                Color32::from_rgb(115, 153, 215)
            } else {
                Color32::from_rgb(70, 73, 82)
            },
        ),
        egui::StrokeKind::Inside,
    );

    let image = Rect::from_min_size(
        Pos2::new(rect.left() + 11.0, rect.center().y - 9.0),
        Vec2::new(22.0, 18.0),
    );
    let icon_color = Color32::from_rgb(225, 228, 235);
    painter.rect_stroke(
        image,
        1.0,
        egui::Stroke::new(1.5_f32, icon_color),
        egui::StrokeKind::Inside,
    );
    painter.circle_filled(
        Pos2::new(image.right() - 5.0, image.top() + 5.0),
        1.5,
        icon_color,
    );
    painter.line_segment(
        [
            Pos2::new(image.left() + 2.0, image.bottom() - 3.0),
            Pos2::new(image.left() + 8.0, image.center().y),
        ],
        egui::Stroke::new(1.5_f32, icon_color),
    );
    painter.line_segment(
        [
            Pos2::new(image.left() + 8.0, image.center().y),
            Pos2::new(image.left() + 12.0, image.bottom() - 7.0),
        ],
        egui::Stroke::new(1.5_f32, icon_color),
    );
    painter.line_segment(
        [
            Pos2::new(image.left() + 12.0, image.bottom() - 7.0),
            Pos2::new(image.right() - 2.0, image.bottom() - 2.0),
        ],
        egui::Stroke::new(1.5_f32, icon_color),
    );
    painter.text(
        Pos2::new(rect.left() + 44.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        "Изображение",
        egui::FontId::proportional(14.0),
        icon_color,
    );
    response
}

fn raster_fill_tool_button(ui: &mut egui::Ui, selected: bool, width: f32) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 40.0), Sense::click());
    let fill = if selected {
        Color32::from_rgb(65, 78, 100)
    } else if response.hovered() {
        Color32::from_rgb(56, 59, 68)
    } else {
        Color32::from_rgb(48, 51, 59)
    };
    let painter = ui.painter();
    painter.rect_filled(rect, 10.0, fill);
    painter.rect_stroke(
        rect,
        10.0,
        egui::Stroke::new(
            1.0_f32,
            if selected {
                Color32::from_rgb(115, 153, 215)
            } else {
                Color32::from_rgb(70, 73, 82)
            },
        ),
        egui::StrokeKind::Inside,
    );

    for y in 0..4 {
        for x in 0..4 {
            let cell = Rect::from_min_size(
                Pos2::new(
                    rect.left() + 12.0 + x as f32 * 5.0,
                    rect.top() + 10.0 + y as f32 * 5.0,
                ),
                Vec2::splat(4.0),
            );
            let color = match (x + y) % 3 {
                0 => Color32::from_rgb(240, 160, 45),
                1 => Color32::from_rgb(147, 83, 190),
                _ => Color32::from_rgb(25, 155, 170),
            };
            painter.rect_filled(cell, 1.0, color);
        }
    }
    painter.text(
        Pos2::new(rect.left() + 44.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        "Заливка",
        egui::FontId::proportional(14.0),
        Color32::from_rgb(225, 228, 235),
    );
    response
}

fn eraser_tool_button(ui: &mut egui::Ui, selected: bool) -> egui::Response {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 40.0), Sense::click());
    let fill = if selected {
        Color32::from_rgb(65, 78, 100)
    } else if response.hovered() {
        Color32::from_rgb(56, 59, 68)
    } else {
        Color32::from_rgb(48, 51, 59)
    };
    let painter = ui.painter();
    painter.rect_filled(rect, 10.0, fill);
    painter.rect_stroke(
        rect,
        10.0,
        egui::Stroke::new(
            1.0_f32,
            if selected {
                Color32::from_rgb(115, 153, 215)
            } else {
                Color32::from_rgb(70, 73, 82)
            },
        ),
        egui::StrokeKind::Inside,
    );
    let center = Pos2::new(rect.left() + 22.0, rect.center().y);
    painter.add(egui::Shape::convex_polygon(
        vec![
            center + Vec2::new(-10.0, -3.0),
            center + Vec2::new(-3.0, -10.0),
            center + Vec2::new(10.0, 3.0),
            center + Vec2::new(3.0, 10.0),
        ],
        Color32::from_rgb(240, 160, 45),
        egui::Stroke::new(1.0_f32, Color32::from_rgb(225, 228, 235)),
    ));
    painter.line_segment(
        [center + Vec2::new(-4.0, 4.0), center + Vec2::new(4.0, -4.0)],
        egui::Stroke::new(1.0_f32, Color32::from_rgb(37, 40, 47)),
    );
    painter.text(
        Pos2::new(rect.left() + 44.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        "Стёрка",
        egui::FontId::proportional(14.0),
        Color32::from_rgb(225, 228, 235),
    );
    response
}

fn raster_brush_card(
    ui: &mut egui::Ui,
    brush: &RasterBrush,
    selected: bool,
    tint_color: [u8; 4],
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(122.0, 76.0), Sense::click());
    let fill = if selected {
        Color32::from_rgb(65, 78, 100)
    } else if response.hovered() {
        Color32::from_rgb(56, 59, 68)
    } else {
        Color32::from_rgb(48, 51, 59)
    };
    let painter = ui.painter();
    painter.rect_filled(rect, 10.0, fill);
    painter.rect_stroke(
        rect,
        10.0,
        egui::Stroke::new(
            1.0_f32,
            if selected {
                Color32::from_rgb(115, 153, 215)
            } else {
                Color32::from_rgb(70, 73, 82)
            },
        ),
        egui::StrokeKind::Inside,
    );

    let preview = Rect::from_min_size(rect.min + Vec2::splat(8.0), Vec2::new(46.0, 60.0));
    painter.rect_filled(preview, 4.0, Color32::from_rgb(37, 40, 47));
    let [bitmap_width, bitmap_height] = brush.bitmap().dimensions();
    if bitmap_width > 0 && bitmap_height > 0 && brush.is_valid() {
        for y in 0..8 {
            for x in 0..6 {
                let source_x = (x * bitmap_width / 6).min(bitmap_width - 1);
                let source_y = (y * bitmap_height / 8).min(bitmap_height - 1);
                let cell = Rect::from_min_max(
                    Pos2::new(
                        preview.left() + x as f32 * preview.width() / 6.0,
                        preview.top() + y as f32 * preview.height() / 8.0,
                    ),
                    Pos2::new(
                        preview.left() + (x + 1) as f32 * preview.width() / 6.0,
                        preview.top() + (y + 1) as f32 * preview.height() / 8.0,
                    ),
                );
                painter.rect_filled(
                    cell,
                    0.0,
                    brush.preview_color(source_x, source_y, tint_color),
                );
            }
        }
    }

    let short_name = brush.name().chars().take(8).collect::<String>();
    let short_name = if brush.name().chars().count() > 8 {
        format!("{short_name}…")
    } else {
        short_name
    };
    painter.text(
        Pos2::new(preview.right() + 6.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        short_name,
        egui::FontId::proportional(12.0),
        Color32::from_rgb(225, 228, 235),
    );
    response.on_hover_text(brush.name())
}

fn paint_stroke(painter: &egui::Painter, rect: Rect, stroke: &BrushStroke) {
    let color = color32(stroke.color);
    let points = stroke
        .points
        .iter()
        .map(|point| {
            Pos2::new(
                rect.left() + point[0] * rect.width(),
                rect.top() + point[1] * rect.height(),
            )
        })
        .collect::<Vec<_>>();
    let width = stroke.width.max(1.0);

    if points.len() == 1 {
        paint_stamp(painter, points[0], stroke.pattern, color, width);
        return;
    }

    for pair in points.windows(2) {
        let start = pair[0];
        let end = pair[1];
        let delta = end - start;
        let length = delta.length();
        if length <= f32::EPSILON {
            continue;
        }

        match stroke.pattern {
            Pattern::Solid => {
                painter.line_segment([start, end], egui::Stroke::new(width, color));
            }
            Pattern::Dots => {
                let spacing = (width * 2.8).max(7.0);
                for index in 0..=(length / spacing).ceil() as usize {
                    let distance = (index as f32 * spacing).min(length);
                    paint_stamp(
                        painter,
                        start + delta * (distance / length),
                        Pattern::Dots,
                        color,
                        width,
                    );
                }
            }
            Pattern::Dashed => {
                let dash_length = (width * 3.0).max(9.0);
                let period = dash_length * 1.8;
                let mut distance = 0.0;
                while distance < length {
                    let dash_end = (distance + dash_length).min(length);
                    painter.line_segment(
                        [
                            start + delta * (distance / length),
                            start + delta * (dash_end / length),
                        ],
                        egui::Stroke::new(width, color),
                    );
                    distance += period;
                }
            }
            Pattern::Crosshatch => {
                let spacing = (width * 3.5).max(12.0);
                for index in 0..=(length / spacing).ceil() as usize {
                    let distance = (index as f32 * spacing).min(length);
                    let center = start + delta * (distance / length);
                    let radius = width * 1.5;
                    painter.line_segment(
                        [
                            center + Vec2::new(-radius, -radius),
                            center + Vec2::new(radius, radius),
                        ],
                        egui::Stroke::new(width, color),
                    );
                    painter.line_segment(
                        [
                            center + Vec2::new(-radius, radius),
                            center + Vec2::new(radius, -radius),
                        ],
                        egui::Stroke::new(width, color),
                    );
                }
            }
        }
    }
}

fn paint_stamp(
    painter: &egui::Painter,
    center: Pos2,
    pattern: Pattern,
    color: Color32,
    width: f32,
) {
    match pattern {
        Pattern::Solid => {
            painter.circle_filled(center, width / 2.0, color);
        }
        Pattern::Dots => {
            painter.circle_filled(center, width / 2.0, color);
        }
        Pattern::Dashed => {
            painter.circle_filled(center, width / 2.0, color);
        }
        Pattern::Crosshatch => {
            let radius = width * 1.5;
            painter.line_segment(
                [
                    center + Vec2::new(-radius, -radius),
                    center + Vec2::new(radius, radius),
                ],
                egui::Stroke::new(width, color),
            );
            painter.line_segment(
                [
                    center + Vec2::new(-radius, radius),
                    center + Vec2::new(radius, -radius),
                ],
                egui::Stroke::new(width, color),
            );
        }
    }
}

fn color32(color: [u8; 4]) -> Color32 {
    Color32::from_rgba_unmultiplied(color[0], color[1], color[2], color[3])
}
