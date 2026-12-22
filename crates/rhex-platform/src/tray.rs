//! Icono de bandeja Win32 y minimizado a bandeja para una única ventana iced.
//!
//! Se instala una subclase mínima en el HWND principal. La subclase solo
//! intercepta el mensaje propio del icono y el tamaño minimizado; el resto de
//! mensajes se reenvía a la ventana original de winit.

#![allow(
    clippy::borrow_as_ptr,
    clippy::cast_possible_wrap,
    clippy::cast_sign_loss,
    clippy::transmute_ptr_to_ref,
    clippy::missing_transmute_annotations
)]

use std::mem::{size_of, transmute};
use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::Mutex;
use winapi::shared::minwindef::{LPARAM, LRESULT, UINT, WPARAM};
use winapi::shared::windef::{HICON, HWND, POINT};
use winapi::um::shellapi::{
    Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY,
    NOTIFYICONDATAW,
};
use winapi::um::winuser::{
    AppendMenuW, CallWindowProcW, CreatePopupMenu, DefWindowProcW, DestroyIcon, DestroyMenu,
    GetCursorPos, LoadIconW, PostMessageW, SetForegroundWindow, SetWindowLongPtrW, ShowWindow,
    TrackPopupMenu, GWLP_WNDPROC, IDI_APPLICATION, MF_STRING, SIZE_MINIMIZED, SW_HIDE, SW_RESTORE,
    SW_SHOW, TPM_NONOTIFY, TPM_RETURNCMD, TPM_RIGHTBUTTON, WM_APP, WM_CLOSE, WM_CONTEXTMENU,
    WM_DPICHANGED, WM_LBUTTONDBLCLK, WM_LBUTTONUP, WM_NULL, WM_QUERYENDSESSION, WM_RBUTTONUP,
    WM_SIZE, WNDPROC,
};

use crate::app_icon::{load_app_icon_for_dpi, window_dpi};

const TRAY_ICON_ID: u32 = 1;
const TRAY_CALLBACK_MESSAGE: u32 = WM_APP + 1;
const MENU_SHOW: u32 = 1;
const MENU_EXIT: u32 = 2;

