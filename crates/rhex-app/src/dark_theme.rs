//! Paleta y estilos de la apariencia oscura.
//!
//! Conserva la identidad azul petróleo y amarilla de rHEXelon, pero invierte
//! la jerarquía de superficies y texto. Los colores se agrupan aquí por papel
//! para que todas las ventanas compartan los mismos niveles de contraste.

use iced::widget::{button, container, scrollable, text_editor, text_input};
use iced::{border, Background, Border, Color, Shadow, Theme, Vector};

pub const fn rgb(red: u8, green: u8, blue: u8) -> Color {
    Color::from_rgb(
        red as f32 / 255.0,
        green as f32 / 255.0,
        blue as f32 / 255.0,
    )
}

// Superficies.
pub const WINDOW_BG: Color = rgb(16, 24, 33);
pub const SURFACE: Color = rgb(26, 37, 48);
pub const PANEL: Color = rgb(19, 30, 40);
pub const INPUT: Color = rgb(17, 28, 38);
pub const BORDER: Color = rgb(59, 82, 101);
pub const BORDER_SOFT: Color = rgb(45, 65, 82);
pub const ROW_HOVER: Color = rgb(36, 58, 74);
pub const ROW_PRESSED: Color = rgb(49, 85, 109);
pub const TITLE_BG: Color = rgb(23, 55, 73);
pub const TAB_TEAL: Color = rgb(37, 77, 100);
pub const PRIMARY_BUTTON: Color = rgb(43, 103, 136);
pub const SELECTED_ROW: Color = rgb(40, 83, 108);
pub const MENU_BG: Color = rgb(27, 39, 50);
pub const MENU_BORDER: Color = rgb(73, 98, 118);
pub const MENU_HOVER: Color = rgb(38, 60, 77);
pub const MENU_PRESSED: Color = rgb(26, 43, 57);
pub const MENU_FOCUS: Color = rgb(42, 105, 143);

// Texto.
pub const TEXT_BLUE: Color = rgb(155, 215, 255);
pub const SECONDARY_TEXT: Color = rgb(230, 239, 246);
pub const SECONDARY_MUTED: Color = rgb(169, 189, 206);
pub const MUTED_GRAY: Color = rgb(147, 169, 186);
pub const PLACEHOLDER: Color = rgb(132, 153, 171);
pub const BUTTON_TEXT_DISABLED: Color = disabled_text();
pub const ON_YELLOW: Color = rgb(19, 26, 32);
pub const SELECTED_SOFT_TEXT: Color = rgb(212, 231, 245);
pub const FOCUSED_SOFT_TEXT: Color = rgb(226, 241, 252);
pub const MUTED_ICON: Color = rgb(113, 135, 152);
pub const TAB_TEXT: Color = rgb(217, 232, 244);

// Acentos y estados.
pub const YELLOW: Color = rgb(255, 216, 77);
pub const YELLOW_BORDER: Color = rgb(184, 154, 58);
pub const YELLOW_DARK_BORDER: Color = rgb(143, 115, 32);
pub const RED: Color = rgb(255, 138, 138);
pub const CONSTANT_GREEN: Color = rgb(117, 219, 155);
pub const SUCCESS_TEXT: Color = rgb(110, 219, 152);
pub const DISPLAY_ERROR: Color = rgb(255, 154, 154);
pub const BUTTON_FACE: Color = rgb(34, 50, 63);
pub const BUTTON_HOVER: Color = rgb(48, 70, 87);
pub const BUTTON_PRESSED: Color = rgb(21, 34, 45);
pub const BUTTON_DISABLED: Color = rgb(26, 37, 47);
pub const BUTTON_BORDER: Color = rgb(77, 102, 122);
pub const TAB_IDLE: Color = rgb(38, 59, 76);
pub const DISPLAY_BLUE: Color = rgb(15, 48, 71);
pub const DISPLAY_TEXT: Color = rgb(232, 244, 253);
pub const RESULT_BG: Color = rgb(59, 51, 23);
pub const RESULT_TEXT: Color = rgb(255, 228, 145);
pub const CHOICE_SELECTED_BG: Color = rgb(59, 53, 28);
pub const CHOICE_SELECTED_TEXT: Color = rgb(255, 233, 161);
pub const FOCUS_BORDER: Color = rgb(101, 176, 217);

// Unidades: rojo y verde propios, adaptados a superficies oscuras.
pub const UNIT_LEFT: Color = rgb(255, 170, 162);
pub const UNIT_RIGHT: Color = rgb(126, 219, 195);
pub const UNIT_LEFT_BG: Color = rgb(134, 61, 57);
pub const UNIT_RIGHT_BG: Color = rgb(31, 101, 85);
pub const UNIT_LEFT_SOFT: Color = rgb(60, 43, 45);
pub const UNIT_RIGHT_SOFT: Color = rgb(34, 60, 54);

