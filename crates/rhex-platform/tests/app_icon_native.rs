//! Prueba nativa del icono propio de la aplicación.
//!
//! Crea una ventana oculta propia y comprueba que `apply_app_icon` instala un
//! icono grande y otro pequeño procedentes del recurso incrustado, sin tocar
//! ventanas ni datos de la aplicación.

#![allow(clippy::borrow_as_ptr)]

use rhex_platform::apply_app_icon;
use std::mem::size_of;
use std::ptr::{null, null_mut};
use winapi::shared::minwindef::WPARAM;
use winapi::shared::windef::HWND;
use winapi::um::libloaderapi::GetModuleHandleW;
use winapi::um::winuser::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, RegisterClassExW, SendMessageW,
    UnregisterClassW, ICON_BIG, ICON_SMALL, WM_GETICON, WNDCLASSEXW,
};

#[test]
fn la_ventana_recibe_los_iconos_grande_y_pequeno_propios() {
    // SAFETY: se crea y se destruye una ventana oculta en este mismo hilo.
    let instance = unsafe { GetModuleHandleW(null()) };
    assert!(!instance.is_null());
    let class_name: Vec<u16> = format!("rhex-icon-test-{}\0", std::process::id())
        .encode_utf16()
        .collect();
    let title: Vec<u16> = "rhex icon test\0".encode_utf16().collect();
    let mut class: WNDCLASSEXW = unsafe { std::mem::zeroed() };
    class.cbSize = u32::try_from(size_of::<WNDCLASSEXW>()).unwrap();
    class.lpfnWndProc = Some(test_window_proc);
    class.hInstance = instance;
    class.lpszClassName = class_name.as_ptr();
    assert_ne!(unsafe { RegisterClassExW(&class) }, 0);
    let hwnd = unsafe {
        CreateWindowExW(
            0,
            class_name.as_ptr(),
            title.as_ptr(),
            0,
            0,
            0,
            100,
            100,
            null_mut(),
            null_mut(),
            instance,
            null_mut(),
        )
    };
    assert!(
        !hwnd.is_null(),
        "no se pudo crear la ventana oculta de prueba"
    );

    assert!(!apply_app_icon(0), "un HWND nulo no recibe iconos");
    assert!(apply_app_icon(hwnd as isize));
    // SAFETY: `hwnd` es una ventana viva de este hilo; WM_GETICON solo lee.
    let (big, small) = unsafe {
        (
            SendMessageW(hwnd, WM_GETICON, ICON_BIG as WPARAM, 0),
            SendMessageW(hwnd, WM_GETICON, ICON_SMALL as WPARAM, 0),
        )
    };
    assert_ne!(big, 0, "falta el icono grande de la ventana");
    assert_ne!(small, 0, "falta el icono pequeño de la ventana");
    assert_ne!(big, small, "grande y pequeño son iconos distintos");
    // Llamar otra vez reafirma los handles propios sin fallar.
    assert!(apply_app_icon(hwnd as isize));

    unsafe {
        DestroyWindow(hwnd);
        UnregisterClassW(class_name.as_ptr(), instance);
    }
}

unsafe extern "system" fn test_window_proc(
    hwnd: HWND,
    message: winapi::shared::minwindef::UINT,
    wparam: WPARAM,
    lparam: winapi::shared::minwindef::LPARAM,
) -> winapi::shared::minwindef::LRESULT {
    // SAFETY: se delegan los demás mensajes al procedimiento por omisión.
    unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
}
