//! Barra de título propia y editor de altura variable con barra de arrastre,
//! sin bucle gráfico.

use iced::widget::text_editor::{Action, Edit};
use rhex_app::{App, Message, RememberOptions};
use rhex_platform::PointerSample;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

fn send(app: &mut App, message: Message) {
    let _ = app.update(message);
}

fn insert(app: &mut App, text: &'static str) {
    send(app, Message::Insert(text));
}

/// Muestra del cursor con el botón principal pulsado en la coordenada `y`.
fn sample(y: f32) -> Message {
    Message::EditorResizeSample(Some(PointerSample {
        x: 0.0,
        y,
        primary_pressed: true,
    }))
}

/// Pulsa la barra en `y`; la primera muestra fija la referencia del arrastre.
fn press_bar(app: &mut App, y: f32) {
    // Salir de la barra cancela un posible doble clic pendiente de las
    // pulsaciones anteriores de la prueba.
    send(app, Message::EditorBarHover(false));
    send(app, Message::BeginEditorResize);
    send(app, sample(y));
    assert!(app.is_resizing_editor());
}

fn finish_drag(app: &mut App) {
    send(app, Message::EndEditorResize);
    assert!(!app.is_resizing_editor());
}

/// Arrastra hacia arriba lo suficiente para dejar el editor en una línea.
fn shrink_to_one_line(app: &mut App) {
    press_bar(app, 600.0);
    send(app, sample(0.0));
    finish_drag(app);
    assert_eq!(app.editor_lines(), 1);
}

/// Arrastra una línea completa hacia abajo.
fn grow_one_line(app: &mut App) {
    press_bar(app, 600.0);
    send(app, sample(627.0));
    finish_drag(app);
}

fn backspace(app: &mut App) {
    send(app, Message::Editor(Action::Edit(Edit::Backspace)));
}

fn line_pixels(lines: usize) -> f32 {
    f32::from(u16::try_from(lines).expect("filas acotadas")) * 27.0
}

fn paste(app: &mut App, text: &str) {
    send(
        app,
        Message::Editor(Action::Edit(Edit::Paste(Arc::new(text.to_owned())))),
    );
}

/// Primera pulsación de una pareja de doble clic: empieza y termina el
/// arrastre sin mover el puntero.
fn click_bar_once(app: &mut App) {
    assert!(!app.is_resizing_editor());
    send(app, Message::BeginEditorResize);
    send(app, Message::EndEditorResize);
    assert!(!app.is_resizing_editor());
}

/// Doble clic real: dos pulsaciones seguidas en el mismo punto, sin salir de
/// la barra entre ambas.
fn double_click_bar(app: &mut App) {
    send(app, Message::EditorBarHover(false));
    click_bar_once(app);
    click_bar_once(app);
}

/// Añade caracteres `'1'` hasta que la operación ocupe `target` filas
/// visuales. No introduce saltos de línea: el crecimiento es por ajuste.
fn fill_rows(app: &mut App, target: usize) {
    let mut guard = 0_usize;
    while app.editor_rows() < target {
        send(app, Message::Editor(Action::Edit(Edit::Insert('1'))));
        guard += 1;
        assert!(guard < 2500, "no se alcanzaron {target} filas visuales");
    }
    assert_eq!(app.editor_rows(), target);
}

fn assert_shortcut_does_not_write(
    app: &mut App,
    session: &std::path::Path,
    settings: &std::path::Path,
    message: Message,
) {
    send(app, message);
    assert!(!session.exists());
    assert!(!settings.exists());
}

fn temporary_path(label: &str) -> PathBuf {
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("reloj posterior a la época")
        .as_nanos();
    std::env::temp_dir().join(format!(
        "rhex-app-{label}-{}-{unique}.txt",
        std::process::id()
    ))
}