pub const MENU_ICON: Color = rgb(157, 211, 243);
pub const MENU_ICON_FOCUSED: Color = rgb(242, 250, 255);

pub const fn disabled_text() -> Color {
    Color::from_rgb(135.0 / 255.0, 157.0 / 255.0, 174.0 / 255.0)
}

fn radii(value: f32) -> border::Radius {
    border::Radius::from(value)
}

fn shadow() -> Shadow {
    Shadow {
        color: Color::from_rgba8(0, 0, 0, 0.42),
        offset: Vector::new(0.0, 1.0),
        blur_radius: 1.5,
    }
}

fn panel_shadow() -> Shadow {
    Shadow {
        color: Color::from_rgba8(0, 0, 0, 0.35),
        offset: Vector::new(0.0, 1.0),
        blur_radius: 2.0,
    }
}

fn control_shadow() -> Shadow {
    Shadow {
        color: Color::from_rgba8(0, 0, 0, 0.34),
        offset: Vector::new(0.0, 1.0),
        blur_radius: 1.0,
    }
}

fn solid(
    background: Color,
    text_color: Color,
    border_color: Color,
    radius: f32,
) -> container::Style {
    container::Style {
        text_color: Some(text_color),
        background: Some(Background::Color(background)),
        border: Border {
            color: border_color,
            width: 1.0,
            radius: radii(radius),
        },
        ..container::Style::default()
    }
}

fn hoverable(
    status: button::Status,
    active: Color,
    hovered: Color,
    pressed: Color,
    disabled: Color,
) -> Color {
    match status {
        button::Status::Hovered => hovered,
        button::Status::Pressed => pressed,
        button::Status::Disabled => disabled,
        button::Status::Active => active,
    }
}

fn simple_button(
    background: Color,
    text_color: Color,
    border_color: Color,
    radius: f32,
    shadow: Shadow,
) -> button::Style {
    button::Style {
        background: Some(Background::Color(background)),
        text_color,
        border: Border {
            color: border_color,
            width: 1.0,
            radius: radii(radius),
        },
        shadow,
    }
}

pub fn window_background(_theme: &Theme) -> container::Style {
    container::Style {
        text_color: Some(SECONDARY_TEXT),
        background: Some(Background::Color(WINDOW_BG)),
        ..container::Style::default()
    }
}

/// Contorno exterior de una ventana: 1 px y el mismo tono que el borde de los
/// menús desplegables. Se pinta como capa superior para no alterar el layout.
pub fn window_border(_theme: &Theme) -> container::Style {
    container::Style {
        border: Border {
            color: rgb(73, 98, 118),
            width: 1.0,
            radius: radii(0.0),
        },
        ..container::Style::default()
    }
}

pub fn title_bar(_theme: &Theme) -> container::Style {
    solid(TITLE_BG, Color::WHITE, rgb(10, 22, 32), 0.0)
}

pub fn title_brand(_theme: &Theme) -> container::Style {
    solid(YELLOW, Color::BLACK, rgb(169, 138, 50), 3.0)
}

pub fn title_bar_button(_theme: &Theme, status: button::Status) -> button::Style {
    let background = match status {
        button::Status::Hovered => Some(Background::Color(Color::from_rgba8(255, 255, 255, 0.12))),
        button::Status::Pressed => Some(Background::Color(Color::from_rgba8(0, 0, 0, 0.28))),
        button::Status::Disabled => Some(Background::Color(Color::TRANSPARENT)),
        button::Status::Active => None,
    };
    button::Style {
        background,
        text_color: Color::WHITE,
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: radii(4.0),
        },
        shadow: Shadow::default(),
    }
}

pub fn title_close_button(_theme: &Theme, status: button::Status) -> button::Style {
    let background = match status {
        button::Status::Hovered => Some(Background::Color(rgb(200, 74, 74))),
        button::Status::Pressed => Some(Background::Color(rgb(143, 42, 42))),
        button::Status::Disabled => Some(Background::Color(Color::TRANSPARENT)),
        button::Status::Active => None,
    };
    button::Style {
        background,
        text_color: Color::WHITE,
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: radii(4.0),
        },
        shadow: Shadow::default(),
    }
}

pub fn title_bar_toggle(active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let background = if active {
            YELLOW
        } else {
            match status {
                button::Status::Hovered => rgb(59, 118, 150),
                button::Status::Pressed => rgb(27, 64, 86),
                button::Status::Disabled => rgb(42, 63, 80),
                button::Status::Active => rgb(45, 90, 116),
            }
        };
        button::Style {
            background: Some(Background::Color(background)),
            text_color: if active { ON_YELLOW } else { Color::WHITE },
            border: Border {
                color: if active {
                    YELLOW_BORDER
                } else {
                    rgb(112, 150, 173)
                },
                width: 1.0,
                radius: radii(4.0),
            },
            shadow: Shadow::default(),
        }
    }
}

