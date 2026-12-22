//! Iconos vectoriales propios de los menús desplegables.
//!
//! Se dibujan en una rejilla de 16×16 con trazo redondeado. No se cargan
//! fuentes de iconos ni recursos ajenos al proyecto.

#![allow(clippy::too_many_lines)]

use crate::app::Message;
use iced::widget::canvas::{self, Canvas, Frame, Geometry, LineCap, LineJoin, Path, Stroke};
use iced::{mouse, Color, Element, Length, Point, Rectangle, Renderer, Size, Theme};
use std::f32::consts::TAU;

/// Lado lógico de un icono de acción.
pub(crate) const MENU_ICON_SIZE: f32 = 16.0;

/// Icono que acompaña a una acción o a un rótulo de sección.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MenuIcon {
    Exit,
    Undo,
    Redo,
    Search,
    Carry,
    HistoryPlus,
    History,
    Wand,
    Eraser,
    Function,
    Variable,
    Hash,
    Angle,
    Convert,
    List,
    CurrencyOff,
    Gear,
    Pin,
    Keyboard,
    Info,
    Sparkle,
    Decimals,
    Sliders,
    Check,
}

/// Convierte un icono en un elemento dibujado del tamaño de un icono.
pub(crate) fn menu_icon(icon: MenuIcon, color: Color) -> Element<'static, Message> {
    Canvas::new(MenuIconCanvas { icon, color })
        .width(Length::Fixed(MENU_ICON_SIZE))
        .height(Length::Fixed(MENU_ICON_SIZE))
        .into()
}

struct MenuIconCanvas {
    icon: MenuIcon,
    color: Color,
}

impl canvas::Program<Message> for MenuIconCanvas {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        draw_icon(&mut frame, self.icon, self.color);
        vec![frame.into_geometry()]
    }
}

type Pt = (f32, f32);

fn point((x, y): Pt) -> Point {
    Point::new(x, y)
}

fn pen(color: Color, width: f32) -> Stroke<'static> {
    Stroke::default()
        .with_color(color)
        .with_width(width)
        .with_line_cap(LineCap::Round)
        .with_line_join(LineJoin::Round)
}

fn stroke(frame: &mut Frame, path: &Path, color: Color, width: f32) {
    frame.stroke(path, pen(color, width));
}

fn polyline(frame: &mut Frame, pts: &[Pt], color: Color, width: f32) {
    let Some((first, rest)) = pts.split_first() else {
        return;
    };
    let path = Path::new(|builder| {
        builder.move_to(point(*first));
        for vertex in rest {
            builder.line_to(point(*vertex));
        }
    });
    stroke(frame, &path, color, width);
}

fn polygon(frame: &mut Frame, pts: &[Pt], color: Color, width: f32) {
    let Some((first, rest)) = pts.split_first() else {
        return;
    };
    let path = Path::new(|builder| {
        builder.move_to(point(*first));
        for vertex in rest {
            builder.line_to(point(*vertex));
        }
        builder.close();
    });
    stroke(frame, &path, color, width);
}

fn circle(frame: &mut Frame, center: Pt, radius: f32, color: Color, width: f32) {
    let path = Path::circle(point(center), radius);
    stroke(frame, &path, color, width);
}

fn dot(frame: &mut Frame, center: Pt, radius: f32, color: Color) {
    let path = Path::circle(point(center), radius);
    frame.fill(&path, color);
}

fn curve(frame: &mut Frame, path: &Path, color: Color, width: f32) {
    stroke(frame, path, color, width);
}

fn draw_icon(frame: &mut Frame, icon: MenuIcon, color: Color) {
    match icon {
        MenuIcon::Exit => draw_exit(frame, color),
        MenuIcon::Undo => draw_undo(frame, color, false),
        MenuIcon::Redo => draw_undo(frame, color, true),
        MenuIcon::Search => draw_search(frame, color),
        MenuIcon::Carry => draw_carry(frame, color),
        MenuIcon::HistoryPlus => draw_history(frame, color, true),
        MenuIcon::History => draw_history(frame, color, false),
        MenuIcon::Wand => draw_wand(frame, color),
        MenuIcon::Eraser => draw_eraser(frame, color),
        MenuIcon::Function => draw_function(frame, color),
        MenuIcon::Variable => draw_variable(frame, color),
        MenuIcon::Hash => draw_hash(frame, color),
        MenuIcon::Angle => draw_angle(frame, color),
        MenuIcon::Convert => draw_convert(frame, color),
        MenuIcon::List => draw_list(frame, color),
        MenuIcon::CurrencyOff => draw_currency_off(frame, color),
        MenuIcon::Gear => draw_gear(frame, color),
        MenuIcon::Pin => draw_pin(frame, color),
        MenuIcon::Keyboard => draw_keyboard(frame, color),
        MenuIcon::Info => draw_info(frame, color),
        MenuIcon::Sparkle => draw_sparkle(frame, color),
        MenuIcon::Decimals => draw_decimals(frame, color),
        MenuIcon::Sliders => draw_sliders(frame, color),
        MenuIcon::Check => draw_check(frame, color),
    }
}

