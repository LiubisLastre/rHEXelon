//! Instancia única por sesión de Windows.
//!
//! Un mutex con nombre local impide que se abran dos procesos de la aplicación.
//! El segundo proceso avisa a la ventana existente con un mensaje registrado
//! para que se restaure y pase al frente; si no puede encontrarla, termina sin
//! abrir otra ventana. La decisión es propia: el original menciona la instancia
//! única en la ayuda, pero su comportamiento exacto no se observó.

#![allow(
    clippy::cast_possible_wrap,
    clippy::cast_sign_loss,
    clippy::borrow_as_ptr,
    clippy::missing_transmute_annotations
)]

use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicIsize, AtomicU32, Ordering};
use winapi::shared::minwindef::{LPARAM, LRESULT, UINT, WPARAM};
use winapi::shared::ntdef::HANDLE;
use winapi::shared::windef::HWND;
use winapi::shared::winerror::ERROR_ALREADY_EXISTS;
use winapi::um::errhandlingapi::GetLastError;
use winapi::um::handleapi::CloseHandle;
use winapi::um::synchapi::CreateMutexW;
use winapi::um::winuser::{
    CallWindowProcW, DefWindowProcW, FindWindowW, PostMessageW, RegisterWindowMessageW,
    SetForegroundWindow, SetWindowLongPtrW, ShowWindow, GWLP_WNDPROC, SW_RESTORE, SW_SHOW, WNDPROC,
};

const MUTEX_NAME: &str = "Local\\rHEXelon.SingleInstance";
const ACTIVATION_MESSAGE_NAME: &str = "rHEXelon.ShowExistingInstance";
const MAIN_WINDOW_TITLE: &str = "rHEXelon";

static OLD_WNDPROC: AtomicIsize = AtomicIsize::new(0);
static ACTIVATION_MESSAGE: AtomicU32 = AtomicU32::new(0);

/// Resultado de intentar reclamar la instancia única.
#[derive(Debug)]
pub enum SingleInstance {
    /// Este proceso posee el mutex y debe conservar la guarda hasta terminar.
    Acquired(SingleInstanceGuard),
    /// Ya hay otra instancia; se intentó restaurar su ventana y este proceso debe salir.
    AlreadyRunning,
    /// No se pudo crear el mutex; la aplicación decide continuar sin protección.
    Unavailable,
}

/// Guarda que mantiene vivo el mutex de instancia única.
///
/// Se libera automáticamente al salir del ámbito; conservarla durante toda la
/// vida de `run` es lo que impide lanzar un segundo proceso.
#[derive(Debug)]
pub struct SingleInstanceGuard {
    handle: HANDLE,
}

