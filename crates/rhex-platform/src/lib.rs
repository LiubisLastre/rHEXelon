//! Integraciones Win32 acotadas para rHEXelon.
//!
//! Se expone el centrado inicial y el ajuste del rectángulo exterior de la
//! ventana a los bordes del monitor actual. Las funciones de cálculo de
//! posiciones son puras y se prueban sin ventana.

#![allow(
    clippy::borrow_as_ptr,
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss
)]

use std::mem::size_of;
use winapi::shared::windef::{HWND, POINT, RECT};
use winapi::um::dwmapi::{DwmGetWindowAttribute, DWMWA_EXTENDED_FRAME_BOUNDS};
use winapi::um::winuser::{
    GetAsyncKeyState, GetCursorPos, GetDpiForWindow, GetMonitorInfoW, GetWindowRect,
    MonitorFromWindow, PostMessageW, MONITORINFO, MONITOR_DEFAULTTONEAREST, VK_LBUTTON, WM_CLOSE,
};

mod app_icon;
pub use app_icon::apply_app_icon;

mod tray;
pub use tray::{request_tray_exit, sync_tray_icon};

mod snap;
pub use snap::sync_window_snap;

mod instance;
pub use instance::{
    claim_single_instance, install_single_instance_listener, SingleInstance, SingleInstanceGuard,
};

/// Rectángulo en píxeles físicos.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhysicalBounds {
    /// Borde izquierdo.
    pub left: i32,
    /// Borde superior.
    pub top: i32,
    /// Borde derecho exclusivo.
    pub right: i32,
    /// Borde inferior exclusivo.
    pub bottom: i32,
}

impl PhysicalBounds {
    const fn width(self) -> i32 {
        self.right - self.left
    }

    const fn height(self) -> i32 {
        self.bottom - self.top
    }
}

/// Calcula el nuevo origen exterior si algún borde está dentro del umbral.
///
/// Se usa el área de trabajo del monitor actual (`rcWork`), no la zona bajo la
/// barra de tareas. Si ya está ajustada o ningún borde está cerca, devuelve
/// `None`.
#[must_use]
pub fn snapped_origin(
    window: PhysicalBounds,
    work: PhysicalBounds,
    tolerance: i32,
) -> Option<(i32, i32)> {
    let tolerance = tolerance.max(0);
    let mut x = window.left;
    let mut y = window.top;
    if (window.left - work.left).abs() <= tolerance {
        x = work.left;
    } else if (work.right - window.right).abs() <= tolerance {
        x = work.right - window.width();
    }
    if (window.top - work.top).abs() <= tolerance {
        y = work.top;
    } else if (work.bottom - window.bottom).abs() <= tolerance {
        y = work.bottom - window.height();
    }
    if x == window.left && y == window.top {
        None
    } else {
        Some((x, y))
    }
}

/// Calcula el origen exterior centrado en el rectángulo de un monitor.
///
/// `window` y `monitor` están en píxeles físicos. Devuelve `None` si la ventana
/// ya está centrada. El redondeo del cociente entero deja el centro a menos de
/// un píxel del centro del monitor.
#[must_use]
pub fn centered_origin(window: PhysicalBounds, monitor: PhysicalBounds) -> Option<(i32, i32)> {
    let x = monitor.left + (monitor.width() - window.width()) / 2;
    let y = monitor.top + (monitor.height() - window.height()) / 2;
    if x == window.left && y == window.top {
        None
    } else {
        Some((x, y))
    }
}

/// Calcula el origen exterior al cambiar el tamaño sin sacar la ventana del
/// área de trabajo de su monitor.
///
/// Conserva el borde superior e izquierdo cuando caben. Si al crecer se
/// sobrepasaría el borde inferior o derecho, desplaza solo lo necesario para
/// que el borde opuesto siga visible. Es una operación pura sobre píxeles
/// físicos; `new_size` es (ancho, alto).
#[must_use]
pub fn resized_origin(
    window: PhysicalBounds,
    work: PhysicalBounds,
    new_size: (i32, i32),
) -> (i32, i32) {
    let width = new_size.0.max(1);
    let height = new_size.1.max(1);
    let x = if width >= work.width() {
        work.left
    } else {
        window.left.clamp(work.left, work.right - width)
    };
    let y = if height >= work.height() {
        work.top
    } else {
        window.top.clamp(work.top, work.bottom - height)
    };
    (x, y)
}

