//! Aplicación de escritorio rHEXelon sobre iced.
//!
//! La interfaz no contiene fórmulas: las expresiones, el formato, la memoria y
//! el historial delegan el cálculo en `rhex-core`. Este crate contiene la
//! ventana principal, sus capas y los flujos locales de la aplicación.

#![forbid(unsafe_code)]

mod app;
mod catalog;
mod dark_theme;
mod editor_layout;
mod i18n;
mod i18n_units;
pub mod keyboard;
mod light_theme;
mod menu;
mod menu_icon;
pub mod storage;
mod theme;
mod view;

pub use app::{
    App, FunctionField, FunctionTab, HelpTopic, HistoryEntry, ManagerKind, ManagerTarget, Message,
    Modal, RememberToggle, SettingsTab, VariableField,
};
pub use i18n::Language;
pub use menu::MenuKind;
pub use storage::{
    LocalSettings, PersistedCalculator, PersistedColumn, PersistedSession, RememberOptions,
    StorageError, UserData, UserFunction, UserVariable,
};
pub use theme::Appearance;
pub use view::view;

use crate::i18n::{localize_runtime, tf, tr};
use iced::window;
use iced::{Subscription, Task};

/// Inicia la ventana principal sin decoración nativa. El tamaño inicial es
/// 455×448: incluye la barra de título propia de 30 px, la barra de menús de
/// 24 px, una línea visible del editor y el hueco de 4 px sobre la barra de
/// arrastre; cada línea adicional añade 27 px (D‑069).
///
/// # Errors
///
/// Devuelve el error de inicialización de iced si no se puede crear la ventana
/// o el renderizador gráfico.
pub fn run() -> iced::Result {
    let _single_instance = match rhex_platform::claim_single_instance() {
        rhex_platform::SingleInstance::Acquired(guard) => Some(guard),
        rhex_platform::SingleInstance::AlreadyRunning => return Ok(()),
        rhex_platform::SingleInstance::Unavailable => None,
    };
    let mut app = App::new();
    let mut load_errors = Vec::new();
    let data_directory = storage::resolve_data_directory();
    // Los ajustes se leen primero para conocer el idioma antes de redactar los
    // avisos de carga de los demás archivos.
    if let Some(path) = data_directory.as_deref().map(storage::settings_path_in) {
        match storage::load_settings(&path) {
            Ok(Some(settings)) => {
                app.set_appearance(settings.appearance);
                app.set_remember(settings.remember);
                app.set_always_on_top(settings.always_on_top);
                app.set_group_separator(settings.group_separator);
                app.set_auto_start(settings.auto_start);
                app.set_show_hints(settings.show_hints);
                app.set_snap_to_borders(settings.snap_to_borders);
                app.set_tray_active(settings.tray_active);
                app.set_minimize_to_tray(settings.minimize_to_tray);
                app.set_language(settings.language);
            }
            Ok(None) => {}
            Err(error) => {
                load_errors.push(describe_load_error(
                    app.language(),
                    "Ajustes",
                    &path,
                    &error,
                ));
            }
        }
        app.set_settings_path(Some(path));
        app.enable_auto_start_registry();
    }
    if let Some(path) = data_directory.as_deref().map(storage::user_path_in) {
        match storage::load_user_data(&path) {
            Ok(Some(users)) => app.restore_user_data(users),
            Ok(None) => {}
            Err(error) => {
                load_errors.push(describe_load_error(
                    app.language(),
                    "Funciones y variables",
                    &path,
                    &error,
                ));
            }
        }
        app.set_user_data_path(Some(path));
    }
    if let Some(path) = data_directory.as_deref().map(keyboard::keyboards_path_in) {
        match keyboard::load_keyboards_with_active(&path) {
            Ok(Some(config)) => app.restore_keyboard_config(config),
            Ok(None) => {}
            Err(error) => {
                load_errors.push(describe_load_error(
                    app.language(),
                    "Teclados",
                    &path,
                    &error,
                ));
            }
        }
        app.set_keyboards_path(Some(path));
    }
    if let Some(path) = data_directory.as_deref().map(storage::session_path_in) {
        match storage::load_from(&path) {
            Ok(Some(saved)) => app.restore_persisted(&saved),
            Ok(None) => {}
            Err(error) => {
                load_errors.push(describe_load_error(app.language(), "Sesión", &path, &error));
            }
        }
        app.set_storage_path(Some(path));
    }
    if let Some(path) = data_directory.as_deref().map(storage::column_path_in) {
        match storage::load_column(&path) {
            Ok(Some(column)) => app.restore_column(column),
            Ok(None) => {}
            Err(error) => {
                load_errors.push(describe_load_error(
                    app.language(),
                    "Columna",
                    &path,
                    &error,
                ));
            }
        }
        app.set_column_path(Some(path));
    }
    app.report_load_errors(&load_errors);
    run_with_app(app)
}

