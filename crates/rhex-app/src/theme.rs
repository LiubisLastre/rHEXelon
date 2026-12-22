//! Tema visual propio de rHEXelon.
//!
//! La apariencia clara conserva la paleta histórica de la aplicación. La
//! apariencia oscura reutiliza la misma identidad (azul petróleo y amarillo)
//! sobre superficies profundas y ajusta texto, bordes, estados y acentos para
//! mantener contrastes legibles. Los estilos reciben el tema de iced; los
//! colores que la vista aplica directamente consultan la apariencia activa de
//! su hilo, fijada al comienzo de `view`.

use crate::dark_theme;
use crate::light_theme;
use iced::widget::{button, container, scrollable, text_editor, text_input};
use iced::{Color, Theme};
use std::cell::Cell;

/// Apariencia visual de todas las ventanas de la aplicación.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Appearance {
    /// Paleta clara histórica.
    #[default]
    Light,
    /// Paleta oscura con superficies profundas y texto claro.
    Dark,
}

impl Appearance {
    /// Apariencias disponibles, en el orden de la interfaz.
    pub const ALL: [Self; 2] = [Self::Light, Self::Dark];

    /// Código estable que se guarda en `ajustes.txt`.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }

    /// Interpreta el código estable del archivo de ajustes.
    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        match code.trim() {
            "light" => Some(Self::Light),
            "dark" => Some(Self::Dark),
            _ => None,
        }
    }

    /// Indica si la apariencia es oscura.
    #[must_use]
    pub const fn is_dark(self) -> bool {
        matches!(self, Self::Dark)
    }
}

thread_local! {
    static ACTIVE_APPEARANCE: Cell<Appearance> = const { Cell::new(Appearance::Light) };
}

/// Fija la apariencia que usarán los colores directos de la vista en este hilo.
pub(crate) fn set_view_appearance(appearance: Appearance) {
    ACTIVE_APPEARANCE.with(|active| active.set(appearance));
}

fn active_dark() -> bool {
    ACTIVE_APPEARANCE.with(Cell::get).is_dark()
}

fn is_dark(theme: &Theme) -> bool {
    matches!(theme, Theme::Dark)
}

fn pick_color(light: Color, dark: Color) -> Color {
    if active_dark() {
        dark
    } else {
        light
    }
}

// Colores que la vista aplica con `text(...).color(...)`, iconos y acentos.
// Los estilos de widgets se resuelven en las funciones inferiores a partir de
// la paleta del tema que entrega iced.

pub fn text_blue() -> Color {
    pick_color(light_theme::TEXT_BLUE, dark_theme::TEXT_BLUE)
}

pub fn secondary_text() -> Color {
    pick_color(light_theme::SECONDARY_TEXT, dark_theme::SECONDARY_TEXT)
}

pub fn secondary_muted() -> Color {
    pick_color(light_theme::SECONDARY_MUTED, dark_theme::SECONDARY_MUTED)
}

pub fn muted_gray() -> Color {
    pick_color(light_theme::MUTED_GRAY, dark_theme::MUTED_GRAY)
}

pub fn red() -> Color {
    pick_color(light_theme::RED, dark_theme::RED)
}

pub fn constant_green() -> Color {
    pick_color(light_theme::CONSTANT_GREEN, dark_theme::CONSTANT_GREEN)
}

pub fn menu_icon() -> Color {
    pick_color(light_theme::MENU_ICON, dark_theme::MENU_ICON)
}

pub fn menu_icon_focused() -> Color {
    pick_color(
        light_theme::MENU_ICON_FOCUSED,
        dark_theme::MENU_ICON_FOCUSED,
    )
}

/// Texto principal de una acción de menú desplegable sin resaltar.
///
/// En claro conserva el tono oscuro histórico; en oscuro usa el mismo texto
/// claro que el resto de controles para no confundirlo con el texto que va
/// sobre un fondo amarillo.
pub fn menu_text() -> Color {
    pick_color(Color::from_rgb8(20, 30, 40), dark_theme::SECONDARY_TEXT)
}