/// Calcula en píxeles lógicos el origen para redimensionar la ventana a
/// `width` × `height` conservando el borde superior dentro del área de
/// trabajo: la ventana crece **hacia abajo** desde su borde superior. Si al
/// crecer se saldría por el borde inferior (o el derecho), desplaza solo lo
/// necesario hacia arriba (o la izquierda); nunca mueve la ventana si el nuevo
/// tamaño cabe donde está. Devuelve `None` si no puede consultar la ventana o
/// sus coordenadas no son válidas.
#[must_use]
pub fn position_for_resize(hwnd: isize, width: f32, height: f32) -> Option<(f32, f32)> {
    if hwnd == 0 || !width.is_finite() || !height.is_finite() || width <= 0.0 || height <= 0.0 {
        return None;
    }
    let hwnd = hwnd as HWND;
    let mut rect = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    // SAFETY: `hwnd` pertenece a la ventana viva y `rect` es una estructura
    // válida; Win32 solo escribe en ella.
    if unsafe { GetWindowRect(hwnd, &mut rect) } == 0 {
        return None;
    }
    // SAFETY: la API acepta cualquier HWND y no retiene punteros.
    let monitor = unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) };
    if monitor.is_null() {
        return None;
    }
    // SAFETY: MONITORINFO es POD; cbSize se inicializa antes de la llamada.
    let mut info: MONITORINFO = unsafe { std::mem::zeroed() };
    info.cbSize = u32::try_from(size_of::<MONITORINFO>()).ok()?;
    // SAFETY: `info` es un MONITORINFO válido y la API rellena el área de
    // trabajo del monitor actual.
    if unsafe { GetMonitorInfoW(monitor, &mut info) } == 0 {
        return None;
    }
    // SAFETY: la ventana sigue viva; un DPI 0 se trata como escala 1.
    let dpi = unsafe { GetDpiForWindow(hwnd) };
    let scale = if dpi == 0 { 1.0 } else { dpi as f32 / 96.0 };
    let current = PhysicalBounds {
        left: rect.left,
        top: rect.top,
        right: rect.right,
        bottom: rect.bottom,
    };
    let work = PhysicalBounds {
        left: info.rcWork.left,
        top: info.rcWork.top,
        right: info.rcWork.right,
        bottom: info.rcWork.bottom,
    };
    let new_size = (
        (width * scale).round() as i32,
        (height * scale).round() as i32,
    );
    let (x, y) = resized_origin(current, work, new_size);
    Some((x as f32 / scale, y as f32 / scale))
}

/// Pide el cierre normal de la ventana mediante `WM_CLOSE`.
///
/// Así el botón propio de cerrar conserva la semántica nativa: la bandeja
/// puede ocultar la ventana cuando corresponde y, si no, el cierre llega a
/// iced. Devuelve `false` si no se pudo publicar el mensaje.
#[must_use]
pub fn request_window_close(hwnd: isize) -> bool {
    if hwnd == 0 {
        return false;
    }
    // SAFETY: `hwnd` es la ventana propia viva; WM_CLOSE no retiene punteros.
    unsafe { PostMessageW(hwnd as HWND, WM_CLOSE, 0, 0) != 0 }
}

/// Muestra del puntero tomada con las API nativas.
///
/// Las coordenadas se convierten a píxeles lógicos con el DPI de la ventana,
/// que son las unidades que usa iced para el diseño. `primary_pressed` indica
/// si el botón principal del ratón sigue pulsado en el momento de la muestra.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PointerSample {
    /// Coordenada horizontal lógica en el escritorio virtual.
    pub x: f32,
    /// Coordenada vertical lógica en el escritorio virtual.
    pub y: f32,
    /// El botón principal del ratón está pulsado.
    pub primary_pressed: bool,
}

/// Convierte una coordenada física de pantalla a píxeles lógicos para un DPI.
fn logical_coordinate(physical: i32, dpi: u32) -> f32 {
    let scale = if dpi == 0 { 1.0 } else { dpi as f32 / 96.0 };
    physical as f32 / scale
}