fn describe_load_error(
    language: Language,
    label_key: &'static str,
    path: &std::path::Path,
    error: &dyn std::fmt::Display,
) -> String {
    let label = tr(language, label_key);
    let message = format!(
        "{label}: {}.",
        localize_runtime(language, &error.to_string())
    );
    match storage::backup_unreadable(path) {
        Ok(Some(backup)) => format!(
            "{message} {}",
            tf(
                language,
                "Se apartó el archivo ilegible en {} para no sobrescribirlo.",
                &[&backup.display().to_string()],
            )
        ),
        Ok(None) => message,
        Err(backup_error) => format!(
            "{message} {}",
            tf(
                language,
                "Además, no se pudo apartar el archivo ilegible: {}",
                &[&localize_runtime(language, &backup_error.to_string())],
            )
        ),
    }
}

/// Inicia la misma ventana iced con un estado ya construido.
///
/// Se usa para utilidades de verificación visual y permite incrustar la
/// ventana en pruebas sin cargar la sesión del perfil. No activa el guardado
/// automático salvo que el estado recibido tenga una ruta configurada.
///
/// # Errors
///
/// Devuelve el error de inicialización de iced si no se puede crear la ventana
/// o el renderizador gráfico.
pub fn run_with_app(app: App) -> iced::Result {
    run_with_app_after(app, Vec::new())
}

/// Igual que [`run_with_app`], pero aplica una lista de mensajes en cuanto la
/// ventana principal ha terminado de abrirse. Se usa para utilidades de
/// verificación visual y capturas reproducibles con estados sembrados; el
/// camino normal de la aplicación no lo necesita.
///
/// # Errors
///
/// Devuelve el error de inicialización de iced si no se puede crear la ventana
/// o el renderizador gráfico.
#[doc(hidden)]
pub fn run_with_app_and_messages(app: App, messages: Vec<Message>) -> iced::Result {
    run_with_app_after(app, messages)
}

fn run_with_app_after(mut app: App, messages: Vec<Message>) -> iced::Result {
    let initial_size = crate::app::window_size_for_lines(app.editor_lines());
    let level = if app.always_on_top() {
        window::Level::AlwaysOnTop
    } else {
        window::Level::Normal
    };
    let (main_window, open_main) = window::open(window::Settings {
        size: initial_size,
        position: window::Position::Centered,
        resizable: false,
        decorations: false,
        level,
        icon: window_icon(),
        ..window::Settings::default()
    });
    app.attach_main_window(main_window);
    let queued: Vec<Task<Message>> = messages
        .into_iter()
        .map(|message| app.update(message))
        .collect();
    let mut queued = Some(queued);
    let initial_task = open_main.then(move |_| Task::batch(queued.take().unwrap_or_default()));
    iced::daemon(
        |app: &App, window: window::Id| app.window_title(window),
        App::update,
        view,
    )
    .theme(|app: &App, _| {
        if app.is_dark_mode() {
            iced::Theme::Dark
        } else {
            iced::Theme::Light
        }
    })
    .antialiasing(true)
    .subscription(subscription)
    .run_with(move || (app, initial_task))
}

/// Icono propio para la ventana iced (32 px RGBA, generado desde el SVG).
///
/// En Windows `rhex-platform::apply_app_icon` sustituye después los iconos
/// grande y pequeño por los tamaños exactos del recurso multi-tamaño según el
/// DPI; este icono garantiza que la ventana ya tenga uno propio al crearse.
pub(crate) fn window_icon() -> Option<window::Icon> {
    window::icon::from_rgba(
        include_bytes!("../../../assets/app-icon-32.rgba").to_vec(),
        32,
        32,
    )
    .ok()
}

fn subscription(app: &App) -> Subscription<Message> {
    let mut subscriptions = vec![
        iced::event::listen_with(window_key_event),
        window::close_events().map(Message::WindowClosed),
        window::events().map(|_| Message::WindowReady),
    ];
    if app.is_resizing_editor() {
        // Mientras se arrastra la barra de altura se siguen los movimientos
        // del puntero aunque salga de la barra (la ventana crece o se mueve
        // bajo él). El botón soltado o la pérdida de foco cierran el arrastre.
        subscriptions.push(iced::event::listen_with(
            |event, _status, _window| match event {
                iced::Event::Mouse(iced::mouse::Event::CursorMoved { .. }) => {
                    Some(Message::EditorResizePointerMoved)
                }
                iced::Event::Mouse(iced::mouse::Event::ButtonReleased(
                    iced::mouse::Button::Left,
                ))
                | iced::Event::Window(window::Event::Unfocused) => Some(Message::EndEditorResize),
                _ => None,
            },
        ));
    }
    Subscription::batch(subscriptions)
}