pub fn unit_left() -> Color {
    pick_color(light_theme::UNIT_LEFT, dark_theme::UNIT_LEFT)
}

pub fn unit_right() -> Color {
    pick_color(light_theme::UNIT_RIGHT, dark_theme::UNIT_RIGHT)
}

pub fn display_error() -> Color {
    pick_color(Color::from_rgb8(143, 35, 35), dark_theme::DISPLAY_ERROR)
}

pub fn success_text() -> Color {
    pick_color(Color::from_rgb8(20, 110, 50), dark_theme::SUCCESS_TEXT)
}

/// Texto principal sobre tarjetas (antes negro literal en varias capas).
pub fn ink() -> Color {
    pick_color(Color::BLACK, dark_theme::SECONDARY_TEXT)
}

/// Texto oscuro de menús y botones amarillos.
pub fn on_yellow() -> Color {
    pick_color(Color::from_rgb8(20, 30, 40), dark_theme::ON_YELLOW)
}

/// Texto secundario claro sobre una fila seleccionada en azul petróleo.
pub fn selected_soft_text() -> Color {
    pick_color(
        Color::from_rgb8(201, 222, 237),
        dark_theme::SELECTED_SOFT_TEXT,
    )
}

pub fn focused_soft_text() -> Color {
    pick_color(
        Color::from_rgb8(224, 239, 250),
        dark_theme::FOCUSED_SOFT_TEXT,
    )
}

pub fn muted_icon() -> Color {
    pick_color(Color::from_rgb8(146, 157, 169), dark_theme::MUTED_ICON)
}

// Adaptadores de estilos. La rama clara es la paleta histórica sin cambios;
// la oscura vive en `dark_theme` y cubre todos los widgets y estados.

pub fn window_background(theme: &Theme) -> container::Style {
    if is_dark(theme) {
        dark_theme::window_background(theme)
    } else {
        light_theme::window_background(theme)
    }
}

pub fn window_border(theme: &Theme) -> container::Style {
    if is_dark(theme) {
        dark_theme::window_border(theme)
    } else {
        light_theme::window_border(theme)
    }
}

pub fn title_bar(theme: &Theme) -> container::Style {
    if is_dark(theme) {
        dark_theme::title_bar(theme)
    } else {
        light_theme::title_bar(theme)
    }
}

pub fn title_brand(theme: &Theme) -> container::Style {
    if is_dark(theme) {
        dark_theme::title_brand(theme)
    } else {
        light_theme::title_brand(theme)
    }
}

pub fn title_bar_button(theme: &Theme, status: button::Status) -> button::Style {
    if is_dark(theme) {
        dark_theme::title_bar_button(theme, status)
    } else {
        light_theme::title_bar_button(theme, status)
    }
}

pub fn title_close_button(theme: &Theme, status: button::Status) -> button::Style {
    if is_dark(theme) {
        dark_theme::title_close_button(theme, status)
    } else {
        light_theme::title_close_button(theme, status)
    }
}

pub fn title_bar_toggle(active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |theme, status| {
        if is_dark(theme) {
            dark_theme::title_bar_toggle(active)(theme, status)
        } else {
            light_theme::title_bar_toggle(active)(theme, status)
        }
    }
}

pub fn work_frame(theme: &Theme) -> container::Style {
    if is_dark(theme) {
        dark_theme::work_frame(theme)
    } else {
        light_theme::work_frame(theme)
    }
}

pub fn frame_separator(theme: &Theme) -> container::Style {
    if is_dark(theme) {
        dark_theme::frame_separator(theme)
    } else {
        light_theme::frame_separator(theme)
    }
}

pub fn display_panel(theme: &Theme) -> container::Style {
    if is_dark(theme) {
        dark_theme::display_panel(theme)
    } else {
        light_theme::display_panel(theme)
    }
}

