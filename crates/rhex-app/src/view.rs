//! Construcción de la vista iced. Toda la lógica matemática viene de `rhex-core`.

#![allow(clippy::too_many_lines)]

use crate::app::{
    editor_height_for_lines, editor_key_binding, App, FunctionField, FunctionTab, HelpTopic,
    ManagerKind, ManagerState, ManagerTarget, Message, Modal, RememberToggle, SettingsState,
    SettingsTab, VariableField, EDITOR_SCROLL_ID, SETTINGS_WINDOW_HEIGHT, SETTINGS_WINDOW_WIDTH,
    TITLE_BAR_HEIGHT, WINDOW_WIDTH,
};
use crate::catalog::{self, CatalogKind};
use crate::editor_layout::EDITOR_LINE_HEIGHT;
use crate::i18n::{category_name, tf, tr, unit_label, Language};
use crate::keyboard::{KeySlot, ALL_KEY_SLOTS};
use crate::menu::{MenuAction, MenuKind};
use crate::menu_icon::{menu_icon, MenuIcon};
use crate::storage::{RememberOptions, GROUP_SEPARATORS};
use crate::theme;
use iced::widget::text::Wrapping;
use iced::widget::{
    button, column, container, horizontal_space, mouse_area, opaque, row, scrollable, stack, text,
    text_editor, text_input, tooltip, Space,
};
use iced::{mouse, Alignment, Color, Element, Font, Length, Padding, Theme};
use rhex_core::{
    categories, AngleUnit, ColumnOperator, ColumnRowKind, ConversionLines, DigitFormat, OutputBase,
};

type View<'a> = Element<'a, Message>;

const fn pad(top: u16, right: u16, bottom: u16, left: u16) -> Padding {
    Padding {
        top: top as f32,
        right: right as f32,
        bottom: bottom as f32,
        left: left as f32,
    }
}

/// Alto de la barra de menús de la ventana principal.
const MENU_BAR_HEIGHT: f32 = 24.0;
/// Ancho uniforme de cada conjunto de teclado en su fila segmentada.
const KEYBOARD_SET_WIDTH: f32 = 70.0;
/// Borde izquierdo del desplegable de decimales, bajo su pastilla `dec`.
const DIGITS_MENU_LEFT: f32 = 61.0;
/// Borde superior del desplegable de decimales dentro del marco de trabajo.
const DIGITS_MENU_TOP: f32 = 24.0;
/// Alto del marco (barra del visor, franjas inferiores y sus huecos) sin el
/// editor de expresión. El editor suma sus filas visibles.
const WORK_FRAME_BASE_HEIGHT: f32 = 159.0;

/// Dibuja la ventana indicada del daemon: principal o una herramienta.
pub fn view(app: &App, window: iced::window::Id) -> View<'_> {
    theme::set_view_appearance(app.appearance());
    if app.units_window == Some(window) {
        return units_window_view(app, window);
    }
    if app.column_window == Some(window) {
        return column_window_view(app, window);
    }
    if app.history_window == Some(window) {
        return history_window_view(app, window);
    }
    if app.settings_window == Some(window) {
        return settings_window_view(app, window);
    }
    if app.manager_window == Some(window) {
        return manager_window_view(app, window);
    }
    // Una ventana recién cerrada puede recibir un último redibujado antes de
    // desaparecer. No debe mostrar por error el contenido de la principal.
    if app.main_window == Some(window) || app.main_window.is_none() {
        return main_view(app);
    }
    container(text(""))
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

/// Ventana principal con sus capas y menús superpuestos.
fn main_view(app: &App) -> View<'_> {
    let mut layers: Vec<View<'_>> = vec![base_view(app)];
    if app.prompter.is_some() {
        layers.push(opaque(prompter_overlay(app)));
    }
    if app.tools_menu_open {
        layers.push(opaque(tools_menu_overlay(app)));
    }
    if app.options_menu_open {
        layers.push(opaque(options_menu_overlay(app)));
    }
    if app.file_menu_open {
        layers.push(opaque(file_menu_overlay(app)));
    }
    if app.edit_menu_open {
        layers.push(opaque(edit_menu_overlay(app)));
    }
    if app.digits_menu_open {
        layers.push(opaque(digits_menu_overlay(app)));
    }
    if app.help_menu_open {
        layers.push(opaque(help_menu_overlay(app)));
    }
    if let Some(topic) = app
        .help_topic
        .filter(|topic| !topic.belongs_to_secondary_window())
    {
        layers.push(opaque(help_overlay(
            topic,
            app.show_hints_in_widgets(),
            app.language,
        )));
    }
    if app.about_open {
        layers.push(opaque(about_overlay(
            app.show_hints_in_widgets(),
            app.language,
        )));
    }
    let history_confirmation =
        matches!(app.modal, Some(Modal::ConfirmHistory(_))) && app.history_window.is_some();
    if app.modal.is_some() && !history_confirmation {
        layers.push(opaque(modal_overlay(app)));
    }
    let content: View<'_> = column![
        title_bar(app),
        // La barra de menús queda fuera de la pila de capas: sigue disponible
        // con un desplegable abierto y permite cambiar de menú con un clic.
        menu_bar(app),
        stack(layers).width(Length::Fill).height(Length::Fill)
    ]
    .width(Length::Fill)
    .height(Length::Fill)
    .into();
    with_window_border(content)
}

/// Superpone un contorno exterior de 1 px sobre una ventana sin ocupar layout
/// ni bloquear la interacción: la capa no es opaca y deja pasar los eventos.
fn with_window_border<'a>(content: View<'a>) -> View<'a> {
    let outline: View<'a> = container(Space::new(Length::Fill, Length::Fill))
        .width(Length::Fill)
        .height(Length::Fill)
        .style(theme::window_border)
        .into();
    stack(vec![content, outline])
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

/// Monta una ventana secundaria con la misma barra de título propia que la
/// calculadora y el fondo gris azulado común. Las capas de ayuda o de
/// confirmación viven dentro del cuerpo, debajo de la barra.
fn secondary_window_shell<'a>(
    app: &'a App,
    window: iced::window::Id,
    close_message: Message,
    layers: Vec<View<'a>>,
) -> View<'a> {
    let title = app.window_title(window);
    let content: View<'a> = column![
        secondary_title_bar(app, window, &title, close_message),
        container(stack(layers).width(Length::Fill).height(Length::Fill))
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(pad(
                SECONDARY_BODY_PADDING_Y,
                SECONDARY_BODY_PADDING_X,
                SECONDARY_BODY_PADDING_Y,
                SECONDARY_BODY_PADDING_X,
            ))
            .style(theme::secondary_window_background),
    ]
    .width(Length::Fill)
    .height(Length::Fill)
    .into();
    with_window_border(content)
}

/// Barra de título de una ventana secundaria. Repite la marca, el azul de
/// titulo, los botones y el arrastre de la ventana principal.
fn secondary_title_bar<'a>(
    app: &App,
    window: iced::window::Id,
    title: &str,
    close_message: Message,
) -> View<'a> {
    let lang = app.language;
    let brand = container(
        text("rH")
            .size(10)
            .font(Font {
                weight: iced::font::Weight::Bold,
                ..Font::DEFAULT
            })
            .color(Color::BLACK),
    )
    .width(Length::Fixed(24.0))
    .height(Length::Fixed(18.0))
    .center_x(Length::Fixed(24.0))
    .center_y(Length::Fixed(18.0))
    .style(theme::title_brand);

    let drag_content = row![
        brand,
        Space::new(Length::Fixed(7.0), Length::Fill),
        text(title.to_owned())
            .size(12)
            .font(Font {
                weight: iced::font::Weight::Bold,
                ..Font::DEFAULT
            })
            .color(Color::WHITE)
            .wrapping(Wrapping::None),
        horizontal_space(),
    ]
    .height(Length::Fill)
    .width(Length::Fill)
    .align_y(Alignment::Center);
    let drag_area: View<'a> = mouse_area(drag_content)
        .on_press(Message::BeginSecondaryWindowDrag(window))
        .interaction(mouse::Interaction::Grab)
        .into();

    let minimize = button(container(text("—").size(12)).center(Length::Fill))
        .on_press(Message::MinimizeSecondaryWindow(window))
        .width(Length::Fixed(30.0))
        .height(Length::Fixed(22.0))
        .padding(0)
        .style(theme::title_bar_button);
    let minimize = with_hint_bottom(
        app.show_hints_in_widgets(),
        minimize.into(),
        tr(lang, "Minimizar esta ventana"),
    );

    let close = button(container(text("×").size(16)).center(Length::Fill))
        .on_press(close_message)
        .width(Length::Fixed(30.0))
        .height(Length::Fixed(22.0))
        .padding(0)
        .style(theme::title_close_button);
    let close = with_hint_bottom(
        app.show_hints_in_widgets(),
        close.into(),
        tr(lang, "Cerrar esta ventana"),
    );

    container(
        row![drag_area, minimize, close]
            .spacing(3)
            .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .height(Length::Fixed(TITLE_BAR_HEIGHT))
    .padding(pad(0, 6, 0, 6))
    .align_y(Alignment::Center)
    .style(theme::title_bar)
    .into()
}

/// Contenido de la ventana del conversor, con su ayuda contextual encima.
fn units_window_view(app: &App, window: iced::window::Id) -> View<'_> {
    let mut layers: Vec<View<'_>> = vec![units_overlay(app)];
    if app.help_topic == Some(HelpTopic::Units) {
        layers.push(opaque(help_overlay(
            HelpTopic::Units,
            app.show_hints_in_widgets(),
            app.language,
        )));
    }
    secondary_window_shell(app, window, Message::UnitsClose, layers)
}

/// Contenido de la ventana de la columna, con su ayuda contextual encima.
fn column_window_view(app: &App, window: iced::window::Id) -> View<'_> {
    let mut layers: Vec<View<'_>> = vec![column_overlay(app)];
    if app.help_topic == Some(HelpTopic::Column) {
        layers.push(opaque(help_overlay(
            HelpTopic::Column,
            app.show_hints_in_widgets(),
            app.language,
        )));
    }
    secondary_window_shell(app, window, Message::ColumnClose, layers)
}

/// Historial independiente; la confirmación de recuperación vive en él.
fn history_window_view(app: &App, window: iced::window::Id) -> View<'_> {
    let mut layers: Vec<View<'_>> = vec![history_overlay(app)];
    if matches!(app.modal, Some(Modal::ConfirmHistory(_))) {
        layers.push(opaque(modal_overlay(app)));
    }
    secondary_window_shell(app, window, Message::CloseHistory, layers)
}

/// Configuración independiente con su ayuda contextual.
fn settings_window_view(app: &App, window: iced::window::Id) -> View<'_> {
    let mut layers: Vec<View<'_>> = vec![settings_overlay(app)];
    if app.help_topic == Some(HelpTopic::Settings) {
        layers.push(opaque(help_overlay(
            HelpTopic::Settings,
            app.show_hints_in_widgets(),
            app.language,
        )));
    }
    secondary_window_shell(app, window, Message::SettingsCancel, layers)
}

/// Gestor de funciones o variables con su ayuda contextual.
fn manager_window_view(app: &App, window: iced::window::Id) -> View<'_> {
    let mut layers: Vec<View<'_>> = vec![manager_overlay(app)];
    let help_topic = app.manager.as_ref().map(|manager| match manager.kind {
        ManagerKind::Functions => HelpTopic::Functions,
        ManagerKind::Variables => HelpTopic::Variables,
    });
    if let Some(topic) = help_topic.filter(|topic| app.help_topic == Some(*topic)) {
        layers.push(opaque(help_overlay(
            topic,
            app.show_hints_in_widgets(),
            app.language,
        )));
    }
    secondary_window_shell(app, window, Message::ManagerClose, layers)
}

fn title_bar(app: &App) -> View<'_> {
    let lang = app.language;
    let brand = container(
        text("rH")
            .size(10)
            .font(Font {
                weight: iced::font::Weight::Bold,
                ..Font::DEFAULT
            })
            .color(Color::BLACK),
    )
    .width(Length::Fixed(24.0))
    .height(Length::Fixed(18.0))
    .center_x(Length::Fixed(24.0))
    .center_y(Length::Fixed(18.0))
    .style(theme::title_brand);

    let drag_content = row![
        brand,
        Space::new(Length::Fixed(7.0), Length::Fill),
        text("rHEXelon")
            .size(12)
            .font(Font {
                weight: iced::font::Weight::Bold,
                ..Font::DEFAULT
            })
            .color(Color::WHITE),
        horizontal_space(),
    ]
    .height(Length::Fill)
    .width(Length::Fill)
    .align_y(Alignment::Center);
    let drag_area: View<'_> = mouse_area(drag_content)
        .on_press(Message::BeginWindowDrag)
        .interaction(mouse::Interaction::Grab)
        .into();

    let always = button(
        container(text(tr(lang, "Siempre encima")).size(10))
            .center_x(Length::Fill)
            .center_y(Length::Fill),
    )
    .on_press(Message::ToggleAlwaysOnTop)
    .width(Length::Fixed(92.0))
    .height(Length::Fixed(22.0))
    .padding(0)
    .style(theme::title_bar_toggle(app.always_on_top));
    let always = with_hint_bottom(
        app.show_hints_in_widgets(),
        always.into(),
        tr(lang, "Mantener la ventana por encima de las demás (Ctrl+T)"),
    );

    let minimize = button(container(text("—").size(12)).center(Length::Fill))
        .on_press(Message::MinimizeWindow)
        .width(Length::Fixed(30.0))
        .height(Length::Fixed(22.0))
        .padding(0)
        .style(theme::title_bar_button);
    let minimize = with_hint_bottom(
        app.show_hints_in_widgets(),
        minimize.into(),
        tr(lang, "Minimizar la ventana (Esc)"),
    );

    let close = button(container(text("×").size(16)).center(Length::Fill))
        .on_press(Message::CloseWindow)
        .width(Length::Fixed(30.0))
        .height(Length::Fixed(22.0))
        .padding(0)
        .style(theme::title_close_button);
    let close = with_hint_bottom(
        app.show_hints_in_widgets(),
        close.into(),
        tr(
            lang,
            "Cerrar la ventana (se oculta en la bandeja si está activa)",
        ),
    );

    container(
        row![drag_area, always, minimize, close]
            .spacing(3)
            .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .height(Length::Fixed(TITLE_BAR_HEIGHT))
    .padding(pad(0, 6, 0, 6))
    .align_y(Alignment::Center)
    .style(theme::title_bar)
    .into()
}

fn base_view(app: &App) -> View<'_> {
    container(
        container(column![
            work_frame(app),
            Space::new(Length::Fill, Length::Fixed(3.0)),
            keypad_section(app),
            Space::new(Length::Fill, Length::Fixed(3.0)),
            bottom_section(app),
            // La franja de arrastre queda separada de los botones de
            // memoria y funciones; el hueco no forma parte del control.
            Space::new(Length::Fill, Length::Fixed(4.0)),
            editor_resize_bar(app),
        ])
        .padding(pad(0, 6, 0, 6))
        .width(Length::Fill)
        .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .style(theme::window_background)
    .into()
}

const MENU_BAR_TAB_WIDTH: f32 = 24.0;
const MENU_BAR_SPACE_WIDTH: f32 = 6.0;
const MENU_BAR_BUTTON_WIDTHS: [f32; 5] = [56.0, 56.0, 96.0, 82.0, 62.0];
const MENU_BAR_PADDING_LEFT: f32 = 5.0;
const MENU_BAR_SPACING: f32 = 2.0;
const MENU_PANEL_MARGIN: f32 = 8.0;
const MENU_PANEL_TOP: f32 = 4.0;
const MENU_PANEL_WIDTHS: [f32; 5] = [176.0, 431.0, 264.0, 268.0, 248.0];

/// Borde izquierdo de cada botón de la barra superior. Las posiciones son
/// fijas en ambos idiomas para que el desplegable quede anclado a su botón.
fn menu_button_left(slot: usize) -> f32 {
    let tabs_width = 3.0 * MENU_BAR_TAB_WIDTH + 2.0 * MENU_BAR_SPACING;
    let mut left = MENU_BAR_PADDING_LEFT
        + tabs_width
        + MENU_BAR_SPACING
        + MENU_BAR_SPACE_WIDTH
        + MENU_BAR_SPACING;
    for width in MENU_BAR_BUTTON_WIDTHS.iter().take(slot) {
        left += width + MENU_BAR_SPACING;
    }
    left
}

/// Posición horizontal del panel: bajo su botón si cabe; si no, alineado a
/// su borde derecho y, en último caso, centrado dentro de la ventana.
fn menu_panel_left(slot: usize) -> f32 {
    let width = MENU_PANEL_WIDTHS[slot];
    let left = menu_button_left(slot);
    let right = left + MENU_BAR_BUTTON_WIDTHS[slot];
    let max_right = WINDOW_WIDTH - MENU_PANEL_MARGIN;
    if left + width <= max_right {
        left
    } else if right - width >= MENU_PANEL_MARGIN {
        right - width
    } else {
        ((WINDOW_WIDTH - width) / 2.0).max(MENU_PANEL_MARGIN)
    }
}

fn menu_bar(app: &App) -> View<'_> {
    let lang = app.language;
    let mut items: Vec<View<'_>> = Vec::new();
    for index in 0..3 {
        let tab: View<'_> =
            button(container(text((index + 1).to_string()).size(12)).center(Length::Fill))
                .on_press(Message::SelectCalculator(index))
                .width(Length::Fixed(MENU_BAR_TAB_WIDTH))
                .height(Length::Fixed(22.0))
                .padding(0)
                .style(theme::calculator_tab(app.active == index))
                .into();
        items.push(with_hint(
            app.show_hints_in_widgets(),
            tab,
            tf(
                lang,
                "Cambiar a la calculadora {}",
                &[&(index + 1).to_string()],
            ),
        ));
    }
    items.push(Space::new(Length::Fixed(MENU_BAR_SPACE_WIDTH), Length::Fill).into());
    for (slot, (kind, label, message, hint)) in [
        (
            MenuKind::File,
            "Archivo",
            Message::ToggleFileMenu,
            "Menú Archivo (Alt+F)",
        ),
        (
            MenuKind::Edit,
            "Edición",
            Message::ToggleEditMenu,
            "Menú Edición (Alt+E)",
        ),
        (
            MenuKind::Tools,
            "Herramientas",
            Message::ToggleToolsMenu,
            "Menú Herramientas (Alt+T)",
        ),
        (
            MenuKind::Options,
            "Opciones",
            Message::ToggleOptionsMenu,
            "Menú Opciones (Alt+O)",
        ),
        (
            MenuKind::Help,
            "Ayuda",
            Message::ToggleHelpMenu,
            "Menú Ayuda (Alt+H)",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let entry = button(container(text(tr(lang, label)).size(12)).center(Length::Fill))
            .on_press(message)
            .width(Length::Fixed(MENU_BAR_BUTTON_WIDTHS[slot]))
            .height(Length::Fixed(22.0))
            .padding(0)
            .style(theme::menu_bar_button(app.menu_is_open(kind)));
        items.push(with_hint(
            app.show_hints_in_widgets(),
            entry.into(),
            tr(lang, hint),
        ));
    }
    container(
        row(items)
            .spacing(MENU_BAR_SPACING)
            .align_y(Alignment::Center),
    )
    .height(Length::Fixed(MENU_BAR_HEIGHT))
    .padding(pad(1, 4, 1, 5))
    .width(Length::Fill)
    .style(theme::window_background)
    .into()
}

