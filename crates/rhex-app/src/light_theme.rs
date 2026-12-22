//! Paleta y estilos propios inspirados en la captura clásica de 455×399.
//!
//! No se carga ningún recurso del original: colores, bordes y textos son
//! propios y se construyen en código.

use iced::widget::{button, container, scrollable, text_editor, text_input};
use iced::{border, Background, Border, Color, Shadow, Theme, Vector};

const fn rgb(red: u8, green: u8, blue: u8) -> Color {
    Color::from_rgb(
        red as f32 / 255.0,
        green as f32 / 255.0,
        blue as f32 / 255.0,
    )
}

pub const DISPLAY_BLUE: Color = rgb(166, 214, 255);
pub const TEXT_BLUE: Color = rgb(18, 68, 108);
pub const STATUS_TEAL: Color = rgb(79, 136, 167);
pub const TAB_TEAL: Color = rgb(59, 101, 124);
pub const YELLOW: Color = rgb(255, 215, 77);
pub const BUTTON_FACE: Color = rgb(245, 249, 252);
pub const BUTTON_HOVER: Color = rgb(255, 255, 255);
pub const BUTTON_PRESSED: Color = rgb(188, 208, 222);
pub const BUTTON_DISABLED: Color = rgb(226, 232, 238);
pub const BUTTON_BORDER: Color = rgb(139, 158, 175);
pub const BUTTON_TEXT_DISABLED: Color = rgb(126, 142, 154);
pub const RED: Color = rgb(190, 28, 28);
pub const CONSTANT_GREEN: Color = rgb(0, 142, 42);
pub const MUTED_GRAY: Color = rgb(98, 108, 120);
pub const MENU_ICON: Color = rgb(48, 96, 127);
pub const MENU_ICON_FOCUSED: Color = rgb(232, 245, 253);
pub const SECONDARY_BACKGROUND: Color = rgb(218, 227, 234);
pub const SECONDARY_SURFACE: Color = rgb(246, 249, 252);
pub const SECONDARY_LIST: Color = rgb(251, 253, 255);
pub const SECONDARY_BORDER: Color = rgb(135, 157, 175);
pub const SECONDARY_BORDER_SOFT: Color = rgb(176, 194, 208);
pub const SECONDARY_TEXT: Color = rgb(24, 51, 70);
pub const SECONDARY_MUTED: Color = rgb(86, 108, 123);
pub const SECONDARY_ROW_HOVER: Color = rgb(225, 238, 248);
pub const SECONDARY_ROW_PRESSED: Color = rgb(191, 215, 232);
pub const UNIT_LEFT: Color = rgb(155, 58, 52);
pub const UNIT_RIGHT: Color = rgb(37, 103, 88);

fn radii(value: f32) -> border::Radius {
    border::Radius::from(value)
}

fn shadow() -> Shadow {
    Shadow {
        color: Color::from_rgba8(0, 0, 0, 0.26),
        offset: Vector::new(0.0, 1.0),
        blur_radius: 1.5,
    }
}

/// Sombra corta y suave de las tarjetas de la ventana principal.
fn panel_shadow() -> Shadow {
    Shadow {
        color: Color::from_rgba8(21, 47, 65, 0.16),
        offset: Vector::new(0.0, 1.0),
        blur_radius: 2.0,
    }
}

/// Relieve mínimo de las teclas, alineado con el de las ventanas secundarias.
fn control_shadow() -> Shadow {
    Shadow {
        color: Color::from_rgba8(21, 47, 65, 0.18),
        offset: Vector::new(0.0, 1.0),
        blur_radius: 1.0,
    }
}

/// Fondo general de la ventana.
pub fn window_background(_theme: &Theme) -> container::Style {
    container::Style {
        text_color: Some(SECONDARY_TEXT),
        background: Some(Background::Color(SECONDARY_BACKGROUND)),
        ..container::Style::default()
    }
}

/// Contorno exterior de una ventana: 1 px y el mismo tono que el borde de los
/// menús desplegables. Se pinta como capa superior para no alterar el layout.
pub fn window_border(_theme: &Theme) -> container::Style {
    container::Style {
        border: Border {
            color: Color::from_rgb8(103, 119, 134),
            width: 1.0,
            radius: radii(0.0),
        },
        ..container::Style::default()
    }
}

/// Fondo de la barra de título propia.
pub fn title_bar(_theme: &Theme) -> container::Style {
    container::Style {
        text_color: Some(Color::WHITE),
        background: Some(Background::Color(Color::from_rgb8(43, 82, 103))),
        border: Border {
            color: Color::from_rgb8(25, 53, 67),
            width: 1.0,
            radius: radii(0.0),
        },
        ..container::Style::default()
    }
}

