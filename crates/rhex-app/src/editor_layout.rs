//! Medición del texto del editor de expresiones.
//!
//! El editor de iced usa `cosmic-text` para maquetar el texto con el sistema
//! de fuentes global. Aquí se construye un búfer con los mismos atributos,
//! ancho y estrategia de ajuste que el widget para saber cuántas filas
//! visuales ocupa la operación: la ventana crece o decrece según ese número y
//! la alternativa de escala busca el mayor tamaño de letra que quepa en el
//! máximo de filas.

use iced::advanced::graphics::text::{cosmic_text, font_system};
use iced::widget::text_editor;

/// Tamaño normal del texto de la operación, en píxeles lógicos.
pub(crate) const EDITOR_FONT_SIZE: f32 = 23.0;
/// Tamaño mínimo al que puede reducirse el texto con el escalado automático.
///
/// Es un valor extremo para textos desmesurados; en operaciones normales la
/// búsqueda se detiene mucho antes. `cosmic-text` exige un tamaño positivo.
pub(crate) const MIN_EDITOR_FONT_SIZE: f32 = 0.1;
/// Ancho útil para el texto: 438 px del editor menos 5 px de relleno a la
/// izquierda y 15 px a la derecha. Esos 10 px de más reservan el carril de la
/// barra de desplazamiento para que no tape la operación.
pub(crate) const EDITOR_TEXT_WIDTH: f32 = 418.0;
/// Alto de cada fila del editor. No cambia al escalar el tamaño de la letra.
pub(crate) const EDITOR_LINE_HEIGHT: f32 = 27.0;
/// Filas visibles máximas del editor.
pub(crate) const MAX_EDITOR_LINES: usize = 7;

/// Maqueta una línea de `text` como lo hace el `text_editor` de iced: fuente por omisión,
/// tamaño indicado, alto de línea fijo, ajuste por palabra con reserva a
/// glifos y el ancho útil del editor. El alto se deja sin límite para que se
/// maqueten todas las filas, no solo las visibles.
fn shaped_buffer(text: &str, font_size: f32) -> cosmic_text::Buffer {
    let mut font_system = font_system()
        .write()
        .expect("sistema de fuentes disponible");
    let raw = font_system.raw();
    let metrics = cosmic_text::Metrics::new(font_size, EDITOR_LINE_HEIGHT);
    let mut buffer = cosmic_text::Buffer::new_empty(metrics);
    buffer.set_text(
        raw,
        text,
        cosmic_text::Attrs::new(),
        cosmic_text::Shaping::Advanced,
    );
    buffer.set_wrap(raw, cosmic_text::Wrap::WordOrGlyph);
    buffer.set_size(raw, Some(EDITOR_TEXT_WIDTH), None);
    buffer.shape_until_scroll(raw, false);
    buffer
}

/// Número de filas visuales que ocupa una línea lógica `text` con el tamaño
/// de letra dado. Una línea vacía ocupa una fila.
pub(crate) fn visual_line_count(text: &str, font_size: f32) -> usize {
    let buffer = shaped_buffer(text, font_size);
    buffer.layout_runs().count().max(1)
}

/// Filas visuales de todo el contenido del editor, incluidas las líneas
/// vacías que crea Intro al final. Se mide línea lógica a línea lógica porque
/// el texto del editor puede terminar en salto de línea y `cosmic-text`
/// descartaría esa última línea vacía al reconstruirlo desde una cadena.
pub(crate) fn content_visual_rows(content: &text_editor::Content, font_size: f32) -> usize {
    let mut rows = 0_usize;
    for line in content.lines() {
        rows += visual_line_count(&line, font_size);
    }
    rows.max(1)
}

/// Mayor tamaño de letra, sin superar el normal, con el que el contenido del
/// editor ocupa como mucho `max_lines` filas visuales.
///
/// Si el texto ya cabe con el tamaño normal devuelve `EDITOR_FONT_SIZE`. Si
/// ni siquiera el mínimo de la escala consigue que quepa (textos enormes),
/// devuelve ese mínimo; el editor seguirá mostrando la barra de
/// desplazamiento como respaldo.
pub(crate) fn fit_font_size(content: &text_editor::Content, max_lines: usize) -> f32 {
    if content_visual_rows(content, EDITOR_FONT_SIZE) <= max_lines {
        return EDITOR_FONT_SIZE;
    }
    if content_visual_rows(content, MIN_EDITOR_FONT_SIZE) > max_lines {
        return MIN_EDITOR_FONT_SIZE;
    }
    let mut low = MIN_EDITOR_FONT_SIZE;
    let mut high = EDITOR_FONT_SIZE;
    // 16 iteraciones dejan el resultado a menos de una milésima de píxel.
    for _ in 0..16 {
        let middle = low.midpoint(high);
        if content_visual_rows(content, middle) <= max_lines {
            low = middle;
        } else {
            high = middle;
        }
    }
    low
}