/// Marco de trabajo: la barra del visor arriba, el área azul en el centro y
/// las dos franjas de utilidades y conjuntos abajo, todo sobre el mismo azul
/// petróleo para que la pantalla quede dentro de un marco continuo.
fn work_frame(app: &App) -> View<'_> {
    let editor_height = editor_height_for_lines(app.editor_lines);
    container(column![
        display_toolbar_row(app),
        display_section(app),
        Space::new(Length::Fill, Length::Fixed(1.0)),
        strip_row(app),
        Space::new(Length::Fill, Length::Fixed(1.0)),
        container(Space::new(Length::Fill, Length::Fixed(1.0)))
            .width(Length::Fill)
            .height(Length::Fixed(1.0))
            .style(theme::frame_separator),
        Space::new(Length::Fill, Length::Fixed(1.0)),
        tab_row(app),
    ])
    .padding(pad(1, 1, 1, 1))
    .width(Length::Fill)
    .height(Length::Fixed(WORK_FRAME_BASE_HEIGHT + editor_height))
    .style(theme::work_frame)
    .into()
}

fn display_toolbar_row(app: &App) -> View<'_> {
    let lang = app.language;
    let calculator = &app.calculators[app.active];

    let mut base_items: Vec<View<'_>> = Vec::new();
    for (base, label) in [
        (OutputBase::Binary, "bin"),
        (OutputBase::Octal, "oct"),
        (OutputBase::Decimal, "dec"),
        (OutputBase::Hexadecimal, "hex"),
    ] {
        let base_view: View<'_> = button(container(text(label).size(11)).center(Length::Fill))
            .on_press(Message::SetBase(base))
            .width(Length::Fixed(42.0))
            .height(Length::Fixed(20.0))
            .padding(0)
            .style(theme::status_toggle(calculator.base == base))
            .into();
        let hint = match base {
            OutputBase::Binary => tr(lang, "Mostrar el resultado en binario"),
            OutputBase::Octal => tr(lang, "Mostrar el resultado en octal"),
            OutputBase::Decimal => tr(lang, "Mostrar el resultado en decimal"),
            OutputBase::Hexadecimal => tr(lang, "Mostrar el resultado en hexadecimal"),
        };
        base_items.push(with_hint(app.show_hints_in_widgets(), base_view, hint));
    }
    // La cinta de estado arranca directamente con las utilidades, en este
    // orden: agrupador primero, decimales después. Las bases siguen al extremo
    // derecho, como antes; la marca ya no ocupa este espacio.
    container(row![
        grouping_button(app),
        Space::new(Length::Fixed(4.0), Length::Fill),
        digits_button(app),
        horizontal_space(),
        row(base_items).spacing(1),
    ])
    .height(Length::Fixed(24.0))
    .padding(pad(0, 5, 0, 5))
    .width(Length::Fill)
    .align_y(Alignment::Center)
    .style(theme::display_toolbar)
    .into()
}

fn display_section(app: &App) -> View<'_> {
    let lang = app.language;
    let calculator = &app.calculators[app.active];
    let help = app.prompter_help().unwrap_or_else(|| {
        tr(
            lang,
            "Escribe una expresión; Espacio abre funciones y constantes",
        )
    });
    let info_row = container(row![
        container(text("info").size(10).color(Color::WHITE))
            .padding(pad(0, 5, 0, 5))
            .style(theme::info_badge),
        Space::new(Length::Fixed(8.0), Length::Fill),
        text(help).size(11).color(theme::text_blue()),
    ])
    .height(Length::Fixed(18.0))
    .padding(pad(0, 5, 0, 5))
    .width(Length::Fill)
    .align_y(Alignment::Center);

    let result = calculator.result_text.as_deref().unwrap_or("");
    let result_size = result_font_size(result);
    let result_row = container(
        text(result)
            .size(result_size)
            .color(theme::text_blue())
            .align_x(Alignment::End)
            .wrapping(Wrapping::None),
    )
    .width(Length::Fill)
    .height(Length::Fixed(42.0))
    .align_x(Alignment::End)
    .align_y(Alignment::End)
    .padding(pad(0, 10, 0, 10));

    let error = calculator
        .error
        .as_ref()
        .map_or("", |error| error.message.as_str());
    let fit_toggle: View<'_> = if app.editor_fit_option_visible() {
        editor_fit_toggle(app)
    } else {
        Space::new(Length::Fixed(0.0), Length::Fixed(0.0)).into()
    };
    let error_color = if error.is_empty() {
        theme::text_blue()
    } else {
        theme::display_error()
    };
    let error_row = container(
        row![
            container(text(error).size(11).color(error_color))
                .width(Length::Fill)
                .clip(true),
            fit_toggle,
        ]
        .spacing(4)
        .align_y(Alignment::Center),
    )
    .height(Length::Fixed(16.0))
    .width(Length::Fill)
    .padding(pad(0, 6, 0, 6))
    .align_y(Alignment::Center);

    let divider = container(Space::new(Length::Fill, Length::Fixed(1.0)))
        .height(Length::Fixed(1.0))
        .width(Length::Fill)
        .style(theme::display_divider);

    let editor_height = editor_height_for_lines(app.editor_lines);
    let expression = text_editor(&calculator.content)
        .size(app.editor_font_size)
        .line_height(iced::widget::text::LineHeight::Absolute(iced::Pixels(
            EDITOR_LINE_HEIGHT,
        )))
        // 15 px a la derecha reservan el carril de la barra de desplazamiento
        // (6 px + 2 px de margen a cada lado); el texto queda con 418 px.
        .padding(pad(0, 15, 0, 5))
        .height(Length::Shrink)
        .width(438.0)
        .wrapping(Wrapping::WordOrGlyph)
        .on_action(Message::Editor)
        .key_binding(editor_key_binding(
            app.prompter.is_some(),
            app.blocks_main_input(),
        ))
        .style(theme::expression_editor);
    // La lista es la dueña de la barra de desplazamiento. Reserva 10 px a la
    // derecha del editor (los 428 px del texto más el margen de la barra) para
    // que esta no tape la operación cuando aparece.
    let expression = scrollable(expression)
        .id(scrollable::Id::new(EDITOR_SCROLL_ID))
        .direction(scrollable::Direction::Vertical(
            scrollable::Scrollbar::new()
                .width(6.0)
                .scroller_width(6.0)
                .margin(2.0),
        ))
        .height(Length::Fixed(editor_height))
        .width(Length::Fixed(438.0))
        .on_scroll(|viewport| Message::EditorScrolled(viewport.absolute_offset().y))
        .style(theme::expression_scrollable);

    container(column![
        info_row, result_row, error_row, divider, expression,
    ])
    .padding(pad(1, 0, 3, 0))
    .width(Length::Fill)
    // 18 + 42 + 16 + 1 + relleno vertical (4) + editor.
    .height(Length::Fixed(81.0 + editor_height))
    .style(theme::display_panel)
    .into()
}

/// Alternativa que aparece cuando la operación supera las siete filas: reduce
/// automáticamente el tamaño de la letra para que vuelva a caber.
fn editor_fit_toggle(app: &App) -> View<'_> {
    let lang = app.language;
    let active = app.editor_fit_text;
    let label = if active {
        tr(lang, "Escalando texto")
    } else {
        tr(lang, "Escalar texto a 7 líneas")
    };
    let hint = if active {
        tr(
            lang,
            "Desactivar el escalado automático: vuelve la letra normal y reaparece la barra de desplazamiento si hace falta",
        )
    } else {
        tr(
            lang,
            "Reduce automáticamente el tamaño del texto para que la operación quepa en 7 líneas",
        )
    };
    let toggle = button(text(label).size(10))
        .on_press(Message::ToggleEditorFitText)
        .padding(pad(0, 6, 0, 6))
        .height(Length::Fixed(15.0))
        .style(theme::editor_fit_toggle(active));
    with_hint(app.show_hints_in_widgets(), toggle.into(), hint)
}

fn result_font_size(result: &str) -> u16 {
    match result.chars().count() {
        0..=13 => 34,
        14..=20 => 28,
        21..=28 => 22,
        _ => 17,
    }
}

fn with_hint(enabled: bool, content: View<'_>, hint: impl Into<String>) -> View<'_> {
    with_hint_at(enabled, content, hint, tooltip::Position::Top)
}

fn with_hint_bottom(enabled: bool, content: View<'_>, hint: impl Into<String>) -> View<'_> {
    with_hint_at(enabled, content, hint, tooltip::Position::Bottom)
}

fn with_hint_at(
    enabled: bool,
    content: View<'_>,
    hint: impl Into<String>,
    position: tooltip::Position,
) -> View<'_> {
    if !enabled {
        return content;
    }
    let hint = container(text(hint.into()).size(10).color(Color::WHITE))
        .padding(pad(3, 6, 3, 6))
        .style(theme::tooltip_box);
    tooltip(content, hint, position)
        .gap(4)
        .padding(4)
        .snap_within_viewport(true)
        .into()
}

fn strip_row(app: &App) -> View<'_> {
    let lang = app.language;
    let angle = app.calculators[app.active].angle;
    let hist = button(text("hist").size(11))
        .on_press(Message::OpenHistory)
        .height(Length::Fixed(19.0))
        .padding(pad(0, 7, 0, 7))
        .style(theme::display_chip(false));
    let hist_add = button(text("hist +").size(11))
        .on_press(Message::AddHistory)
        .height(Length::Fixed(19.0))
        .padding(pad(0, 6, 0, 6))
        .style(theme::display_chip(false));
    let case = button(text("abc→Abc").size(11))
        .on_press(Message::ImproveExpression)
        .height(Length::Fixed(19.0))
        .padding(pad(0, 6, 0, 6))
        .style(theme::display_chip(false));
    let hist = with_hint(
        app.show_hints_in_widgets(),
        hist.into(),
        tr(lang, "Abrir el historial de cálculos"),
    );
    let hist_add = with_hint(
        app.show_hints_in_widgets(),
        hist_add.into(),
        tr(lang, "Añadir el resultado actual al historial"),
    );
    let case = with_hint(
        app.show_hints_in_widgets(),
        case.into(),
        tr(lang, "Mejorar la grafía de funciones y constantes (Ctrl+I)"),
    );

    let angle_button = |unit: AngleUnit, label: &'static str| -> View<'_> {
        let view: View<'_> = button(container(text(label).size(11)).center(Length::Fill))
            .on_press(Message::SetAngle(unit))
            .width(Length::Fixed(38.0))
            .height(Length::Fixed(19.0))
            .padding(0)
            .style(theme::status_toggle(angle == unit))
            .into();
        let mode_help = match unit {
            AngleUnit::Degrees => tr(lang, "Usar grados sexagesimales"),
            AngleUnit::Radians => tr(lang, "Usar radianes"),
            AngleUnit::Gradians => tr(lang, "Usar grados centesimales"),
        };
        with_hint(app.show_hints_in_widgets(), view, mode_help)
    };

    let angles = row![
        angle_button(AngleUnit::Degrees, "deg"),
        angle_button(AngleUnit::Radians, "rad"),
        angle_button(AngleUnit::Gradians, "grad"),
    ]
    .spacing(2);

    container(
        row![
            hist,
            hist_add,
            horizontal_space(),
            case,
            horizontal_space(),
            angles,
        ]
        .spacing(4)
        .align_y(Alignment::Center),
    )
    .height(Length::Fixed(24.0))
    .padding(pad(1, 5, 1, 5))
    .width(Length::Fill)
    .align_y(Alignment::Center)
    .into()
}

fn digits_button(app: &App) -> View<'_> {
    let lang = app.language;
    let digits_label = match app.calculators[app.active].digits {
        DigitFormat::Auto => "auto".to_owned(),
        DigitFormat::Fixed(digits) => digits.to_string(),
    };
    let digits = button(text(format!("dec {digits_label}")).size(11))
        .on_press(Message::ToggleDigitsMenu)
        .height(Length::Fixed(20.0))
        .padding(pad(0, 6, 0, 6))
        .style(theme::display_chip(false));
    with_hint(
        app.show_hints_in_widgets(),
        digits.into(),
        tr(lang, "Elegir los decimales del resultado (F9 los recorre)"),
    )
}

fn grouping_button(app: &App) -> View<'_> {
    let lang = app.language;
    let grouping = app.calculators[app.active].group_digits;
    let group = button(text(if grouping { "grp on" } else { "grp off" }).size(11))
        .on_press(Message::ToggleDigitGrouping)
        .height(Length::Fixed(20.0))
        .padding(pad(0, 6, 0, 6))
        .style(theme::display_chip(grouping));
    with_hint(
        app.show_hints_in_widgets(),
        group.into(),
        tr(lang, "Activar o desactivar el agrupador de miles (Ctrl+~)"),
    )
}

fn digits_menu_overlay(app: &App) -> View<'static> {
    let lang = app.language;
    let active = app.calculators[app.active].digits;
    let formats = [
        DigitFormat::Auto,
        DigitFormat::Fixed(0),
        DigitFormat::Fixed(1),
        DigitFormat::Fixed(2),
        DigitFormat::Fixed(3),
        DigitFormat::Fixed(4),
        DigitFormat::Fixed(5),
        DigitFormat::Fixed(6),
    ];
    let mut rows: Vec<View<'static>> = Vec::new();
    for (index, digits) in formats.into_iter().enumerate() {
        let selected = active == digits;
        let label = match digits {
            DigitFormat::Auto => tr(lang, "Automático").to_owned(),
            DigitFormat::Fixed(count) => tf(
                lang,
                if count == 1 {
                    "{} decimal"
                } else {
                    "{} decimales"
                },
                &[&count.to_string()],
            ),
        };
        let icon = if matches!(digits, DigitFormat::Auto) {
            MenuIcon::Sparkle
        } else {
            MenuIcon::Decimals
        };
        rows.push(menu_row(
            app,
            index,
            icon,
            label,
            None,
            Message::SetDigitFormat(digits),
            Some(selected),
        ));
    }
    let panel = container(column![
        menu_caption(lang, "Decimales", MenuIcon::Decimals),
        column(rows).spacing(0)
    ])
    .padding(pad(5, 5, 5, 5))
    .width(Length::Fixed(156.0))
    .style(theme::menu_panel);
    menu_overlay(panel.into(), DIGITS_MENU_LEFT, DIGITS_MENU_TOP)
}

fn tab_row(app: &App) -> View<'_> {
    let lang = app.language;
    let calculator = &app.calculators[app.active];
    let undo = button(container(text("←").size(14)).center(Length::Fill))
        .on_press_maybe((!calculator.undo.is_empty()).then_some(Message::Undo))
        .width(Length::Fixed(28.0))
        .height(Length::Fixed(20.0))
        .padding(0)
        .style(theme::display_chip(false));
    let redo = button(container(text("→").size(14)).center(Length::Fill))
        .on_press_maybe((!calculator.redo.is_empty()).then_some(Message::Redo))
        .width(Length::Fixed(28.0))
        .height(Length::Fixed(20.0))
        .padding(0)
        .style(theme::display_chip(false));
    let undo = with_hint(
        app.show_hints_in_widgets(),
        undo.into(),
        tr(lang, "Deshacer el último cambio de la expresión"),
    );
    let redo = with_hint(
        app.show_hints_in_widgets(),
        redo.into(),
        tr(lang, "Rehacer el último cambio deshecho"),
    );

    let mut items: Vec<View<'_>> = vec![
        undo,
        redo,
        Space::new(Length::Fixed(4.0), Length::Fill).into(),
    ];
    for set in 1..=5u8 {
        let index = usize::from(set - 1);
        let set_view: View<'_> =
            button(container(text(set.to_string()).size(11)).center(Length::Fill))
                .on_press(Message::SelectKeyboardSet(index))
                .width(Length::Fixed(KEYBOARD_SET_WIDTH))
                .height(Length::Fixed(20.0))
                .padding(0)
                .style(theme::status_toggle(app.keyboard_set == index))
                .into();
        items.push(with_hint(
            app.show_hints_in_widgets(),
            set_view,
            tf(
                lang,
                "Seleccionar conjunto de teclado {}",
                &[&set.to_string()],
            ),
        ));
    }
    container(row(items).spacing(3).align_y(Alignment::Center))
        .height(Length::Fixed(24.0))
        .padding(pad(1, 5, 1, 5))
        .width(Length::Fill)
        .into()
}

fn keypad_section(app: &App) -> View<'_> {
    let lang = app.language;
    let key_button = |label: &'static str,
                      message: Message,
                      width: f32,
                      style: fn(&Theme, button::Status) -> button::Style|
     -> View<'_> {
        key_button_with_hint(
            lang,
            app.show_hints_in_widgets(),
            label,
            message,
            width,
            style,
        )
    };
    let left_panel = container(
        column![
            keypad_row(vec![
                key_button("C", Message::Clear, 56.0, theme::keypad_button_red),
                slot_button(app, 0, 56.0),
                slot_button(app, 1, 56.0),
                slot_button(app, 2, 56.0),
                slot_button(app, 3, 56.0),
            ]),
            keypad_row(vec![
                slot_button(app, 4, 56.0),
                slot_button(app, 5, 56.0),
                slot_button(app, 6, 56.0),
                slot_button(app, 7, 56.0),
                slot_button(app, 8, 56.0),
            ]),
            keypad_row(vec![
                slot_button(app, 9, 56.0),
                slot_button(app, 10, 56.0),
                slot_button(app, 11, 56.0),
                slot_button(app, 12, 56.0),
                slot_button(app, 13, 56.0),
            ]),
            keypad_row(vec![
                slot_button(app, 14, 56.0),
                slot_button(app, 15, 56.0),
                slot_button(app, 16, 56.0),
                slot_button(app, 17, 56.0),
                slot_button(app, 18, 56.0),
            ]),
            keypad_row(vec![
                slot_button(app, 19, 56.0),
                slot_button(app, 20, 56.0),
                slot_button(app, 21, 56.0),
                slot_button(app, 22, 56.0),
                slot_button(app, 23, 56.0),
            ]),
        ]
        .spacing(3),
    )
    .padding(pad(5, 5, 5, 5))
    .style(theme::keypad_panel);

    let right_panel = container(
        column![
            keypad_row(vec![
                key_button("1", Message::Insert("1"), 38.0, theme::keypad_button),
                key_button("2", Message::Insert("2"), 38.0, theme::keypad_button),
                key_button("3", Message::Insert("3"), 38.0, theme::keypad_button),
            ]),
            keypad_row(vec![
                key_button("4", Message::Insert("4"), 38.0, theme::keypad_button),
                key_button("5", Message::Insert("5"), 38.0, theme::keypad_button),
                key_button("6", Message::Insert("6"), 38.0, theme::keypad_button),
            ]),
            keypad_row(vec![
                key_button("7", Message::Insert("7"), 38.0, theme::keypad_button),
                key_button("8", Message::Insert("8"), 38.0, theme::keypad_button),
                key_button("9", Message::Insert("9"), 38.0, theme::keypad_button),
            ]),
            keypad_row(vec![
                key_button("0", Message::Insert("0"), 38.0, theme::keypad_button),
                key_button(".", Message::Insert("."), 38.0, theme::keypad_button),
                key_button(";", Message::Insert(";"), 38.0, theme::keypad_button),
            ]),
            keypad_row(vec![
                key_button("000", Message::Insert("000"), 38.0, theme::keypad_button),
                key_button(
                    tr(lang, "Llevar res."),
                    Message::CarryResult,
                    78.0,
                    theme::keypad_button
                ),
            ]),
        ]
        .spacing(3),
    )
    .padding(pad(5, 5, 5, 5))
    .style(theme::keypad_panel);

    row![
        left_panel,
        Space::new(Length::Fixed(4.0), Length::Fill),
        right_panel
    ]
    .width(Length::Fill)
    .height(Length::Fixed(142.0))
    .align_y(Alignment::Center)
    .into()
}