#[test]
fn arrastrar_la_barra_cambia_el_alto_por_lineas_y_respeta_los_limites() {
    let mut app = App::new();
    assert_eq!(app.editor_lines(), 1);
    assert!(!app.is_resizing_editor());
    assert!(!app.editor_bar_hovered());

    // El puntero entra en la barra y la pulsa: el arrastre queda activo.
    send(&mut app, Message::EditorBarHover(true));
    assert!(app.editor_bar_hovered());
    send(&mut app, Message::BeginEditorResize);
    assert!(app.is_resizing_editor());
    send(&mut app, sample(700.0));
    assert_eq!(app.editor_lines(), 1);

    // Menos de media línea de recorrido no cambia nada; al superarla se gana
    // una línea visible. El gesto es directo: hacia abajo crece la ventana.
    send(&mut app, sample(710.0));
    assert_eq!(app.editor_lines(), 1, "10 px aún no completan una línea");
    send(&mut app, sample(714.0));
    assert_eq!(app.editor_lines(), 2, "14 px hacia abajo añaden una línea");

    // Un arrastre amplio hacia abajo llega al máximo de siete líneas.
    send(&mut app, sample(1500.0));
    assert_eq!(app.editor_lines(), 7);
    send(&mut app, sample(1800.0));
    assert_eq!(app.editor_lines(), 7, "no supera el máximo visible");

    // En el tope el exceso se absorbe: invertir la marcha responde tras
    // media línea en lugar de obligar a deshacer todo el recorrido sobrante.
    send(&mut app, sample(1786.0));
    assert_eq!(app.editor_lines(), 6);
    send(&mut app, sample(1800.0));
    assert_eq!(app.editor_lines(), 7);

    // Un arrastre amplio hacia arriba llega al mínimo de una línea.
    send(&mut app, sample(100.0));
    assert_eq!(app.editor_lines(), 1);
    send(&mut app, sample(50.0));
    assert_eq!(app.editor_lines(), 1, "no baja de una línea visible");
    send(&mut app, sample(64.0));
    assert_eq!(
        app.editor_lines(),
        2,
        "en el mínimo también se invierte pronto"
    );

    // Soltar termina el arrastre: las muestras posteriores se ignoran.
    finish_drag(&mut app);
    assert!(
        app.editor_bar_hovered(),
        "sin un mensaje de salida el puntero sigue sobre la barra"
    );
    send(&mut app, Message::EditorBarHover(false));
    assert!(!app.editor_bar_hovered());
    send(&mut app, sample(100.0));
    send(&mut app, sample(1800.0));
    assert_eq!(app.editor_lines(), 2);

    // Volver a pulsar empieza de cero: la referencia se toma en la primera
    // muestra del nuevo arrastre, no en la del anterior.
    press_bar(&mut app, 400.0);
    send(&mut app, sample(387.0));
    assert_eq!(app.editor_lines(), 2, "13 px no alcanzan media línea");
    send(&mut app, sample(373.0));
    assert_eq!(app.editor_lines(), 1, "27 px hacia arriba quitan una línea");
    finish_drag(&mut app);

    // Las muestras que indican botón suelto o fallo de lectura cancelan el
    // arrastre aunque no haya llegado el mensaje de soltar.
    press_bar(&mut app, 400.0);
    send(
        &mut app,
        Message::EditorResizeSample(Some(PointerSample {
            x: 0.0,
            y: 100.0,
            primary_pressed: false,
        })),
    );
    assert!(!app.is_resizing_editor());
    assert_eq!(app.editor_lines(), 1);
    send(&mut app, sample(100.0));
    assert_eq!(app.editor_lines(), 1);

    press_bar(&mut app, 400.0);
    send(&mut app, Message::EditorResizeSample(None));
    assert!(!app.is_resizing_editor());
    send(&mut app, sample(100.0));
    assert_eq!(app.editor_lines(), 1);

    // El paso es de 27 px por línea: un recorrido continuo hacia abajo de tres
    // líneas.
    press_bar(&mut app, 500.0);
    for step in 1..=81_u16 {
        send(&mut app, sample(500.0 + f32::from(step)));
    }
    finish_drag(&mut app);
    assert_eq!(app.editor_lines(), 4, "1 línea inicial + 81 px / 27 px");
}