pub fn work_frame(_theme: &Theme) -> container::Style {
    container::Style {
        text_color: Some(Color::WHITE),
        background: Some(Background::Color(TAB_TEAL)),
        border: Border {
            color: rgb(11, 26, 37),
            width: 1.0,
            radius: radii(8.0),
        },
        shadow: panel_shadow(),
    }
}

pub fn frame_separator(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(rgb(23, 55, 74))),
        ..container::Style::default()
    }
}

pub fn display_panel(_theme: &Theme) -> container::Style {
    container::Style {
        text_color: Some(DISPLAY_TEXT),
        background: Some(Background::Color(DISPLAY_BLUE)),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: border::Radius {
                top_left: 0.0,
                top_right: 0.0,
                bottom_right: 6.0,
                bottom_left: 6.0,
            },
        },
        shadow: Shadow::default(),
    }
}

pub fn display_toolbar(_theme: &Theme) -> container::Style {
    container::Style {
        text_color: Some(Color::WHITE),
        background: Some(Background::Color(TAB_TEAL)),
        border: Border {
            color: TAB_TEAL,
            width: 0.0,
            radius: border::Radius {
                top_left: 7.0,
                top_right: 7.0,
                bottom_right: 0.0,
                bottom_left: 0.0,
            },
        },
        ..container::Style::default()
    }
}

pub fn keypad_panel(_theme: &Theme) -> container::Style {
    container::Style {
        text_color: Some(SECONDARY_TEXT),
        background: Some(Background::Color(SURFACE)),
        border: Border {
            color: BORDER,
            width: 1.0,
            radius: radii(8.0),
        },
        shadow: panel_shadow(),
    }
}

pub fn status_toggle(active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let (background, text_color, border_color) = if active {
            (YELLOW, ON_YELLOW, YELLOW_BORDER)
        } else {
            match status {
                button::Status::Hovered => (rgb(59, 120, 151), Color::WHITE, rgb(142, 186, 209)),
                button::Status::Pressed => (rgb(28, 66, 88), Color::WHITE, rgb(45, 88, 112)),
                button::Status::Disabled => {
                    (Color::TRANSPARENT, rgb(137, 158, 175), Color::TRANSPARENT)
                }
                button::Status::Active => (Color::TRANSPARENT, Color::WHITE, Color::TRANSPARENT),
            }
        };
        button::Style {
            background: Some(Background::Color(background)),
            text_color,
            border: Border {
                color: border_color,
                width: if active { 1.0 } else { 0.0 },
                radius: radii(4.0),
            },
            shadow: Shadow::default(),
        }
    }
}

pub fn calculator_tab(active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let (background, text_color, border_color) = if active {
            (YELLOW, ON_YELLOW, YELLOW_BORDER)
        } else {
            match status {
                button::Status::Hovered => (rgb(46, 72, 92), TAB_TEXT, rgb(91, 126, 150)),
                button::Status::Pressed => (rgb(26, 43, 56), TAB_TEXT, rgb(57, 92, 116)),
                button::Status::Disabled => {
                    (rgb(28, 40, 51), BUTTON_TEXT_DISABLED, rgb(54, 72, 88))
                }
                button::Status::Active => (TAB_IDLE, TAB_TEXT, rgb(64, 90, 111)),
            }
        };
        button::Style {
            background: Some(Background::Color(background)),
            text_color,
            border: Border {
                color: border_color,
                width: 1.0,
                radius: radii(5.0),
            },
            shadow: if active {
                Shadow::default()
            } else {
                control_shadow()
            },
        }
    }
}

pub fn keypad_button(_theme: &Theme, status: button::Status) -> button::Style {
    let (background, text_color, border_color) = match status {
        button::Status::Hovered => (BUTTON_HOVER, SECONDARY_TEXT, rgb(112, 145, 168)),
        button::Status::Pressed => (BUTTON_PRESSED, SECONDARY_TEXT, rgb(78, 108, 130)),
        button::Status::Disabled => (BUTTON_DISABLED, BUTTON_TEXT_DISABLED, rgb(52, 71, 88)),
        button::Status::Active => (BUTTON_FACE, SECONDARY_TEXT, BUTTON_BORDER),
    };
    simple_button(background, text_color, border_color, 5.0, control_shadow())
}

pub fn keypad_button_red(theme: &Theme, status: button::Status) -> button::Style {
    let mut style = keypad_button(theme, status);
    style.text_color = if matches!(status, button::Status::Disabled) {
        BUTTON_TEXT_DISABLED
    } else {
        RED
    };
    style
}