fn keypad_row(items: Vec<View<'_>>) -> View<'_> {
    row(items).spacing(4).into()
}

fn slot_button(app: &App, index: usize, width: f32) -> View<'_> {
    let lang = app.language;
    let key = app.keyboards[app.keyboard_set]
        .slots
        .get(index)
        .copied()
        .flatten();
    let label = key.map_or("", |key| key.label());
    let font_size = if label.len() >= 8 { 12 } else { 13 };
    let content =
        container(text(label).size(font_size).color(theme::secondary_text())).center(Length::Fill);
    let button = button(content)
        .width(Length::Fixed(width))
        .height(Length::Fixed(24.0))
        .padding(0)
        .style(theme::keypad_button);
    if key.is_some() {
        let view: View<'_> = button.on_press(Message::KeypadSlot(index)).into();
        with_hint(
            app.show_hints_in_widgets(),
            view,
            tf(
                lang,
                "Tecla configurable: {}",
                &[key.map_or("", KeySlot::inventory_label)],
            ),
        )
    } else {
        button.into()
    }
}

fn key_hint(lang: Language, label: &str) -> Option<&'static str> {
    if label == "C" {
        Some(tr(lang, "Borrar la expresión y el resultado"))
    } else if matches!(
        label,
        "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9"
    ) {
        Some(tr(lang, "Insertar una cifra"))
    } else if label == "." {
        Some(tr(lang, "Insertar el separador decimal"))
    } else if label == ";" {
        Some(tr(lang, "Insertar el separador de argumentos"))
    } else if label == "000" {
        Some(tr(lang, "Insertar 000"))
    } else if label == tr(lang, "Llevar res.") {
        Some(tr(lang, "Llevar el resultado a la expresión"))
    } else {
        None
    }
}

fn key_button_with_hint(
    lang: Language,
    show_hints: bool,
    label: &str,
    message: Message,
    width: f32,
    style: fn(&Theme, button::Status) -> button::Style,
) -> View<'_> {
    let view: View<'_> = button(container(text(label).size(13)).center(Length::Fill))
        .on_press(message)
        .width(Length::Fixed(width))
        .height(Length::Fixed(24.0))
        .padding(0)
        .style(style)
        .into();
    if let Some(hint) = key_hint(lang, label) {
        with_hint(show_hints, view, hint)
    } else {
        view
    }
}

fn bottom_section(app: &App) -> View<'_> {
    let lang = app.language;
    let functions = button(container(text(tr(lang, "Funciones")).size(13)).center(Length::Fill))
        .on_press(Message::OpenFunctionsManager)
        .width(Length::Fixed(78.0))
        .height(Length::Fixed(26.0))
        .padding(0)
        .style(theme::secondary_button);
    let variables = button(container(text("Variables").size(13)).center(Length::Fill))
        .on_press(Message::OpenVariablesManager)
        .width(Length::Fixed(76.0))
        .height(Length::Fixed(26.0))
        .padding(0)
        .style(theme::secondary_button);
    let functions = with_hint(
        app.show_hints_in_widgets(),
        functions.into(),
        tr(lang, "Abrir el gestor de funciones y constantes"),
    );
    let variables = with_hint(
        app.show_hints_in_widgets(),
        variables.into(),
        tr(lang, "Abrir el gestor de variables de usuario"),
    );
    let functions_panel = container(row![
        functions,
        Space::new(Length::Fixed(4.0), Length::Fill),
        variables
    ])
    .padding(pad(5, 4, 5, 4))
    .style(theme::keypad_panel);

    let memory_button = |label: &'static str, message: Message| -> View<'_> {
        let view: View<'_> = button(container(text(label).size(13)).center(Length::Fill))
            .on_press(message)
            .width(Length::Fixed(29.0))
            .height(Length::Fixed(26.0))
            .padding(0)
            .style(theme::secondary_button)
            .into();
        let hint = match label {
            "M+" => tr(lang, "Sumar el resultado a la memoria"),
            "M-" => tr(lang, "Restar el resultado de la memoria"),
            "MR" => tr(lang, "Insertar el valor de memoria en la expresión"),
            _ => tr(lang, "Borrar la memoria"),
        };
        with_hint(app.show_hints_in_widgets(), view, hint)
    };
    let memory_field = container(
        text(app.memory_text())
            .size(14)
            .color(theme::secondary_text())
            .wrapping(Wrapping::None),
    )
    .width(Length::Fixed(128.0))
    .height(Length::Fixed(26.0))
    .padding(pad(0, 8, 0, 8))
    .align_y(Alignment::Center)
    .style(theme::memory_field);
    let memory_panel = container(
        row![
            memory_button("M+", Message::MemoryPlus),
            memory_button("M-", Message::MemoryMinus),
            memory_button("MR", Message::MemoryRecall),
            memory_button("MC", Message::MemoryClear),
            Space::new(Length::Fixed(5.0), Length::Fill),
            memory_field,
        ]
        .spacing(3),
    )
    .padding(pad(5, 4, 5, 4))
    .style(theme::keypad_panel);

    row![
        functions_panel,
        Space::new(Length::Fixed(5.0), Length::Fill),
        memory_panel
    ]
    .width(Length::Fill)
    .height(Length::Fixed(36.0))
    .into()
}

/// Barra horizontal del pie que sustituye a los antiguos botones `+` y `−`.
///
/// Toda la franja es el área de arrastre: pulsar y bajar agranda la ventana
/// (y muestra una línea más del editor, con el borde inferior siguiendo al
/// cursor); pulsar y subir la encoge. El asa de tres trazos, centrada en la
/// franja, y el cambio de color al pasar el puntero indican que es un control
/// arrastrable, no un botón. La leyenda vive únicamente en la pista.
fn editor_resize_bar(app: &App) -> View<'_> {
    let lang = app.language;
    let lines = app.editor_lines;
    let dragging = app.is_resizing_editor();
    let hovered = app.editor_bar_hovered();

    let grip_line = || -> View<'_> {
        container(Space::new(Length::Fixed(46.0), Length::Fixed(2.0)))
            .style(theme::editor_resize_grip(hovered, dragging))
            .into()
    };
    let grip: View<'_> = column![grip_line(), grip_line(), grip_line()]
        .spacing(2)
        .into();

    let bar: View<'_> = container(grip)
        .width(Length::Fill)
        .height(Length::Fixed(18.0))
        .align_x(Alignment::Center)
        .align_y(Alignment::Center)
        .padding(pad(0, 6, 0, 6))
        .style(theme::editor_resize_bar(hovered, dragging))
        .into();

    let bar: View<'_> = mouse_area(bar)
        .on_press(Message::BeginEditorResize)
        .on_enter(Message::EditorBarHover(true))
        .on_exit(Message::EditorBarHover(false))
        .interaction(mouse::Interaction::ResizingVertically)
        .into();

    let line_label = if lines == 1 {
        tr(lang, "1 línea").to_owned()
    } else {
        tf(lang, "{} líneas", &[&lines.to_string()])
    };
    let hint = if dragging {
        tf(lang, "{} · suelta para fijar la altura", &[&line_label])
    } else if lines <= 1 {
        tf(
            lang,
            "Arrastra para cambiar la altura · {} · doble clic para mostrar todo (máx. 7 líneas)",
            &[&line_label],
        )
    } else {
        tf(
            lang,
            "Arrastra para cambiar la altura · {} · doble clic para dejar una sola fila",
            &[&line_label],
        )
    };
    with_hint(app.show_hints_in_widgets(), bar, hint)
}

fn prompter_overlay(app: &App) -> View<'_> {
    let lang = app.language;
    let Some(prompter) = app.prompter.as_ref() else {
        return Space::new(0, 0).into();
    };
    let header_text = if prompter.preview_active && !prompter.entries.is_empty() {
        prompter
            .entries
            .get(prompter.selected)
            .map_or_else(|| prompter.filter.clone(), |entry| entry.name.clone())
    } else if prompter.filter.is_empty() {
        tr(lang, "Funciones y constantes").to_owned()
    } else {
        prompter.filter.clone()
    };
    let header = container(text(header_text).size(15).color(theme::text_blue()))
        .padding(pad(3, 7, 3, 7))
        .width(Length::Fill)
        .style(theme::prompter_header);

    let mut rows: Vec<View<'_>> = Vec::new();
    let end = (prompter.window_start + 12).min(prompter.entries.len());
    for index in prompter.window_start..end {
        let entry = &prompter.entries[index];
        let selected = index == prompter.selected;
        let type_label = match entry.kind {
            crate::catalog::CatalogKind::Constant => tr(lang, "constante"),
            crate::catalog::CatalogKind::Function | crate::catalog::CatalogKind::UserFunction => {
                tr(lang, "función")
            }
            crate::catalog::CatalogKind::UserVariable => tr(lang, "variable"),
        };
        let type_color = if selected {
            theme::focused_soft_text()
        } else {
            theme::muted_gray()
        };
        let value_color = match (entry.kind, selected) {
            (_, true) => Color::WHITE,
            (
                crate::catalog::CatalogKind::Constant | crate::catalog::CatalogKind::UserVariable,
                false,
            ) => theme::constant_green(),
            (
                crate::catalog::CatalogKind::Function | crate::catalog::CatalogKind::UserFunction,
                false,
            ) => theme::ink(),
        };
        let font = Font {
            weight: iced::font::Weight::Bold,
            ..Font::DEFAULT
        };
        rows.push(
            button(
                row![
                    text(type_label)
                        .size(9)
                        .color(type_color)
                        .width(Length::Fixed(50.0)),
                    text(&entry.display).size(11).font(font).color(value_color),
                ]
                .padding(pad(0, 4, 0, 4))
                .align_y(Alignment::Center),
            )
            .on_press(Message::PrompterClick(index))
            .width(Length::Fill)
            .height(Length::Fixed(16.0))
            .padding(0)
            .style(theme::prompter_row(selected))
            .into(),
        );
    }
    if rows.is_empty() {
        rows.push(
            container(
                text(tr(lang, "Sin coincidencias"))
                    .size(11)
                    .color(theme::muted_gray()),
            )
            .padding(pad(0, 6, 0, 6))
            .into(),
        );
    }
    let list = column(rows).spacing(1);
    let panel = container(column![header, container(list).padding(pad(3, 0, 3, 0)),])
        .width(Length::Fixed(326.0))
        .height(Length::Fixed(232.0))
        .style(theme::popup_panel);

    container(panel)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Alignment::Center)
        .align_y(Alignment::End)
        .padding(pad(0, 0, 36, 0))
        .into()
}

fn history_overlay(app: &App) -> View<'_> {
    let lang = app.language;
    let mut entries: Vec<View<'_>> = Vec::new();
    if app.history.is_empty() {
        return container(
            column![
                menu_icon(MenuIcon::History, theme::secondary_muted()),
                Space::new(Length::Fill, Length::Fixed(8.0)),
                text(tr(lang, "Aún no hay expresiones guardadas."))
                    .size(12.5)
                    .color(theme::secondary_muted()),
            ]
            .align_x(Alignment::Center),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .style(theme::secondary_card)
        .into();
    }

    for (index, entry) in app.history.iter().enumerate() {
        let armed = app.history_armed == Some(index);
        let newest = index == 0;
        let entry_text_color = if armed {
            theme::on_yellow()
        } else {
            theme::secondary_text()
        };
        let result_text_color = if armed {
            theme::on_yellow()
        } else {
            theme::text_blue()
        };
        let delete = button(container(text("×").size(15)).center(Length::Fill))
            .on_press(Message::HistoryDelete(index))
            .width(Length::Fixed(28.0))
            .height(Length::Fixed(28.0))
            .padding(0)
            .style(theme::secondary_danger_button);
        let body = button(
            container(
                column![
                    text(&entry.expression).size(12.5).color(entry_text_color),
                    Space::new(Length::Fill, Length::Fixed(2.0)),
                    text(format!("= {}", entry.result))
                        .size(11.5)
                        .color(result_text_color),
                ]
                .width(Length::Fill),
            )
            .padding(pad(0, 10, 0, 10))
            .width(Length::Fill),
        )
        .on_press(Message::HistoryClick(index))
        .width(Length::Fill)
        .height(Length::Fixed(52.0))
        .padding(0)
        .style(theme::history_row(armed, newest));
        entries.push(
            row![
                with_hint(
                    app.show_hints_in_widgets(),
                    body.into(),
                    tr(
                        lang,
                        "Un clic selecciona; doble clic pide confirmación para recuperar la expresión",
                    ),
                ),
                Space::new(Length::Fixed(6.0), Length::Fill),
                with_hint(
                    app.show_hints_in_widgets(),
                    delete.into(),
                    tr(lang, "Elimina esta entrada del historial"),
                ),
            ]
            .width(Length::Fill)
            .height(Length::Fixed(52.0))
            .align_y(Alignment::Center)
            .into(),
        );
    }
    let list = scrollable(column(entries).spacing(6))
        .height(Length::Fill)
        .style(theme::secondary_scrollable);
    container(list)
        .padding(pad(8, 8, 6, 8))
        .width(Length::Fill)
        .height(Length::Fill)
        .style(theme::secondary_card)
        .into()
}

fn modal_overlay(app: &App) -> View<'_> {
    let lang = app.language;
    let Some(modal) = app.modal.as_ref() else {
        return Space::new(0, 0).into();
    };
    let (title, body, accept_label) = match modal {
        Modal::Message { title, body } => (title.as_str(), body.as_str(), tr(lang, "Aceptar")),
        Modal::ConfirmHistory(_) => (
            tr(lang, "Confirmar recuperación"),
            tr(
                lang,
                "Esta expresión sustituirá la expresión actual de la calculadora.",
            ),
            tr(lang, "Aceptar"),
        ),
    };
    let mut buttons: Vec<View<'_>> = Vec::new();
    if matches!(modal, Modal::ConfirmHistory(_)) {
        buttons.push(with_hint(
            app.show_hints_in_widgets(),
            manager_button(tr(lang, "Cancelar"), Some(Message::ModalCancel), 86.0),
            tr(lang, "Cierra el diálogo sin cambiar la expresión"),
        ));
    }
    buttons.push(with_hint(
        app.show_hints_in_widgets(),
        manager_primary_button(accept_label, Some(Message::ModalAccept), 86.0),
        tr(lang, "Acepta y cierra el diálogo"),
    ));

    let card = container(
        column![
            text(title)
                .size(13.5)
                .font(Font {
                    weight: iced::font::Weight::Bold,
                    ..Font::DEFAULT
                })
                .color(theme::text_blue()),
            Space::new(Length::Fill, Length::Fixed(8.0)),
            text(body)
                .size(12.5)
                .color(theme::secondary_text())
                .wrapping(Wrapping::WordOrGlyph),
            Space::new(Length::Fill, Length::Fixed(14.0)),
            row(buttons).spacing(6).align_y(Alignment::Center),
        ]
        .width(Length::Fill)
        .height(Length::Shrink),
    )
    .padding(pad(12, 16, 12, 16))
    .width(Length::Fixed(322.0))
    .style(theme::modal_card);

    container(card)
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .style(theme::modal_dimmer)
        .into()
}

fn manager_button(label: impl Into<String>, message: Option<Message>, width: f32) -> View<'static> {
    let mut button = button(container(text(label.into()).size(11.5)).center(Length::Fill))
        .width(Length::Fixed(width))
        .height(Length::Fixed(28.0))
        .padding(0)
        .style(theme::secondary_button);
    if let Some(message) = message {
        button = button.on_press(message);
    }
    button.into()
}

fn manager_primary_button(
    label: impl Into<String>,
    message: Option<Message>,
    width: f32,
) -> View<'static> {
    let mut button = button(container(text(label.into()).size(11.5)).center(Length::Fill))
        .width(Length::Fixed(width))
        .height(Length::Fixed(28.0))
        .padding(0)
        .style(theme::secondary_primary_button);
    if let Some(message) = message {
        button = button.on_press(message);
    }
    button.into()
}

/// Rótulo breve de sección, con el azul de texto de la casa.
fn secondary_caption(label: impl Into<String>) -> View<'static> {
    text(label.into())
        .size(11)
        .font(Font {
            weight: iced::font::Weight::Bold,
            ..Font::DEFAULT
        })
        .color(theme::text_blue())
        .into()
}

/// Casilla real de Configuración: recuadro de 16×16 con marca vectorial y
/// etiqueta clicable en toda la fila.
fn secondary_checkbox(
    label: &'static str,
    checked: bool,
    message: Message,
    width: Length,
) -> View<'static> {
    let glyph: View<'static> = if checked {
        menu_icon(MenuIcon::Check, Color::from_rgb8(28, 39, 47))
    } else {
        Space::new(Length::Fill, Length::Fill).into()
    };
    let glyph = container(glyph)
        .width(Length::Fixed(16.0))
        .height(Length::Fixed(16.0))
        .align_x(Alignment::Center)
        .align_y(Alignment::Center)
        .style(theme::secondary_checkbox(checked));
    button(
        container(
            row![
                glyph,
                Space::new(Length::Fixed(7.0), Length::Fill),
                text(label).size(11.5).color(theme::secondary_text()),
            ]
            .align_y(Alignment::Center),
        )
        .padding(pad(0, 6, 0, 6))
        .align_x(Alignment::Start)
        .width(Length::Fill),
    )
    .on_press(message)
    .width(width)
    .height(Length::Fixed(28.0))
    .padding(0)
    .style(theme::secondary_check_row)
    .into()
}

fn secondary_separator_line() -> View<'static> {
    container(Space::new(Length::Fill, Length::Fixed(1.0)))
        .width(Length::Fill)
        .style(theme::secondary_separator)
        .into()
}

