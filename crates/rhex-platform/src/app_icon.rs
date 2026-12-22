//! Icono propio de la aplicación (D‑059).
//!
//! El icono se incrusta en el ejecutable como recurso `ICON` con id 1 desde
//! los `build.rs` de `rhex-app` y `rhex-platform`. Aquí se carga a los tamaños
//! que pide Windows según el DPI y se aplica a la ventana con `WM_SETICON`; la
//! bandeja lo carga como icono pequeño. Si el recurso falta (por ejemplo en un
//! binario de prueba sin recursos), no se sustituye nada y la bandeja conserva
//! el icono genérico del sistema.

use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicIsize, AtomicU32, Ordering};
use winapi::shared::minwindef::{LPARAM, LRESULT, UINT, WPARAM};
use winapi::shared::windef::{HICON, HWND};
use winapi::um::libloaderapi::GetModuleHandleW;
use winapi::um::winuser::{
    CallWindowProcW, DefWindowProcW, DestroyIcon, GetDpiForWindow, GetSystemMetrics,
    GetSystemMetricsForDpi, LoadImageW, SendMessageW, SetWindowLongPtrW, GWLP_WNDPROC, ICON_BIG,
    ICON_SMALL, IMAGE_ICON, LR_DEFAULTCOLOR, MAKEINTRESOURCEW, SM_CXICON, SM_CXSMICON, SM_CYICON,
    SM_CYSMICON, WM_DPICHANGED, WM_SETICON, WNDPROC,
};

/// Identificador del recurso `ICON` incrustado en el ejecutable.
pub(crate) const APP_ICON_RESOURCE_ID: u16 = 1;

static OLD_WNDPROC: AtomicIsize = AtomicIsize::new(0);
static BIG_ICON: AtomicIsize = AtomicIsize::new(0);
static SMALL_ICON: AtomicIsize = AtomicIsize::new(0);
static APPLIED_DPI: AtomicU32 = AtomicU32::new(0);

const fn normalized_dpi(dpi: u32) -> u32 {
    if dpi == 0 {
        96
    } else {
        dpi
    }
}

/// DPI actual de una ventana viva; 0 de Win32 se trata como 96.
pub(crate) fn window_dpi(hwnd: HWND) -> u32 {
    // SAFETY: GetDpiForWindow acepta cualquier HWND válido y devuelve 0 si no
    // puede consultarse, sin retener punteros.
    normalized_dpi(unsafe { GetDpiForWindow(hwnd) })
}

/// Tamaño en píxeles físicos del icono grande o pequeño para un DPI.
fn icon_metrics(dpi: u32, small: bool) -> (i32, i32) {
    let dpi = normalized_dpi(dpi);
    let (cx, cy) = if small {
        (SM_CXSMICON, SM_CYSMICON)
    } else {
        (SM_CXICON, SM_CYICON)
    };
    // SAFETY: GetSystemMetricsForDpi no retiene punteros y devuelve el tamaño
    // escalado para el DPI indicado (Windows 10 1607 o posterior).
    let (width, height) = unsafe {
        (
            GetSystemMetricsForDpi(cx, dpi),
            GetSystemMetricsForDpi(cy, dpi),
        )
    };
    if width > 0 && height > 0 {
        return (width, height);
    }
    // SAFETY: consulta de solo lectura del tamaño del icono del sistema.
    let (width, height) = unsafe { (GetSystemMetrics(cx), GetSystemMetrics(cy)) };
    if width > 0 && height > 0 {
        (width, height)
    } else if small {
        (16, 16)
    } else {
        (32, 32)
    }
}

fn load_resource_icon(width: i32, height: i32) -> HICON {
    if width <= 0 || height <= 0 {
        return null_mut();
    }
    // SAFETY: GetModuleHandleW(NULL) devuelve el módulo del ejecutable actual
    // (donde están los recursos propios) o NULL si no puede obtenerse.
    let instance = unsafe { GetModuleHandleW(null()) };
    if instance.is_null() {
        return null_mut();
    }
    let resource = MAKEINTRESOURCEW(APP_ICON_RESOURCE_ID).cast_const();
    // SAFETY: el nombre es el id entero 1 incrustado por el build script; si
    // el recurso no existe, LoadImageW devuelve NULL sin efectos laterales.
    unsafe {
        LoadImageW(
            instance,
            resource,
            IMAGE_ICON,
            width,
            height,
            LR_DEFAULTCOLOR,
        ) as HICON
    }
}

/// Carga el icono propio del ejecutable al tamaño de sistema para un DPI.
///
/// Lo usa la bandeja; el llamador es dueño del `HICON` devuelto y debe
/// liberarlo con `DestroyIcon` cuando deje de utilizarlo. Devuelve un puntero
/// nulo si el recurso no está disponible en el binario actual.
pub(crate) fn load_app_icon_for_dpi(dpi: u32, small: bool) -> HICON {
    let (width, height) = icon_metrics(dpi, small);
    load_resource_icon(width, height)
}