/// Convierte una pulsación o suelta de teclado en el mensaje de su ventana.
///
/// Se aceptan las teclas que ningún widget consumió (`Ignored`). Escape se
/// acepta además cuando un campo de texto lo captura para quitarse el foco:
/// así la tecla sale de la ventana aunque el cursor esté en la magnitud del
/// conversor, en una fila de la columna o en el filtro de un gestor. Los
/// campos de texto no existen en la ventana principal, cuya entrada sigue
/// llegando solo como `Ignored` para no duplicar los atajos del editor.
/// La suelta de Escape solo rearma la tecla: una pulsación mantenida no debe
/// encadenar dos salidas (por ejemplo, cerrar una ventana secundaria y, con
/// la repetición que ya llega a la principal, minimizarla).
fn window_key_event(
    event: iced::Event,
    status: iced::event::Status,
    window: window::Id,
) -> Option<Message> {
    let iced::Event::Keyboard(event) = event else {
        return None;
    };
    let is_escape = |key: &iced::keyboard::Key| {
        matches!(
            key,
            iced::keyboard::Key::Named(iced::keyboard::key::Named::Escape)
        )
    };
    match event {
        iced::keyboard::Event::KeyPressed { key, modifiers, .. }
            if status == iced::event::Status::Ignored || is_escape(&key) =>
        {
            Some(Message::WindowKeyPressed {
                window,
                key,
                modifiers,
            })
        }
        iced::keyboard::Event::KeyReleased { key, .. } if is_escape(&key) => {
            Some(Message::EscapeReleased)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{window_key_event, Message};
    use iced::keyboard::key::Named;
    use iced::keyboard::{Key, Modifiers};
    use iced::window;

    fn key_pressed(key: Key) -> iced::Event {
        iced::Event::Keyboard(iced::keyboard::Event::KeyPressed {
            modified_key: key.clone(),
            key,
            physical_key: iced::keyboard::key::Physical::Unidentified(
                iced::keyboard::key::NativeCode::Unidentified,
            ),
            location: iced::keyboard::Location::Standard,
            modifiers: Modifiers::empty(),
            text: None,
        })
    }

    #[test]
    fn el_icono_de_la_ventana_iced_es_valido() {
        assert!(super::window_icon().is_some());
    }

    #[test]
    fn escape_se_atiende_aunque_un_campo_de_texto_lo_capture() {
        let window = window::Id::unique();
        let escape = key_pressed(Key::Named(Named::Escape));
        assert!(matches!(
            window_key_event(escape.clone(), iced::event::Status::Ignored, window),
            Some(Message::WindowKeyPressed {
                window: pressed_in,
                key: Key::Named(Named::Escape),
                ..
            }) if pressed_in == window
        ));
        assert!(
            matches!(
                window_key_event(escape, iced::event::Status::Captured, window),
                Some(Message::WindowKeyPressed {
                    window: pressed_in,
                    key: Key::Named(Named::Escape),
                    ..
                }) if pressed_in == window
            ),
            "Escape debe salir aunque el text_input lo capture para quitarse el foco"
        );

        // El resto de teclas capturadas por un campo de texto no se
        // duplican como atajos de ventana: solo llegan si quedan ignoradas.
        let letter = key_pressed(Key::Character("a".into()));
        assert!(window_key_event(letter.clone(), iced::event::Status::Captured, window).is_none());
        assert!(matches!(
            window_key_event(letter, iced::event::Status::Ignored, window),
            Some(Message::WindowKeyPressed { .. })
        ));
        let f8 = key_pressed(Key::Named(Named::F8));
        assert!(window_key_event(f8.clone(), iced::event::Status::Captured, window).is_none());
        assert!(matches!(
            window_key_event(f8, iced::event::Status::Ignored, window),
            Some(Message::WindowKeyPressed { .. })
        ));

        let released = iced::Event::Keyboard(iced::keyboard::Event::KeyReleased {
            key: Key::Named(Named::Escape),
            location: iced::keyboard::Location::Standard,
            modifiers: Modifiers::empty(),
        });
        assert!(matches!(
            window_key_event(released, iced::event::Status::Captured, window),
            Some(Message::EscapeReleased)
        ));

        // La suelta de otras teclas no rearma Escape ni genera mensajes.
        let other_released = iced::Event::Keyboard(iced::keyboard::Event::KeyReleased {
            key: Key::Character("a".into()),
            location: iced::keyboard::Location::Standard,
            modifiers: Modifiers::empty(),
        });
        assert!(window_key_event(other_released, iced::event::Status::Ignored, window).is_none());
    }
}