fn manager_overlay(app: &App) -> View<'_> {
    let Some(manager) = app.manager.as_ref() else {
        return Space::new(0, 0).into();
    };
    match manager.kind {
        ManagerKind::Functions => functions_manager_panel(app, manager),
        ManagerKind::Variables => variables_manager_panel(app, manager),
    }
}

fn manager_help_button(lang: Language, show_hints: bool, help: HelpTopic) -> View<'static> {
    with_hint(
        show_hints,
        manager_button(tr(lang, "Ayuda"), Some(Message::OpenHelp(help)), 68.0),
        tr(lang, "Abre la ayuda de este gestor sin cerrarlo"),
    )
}

fn functions_manager_panel<'a>(app: &'a App, manager: &'a ManagerState) -> View<'a> {
    if let Some(form) = manager.function_form.as_ref() {
        function_form_view(form, app.show_hints_in_widgets(), app.language)
    } else {
        function_list_view(app, manager)
    }
}

fn function_list_view<'a>(app: &'a App, manager: &'a ManagerState) -> View<'a> {
    let lang = app.language;
    let filter = manager.filter.to_ascii_lowercase();
    let mut items: Vec<(String, String, ManagerTarget)> = Vec::new();
    if manager.tab != FunctionTab::User {
        for entry in catalog::all_entries() {
            if !filter.is_empty()
                && !entry.name.to_ascii_lowercase().contains(&filter)
                && !entry.display.to_ascii_lowercase().contains(&filter)
            {
                continue;
            }
            let (kind_label, target) = match entry.kind {
                CatalogKind::Function => (
                    tr(lang, "función"),
                    ManagerTarget::BuiltinFunction(entry.name.clone()),
                ),
                CatalogKind::Constant => (
                    tr(lang, "constante"),
                    ManagerTarget::BuiltinConstant(entry.name.clone()),
                ),
                CatalogKind::UserFunction | CatalogKind::UserVariable => continue,
            };
            items.push((
                entry.name.to_ascii_lowercase(),
                kind_label.to_owned(),
                target,
            ));
        }
    }
    if manager.tab != FunctionTab::BuiltIn {
        for function in &app.user_data.functions {
            if !filter.is_empty() && !function.name.to_ascii_lowercase().contains(&filter) {
                continue;
            }
            items.push((
                function.name.to_ascii_lowercase(),
                tr(lang, "usuario").to_owned(),
                ManagerTarget::UserFunction(function.name.to_ascii_lowercase()),
            ));
        }
    }
    items.sort_by(|left, right| left.0.cmp(&right.0));

    let filter_input = text_input(tr(lang, "Filtro…"), &manager.filter)
        .on_input(Message::ManagerFilter)
        .width(Length::Fill)
        .padding(pad(5, 7, 5, 7))
        .size(12)
        .style(theme::form_input);
    let filter_clear = with_hint(
        app.show_hints_in_widgets(),
        manager_button(
            tr(lang, "Limpiar filtro"),
            (!manager.filter.is_empty()).then_some(Message::ManagerFilter(String::new())),
            96.0,
        ),
        tr(lang, "Borra el filtro de búsqueda"),
    );
    let tab_button = |label: &'static str, tab: FunctionTab, width: f32| -> View<'a> {
        let hint = match tab {
            FunctionTab::All => tr(lang, "Muestra todas las entradas"),
            FunctionTab::BuiltIn => tr(lang, "Muestra solo las funciones y constantes integradas"),
            FunctionTab::User => tr(lang, "Muestra solo las funciones de usuario"),
        };
        let item: View<'a> = button(container(text(label).size(11.5)).center(Length::Fill))
            .on_press(Message::ManagerTab(tab))
            .width(Length::Fixed(width))
            .height(Length::Fixed(28.0))
            .padding(0)
            .style(theme::secondary_tab(manager.tab == tab, true))
            .into();
        with_hint(app.show_hints_in_widgets(), item, hint)
    };
    let filter_row = row![
        filter_input,
        filter_clear,
        manager_help_button(lang, app.show_hints_in_widgets(), HelpTopic::Functions),
    ]
    .spacing(8)
    .align_y(Alignment::Center);
    let tabs_row = row![
        tab_button(tr(lang, "Todas"), FunctionTab::All, 90.0),
        tab_button(tr(lang, "Integradas"), FunctionTab::BuiltIn, 108.0),
        tab_button(tr(lang, "Usuario"), FunctionTab::User, 94.0),
    ]
    .spacing(6)
    .align_y(Alignment::Center);

    let mut list_rows: Vec<View<'a>> = Vec::new();
    if items.is_empty() {
        list_rows.push(
            container(
                text(tr(lang, "No hay entradas que coincidan."))
                    .size(12)
                    .color(theme::secondary_muted()),
            )
            .padding(pad(1, 8, 1, 8))
            .into(),
        );
    }
    for (_, kind_label, target) in &items {
        let display = match target {
            ManagerTarget::BuiltinFunction(name) | ManagerTarget::BuiltinConstant(name) => {
                name.clone()
            }
            ManagerTarget::UserFunction(lower) => app
                .user_data
                .functions
                .iter()
                .find(|function| function.name.eq_ignore_ascii_case(lower))
                .map_or_else(|| lower.clone(), |function| function.name.clone()),
            ManagerTarget::UserVariable(_) => continue,
        };
        let selected = manager.selected.as_ref() == Some(target);
        list_rows.push(
            button(
                row![
                    text(kind_label.clone())
                        .size(10)
                        .color(if selected {
                            theme::selected_soft_text()
                        } else {
                            theme::secondary_muted()
                        })
                        .width(Length::Fixed(78.0)),
                    text(display)
                        .size(12)
                        .font(Font {
                            weight: iced::font::Weight::Bold,
                            ..Font::DEFAULT
                        })
                        .color(if selected {
                            Color::WHITE
                        } else {
                            theme::secondary_text()
                        }),
                ]
                .padding(pad(0, 8, 0, 8))
                .align_y(Alignment::Center),
            )
            .on_press(Message::ManagerSelect(target.clone()))
            .width(Length::Fill)
            .height(Length::Fixed(27.0))
            .padding(0)
            .style(theme::secondary_row(selected))
            .into(),
        );
    }
    let list = scrollable(column(list_rows).spacing(1))
        .height(Length::Fill)
        .style(theme::secondary_scrollable);
    let list_panel = container(list)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(pad(4, 4, 4, 4))
        .style(theme::secondary_panel);

    let (detail_title, detail_body) = match manager.selected.as_ref() {
        Some(target) => manager_details(app, target),
        None => (
            tr(lang, "Detalles").to_owned(),
            tr(lang, "Selecciona una función o constante de la lista.").to_owned(),
        ),
    };
    let details = container(
        column![
            text(detail_title)
                .size(12.5)
                .font(Font {
                    weight: iced::font::Weight::Bold,
                    ..Font::DEFAULT
                })
                .color(theme::text_blue()),
            text(detail_body)
                .size(11.5)
                .color(theme::secondary_text())
                .wrapping(Wrapping::WordOrGlyph),
        ]
        .spacing(3),
    )
    .width(Length::Fill)
    .height(Length::Fixed(64.0))
    .padding(pad(6, 10, 6, 10))
    .style(theme::secondary_card);

    let selected = manager.selected.as_ref();
    let edit = selected
        .is_some_and(|target| matches!(target, ManagerTarget::UserFunction(_)))
        .then_some(Message::ManagerEdit);
    let delete = edit.clone().map(|_| Message::ManagerDelete);
    let insert = selected.is_some().then_some(Message::ManagerInsert);
    let actions = row![
        with_hint(
            app.show_hints_in_widgets(),
            manager_button(tr(lang, "Nueva"), Some(Message::ManagerNew), 72.0),
            tr(lang, "Crea una nueva función de usuario"),
        ),
        with_hint(
            app.show_hints_in_widgets(),
            manager_button(tr(lang, "Editar"), edit, 72.0),
            tr(lang, "Edita la función de usuario seleccionada"),
        ),
        with_hint(
            app.show_hints_in_widgets(),
            manager_button(tr(lang, "Eliminar"), delete, 74.0),
            tr(lang, "Elimina la función de usuario seleccionada"),
        ),
        with_hint(
            app.show_hints_in_widgets(),
            manager_primary_button(tr(lang, "Insertar"), insert, 80.0),
            tr(lang, "Inserta el nombre seleccionado en la expresión"),
        ),
        with_hint(
            app.show_hints_in_widgets(),
            manager_button(tr(lang, "Cerrar"), Some(Message::ManagerClose), 72.0),
            tr(lang, "Cierra el gestor sin insertar nada"),
        ),
    ]
    .spacing(6);
    let clear_expression = with_hint(
        app.show_hints_in_widgets(),
        secondary_checkbox(
            tr(lang, "Limpiar expresión"),
            manager.clear_expression,
            Message::ManagerToggleClear,
            Length::Fixed(176.0),
        ),
        tr(
            lang,
            "Borra la expresión activa antes de insertar el nombre seleccionado",
        ),
    );
    let footer = row![
        clear_expression,
        horizontal_space(),
        text(tr(lang, "Importar/Exportar online: fuera de alcance"))
            .size(10.5)
            .color(theme::secondary_muted()),
    ]
    .align_y(Alignment::Center);

    column![
        filter_row,
        Space::new(Length::Fill, Length::Fixed(8.0)),
        tabs_row,
        Space::new(Length::Fill, Length::Fixed(8.0)),
        list_panel,
        Space::new(Length::Fill, Length::Fixed(8.0)),
        details,
        Space::new(Length::Fill, Length::Fixed(8.0)),
        actions,
        Space::new(Length::Fill, Length::Fixed(8.0)),
        footer,
    ]
    .height(Length::Fill)
    .width(Length::Fill)
    .into()
}

fn manager_details(app: &App, target: &ManagerTarget) -> (String, String) {
    let lang = app.language;
    match target {
        ManagerTarget::BuiltinFunction(name) | ManagerTarget::BuiltinConstant(name) => {
            let entries = catalog::all_entries();
            if let Some(entry) = entries.iter().find(|entry| entry.name == *name) {
                let kind = match entry.kind {
                    CatalogKind::Function => tr(lang, "Función integrada"),
                    CatalogKind::Constant => tr(lang, "Constante integrada"),
                    CatalogKind::UserFunction | CatalogKind::UserVariable => {
                        tr(lang, "Entrada integrada")
                    }
                };
                (
                    name.clone(),
                    tf(lang, "{}: {}", &[kind, entry.help.as_str()]),
                )
            } else {
                (name.clone(), tr(lang, "Entrada integrada.").to_owned())
            }
        }
        ManagerTarget::UserFunction(lower) => app
            .user_data
            .functions
            .iter()
            .find(|function| function.name.eq_ignore_ascii_case(lower))
            .map_or_else(
                || {
                    (
                        lower.clone(),
                        tr(lang, "La función ya no existe.").to_owned(),
                    )
                },
                |function| {
                    (
                        format!("{}({})", function.name, function.parameters.join("; ")),
                        tf(
                            lang,
                            "Fórmula: {} · Autor: {} · {}",
                            &[
                                function.formula.as_str(),
                                function.author.as_str(),
                                function.description.as_str(),
                            ],
                        ),
                    )
                },
            ),
        ManagerTarget::UserVariable(_) => {
            (tr(lang, "Variable de usuario").to_owned(), String::new())
        }
    }
}

fn function_form_view(
    form: &crate::app::FunctionForm,
    show_hints: bool,
    lang: Language,
) -> View<'_> {
    let editing = form.editing.is_some();
    let title = if editing {
        tr(lang, "Editar función")
    } else {
        tr(lang, "Nueva función")
    };
    let name_input = text_input(tr(lang, "Nombre de la función"), &form.name)
        .width(Length::Fixed(214.0))
        .padding(pad(5, 7, 5, 7))
        .size(12)
        .style(theme::form_input);
    let name_input = if editing {
        name_input
    } else {
        name_input.on_input(|value| Message::FunctionFormField(FunctionField::Name, value))
    };
    let parameters_input = text_input("x", &form.parameters)
        .on_input(|value| Message::FunctionFormField(FunctionField::Parameters, value))
        .width(Length::Fixed(214.0))
        .padding(pad(5, 7, 5, 7))
        .size(12)
        .style(theme::form_input);
    let formula_input = text_input(tr(lang, "Fórmula"), &form.formula)
        .on_input(|value| Message::FunctionFormField(FunctionField::Formula, value))
        .width(Length::Fill)
        .padding(pad(5, 7, 5, 7))
        .size(12)
        .style(theme::form_input);
    let author_input = text_input("unknown", &form.author)
        .on_input(|value| Message::FunctionFormField(FunctionField::Author, value))
        .width(Length::Fixed(214.0))
        .padding(pad(5, 7, 5, 7))
        .size(12)
        .style(theme::form_input);
    let description_input = text_input("", &form.description)
        .on_input(|value| Message::FunctionFormField(FunctionField::Description, value))
        .width(Length::Fixed(214.0))
        .padding(pad(5, 7, 5, 7))
        .size(12)
        .style(theme::form_input);
    let error = form.error.as_deref().unwrap_or("");
    let label = |label_text: &'static str| {
        text(tr(lang, label_text))
            .size(11)
            .font(Font {
                weight: iced::font::Weight::Bold,
                ..Font::DEFAULT
            })
            .color(theme::secondary_text())
    };
    let fields = container(
        column![
            row![
                column![label("Nombre de la función"), name_input].spacing(3),
                Space::new(Length::Fixed(12.0), Length::Fill),
                column![label("Variables de la función"), parameters_input].spacing(3),
            ],
            Space::new(Length::Fill, Length::Fixed(10.0)),
            column![label("Fórmula"), formula_input].spacing(3),
            Space::new(Length::Fill, Length::Fixed(10.0)),
            row![
                column![label("Autor"), author_input].spacing(3),
                Space::new(Length::Fixed(12.0), Length::Fill),
                column![label("Descripción"), description_input].spacing(3),
            ],
        ]
        .width(Length::Fill),
    )
    .padding(pad(12, 12, 12, 12))
    .width(Length::Fill)
    .style(theme::secondary_card);

    let header = row![
        text(title)
            .size(14)
            .font(Font {
                weight: iced::font::Weight::Bold,
                ..Font::DEFAULT
            })
            .color(theme::text_blue()),
        horizontal_space(),
        manager_help_button(lang, show_hints, HelpTopic::Functions),
    ]
    .align_y(Alignment::Center);

    column![
        header,
        Space::new(Length::Fill, Length::Fixed(10.0)),
        fields,
        Space::new(Length::Fill, Length::Fixed(8.0)),
        text(error).size(11.5).color(theme::red()),
        Space::new(Length::Fill, Length::Fill),
        row![
            horizontal_space(),
            with_hint(
                show_hints,
                manager_primary_button(tr(lang, "Guardar"), Some(Message::FunctionFormSave), 86.0),
                tr(lang, "Valida y guarda la función de usuario"),
            ),
            with_hint(
                show_hints,
                manager_button(
                    tr(lang, "Cancelar"),
                    Some(Message::FunctionFormCancel),
                    86.0,
                ),
                tr(lang, "Cierra el formulario sin guardar cambios"),
            ),
        ]
        .spacing(6),
    ]
    .height(Length::Fill)
    .width(Length::Fill)
    .into()
}

fn variables_manager_panel<'a>(app: &'a App, manager: &'a ManagerState) -> View<'a> {
    let lang = app.language;
    let mut rows: Vec<View<'a>> = Vec::new();
    if app.user_data.variables.is_empty() {
        rows.push(
            container(
                text(tr(lang, "No hay variables de usuario."))
                    .size(12)
                    .color(theme::secondary_muted()),
            )
            .padding(pad(2, 8, 2, 8))
            .into(),
        );
    }
    for variable in &app.user_data.variables {
        let target = ManagerTarget::UserVariable(variable.name.to_ascii_lowercase());
        let selected = manager.selected.as_ref() == Some(&target);
        rows.push(
            button(
                row![
                    text(variable.name.clone())
                        .size(12)
                        .color(if selected {
                            Color::WHITE
                        } else {
                            theme::secondary_text()
                        })
                        .width(Length::Fixed(224.0)),
                    text(variable.value_text.clone())
                        .size(12)
                        .color(if selected {
                            Color::WHITE
                        } else {
                            theme::secondary_text()
                        }),
                ]
                .padding(pad(0, 8, 0, 8))
                .align_y(Alignment::Center),
            )
            .on_press(Message::ManagerSelect(target))
            .width(Length::Fill)
            .height(Length::Fixed(28.0))
            .padding(0)
            .style(theme::secondary_row(selected))
            .into(),
        );
    }
    let list = container(
        scrollable(column(rows).spacing(1))
            .height(Length::Fill)
            .style(theme::secondary_scrollable),
    )
    .height(Length::Fill)
    .width(Length::Fill)
    .padding(pad(4, 4, 4, 4))
    .style(theme::secondary_panel);

    let form = manager.variable_form.as_ref();
    let name_value: &str = form.map_or("", |form| form.name.as_str());
    let value_value: &str = form.map_or("", |form| form.value.as_str());
    let name_input = text_input(tr(lang, "Nombre"), name_value)
        .width(Length::Fixed(184.0))
        .padding(pad(5, 7, 5, 7))
        .size(12)
        .style(theme::form_input);
    let value_input = text_input(tr(lang, "Valor"), value_value)
        .width(Length::Fixed(142.0))
        .padding(pad(5, 7, 5, 7))
        .size(12)
        .style(theme::form_input);
    let (name_input, value_input): (View<'a>, View<'a>) = match form {
        Some(_) => (
            name_input
                .on_input(|value| Message::VariableFormField(VariableField::Name, value))
                .into(),
            value_input
                .on_input(|value| Message::VariableFormField(VariableField::Value, value))
                .into(),
        ),
        None => (name_input.into(), value_input.into()),
    };
    let error = form.and_then(|form| form.error.as_deref()).unwrap_or("");
    let save = with_hint(
        app.show_hints_in_widgets(),
        manager_primary_button(
            tr(lang, "Guardar"),
            form.is_some().then_some(Message::VariableFormSave),
            84.0,
        ),
        tr(lang, "Valida y guarda la variable de usuario"),
    );
    let cancel = with_hint(
        app.show_hints_in_widgets(),
        manager_button(
            tr(lang, "Cancelar"),
            form.is_some().then_some(Message::VariableFormCancel),
            84.0,
        ),
        tr(lang, "Cierra el formulario sin guardar cambios"),
    );
    let field_label = |key: &'static str| {
        text(tr(lang, key))
            .size(11)
            .font(Font {
                weight: iced::font::Weight::Bold,
                ..Font::DEFAULT
            })
            .color(theme::secondary_text())
    };
    let form_panel = container(
        column![
            row![
                column![field_label("Nombre"), name_input].spacing(3),
                text("=")
                    .size(16)
                    .color(theme::secondary_muted())
                    .width(Length::Fixed(26.0)),
                column![field_label("Valor"), value_input].spacing(3),
            ]
            .spacing(2)
            .align_y(Alignment::End)
            .padding(pad(0, 22, 0, 0)),
            Space::new(Length::Fill, Length::Fixed(3.0)),
            row![
                text(error).size(11.5).color(theme::red()),
                horizontal_space(),
                save,
                cancel,
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        ]
        .spacing(3),
    )
    .padding(pad(10, 12, 10, 12))
    .width(Length::Fill)
    .style(theme::secondary_card);

    let selected = manager.selected.as_ref();
    let edit = selected
        .is_some_and(|target| matches!(target, ManagerTarget::UserVariable(_)))
        .then_some(Message::ManagerEdit);
    let delete = edit.clone().map(|_| Message::ManagerDelete);
    let insert = selected.is_some().then_some(Message::ManagerInsert);
    let actions = row![
        with_hint(
            app.show_hints_in_widgets(),
            manager_button(tr(lang, "Nueva"), Some(Message::ManagerNew), 72.0),
            tr(lang, "Crea una nueva variable de usuario"),
        ),
        with_hint(
            app.show_hints_in_widgets(),
            manager_button(tr(lang, "Editar"), edit, 72.0),
            tr(lang, "Edita la variable de usuario seleccionada"),
        ),
        with_hint(
            app.show_hints_in_widgets(),
            manager_button(tr(lang, "Eliminar"), delete, 74.0),
            tr(lang, "Elimina la variable de usuario seleccionada"),
        ),
        with_hint(
            app.show_hints_in_widgets(),
            manager_primary_button(tr(lang, "Insertar"), insert, 80.0),
            tr(lang, "Inserta el nombre seleccionado en la expresión"),
        ),
        with_hint(
            app.show_hints_in_widgets(),
            manager_button(tr(lang, "Cerrar"), Some(Message::ManagerClose), 72.0),
            tr(lang, "Cierra el gestor sin insertar nada"),
        ),
    ]
    .spacing(6);

    let header = row![
        text(tr(lang, "Variables de usuario"))
            .size(14)
            .font(Font {
                weight: iced::font::Weight::Bold,
                ..Font::DEFAULT
            })
            .color(theme::text_blue()),
        horizontal_space(),
        manager_help_button(lang, app.show_hints_in_widgets(), HelpTopic::Variables),
    ]
    .align_y(Alignment::Center);

    column![
        header,
        Space::new(Length::Fill, Length::Fixed(8.0)),
        list,
        Space::new(Length::Fill, Length::Fixed(8.0)),
        form_panel,
        Space::new(Length::Fill, Length::Fixed(8.0)),
        actions,
    ]
    .height(Length::Fill)
    .width(Length::Fill)
    .into()
}