pub fn editor_resize_bar(hovered: bool, dragging: bool) -> impl Fn(&Theme) -> container::Style {
    move |_theme| {
        let background = if dragging {
            rgb(42, 98, 123)
        } else if hovered {
            rgb(39, 65, 86)
        } else {
            rgb(27, 42, 55)
        };
        container::Style {
            background: Some(Background::Color(background)),
            border: Border {
                color: if dragging { TAB_TEAL } else { rgb(57, 81, 102) },
                width: 1.0,
                radius: border::Radius {
                    top_left: 5.0,
                    top_right: 5.0,
                    bottom_right: 0.0,
                    bottom_left: 0.0,
                },
            },
            ..container::Style::default()
        }
    }
}

pub fn editor_resize_grip(hovered: bool, dragging: bool) -> impl Fn(&Theme) -> container::Style {
    let color = if dragging {
        YELLOW
    } else if hovered {
        rgb(217, 236, 250)
    } else {
        rgb(142, 166, 185)
    };
    move |_theme| container::Style {
        background: Some(Background::Color(color)),
        border: Border {
            radius: radii(1.0),
            ..Border::default()
        },
        ..container::Style::default()
    }
}

pub fn menu_item_button(focused: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let background = if focused {
            MENU_FOCUS
        } else {
            match status {
                button::Status::Hovered => MENU_HOVER,
                button::Status::Pressed => MENU_PRESSED,
                button::Status::Disabled | button::Status::Active => Color::TRANSPARENT,
            }
        };
        button::Style {
            background: Some(Background::Color(background)),
            text_color: if focused {
                Color::WHITE
            } else {
                SECONDARY_TEXT
            },
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: radii(4.0),
            },
            shadow: Shadow::default(),
        }
    }
}

pub fn menu_choice_button(
    active: bool,
    focused: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let (background, text_color, border_color, border_width) = if active {
            (
                YELLOW,
                ON_YELLOW,
                if focused {
                    TEXT_BLUE
                } else {
                    YELLOW_DARK_BORDER
                },
                if focused { 2.0 } else { 1.0 },
            )
        } else if focused {
            (MENU_FOCUS, Color::WHITE, rgb(14, 50, 70), 1.0)
        } else {
            let (background, border_color) = match status {
                button::Status::Hovered => (rgb(38, 61, 80), rgb(74, 104, 127)),
                button::Status::Pressed => (rgb(23, 39, 51), rgb(54, 85, 108)),
                button::Status::Disabled => (rgb(28, 39, 49), rgb(46, 64, 80)),
                button::Status::Active => (rgb(28, 42, 54), rgb(60, 83, 103)),
            };
            (background, SECONDARY_TEXT, border_color, 1.0)
        };
        button::Style {
            background: Some(Background::Color(background)),
            text_color,
            border: Border {
                color: border_color,
                width: border_width,
                radius: radii(5.0),
            },
            shadow: Shadow::default(),
        }
    }
}

pub fn display_chip(active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let (background, text_color, border_color) = if active {
            (YELLOW, ON_YELLOW, YELLOW_BORDER)
        } else {
            match status {
                button::Status::Hovered => {
                    (rgb(59, 116, 146), rgb(241, 249, 255), rgb(141, 185, 209))
                }
                button::Status::Pressed => (rgb(25, 60, 82), rgb(241, 249, 255), rgb(34, 82, 109)),
                button::Status::Disabled => {
                    (rgb(41, 73, 93), rgb(189, 208, 222), rgb(110, 155, 181))
                }
                button::Status::Active => {
                    (rgb(47, 94, 123), rgb(241, 249, 255), rgb(110, 155, 181))
                }
            }
        };
        button::Style {
            background: Some(Background::Color(background)),
            text_color,
            border: Border {
                color: border_color,
                width: 1.0,
                radius: radii(4.0),
            },
            shadow: Shadow::default(),
        }
    }
}

pub fn prompter_row(selected: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let background = if selected {
            rgb(29, 106, 154)
        } else {
            match status {
                button::Status::Hovered => MENU_HOVER,
                button::Status::Pressed => MENU_PRESSED,
                _ => rgb(27, 39, 50),
            }
        };
        button::Style {
            background: Some(Background::Color(background)),
            text_color: if selected {
                Color::WHITE
            } else {
                SECONDARY_TEXT
            },
            border: Border {
                color: rgb(52, 74, 92),
                width: 0.0,
                radius: radii(0.0),
            },
            shadow: Shadow::default(),
        }
    }
}

