//! Prueba nativa del ajuste a bordes sobre una ventana Win32 real de prueba.
//!
//! No usa la ventana de la aplicación ni datos del usuario: crea una ventana
//! oculta propia, instala la misma subclase y envía la secuencia de mensajes
//! que Windows genera al arrastrar por la barra de título.

#![allow(clippy::borrow_as_ptr, clippy::too_many_lines)]

use rhex_platform::sync_window_snap;
use std::mem::size_of;
use std::ptr::{null, null_mut};
use winapi::shared::minwindef::{LPARAM, LRESULT, UINT, WPARAM};
use winapi::shared::windef::{HWND, RECT};
use winapi::um::dwmapi::{DwmGetWindowAttribute, DWMWA_EXTENDED_FRAME_BOUNDS};
use winapi::um::libloaderapi::GetModuleHandleW;
use winapi::um::winuser::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GetMonitorInfoW, GetWindowRect,
    MonitorFromWindow, RegisterClassExW, SendMessageW, SetWindowPos, UnregisterClassW, MONITORINFO,
    MONITOR_DEFAULTTONEAREST, SWP_NOACTIVATE, SWP_NOSIZE, SWP_NOZORDER, WM_ENTERSIZEMOVE,
    WM_EXITSIZEMOVE, WNDCLASSEXW, WS_OVERLAPPEDWINDOW,
};

fn rect_of(hwnd: HWND) -> RECT {
    let mut rect = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    assert_ne!(unsafe { GetWindowRect(hwnd, &mut rect) }, 0);
    rect
}

fn visible_rect_of(hwnd: HWND) -> RECT {
    let mut rect = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    let result = unsafe {
        DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            std::ptr::from_mut(&mut rect).cast(),
            u32::try_from(size_of::<RECT>()).unwrap(),
        )
    };
    if result == 0 && rect.right > rect.left && rect.bottom > rect.top {
        rect
    } else {
        rect_of(hwnd)
    }
}

fn work_area(hwnd: HWND) -> RECT {
    let monitor = unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) };
    assert!(!monitor.is_null());
    let mut info: MONITORINFO = unsafe { std::mem::zeroed() };
    info.cbSize = u32::try_from(size_of::<MONITORINFO>()).unwrap();
    assert_ne!(unsafe { GetMonitorInfoW(monitor, &mut info) }, 0);
    info.rcWork
}

fn move_to(hwnd: HWND, x: i32, y: i32) {
    let moved = unsafe {
        SetWindowPos(
            hwnd,
            null_mut(),
            x,
            y,
            0,
            0,
            SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
        )
    };
    assert_ne!(moved, 0);
}

fn send(hwnd: HWND, message: UINT) {
    unsafe {
        SendMessageW(hwnd, message, 0, 0);
    }
}

fn begin_drag(hwnd: HWND) {
    send(hwnd, WM_ENTERSIZEMOVE);
}

fn end_drag(hwnd: HWND) {
    send(hwnd, WM_EXITSIZEMOVE);
}

#[test]
fn el_arrastre_nativo_ajusta_a_los_cuatro_bordes_y_respeta_la_casilla() {
    unsafe extern "system" fn test_window_proc(
        hwnd: HWND,
        message: UINT,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
    }

    let instance = unsafe { GetModuleHandleW(null()) };
    assert!(!instance.is_null());
    let class_name: Vec<u16> = format!("rhex-snap-test-{}\0", std::process::id())
        .encode_utf16()
        .collect();
    let title: Vec<u16> = "rhex snap test\0".encode_utf16().collect();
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
            WS_OVERLAPPEDWINDOW,
            100,
            100,
            457,
            399,
            null_mut(),
            null_mut(),
            instance,
            null_mut(),
        )
    };
    assert!(!hwnd.is_null(), "no se pudo crear la ventana de prueba");

    let work = work_area(hwnd);
    let initial = visible_rect_of(hwnd);
    let width = initial.right - initial.left;
    let height = initial.bottom - initial.top;
    assert!(
        width + 80 < work.right - work.left && height + 80 < work.bottom - work.top,
        "el monitor de prueba es demasiado pequeño"
    );

    let center_x = work.left + (work.right - work.left - width) / 2;
    let center_y = work.top + (work.bottom - work.top - height) / 2;
    move_to(hwnd, center_x, center_y);
    assert!(
        sync_window_snap(hwnd as isize, true, 12.0),
        "la subclase nativa debe instalarse"
    );

    // Un clic en la barra de título sin mover la ventana no debe ajustarla.
    move_to(hwnd, work.left + 5, work.top + 5);
    let before_click = visible_rect_of(hwnd);
    begin_drag(hwnd);
    end_drag(hwnd);
    let unchanged = visible_rect_of(hwnd);
    assert_eq!(
        (unchanged.left, unchanged.top),
        (before_click.left, before_click.top)
    );

    // Izquierda: soltar a 4 px del borde de trabajo.
    begin_drag(hwnd);
    move_to(hwnd, work.left + 4, work.top + 120);
    end_drag(hwnd);
    let left = visible_rect_of(hwnd);
    assert_eq!(left.left, work.left);

    // Derecha.
    begin_drag(hwnd);
    move_to(hwnd, work.right - width - 4, work.top + 120);
    end_drag(hwnd);
    let right = visible_rect_of(hwnd);
    assert_eq!(right.right, work.right);

    // Arriba.
    begin_drag(hwnd);
    move_to(hwnd, work.left + 120, work.top + 4);
    end_drag(hwnd);
    let top = visible_rect_of(hwnd);
    assert_eq!(top.top, work.top);

    // Abajo.
    begin_drag(hwnd);
    move_to(hwnd, work.left + 120, work.bottom - height - 4);
    end_drag(hwnd);
    let bottom = visible_rect_of(hwnd);
    assert_eq!(bottom.bottom, work.bottom);

    // Fuera del umbral: no debe moverse.
    move_to(hwnd, work.left + 30, work.top + 60);
    let far_before = visible_rect_of(hwnd);
    begin_drag(hwnd);
    move_to(hwnd, work.left + 30, work.top + 60);
    end_drag(hwnd);
    let far = visible_rect_of(hwnd);
    assert_eq!((far.left, far.top), (far_before.left, far_before.top));

    // Desactivado: el arrastre cerca del borde no ajusta.
    assert!(
        sync_window_snap(hwnd as isize, false, 12.0),
        "la subclase sigue instalada aunque el ajuste quede desactivado"
    );
    begin_drag(hwnd);
    move_to(hwnd, work.left + 4, work.top + 160);
    let disabled_moved = visible_rect_of(hwnd);
    end_drag(hwnd);
    let disabled = visible_rect_of(hwnd);
    assert_eq!(
        (disabled.left, disabled.top),
        (disabled_moved.left, disabled_moved.top)
    );

    unsafe {
        DestroyWindow(hwnd);
        UnregisterClassW(class_name.as_ptr(), instance);
    }
}