pub fn display_toolbar(theme: &Theme) -> container::Style {
    if is_dark(theme) {
        dark_theme::display_toolbar(theme)
    } else {
        light_theme::display_toolbar(theme)
    }
}

pub fn keypad_panel(theme: &Theme) -> container::Style {
    if is_dark(theme) {
        dark_theme::keypad_panel(theme)
    } else {
        light_theme::keypad_panel(theme)
    }
}

pub fn status_toggle(active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |theme, status| {
        if is_dark(theme) {
            dark_theme::status_toggle(active)(theme, status)
        } else {
            light_theme::status_toggle(active)(theme, status)
        }
    }
}

pub fn calculator_tab(active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |theme, status| {
        if is_dark(theme) {
            dark_theme::calculator_tab(active)(theme, status)
        } else {
            light_theme::calculator_tab(active)(theme, status)
        }
    }
}

pub fn keypad_button(theme: &Theme, status: button::Status) -> button::Style {
    if is_dark(theme) {
        dark_theme::keypad_button(theme, status)
    } else {
        light_theme::keypad_button(theme, status)
    }
}

pub fn keypad_button_red(theme: &Theme, status: button::Status) -> button::Style {
    if is_dark(theme) {
        dark_theme::keypad_button_red(theme, status)
    } else {
        light_theme::keypad_button_red(theme, status)
    }
}

pub fn editor_resize_bar(hovered: bool, dragging: bool) -> impl Fn(&Theme) -> container::Style {
    move |theme| {
        if is_dark(theme) {
            dark_theme::editor_resize_bar(hovered, dragging)(theme)
        } else {
            light_theme::editor_resize_bar(hovered, dragging)(theme)
        }
    }
}

pub fn editor_resize_grip(hovered: bool, dragging: bool) -> impl Fn(&Theme) -> container::Style {
    move |theme| {
        if is_dark(theme) {
            dark_theme::editor_resize_grip(hovered, dragging)(theme)
        } else {
            light_theme::editor_resize_grip(hovered, dragging)(theme)
        }
    }
}

pub fn menu_item_button(focused: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |theme, status| {
        if is_dark(theme) {
            dark_theme::menu_item_button(focused)(theme, status)
        } else {
            light_theme::menu_item_button(focused)(theme, status)
        }
    }
}

pub fn menu_choice_button(
    active: bool,
    focused: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |theme, status| {
        if is_dark(theme) {
            dark_theme::menu_choice_button(active, focused)(theme, status)
        } else {
            light_theme::menu_choice_button(active, focused)(theme, status)
        }
    }
}

pub fn display_chip(active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |theme, status| {
        if is_dark(theme) {
            dark_theme::display_chip(active)(theme, status)
        } else {
            light_theme::display_chip(active)(theme, status)
        }
    }
}

pub fn prompter_row(selected: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |theme, status| {
        if is_dark(theme) {
            dark_theme::prompter_row(selected)(theme, status)
        } else {
            light_theme::prompter_row(selected)(theme, status)
        }
    }
}

pub fn history_row(armed: bool, newest: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |theme, status| {
        if is_dark(theme) {
            dark_theme::history_row(armed, newest)(theme, status)
        } else {
            light_theme::history_row(armed, newest)(theme, status)
        }
    }
}

pub fn modal_card(theme: &Theme) -> container::Style {
    if is_dark(theme) {
        dark_theme::modal_card(theme)
    } else {
        light_theme::modal_card(theme)
    }
}

pub fn menu_panel(theme: &Theme) -> container::Style {
    if is_dark(theme) {
        dark_theme::menu_panel(theme)
    } else {
        light_theme::menu_panel(theme)
    }
}

pub fn menu_checkbox(checked: bool, focused: bool) -> impl Fn(&Theme) -> container::Style {
    move |theme| {
        if is_dark(theme) {
            dark_theme::menu_checkbox(checked, focused)(theme)
        } else {
            light_theme::menu_checkbox(checked, focused)(theme)
        }
    }
}