pub fn history_row(armed: bool, newest: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let (background, text_color, border_color) = if armed {
            (YELLOW, ON_YELLOW, YELLOW_BORDER)
        } else if newest {
            (rgb(32, 57, 75), SECONDARY_TEXT, rgb(76, 119, 147))
        } else {
            let (background, border_color) = match status {
                button::Status::Hovered => (ROW_HOVER, rgb(74, 104, 127)),
                button::Status::Pressed => (ROW_PRESSED, rgb(100, 138, 164)),
                _ => (rgb(23, 35, 46), rgb(46, 69, 87)),
            };
            (background, SECONDARY_TEXT, border_color)
        };
        button::Style {
            background: Some(Background::Color(background)),
            text_color,
            border: Border {
                color: border_color,
                width: 1.0,
                radius: radii(6.0),
            },
            shadow: Shadow::default(),
        }
    }
}

pub fn modal_card(_theme: &Theme) -> container::Style {
    container::Style {
        text_color: Some(SECONDARY_TEXT),
        background: Some(Background::Color(SURFACE)),
        border: Border {
            color: BORDER,
            width: 1.0,
            radius: radii(8.0),
        },
        shadow: Shadow {
            color: Color::from_rgba8(0, 0, 0, 0.55),
            offset: Vector::new(0.0, 2.0),
            blur_radius: 5.0,
        },
    }
}

pub fn menu_panel(_theme: &Theme) -> container::Style {
    container::Style {
        text_color: Some(SECONDARY_TEXT),
        background: Some(Background::Color(MENU_BG)),
        border: Border {
            color: MENU_BORDER,
            width: 1.0,
            radius: radii(6.0),
        },
        shadow: Shadow {
            color: Color::from_rgba8(0, 0, 0, 0.52),
            offset: Vector::new(0.0, 3.0),
            blur_radius: 9.0,
        },
    }
}

pub fn menu_checkbox(checked: bool, focused: bool) -> impl Fn(&Theme) -> container::Style {
    move |_theme| container::Style {
        text_color: Some(ON_YELLOW),
        background: Some(Background::Color(if checked { YELLOW } else { INPUT })),
        border: Border {
            color: if checked {
                YELLOW_BORDER
            } else if focused {
                Color::WHITE
            } else {
                rgb(96, 122, 142)
            },
            width: 1.0,
            radius: radii(3.0),
        },
        ..container::Style::default()
    }
}

pub fn menu_separator(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(rgb(46, 67, 85))),
        ..container::Style::default()
    }
}

pub fn popup_panel(_theme: &Theme) -> container::Style {
    container::Style {
        text_color: Some(SECONDARY_TEXT),
        background: Some(Background::Color(rgb(26, 38, 49))),
        border: Border {
            color: rgb(59, 85, 105),
            width: 1.0,
            radius: radii(1.0),
        },
        shadow: Shadow {
            color: Color::from_rgba8(0, 0, 0, 0.55),
            offset: Vector::new(0.0, 2.0),
            blur_radius: 5.0,
        },
    }
}

pub fn expression_editor(_theme: &Theme, _status: text_editor::Status) -> text_editor::Style {
    text_editor::Style {
        background: Background::Color(Color::TRANSPARENT),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: radii(0.0),
        },
        icon: rgb(183, 223, 247),
        placeholder: rgb(127, 163, 186),
        value: DISPLAY_TEXT,
        selection: Color::from_rgba8(153, 210, 245, 0.30),
    }
}

pub fn expression_scrollable(_theme: &Theme, status: scrollable::Status) -> scrollable::Style {
    let (hovered, dragged) = rail_status(status);
    let scroller_color = if dragged {
        rgb(227, 245, 255)
    } else if hovered {
        rgb(185, 224, 247)
    } else {
        rgb(126, 182, 213)
    };
    let rail_color = if hovered || dragged {
        Color::from_rgba8(255, 255, 255, 0.14)
    } else {
        Color::from_rgba8(255, 255, 255, 0.08)
    };
    rail_style(scroller_color, rail_color)
}

pub fn memory_field(_theme: &Theme) -> container::Style {
    container::Style {
        text_color: Some(SECONDARY_TEXT),
        background: Some(Background::Color(rgb(19, 37, 49))),
        border: Border {
            color: rgb(58, 89, 111),
            width: 1.0,
            radius: radii(5.0),
        },
        shadow: Shadow::default(),
    }
}

pub fn editor_fit_toggle(active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let background = if active {
            YELLOW
        } else {
            match status {
                button::Status::Hovered => rgb(49, 93, 121),
                button::Status::Pressed => rgb(24, 55, 75),
                button::Status::Disabled => rgb(38, 63, 82),
                button::Status::Active => rgb(37, 68, 90),
            }
        };
        button::Style {
            background: Some(Background::Color(background)),
            text_color: if active && !matches!(status, button::Status::Disabled) {
                ON_YELLOW
            } else {
                rgb(216, 238, 252)
            },
            border: Border {
                color: if active {
                    YELLOW_BORDER
                } else {
                    rgb(90, 151, 184)
                },
                width: 1.0,
                radius: radii(4.0),
            },
            shadow: Shadow::default(),
        }
    }
}