#[test]
fn intro_y_pegado_multilinea_hacen_crecer_el_editor_y_mantienen_el_calculo() {
    let mut app = App::new();
    insert(&mut app, "1+2");
    assert_eq!(app.editor_lines(), 1);
    assert_eq!(app.result_text(), Some("3"));

    // Intro al final abre una segunda línea visible aunque la expresión
    // lógica todavía no tenga contenido en ella.
    send(&mut app, Message::Editor(Action::Edit(Edit::Enter)));
    assert_eq!(app.editor_lines(), 2);
    assert_eq!(app.expression(), "1+2");

    insert(&mut app, "*3");
    assert_eq!(app.expression(), "1+2\n*3");
    assert_eq!(app.result_text(), Some("7"));
    assert_eq!(app.editor_lines(), 2);

    // Reducir el alto con la barra no borra ni modifica el texto.
    shrink_to_one_line(&mut app);
    assert_eq!(app.expression(), "1+2\n*3");
    assert_eq!(app.result_text(), Some("7"));
    send(
        &mut app,
        Message::Editor(Action::Move(iced::widget::text_editor::Motion::Left)),
    );
    assert_eq!(
        app.editor_lines(),
        1,
        "mover el cursor no deshace el alto elegido manualmente"
    );

    // Pegar dos líneas desde una sola visible vuelve a crecer.
    send(&mut app, Message::Clear);
    insert(&mut app, "4+\n5");
    assert_eq!(app.editor_lines(), 2);
    assert_eq!(app.expression(), "4+\n5");
    assert_eq!(app.result_text(), Some("9"));

    // Los saltos vacíos al final también necesitan filas visibles, hasta el
    // tope de siete.
    for _ in 0..20 {
        send(&mut app, Message::Editor(Action::Edit(Edit::Enter)));
    }
    assert_eq!(app.editor_lines(), 7);
}

#[test]
fn restaurar_una_expresion_multilinea_ajusta_el_alto_y_el_cambio_de_pestana_lo_respeta() {
    let mut source = App::new();
    insert(&mut source, "6*\n7");
    assert_eq!(source.editor_lines(), 2);
    assert_eq!(source.result_text(), Some("42"));

    let snapshot = source.snapshot();
    let mut restored = App::new();
    restored.set_remember(RememberOptions {
        angle: true,
        numeral_system: true,
        expression: true,
        memory: true,
    });
    restored.restore_persisted(&snapshot);
    assert_eq!(restored.editor_lines(), 2);
    assert_eq!(restored.expression(), "6*\n7");
    assert_eq!(restored.result_text(), Some("42"));

    shrink_to_one_line(&mut restored);
    send(&mut restored, Message::SelectCalculator(1));
    assert_eq!(restored.editor_lines(), 1);
    send(&mut restored, Message::SelectCalculator(0));
    assert_eq!(
        restored.editor_lines(),
        1,
        "cambiar de pestaña no deshace el alto elegido manualmente"
    );
    grow_one_line(&mut restored);
    send(&mut restored, Message::SelectCalculator(1));
    assert_eq!(restored.editor_lines(), 2);
}

#[test]
fn acciones_de_ventana_no_escriben_archivos_de_sesion_o_ajustes() {
    let session = temporary_path("ventana-sesion");
    let settings = temporary_path("ventana-ajustes");
    let mut app = App::new();
    app.set_storage_path(Some(session.clone()));
    app.set_settings_path(Some(settings.clone()));

    for message in [
        Message::EditorBarHover(true),
        Message::BeginEditorResize,
        sample(700.0),
        sample(727.0),
        Message::EndEditorResize,
        Message::EditorBarHover(false),
        Message::WindowHandleReady(0),
        Message::BeginWindowDrag,
        Message::MinimizeWindow,
        Message::CloseWindow,
    ] {
        send(&mut app, message);
        assert!(!session.exists());
        assert!(!settings.exists());
    }
    assert_eq!(
        app.editor_lines(),
        2,
        "el arrastre sí cambió el alto visible"
    );

    send(&mut app, Message::ToggleAlwaysOnTop);
    assert!(app.always_on_top());
    assert_eq!(app.editor_lines(), 2);
    assert!(
        session.exists(),
        "la sesión sí se guarda al cambiar estado propio"
    );
    assert!(
        settings.exists(),
        "el ajuste de siempre encima sí se persiste"
    );

    let _ = std::fs::remove_file(session);
    let _ = std::fs::remove_file(settings);
}