/// Lee la posición del cursor y si el botón principal sigue pulsado.
///
/// El arrastre de la barra de altura del editor necesita coordenadas de
/// pantalla (no relativas a la ventana): al crecer hacia arriba, la ventana se
/// desplaza y las coordenadas locales del cursor dejarían de reflejar cuánto
/// se ha arrastrado. Devuelve `None` si no hay ventana o Win32 no responde.
#[must_use]
pub fn pointer_sample(hwnd: isize) -> Option<PointerSample> {
    if hwnd == 0 {
        return None;
    }
    let mut point = POINT { x: 0, y: 0 };
    // SAFETY: `point` es un POINT válido y Win32 solo escribe en él.
    if unsafe { GetCursorPos(&mut point) } == 0 {
        return None;
    }
    // SAFETY: el llamador pasa el HWND de la ventana viva; GetDpiForWindow no
    // retiene punteros y devuelve 0 si no puede consultarse.
    let dpi = unsafe { GetDpiForWindow(hwnd as HWND) };
    // SAFETY: GetAsyncKeyState no retiene punteros ni exige foco. El bit de
    // orden superior indica que la tecla virtual está pulsada.
    let primary_pressed = unsafe { GetAsyncKeyState(VK_LBUTTON) } < 0;
    Some(PointerSample {
        x: logical_coordinate(point.x, dpi),
        y: logical_coordinate(point.y, dpi),
        primary_pressed,
    })
}

/// Ajusta la ventana al borde más cercano del monitor actual.
///
/// `hwnd` es el identificador nativo devuelto por `iced::window::get_raw_id`
/// en Windows. `tolerance` está en píxeles lógicos. Devuelve la nueva posición
/// exterior en píxeles lógicos, lista para `iced::window::move_to`.
#[must_use]
pub fn snap_to_borders(hwnd: isize, tolerance: f32) -> Option<(f32, f32)> {
    if hwnd == 0 {
        return None;
    }
    let (x, y, scale) = snap_origin_physical(hwnd as HWND, tolerance)?;
    Some((x as f32 / scale, y as f32 / scale))
}

/// Calcula el origen físico ajustado y la escala del monitor de la ventana.
pub(crate) fn snap_origin_physical(hwnd: HWND, tolerance: f32) -> Option<(i32, i32, f32)> {
    if !tolerance.is_finite() {
        return None;
    }
    let mut rect = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    // SAFETY: `hwnd` es un HWND de la ventana iced viva y `rect` apunta a una
    // estructura RECT válida; Win32 solo escribe en ella.
    let rect_ok = unsafe { GetWindowRect(hwnd, &mut rect) } != 0;
    if !rect_ok {
        return None;
    }
    // SAFETY: la ventana sigue viva durante este mensaje; la API acepta
    // cualquier HWND y no retiene el puntero.
    let monitor = unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) };
    if monitor.is_null() {
        return None;
    }
    // MONITORINFO es POD y se inicializa por completo con cbSize + zeroed.
    let mut info: MONITORINFO = unsafe { std::mem::zeroed() };
    info.cbSize = u32::try_from(size_of::<MONITORINFO>()).ok()?;
    // SAFETY: `info` es un MONITORINFO válido con cbSize correcto; Win32
    // rellena rcMonitor/rcWork/dwFlags.
    let monitor_ok = unsafe { GetMonitorInfoW(monitor, &mut info) } != 0;
    if !monitor_ok {
        return None;
    }
    // SAFETY: `hwnd` sigue siendo una ventana viva; GetDpiForWindow no falla
    // de forma fatal y devuelve 0 si no puede consultarse.
    let dpi = unsafe { GetDpiForWindow(hwnd) };
    let scale = if dpi == 0 { 1.0 } else { dpi as f32 / 96.0 };
    let tolerance_physical = (tolerance * scale).round() as i32;
    let outer = PhysicalBounds {
        left: rect.left,
        top: rect.top,
        right: rect.right,
        bottom: rect.bottom,
    };
    let visible = extended_frame_bounds(hwnd).unwrap_or(outer);
    let window = visible;
    let work = PhysicalBounds {
        left: info.rcWork.left,
        top: info.rcWork.top,
        right: info.rcWork.right,
        bottom: info.rcWork.bottom,
    };
    let (visible_x, visible_y) = snapped_origin(window, work, tolerance_physical)?;
    // El rectángulo exterior de Win32 incluye los bordes invisibles de DWM.
    // El usuario percibe el marco extendido: desplazamos el origen exterior
    // por la misma inserción para que el borde visible quede pegado.
    let x = visible_x - (visible.left - outer.left);
    let y = visible_y - (visible.top - outer.top);
    Some((x, y, scale))
}

