//! Ajuste nativo al borde más cercano cuando termina un arrastre de ventana.
//!
//! Se instala una subclase Win32 que observa `WM_ENTERSIZEMOVE` y
//! `WM_EXITSIZEMOVE`. Así el ajuste no depende de que iced reciba un evento de
//! ratón después de que Windows haya gestionado el bucle de movimiento de la
//! barra de título.

#![allow(
    clippy::borrow_as_ptr,
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation
)]

use crate::PhysicalBounds;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicIsize, AtomicU32, Ordering};
use winapi::shared::minwindef::{LPARAM, LRESULT, UINT, WPARAM};
use winapi::shared::windef::{HWND, RECT};
use winapi::um::winuser::{
    CallWindowProcW, DefWindowProcW, GetWindowRect, SetWindowLongPtrW, SetWindowPos, GWLP_WNDPROC,
    SWP_NOACTIVATE, SWP_NOOWNERZORDER, SWP_NOSIZE, SWP_NOZORDER, WM_ENTERSIZEMOVE, WM_EXITSIZEMOVE,
    WNDPROC,
};

static OLD_WNDPROC: AtomicIsize = AtomicIsize::new(0);
static ENABLED: AtomicBool = AtomicBool::new(false);
static TOLERANCE_BITS: AtomicU32 = AtomicU32::new(12.0f32.to_bits());
static TRACKING_MOVE: AtomicBool = AtomicBool::new(false);
static START_LEFT: AtomicI32 = AtomicI32::new(0);
static START_TOP: AtomicI32 = AtomicI32::new(0);
static START_RIGHT: AtomicI32 = AtomicI32::new(0);
static START_BOTTOM: AtomicI32 = AtomicI32::new(0);

/// Sincroniza el ajuste nativo con la ventana principal.
///
/// Instala la subclase la primera vez que se activa. Si se desactiva, la
/// subclase permanece pero no mueve la ventana. `tolerance` está en píxeles
/// lógicos. Devuelve `true` si la subclase está instalada.
#[must_use]
pub fn sync_window_snap(hwnd: isize, enabled: bool, tolerance: f32) -> bool {
    if tolerance.is_finite() {
        TOLERANCE_BITS.store(tolerance.max(0.0).to_bits(), Ordering::Release);
    }
    if !enabled {
        ENABLED.store(false, Ordering::Release);
        return OLD_WNDPROC.load(Ordering::Acquire) != 0;
    }
    if hwnd == 0 {
        return false;
    }
    if OLD_WNDPROC.load(Ordering::Acquire) == 0 {
        let new_proc = snap_window_proc as *const () as isize;
        // SAFETY: el HWND es la ventana viva de iced; la subclase reenvía todos
        // los mensajes al WndProc anterior. Solo se instala una vez.
        let previous = unsafe { SetWindowLongPtrW(hwnd as HWND, GWLP_WNDPROC, new_proc) };
        if previous == 0 {
            return false;
        }
        OLD_WNDPROC.store(previous, Ordering::Release);
    }
    ENABLED.store(true, Ordering::Release);
    true
}

const fn origin_changed(start: PhysicalBounds, current: PhysicalBounds) -> bool {
    start.left != current.left || start.top != current.top
}

unsafe extern "system" fn snap_window_proc(
    hwnd: HWND,
    message: UINT,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if message == WM_ENTERSIZEMOVE {
        record_move_start(hwnd);
    }

    let old = OLD_WNDPROC.load(Ordering::Acquire);
    // SAFETY: se reenvía el mensaje al WndProc anterior de la cadena; la firma
    // coincide con WNDPROC y el puntero se guardó al instalar la subclase.
    let result = unsafe {
        if old == 0 {
            DefWindowProcW(hwnd, message, wparam, lparam)
        } else {
            let old_proc: WNDPROC = std::mem::transmute(old);
            CallWindowProcW(old_proc, hwnd, message, wparam, lparam)
        }
    };

    if message == WM_EXITSIZEMOVE && TRACKING_MOVE.swap(false, Ordering::AcqRel) {
        finish_move(hwnd);
    }
    result
}

fn record_move_start(hwnd: HWND) {
    let mut rect = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    // SAFETY: `rect` es una estructura válida; Win32 solo escribe en ella.
    if unsafe { GetWindowRect(hwnd, &mut rect) } != 0 {
        START_LEFT.store(rect.left, Ordering::Relaxed);
        START_TOP.store(rect.top, Ordering::Relaxed);
        START_RIGHT.store(rect.right, Ordering::Relaxed);
        START_BOTTOM.store(rect.bottom, Ordering::Relaxed);
        TRACKING_MOVE.store(true, Ordering::Release);
    }
}

fn finish_move(hwnd: HWND) {
    if !ENABLED.load(Ordering::Acquire) {
        return;
    }
    let mut rect = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    // SAFETY: `rect` es una estructura válida; Win32 solo escribe en ella.
    if unsafe { GetWindowRect(hwnd, &mut rect) } == 0 {
        return;
    }
    let start = PhysicalBounds {
        left: START_LEFT.load(Ordering::Relaxed),
        top: START_TOP.load(Ordering::Relaxed),
        right: START_RIGHT.load(Ordering::Relaxed),
        bottom: START_BOTTOM.load(Ordering::Relaxed),
    };
    let current = PhysicalBounds {
        left: rect.left,
        top: rect.top,
        right: rect.right,
        bottom: rect.bottom,
    };
    if !origin_changed(start, current) {
        return;
    }
    let tolerance = f32::from_bits(TOLERANCE_BITS.load(Ordering::Acquire));
    let Some((x, y, _scale)) = crate::snap_origin_physical(hwnd, tolerance) else {
        return;
    };
    // SAFETY: `hwnd` es la ventana viva que acaba de terminar el arrastre;
    // SetWindowPos solo cambia su posición, sin tamaño, foco ni orden Z.
    unsafe {
        SetWindowPos(
            hwnd,
            null_mut(),
            x,
            y,
            0,
            0,
            SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOOWNERZORDER,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::origin_changed;
    use crate::PhysicalBounds;

    const fn bounds(left: i32, top: i32, right: i32, bottom: i32) -> PhysicalBounds {
        PhysicalBounds {
            left,
            top,
            right,
            bottom,
        }
    }

    #[test]
    fn solo_cuenta_un_cambio_real_de_posicion() {
        let start = bounds(100, 100, 557, 499);
        assert!(!origin_changed(start, start));
        assert!(!origin_changed(start, bounds(100, 100, 570, 499)));
        assert!(origin_changed(start, bounds(101, 100, 558, 499)));
        assert!(origin_changed(start, bounds(100, 101, 557, 500)));
    }
}