#[test]
fn escribir_hasta_el_borde_derecho_crece_la_ventana_y_borrar_la_encoge() {
    let mut app = App::new();
    assert_eq!(app.editor_rows(), 1);
    assert_eq!(app.editor_lines(), 1);

    // Sin saltos de línea: al llegar al borde derecho el texto se ajusta en
    // una segunda fila y la ventana crece con él.
    fill_rows(&mut app, 2);
    assert_eq!(app.editor_lines(), 2);
    assert!(!app.expression().contains('\n'));
    assert_eq!(app.editor_font_size(), 23.0);
    assert!(!app.editor_needs_scroll());

    fill_rows(&mut app, 3);
    assert_eq!(app.editor_lines(), 3);
    assert!(!app.editor_needs_scroll());

    // Borrar caracteres hace decrecer la ventana: las filas se recalculan en
    // cada edición, no solo al crecer.
    while app.editor_rows() > 1 {
        backspace(&mut app);
    }
    assert_ne!(app.expression(), "");
    assert_eq!(app.editor_lines(), 1);

    // Los saltos de línea explícitos y las filas vacías finales también
    // cuentan; Intro al final abre una segunda fila visible aunque la
    // expresión lógica no cambie.
    send(&mut app, Message::Clear);
    insert(&mut app, "1+2");
    send(&mut app, Message::Editor(Action::Edit(Edit::Enter)));
    assert_eq!(app.editor_rows(), 2);
    assert_eq!(app.editor_lines(), 2);
    send(
        &mut app,
        Message::Editor(Action::Move(
            iced::widget::text_editor::Motion::DocumentStart,
        )),
    );
    assert_eq!(app.editor_rows(), 2);
    assert_eq!(app.editor_lines(), 2);
    send(
        &mut app,
        Message::Editor(Action::Move(iced::widget::text_editor::Motion::DocumentEnd)),
    );
    backspace(&mut app);
    assert_eq!(app.editor_lines(), 1);

    // Pegar un bloque largo tampoco necesita saltos explícitos para crecer.
    send(&mut app, Message::Clear);
    paste(&mut app, &"1234567890".repeat(15));
    assert!(app.editor_rows() >= 4);
    assert_eq!(app.editor_lines(), app.editor_rows().min(7));
}

#[test]
fn doble_clic_en_la_barra_alterna_una_fila_y_las_necesarias_hasta_siete() {
    let mut app = App::new();
    fill_rows(&mut app, 3);
    assert_eq!(app.editor_lines(), 3);

    double_click_bar(&mut app);
    assert_eq!(app.editor_lines(), 1);
    assert_eq!(app.editor_rows(), 3);
    assert!(app.editor_needs_scroll());

    // Plegado a una fila, seguir escribiendo no lo despliega: es el modo
    // compacto elegido con el doble clic.
    send(&mut app, Message::Editor(Action::Edit(Edit::Insert('1'))));
    assert_eq!(app.editor_lines(), 1);

    double_click_bar(&mut app);
    assert_eq!(app.editor_lines(), app.editor_rows());
    assert_eq!(app.editor_lines(), 3);
    assert!(!app.editor_needs_scroll());

    // Con más de siete filas necesarias el tope es siete en ambos sentidos.
    fill_rows(&mut app, 12);
    assert_eq!(app.editor_lines(), 7);
    double_click_bar(&mut app);
    assert_eq!(app.editor_lines(), 1);
    double_click_bar(&mut app);
    assert_eq!(app.editor_lines(), 7);

    // Tras un arrastre manual a dos filas, el doble clic pliega a una y
    // despliega a las filas necesarias (siete), no a las dos manuales.
    press_bar(&mut app, 400.0);
    send(&mut app, sample(265.0));
    finish_drag(&mut app);
    assert_eq!(app.editor_lines(), 2);
    double_click_bar(&mut app);
    assert_eq!(app.editor_lines(), 1);
    double_click_bar(&mut app);
    assert_eq!(app.editor_lines(), 7);
}