pub fn form_input(_theme: &Theme, status: text_input::Status) -> text_input::Style {
    let focused = matches!(status, text_input::Status::Focused);
    let hovered = matches!(status, text_input::Status::Hovered);
    text_input::Style {
        background: Background::Color(INPUT),
        border: Border {
            color: if focused {
                FOCUS_BORDER
            } else if hovered {
                rgb(80, 109, 131)
            } else {
                rgb(52, 73, 90)
            },
            width: if focused { 2.0 } else { 1.0 },
            radius: radii(5.0),
        },
        icon: TEXT_BLUE,
        placeholder: PLACEHOLDER,
        value: SECONDARY_TEXT,
        selection: Color::from_rgba8(101, 176, 217, 0.35),
    }
}

pub fn menu_bar_button(open: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let (background, text_color, border_color, border_width) = if open {
            (
                Some(Background::Color(TAB_TEAL)),
                Color::WHITE,
                rgb(12, 34, 48),
                1.0,
            )
        } else {
            match status {
                button::Status::Hovered => (
                    Some(Background::Color(rgb(34, 57, 73))),
                    rgb(183, 221, 247),
                    rgb(70, 101, 122),
                    1.0,
                ),
                button::Status::Pressed => (
                    Some(Background::Color(rgb(24, 43, 58))),
                    rgb(183, 221, 247),
                    rgb(52, 82, 103),
                    1.0,
                ),
                button::Status::Disabled => (None, BUTTON_TEXT_DISABLED, Color::TRANSPARENT, 0.0),
                button::Status::Active => (None, SECONDARY_TEXT, Color::TRANSPARENT, 0.0),
            }
        };
        button::Style {
            background,
            text_color,
            border: Border {
                color: border_color,
                width: border_width,
                radius: radii(5.0),
            },
            shadow: Shadow::default(),
        }
    }
}

pub fn info_badge(_theme: &Theme) -> container::Style {
    container::Style {
        text_color: Some(Color::WHITE),
        background: Some(Background::Color(rgb(40, 118, 170))),
        ..container::Style::default()
    }
}

pub fn keyboard_slot_tile(
    selected: bool,
    drop_enabled: bool,
) -> impl Fn(&Theme) -> container::Style {
    move |_theme| {
        let (background, text_color, border_color) = if selected {
            (YELLOW, ON_YELLOW, YELLOW_BORDER)
        } else if drop_enabled {
            (rgb(61, 54, 28), rgb(255, 229, 155), YELLOW_BORDER)
        } else {
            (rgb(29, 44, 57), SECONDARY_TEXT, BORDER)
        };
        solid(background, text_color, border_color, 4.0)
    }
}

pub fn keyboard_inventory_row(selected: bool) -> impl Fn(&Theme) -> container::Style {
    move |_theme| container::Style {
        text_color: Some(if selected {
            Color::WHITE
        } else {
            SECONDARY_TEXT
        }),
        background: Some(Background::Color(if selected {
            rgb(43, 91, 117)
        } else {
            Color::TRANSPARENT
        })),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: radii(4.0),
        },
        ..container::Style::default()
    }
}

pub fn keyboard_drag_ghost(_theme: &Theme) -> container::Style {
    container::Style {
        text_color: Some(Color::WHITE),
        background: Some(Background::Color(rgb(27, 72, 96))),
        border: Border {
            color: YELLOW,
            width: 1.5,
            radius: radii(5.0),
        },
        shadow: Shadow {
            color: Color::from_rgba8(0, 0, 0, 0.55),
            offset: Vector::new(2.0, 4.0),
            blur_radius: 7.0,
        },
    }
}

pub fn secondary_window_background(_theme: &Theme) -> container::Style {
    container::Style {
        text_color: Some(SECONDARY_TEXT),
        background: Some(Background::Color(WINDOW_BG)),
        ..container::Style::default()
    }
}

pub fn secondary_card(_theme: &Theme) -> container::Style {
    container::Style {
        text_color: Some(SECONDARY_TEXT),
        background: Some(Background::Color(SURFACE)),
        border: Border {
            color: BORDER,
            width: 1.0,
            radius: radii(8.0),
        },
        shadow: Shadow {
            color: Color::from_rgba8(0, 0, 0, 0.30),
            offset: Vector::new(0.0, 1.0),
            blur_radius: 2.0,
        },
    }
}

