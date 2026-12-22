//! Prueba nativa del cierre normal del botón propio mediante `WM_CLOSE`.
//!
//! Crea una ventana oculta propia; no toca ventanas ni datos de la aplicación.

#![allow(clippy::borrow_as_ptr)]

use rhex_platform::request_window_close;
use std::mem::size_of;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use winapi::shared::minwindef::{LPARAM, LRESULT, UINT, WPARAM};
use winapi::shared::windef::HWND;
use winapi::um::libloaderapi::GetModuleHandleW;
use winapi::um::winuser::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, PeekMessageW,
    RegisterClassExW, UnregisterClassW, MSG, PM_REMOVE, WM_CLOSE, WNDCLASSEXW,
};

static CLOSE_RECEIVED: AtomicBool = AtomicBool::new(false);

unsafe extern "system" fn test_window_proc(
    hwnd: HWND,
    message: UINT,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if message == WM_CLOSE {
        CLOSE_RECEIVED.store(true, Ordering::Release);
        return 0;
    }
    // SAFETY: se delegan los demás mensajes al procedimiento por omisión.
    unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
}

#[test]
fn el_boton_propio_publica_wm_close_sin_forzar_la_salida() {
    CLOSE_RECEIVED.store(false, Ordering::Release);
    let instance = unsafe { GetModuleHandleW(null()) };
    assert!(!instance.is_null());
    let class_name: Vec<u16> = format!("rhex-close-test-{}\0", std::process::id())
        .encode_utf16()
        .collect();
    let title: Vec<u16> = "rhex close test\0".encode_utf16().collect();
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

    assert!(!request_window_close(0), "un HWND nulo no se despacha");
    assert!(request_window_close(hwnd as isize));

    let deadline = Instant::now() + Duration::from_secs(2);
    while !CLOSE_RECEIVED.load(Ordering::Acquire) && Instant::now() < deadline {
        let mut message: MSG = unsafe { std::mem::zeroed() };
        // SAFETY: se bombea la cola del hilo de prueba mientras haya mensajes.
        while unsafe { PeekMessageW(&mut message, null_mut(), 0, 0, PM_REMOVE) } != 0 {
            unsafe {
                DispatchMessageW(&message);
            }
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(
        CLOSE_RECEIVED.load(Ordering::Acquire),
        "WM_CLOSE debe llegar a la ventana para que la bandeja o iced decidan"
    );

    unsafe {
        DestroyWindow(hwnd);
        UnregisterClassW(class_name.as_ptr(), instance);
    }
}