#[test]
fn un_arrastre_no_se_confunde_con_doble_clic() {
    let mut app = App::new();
    send(&mut app, Message::EditorBarHover(false));
    send(&mut app, Message::BeginEditorResize);
    send(&mut app, sample(400.0));
    send(&mut app, sample(500.0));
    let dragged_lines = app.editor_lines();
    assert!(dragged_lines > 1);
    finish_drag(&mut app);

    // Pulsación inmediatamente posterior a un arrastre: no es un doble clic,
    // vuelve a empezar un arrastre con la altura actual.
    send(&mut app, Message::BeginEditorResize);
    assert!(app.is_resizing_editor());
    assert_eq!(app.editor_lines(), dragged_lines);
    send(&mut app, Message::EndEditorResize);
}

#[test]
fn mas_de_siete_filas_muestra_barra_y_ofrece_escalar_el_texto() {
    let mut app = App::new();
    // Con pocas filas la alternativa no se ofrece y no se puede activar.
    send(&mut app, Message::ToggleEditorFitText);
    assert!(!app.editor_fit_text_enabled());
    fill_rows(&mut app, 4);
    assert!(!app.editor_fit_option_visible());
    assert!(!app.editor_needs_scroll());

    fill_rows(&mut app, 12);
    assert_eq!(app.editor_normal_rows(), 12);
    assert_eq!(app.editor_rows(), 12);
    assert_eq!(app.editor_lines(), 7);
    assert_eq!(app.editor_font_size(), 23.0);
    assert!(app.editor_fit_option_visible());
    assert!(app.editor_needs_scroll());

    // La alternativa reduce la letra: el texto cabe en siete filas, la
    // ventana se ajusta a las filas necesarias y no hace falta desplazar.
    send(&mut app, Message::ToggleEditorFitText);
    assert!(app.editor_fit_text_enabled());
    let fitted = app.editor_font_size();
    assert!(fitted < 23.0);
    assert!(app.editor_rows() <= 7);
    assert!(app.editor_rows() < app.editor_normal_rows());
    assert_eq!(app.editor_lines(), app.editor_rows());
    assert!(!app.editor_needs_scroll());
    assert!(
        app.editor_fit_option_visible(),
        "la alternativa sigue visible para poder desactivarla"
    );

    // Al seguir escribiendo la letra se reajusta y nunca se superan 7 filas.
    for _ in 0..80 {
        send(&mut app, Message::Editor(Action::Edit(Edit::Insert('1'))));
        assert!(app.editor_rows() <= 7);
        assert!(app.editor_lines() <= 7);
        assert!(!app.editor_needs_scroll());
    }
    assert!(app.editor_font_size() <= fitted + 0.001);
    assert!(app.editor_font_size() < fitted);

    // Al vaciar el texto vuelve la letra normal; la opción sigue visible
    // mientras está activa y se oculta al desactivarla.
    send(&mut app, Message::Clear);
    assert_eq!(app.editor_font_size(), 23.0);
    assert_eq!(app.editor_rows(), 1);
    assert_eq!(app.editor_lines(), 1);
    assert!(app.editor_fit_text_enabled());
    assert!(app.editor_fit_option_visible());
    send(&mut app, Message::ToggleEditorFitText);
    assert!(!app.editor_fit_text_enabled());
    assert!(!app.editor_fit_option_visible());

    // Sin escalado, un texto largo vuelve a mostrar la necesidad de desplazar.
    fill_rows(&mut app, 12);
    assert!(app.editor_normal_rows() > 7);
    assert_eq!(app.editor_rows(), app.editor_normal_rows());
    assert_eq!(app.editor_font_size(), 23.0);
    assert_eq!(app.editor_lines(), 7);
    assert!(app.editor_needs_scroll());
    assert!(app.editor_fit_option_visible());
}