fn menu_caption(lang: Language, label: &'static str, icon: MenuIcon) -> View<'static> {
    let caption = row![
        menu_icon(icon, theme::muted_gray()),
        text(tr(lang, label))
            .size(10)
            .font(Font {
                weight: iced::font::Weight::Bold,
                ..Font::DEFAULT
            })
            .color(theme::muted_gray()),
    ]
    .spacing(5)
    .align_y(Alignment::Center);
    container(caption)
        .padding(pad(4, 8, 3, 8))
        .width(Length::Fill)
        .into()
}

fn menu_separator_view() -> View<'static> {
    container(container(Space::new(Length::Fill, Length::Fixed(1.0))).style(theme::menu_separator))
        .padding(pad(4, 8, 4, 8))
        .width(Length::Fill)
        .into()
}

fn menu_checkbox_view(checked: bool, focused: bool) -> View<'static> {
    container(if checked {
        menu_icon(MenuIcon::Check, Color::from_rgb8(28, 39, 47))
    } else {
        Space::new(Length::Fill, Length::Fill).into()
    })
    .width(Length::Fixed(16.0))
    .height(Length::Fixed(16.0))
    .align_x(Alignment::Center)
    .align_y(Alignment::Center)
    .style(theme::menu_checkbox(checked, focused))
    .into()
}

/// Fila de acción de un menú. El mismo `focused` pinta el resaltado que llega
/// desde las flechas o desde `mouse_area::on_enter`, de modo que ratón y
/// teclado siempre señalan la misma acción.
fn menu_row(
    app: &App,
    index: usize,
    icon: MenuIcon,
    label: impl Into<String>,
    shortcut: Option<String>,
    message: Message,
    checked: Option<bool>,
) -> View<'static> {
    let label = label.into();
    let focused = app.menu_keyboard_item == Some(index);
    let label_color = if focused {
        Color::WHITE
    } else {
        theme::menu_text()
    };
    let shortcut_color = if focused {
        theme::focused_soft_text()
    } else {
        theme::secondary_muted()
    };
    let icon_color = if focused {
        theme::menu_icon_focused()
    } else {
        theme::menu_icon()
    };
    let mut content: Vec<View<'static>> = vec![
        menu_icon(icon, icon_color),
        text(label).size(12).color(label_color).into(),
        horizontal_space().into(),
    ];
    if let Some(shortcut) = shortcut {
        content.push(text(shortcut).size(10).color(shortcut_color).into());
    }
    if let Some(checked) = checked {
        content.push(menu_checkbox_view(checked, focused));
    }
    let body = container(row(content).spacing(5).align_y(Alignment::Center))
        .padding(pad(0, 8, 0, 6))
        .width(Length::Fill)
        .height(Length::Fill)
        .align_y(Alignment::Center);
    let item = button(body)
        .on_press(message)
        .width(Length::Fill)
        .height(Length::Fixed(28.0))
        .padding(0)
        .style(theme::menu_item_button(focused));
    // Dentro de un desplegable no se abre un globo de ayuda: taparía las
    // acciones vecinas. La etiqueta, el atajo visible y la agrupación bastan.
    mouse_area(item).on_enter(Message::MenuHover(index)).into()
}

fn menu_disabled_row(
    _app: &App,
    icon: MenuIcon,
    label: impl Into<String>,
    note: impl Into<String>,
) -> View<'static> {
    let label = label.into();
    let note = note.into();
    let muted_icon = theme::muted_icon();
    let content = row![
        menu_icon(icon, muted_icon),
        text(label).size(12).color(theme::muted_gray()),
        horizontal_space(),
        text(note).size(10).color(theme::muted_gray()),
    ]
    .spacing(5)
    .align_y(Alignment::Center);
    let body = container(content)
        .padding(pad(0, 8, 0, 6))
        .width(Length::Fill)
        .height(Length::Fixed(28.0))
        .align_y(Alignment::Center);
    body.into()
}

/// Fondo que cierra el menú al pulsar fuera del panel. El panel se coloca
/// encima dentro del mismo `stack`, de modo que sus botones reciben primero
/// la pulsación.
fn menu_overlay(panel: View<'static>, left: f32, top: f32) -> View<'static> {
    let dismiss: View<'static> = mouse_area(
        container(Space::new(Length::Fill, Length::Fill))
            .width(Length::Fill)
            .height(Length::Fill),
    )
    .on_press(Message::MenuCancel)
    .into();
    let positioned: View<'static> = container(panel)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(Padding {
            top,
            right: 0.0,
            bottom: 0.0,
            left,
        })
        .align_x(Alignment::Start)
        .align_y(Alignment::Start)
        .into();
    stack(vec![dismiss, positioned])
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn menu_base_button(
    app: &App,
    index: usize,
    label: &'static str,
    base: OutputBase,
) -> View<'static> {
    let focused = app.menu_keyboard_item == Some(index);
    let item = button(container(text(label).size(10)).center(Length::Fill))
        .on_press(MenuAction::SetBase(base).message())
        .width(Length::Fixed(36.0))
        .height(Length::Fixed(26.0))
        .padding(0)
        .style(theme::menu_choice_button(app.base() == base, focused));
    mouse_area(item).on_enter(Message::MenuHover(index)).into()
}

fn menu_angle_button(
    app: &App,
    index: usize,
    label: &'static str,
    angle: AngleUnit,
) -> View<'static> {
    let focused = app.menu_keyboard_item == Some(index);
    let item = button(container(text(label).size(10)).center(Length::Fill))
        .on_press(MenuAction::SetAngle(angle).message())
        .width(Length::Fixed(49.0))
        .height(Length::Fixed(26.0))
        .padding(0)
        .style(theme::menu_choice_button(app.angle() == angle, focused));
    mouse_area(item).on_enter(Message::MenuHover(index)).into()
}

fn file_menu_overlay(app: &App) -> View<'static> {
    let lang = app.language;
    let panel = container(column![menu_row(
        app,
        0,
        MenuIcon::Exit,
        tr(lang, "Salir"),
        None,
        MenuAction::ExitApplication.message(),
        None
    )])
    .padding(pad(5, 5, 5, 5))
    .width(Length::Fixed(MENU_PANEL_WIDTHS[0]))
    .style(theme::menu_panel);
    menu_overlay(panel.into(), menu_panel_left(0), MENU_PANEL_TOP)
}

fn tools_menu_overlay(app: &App) -> View<'static> {
    let lang = app.language;
    let panel = container(column![
        menu_row(
            app,
            0,
            MenuIcon::Convert,
            tr(lang, "Conversor de unidades"),
            Some("F8".to_owned()),
            MenuAction::OpenUnitsConverter.message(),
            None
        ),
        menu_row(
            app,
            1,
            MenuIcon::List,
            tr(lang, "Columna de números"),
            None,
            MenuAction::OpenColumnOfNumbers.message(),
            None
        ),
        menu_separator_view(),
        menu_disabled_row(
            app,
            MenuIcon::CurrencyOff,
            tr(lang, "Conversor de divisas"),
            tr(lang, "No disponible")
        ),
    ])
    .padding(pad(5, 5, 5, 5))
    .width(Length::Fixed(MENU_PANEL_WIDTHS[2]))
    .style(theme::menu_panel);
    menu_overlay(panel.into(), menu_panel_left(2), MENU_PANEL_TOP)
}

fn units_overlay(app: &App) -> View<'_> {
    let lang = app.language;
    let Some(state) = app.units.as_ref() else {
        return Space::new(0, 0).into();
    };
    let categories_list = categories();
    let current_category = &categories_list[state.category];
    let lines = app.units_lines().unwrap_or(ConversionLines {
        top: "...".to_owned(),
        bottom: "...".to_owned(),
    });

    let mut category_rows: Vec<View<'_>> = Vec::new();
    for (index, category) in categories_list.iter().enumerate() {
        let selected = state.category == index;
        category_rows.push(
            button(
                container(
                    text(category_name(lang, category.name))
                        .size(12)
                        .color(if selected {
                            Color::WHITE
                        } else {
                            theme::secondary_text()
                        }),
                )
                .padding(pad(0, 8, 0, 8))
                .align_x(Alignment::Start)
                .width(Length::Fill),
            )
            .on_press(Message::UnitsCategory(index))
            .width(Length::Fill)
            .height(Length::Fixed(24.0))
            .padding(0)
            .style(theme::secondary_row(selected))
            .into(),
        );
    }
    let category_panel = container(
        column![
            secondary_caption(tr(lang, "Categoría")),
            Space::new(Length::Fill, Length::Fixed(5.0)),
            scrollable(column(category_rows).spacing(1))
                .height(Length::Fill)
                .style(theme::secondary_scrollable),
        ]
        .height(Length::Fill),
    )
    .height(Length::Fill)
    .width(Length::Fixed(126.0))
    .padding(pad(6, 5, 6, 5))
    .style(theme::secondary_panel);

    let amount_input = text_input("1", &state.amount)
        .on_input(Message::UnitsAmount)
        .width(Length::Fixed(168.0))
        .padding(pad(5, 7, 5, 7))
        .size(12)
        .style(theme::form_input);
    let amount_row = row![
        secondary_caption(tr(lang, "Cantidad")),
        horizontal_space(),
        amount_input,
    ]
    .align_y(Alignment::Center);

    let results_panel = container(
        column![
            text(lines.top)
                .size(11.5)
                .font(Font {
                    weight: iced::font::Weight::Bold,
                    ..Font::DEFAULT
                })
                .color(theme::text_blue())
                .wrapping(Wrapping::None),
            text(lines.bottom)
                .size(11.5)
                .font(Font {
                    weight: iced::font::Weight::Bold,
                    ..Font::DEFAULT
                })
                .color(theme::text_blue())
                .wrapping(Wrapping::None),
        ]
        .spacing(4),
    )
    .height(Length::Fixed(58.0))
    .width(Length::Fill)
    .padding(pad(8, 10, 8, 10))
    .style(theme::secondary_display);

    let units = current_category.units();
    let mut left_rows: Vec<View<'_>> = Vec::new();
    let mut right_rows: Vec<View<'_>> = Vec::new();
    for (index, unit) in units.iter().enumerate() {
        let left_selected = state.left == index;
        left_rows.push(
            button(
                container(
                    text(unit_label(lang, current_category.name, unit.label))
                        .size(12)
                        .color(if left_selected {
                            Color::WHITE
                        } else {
                            theme::unit_left()
                        }),
                )
                .padding(pad(0, 8, 0, 8))
                .align_x(Alignment::Start)
                .width(Length::Fill),
            )
            .on_press(Message::UnitsSelectLeft(index))
            .width(Length::Fill)
            .height(Length::Fixed(24.0))
            .padding(0)
            .style(theme::unit_choice_row(left_selected, true))
            .into(),
        );
        let right_selected = state.right == index;
        right_rows.push(
            button(
                container(
                    text(unit_label(lang, current_category.name, unit.label))
                        .size(12)
                        .color(if right_selected {
                            Color::WHITE
                        } else {
                            theme::unit_right()
                        }),
                )
                .padding(pad(0, 8, 0, 8))
                .align_x(Alignment::Start)
                .width(Length::Fill),
            )
            .on_press(Message::UnitsSelectRight(index))
            .width(Length::Fill)
            .height(Length::Fixed(24.0))
            .padding(0)
            .style(theme::unit_choice_row(right_selected, false))
            .into(),
        );
    }
    let left_list = container(
        column![
            secondary_caption(tr(lang, "Origen")),
            Space::new(Length::Fill, Length::Fixed(5.0)),
            scrollable(column(left_rows).spacing(1))
                .height(Length::Fill)
                .style(theme::secondary_scrollable),
        ]
        .height(Length::Fill),
    )
    .height(Length::Fill)
    .width(Length::Fill)
    .padding(pad(6, 5, 6, 5))
    .style(theme::secondary_panel);
    let right_list = container(
        column![
            secondary_caption(tr(lang, "Destino")),
            Space::new(Length::Fill, Length::Fixed(5.0)),
            scrollable(column(right_rows).spacing(1))
                .height(Length::Fill)
                .style(theme::secondary_scrollable),
        ]
        .height(Length::Fill),
    )
    .height(Length::Fill)
    .width(Length::Fill)
    .padding(pad(6, 5, 6, 5))
    .style(theme::secondary_panel);
    let right_column = column![
        amount_row,
        Space::new(Length::Fill, Length::Fixed(8.0)),
        results_panel,
        Space::new(Length::Fill, Length::Fixed(8.0)),
        row![
            left_list,
            Space::new(Length::Fixed(10.0), Length::Fixed(20.0)),
            right_list
        ],
    ]
    .width(Length::Fill)
    .height(Length::Fill);

    let body = row![
        category_panel,
        Space::new(Length::Fixed(10.0), Length::Fixed(20.0)),
        right_column,
    ]
    .height(Length::Fill);
    let footer = row![
        text(tr(lang, "F8 abre y cierra esta ventana"))
            .size(10.5)
            .color(theme::secondary_muted()),
        horizontal_space(),
        with_hint(
            app.show_hints_in_widgets(),
            manager_button(
                tr(lang, "Ayuda"),
                Some(Message::OpenHelp(HelpTopic::Units)),
                68.0
            ),
            tr(lang, "Abre la ayuda del conversor de unidades"),
        ),
        with_hint(
            app.show_hints_in_widgets(),
            manager_button(tr(lang, "Cerrar"), Some(Message::UnitsClose), 86.0),
            tr(lang, "Cierra el conversor y vuelve a la calculadora"),
        ),
    ]
    .spacing(6)
    .align_y(Alignment::Center);
    column![body, Space::new(Length::Fill, Length::Fixed(10.0)), footer,]
        .height(Length::Fill)
        .width(Length::Fill)
        .into()
}

fn options_menu_overlay(app: &App) -> View<'static> {
    let lang = app.language;
    let panel = container(column![
        menu_row(
            app,
            0,
            MenuIcon::Gear,
            tr(lang, "Configuración…"),
            None,
            MenuAction::OpenSettings.message(),
            None
        ),
        menu_separator_view(),
        menu_row(
            app,
            1,
            MenuIcon::Pin,
            tr(lang, "Siempre encima"),
            Some("Ctrl+T".to_owned()),
            MenuAction::ToggleAlwaysOnTop.message(),
            Some(app.always_on_top)
        ),
    ])
    .padding(pad(5, 5, 5, 5))
    .width(Length::Fixed(MENU_PANEL_WIDTHS[3]))
    .style(theme::menu_panel);
    menu_overlay(panel.into(), menu_panel_left(3), MENU_PANEL_TOP)
}

fn help_menu_overlay(app: &App) -> View<'static> {
    let lang = app.language;
    let panel = container(column![
        menu_row(
            app,
            0,
            MenuIcon::Keyboard,
            tr(lang, "Índice de atajos"),
            Some("F1".to_owned()),
            MenuAction::ToggleHelp.message(),
            None
        ),
        menu_row(
            app,
            1,
            MenuIcon::Info,
            tr(lang, "Acerca de rHEXelon"),
            None,
            MenuAction::OpenAbout.message(),
            None
        ),
    ])
    .padding(pad(5, 5, 5, 5))
    .width(Length::Fixed(MENU_PANEL_WIDTHS[4]))
    .style(theme::menu_panel);
    menu_overlay(panel.into(), menu_panel_left(4), MENU_PANEL_TOP)
}