impl Drop for SingleInstanceGuard {
    fn drop(&mut self) {
        // SAFETY: `handle` proviene de CreateMutexW y se libera una única vez
        // cuando se destruye esta guarda.
        unsafe {
            CloseHandle(self.handle);
        }
    }
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

fn acquire_mutex(name: &[u16]) -> Result<Option<SingleInstanceGuard>, ()> {
    // SAFETY: `name` es una cadena UTF-16 terminada en cero; el mutex no tiene
    // propietario inicial y se libera al destruir la guarda o al cerrar el handle.
    let handle = unsafe { CreateMutexW(null_mut(), 0, name.as_ptr()) };
    if handle.is_null() {
        return Err(());
    }
    // SAFETY: se consulta inmediatamente después de CreateMutexW, como exige
    // Win32 para distinguir si el objeto ya existía.
    let already_exists = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;
    if already_exists {
        // SAFETY: este handle es nuestro y no se conserva.
        unsafe {
            CloseHandle(handle);
        }
        Ok(None)
    } else {
        Ok(Some(SingleInstanceGuard { handle }))
    }
}

fn activation_message() -> UINT {
    let cached = ACTIVATION_MESSAGE.load(Ordering::Acquire);
    if cached != 0 {
        return cached;
    }
    let name = wide(ACTIVATION_MESSAGE_NAME);
    // SAFETY: el nombre es una cadena UTF-16 terminada en cero y el registro
    // devuelve un identificador de mensaje del sistema o cero si falla.
    let message = unsafe { RegisterWindowMessageW(name.as_ptr()) };
    if message != 0 {
        ACTIVATION_MESSAGE.store(message, Ordering::Release);
    }
    message
}

fn activate_existing_instance() -> bool {
    let message = activation_message();
    if message == 0 {
        return false;
    }
    let title = wide(MAIN_WINDOW_TITLE);
    // SAFETY: se busca una ventana de nivel superior por título con una cadena
    // UTF-16 válida; si no existe, FindWindowW devuelve NULL.
    let hwnd = unsafe { FindWindowW(null(), title.as_ptr()) };
    if hwnd.is_null() {
        return false;
    }
    // SAFETY: el HWND pertenece a la otra instancia viva; PostMessageW no lo
    // retiene y el mensaje registrado solo se interpreta en nuestra subclase.
    unsafe { PostMessageW(hwnd, message, 0, 0) != 0 }
}

/// Reclama la instancia única de esta sesión de Windows.
///
/// Devuelve [`SingleInstance::Acquired`] con una guarda que debe conservarse,
/// [`SingleInstance::AlreadyRunning`] tras avisar a la ventana existente, o
/// [`SingleInstance::Unavailable`] si no se pudo crear el mutex.
#[must_use]
pub fn claim_single_instance() -> SingleInstance {
    let name = wide(MUTEX_NAME);
    match acquire_mutex(&name) {
        Ok(Some(guard)) => SingleInstance::Acquired(guard),
        Ok(None) => {
            let _ = activate_existing_instance();
            SingleInstance::AlreadyRunning
        }
        Err(()) => SingleInstance::Unavailable,
    }
}

/// Instala la subclase que atiende la petición de activación de otra instancia.
///
/// Debe llamarse con el HWND real de la ventana principal. Devuelve `false` si
/// no hay ventana o no se pudo instalar; la aplicación sigue funcionando igual.
#[must_use]
pub fn install_single_instance_listener(hwnd: isize) -> bool {
    if hwnd == 0 || activation_message() == 0 {
        return false;
    }
    if OLD_WNDPROC.load(Ordering::Acquire) != 0 {
        return true;
    }
    let new_proc = instance_window_proc as *const () as isize;
    // SAFETY: el HWND es la ventana viva de iced; la subclase reenvía todos los
    // mensajes al WndProc anterior y se instala una sola vez.
    let previous = unsafe { SetWindowLongPtrW(hwnd as HWND, GWLP_WNDPROC, new_proc) };
    if previous == 0 {
        return false;
    }
    OLD_WNDPROC.store(previous, Ordering::Release);
    true
}

unsafe extern "system" fn instance_window_proc(
    hwnd: HWND,
    message: UINT,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if message == ACTIVATION_MESSAGE.load(Ordering::Acquire) {
        // SAFETY: el HWND es nuestra ventana viva; mostrarla y activarla es el
        // efecto buscado cuando otra instancia pide reutilizarla.
        unsafe {
            ShowWindow(hwnd, SW_RESTORE);
            ShowWindow(hwnd, SW_SHOW);
            SetForegroundWindow(hwnd);
        }
        return 0;
    }
    let old = OLD_WNDPROC.load(Ordering::Acquire);
    // SAFETY: se reenvía al WndProc anterior guardado al instalar la subclase;
    // la firma coincide con WNDPROC.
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
    use super::{acquire_mutex, activation_message, install_single_instance_listener};
    use std::mem::size_of;
    use std::ptr::{null, null_mut};
    use winapi::shared::minwindef::{LPARAM, LRESULT, UINT, WPARAM};
    use winapi::shared::windef::HWND;
    use winapi::um::libloaderapi::GetModuleHandleW;
    use winapi::um::winuser::{
        CreateWindowExW, DefWindowProcW, DestroyWindow, IsWindowVisible, RegisterClassExW,
        SendMessageW, ShowWindow, UnregisterClassW, SW_HIDE, WNDCLASSEXW, WS_POPUP,
    };

    #[test]
    fn el_mutex_impide_una_segunda_instancia_y_se_libera_al_soltarlo() {
        let name: Vec<u16> = format!("Local\\rhex-instance-test-{}\0", std::process::id())
            .encode_utf16()
            .collect();
        let first = acquire_mutex(&name).expect("no se pudo crear el mutex de prueba");
        assert!(
            first.is_some(),
            "la primera reclamación debe obtener la guarda"
        );
        let second = acquire_mutex(&name).expect("no se pudo consultar el mutex de prueba");
        assert!(
            second.is_none(),
            "la segunda reclamación debe detectar la existente"
        );
        drop(first);
        let third = acquire_mutex(&name).expect("no se pudo reclamar tras soltar la guarda");
        assert!(
            third.is_some(),
            "al liberar la guarda debe poder reclamarse de nuevo"
        );
    }

    #[test]
    fn el_mensaje_de_activacion_restaura_la_ventana_existente() {
        unsafe extern "system" fn test_window_proc(
            hwnd: HWND,
            message: UINT,
            wparam: WPARAM,
            lparam: LPARAM,
        ) -> LRESULT {
            // SAFETY: el procedimiento de prueba delega en el de Windows.
            unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
        }

        // SAFETY: se registra una clase de prueba propia y se destruye al final.
        let instance = unsafe { GetModuleHandleW(null()) };
        assert!(!instance.is_null());
        let class_name: Vec<u16> = format!("rhex-instance-test-{}\0", std::process::id())
            .encode_utf16()
            .collect();
        let title: Vec<u16> = "rhex instance test\0".encode_utf16().collect();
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
                WS_POPUP,
                -32_000,
                -32_000,
                100,
                100,
                null_mut(),
                null_mut(),
                instance,
                null_mut(),
            )
        };
        assert!(!hwnd.is_null());
        assert!(install_single_instance_listener(hwnd as isize));
        assert_eq!(unsafe { IsWindowVisible(hwnd) }, 0);
        let message = activation_message();
        assert_ne!(message, 0);
        unsafe {
            SendMessageW(hwnd, message, 0, 0);
        }
        assert_ne!(unsafe { IsWindowVisible(hwnd) }, 0);

        unsafe {
            let _ = ShowWindow(hwnd, SW_HIDE);
            DestroyWindow(hwnd);
            UnregisterClassW(class_name.as_ptr(), instance);
        }
    }
}