pub fn menu_separator(theme: &Theme) -> container::Style {
    if is_dark(theme) {
        dark_theme::menu_separator(theme)
    } else {
        light_theme::menu_separator(theme)
    }
}

pub fn popup_panel(theme: &Theme) -> container::Style {
    if is_dark(theme) {
        dark_theme::popup_panel(theme)
    } else {
        light_theme::popup_panel(theme)
    }
}

pub fn expression_editor(theme: &Theme, status: text_editor::Status) -> text_editor::Style {
    if is_dark(theme) {
        dark_theme::expression_editor(theme, status)
    } else {
        light_theme::expression_editor(theme, status)
    }
}

pub fn expression_scrollable(theme: &Theme, status: scrollable::Status) -> scrollable::Style {
    if is_dark(theme) {
        dark_theme::expression_scrollable(theme, status)
    } else {
        light_theme::expression_scrollable(theme, status)
    }
}

pub fn memory_field(theme: &Theme) -> container::Style {
    if is_dark(theme) {
        dark_theme::memory_field(theme)
    } else {
        light_theme::memory_field(theme)
    }
}

pub fn editor_fit_toggle(active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |theme, status| {
        if is_dark(theme) {
            dark_theme::editor_fit_toggle(active)(theme, status)
        } else {
            light_theme::editor_fit_toggle(active)(theme, status)
        }
    }
}

pub fn form_input(theme: &Theme, status: text_input::Status) -> text_input::Style {
    if is_dark(theme) {
        dark_theme::form_input(theme, status)
    } else {
        light_theme::form_input(theme, status)
    }
}

pub fn menu_bar_button(open: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |theme, status| {
        if is_dark(theme) {
            dark_theme::menu_bar_button(open)(theme, status)
        } else {
            light_theme::menu_bar_button(open)(theme, status)
        }
    }
}

pub fn info_badge(theme: &Theme) -> container::Style {
    if is_dark(theme) {
        dark_theme::info_badge(theme)
    } else {
        light_theme::info_badge(theme)
    }
}

pub fn keyboard_slot_tile(
    selected: bool,
    drop_enabled: bool,
) -> impl Fn(&Theme) -> container::Style {
    move |theme| {
        if is_dark(theme) {
            dark_theme::keyboard_slot_tile(selected, drop_enabled)(theme)
        } else {
            light_theme::keyboard_slot_tile(selected, drop_enabled)(theme)
        }
    }
}

pub fn keyboard_inventory_row(selected: bool) -> impl Fn(&Theme) -> container::Style {
    move |theme| {
        if is_dark(theme) {
            dark_theme::keyboard_inventory_row(selected)(theme)
        } else {
            light_theme::keyboard_inventory_row(selected)(theme)
        }
    }
}

pub fn keyboard_drag_ghost(theme: &Theme) -> container::Style {
    if is_dark(theme) {
        dark_theme::keyboard_drag_ghost(theme)
    } else {
        light_theme::keyboard_drag_ghost(theme)
    }
}

pub fn secondary_window_background(theme: &Theme) -> container::Style {
    if is_dark(theme) {
        dark_theme::secondary_window_background(theme)
    } else {
        light_theme::secondary_window_background(theme)
    }
}

pub fn secondary_card(theme: &Theme) -> container::Style {
    if is_dark(theme) {
        dark_theme::secondary_card(theme)
    } else {
        light_theme::secondary_card(theme)
    }
}

pub fn secondary_panel(theme: &Theme) -> container::Style {
    if is_dark(theme) {
        dark_theme::secondary_panel(theme)
    } else {
        light_theme::secondary_panel(theme)
    }
}

pub fn secondary_button(theme: &Theme, status: button::Status) -> button::Style {
    if is_dark(theme) {
        dark_theme::secondary_button(theme, status)
    } else {
        light_theme::secondary_button(theme, status)
    }
}