/// Marca pequeña de la barra de título.
pub fn title_brand(_theme: &Theme) -> container::Style {
    container::Style {
        text_color: Some(Color::BLACK),
        background: Some(Background::Color(YELLOW)),
        border: Border {
            color: Color::from_rgb8(160, 126, 25),
            width: 1.0,
            radius: radii(3.0),
        },
        ..container::Style::default()
    }
}

/// Botón normal de la barra de título (minimizar).
pub fn title_bar_button(_theme: &Theme, status: button::Status) -> button::Style {
    let background = match status {
        button::Status::Hovered => Some(Background::Color(Color::from_rgba8(255, 255, 255, 0.14))),
        button::Status::Pressed => Some(Background::Color(Color::from_rgba8(0, 0, 0, 0.22))),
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

/// Botón de cerrar de la barra de título: rojo al pasar el ratón.
pub fn title_close_button(_theme: &Theme, status: button::Status) -> button::Style {
    let background = match status {
        button::Status::Hovered => Some(Background::Color(RED)),
        button::Status::Pressed => Some(Background::Color(Color::from_rgb8(140, 18, 18))),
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

/// Alternancia «Siempre encima» de la barra de título.
pub fn title_bar_toggle(active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let background = if active {
            YELLOW
        } else {
            match status {
                button::Status::Hovered => Color::from_rgb8(65, 108, 131),
                button::Status::Pressed => Color::from_rgb8(27, 62, 81),
                button::Status::Disabled => Color::from_rgb8(63, 92, 108),
                button::Status::Active => Color::from_rgb8(53, 93, 116),
            }
        };
        button::Style {
            background: Some(Background::Color(background)),
            text_color: if active { Color::BLACK } else { Color::WHITE },
            border: Border {
                color: if active {
                    Color::from_rgb8(160, 126, 25)
                } else {
                    Color::from_rgb8(119, 156, 177)
                },
                width: 1.0,
                radius: radii(4.0),
            },
            shadow: Shadow::default(),
        }
    }
}

/// Marco continuo de trabajo: barra del visor, pantalla azul y las dos
/// franjas inferiores comparten el azul petróleo y un único borde redondeado.
pub fn work_frame(_theme: &Theme) -> container::Style {
    container::Style {
        text_color: Some(Color::WHITE),
        background: Some(Background::Color(TAB_TEAL)),
        border: Border {
            color: Color::from_rgb8(25, 53, 67),
            width: 1.0,
            radius: radii(8.0),
        },
        shadow: panel_shadow(),
    }
}

/// Línea fina que separa las dos franjas inferiores dentro del marco.
pub fn frame_separator(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(Color::from_rgb8(29, 67, 88))),
        ..container::Style::default()
    }
}

/// Fondo de la pantalla azul de trabajo dentro del marco.
pub fn display_panel(_theme: &Theme) -> container::Style {
    container::Style {
        text_color: Some(TEXT_BLUE),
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

/// Barra de herramientas de la pantalla: `grp`, `dec` y las bases.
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

/// Tarjeta clara de la botonera y de los accesos inferiores.
pub fn keypad_panel(_theme: &Theme) -> container::Style {
    container::Style {
        text_color: Some(SECONDARY_TEXT),
        background: Some(Background::Color(SECONDARY_SURFACE)),
        border: Border {
            color: SECONDARY_BORDER,
            width: 1.0,
            radius: radii(8.0),
        },
        shadow: panel_shadow(),
    }
}

/// Conmutador de una base de salida sobre la barra oscura del visor.
pub fn status_toggle(active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let (background, text_color, border_color) = if active {
            (YELLOW, Color::BLACK, Color::from_rgb8(143, 115, 32))
        } else {
            match status {
                button::Status::Hovered => (
                    Color::from_rgb8(74, 124, 151),
                    Color::WHITE,
                    Color::from_rgb8(127, 166, 187),
                ),
                button::Status::Pressed => (
                    Color::from_rgb8(38, 78, 101),
                    Color::WHITE,
                    Color::from_rgb8(34, 70, 91),
                ),
                _ => (Color::TRANSPARENT, Color::WHITE, Color::TRANSPARENT),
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

/// Botón de pestaña de calculadora y de conjunto de teclado. El estado activo
/// usa el amarillo de la casa; el resto son teclas claras con relieve suave.
pub fn calculator_tab(active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let (background, text_color, border_color) = if active {
            (YELLOW, Color::BLACK, Color::from_rgb8(143, 115, 32))
        } else {
            match status {
                button::Status::Hovered => (
                    Color::from_rgb8(255, 255, 255),
                    SECONDARY_TEXT,
                    Color::from_rgb8(84, 111, 130),
                ),
                button::Status::Pressed => (
                    Color::from_rgb8(190, 208, 222),
                    SECONDARY_TEXT,
                    Color::from_rgb8(75, 103, 124),
                ),
                _ => (
                    Color::from_rgb8(232, 240, 246),
                    SECONDARY_TEXT,
                    Color::from_rgb8(155, 177, 193),
                ),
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

/// Botón de la botonera principal, con relieve claro.
pub fn keypad_button(_theme: &Theme, status: button::Status) -> button::Style {
    let (background, text_color, border_color) = match status {
        button::Status::Hovered => (BUTTON_HOVER, SECONDARY_TEXT, Color::from_rgb8(84, 111, 130)),
        button::Status::Pressed => (
            BUTTON_PRESSED,
            SECONDARY_TEXT,
            Color::from_rgb8(75, 103, 124),
        ),
        button::Status::Disabled => (
            BUTTON_DISABLED,
            BUTTON_TEXT_DISABLED,
            Color::from_rgb8(180, 194, 205),
        ),
        button::Status::Active => (BUTTON_FACE, SECONDARY_TEXT, BUTTON_BORDER),
    };
    button::Style {
        background: Some(Background::Color(background)),
        text_color,
        border: Border {
            color: border_color,
            width: 1.0,
            radius: radii(5.0),
        },
        shadow: control_shadow(),
    }
}

/// Botón de la botonera principal con texto rojo (tecla C).
pub fn keypad_button_red(theme: &Theme, status: button::Status) -> button::Style {
    let mut style = keypad_button(theme, status);
    style.text_color = if matches!(status, button::Status::Disabled) {
        BUTTON_TEXT_DISABLED
    } else {
        RED
    };
    style
}

/// Fondo de la barra horizontal de altura del editor: gris azulado en reposo,
/// azul claro al pasar el puntero y verde azulado mientras se arrastra.
fn editor_resize_background(hovered: bool, dragging: bool) -> Color {
    if dragging {
        STATUS_TEAL
    } else if hovered {
        Color::from_rgb8(190, 213, 229)
    } else {
        Color::from_rgb8(199, 208, 218)
    }
}

/// Contenedor de la barra horizontal que ajusta la altura del editor. Ocupa
/// todo el ancho del pie, con las esquinas superiores redondeadas y la base
/// recta.
pub fn editor_resize_bar(hovered: bool, dragging: bool) -> impl Fn(&Theme) -> container::Style {
    move |_theme| container::Style {
        background: Some(Background::Color(editor_resize_background(
            hovered, dragging,
        ))),
        border: Border {
            color: if dragging {
                TAB_TEAL
            } else {
                Color::from_rgb8(139, 152, 168)
            },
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

/// Cada uno de los tres trazos del asa de la barra de altura.
pub fn editor_resize_grip(hovered: bool, dragging: bool) -> impl Fn(&Theme) -> container::Style {
    let color = if dragging {
        YELLOW
    } else if hovered {
        TEXT_BLUE
    } else {
        Color::from_rgb8(88, 110, 130)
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

/// Acción de un menú desplegable. El resaltado es el mismo para el puntero y
/// para el teclado; las filas no llevan relieve ni borde propio.
pub fn menu_item_button(focused: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let background = if focused {
            Color::from_rgb8(40, 95, 128)
        } else {
            match status {
                button::Status::Hovered => Color::from_rgb8(225, 237, 247),
                button::Status::Pressed => Color::from_rgb8(192, 211, 227),
                button::Status::Disabled | button::Status::Active => Color::TRANSPARENT,
            }
        };
        button::Style {
            background: Some(Background::Color(background)),
            text_color: if focused { Color::WHITE } else { Color::BLACK },
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: radii(4.0),
            },
            shadow: Shadow::default(),
        }
    }
}

/// Opción segmentada dentro de Edición (sistema numérico, medida angular).
pub fn menu_choice_button(
    active: bool,
    focused: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let (background, text_color, border_color, border_width) = if active {
            (
                YELLOW,
                Color::BLACK,
                if focused {
                    TEXT_BLUE
                } else {
                    Color::from_rgb8(134, 111, 43)
                },
                if focused { 2.0 } else { 1.0 },
            )
        } else if focused {
            (
                Color::from_rgb8(40, 95, 128),
                Color::WHITE,
                Color::from_rgb8(26, 66, 90),
                1.0,
            )
        } else {
            let (background, border_color) = match status {
                button::Status::Hovered => (
                    Color::from_rgb8(225, 237, 247),
                    Color::from_rgb8(146, 170, 188),
                ),
                button::Status::Pressed => (
                    Color::from_rgb8(192, 211, 227),
                    Color::from_rgb8(106, 136, 158),
                ),
                button::Status::Disabled => (
                    Color::from_rgb8(241, 243, 246),
                    Color::from_rgb8(180, 188, 197),
                ),
                button::Status::Active => (
                    Color::from_rgb8(250, 251, 253),
                    Color::from_rgb8(126, 140, 154),
                ),
            };
            (background, Color::BLACK, border_color, 1.0)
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

/// Botón en pastilla de la barra oscura del visor (`grp` y `dec`). Se separa
/// de las bases, que no tienen cara clara salvo cuando están activas.
pub fn display_chip(active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let (background, text_color, border_color) = if active {
            (YELLOW, Color::BLACK, Color::from_rgb8(143, 115, 32))
        } else {
            match status {
                button::Status::Hovered => (
                    Color::from_rgb8(244, 250, 254),
                    SECONDARY_TEXT,
                    Color::from_rgb8(104, 137, 159),
                ),
                button::Status::Pressed => (
                    Color::from_rgb8(190, 208, 222),
                    SECONDARY_TEXT,
                    Color::from_rgb8(75, 103, 124),
                ),
                button::Status::Disabled => (
                    Color::from_rgb8(107, 135, 153),
                    Color::from_rgb8(205, 218, 228),
                    Color::from_rgb8(107, 135, 153),
                ),
                button::Status::Active => (
                    Color::from_rgb8(226, 238, 247),
                    SECONDARY_TEXT,
                    Color::from_rgb8(124, 155, 177),
                ),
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

/// Fila seleccionada del prompter.
pub fn prompter_row(selected: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let background = if selected {
            Color::from_rgb8(0, 120, 215)
        } else {
            match status {
                button::Status::Hovered => Color::from_rgb8(218, 232, 246),
                _ => Color::from_rgb8(242, 245, 249),
            }
        };
        button::Style {
            background: Some(Background::Color(background)),
            text_color: if selected { Color::WHITE } else { Color::BLACK },
            border: Border {
                color: Color::from_rgb8(199, 205, 214),
                width: 0.0,
                radius: radii(0.0),
            },
            shadow: Shadow::default(),
        }
    }
}

/// Fila del historial. La entrada más reciente se distingue en azul suave y
/// la que espera confirmación se marca en amarillo, como los estados activos
/// del resto de la aplicación.
pub fn history_row(armed: bool, newest: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let background = if armed {
            YELLOW
        } else if newest {
            Color::from_rgb8(225, 239, 249)
        } else {
            match status {
                button::Status::Hovered => SECONDARY_ROW_HOVER,
                button::Status::Pressed => SECONDARY_ROW_PRESSED,
                _ => Color::from_rgb8(244, 248, 251),
            }
        };
        button::Style {
            background: Some(Background::Color(background)),
            text_color: SECONDARY_TEXT,
            border: Border {
                color: if armed {
                    Color::from_rgb8(151, 124, 37)
                } else if newest {
                    Color::from_rgb8(139, 172, 196)
                } else {
                    Color::from_rgb8(186, 202, 214)
                },
                width: 1.0,
                radius: radii(6.0),
            },
            shadow: Shadow::default(),
        }
    }
}

/// Tarjeta blanca de un modal.
pub fn modal_card(_theme: &Theme) -> container::Style {
    container::Style {
        text_color: Some(SECONDARY_TEXT),
        background: Some(Background::Color(SECONDARY_SURFACE)),
        border: Border {
            color: SECONDARY_BORDER,
            width: 1.0,
            radius: radii(8.0),
        },
        shadow: Shadow {
            color: Color::from_rgba8(0, 0, 0, 0.35),
            offset: Vector::new(0.0, 2.0),
            blur_radius: 5.0,
        },
    }
}

/// Panel flotante de un menú desplegable: una sola tarjeta con esquinas
/// suaves y sombra, en lugar de una pila de botones con relieve.
pub fn menu_panel(_theme: &Theme) -> container::Style {
    container::Style {
        text_color: Some(Color::from_rgb8(20, 30, 40)),
        background: Some(Background::Color(Color::from_rgb8(250, 251, 253))),
        border: Border {
            color: Color::from_rgb8(103, 119, 134),
            width: 1.0,
            radius: radii(6.0),
        },
        shadow: Shadow {
            color: Color::from_rgba8(0, 0, 0, 0.32),
            offset: Vector::new(0.0, 3.0),
            blur_radius: 9.0,
        },
    }
}

/// Casilla de verificación de una opción conmutativa del menú.
pub fn menu_checkbox(checked: bool, focused: bool) -> impl Fn(&Theme) -> container::Style {
    move |_theme| container::Style {
        text_color: Some(Color::BLACK),
        background: Some(Background::Color(if checked {
            YELLOW
        } else {
            Color::WHITE
        })),
        border: Border {
            color: if checked {
                Color::from_rgb8(134, 111, 43)
            } else if focused {
                Color::from_rgb8(255, 255, 255)
            } else {
                Color::from_rgb8(126, 140, 154)
            },
            width: 1.0,
            radius: radii(3.0),
        },
        ..container::Style::default()
    }
}

/// Filete horizontal o vertical que separa grupos de acciones.
pub fn menu_separator(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(Color::from_rgb8(208, 217, 226))),
        ..container::Style::default()
    }
}

/// Panel del prompter.
pub fn popup_panel(_theme: &Theme) -> container::Style {
    container::Style {
        text_color: Some(Color::BLACK),
        background: Some(Background::Color(Color::from_rgb8(243, 246, 250))),
        border: Border {
            color: Color::from_rgb8(75, 84, 96),
            width: 1.0,
            radius: radii(1.0),
        },
        shadow: Shadow {
            color: Color::from_rgba8(0, 0, 0, 0.35),
            offset: Vector::new(0.0, 2.0),
            blur_radius: 5.0,
        },
    }
}

/// Estilo transparente del editor de expresión.
pub fn expression_editor(_theme: &Theme, _status: text_editor::Status) -> text_editor::Style {
    text_editor::Style {
        background: Background::Color(Color::TRANSPARENT),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: radii(0.0),
        },
        icon: TEXT_BLUE,
        placeholder: Color::from_rgb8(84, 128, 158),
        value: TEXT_BLUE,
        selection: Color::from_rgba8(18, 68, 108, 0.25),
    }
}

/// Barra de desplazamiento vertical propia del editor de expresión. Solo se
/// dibuja cuando el texto no cabe en las filas visibles.
pub fn expression_scrollable(_theme: &Theme, status: scrollable::Status) -> scrollable::Style {
    let (hovered, dragged) = match status {
        scrollable::Status::Hovered {
            is_vertical_scrollbar_hovered,
            ..
        } => (is_vertical_scrollbar_hovered, false),
        scrollable::Status::Dragged {
            is_vertical_scrollbar_dragged,
            ..
        } => (is_vertical_scrollbar_dragged, is_vertical_scrollbar_dragged),
        scrollable::Status::Active => (false, false),
    };
    let scroller_color = if dragged {
        Color::from_rgb8(54, 108, 142)
    } else if hovered {
        Color::from_rgb8(35, 96, 138)
    } else {
        TEXT_BLUE
    };
    let rail_color = if hovered || dragged {
        Color::from_rgba8(18, 68, 108, 0.12)
    } else {
        Color::from_rgba8(18, 68, 108, 0.06)
    };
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

/// Campo de lectura de la memoria: superficie azul muy clara, borde fino y
/// esquinas suaves, a juego con las tarjetas de la ventana principal.
pub fn memory_field(_theme: &Theme) -> container::Style {
    container::Style {
        text_color: Some(SECONDARY_TEXT),
        background: Some(Background::Color(Color::from_rgb8(242, 248, 253))),
        border: Border {
            color: Color::from_rgb8(151, 174, 192),
            width: 1.0,
            radius: radii(5.0),
        },
        shadow: Shadow::default(),
    }
}

/// Botón de la alternativa de escalar el texto: azul claro en reposo y
/// amarillo cuando está activo, como el resto de conmutadores de la ventana.
pub fn editor_fit_toggle(active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let background = if active {
            YELLOW
        } else {
            match status {
                button::Status::Hovered => Color::from_rgb8(218, 236, 248),
                button::Status::Pressed => Color::from_rgb8(166, 202, 226),
                _ => Color::from_rgb8(194, 222, 240),
            }
        };
        button::Style {
            background: Some(Background::Color(background)),
            text_color: TEXT_BLUE,
            border: Border {
                color: STATUS_TEAL,
                width: 1.0,
                radius: radii(4.0),
            },
            shadow: Shadow::default(),
        }
    }
}

/// Campo de texto de los formularios de usuario. Comparte la paleta de las
/// ventanas secundarias, con un borde azul más grueso al recibir el foco.
pub fn form_input(_theme: &Theme, status: text_input::Status) -> text_input::Style {
    let focused = matches!(status, text_input::Status::Focused);
    let hovered = matches!(status, text_input::Status::Hovered);
    text_input::Style {
        background: Background::Color(Color::WHITE),
        border: Border {
            color: if focused {
                TAB_TEAL
            } else if hovered {
                SECONDARY_BORDER
            } else {
                SECONDARY_BORDER_SOFT
            },
            width: if focused { 2.0 } else { 1.0 },
            radius: radii(5.0),
        },
        icon: TEXT_BLUE,
        placeholder: Color::from_rgb8(111, 130, 145),
        value: SECONDARY_TEXT,
        selection: Color::from_rgba8(59, 101, 124, 0.32),
    }
}

/// Entrada de la barra de menús. El menú abierto se ve como una pestaña
/// activa; al pasar el puntero por otra entrada se ilumina para invitar a
/// cambiar de menú sin cerrar primero el actual.
pub fn menu_bar_button(open: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let (background, text_color, border_color, border_width) = if open {
            (
                Some(Background::Color(TAB_TEAL)),
                Color::WHITE,
                Color::from_rgb8(23, 55, 72),
                1.0,
            )
        } else {
            match status {
                button::Status::Hovered => (
                    Some(Background::Color(Color::from_rgb8(229, 240, 249))),
                    TEXT_BLUE,
                    Color::from_rgb8(154, 179, 197),
                    1.0,
                ),
                button::Status::Pressed => (
                    Some(Background::Color(Color::from_rgb8(194, 215, 231))),
                    TEXT_BLUE,
                    Color::from_rgb8(112, 144, 166),
                    1.0,
                ),
                button::Status::Disabled => (None, MUTED_GRAY, Color::TRANSPARENT, 0.0),
                button::Status::Active => {
                    (None, Color::from_rgb8(20, 30, 40), Color::TRANSPARENT, 0.0)
                }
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

/// Etiqueta azul `info`.
pub fn info_badge(_theme: &Theme) -> container::Style {
    container::Style {
        text_color: Some(Color::WHITE),
        background: Some(Background::Color(Color::from_rgb8(43, 134, 216))),
        ..container::Style::default()
    }
}

/// Tecla de la vista previa de configuración.
pub fn keyboard_slot_tile(
    selected: bool,
    drop_enabled: bool,
) -> impl Fn(&Theme) -> container::Style {
    move |_theme| {
        let background = if selected {
            YELLOW
        } else if drop_enabled {
            Color::from_rgb8(255, 247, 207)
        } else {
            Color::from_rgb8(250, 252, 254)
        };
        container::Style {
            text_color: Some(SECONDARY_TEXT),
            background: Some(Background::Color(background)),
            border: Border {
                color: if selected {
                    Color::from_rgb8(143, 115, 32)
                } else {
                    SECONDARY_BORDER
                },
                width: 1.0,
                radius: radii(4.0),
            },
            shadow: Shadow::default(),
        }
    }
}

/// Fila del inventario de teclas: seleccionable y arrastrable.
pub fn keyboard_inventory_row(selected: bool) -> impl Fn(&Theme) -> container::Style {
    move |_theme| container::Style {
        text_color: Some(if selected {
            Color::WHITE
        } else {
            SECONDARY_TEXT
        }),
        background: Some(Background::Color(if selected {
            Color::from_rgb8(43, 82, 103)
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

/// Ficha flotante que sigue al puntero mientras se arrastra una tecla.
///
/// Usa el azul petróleo de la barra de título con filo amarillo para que el
/// arrastre se distinga de las teclas fijas de la vista previa.
pub fn keyboard_drag_ghost(_theme: &Theme) -> container::Style {
    container::Style {
        text_color: Some(Color::WHITE),
        background: Some(Background::Color(Color::from_rgb8(29, 70, 93))),
        border: Border {
            color: YELLOW,
            width: 1.5,
            radius: radii(5.0),
        },
        shadow: Shadow {
            color: Color::from_rgba8(8, 26, 38, 0.42),
            offset: Vector::new(2.0, 4.0),
            blur_radius: 7.0,
        },
    }
}

/// Fondo de las ventanas secundarias: gris azulado claro, en la misma familia
/// que la ventana principal y sus paneles.
pub fn secondary_window_background(_theme: &Theme) -> container::Style {
    container::Style {
        text_color: Some(SECONDARY_TEXT),
        background: Some(Background::Color(SECONDARY_BACKGROUND)),
        ..container::Style::default()
    }
}

/// Tarjeta principal de una ventana secundaria o de un grupo de controles.
pub fn secondary_card(_theme: &Theme) -> container::Style {
    container::Style {
        text_color: Some(SECONDARY_TEXT),
        background: Some(Background::Color(SECONDARY_SURFACE)),
        border: Border {
            color: SECONDARY_BORDER,
            width: 1.0,
            radius: radii(8.0),
        },
        shadow: Shadow {
            color: Color::from_rgba8(21, 47, 65, 0.14),
            offset: Vector::new(0.0, 1.0),
            blur_radius: 2.0,
        },
    }
}

/// Panel interior de listas, tablas y campos agrupados.
pub fn secondary_panel(_theme: &Theme) -> container::Style {
    container::Style {
        text_color: Some(SECONDARY_TEXT),
        background: Some(Background::Color(SECONDARY_LIST)),
        border: Border {
            color: SECONDARY_BORDER_SOFT,
            width: 1.0,
            radius: radii(6.0),
        },
        ..container::Style::default()
    }
}

/// Botón normal de las ventanas secundarias, con la misma cara clara y relieve
/// suave de las teclas de la calculadora.
pub fn secondary_button(_theme: &Theme, status: button::Status) -> button::Style {
    let (background, text_color, border) = match status {
        button::Status::Hovered => (
            Color::from_rgb8(250, 252, 254),
            SECONDARY_TEXT,
            Color::from_rgb8(84, 111, 130),
        ),
        button::Status::Pressed => (
            Color::from_rgb8(190, 208, 222),
            SECONDARY_TEXT,
            Color::from_rgb8(75, 103, 124),
        ),
        button::Status::Disabled => (
            Color::from_rgb8(223, 230, 236),
            Color::from_rgb8(126, 142, 154),
            Color::from_rgb8(177, 191, 202),
        ),
        button::Status::Active => (
            Color::from_rgb8(232, 239, 245),
            SECONDARY_TEXT,
            Color::from_rgb8(101, 127, 145),
        ),
    };
    button::Style {
        background: Some(Background::Color(background)),
        text_color,
        border: Border {
            color: border,
            width: 1.0,
            radius: radii(5.0),
        },
        shadow: shadow(),
    }
}

/// Acción principal de una ventana secundaria (Aceptar, Guardar, Insertar…).
pub fn secondary_primary_button(_theme: &Theme, status: button::Status) -> button::Style {
    let (background, border, text_color) = match status {
        button::Status::Hovered => (
            Color::from_rgb8(58, 108, 135),
            Color::from_rgb8(27, 62, 82),
            Color::WHITE,
        ),
        button::Status::Pressed => (
            Color::from_rgb8(31, 67, 88),
            Color::from_rgb8(20, 48, 64),
            Color::WHITE,
        ),
        button::Status::Disabled => (
            Color::from_rgb8(220, 229, 235),
            Color::from_rgb8(182, 197, 208),
            Color::from_rgb8(116, 134, 148),
        ),
        button::Status::Active => (TAB_TEAL, Color::from_rgb8(28, 64, 84), Color::WHITE),
    };
    button::Style {
        background: Some(Background::Color(background)),
        text_color,
        border: Border {
            color: border,
            width: 1.0,
            radius: radii(5.0),
        },
        shadow: shadow(),
    }
}

/// Pestaña o control segmentado de una ventana secundaria. El estado activo
/// usa el amarillo de la calculadora; los deshabilitados quedan apagados.
pub fn secondary_tab(
    active: bool,
    enabled: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        if !enabled {
            return button::Style {
                background: Some(Background::Color(Color::from_rgb8(221, 229, 236))),
                text_color: Color::from_rgb8(125, 141, 154),
                border: Border {
                    color: Color::from_rgb8(183, 197, 208),
                    width: 1.0,
                    radius: radii(4.0),
                },
                shadow: Shadow::default(),
            };
        }
        let (background, text_color, border) = if active {
            (YELLOW, Color::BLACK, Color::from_rgb8(143, 115, 32))
        } else {
            match status {
                button::Status::Hovered => (
                    Color::from_rgb8(250, 252, 254),
                    SECONDARY_TEXT,
                    Color::from_rgb8(87, 113, 132),
                ),
                button::Status::Pressed => (
                    Color::from_rgb8(190, 208, 222),
                    SECONDARY_TEXT,
                    Color::from_rgb8(75, 103, 124),
                ),
                button::Status::Disabled => (
                    Color::from_rgb8(223, 230, 236),
                    Color::from_rgb8(126, 142, 154),
                    Color::from_rgb8(177, 191, 202),
                ),
                button::Status::Active => (
                    Color::from_rgb8(232, 239, 245),
                    SECONDARY_TEXT,
                    Color::from_rgb8(101, 127, 145),
                ),
            }
        };
        button::Style {
            background: Some(Background::Color(background)),
            text_color,
            border: Border {
                color: border,
                width: 1.0,
                radius: radii(4.0),
            },
            shadow: Shadow::default(),
        }
    }
}

/// Fila seleccionable de una lista o tabla secundaria.
pub fn secondary_row(selected: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let background = if selected {
            Color::from_rgb8(43, 82, 103)
        } else {
            match status {
                button::Status::Hovered => SECONDARY_ROW_HOVER,
                button::Status::Pressed => SECONDARY_ROW_PRESSED,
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

/// Fila de la lista de origen o destino del conversor. Conserva el código de
/// color rojo/verde de la herramienta, con tonos más sobrios y un fondo de
/// selección oscuro que garantiza el contraste.
pub fn unit_choice_row(
    selected: bool,
    left: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    let strong = if left { UNIT_LEFT } else { UNIT_RIGHT };
    let soft = if left {
        Color::from_rgb8(248, 231, 228)
    } else {
        Color::from_rgb8(226, 242, 236)
    };
    move |_theme, status| {
        let background = if selected {
            strong
        } else {
            match status {
                button::Status::Hovered => soft,
                button::Status::Pressed => Color::from_rgb8(210, 222, 229),
                _ => Color::TRANSPARENT,
            }
        };
        button::Style {
            background: Some(Background::Color(background)),
            text_color: if selected { Color::WHITE } else { strong },
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: radii(4.0),
            },
            shadow: Shadow::default(),
        }
    }
}

/// Casilla de verificación dibujada (16×16) de Configuración.
pub fn secondary_checkbox(checked: bool) -> impl Fn(&Theme) -> container::Style {
    move |_theme| container::Style {
        text_color: Some(Color::from_rgb8(28, 39, 47)),
        background: Some(Background::Color(if checked {
            YELLOW
        } else {
            Color::WHITE
        })),
        border: Border {
            color: if checked {
                Color::from_rgb8(143, 115, 32)
            } else {
                Color::from_rgb8(112, 136, 154)
            },
            width: 1.0,
            radius: radii(4.0),
        },
        ..container::Style::default()
    }
}

/// Fila completa de una casilla: sin borde en reposo y con un resaltado suave
/// al pasar el puntero.
pub fn secondary_check_row(_theme: &Theme, status: button::Status) -> button::Style {
    let background = match status {
        button::Status::Hovered => Some(Background::Color(SECONDARY_ROW_HOVER)),
        button::Status::Pressed => Some(Background::Color(SECONDARY_ROW_PRESSED)),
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

/// Botón de eliminar del historial: discreto en reposo y rojo al acercarse.
pub fn secondary_danger_button(_theme: &Theme, status: button::Status) -> button::Style {
    let (background, text_color, border) = match status {
        button::Status::Hovered => (
            Some(Background::Color(Color::from_rgb8(190, 46, 46))),
            Color::WHITE,
            Color::from_rgb8(157, 34, 34),
        ),
        button::Status::Pressed => (
            Some(Background::Color(Color::from_rgb8(140, 27, 27))),
            Color::WHITE,
            Color::from_rgb8(112, 20, 20),
        ),
        button::Status::Disabled => (None, Color::from_rgb8(161, 173, 183), Color::TRANSPARENT),
        button::Status::Active => (None, Color::from_rgb8(117, 63, 63), Color::TRANSPARENT),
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

/// Panel de lectura destacado, con el mismo azul de pantalla de la calculadora.
pub fn secondary_display(_theme: &Theme) -> container::Style {
    container::Style {
        text_color: Some(TEXT_BLUE),
        background: Some(Background::Color(DISPLAY_BLUE)),
        border: Border {
            color: Color::from_rgb8(86, 126, 155),
            width: 1.0,
            radius: radii(6.0),
        },
        ..container::Style::default()
    }
}

/// Visor amarillo del resultado de la columna de números.
pub fn column_result_display(_theme: &Theme) -> container::Style {
    container::Style {
        text_color: Some(TEXT_BLUE),
        background: Some(Background::Color(Color::from_rgb8(255, 242, 177))),
        border: Border {
            color: Color::from_rgb8(145, 121, 47),
            width: 1.0,
            radius: radii(6.0),
        },
        ..container::Style::default()
    }
}

/// Tarjeta de selección grande, usada para los idiomas.
pub fn secondary_choice_card(selected: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let (background, text_color, border) = if selected {
            (
                Color::from_rgb8(255, 243, 183),
                Color::BLACK,
                Color::from_rgb8(143, 115, 32),
            )
        } else {
            match status {
                button::Status::Hovered => (
                    Color::from_rgb8(250, 252, 254),
                    SECONDARY_TEXT,
                    Color::from_rgb8(87, 113, 132),
                ),
                button::Status::Pressed => (
                    Color::from_rgb8(190, 208, 222),
                    SECONDARY_TEXT,
                    Color::from_rgb8(75, 103, 124),
                ),
                button::Status::Disabled => (
                    Color::from_rgb8(223, 230, 236),
                    Color::from_rgb8(126, 142, 154),
                    Color::from_rgb8(177, 191, 202),
                ),
                button::Status::Active => (
                    Color::from_rgb8(232, 239, 245),
                    SECONDARY_TEXT,
                    Color::from_rgb8(101, 127, 145),
                ),
            }
        };
        button::Style {
            background: Some(Background::Color(background)),
            text_color,
            border: Border {
                color: border,
                width: if selected { 2.0 } else { 1.0 },
                radius: radii(6.0),
            },
            shadow: shadow(),
        }
    }
}

/// Filete horizontal fino entre secciones.
pub fn secondary_separator(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(Color::from_rgb8(185, 201, 214))),
        ..container::Style::default()
    }
}

/// Barra de desplazamiento discreta de las listas y tablas secundarias.
pub fn secondary_scrollable(_theme: &Theme, status: scrollable::Status) -> scrollable::Style {
    let (hovered, dragged) = match status {
        scrollable::Status::Hovered {
            is_vertical_scrollbar_hovered,
            ..
        } => (is_vertical_scrollbar_hovered, false),
        scrollable::Status::Dragged {
            is_vertical_scrollbar_dragged,
            ..
        } => (is_vertical_scrollbar_dragged, is_vertical_scrollbar_dragged),
        scrollable::Status::Active => (false, false),
    };
    let scroller_color = if dragged {
        TAB_TEAL
    } else if hovered {
        Color::from_rgb8(82, 124, 151)
    } else {
        Color::from_rgb8(137, 160, 178)
    };
    let rail_color = if hovered || dragged {
        Color::from_rgba8(24, 51, 70, 0.12)
    } else {
        Color::from_rgba8(24, 51, 70, 0.06)
    };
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