/// Fila visual (contada desde cero y en todo el contenido) del cursor colocado
/// en la línea lógica `line` y el índice de byte `index` que devuelve
/// `text_editor::Content::cursor_position`.
///
/// Se elige la última fila visual de esa línea cuyo primer glifo empieza en o
/// antes del cursor; si el cursor queda al final de la línea, la última fila.
pub(crate) fn caret_visual_row(
    content: &text_editor::Content,
    line: usize,
    index: usize,
    font_size: f32,
) -> usize {
    let mut rows_before = 0_usize;
    for (current_line, text) in content.lines().enumerate() {
        let rows = visual_line_count(&text, font_size);
        if current_line < line {
            rows_before += rows;
            continue;
        }
        if current_line == line {
            let buffer = shaped_buffer(&text, font_size);
            let mut visual_index = 0_usize;
            let mut chosen = None;
            let mut total = 0_usize;
            for run in buffer.layout_runs() {
                let current = visual_index;
                visual_index += 1;
                total = visual_index;
                let start = run.glyphs.first().map_or(0, |glyph| glyph.start);
                if start <= index {
                    chosen = Some(current);
                }
            }
            return rows_before + chosen.unwrap_or_else(|| total.saturating_sub(1));
        }
    }
    rows_before.saturating_sub(1)
}

#[cfg(test)]
mod tests {
    use super::{
        caret_visual_row, content_visual_rows, fit_font_size, visual_line_count, EDITOR_FONT_SIZE,
        MAX_EDITOR_LINES,
    };
    use iced::widget::text_editor;

    #[test]
    fn el_texto_vacio_y_los_saltos_de_linea_cuentan_filas() {
        assert_eq!(visual_line_count("", EDITOR_FONT_SIZE), 1);
        assert_eq!(visual_line_count("1+2", EDITOR_FONT_SIZE), 1);
        let two = text_editor::Content::with_text("1+\n2");
        assert_eq!(content_visual_rows(&two, EDITOR_FONT_SIZE), 2);
        let three = text_editor::Content::with_text("1\n\n3");
        assert_eq!(content_visual_rows(&three, EDITOR_FONT_SIZE), 3);
        // Una línea vacía final cuenta como fila aunque cosmic-text la
        // descarte al reconstruir el texto desde una cadena terminada en \n.
        let mut trailing = text_editor::Content::with_text("1");
        trailing.perform(iced::widget::text_editor::Action::Edit(
            iced::widget::text_editor::Edit::Enter,
        ));
        assert_eq!(trailing.line_count(), 2);
        assert_eq!(content_visual_rows(&trailing, EDITOR_FONT_SIZE), 2);
    }

    #[test]
    fn una_operacion_larga_se_ajusta_en_varias_filas_sin_saltos_explicitos() {
        let long: String = "1234567890".repeat(12);
        let content = text_editor::Content::with_text(&long);
        let rows = content_visual_rows(&content, EDITOR_FONT_SIZE);
        assert!(rows >= 3, "el texto debe ocupar varias filas: {rows}");
        let smaller = content_visual_rows(&content, 12.0);
        assert!(smaller < rows, "reducir la letra debe ocupar menos filas");
    }

    #[test]
    fn la_escala_elige_un_tamano_que_cabe_en_siete_filas_y_es_estable() {
        let long: String = "9876543210".repeat(25);
        let content = text_editor::Content::with_text(&long);
        assert!(content_visual_rows(&content, EDITOR_FONT_SIZE) > MAX_EDITOR_LINES);
        let size = fit_font_size(&content, MAX_EDITOR_LINES);
        assert!(size < EDITOR_FONT_SIZE);
        let rows = content_visual_rows(&content, size);
        assert!(rows <= MAX_EDITOR_LINES, "filas con {size} px: {rows}");
        // Un poco más grande ya no cabe (el resultado es el mayor posible).
        assert!(
            content_visual_rows(&content, size + 0.05) > MAX_EDITOR_LINES,
            "la escala debería ser máxima"
        );
        let short = text_editor::Content::with_text("1+2");
        assert_eq!(fit_font_size(&short, MAX_EDITOR_LINES), EDITOR_FONT_SIZE);
    }

    #[test]
    fn la_fila_del_cursor_tiene_en_cuenta_el_ajuste_visual() {
        let long: String = "1+".repeat(40);
        let content = text_editor::Content::with_text(&long);
        let total = content_visual_rows(&content, EDITOR_FONT_SIZE);
        assert!(total >= 2);
        assert_eq!(caret_visual_row(&content, 0, 0, EDITOR_FONT_SIZE), 0);
        assert_eq!(
            caret_visual_row(&content, 0, long.len(), EDITOR_FONT_SIZE),
            total - 1
        );
        let two = text_editor::Content::with_text("1+2\n3+4");
        assert_eq!(caret_visual_row(&two, 1, 0, EDITOR_FONT_SIZE), 1);
        assert_eq!(caret_visual_row(&two, 1, 3, EDITOR_FONT_SIZE), 1);
    }
}