pub fn secondary_primary_button(theme: &Theme, status: button::Status) -> button::Style {
    if is_dark(theme) {
        dark_theme::secondary_primary_button(theme, status)
    } else {
        light_theme::secondary_primary_button(theme, status)
    }
}

pub fn secondary_tab(
    active: bool,
    enabled: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |theme, status| {
        if is_dark(theme) {
            dark_theme::secondary_tab(active, enabled)(theme, status)
        } else {
            light_theme::secondary_tab(active, enabled)(theme, status)
        }
    }
}

pub fn secondary_row(selected: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |theme, status| {
        if is_dark(theme) {
            dark_theme::secondary_row(selected)(theme, status)
        } else {
            light_theme::secondary_row(selected)(theme, status)
        }
    }
}

pub fn unit_choice_row(
    selected: bool,
    left: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |theme, status| {
        if is_dark(theme) {
            dark_theme::unit_choice_row(selected, left)(theme, status)
        } else {
            light_theme::unit_choice_row(selected, left)(theme, status)
        }
    }
}

pub fn secondary_checkbox(checked: bool) -> impl Fn(&Theme) -> container::Style {
    move |theme| {
        if is_dark(theme) {
            dark_theme::secondary_checkbox(checked)(theme)
        } else {
            light_theme::secondary_checkbox(checked)(theme)
        }
    }
}

pub fn secondary_check_row(theme: &Theme, status: button::Status) -> button::Style {
    if is_dark(theme) {
        dark_theme::secondary_check_row(theme, status)
    } else {
        light_theme::secondary_check_row(theme, status)
    }
}

pub fn secondary_danger_button(theme: &Theme, status: button::Status) -> button::Style {
    if is_dark(theme) {
        dark_theme::secondary_danger_button(theme, status)
    } else {
        light_theme::secondary_danger_button(theme, status)
    }
}

pub fn secondary_display(theme: &Theme) -> container::Style {
    if is_dark(theme) {
        dark_theme::secondary_display(theme)
    } else {
        light_theme::secondary_display(theme)
    }
}

pub fn column_result_display(theme: &Theme) -> container::Style {
    if is_dark(theme) {
        dark_theme::column_result_display(theme)
    } else {
        light_theme::column_result_display(theme)
    }
}

pub fn secondary_choice_card(selected: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |theme, status| {
        if is_dark(theme) {
            dark_theme::secondary_choice_card(selected)(theme, status)
        } else {
            light_theme::secondary_choice_card(selected)(theme, status)
        }
    }
}

pub fn secondary_separator(theme: &Theme) -> container::Style {
    if is_dark(theme) {
        dark_theme::secondary_separator(theme)
    } else {
        light_theme::secondary_separator(theme)
    }
}

pub fn secondary_scrollable(theme: &Theme, status: scrollable::Status) -> scrollable::Style {
    if is_dark(theme) {
        dark_theme::secondary_scrollable(theme, status)
    } else {
        light_theme::secondary_scrollable(theme, status)
    }
}

/// Filete interior del visor de la calculadora.
pub fn display_divider(theme: &Theme) -> container::Style {
    if is_dark(theme) {
        dark_theme::display_divider(theme)
    } else {
        container::Style {
            background: Some(iced::Background::Color(Color::from_rgb8(111, 161, 194))),
            ..container::Style::default()
        }
    }
}

/// Cabecera azul del prompter.
pub fn prompter_header(theme: &Theme) -> container::Style {
    if is_dark(theme) {
        dark_theme::prompter_header(theme)
    } else {
        container::Style {
            background: Some(iced::Background::Color(Color::from_rgb8(203, 230, 249))),
            ..container::Style::default()
        }
    }
}