fn edit_menu_overlay(app: &App) -> View<'static> {
    let lang = app.language;
    let left = column![
        menu_caption(lang, "Edición", MenuIcon::Sliders),
        menu_row(
            app,
            0,
            MenuIcon::Undo,
            tr(lang, "Deshacer"),
            Some("Ctrl+Z".to_owned()),
            MenuAction::Undo.message(),
            None
        ),
        menu_row(
            app,
            1,
            MenuIcon::Redo,
            tr(lang, "Rehacer"),
            Some("Ctrl+Y".to_owned()),
            MenuAction::Redo.message(),
            None
        ),
        menu_separator_view(),
        menu_row(
            app,
            2,
            MenuIcon::Search,
            tr(lang, "Prompter"),
            Some(tr(lang, "Espacio").to_owned()),
            MenuAction::OpenPrompter.message(),
            None
        ),
        menu_row(
            app,
            3,
            MenuIcon::Carry,
            tr(lang, "Llevar resultado"),
            Some("Ctrl+Enter".to_owned()),
            MenuAction::CarryResult.message(),
            None
        ),
        menu_row(
            app,
            4,
            MenuIcon::HistoryPlus,
            tr(lang, "Añadir al historial"),
            Some("Ctrl+Insert".to_owned()),
            MenuAction::AddHistory.message(),
            None
        ),
        menu_row(
            app,
            5,
            MenuIcon::History,
            tr(lang, "Tomar del historial"),
            Some("Ctrl+H".to_owned()),
            MenuAction::OpenHistory.message(),
            None
        ),
        menu_row(
            app,
            6,
            MenuIcon::Wand,
            tr(lang, "Mejorar expresión"),
            Some("Ctrl+I".to_owned()),
            MenuAction::ImproveExpression.message(),
            None
        ),
        menu_row(
            app,
            7,
            MenuIcon::Eraser,
            tr(lang, "Borrar expresión"),
            Some("Ctrl+Del".to_owned()),
            MenuAction::Clear.message(),
            None
        ),
    ]
    .width(Length::Fixed(232.0));

    let divider: View<'static> = container(Space::new(Length::Fixed(1.0), Length::Fill))
        .width(Length::Fixed(1.0))
        .height(Length::Fixed(252.0))
        .style(theme::menu_separator)
        .into();

    let base_choices: Vec<View<'static>> = vec![
        menu_base_button(app, 10, "bin", OutputBase::Binary),
        menu_base_button(app, 11, "oct", OutputBase::Octal),
        menu_base_button(app, 12, "dec", OutputBase::Decimal),
        menu_base_button(app, 13, "hex", OutputBase::Hexadecimal),
    ];
    let angle_choices: Vec<View<'static>> = vec![
        menu_angle_button(app, 14, "deg", AngleUnit::Degrees),
        menu_angle_button(app, 15, "rad", AngleUnit::Radians),
        menu_angle_button(app, 16, "grad", AngleUnit::Gradians),
    ];
    let right = column![
        menu_caption(lang, "Funciones y variables", MenuIcon::Function),
        menu_row(
            app,
            8,
            MenuIcon::Function,
            tr(lang, "Funciones"),
            Some("F2".to_owned()),
            MenuAction::OpenFunctionsManager.message(),
            None
        ),
        menu_row(
            app,
            9,
            MenuIcon::Variable,
            tr(lang, "Variables"),
            Some("F3".to_owned()),
            MenuAction::OpenVariablesManager.message(),
            None
        ),
        menu_separator_view(),
        menu_caption(lang, "Sistema numérico", MenuIcon::Hash),
        container(row(base_choices).spacing(3))
            .padding(pad(0, 8, 0, 8))
            .width(Length::Fill)
            .align_x(Alignment::Center),
        menu_caption(lang, "Medida angular", MenuIcon::Angle),
        container(row(angle_choices).spacing(3))
            .padding(pad(0, 8, 0, 8))
            .width(Length::Fill)
            .align_x(Alignment::Center),
    ]
    .width(Length::Fixed(172.0));

    let body = row![
        left,
        Space::new(Length::Fixed(8.0), Length::Shrink),
        divider,
        Space::new(Length::Fixed(8.0), Length::Shrink),
        right,
    ]
    .align_y(Alignment::Start);
    let panel = container(body)
        .padding(pad(5, 5, 5, 5))
        .width(Length::Fixed(MENU_PANEL_WIDTHS[1]))
        .style(theme::menu_panel);
    menu_overlay(panel.into(), menu_panel_left(1), MENU_PANEL_TOP)
}

fn settings_tab_button(
    label: impl Into<String>,
    width: f32,
    active: bool,
    message: Option<Message>,
) -> View<'static> {
    let enabled = message.is_some();
    let mut tab = button(container(text(label.into()).size(11)).center(Length::Fill))
        .width(Length::Fixed(width))
        .height(Length::Fixed(28.0))
        .padding(0)
        .style(theme::secondary_tab(active, enabled));
    if let Some(message) = message {
        tab = tab.on_press(message);
    }
    tab.into()
}

fn settings_tabs(active: SettingsTab, show_hints: bool, lang: Language) -> View<'static> {
    row![
        with_hint(
            show_hints,
            settings_tab_button(
                tr(lang, "General"),
                64.0,
                active == SettingsTab::General,
                Some(Message::SettingsTab(SettingsTab::General)),
            ),
            tr(lang, "Opciones generales y preferencias de la aplicación"),
        ),
        with_hint(
            show_hints,
            settings_tab_button(
                tr(lang, "Idioma"),
                74.0,
                active == SettingsTab::Language,
                Some(Message::SettingsTab(SettingsTab::Language)),
            ),
            tr(lang, "Elige el idioma de la interfaz"),
        ),
        with_hint(
            show_hints,
            settings_tab_button(tr(lang, "Publicación"), 94.0, false, None),
            tr(
                lang,
                "La publicación en línea de funciones queda fuera del alcance"
            ),
        ),
        with_hint(
            show_hints,
            settings_tab_button(
                tr(lang, "Teclado"),
                76.0,
                active == SettingsTab::Keyboard,
                Some(Message::SettingsTab(SettingsTab::Keyboard)),
            ),
            tr(lang, "Configura los cinco conjuntos de la botonera"),
        ),
        with_hint(
            show_hints,
            settings_tab_button(tr(lang, "Conexión"), 86.0, false, None),
            tr(
                lang,
                "La conexión y el proxy en línea quedan fuera del alcance"
            ),
        ),
    ]
    .spacing(5)
    .into()
}

fn settings_footer(show_hints: bool, lang: Language) -> View<'static> {
    row![
        with_hint(
            show_hints,
            manager_button(
                tr(lang, "Ayuda"),
                Some(Message::OpenHelp(HelpTopic::Settings)),
                68.0,
            ),
            tr(lang, "Abre la ayuda de la configuración"),
        ),
        horizontal_space(),
        with_hint(
            show_hints,
            manager_primary_button(tr(lang, "Aceptar"), Some(Message::SettingsOk), 78.0),
            tr(lang, "Aplica los cambios, guarda y cierra la configuración"),
        ),
        with_hint(
            show_hints,
            manager_button(tr(lang, "Guardar"), Some(Message::SettingsSave), 78.0),
            tr(lang, "Aplica y guarda los cambios sin cerrar"),
        ),
        with_hint(
            show_hints,
            manager_button(tr(lang, "Cancelar"), Some(Message::SettingsCancel), 82.0),
            tr(lang, "Descarta los cambios pendientes y cierra"),
        ),
    ]
    .spacing(6)
    .align_y(Alignment::Center)
    .into()
}

fn settings_keyboard_panel(
    state: &SettingsState,
    show_hints: bool,
    lang: Language,
) -> View<'static> {
    let dragging = state.dragging_item.is_some();
    // Cursor de agarre sobre lo que se puede arrastrar (en Windows, winit lo
    // dibuja como la flecha de movimiento de cuatro puntas). El puntero
    // normal ya no acompaña al arrastre.
    let grab_cursor = if dragging {
        mouse::Interaction::Grabbing
    } else {
        mouse::Interaction::Grab
    };
    let mut inventory_rows: Vec<View<'static>> = Vec::new();
    for &slot in ALL_KEY_SLOTS {
        let selected = state.selected_item == Some(slot);
        inventory_rows.push(
            mouse_area(
                container(text(slot.inventory_label()).size(11))
                    .padding(pad(0, 6, 0, 6))
                    .align_x(Alignment::Start)
                    .align_y(Alignment::Center)
                    .width(Length::Fill)
                    .height(Length::Fixed(22.0))
                    .style(theme::keyboard_inventory_row(selected)),
            )
            .on_press(Message::KeyboardDragStart(slot))
            .on_release(Message::KeyboardDragCancel)
            .interaction(grab_cursor)
            .into(),
        );
    }
    let inventory = container(
        column![
            secondary_caption(tr(lang, "Elementos disponibles")),
            Space::new(Length::Fill, Length::Fixed(5.0)),
            scrollable(column(inventory_rows).spacing(1))
                .height(Length::Fill)
                .style(theme::secondary_scrollable),
        ]
        .height(Length::Fill)
        .padding(pad(6, 5, 6, 5)),
    )
    .height(Length::Fill)
    .width(Length::Fixed(190.0))
    .style(theme::secondary_panel);

    let current_set = state.keyboard_set.min(4);
    let mut set_buttons: Vec<View<'static>> = Vec::new();
    for index in 0..5 {
        set_buttons.push(
            button(container(text((index + 1).to_string()).size(11)).center(Length::Fill))
                .on_press(Message::KeyboardConfigureSet(index))
                .width(Length::Fixed(30.0))
                .height(Length::Fixed(26.0))
                .padding(0)
                .style(theme::secondary_tab(current_set == index, true))
                .into(),
        );
    }
    let set_selector = row![
        container(secondary_caption(tr(lang, "Conjunto:"))).width(Length::Fixed(70.0)),
        row(set_buttons).spacing(5),
    ]
    .align_y(Alignment::Center);

    let mut preview_rows: Vec<View<'static>> = Vec::new();
    for row_index in 0..5 {
        let mut buttons: Vec<View<'static>> = Vec::new();
        if row_index == 0 {
            buttons.push(
                button(container(text("C").size(11)).center(Length::Fill))
                    .width(Length::Fixed(43.0))
                    .height(Length::Fixed(25.0))
                    .padding(0)
                    .style(theme::keypad_button_red)
                    .into(),
            );
        }
        let start = if row_index == 0 {
            0
        } else {
            4 + (row_index - 1) * 5
        };
        let count = if row_index == 0 { 4 } else { 5 };
        for offset in 0..count {
            let slot_index = start + offset;
            let slot = state.keyboards[current_set]
                .slots
                .get(slot_index)
                .copied()
                .flatten();
            let label = slot.map_or("", KeySlot::label);
            let selected = state.selected_slot == Some(slot_index);
            let mut tile = mouse_area(
                container(text(label).size(10))
                    .center(Length::Fill)
                    .width(Length::Fixed(43.0))
                    .height(Length::Fixed(25.0))
                    .style(theme::keyboard_slot_tile(selected, dragging)),
            )
            .on_press(Message::KeyboardClickSlot(slot_index))
            .on_release(Message::KeyboardDropSlot(slot_index));
            if dragging {
                tile = tile.interaction(mouse::Interaction::Grabbing);
            } else if slot.is_some() {
                // Solo las teclas asignadas se pueden arrastrar para
                // intercambiarlas; una posición vacía sigue con el puntero
                // normal salvo que haya un elemento elegido para soltar.
                tile = tile.interaction(mouse::Interaction::Grab);
            }
            buttons.push(tile.into());
        }
        preview_rows.push(row(buttons).spacing(3).into());
    }

    let instruction = match (state.selected_item, state.dragging_item.is_some()) {
        (Some(item), true) => tf(
            lang,
            "Suelta sobre una posición para asignar {}.",
            &[item.inventory_label()],
        ),
        (Some(item), false) => tf(
            lang,
            "Pulsa una posición para asignar {}.",
            &[item.inventory_label()],
        ),
        (None, true) => tr(
            lang,
            "Suelta sobre otra posición para intercambiar la tecla.",
        )
        .to_owned(),
        (None, false) => tr(
            lang,
            "Arrastra un elemento a una posición, intercambia teclas arrastrando o elige y pulsa.",
        )
        .to_owned(),
    };
    let actions = row![
        manager_button(
            tr(lang, "Vaciar posición"),
            state.selected_slot.map(|_| Message::KeyboardClearSlot),
            104.0,
        ),
        manager_button(
            tr(lang, "Restablecer todos"),
            Some(Message::KeyboardResetAll),
            120.0,
        ),
    ]
    .spacing(6);
    let preview_column = column![
        set_selector,
        Space::new(Length::Fill, Length::Fixed(7.0)),
        column(preview_rows).spacing(3),
        Space::new(Length::Fill, Length::Fixed(7.0)),
        text(instruction)
            .size(10.5)
            .color(theme::secondary_text())
            .wrapping(Wrapping::WordOrGlyph),
        Space::new(Length::Fill, Length::Fixed(7.0)),
        actions,
    ]
    .width(Length::Fill);
    let preview = container(preview_column)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(pad(9, 9, 9, 9))
        .style(theme::secondary_card);
    let content = row![
        inventory,
        Space::new(Length::Fixed(10.0), Length::Fixed(20.0)),
        preview,
    ]
    .height(Length::Fixed(308.0));

    let status = if state.saved {
        tr(lang, "Cambios guardados.")
    } else {
        tr(lang, "Hay cambios pendientes.")
    };
    let status_color = if state.saved {
        theme::success_text()
    } else {
        theme::secondary_muted()
    };
    let footer = settings_footer(show_hints, lang);
    let panel: View<'static> = column![
        settings_tabs(SettingsTab::Keyboard, show_hints, lang),
        Space::new(Length::Fill, Length::Fixed(10.0)),
        content,
        Space::new(Length::Fill, Length::Fill),
        Space::new(Length::Fill, Length::Fixed(6.0)),
        text(status).size(11).color(status_color),
        Space::new(Length::Fill, Length::Fixed(6.0)),
        footer,
    ]
    .height(Length::Fill)
    .width(Length::Fill)
    .into();

    // La tecla flotante vive en una capa superior del mismo panel para que
    // siga al puntero por encima de las tarjetas, sin quitar el arrastre a los
    // `mouse_area` de inventario y posiciones. `on_move` da coordenadas
    // relativas al panel, las mismas que usa la capa fantasma.
    //
    // La pila existe siempre, aunque no haya ficha flotante: si la capa
    // fantasma apareciera solo al pulsar, iced vería cambiar el tipo del
    // contenido exterior y recrearía el estado de sus hijos, incluido el
    // desplazamiento de la lista del inventario (que saltaba al principio).
    let mut layers: Vec<View<'static>> = vec![panel];
    if let Some(ghost) = keyboard_drag_ghost(state) {
        layers.push(ghost);
    }
    let layered: View<'static> = stack(layers)
        .width(Length::Fill)
        .height(Length::Fill)
        .into();
    let mut area = mouse_area(layered)
        .on_move(Message::KeyboardDragMove)
        .on_release(Message::KeyboardDragCancel)
        .on_exit(Message::KeyboardDragCancel);
    if state.dragging_item.is_some() {
        // El arrastre de teclado no usa el puntero normal: muestra el cursor
        // de agarre de iced mientras dura.
        area = area.interaction(mouse::Interaction::Grabbing);
    }
    area.into()
}

/// Margen interior horizontal del cuerpo de las ventanas secundarias.
const SECONDARY_BODY_PADDING_X: u16 = 14;
/// Margen interior vertical del cuerpo de las ventanas secundarias.
const SECONDARY_BODY_PADDING_Y: u16 = 12;

/// Tecla flotante que sigue al puntero durante un arrastre de la pestaña Teclado.
///
/// Devuelve `None` si no hay arrastre activo o aún no se conoce la posición
/// local del puntero dentro del panel.
fn keyboard_drag_ghost(state: &SettingsState) -> Option<View<'static>> {
    let item = state.dragging_item?;
    let pointer = state.drag_pointer?;
    let label = if state.dragging_from_slot.is_some() {
        item.label()
    } else {
        item.inventory_label()
    };
    let body: View<'static> = container(
        text(label)
            .size(11)
            .font(Font {
                weight: iced::font::Weight::Bold,
                ..Font::DEFAULT
            })
            .color(Color::WHITE)
            .wrapping(Wrapping::None),
    )
    .padding(pad(4, 10, 4, 10))
    .style(theme::keyboard_drag_ghost)
    .into();

    // El panel ocupa el cuerpo interior de la ventana (sin barra de título ni
    // márgenes). Se reserva un tamaño aproximado de la ficha para que, cerca
    // de los bordes derecho o inferior, la tecla flotante se desplace hacia
    // dentro en vez de quedar recortada.
    let panel_width = SETTINGS_WINDOW_WIDTH - 2.0 * f32::from(SECONDARY_BODY_PADDING_X);
    let panel_height =
        SETTINGS_WINDOW_HEIGHT - TITLE_BAR_HEIGHT - 2.0 * f32::from(SECONDARY_BODY_PADDING_Y);
    let label_chars = u16::try_from(label.chars().count()).unwrap_or(u16::MAX);
    let ghost_width = (20.0 + f32::from(label_chars) * 7.0).min(150.0);
    let ghost_height = 27.0;
    let max_left = (panel_width - ghost_width - 2.0).max(2.0);
    let max_top = (panel_height - ghost_height - 2.0).max(2.0);
    let left = (pointer.x + 12.0).clamp(2.0, max_left);
    let top = (pointer.y + 12.0).clamp(2.0, max_top);

    let layer: View<'static> = container(body)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(Padding {
            top,
            right: 0.0,
            bottom: 0.0,
            left,
        })
        .align_x(Alignment::Start)
        .align_y(Alignment::Start)
        .into();
    Some(layer)
}

fn settings_language_panel(
    state: &SettingsState,
    display_language: Language,
    show_hints: bool,
) -> View<'static> {
    let status = if state.saved {
        tr(display_language, "Configuración guardada.")
    } else {
        tr(display_language, "Hay cambios pendientes.")
    };
    let status_color = if state.saved {
        theme::success_text()
    } else {
        theme::secondary_muted()
    };
    let mut language_buttons: Vec<View<'static>> = Vec::new();
    for candidate in Language::ALL {
        let selected = state.language == candidate;
        let glyph: View<'static> = if selected {
            menu_icon(MenuIcon::Check, Color::from_rgb8(28, 39, 47))
        } else {
            Space::new(Length::Fill, Length::Fill).into()
        };
        let indicator = container(glyph)
            .width(Length::Fixed(16.0))
            .height(Length::Fixed(16.0))
            .align_x(Alignment::Center)
            .align_y(Alignment::Center)
            .style(theme::secondary_checkbox(selected));
        let body = row![
            indicator,
            Space::new(Length::Fixed(9.0), Length::Fill),
            column![
                text(candidate.native_name())
                    .size(13)
                    .font(Font {
                        weight: iced::font::Weight::Bold,
                        ..Font::DEFAULT
                    })
                    .color(theme::secondary_text()),
                text(candidate.code().to_uppercase())
                    .size(10)
                    .color(theme::secondary_muted()),
            ]
            .spacing(2),
        ]
        .align_y(Alignment::Center);
        let item: View<'static> = button(
            container(body)
                .padding(pad(9, 12, 9, 12))
                .align_x(Alignment::Start)
                .width(Length::Fill),
        )
        .on_press(Message::SettingsSelectLanguage(candidate))
        .width(Length::Fixed(240.0))
        .height(Length::Fixed(58.0))
        .padding(0)
        .style(theme::secondary_choice_card(selected))
        .into();
        language_buttons.push(with_hint(
            show_hints,
            item,
            tf(
                display_language,
                "Usar {} como idioma de la interfaz",
                &[candidate.native_name()],
            ),
        ));
    }
    let header_card = container(
        column![
            text(tr(display_language, "Idioma de la interfaz"))
                .size(15)
                .font(Font {
                    weight: iced::font::Weight::Bold,
                    ..Font::DEFAULT
                })
                .color(theme::text_blue()),
            Space::new(Length::Fill, Length::Fixed(4.0)),
            text(tr(
                display_language,
                "Elige el idioma de la interfaz. El cambio se aplica al pulsar Guardar o Aceptar.",
            ))
            .size(12)
            .color(theme::secondary_text())
            .wrapping(Wrapping::WordOrGlyph),
        ]
        .width(Length::Fill),
    )
    .padding(pad(12, 12, 12, 12))
    .width(Length::Fill)
    .style(theme::secondary_card);
    let notes_card = container(
        column![
            text(tr(
                display_language,
                "El texto está integrado en la aplicación y no necesita archivos externos.",
            ))
            .size(11.5)
            .color(theme::secondary_text())
            .wrapping(Wrapping::WordOrGlyph),
            Space::new(Length::Fill, Length::Fixed(5.0)),
            text(tr(
                display_language,
                "Los archivos de datos no cambian al cambiar de idioma.",
            ))
            .size(11.5)
            .color(theme::secondary_text()),
        ]
        .width(Length::Fill),
    )
    .padding(pad(10, 12, 10, 12))
    .width(Length::Fill)
    .style(theme::secondary_card);

    column![
        settings_tabs(SettingsTab::Language, show_hints, display_language),
        Space::new(Length::Fill, Length::Fixed(12.0)),
        header_card,
        Space::new(Length::Fill, Length::Fixed(12.0)),
        secondary_caption(tr(display_language, "Idiomas disponibles en esta versión:")),
        Space::new(Length::Fill, Length::Fixed(7.0)),
        row(language_buttons).spacing(12),
        Space::new(Length::Fill, Length::Fixed(12.0)),
        notes_card,
        Space::new(Length::Fill, Length::Fill),
        text(status).size(11).color(status_color),
        Space::new(Length::Fill, Length::Fixed(6.0)),
        settings_footer(show_hints, display_language),
    ]
    .height(Length::Fill)
    .width(Length::Fill)
    .into()
}