pub fn secondary_panel(_theme: &Theme) -> container::Style {
    solid(PANEL, SECONDARY_TEXT, BORDER_SOFT, 6.0)
}

pub fn secondary_button(_theme: &Theme, status: button::Status) -> button::Style {
    let (background, text_color, border) = match status {
        button::Status::Hovered => (BUTTON_HOVER, SECONDARY_TEXT, rgb(112, 145, 168)),
        button::Status::Pressed => (BUTTON_PRESSED, SECONDARY_TEXT, rgb(78, 108, 130)),
        button::Status::Disabled => (BUTTON_DISABLED, BUTTON_TEXT_DISABLED, rgb(52, 71, 88)),
        button::Status::Active => (BUTTON_FACE, SECONDARY_TEXT, BUTTON_BORDER),
    };
    simple_button(background, text_color, border, 5.0, shadow())
}

pub fn secondary_primary_button(_theme: &Theme, status: button::Status) -> button::Style {
    let (background, border, text_color) = match status {
        button::Status::Hovered => (rgb(58, 128, 165), rgb(124, 176, 206), Color::WHITE),
        button::Status::Pressed => (rgb(26, 77, 105), rgb(18, 58, 80), Color::WHITE),
        button::Status::Disabled => (rgb(34, 49, 60), rgb(58, 77, 94), BUTTON_TEXT_DISABLED),
        button::Status::Active => (PRIMARY_BUTTON, rgb(103, 148, 176), Color::WHITE),
    };
    simple_button(background, text_color, border, 5.0, shadow())
}

pub fn secondary_tab(
    active: bool,
    enabled: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        if !enabled {
            return simple_button(
                rgb(27, 38, 48),
                BUTTON_TEXT_DISABLED,
                rgb(52, 71, 88),
                4.0,
                Shadow::default(),
            );
        }
        let (background, text_color, border) = if active {
            (YELLOW, ON_YELLOW, YELLOW_BORDER)
        } else {
            match status {
                button::Status::Hovered => (rgb(45, 71, 90), SECONDARY_TEXT, rgb(85, 118, 141)),
                button::Status::Pressed => (rgb(23, 43, 57), SECONDARY_TEXT, rgb(61, 92, 114)),
                button::Status::Disabled => {
                    (rgb(27, 38, 48), BUTTON_TEXT_DISABLED, rgb(52, 71, 88))
                }
                button::Status::Active => (rgb(37, 59, 76), SECONDARY_TEXT, rgb(71, 101, 123)),
            }
        };
        simple_button(background, text_color, border, 4.0, Shadow::default())
    }
}

pub fn secondary_row(selected: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let background = if selected {
            SELECTED_ROW
        } else {
            match status {
                button::Status::Hovered => ROW_HOVER,
                button::Status::Pressed => ROW_PRESSED,
                _ => Color::TRANSPARENT,
            }
        };
        button::Style {
            background: Some(Background::Color(background)),
            text_color: if selected {
                Color::WHITE
            } else {
                SECONDARY_TEXT
            },
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: radii(4.0),
            },
            shadow: Shadow::default(),
        }
    }
}

pub fn unit_choice_row(
    selected: bool,
    left: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    let accent = if left { UNIT_LEFT } else { UNIT_RIGHT };
    let strong = if left { UNIT_LEFT_BG } else { UNIT_RIGHT_BG };
    let soft = if left {
        UNIT_LEFT_SOFT
    } else {
        UNIT_RIGHT_SOFT
    };
    move |_theme, status| {
        let background = if selected {
            strong
        } else {
            match status {
                button::Status::Hovered => soft,
                button::Status::Pressed => rgb(36, 58, 72),
                _ => Color::TRANSPARENT,
            }
        };
        button::Style {
            background: Some(Background::Color(background)),
            text_color: if selected { Color::WHITE } else { accent },
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: radii(4.0),
            },
            shadow: Shadow::default(),
        }
    }
}

pub fn secondary_checkbox(checked: bool) -> impl Fn(&Theme) -> container::Style {
    move |_theme| {
        solid(
            if checked { YELLOW } else { INPUT },
            ON_YELLOW,
            if checked {
                YELLOW_BORDER
            } else {
                rgb(96, 122, 142)
            },
            4.0,
        )
    }
}

pub fn secondary_check_row(_theme: &Theme, status: button::Status) -> button::Style {
    let background = match status {
        button::Status::Hovered => Some(Background::Color(ROW_HOVER)),
        button::Status::Pressed => Some(Background::Color(ROW_PRESSED)),
        _ => None,
    };
    button::Style {
        background,
        text_color: SECONDARY_TEXT,
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: radii(4.0),
        },
        shadow: Shadow::default(),
    }
}