fn extended_frame_bounds(hwnd: HWND) -> Option<PhysicalBounds> {
    let mut rect = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    // SAFETY: `rect` es un RECT válido; DWM solo escribe en él cuando devuelve
    // S_OK. Si la composición no está disponible se usa el rectángulo exterior.
    let result = unsafe {
        DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            std::ptr::from_mut(&mut rect).cast(),
            u32::try_from(size_of::<RECT>()).ok()?,
        )
    };
    (result == 0 && rect.right > rect.left && rect.bottom > rect.top).then_some(PhysicalBounds {
        left: rect.left,
        top: rect.top,
        right: rect.right,
        bottom: rect.bottom,
    })
}

/// Centra la ventana completa en el monitor actual.
///
/// `hwnd` es el identificador nativo devuelto por `iced::window::get_raw_id`
/// en Windows. Se usa el rectángulo exterior que devuelve Win32 (incluye los
/// bordes invisibles de Windows) y el rectángulo completo del monitor. Devuelve
/// el nuevo origen exterior en píxeles lógicos, listo para
/// `iced::window::move_to`.
#[must_use]
pub fn center_window_on_screen(hwnd: isize) -> Option<(f32, f32)> {
    if hwnd == 0 {
        return None;
    }
    let hwnd = hwnd as HWND;
    let mut rect = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    // SAFETY: `hwnd` es un HWND de la ventana iced viva y `rect` apunta a una
    // estructura RECT válida; Win32 solo escribe en ella.
    let rect_ok = unsafe { GetWindowRect(hwnd, &mut rect) } != 0;
    if !rect_ok {
        return None;
    }
    // SAFETY: la ventana sigue viva durante este mensaje; la API acepta
    // cualquier HWND y no retiene el puntero.
    let monitor = unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) };
    if monitor.is_null() {
        return None;
    }
    // MONITORINFO es POD y se inicializa por completo con cbSize + zeroed.
    let mut info: MONITORINFO = unsafe { std::mem::zeroed() };
    info.cbSize = u32::try_from(size_of::<MONITORINFO>()).ok()?;
    // SAFETY: `info` es un MONITORINFO válido con cbSize correcto; Win32
    // rellena rcMonitor/rcWork/dwFlags.
    let monitor_ok = unsafe { GetMonitorInfoW(monitor, &mut info) } != 0;
    if !monitor_ok {
        return None;
    }
    // SAFETY: `hwnd` sigue siendo una ventana viva; GetDpiForWindow no falla
    // de forma fatal y devuelve 0 si no puede consultarse.
    let dpi = unsafe { GetDpiForWindow(hwnd) };
    let scale = if dpi == 0 { 1.0 } else { dpi as f32 / 96.0 };
    let window = PhysicalBounds {
        left: rect.left,
        top: rect.top,
        right: rect.right,
        bottom: rect.bottom,
    };
    let screen = PhysicalBounds {
        left: info.rcMonitor.left,
        top: info.rcMonitor.top,
        right: info.rcMonitor.right,
        bottom: info.rcMonitor.bottom,
    };
    let (x, y) = centered_origin(window, screen)?;
    Some((x as f32 / scale, y as f32 / scale))
}

#[cfg(test)]
mod tests {
    use super::{
        centered_origin, logical_coordinate, pointer_sample, resized_origin, snapped_origin,
        PhysicalBounds,
    };

    fn bounds(left: i32, top: i32, right: i32, bottom: i32) -> PhysicalBounds {
        PhysicalBounds {
            left,
            top,
            right,
            bottom,
        }
    }