static OLD_WNDPROC: AtomicIsize = AtomicIsize::new(0);
static ICON_ADDED: AtomicBool = AtomicBool::new(false);
static MINIMIZE_TO_TRAY: AtomicBool = AtomicBool::new(false);
static EXIT_REQUESTED: AtomicBool = AtomicBool::new(false);
/// `HICON` propio que se entregó a la bandeja; se destruye al retirarlo.
static TRAY_ICON_HANDLE: AtomicIsize = AtomicIsize::new(0);
/// Indica si `TRAY_ICON_HANDLE` procede de `LoadImageW` (debe destruirse) o
/// si es el icono genérico compartido del sistema (no debe destruirse).
static TRAY_ICON_OWNED: AtomicBool = AtomicBool::new(false);
/// Etiquetas UTF-16 terminadas en cero del menú contextual, actualizadas al
/// cambiar el idioma de la interfaz.
static TRAY_MENU_LABELS: Mutex<(Vec<u16>, Vec<u16>)> = Mutex::new((Vec::new(), Vec::new()));

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TrayCallbackAction {
    None,
    Restore,
    ContextMenu,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TrayMenuAction {
    None,
    Show,
    Exit,
}

const fn callback_action(event: u32) -> TrayCallbackAction {
    match event {
        WM_LBUTTONUP | WM_LBUTTONDBLCLK => TrayCallbackAction::Restore,
        WM_RBUTTONUP | WM_CONTEXTMENU => TrayCallbackAction::ContextMenu,
        _ => TrayCallbackAction::None,
    }
}

const fn menu_action(command: u32) -> TrayMenuAction {
    match command {
        MENU_SHOW => TrayMenuAction::Show,
        MENU_EXIT => TrayMenuAction::Exit,
        _ => TrayMenuAction::None,
    }
}

/// Cierra la aplicación sin que la bandeja intercepte el cierre.
///
/// Debe llamarse antes de pedir el cierre normal de la ventana cuando «Salir»
/// sea una orden explícita del usuario. La siguiente orden de cierre llega al
/// `WndProc` original de winit; la bandeja no la convierte en ocultarse.
pub fn request_tray_exit() {
    EXIT_REQUESTED.store(true, Ordering::Release);
}

const fn should_hide_on_close(icon_registered: bool, exit_requested: bool) -> bool {
    icon_registered && !exit_requested
}

/// Sincroniza el icono de bandeja y la preferencia de minimizado.
///
/// Devuelve `false` si no se pudo registrar el icono o no hay ventana. Si
/// `active` es falso, quita el icono y no oculta futuras minimizaciones.
/// `minimize_to_tray` solo tiene efecto mientras el icono esté activo.
#[must_use]
pub fn sync_tray_icon(
    hwnd: isize,
    active: bool,
    minimize_to_tray: bool,
    show_label: &str,
    exit_label: &str,
) -> bool {
    if let Ok(mut labels) = TRAY_MENU_LABELS.lock() {
        *labels = (wide_menu_label(show_label), wide_menu_label(exit_label));
    }
    if hwnd == 0 {
        return false;
    }
    MINIMIZE_TO_TRAY.store(minimize_to_tray, Ordering::Release);
    let hwnd = hwnd as HWND;
    if !active {
        if ICON_ADDED.swap(false, Ordering::AcqRel) {
            remove_tray_icon(hwnd);
        }
        return true;
    }
    if OLD_WNDPROC.load(Ordering::Acquire) == 0 {
        // SAFETY: el HWND pertenece a la ventana viva de iced; la subclase
        // reenvía todos los mensajes a la ventana original de winit.
        let new_proc = tray_window_proc as *const () as isize;
        let previous = unsafe { SetWindowLongPtrW(hwnd, GWLP_WNDPROC, new_proc) };
        if previous == 0 {
            return false;
        }
        OLD_WNDPROC.store(previous, Ordering::Release);
    }
    if ICON_ADDED.load(Ordering::Acquire) {
        return true;
    }
    add_tray_icon(hwnd)
}

fn wide_menu_label(label: &str) -> Vec<u16> {
    label.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Devuelve el icono de bandeja y si es propio (debe destruirse al retirarlo).
///
/// Se usa el icono de la aplicación cargado al tamaño pequeño del DPI; si el
/// ejecutable no lleva el recurso, se conserva el icono genérico del sistema.
fn tray_icon_for_dpi(dpi: u32) -> (HICON, bool) {
    let icon = load_app_icon_for_dpi(dpi, true);
    if !icon.is_null() {
        return (icon, true);
    }
    // SAFETY: LoadIconW(NULL, IDI_APPLICATION) carga el icono genérico
    // compartido del sistema; no se destruye porque pertenece al sistema.
    let fallback = unsafe { LoadIconW(null_mut(), IDI_APPLICATION) };
    (fallback, false)
}

fn notify_data(hwnd: HWND, icon: HICON) -> NOTIFYICONDATAW {
    // SAFETY: NOTIFYICONDATAW es POD y zeroed es un estado válido inicial.
    let mut data: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
    data.cbSize = u32::try_from(size_of::<NOTIFYICONDATAW>()).unwrap_or(0);
    data.hWnd = hwnd;
    data.uID = TRAY_ICON_ID;
    data.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    data.uCallbackMessage = TRAY_CALLBACK_MESSAGE;
    data.hIcon = icon;
    let tip: Vec<u16> = "rHEXelon".encode_utf16().collect();
    for (slot, character) in data.szTip.iter_mut().zip(tip) {
        *slot = character;
    }
    data
}

fn add_tray_icon(hwnd: HWND) -> bool {
    let (icon, owned) = tray_icon_for_dpi(window_dpi(hwnd));
    let mut data = notify_data(hwnd, icon);
    // SAFETY: `data` es un NOTIFYICONDATAW válido con cbSize y el HWND actual.
    let added = unsafe { Shell_NotifyIconW(NIM_ADD, &mut data) } != 0;
    if added {
        TRAY_ICON_HANDLE.store(icon as isize, Ordering::Release);
        TRAY_ICON_OWNED.store(owned, Ordering::Release);
        ICON_ADDED.store(true, Ordering::Release);
    } else if owned {
        // SAFETY: el HICON se cargó con LoadImageW y no llegó a registrarse.
        unsafe {
            DestroyIcon(icon);
        }
    }
    added
}

fn release_tray_icon() {
    let handle = TRAY_ICON_HANDLE.swap(0, Ordering::AcqRel);
    let owned = TRAY_ICON_OWNED.swap(false, Ordering::AcqRel);
    if handle != 0 && owned {
        // SAFETY: el HICON procede de LoadImageW y ya no está registrado en
        // la bandeja ni se usará de nuevo.
        unsafe {
            DestroyIcon(handle as HICON);
        }
    }
}

fn remove_tray_icon(hwnd: HWND) {
    // SAFETY: se elimina el icono propio ya registrado con el mismo HWND y
    // uID; la estructura solo necesita esos campos.
    unsafe {
        let mut data: NOTIFYICONDATAW = std::mem::zeroed();
        data.cbSize = u32::try_from(size_of::<NOTIFYICONDATAW>()).unwrap_or(0);
        data.hWnd = hwnd;
        data.uID = TRAY_ICON_ID;
        let _ = Shell_NotifyIconW(NIM_DELETE, &mut data);
    }
    release_tray_icon();
}

/// Sustituye el icono registrado por el tamaño pequeño del DPI nuevo.
fn refresh_tray_icon(hwnd: HWND, dpi: u32) {
    if !ICON_ADDED.load(Ordering::Acquire) {
        return;
    }
    let dpi = if dpi == 0 { window_dpi(hwnd) } else { dpi };
    let (icon, owned) = tray_icon_for_dpi(dpi);
    // SAFETY: NOTIFYICONDATAW es POD; NIM_MODIFY solo lee los campos
    // inicializados (cbSize, hWnd, uID, uFlags y hIcon).
    let mut data: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
    data.cbSize = u32::try_from(size_of::<NOTIFYICONDATAW>()).unwrap_or(0);
    data.hWnd = hwnd;
    data.uID = TRAY_ICON_ID;
    data.uFlags = NIF_ICON;
    data.hIcon = icon;
    // SAFETY: el icono existente con ese HWND y uID se actualiza en su sitio.
    let modified = unsafe { Shell_NotifyIconW(NIM_MODIFY, &mut data) } != 0;
    if modified {
        let previous = TRAY_ICON_HANDLE.swap(icon as isize, Ordering::AcqRel);
        let previous_owned = TRAY_ICON_OWNED.swap(owned, Ordering::AcqRel);
        if previous != 0 && previous_owned {
            // SAFETY: la bandeja ya usa el icono nuevo; el anterior es propio
            // y se puede liberar.
            unsafe {
                DestroyIcon(previous as HICON);
            }
        }
    } else if owned {
        // SAFETY: el icono nuevo no llegó a registrarse y es propio.
        unsafe {
            DestroyIcon(icon);
        }
    }
}

unsafe extern "system" fn tray_window_proc(
    hwnd: HWND,
    message: UINT,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if message == WM_DPICHANGED && ICON_ADDED.load(Ordering::Acquire) {
        let dpi = u32::try_from(wparam & 0xFFFF).unwrap_or(0);
        refresh_tray_icon(hwnd, dpi);
    }
    if message == TRAY_CALLBACK_MESSAGE {
        // En la notificación clásica el evento viaja en lParam. Se toma el
        // WORD bajo para tolerar también versiones que añaden el id del icono.
        let event = (lparam as u32) & 0xFFFF;
        match callback_action(event) {
            TrayCallbackAction::Restore => {
                restore_window(hwnd);
            }
            TrayCallbackAction::ContextMenu => {
                show_context_menu(hwnd);
            }
            TrayCallbackAction::None => {}
        }
        return 0;
    }
    if message == WM_QUERYENDSESSION {
        // Windows está terminando la sesión: el cierre posterior no debe
        // quedar oculto en la bandeja.
        request_tray_exit();
    }
    if message == WM_CLOSE {
        let icon_registered = ICON_ADDED.load(Ordering::Acquire);
        let exit_requested = if icon_registered {
            EXIT_REQUESTED.swap(false, Ordering::AcqRel)
        } else {
            false
        };
        if should_hide_on_close(icon_registered, exit_requested) {
            // SAFETY: oculta la ventana propia con el HWND recibido en su
            // WndProc. No se reenvía WM_CLOSE a winit: la app sigue viva en la
            // bandeja.
            unsafe {
                ShowWindow(hwnd, SW_HIDE);
            }
            return 0;
        }
    }
    let old = OLD_WNDPROC.load(Ordering::Acquire);
    // SAFETY: se reenvía el mensaje al WndProc original de winit guardado al
    // instalar la subclase; la firma coincide con WNDPROC.
    let result = unsafe {
        if old == 0 {
            DefWindowProcW(hwnd, message, wparam, lparam)
        } else {
            let old_proc: WNDPROC = transmute(old);
            CallWindowProcW(old_proc, hwnd, message, wparam, lparam)
        }
    };
    if message == WM_SIZE
        && wparam == SIZE_MINIMIZED
        && ICON_ADDED.load(Ordering::Acquire)
        && MINIMIZE_TO_TRAY.load(Ordering::Acquire)
    {
        // SAFETY: winit ya procesó la minimización; ocultamos la ventana para
        // que solo quede el icono de la bandeja.
        unsafe {
            ShowWindow(hwnd, SW_HIDE);
        }
    }
    result
}

fn restore_window(hwnd: HWND) {
    // SAFETY: restaura la ventana propia; ShowWindow/SetForegroundWindow son
    // seguros con el HWND recibido en su WndProc.
    unsafe {
        ShowWindow(hwnd, SW_RESTORE);
        ShowWindow(hwnd, SW_SHOW);
        SetForegroundWindow(hwnd);
    }
}

fn show_context_menu(hwnd: HWND) {
    // SAFETY: el menú se crea y se destruye en esta misma función; los textos
    // viven hasta después de TrackPopupMenu y el HWND es la ventana viva.
    unsafe {
        let menu = CreatePopupMenu();
        if menu.is_null() {
            return;
        }
        let (show_label, exit_label) = TRAY_MENU_LABELS.lock().map_or_else(
            |_| (wide_menu_label("Show"), wide_menu_label("Exit")),
            |labels| labels.clone(),
        );
        AppendMenuW(menu, MF_STRING, MENU_SHOW as usize, show_label.as_ptr());
        AppendMenuW(menu, MF_STRING, MENU_EXIT as usize, exit_label.as_ptr());
        let mut point = POINT { x: 0, y: 0 };
        if GetCursorPos(&mut point) != 0 {
            // Windows exige la ventana en primer plano para que el menú se
            // cierre al pulsar fuera de él.
            SetForegroundWindow(hwnd);
            let command = TrackPopupMenu(
                menu,
                TPM_RIGHTBUTTON | TPM_RETURNCMD | TPM_NONOTIFY,
                point.x,
                point.y,
                0,
                hwnd,
                std::ptr::null_mut(),
            );
            PostMessageW(hwnd, WM_NULL, 0, 0);
            match menu_action(command as u32) {
                TrayMenuAction::Show => restore_window(hwnd),
                TrayMenuAction::Exit => {
                    request_tray_exit();
                    PostMessageW(hwnd, WM_CLOSE, 0, 0);
                }
                TrayMenuAction::None => {}
            }
        }
        DestroyMenu(menu);
    }
}

#[cfg(test)]
mod tests {
    use super::{
        callback_action, menu_action, notify_data, should_hide_on_close, tray_icon_for_dpi,
        wide_menu_label, TrayCallbackAction, TrayMenuAction, MENU_EXIT, MENU_SHOW,
    };
    use winapi::um::shellapi::NIF_ICON;
    use winapi::um::winuser::{
        DestroyIcon, WM_CONTEXTMENU, WM_LBUTTONDBLCLK, WM_LBUTTONUP, WM_RBUTTONUP,
    };

    #[test]
    fn la_bandeja_distingue_clic_izquierdo_y_derecho() {
        assert_eq!(callback_action(WM_LBUTTONUP), TrayCallbackAction::Restore);
        assert_eq!(
            callback_action(WM_LBUTTONDBLCLK),
            TrayCallbackAction::Restore
        );
        assert_eq!(
            callback_action(WM_RBUTTONUP),
            TrayCallbackAction::ContextMenu
        );
        assert_eq!(
            callback_action(WM_CONTEXTMENU),
            TrayCallbackAction::ContextMenu
        );
        assert_eq!(callback_action(0x9999), TrayCallbackAction::None);
    }

    #[test]
    fn el_menu_solo_reconoce_mostrar_y_salir() {
        assert_eq!(menu_action(MENU_SHOW), TrayMenuAction::Show);
        assert_eq!(menu_action(MENU_EXIT), TrayMenuAction::Exit);
        assert_eq!(menu_action(0), TrayMenuAction::None);
        assert_eq!(menu_action(99), TrayMenuAction::None);
    }

    #[test]
    fn cerrar_solo_oculta_si_hay_icono_y_no_se_pidio_salir() {
        assert!(should_hide_on_close(true, false));
        assert!(!should_hide_on_close(true, true));
        assert!(!should_hide_on_close(false, false));
        assert!(!should_hide_on_close(false, true));
    }

    #[test]
    fn las_etiquetas_del_menu_son_utf16_y_terminan_en_cero() {
        let label = wide_menu_label("Mostrar ✓");
        assert_eq!(label.last(), Some(&0));
        assert_eq!(
            String::from_utf16(&label[..label.len() - 1]).expect("UTF-16 válido"),
            "Mostrar ✓"
        );
    }

    #[test]
    fn la_bandeja_usa_el_icono_propio_y_no_el_generico() {
        for dpi in [96, 144] {
            let (icon, owned) = tray_icon_for_dpi(dpi);
            assert!(
                !icon.is_null(),
                "el recurso ICON 1 debe cargarse a {dpi} DPI"
            );
            assert!(
                owned,
                "el HICON propio se carga con LoadImageW y hay que liberarlo"
            );
            let data = notify_data(std::ptr::null_mut(), icon);
            assert_eq!(data.hIcon, icon);
            assert_ne!(data.uFlags & NIF_ICON, 0);
            // SAFETY: el HICON de prueba es propio y no se registró en la bandeja.
            unsafe {
                DestroyIcon(icon);
            }
        }
    }
}