fn draw_exit(frame: &mut Frame, color: Color) {
    polyline(
        frame,
        &[(6.2, 2.6), (2.8, 2.6), (2.8, 13.4), (6.2, 13.4)],
        color,
        1.5,
    );
    polyline(frame, &[(6.8, 8.0), (13.2, 8.0)], color, 1.5);
    polyline(frame, &[(10.7, 5.4), (13.3, 8.0), (10.7, 10.6)], color, 1.5);
}

fn draw_undo(frame: &mut Frame, color: Color, mirrored: bool) {
    let x = |value: f32| if mirrored { 16.0 - value } else { value };
    let shaft = Path::new(|builder| {
        builder.move_to(Point::new(x(3.0), 6.6));
        builder.line_to(Point::new(x(8.5), 6.6));
        builder.bezier_curve_to(
            Point::new(x(11.1), 6.6),
            Point::new(x(13.2), 8.6),
            Point::new(x(13.2), 11.0),
        );
        builder.line_to(Point::new(x(13.2), 12.5));
    });
    curve(frame, &shaft, color, 1.5);
    polyline(
        frame,
        &[(x(5.6), 3.9), (x(2.9), 6.6), (x(5.6), 9.3)],
        color,
        1.5,
    );
}

fn draw_search(frame: &mut Frame, color: Color) {
    circle(frame, (6.8, 6.8), 4.0, color, 1.5);
    polyline(frame, &[(9.9, 9.9), (13.8, 13.8)], color, 1.8);
}

fn draw_carry(frame: &mut Frame, color: Color) {
    polyline(frame, &[(8.0, 2.5), (8.0, 10.4)], color, 1.5);
    polyline(frame, &[(5.2, 7.8), (8.0, 10.6), (10.8, 7.8)], color, 1.5);
    polyline(
        frame,
        &[(3.2, 11.2), (3.2, 13.5), (12.8, 13.5), (12.8, 11.2)],
        color,
        1.5,
    );
}

fn draw_history(frame: &mut Frame, color: Color, with_plus: bool) {
    let (center, radius) = if with_plus {
        ((6.8, 8.8), 4.4)
    } else {
        ((8.0, 8.0), 5.2)
    };
    circle(frame, center, radius, color, 1.5);
    polyline(
        frame,
        &[
            (center.0, center.1 - radius * 0.6),
            center,
            (center.0 + radius * 0.48, center.1 + radius * 0.26),
        ],
        color,
        1.4,
    );
    if with_plus {
        polyline(frame, &[(12.3, 2.3), (12.3, 6.3)], color, 1.5);
        polyline(frame, &[(10.3, 4.3), (14.3, 4.3)], color, 1.5);
    }
}

fn draw_wand(frame: &mut Frame, color: Color) {
    polyline(frame, &[(3.1, 13.0), (9.8, 6.3)], color, 2.0);
    polyline(frame, &[(12.3, 1.8), (12.3, 5.8)], color, 1.2);
    polyline(frame, &[(10.3, 3.8), (14.3, 3.8)], color, 1.2);
    polyline(frame, &[(4.5, 2.6), (4.5, 5.4)], color, 1.1);
    polyline(frame, &[(3.1, 4.0), (5.9, 4.0)], color, 1.1);
    dot(frame, (12.8, 10.7), 1.0, color);
}

fn draw_eraser(frame: &mut Frame, color: Color) {
    polygon(
        frame,
        &[
            (2.8, 10.6),
            (8.0, 4.0),
            (13.2, 6.4),
            (8.4, 12.8),
            (5.2, 12.8),
        ],
        color,
        1.4,
    );
    polyline(frame, &[(5.5, 7.3), (10.7, 9.6)], color, 1.3);
    polyline(frame, &[(6.7, 13.3), (14.0, 13.3)], color, 1.3);
}

fn draw_function(frame: &mut Frame, color: Color) {
    polyline(frame, &[(2.6, 2.5), (2.6, 13.3), (13.4, 13.3)], color, 1.2);
    let path = Path::new(|builder| {
        builder.move_to(Point::new(4.0, 11.7));
        builder.bezier_curve_to(
            Point::new(6.0, 3.8),
            Point::new(9.7, 13.3),
            Point::new(13.3, 4.3),
        );
    });
    curve(frame, &path, color, 1.6);
}

fn draw_variable(frame: &mut Frame, color: Color) {
    polygon(
        frame,
        &[
            (2.6, 3.4),
            (8.8, 3.4),
            (13.4, 8.0),
            (8.8, 12.6),
            (2.6, 12.6),
        ],
        color,
        1.4,
    );
    dot(frame, (5.3, 6.1), 1.0, color);
}

fn draw_hash(frame: &mut Frame, color: Color) {
    polyline(frame, &[(5.8, 3.0), (4.8, 13.0)], color, 1.4);
    polyline(frame, &[(11.2, 3.0), (10.2, 13.0)], color, 1.4);
    polyline(frame, &[(3.2, 6.0), (13.2, 6.0)], color, 1.4);
    polyline(frame, &[(2.8, 10.0), (12.8, 10.0)], color, 1.4);
}