/// Fondo del globo de ayuda propio.
pub fn tooltip_box(theme: &Theme) -> container::Style {
    if is_dark(theme) {
        dark_theme::tooltip_box(theme)
    } else {
        container::Style {
            background: Some(iced::Background::Color(Color::from_rgb8(45, 66, 88))),
            border: iced::Border {
                color: Color::from_rgb8(25, 40, 56),
                width: 1.0,
                radius: iced::border::Radius::from(2.0),
            },
            ..container::Style::default()
        }
    }
}

/// Velo de los avisos y confirmaciones modales.
pub fn modal_dimmer(theme: &Theme) -> container::Style {
    let alpha = if is_dark(theme) { 0.58 } else { 0.22 };
    container::Style {
        background: Some(iced::Background::Color(Color::from_rgba8(0, 0, 0, alpha))),
        ..container::Style::default()
    }
}

/// Velo de las ayudas superpuestas y de Acerca de.
pub fn help_dimmer(theme: &Theme) -> container::Style {
    let alpha = if is_dark(theme) { 0.52 } else { 0.18 };
    container::Style {
        background: Some(iced::Background::Color(Color::from_rgba8(0, 0, 0, alpha))),
        ..container::Style::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn channel(value: f32) -> f32 {
        if value <= 0.04045 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    }

    fn luminance(color: Color) -> f32 {
        0.2126 * channel(color.r) + 0.7152 * channel(color.g) + 0.0722 * channel(color.b)
    }

    fn contrast(foreground: Color, background: Color) -> f32 {
        let first = luminance(foreground);
        let second = luminance(background);
        (first.max(second) + 0.05) / (first.min(second) + 0.05)
    }

    fn assert_contrast(label: &str, foreground: Color, background: Color, minimum: f32) {
        let ratio = contrast(foreground, background);
        assert!(
            ratio >= minimum,
            "{label}: contraste {ratio:.2} menor que {minimum:.2}"
        );
    }

    #[test]
    fn el_borde_exterior_es_fino_y_comparte_el_tono_de_los_menus() {
        for (outline, menu) in [
            (
                light_theme::window_border(&Theme::Light),
                light_theme::menu_panel(&Theme::Light),
            ),
            (
                dark_theme::window_border(&Theme::Dark),
                dark_theme::menu_panel(&Theme::Dark),
            ),
        ] {
            assert_eq!(outline.border.width, 1.0);
            assert_eq!(outline.border.color, menu.border.color);
            assert_eq!(outline.border.radius.top_left, 0.0);
            assert_eq!(outline.border.radius.top_right, 0.0);
            assert_eq!(outline.border.radius.bottom_right, 0.0);
            assert_eq!(outline.border.radius.bottom_left, 0.0);
            assert!(
                outline.background.is_none(),
                "el contorno no debe tapar el fondo de la ventana"
            );
        }
    }

    #[test]
    fn la_apariencia_tiene_codigos_estables() {
        for appearance in Appearance::ALL {
            assert_eq!(Appearance::from_code(appearance.code()), Some(appearance));
        }
        assert_eq!(Appearance::from_code(""), None);
        assert_eq!(Appearance::from_code("auto"), None);
        assert_eq!(Appearance::default(), Appearance::Light);
        assert!(Appearance::Dark.is_dark());
        assert!(!Appearance::Light.is_dark());
    }

    #[test]
    #[allow(clippy::too_many_lines)]
    fn la_paleta_oscura_mantiene_contrastes_legibles() {
        for (label, foreground, background, minimum) in [
            (
                "texto sobre ventana",
                dark_theme::SECONDARY_TEXT,
                dark_theme::WINDOW_BG,
                7.0,
            ),
            (
                "texto sobre tarjeta",
                dark_theme::SECONDARY_TEXT,
                dark_theme::SURFACE,
                7.0,
            ),
            (
                "texto principal sobre tarjeta",
                dark_theme::TEXT_BLUE,
                dark_theme::SURFACE,
                7.0,
            ),
            (
                "texto secundario sobre tarjeta",
                dark_theme::SECONDARY_MUTED,
                dark_theme::SURFACE,
                5.0,
            ),
            (
                "texto sobre panel",
                dark_theme::SECONDARY_TEXT,
                dark_theme::PANEL,
                7.0,
            ),
            (
                "texto sobre tecla",
                dark_theme::SECONDARY_TEXT,
                dark_theme::BUTTON_FACE,
                7.0,
            ),
            (
                "texto sobre tecla pulsada",
                dark_theme::SECONDARY_TEXT,
                dark_theme::BUTTON_PRESSED,
                7.0,
            ),
            (
                "texto sobre entrada",
                dark_theme::SECONDARY_TEXT,
                dark_theme::INPUT,
                9.0,
            ),
            (
                "texto de ayuda sobre entrada",
                dark_theme::PLACEHOLDER,
                dark_theme::INPUT,
                4.5,
            ),
            (
                "texto deshabilitado sobre tecla",
                dark_theme::BUTTON_TEXT_DISABLED,
                dark_theme::BUTTON_DISABLED,
                4.5,
            ),
            (
                "texto del visor",
                dark_theme::DISPLAY_TEXT,
                dark_theme::DISPLAY_BLUE,
                7.0,
            ),
            (
                "texto blanco sobre marco",
                Color::WHITE,
                dark_theme::TAB_TEAL,
                7.0,
            ),
            (
                "texto blanco sobre barra de título",
                Color::WHITE,
                dark_theme::TITLE_BG,
                7.0,
            ),
            (
                "texto blanco sobre botón principal",
                Color::WHITE,
                dark_theme::PRIMARY_BUTTON,
                4.5,
            ),
            (
                "texto blanco sobre fila seleccionada",
                Color::WHITE,
                dark_theme::SELECTED_ROW,
                7.0,
            ),
            (
                "texto blanco sobre elemento de menú resaltado",
                Color::WHITE,
                dark_theme::MENU_FOCUS,
                4.5,
            ),
            (
                "texto de acción de menú sobre panel oscuro",
                dark_theme::SECONDARY_TEXT,
                dark_theme::MENU_BG,
                7.0,
            ),
            (
                "atajo de menú sobre panel oscuro",
                dark_theme::SECONDARY_MUTED,
                dark_theme::MENU_BG,
                5.0,
            ),
            (
                "rótulo de sección de menú sobre panel oscuro",
                dark_theme::MUTED_GRAY,
                dark_theme::MENU_BG,
                5.0,
            ),
            (
                "texto sobre botón amarillo",
                dark_theme::ON_YELLOW,
                dark_theme::YELLOW,
                9.0,
            ),
            (
                "texto rojo sobre tecla",
                dark_theme::RED,
                dark_theme::BUTTON_FACE,
                4.5,
            ),
            (
                "texto del resultado de columna",
                dark_theme::RESULT_TEXT,
                dark_theme::RESULT_BG,
                7.0,
            ),
            (
                "texto de tarjeta de idioma seleccionada",
                dark_theme::CHOICE_SELECTED_TEXT,
                dark_theme::CHOICE_SELECTED_BG,
                7.0,
            ),
            (
                "texto de unidad izquierda",
                dark_theme::UNIT_LEFT,
                dark_theme::PANEL,
                7.0,
            ),
            (
                "texto de unidad derecha",
                dark_theme::UNIT_RIGHT,
                dark_theme::PANEL,
                7.0,
            ),
            (
                "texto blanco sobre unidad izquierda",
                Color::WHITE,
                dark_theme::UNIT_LEFT_BG,
                4.5,
            ),
            (
                "texto blanco sobre unidad derecha",
                Color::WHITE,
                dark_theme::UNIT_RIGHT_BG,
                4.5,
            ),
            (
                "texto sobre pestaña inactiva",
                dark_theme::TAB_TEXT,
                dark_theme::TAB_IDLE,
                7.0,
            ),
        ] {
            assert_contrast(label, foreground, background, minimum);
        }
    }
}