fn destroy_icon(icon: HICON) {
    if icon.is_null() {
        return;
    }
    // SAFETY: el HICON procede de LoadImageW (no es compartido ni del
    // sistema) y solo se destruye una vez, después de dejar de usarse.
    unsafe {
        DestroyIcon(icon);
    }
}

fn send_icons(hwnd: HWND, big: HICON, small: HICON) {
    // SAFETY: `hwnd` es la ventana viva del llamador; WM_SETICON solo guarda
    // los identificadores de icono en la ventana y no toma propiedad de ellos.
    unsafe {
        SendMessageW(hwnd, WM_SETICON, ICON_BIG as WPARAM, big as LPARAM);
        SendMessageW(hwnd, WM_SETICON, ICON_SMALL as WPARAM, small as LPARAM);
    }
}

fn apply_icons_for_dpi(hwnd: HWND, dpi: u32) -> bool {
    let dpi = normalized_dpi(dpi);
    let applied = APPLIED_DPI.load(Ordering::Acquire);
    let existing_big = BIG_ICON.load(Ordering::Acquire);
    let existing_small = SMALL_ICON.load(Ordering::Acquire);
    if applied == dpi && existing_big != 0 && existing_small != 0 {
        // Winit pudo reemplazar el icono pequeño al crearse la ventana; se
        // vuelven a fijar los handles propios sin recargarlos.
        send_icons(hwnd, existing_big as HICON, existing_small as HICON);
        return true;
    }
    let big = load_app_icon_for_dpi(dpi, false);
    let small = load_app_icon_for_dpi(dpi, true);
    if big.is_null() || small.is_null() {
        destroy_icon(big);
        destroy_icon(small);
        return false;
    }
    send_icons(hwnd, big, small);
    let previous_big = BIG_ICON.swap(big as isize, Ordering::AcqRel);
    let previous_small = SMALL_ICON.swap(small as isize, Ordering::AcqRel);
    APPLIED_DPI.store(dpi, Ordering::Release);
    if previous_big != 0 {
        destroy_icon(previous_big as HICON);
    }
    if previous_small != 0 {
        destroy_icon(previous_small as HICON);
    }
    true
}

fn install_subclass(hwnd: HWND) {
    if OLD_WNDPROC.load(Ordering::Acquire) != 0 {
        return;
    }
    let new_proc = icon_window_proc as *const () as isize;
    // SAFETY: el HWND pertenece a la ventana principal viva; la subclase
    // reenvía todos los mensajes al procedimiento anterior de la cadena.
    let previous = unsafe { SetWindowLongPtrW(hwnd, GWLP_WNDPROC, new_proc) };
    if previous != 0 {
        OLD_WNDPROC.store(previous, Ordering::Release);
    }
}

/// Aplica el icono propio de la aplicación como icono grande y pequeño.
///
/// Instala una subclase mínima que recarga los iconos al recibir
/// `WM_DPICHANGED` para que no se vean borrosos al cambiar de monitor o de
/// escala. Devuelve `false` si no hay ventana o el binario actual no lleva el
/// recurso `ICON` 1 incrustado (en ese caso no se toca la ventana).
#[must_use]
pub fn apply_app_icon(hwnd: isize) -> bool {
    if hwnd == 0 {
        return false;
    }
    let hwnd = hwnd as HWND;
    install_subclass(hwnd);
    apply_icons_for_dpi(hwnd, window_dpi(hwnd))
}

unsafe extern "system" fn icon_window_proc(
    hwnd: HWND,
    message: UINT,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if message == WM_DPICHANGED {
        // En WM_DPICHANGED el DPI nuevo viaja en la palabra baja de wParam.
        let dpi = u32::try_from(wparam & 0xFFFF).unwrap_or(0);
        let _ = apply_icons_for_dpi(hwnd, dpi);
    }
    let old = OLD_WNDPROC.load(Ordering::Acquire);
    // SAFETY: se reenvía el mensaje al WndProc anterior de la cadena; la firma
    // coincide con WNDPROC y el puntero se guardó al instalar la subclase.
    unsafe {
        if old == 0 {
            DefWindowProcW(hwnd, message, wparam, lparam)
        } else {
            let old_proc: WNDPROC = std::mem::transmute(old);
            CallWindowProcW(old_proc, hwnd, message, wparam, lparam)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::icon_metrics;

    #[test]
    fn los_tamanos_del_icono_siguen_el_dpi() {
        assert_eq!(icon_metrics(96, true), (16, 16));
        assert_eq!(icon_metrics(96, false), (32, 32));
        assert_eq!(icon_metrics(120, true), (20, 20));
        assert_eq!(icon_metrics(144, true), (24, 24));
        assert_eq!(icon_metrics(192, true), (32, 32));
        assert_eq!(icon_metrics(0, true), icon_metrics(96, true));
    }
}