fn draw_angle(frame: &mut Frame, color: Color) {
    polyline(frame, &[(3.0, 12.5), (13.2, 12.5)], color, 1.4);
    polyline(frame, &[(3.0, 12.5), (12.5, 4.5)], color, 1.4);
    let arc = Path::new(|builder| {
        builder.move_to(Point::new(7.6, 12.5));
        builder.quadratic_curve_to(Point::new(7.5, 10.9), Point::new(6.5, 9.5));
    });
    curve(frame, &arc, color, 1.3);
}

fn draw_convert(frame: &mut Frame, color: Color) {
    polyline(frame, &[(2.8, 5.3), (13.2, 5.3)], color, 1.5);
    polyline(frame, &[(10.8, 2.9), (13.2, 5.3), (10.8, 7.7)], color, 1.5);
    polyline(frame, &[(13.2, 10.7), (2.8, 10.7)], color, 1.5);
    polyline(frame, &[(5.2, 8.3), (2.8, 10.7), (5.2, 13.1)], color, 1.5);
}

fn draw_list(frame: &mut Frame, color: Color) {
    for y in [4.0, 8.0, 12.0] {
        dot(frame, (3.2, y), 1.05, color);
        polyline(frame, &[(5.6, y), (13.3, y)], color, 1.5);
    }
}

fn draw_currency_off(frame: &mut Frame, color: Color) {
    circle(frame, (8.0, 8.0), 5.2, color, 1.4);
    polyline(frame, &[(3.8, 3.8), (12.2, 12.2)], color, 1.6);
}

fn draw_gear(frame: &mut Frame, color: Color) {
    circle(frame, (8.0, 8.0), 3.8, color, 1.3);
    circle(frame, (8.0, 8.0), 1.3, color, 1.1);
    for index in 0_u8..8 {
        let angle = f32::from(index) * TAU / 8.0;
        let (sin, cos) = angle.sin_cos();
        polyline(
            frame,
            &[
                (8.0 + cos * 3.9, 8.0 + sin * 3.9),
                (8.0 + cos * 6.2, 8.0 + sin * 6.2),
            ],
            color,
            1.8,
        );
    }
}

fn draw_pin(frame: &mut Frame, color: Color) {
    circle(frame, (8.0, 4.9), 2.5, color, 1.5);
    polyline(frame, &[(8.0, 7.5), (8.0, 13.6)], color, 1.6);
    polyline(frame, &[(6.3, 11.6), (9.7, 11.6)], color, 1.2);
}

fn draw_keyboard(frame: &mut Frame, color: Color) {
    let outline = Path::rounded_rectangle(
        Point::new(1.8, 4.2),
        Size::new(12.4, 8.6),
        iced::border::Radius::from(1.8),
    );
    stroke(frame, &outline, color, 1.4);
    for x in [4.7, 7.1, 9.5, 11.9] {
        dot(frame, (x, 7.0), 0.65, color);
    }
    polyline(frame, &[(5.2, 10.1), (10.8, 10.1)], color, 1.3);
}

fn draw_info(frame: &mut Frame, color: Color) {
    circle(frame, (8.0, 8.0), 5.4, color, 1.5);
    dot(frame, (8.0, 5.0), 0.9, color);
    polyline(frame, &[(8.0, 7.3), (8.0, 11.4)], color, 1.7);
}

fn draw_sparkle(frame: &mut Frame, color: Color) {
    polygon(
        frame,
        &[
            (6.9, 2.4),
            (8.0, 6.2),
            (11.5, 7.2),
            (8.0, 8.3),
            (6.9, 12.1),
            (5.8, 8.3),
            (2.5, 7.2),
            (5.8, 6.2),
        ],
        color,
        1.3,
    );
    polyline(frame, &[(12.6, 10.3), (12.6, 13.5)], color, 1.1);
    polyline(frame, &[(11.0, 11.9), (14.2, 11.9)], color, 1.1);
}

fn draw_decimals(frame: &mut Frame, color: Color) {
    circle(frame, (3.8, 8.2), 2.1, color, 1.3);
    circle(frame, (12.2, 8.2), 2.1, color, 1.3);
    dot(frame, (8.0, 10.7), 1.0, color);
}

fn draw_sliders(frame: &mut Frame, color: Color) {
    for y in [4.0, 8.0, 12.0] {
        polyline(frame, &[(2.5, y), (13.5, y)], color, 1.2);
    }
    polyline(frame, &[(5.0, 2.3), (5.0, 5.7)], color, 1.6);
    polyline(frame, &[(11.0, 6.3), (11.0, 9.7)], color, 1.6);
    polyline(frame, &[(7.0, 10.3), (7.0, 13.7)], color, 1.6);
}

fn draw_check(frame: &mut Frame, color: Color) {
    polyline(frame, &[(3.6, 8.2), (6.7, 11.2), (12.4, 4.8)], color, 2.0);
}