    #[test]
    fn ajusta_cada_borde_y_ignora_lejanos() {
        let work = bounds(0, 0, 1920, 1040);
        let size = (457, 399);
        assert_eq!(
            snapped_origin(bounds(8, 100, 8 + size.0, 100 + size.1), work, 12),
            Some((0, 100))
        );
        assert_eq!(
            snapped_origin(
                bounds(1920 - size.0 - 8, 100, 1920 - 8, 100 + size.1),
                work,
                12
            ),
            Some((1920 - size.0, 100))
        );
        assert_eq!(
            snapped_origin(bounds(100, 9, 100 + size.0, 9 + size.1), work, 12),
            Some((100, 0))
        );
        assert_eq!(
            snapped_origin(
                bounds(100, 1040 - size.1 - 8, 100 + size.0, 1040 - 8),
                work,
                12
            ),
            Some((100, 1040 - size.1))
        );
        assert_eq!(
            snapped_origin(bounds(100, 100, 100 + size.0, 100 + size.1), work, 12),
            None
        );
    }

    #[test]
    fn ya_ajustada_no_genera_movimiento() {
        let work = bounds(0, 0, 1920, 1040);
        assert_eq!(snapped_origin(bounds(0, 0, 457, 399), work, 12), None);
    }

    #[test]
    fn centra_el_exterior_en_el_monitor_actual() {
        let screen = bounds(0, 0, 1920, 1080);
        let window = bounds(733, 357, 733 + 471, 357 + 406);
        assert_eq!(centered_origin(window, screen), Some((724, 337)));

        let centered = bounds(724, 337, 724 + 471, 337 + 406);
        assert_eq!(centered_origin(centered, screen), None);
    }

    #[test]
    fn centra_en_un_monitor_secundario_desplazado() {
        let screen = bounds(1920, 100, 1920 + 2560, 100 + 1440);
        let window = bounds(2100, 200, 2100 + 471, 200 + 406);
        assert_eq!(centered_origin(window, screen), Some((2964, 617)));
    }

    #[test]
    fn al_crecer_junto_al_borde_inferior_conserva_la_parte_visible() {
        let work = bounds(0, 0, 1920, 1040);
        let window = bounds(100, 700, 555, 1106);
        assert_eq!(resized_origin(window, work, (455, 514)), (100, 526));
        assert_eq!(resized_origin(window, work, (455, 400)), (100, 640));
    }

    #[test]
    fn redimensionar_no_desplaza_si_cabe_y_corrige_origenes_fuera_del_area() {
        let work = bounds(0, 0, 1920, 1040);
        let window = bounds(300, 200, 755, 606);
        assert_eq!(resized_origin(window, work, (455, 514)), (300, 200));
        assert_eq!(
            resized_origin(bounds(-50, -80, 405, 326), work, (455, 400)),
            (0, 0)
        );
        assert_eq!(
            resized_origin(window, work, (2500, 1200)),
            (0, 0),
            "si excede el área de trabajo se ancla a su esquina superior izquierda"
        );
    }

    #[test]
    fn el_muestreo_del_puntero_convierte_a_pixeles_logicos_segun_el_dpi() {
        assert_eq!(logical_coordinate(96, 96), 96.0);
        assert_eq!(logical_coordinate(150, 144), 100.0);
        assert_eq!(logical_coordinate(160, 0), 160.0);
        assert_eq!(
            pointer_sample(0),
            None,
            "sin ventana no se consulta el cursor"
        );
    }

    #[test]
    fn crecer_conserva_el_borde_superior_y_crece_hacia_abajo() {
        let work = bounds(0, 0, 1920, 1040);
        let window = bounds(300, 300, 755, 706);
        assert_eq!(
            resized_origin(window, work, (455, 433)),
            (300, 300),
            "al crecer 27 px el origen no se mueve: el borde inferior baja"
        );
        assert_eq!(
            resized_origin(window, work, (455, 379)),
            (300, 300),
            "al encoger el origen no se mueve: el borde inferior sube"
        );
        assert_eq!(
            resized_origin(bounds(300, 900, 755, 1306), work, (455, 433)),
            (300, 607),
            "si al crecer no cabe abajo, se desplaza hacia arriba solo lo necesario"
        );
        assert_eq!(
            resized_origin(bounds(300, 637, 755, 1043), work, (455, 433)),
            (300, 607),
            "con el alto nuevo justo dentro del área, se pega al borde inferior"
        );
        assert_eq!(
            resized_origin(bounds(1800, 300, 2255, 706), work, (455, 433)),
            (1465, 300),
            "el borde derecho se mantiene dentro del área sin tocar el superior"
        );
    }
}