fn separator_description(lang: Language, separator: char) -> String {
    if separator == ' ' {
        tr(lang, "espacio").to_owned()
    } else {
        format!("«{separator}»")
    }
}

fn separator_preview(lang: Language, separator: char) -> View<'static> {
    let sample = format!("1{separator}234{separator}567");
    let preview = container(
        text(sample)
            .size(13)
            .color(theme::text_blue())
            .align_x(Alignment::End),
    )
    .width(Length::Fixed(150.0))
    .height(Length::Fixed(30.0))
    .padding(pad(3, 9, 3, 9))
    .align_y(Alignment::Center)
    .style(theme::secondary_display);
    row![
        text(tr(lang, "Ejemplo:"))
            .size(11.5)
            .color(theme::secondary_text()),
        horizontal_space(),
        preview,
    ]
    .align_y(Alignment::Center)
    .into()
}

fn separator_selector(lang: Language, selected: char) -> View<'static> {
    let mut buttons: Vec<View<'static>> = Vec::new();
    for separator in GROUP_SEPARATORS {
        let label = if separator == ' ' {
            tr(lang, "esp").to_owned()
        } else {
            separator.to_string()
        };
        buttons.push(
            button(container(text(label).size(12)).center(Length::Fill))
                .on_press(Message::SettingsSelectGroupSeparator(separator))
                .width(Length::Fixed(28.0))
                .height(Length::Fixed(27.0))
                .padding(0)
                .style(theme::secondary_tab(separator == selected, true))
                .into(),
        );
    }
    row(buttons).spacing(4).into()
}

fn settings_checkbox(label: &'static str, checked: bool, toggle: RememberToggle) -> View<'static> {
    settings_message_checkbox(label, checked, Message::SettingsToggleRemember(toggle))
}

fn settings_message_checkbox(
    label: &'static str,
    checked: bool,
    message: Message,
) -> View<'static> {
    secondary_checkbox(label, checked, message, Length::Fill)
}

fn settings_overlay(app: &App) -> View<'_> {
    let Some(state) = app.settings.as_ref() else {
        return Space::new(0, 0).into();
    };
    let settings = state.draft;
    settings_panel(state, settings, app.show_hints_in_widgets(), app.language)
}

fn settings_panel(
    state: &SettingsState,
    settings: RememberOptions,
    show_hints: bool,
    lang: Language,
) -> View<'static> {
    if state.tab == SettingsTab::Keyboard {
        return settings_keyboard_panel(state, show_hints, lang);
    }
    if state.tab == SettingsTab::Language {
        return settings_language_panel(state, lang, show_hints);
    }
    let tabs = settings_tabs(SettingsTab::General, show_hints, lang);
    let status = if let Some(error) = state.registry_error.as_deref() {
        error
    } else if state.saved {
        tr(lang, "Cambios guardados.")
    } else {
        tr(lang, "Hay cambios pendientes.")
    };
    let status_color = if state.registry_error.is_some() {
        theme::red()
    } else if state.saved {
        theme::success_text()
    } else {
        theme::secondary_muted()
    };
    let footer = settings_footer(show_hints, lang);
    let remember = column![
        settings_checkbox(
            tr(lang, "Recordar ángulo"),
            settings.angle,
            RememberToggle::Angle,
        ),
        settings_checkbox(
            tr(lang, "Recordar sistema numérico"),
            settings.numeral_system,
            RememberToggle::NumeralSystem,
        ),
        settings_checkbox(
            tr(lang, "Recordar fórmula"),
            settings.expression,
            RememberToggle::Expression
        ),
        settings_checkbox(
            tr(lang, "Recordar valor de memoria"),
            settings.memory,
            RememberToggle::Memory,
        ),
    ]
    .spacing(2)
    .width(Length::Fill);
    let system = column![
        settings_message_checkbox(
            tr(lang, "Usar modo oscuro"),
            state.appearance.is_dark(),
            Message::SettingsToggleDarkMode,
        ),
        settings_message_checkbox(
            tr(lang, "Iniciar con Windows"),
            state.auto_start,
            Message::SettingsToggleAutoStart,
        ),
        settings_message_checkbox(
            tr(lang, "Mostrar pistas al pasar el ratón"),
            state.show_hints,
            Message::SettingsToggleShowHints,
        ),
        settings_message_checkbox(
            tr(lang, "Ajustar la ventana a los bordes"),
            state.snap_to_borders,
            Message::SettingsToggleSnapToBorders,
        ),
        settings_message_checkbox(
            tr(lang, "Icono del programa en la bandeja"),
            state.tray_active,
            Message::SettingsToggleTrayActive,
        ),
        settings_message_checkbox(
            tr(lang, "Minimizar a la bandeja"),
            state.minimize_to_tray,
            Message::SettingsToggleMinimizeToTray,
        ),
    ]
    .spacing(2)
    .width(Length::Fill);
    let toggles_card = container(
        row![
            remember,
            Space::new(Length::Fixed(12.0), Length::Fill),
            container(Space::new(Length::Fixed(1.0), Length::Fill))
                .width(Length::Fixed(1.0))
                .height(Length::Fill)
                .style(theme::secondary_separator),
            Space::new(Length::Fixed(12.0), Length::Fill),
            system,
        ]
        .height(Length::Fixed(178.0))
        .width(Length::Fill),
    )
    .padding(pad(8, 8, 8, 8))
    .width(Length::Fill)
    .style(theme::secondary_card);
    let separator_card = container(
        column![
            text(tf(
                lang,
                "Separador de miles en el resultado — actual: {}",
                &[&separator_description(lang, state.group_separator)],
            ))
            .size(11.5)
            .font(Font {
                weight: iced::font::Weight::Bold,
                ..Font::DEFAULT
            })
            .color(theme::text_blue()),
            Space::new(Length::Fill, Length::Fixed(7.0)),
            separator_selector(lang, state.group_separator),
            Space::new(Length::Fill, Length::Fixed(7.0)),
            separator_preview(lang, state.group_separator),
        ]
        .width(Length::Fill),
    )
    .padding(pad(10, 12, 10, 12))
    .width(Length::Fill)
    .style(theme::secondary_card);

    column![
        tabs,
        Space::new(Length::Fill, Length::Fixed(12.0)),
        toggles_card,
        Space::new(Length::Fill, Length::Fixed(10.0)),
        separator_card,
        Space::new(Length::Fill, Length::Fill),
        text(status.to_owned()).size(11).color(status_color),
        Space::new(Length::Fill, Length::Fixed(6.0)),
        footer,
    ]
    .height(Length::Fill)
    .width(Length::Fill)
    .into()
}

fn column_angle_label(lang: Language, angle: AngleUnit) -> &'static str {
    match angle {
        AngleUnit::Degrees => tr(lang, "Grados"),
        AngleUnit::Radians => tr(lang, "Radianes"),
        AngleUnit::Gradians => tr(lang, "Gradianes"),
    }
}

fn column_overlay(app: &App) -> View<'_> {
    let lang = app.language;
    let Some(state) = app.column.as_ref() else {
        return Space::new(0, 0).into();
    };
    let computation = app
        .column_computation()
        .unwrap_or_else(|| rhex_core::ColumnComputation {
            rows: Vec::new(),
            total: "error".to_owned(),
            failed: true,
        });
    let selected_exists = state.selected.is_some_and(|index| index < state.rows.len());
    let toolbar = row![
        with_hint(
            app.show_hints_in_widgets(),
            manager_button(tr(lang, "+ Fila"), Some(Message::ColumnInsertBelow), 70.0,),
            tr(lang, "Inserta una fila vacía debajo de la seleccionada"),
        ),
        with_hint(
            app.show_hints_in_widgets(),
            manager_button(
                tr(lang, "- Fila"),
                selected_exists.then_some(Message::ColumnDeleteSelected),
                70.0,
            ),
            tr(lang, "Elimina la fila seleccionada"),
        ),
        with_hint(
            app.show_hints_in_widgets(),
            manager_button(
                tr(lang, "Editar"),
                (selected_exists && state.editing.is_none()).then_some(Message::ColumnStartEdit),
                66.0,
            ),
            tr(lang, "Edita la fila seleccionada (F2)"),
        ),
        with_hint(
            app.show_hints_in_widgets(),
            manager_button(tr(lang, "Limpiar"), Some(Message::ColumnClear), 74.0),
            tr(lang, "Vacía todas las filas y deja el resultado en cero"),
        ),
        with_hint(
            app.show_hints_in_widgets(),
            manager_button(
                tr(lang, "Opciones"),
                Some(Message::ColumnToggleSettings),
                82.0,
            ),
            tr(lang, "Muestra u oculta el operador y el ángulo por omisión"),
        ),
    ]
    .spacing(6);

    let options_panel: View<'_> = if state.settings_open {
        let operator_button = |label: &'static str, operator: ColumnOperator| -> View<'_> {
            let hint = match operator {
                ColumnOperator::Add => tr(lang, "Usa + en las filas sin operador inicial"),
                ColumnOperator::Subtract => tr(lang, "Usa − en las filas sin operador inicial"),
                ColumnOperator::Multiply => tr(lang, "Usa * en las filas sin operador inicial"),
                ColumnOperator::Divide => tr(lang, "Usa / en las filas sin operador inicial"),
            };
            let item = button(container(text(label).size(12)).center(Length::Fill))
                .on_press(Message::ColumnSetOperator(operator))
                .width(Length::Fixed(36.0))
                .height(Length::Fixed(27.0))
                .padding(0)
                .style(theme::secondary_tab(state.operator == operator, true))
                .into();
            with_hint(app.show_hints_in_widgets(), item, hint)
        };
        let angle_button = |label: &'static str, angle: AngleUnit| -> View<'_> {
            let hint = match angle {
                AngleUnit::Degrees => tr(lang, "Interpreta la trigonometría en grados"),
                AngleUnit::Radians => tr(lang, "Interpreta la trigonometría en radianes"),
                AngleUnit::Gradians => tr(lang, "Interpreta la trigonometría en gradianes"),
            };
            let item = button(container(text(label).size(12)).center(Length::Fill))
                .on_press(Message::ColumnSetAngle(angle))
                .width(Length::Fixed(62.0))
                .height(Length::Fixed(27.0))
                .padding(0)
                .style(theme::secondary_tab(state.angle == angle, true))
                .into();
            with_hint(app.show_hints_in_widgets(), item, hint)
        };
        container(
            column![
                row![
                    text(tr(lang, "Operador por omisión:"))
                        .size(11.5)
                        .color(theme::secondary_text())
                        .width(Length::Fixed(152.0)),
                    operator_button("+", ColumnOperator::Add),
                    operator_button("-", ColumnOperator::Subtract),
                    operator_button("*", ColumnOperator::Multiply),
                    operator_button("/", ColumnOperator::Divide),
                ]
                .spacing(5)
                .align_y(Alignment::Center),
                row![
                    text(tr(lang, "Ángulo:"))
                        .size(11.5)
                        .color(theme::secondary_text())
                        .width(Length::Fixed(152.0)),
                    angle_button("Deg", AngleUnit::Degrees),
                    angle_button("Rad", AngleUnit::Radians),
                    angle_button("Grad", AngleUnit::Gradians),
                ]
                .spacing(5)
                .align_y(Alignment::Center),
            ]
            .spacing(7),
        )
        .padding(pad(8, 10, 8, 10))
        .width(Length::Fill)
        .style(theme::secondary_card)
        .into()
    } else {
        Space::new(0, 0).into()
    };

    let mut table_rows: Vec<View<'_>> = Vec::new();
    for index in 0..state.rows.len() {
        let computed = computation.rows.get(index);
        let editing_here = state
            .editing
            .as_ref()
            .is_some_and(|edit| edit.index == index);
        if editing_here {
            let edit_text = state.editing.as_ref().map_or("", |edit| edit.text.as_str());
            let input = text_input("", edit_text)
                .on_input(Message::ColumnEditText)
                .on_submit(Message::ColumnCommit)
                .width(Length::Fixed(204.0))
                .padding(pad(4, 6, 4, 6))
                .size(12)
                .style(theme::form_input);
            table_rows.push(
                container(
                    row![input, text("").width(Length::Fill)]
                        .height(Length::Fixed(26.0))
                        .align_y(Alignment::Center),
                )
                .padding(pad(0, 4, 0, 4))
                .height(Length::Fixed(28.0))
                .width(Length::Fill)
                .into(),
            );
            continue;
        }
        let row_text = computed.map_or_else(|| state.rows[index].clone(), |row| row.text.clone());
        let shown = computed
            .and_then(|row| row.shown.clone())
            .unwrap_or_default();
        let kind = computed.map_or(ColumnRowKind::Value, |row| row.kind);
        let selected = state.selected == Some(index);
        let color = if selected {
            Color::WHITE
        } else {
            match kind {
                ColumnRowKind::Error => theme::red(),
                ColumnRowKind::Disabled | ColumnRowKind::Empty => theme::secondary_muted(),
                ColumnRowKind::Value => theme::secondary_text(),
            }
        };
        table_rows.push(
            button(
                row![
                    text(row_text)
                        .size(12)
                        .color(color)
                        .width(Length::Fixed(212.0)),
                    text(shown).size(12).color(color),
                ]
                .padding(pad(0, 8, 0, 8))
                .align_y(Alignment::Center),
            )
            .on_press(Message::ColumnSelect(index))
            .width(Length::Fill)
            .height(Length::Fixed(27.0))
            .padding(0)
            .style(theme::secondary_row(selected))
            .into(),
        );
    }
    if let Some(edit) = state
        .editing
        .as_ref()
        .filter(|edit| edit.index >= state.rows.len())
    {
        let input = text_input("", &edit.text)
            .on_input(Message::ColumnEditText)
            .on_submit(Message::ColumnCommit)
            .width(Length::Fixed(204.0))
            .padding(pad(4, 6, 4, 6))
            .size(12)
            .style(theme::form_input);
        table_rows.push(
            container(row![input, text("").width(Length::Fill)].height(Length::Fixed(26.0)))
                .padding(pad(0, 4, 0, 4))
                .height(Length::Fixed(28.0))
                .width(Length::Fill)
                .into(),
        );
    }
    let table_head = container(
        row![
            container(secondary_caption(tr(lang, "Expresión"))).width(Length::Fixed(212.0)),
            secondary_caption(tr(lang, "Valor")),
        ]
        .padding(pad(0, 8, 0, 8))
        .height(Length::Fixed(24.0))
        .align_y(Alignment::Center),
    );
    let table = container(
        column![
            table_head,
            secondary_separator_line(),
            Space::new(Length::Fill, Length::Fixed(3.0)),
            scrollable(column(table_rows).spacing(1))
                .height(Length::Fill)
                .style(theme::secondary_scrollable),
        ]
        .height(Length::Fill),
    )
    .height(Length::Fill)
    .width(Length::Fill)
    .padding(pad(4, 4, 4, 4))
    .style(theme::secondary_panel);

    let result_box = container(
        text(computation.total.clone())
            .size(14)
            .font(Font {
                weight: iced::font::Weight::Bold,
                ..Font::DEFAULT
            })
            .color(if computation.failed {
                theme::red()
            } else {
                theme::text_blue()
            }),
    )
    .width(Length::Fixed(242.0))
    .height(Length::Fixed(34.0))
    .padding(pad(4, 10, 4, 10))
    .align_x(Alignment::End)
    .align_y(Alignment::Center)
    .style(theme::column_result_display);
    let result_row = row![
        text(tr(lang, "Resultado:"))
            .size(12.5)
            .font(Font {
                weight: iced::font::Weight::Bold,
                ..Font::DEFAULT
            })
            .color(theme::text_blue()),
        horizontal_space(),
        result_box,
    ]
    .align_y(Alignment::Center);
    let status = tf(
        lang,
        "Ángulo: {} · Operador por omisión: {}",
        &[
            column_angle_label(lang, state.angle),
            state.operator.symbol(),
        ],
    );
    let notice_row: View<'_> = if let Some(notice) = state.notice {
        container(
            text(tr(lang, notice))
                .size(11.5)
                .color(theme::red())
                .wrapping(Wrapping::WordOrGlyph),
        )
        .width(Length::Fill)
        .into()
    } else {
        Space::new(0, 0).into()
    };
    let notice_gap: View<'_> = if state.notice.is_some() {
        Space::new(Length::Fill, Length::Fixed(8.0)).into()
    } else {
        Space::new(0, 0).into()
    };
    column![
        toolbar,
        Space::new(Length::Fill, Length::Fixed(8.0)),
        options_panel,
        if state.settings_open {
            Space::new(Length::Fill, Length::Fixed(8.0))
        } else {
            Space::new(0, 0)
        },
        notice_row,
        notice_gap,
        table,
        Space::new(Length::Fill, Length::Fixed(8.0)),
        result_row,
        Space::new(Length::Fill, Length::Fixed(8.0)),
        row![
            text(status).size(10.5).color(theme::secondary_muted()),
            horizontal_space(),
            with_hint(
                app.show_hints_in_widgets(),
                manager_button(
                    tr(lang, "Ayuda"),
                    Some(Message::OpenHelp(HelpTopic::Column)),
                    70.0,
                ),
                tr(lang, "Abre la ayuda de la columna de números"),
            ),
        ]
        .align_y(Alignment::Center),
    ]
    .height(Length::Fill)
    .width(Length::Fill)
    .into()
}