#[test]
fn la_barra_de_desplazamiento_sigue_al_cursor_y_respeta_el_rango() {
    let mut app = App::new();
    fill_rows(&mut app, 12);
    assert!(app.editor_needs_scroll());
    let viewport = 29.0 + line_pixels(app.editor_lines()) - 27.0;
    let max_scroll = line_pixels(app.editor_rows()) - viewport;
    assert!(max_scroll > 81.0);
    assert!(
        app.editor_scroll_offset() > 0.0,
        "al escribir al final el cursor queda a la vista"
    );
    assert!(app.editor_scroll_offset() <= max_scroll + 0.01);

    // Llevar el cursor al inicio sube el desplazamiento hasta cero.
    send(
        &mut app,
        Message::Editor(Action::Move(
            iced::widget::text_editor::Motion::DocumentStart,
        )),
    );
    assert_eq!(app.editor_scroll_offset(), 0.0);

    // La rueda (Action::Scroll) mueve la vista sin mover el cursor.
    send(&mut app, Message::Editor(Action::Scroll { lines: 3 }));
    assert!((app.editor_scroll_offset() - 81.0).abs() < 0.01);
    send(&mut app, Message::Editor(Action::Scroll { lines: 10_000 }));
    assert!((app.editor_scroll_offset() - max_scroll).abs() < 0.01);
    send(&mut app, Message::Editor(Action::Scroll { lines: -10_000 }));
    assert_eq!(app.editor_scroll_offset(), 0.0);

    // Volver al final con el teclado acerca otra vez el cursor a la vista.
    send(
        &mut app,
        Message::Editor(Action::Move(iced::widget::text_editor::Motion::DocumentEnd)),
    );
    assert!((app.editor_scroll_offset() - max_scroll).abs() < 0.01);

    // La lista informa de su desplazamiento absoluto (rueda sobre la barra o
    // arrastre del deslizador) y el estado lo recuerda.
    send(&mut app, Message::EditorScrolled(13.0));
    assert_eq!(app.editor_scroll_offset(), 13.0);

    // Con el texto plegado a una fila la rueda se limita a ese nuevo rango.
    double_click_bar(&mut app);
    assert_eq!(app.editor_lines(), 1);
    let collapsed_viewport = 29.0;
    let collapsed_max = line_pixels(app.editor_rows()) - collapsed_viewport;
    send(&mut app, Message::Editor(Action::Scroll { lines: -10_000 }));
    assert_eq!(app.editor_scroll_offset(), 0.0);
    send(&mut app, Message::Editor(Action::Scroll { lines: 10_000 }));
    assert!((app.editor_scroll_offset() - collapsed_max).abs() < 0.01);
}

#[test]
fn desplazar_y_alternar_la_escala_no_escriben_archivos_de_sesion_o_ajustes() {
    let session = temporary_path("editor-sesion");
    let settings = temporary_path("editor-ajustes");
    let mut app = App::new();
    fill_rows(&mut app, 12);
    app.set_storage_path(Some(session.clone()));
    app.set_settings_path(Some(settings.clone()));

    for message in [
        Message::Editor(Action::Scroll { lines: 2 }),
        Message::EditorScrolled(27.0),
        Message::ToggleEditorFitText,
        Message::EditorScrolled(0.0),
    ] {
        assert_shortcut_does_not_write(&mut app, &session, &settings, message);
    }
    assert!(app.editor_fit_text_enabled());
    let _ = std::fs::remove_file(session);
    let _ = std::fs::remove_file(settings);
}