pub fn secondary_danger_button(_theme: &Theme, status: button::Status) -> button::Style {
    let (background, text_color, border) = match status {
        button::Status::Hovered => (
            Some(Background::Color(rgb(200, 74, 74))),
            Color::WHITE,
            rgb(228, 112, 112),
        ),
        button::Status::Pressed => (
            Some(Background::Color(rgb(143, 42, 42))),
            Color::WHITE,
            rgb(181, 77, 77),
        ),
        button::Status::Disabled => (None, BUTTON_TEXT_DISABLED, Color::TRANSPARENT),
        button::Status::Active => (None, RED, Color::TRANSPARENT),
    };
    button::Style {
        background,
        text_color,
        border: Border {
            color: border,
            width: if background.is_some() { 1.0 } else { 0.0 },
            radius: radii(5.0),
        },
        shadow: Shadow::default(),
    }
}

pub fn secondary_display(_theme: &Theme) -> container::Style {
    container::Style {
        text_color: Some(DISPLAY_TEXT),
        background: Some(Background::Color(DISPLAY_BLUE)),
        border: Border {
            color: rgb(75, 127, 159),
            width: 1.0,
            radius: radii(6.0),
        },
        ..container::Style::default()
    }
}

pub fn column_result_display(_theme: &Theme) -> container::Style {
    container::Style {
        text_color: Some(RESULT_TEXT),
        background: Some(Background::Color(RESULT_BG)),
        border: Border {
            color: rgb(154, 129, 58),
            width: 1.0,
            radius: radii(6.0),
        },
        ..container::Style::default()
    }
}

pub fn secondary_choice_card(selected: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        if selected {
            return button::Style {
                background: Some(Background::Color(CHOICE_SELECTED_BG)),
                text_color: CHOICE_SELECTED_TEXT,
                border: Border {
                    color: YELLOW_BORDER,
                    width: 2.0,
                    radius: radii(6.0),
                },
                shadow: shadow(),
            };
        }
        let background = hoverable(
            status,
            BUTTON_FACE,
            BUTTON_HOVER,
            BUTTON_PRESSED,
            BUTTON_DISABLED,
        );
        let text_color = if matches!(status, button::Status::Disabled) {
            BUTTON_TEXT_DISABLED
        } else {
            SECONDARY_TEXT
        };
        let border = match status {
            button::Status::Hovered => rgb(112, 145, 168),
            button::Status::Pressed => rgb(78, 108, 130),
            button::Status::Disabled => rgb(52, 71, 88),
            button::Status::Active => BUTTON_BORDER,
        };
        simple_button(background, text_color, border, 6.0, shadow())
    }
}

pub fn secondary_separator(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(rgb(52, 73, 90))),
        ..container::Style::default()
    }
}

pub fn secondary_scrollable(_theme: &Theme, status: scrollable::Status) -> scrollable::Style {
    let (hovered, dragged) = rail_status(status);
    let scroller_color = if dragged {
        rgb(156, 215, 245)
    } else if hovered {
        rgb(124, 179, 209)
    } else {
        rgb(88, 122, 146)
    };
    let rail_color = if hovered || dragged {
        Color::from_rgba8(255, 255, 255, 0.10)
    } else {
        Color::from_rgba8(255, 255, 255, 0.05)
    };
    rail_style(scroller_color, rail_color)
}

fn rail_status(status: scrollable::Status) -> (bool, bool) {
    match status {
        scrollable::Status::Hovered {
            is_vertical_scrollbar_hovered,
            ..
        } => (is_vertical_scrollbar_hovered, false),
        scrollable::Status::Dragged {
            is_vertical_scrollbar_dragged,
            ..
        } => (is_vertical_scrollbar_dragged, is_vertical_scrollbar_dragged),
        scrollable::Status::Active => (false, false),
    }
}

fn rail_style(scroller_color: Color, rail_color: Color) -> scrollable::Style {
    let vertical_rail = scrollable::Rail {
        background: Some(Background::Color(rail_color)),
        border: Border {
            radius: radii(3.0),
            ..Border::default()
        },
        scroller: scrollable::Scroller {
            color: scroller_color,
            border: Border {
                radius: radii(3.0),
                ..Border::default()
            },
        },
    };
    scrollable::Style {
        container: container::Style::default(),
        vertical_rail,
        horizontal_rail: vertical_rail,
        gap: None,
    }
}

pub fn display_divider(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(rgb(54, 105, 132))),
        ..container::Style::default()
    }
}

pub fn prompter_header(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(rgb(32, 59, 79))),
        ..container::Style::default()
    }
}

pub fn tooltip_box(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(rgb(14, 26, 36))),
        border: Border {
            color: rgb(88, 115, 136),
            width: 1.0,
            radius: radii(2.0),
        },
        ..container::Style::default()
    }
}