fn help_lines(lines: &[&str], width: f32) -> View<'static> {
    let rows: Vec<View<'static>> = lines
        .iter()
        .map(|line| {
            text((*line).to_owned())
                .size(11.5)
                .color(theme::secondary_text())
                .wrapping(Wrapping::WordOrGlyph)
                .width(Length::Fixed(width))
                .into()
        })
        .collect();
    container(
        scrollable(column(rows).spacing(7))
            .height(Length::Fixed(232.0))
            .style(theme::secondary_scrollable),
    )
    .padding(pad(2, 4, 2, 4))
    .width(Length::Fill)
    .into()
}

fn help_overlay(topic: HelpTopic, show_hints: bool, lang: Language) -> View<'static> {
    let space_key = tr(lang, "Espacio");
    let panel_width = match topic {
        HelpTopic::Shortcuts => 428.0,
        HelpTopic::Column => 380.0,
        _ => 464.0,
    };
    let help_text_width = panel_width - 34.0;
    let shortcuts: [(&str, &str); 22] = [
        ("F1", tr(lang, "Abrir o cerrar esta ayuda")),
        ("F2 / F3", tr(lang, "Funciones y constantes / variables")),
        ("F8", tr(lang, "Conversor de unidades")),
        ("F9", tr(lang, "Decimales: automático → 0 → … → 6")),
        ("Ctrl+1…5", tr(lang, "Seleccionar conjunto de teclado")),
        (
            "Ctrl+Tab / Shift+Ctrl+Tab",
            tr(lang, "Calculadora siguiente / anterior"),
        ),
        ("Ctrl+Q", tr(lang, "Siguiente sistema numérico")),
        ("Ctrl+W", tr(lang, "Siguiente modo angular")),
        ("Ctrl+Z / Ctrl+Y", tr(lang, "Deshacer / rehacer")),
        ("Ctrl+Shift+Z", tr(lang, "Rehacer")),
        (
            "Ctrl+H / Ctrl+Insert",
            tr(lang, "Historial / añadir al historial"),
        ),
        (
            "Ctrl+Del / Ctrl+Enter",
            tr(lang, "Borrar / llevar el resultado"),
        ),
        ("Ctrl+I", tr(lang, "Mejorar la grafía de nombres")),
        ("Ctrl+0", tr(lang, "Insertar 000")),
        ("Ctrl+~", tr(lang, "Agrupador de miles activar/desactivar")),
        ("Ctrl+T", tr(lang, "Siempre encima activar/desactivar")),
        (
            "Esc",
            tr(
                lang,
                "Minimizar la principal; en las demás ventanas, cerrar la capa superior o la ventana",
            ),
        ),
        (space_key, tr(lang, "Abrir el prompter en la expresión")),
        (
            "Shift+Ctrl++ / Shift+Ctrl+-",
            tr(lang, "Sumar / restar a la memoria"),
        ),
        (
            "Shift+Ctrl+C / Shift+Ctrl+R",
            tr(lang, "Borrar / insertar memoria"),
        ),
        ("F2", tr(lang, "Editar la fila seleccionada")),
        (
            tr(lang, "Prompter abierto"),
            tr(lang, "Escribe para filtrar; flechas, Enter y Escape"),
        ),
    ];
    let mut rows: Vec<View<'static>> = Vec::new();
    for (keys, description) in shortcuts {
        rows.push(
            row![
                text(keys)
                    .size(10)
                    .font(Font {
                        weight: iced::font::Weight::Bold,
                        ..Font::DEFAULT
                    })
                    .color(theme::text_blue())
                    .width(Length::Fixed(166.0)),
                text(description).size(10).color(theme::ink()),
            ]
            .padding(pad(1, 3, 1, 3))
            .align_y(Alignment::Center)
            .into(),
        );
    }
    let list = scrollable(column(rows).spacing(1)).height(Length::Fixed(232.0));
    let (title, subtitle, note, body): (
        &'static str,
        &'static str,
        &'static str,
        View<'static>,
    ) = match topic {
        HelpTopic::Shortcuts => (
            tr(lang, "Ayuda de rHEXelon"),
            tr(
                lang,
                "Atajos de la ventana principal y de sus herramientas",
            ),
            tr(
                lang,
                "Los atajos se atienden en toda la ventana mientras no haya una capa abierta; el prompter consume el texto y las teclas de navegación mientras está abierto. Con el prompter, un menú, la ayuda, Acerca de o un aviso abiertos, Escape los cierra sin minimizar.",
            ),
            list.into(),
        ),
        HelpTopic::Units => (
            tr(lang, "Ayuda · Conversor de unidades"),
            tr(lang, "Cómo usar el conversor de unidades"),
            tr(
                lang,
                "F8 abre o cierra la ventana; Escape cierra la ayuda si está abierta o, si no, la ventana; × o Cerrar vuelven a la calculadora.",
            ),
            help_lines(&[
                tr(lang, "1. Elige una categoría en la lista izquierda. Al cambiarla, ambas unidades vuelven a la primera de esa categoría."),
                tr(lang, "2. Escribe la magnitud en el campo superior. Se aceptan signo, punto decimal y notación científica."),
                tr(lang, "3. Selecciona la unidad roja (izquierda) y la verde (derecha). La línea superior convierte izquierda → derecha; la inferior hace el recorrido inverso."),
                tr(lang, "4. Las dos líneas se recalculan al instante; 1,5, el texto inválido o vacío muestran ... sin modal."),
                tr(lang, "5. El catálogo tiene 14 categorías y 169 unidades; la temperatura usa relaciones afines, no ratios."),
                tr(lang, "Límite conocido: la ventana no guarda la categoría ni las unidades elegidas al cerrarse."),
            ], help_text_width),
        ),
        HelpTopic::Column => (
            tr(lang, "Ayuda · Columna de números"),
            tr(lang, "Filas, operador por omisión y ángulo"),
            tr(
                lang,
                "F2 edita la fila seleccionada mientras la columna está abierta. Escape cierra la ayuda si está abierta o, si no, la ventana.",
            ),
            help_lines(&[
                tr(lang, "Escribe una fila en el campo activo y pulsa Enter. Si no escribes operador inicial se usa el operador por omisión."),
                tr(lang, "Selecciona una fila con un clic. Pulsa F2 o Editar para modificarla; Enter guarda y recalcula en cascada."),
                tr(lang, "La columna derecha muestra el valor de cada fila; Resultado aplica los operadores al acumulador."),
                tr(lang, "+ Fila inserta debajo de la seleccionada (o al final); - Fila elimina la seleccionada; Limpiar vacía todo sin confirmación."),
                tr(lang, "Opciones permite cambiar el operador por omisión y el ángulo (Grados/Radians/Gradianes)."),
                tr(lang, "Una fila que empieza por ; queda deshabilitada en gris. Un error deja Resultado en error, sin modal."),
                tr(lang, "Las filas confirmadas, el operador por omisión y el ángulo se guardan en %APPDATA%\\rhex-app\\columna.txt y se restauran al volver a abrir la columna. La fila a medio editar y la selección no se persisten (decisión propia D-048)."),
            ], help_text_width),
        ),
        HelpTopic::Settings => (
            tr(lang, "Ayuda · Configuración"),
            tr(lang, "Ajustes locales de rHEXelon"),
            tr(
                lang,
                "Los textos de esta ayuda son propios. El idioma se cambia en Configuración → Idioma. Escape cierra esta ayuda o, sin ella, la ventana descartando el borrador.",
            ),
            help_lines(&[
                tr(lang, "General: las cuatro casillas de recordar deciden qué se restaura al reabrir. Guardar aplica sin cerrar; Aceptar aplica y cierra; Cancelar descarta el borrador."),
                tr(lang, "Modo oscuro: marca «Usar modo oscuro» y pulsa Guardar o Aceptar para aplicar la apariencia a todas las ventanas; Cancelar conserva la anterior."),
                tr(lang, "Teclado: elige un elemento del inventario y pulsa una posición, o arrástralo hasta ella. Arrastra una tecla asignada a otra posición para intercambiarlas. Vaciar posición limpia la seleccionada; Restablecer todos vuelve a los cinco conjuntos observados."),
                tr(lang, "Siempre encima se activa o desactiva desde Opciones o con Ctrl+T y se guarda en los ajustes."),
                tr(lang, "Los archivos propios están en %APPDATA%\\rhex-app: sesión, usuarios, ajustes, teclados y columna. Nunca se usa %APPDATA%\\HEXelon."),
                tr(lang, "Ajustar a bordes, inicio con Windows, pistas, bandeja y separador de miles se aplican al guardar los ajustes."),
                tr(lang, "Idioma: elige Español o English y pulsa Guardar o Aceptar; el cambio se aplica al instante y queda guardado en ajustes.txt."),
                tr(lang, "Los nombres e identificadores matemáticos (Sin, Root, Pi…) no se traducen, para que las expresiones funcionen igual en todos los idiomas."),
            ], help_text_width),
        ),
        HelpTopic::Functions => (
            tr(lang, "Ayuda · Funciones y constantes"),
            tr(lang, "Gestión local de funciones de usuario"),
            tr(lang, "Los botones Importar/Exportar del original eran flujos online y quedan fuera de alcance."),
            help_lines(&[
                tr(lang, "Filtra por nombre con el campo superior o cambia entre Todas, Integradas y Usuario."),
                tr(lang, "Nueva crea una función de usuario con nombre, variables formales, fórmula, autor y descripción. Editar cambia todo menos el nombre; Eliminar borra sin confirmación."),
                tr(lang, "Insertar escribe el nombre seleccionado en la expresión sin añadir paréntesis; Limpiar expresión borra primero la calculadora activa."),
                tr(lang, "Las funciones se guardan en %APPDATA%\\rhex-app\\usuarios.txt con un formato propio; las tres calculadoras se reevalúan al cambiar una definición."),
                tr(lang, "Los nombres no distinguen mayúsculas y no pueden chocar con funciones, constantes u otras definiciones de usuario. El máximo es de 1000 funciones y 1000 variables."),
                tr(
                    lang,
                    "El botón × o Cerrar vuelve a la calculadora sin insertar nada. Escape cierra primero la ayuda; después cancela el formulario abierto o, si no hay formulario, cierra la ventana.",
                ),
            ], help_text_width),
        ),
        HelpTopic::Variables => (
            tr(lang, "Ayuda · Variables de usuario"),
            tr(lang, "Alta, edición y uso de variables locales"),
            tr(lang, "El valor debe ser un número decimal finito; se guarda el texto introducido para reeditarlo."),
            help_lines(&[
                tr(lang, "F3 abre este gestor. Nueva habilita los campos Nombre y Valor; Guardar valida y añade la fila."),
                tr(lang, "Selecciona una variable y pulsa Editar para cambiar su nombre o valor. Guardar renombra la entrada; el nombre es único sin distinguir mayúsculas."),
                tr(lang, "Insertar escribe el nombre en la expresión de la calculadora activa y reevalúa. Eliminar borra sin confirmación."),
                tr(lang, "El máximo es de 1000 variables y 1000 funciones. Los valores se guardan como Extended de 80 bits en el formato propio de usuarios."),
                tr(
                    lang,
                    "Los nombres pueden aparecer también en el prompter con su valor. El botón × o Cerrar vuelve sin insertar nada. Escape cierra primero la ayuda; después cancela el formulario abierto o, si no hay formulario, cierra la ventana.",
                ),
            ], help_text_width),
        ),
    };
    let panel = container(column![
        row![
            text(title)
                .size(14)
                .font(Font {
                    weight: iced::font::Weight::Bold,
                    ..Font::DEFAULT
                })
                .color(theme::text_blue()),
            horizontal_space(),
            with_hint(
                show_hints,
                manager_button("×", Some(Message::CloseHelp), 25.0),
                tr(lang, "Cierra esta ayuda y vuelve a la ventana anterior"),
            ),
        ]
        .align_y(Alignment::Center),
        Space::new(Length::Fill, Length::Fixed(4.0)),
        text(subtitle).size(10.5).color(theme::secondary_muted()),
        Space::new(Length::Fill, Length::Fixed(4.0)),
        body,
        Space::new(Length::Fill, Length::Fixed(4.0)),
        text(note)
            .size(10)
            .color(theme::secondary_muted())
            .wrapping(Wrapping::WordOrGlyph),
    ])
    .padding(pad(8, 10, 8, 10))
    .width(Length::Fixed(panel_width))
    .height(Length::Fixed(344.0))
    .style(theme::modal_card);
    container(panel)
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .style(theme::help_dimmer)
        .into()
}

fn about_overlay(show_hints: bool, lang: Language) -> View<'static> {
    let version = env!("CARGO_PKG_VERSION");
    let panel = container(column![
        row![
            text(tr(lang, "Acerca de rHEXelon"))
                .size(14)
                .color(theme::ink()),
            horizontal_space(),
            with_hint(
                show_hints,
                manager_button("×", Some(Message::CloseAbout), 25.0),
                tr(lang, "Cierra la información Acerca de"),
            ),
        ]
        .align_y(Alignment::Center),
        Space::new(Length::Fill, Length::Fixed(8.0)),
        text(tf(lang, "rHEXelon {}", &[version]))
            .size(12)
            .font(Font {
                weight: iced::font::Weight::Bold,
                ..Font::DEFAULT
            })
            .color(theme::text_blue()),
        Space::new(Length::Fill, Length::Fixed(5.0)),
        text(tr(
            lang,
            "Reescritura independiente en Rust inspirada en HEXelon MAX."
        ))
        .size(11)
        .color(theme::ink()),
        Space::new(Length::Fill, Length::Fixed(4.0)),
        text(tr(
            lang,
            "Sin relación directa, afiliación ni respaldo de HEXelon MAX ni de su autor."
        ))
        .size(11)
        .color(theme::ink()),
        Space::new(Length::Fill, Length::Fixed(4.0)),
        text(tr(
            lang,
            "Inspirada en HEXelon MAX 6.07, obra de Jerzy Znamirowski."
        ))
        .size(10)
        .color(theme::muted_gray()),
        Space::new(Length::Fill, Length::Fixed(4.0)),
        text(tr(
            lang,
            "© 2026 Liubis Lastre · Licencia MIT · Recursos gráficos propios."
        ))
        .size(10)
        .color(theme::muted_gray()),
        Space::new(Length::Fill, Length::Fixed(4.0)),
        text(tr(
            lang,
            "Datos locales en %APPDATA%\\rhex-app: sesión, usuarios, ajustes, teclados y columna."
        ))
        .size(10)
        .color(theme::muted_gray()),
        Space::new(Length::Fill, Length::Fixed(3.0)),
        text(tr(
            lang,
            "Esta versión funciona sin red y no incluye servicios online."
        ))
        .size(10)
        .color(theme::muted_gray()),
        Space::new(Length::Fill, Length::Fixed(8.0)),
        row![
            horizontal_space(),
            with_hint(
                show_hints,
                manager_button(tr(lang, "Cerrar"), Some(Message::CloseAbout), 76.0),
                tr(lang, "Cierra la información Acerca de"),
            ),
        ],
    ])
    .padding(pad(10, 12, 10, 12))
    .width(Length::Fixed(400.0))
    .height(Length::Fixed(252.0))
    .style(theme::modal_card);
    container(panel)
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .style(theme::help_dimmer)
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_barra_superior_ocupa_exactamente_el_ancho_util() {
        let last_right = menu_button_left(4) + MENU_BAR_BUTTON_WIDTHS[4] + 4.0;
        assert!((last_right - WINDOW_WIDTH).abs() < f32::EPSILON);
        for slot in 1..MENU_BAR_BUTTON_WIDTHS.len() {
            let previous_right = menu_button_left(slot - 1) + MENU_BAR_BUTTON_WIDTHS[slot - 1];
            assert_eq!(menu_button_left(slot) - previous_right, MENU_BAR_SPACING);
        }
    }

    #[test]
    fn cada_desplegable_cabe_y_solapa_su_boton() {
        for (slot, width) in MENU_PANEL_WIDTHS.into_iter().enumerate() {
            let left = menu_panel_left(slot);
            let right = left + width;
            let button_left = menu_button_left(slot);
            let button_right = button_left + MENU_BAR_BUTTON_WIDTHS[slot];
            assert!(
                left >= MENU_PANEL_MARGIN,
                "menú {slot} se sale por la izquierda"
            );
            assert!(
                right <= WINDOW_WIDTH - MENU_PANEL_TOP,
                "menú {slot} se sale por la derecha"
            );
            assert!(
                left <= button_right && right >= button_left,
                "menú {slot} no queda junto a su botón"
            );
        }
        assert_eq!(menu_panel_left(0), menu_button_left(0));
        assert!(menu_panel_left(1) >= MENU_PANEL_MARGIN);
    }

    #[test]
    fn las_casillas_de_menu_miden_siempre_dieciseis_por_dieciseis() {
        for checked in [true, false] {
            for focused in [true, false] {
                let checkbox = menu_checkbox_view(checked, focused);
                let size = checkbox.as_widget().size();
                assert_eq!(size.width, Length::Fixed(16.0));
                assert_eq!(size.height, Length::Fixed(16.0));
            }
        }
    }

    fn punteros_de_estado(tree: &iced::advanced::widget::Tree, out: &mut Vec<usize>) {
        if let iced::advanced::widget::tree::State::Some(state) = &tree.state {
            let pointer =
                std::ptr::from_ref::<dyn std::any::Any>(state.as_ref()).cast::<()>() as usize;
            out.push(pointer);
        }
        for child in &tree.children {
            punteros_de_estado(child, out);
        }
    }

    #[test]
    fn empezar_el_arrastre_no_recrea_el_estado_del_inventario() {
        let mut app = App::new();
        let _ = app.update(Message::OpenSettings);
        let _ = app.update(Message::SettingsTab(SettingsTab::Keyboard));
        let window = app.settings_window_id().expect("ventana de configuración");
        let mut before_states = Vec::new();
        let mut tree = {
            let before = view(&app, window);
            let tree = iced::advanced::widget::Tree::new(&before);
            punteros_de_estado(&tree, &mut before_states);
            tree
        };
        assert!(
            !before_states.is_empty(),
            "la vista de teclado debe tener estados persistentes (lista desplazable)"
        );

        // Pulsar un elemento inicia el arrastre y añade la ficha flotante.
        // La forma del árbol no debe cambiar hasta el punto de recrear el
        // estado de la lista desplazable: si se recrea, el desplazamiento
        // vuelve al principio y se pierde de vista la fila pulsada.
        let _ = app.update(Message::KeyboardDragMove(iced::Point::new(200.0, 120.0)));
        let _ = app.update(Message::KeyboardDragStart(KeySlot::Abs));
        let during = view(&app, window);
        during.as_widget().diff(&mut tree);
        let mut during_states = Vec::new();
        punteros_de_estado(&tree, &mut during_states);
        for pointer in &before_states {
            assert!(
                during_states.contains(pointer),
                "empezar el arrastre recreó un estado de widget: el scroll vuelve al principio"
            );
        }
    }
}
