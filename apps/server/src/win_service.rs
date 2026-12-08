//! Windows Service Control Manager (`--service`) integration (`#5`).

use tokio::sync::watch;

use crate::ServerError;

/// Runs `runner` as a Windows Service under SCM, passing a shutdown receiver triggered on `STOP`/`SHUTDOWN`.
///
/// # Errors
///
/// Returns [`ServerError::Io`] or [`ServerError::Config`] if SCM registration fails.
#[cfg(windows)]
pub fn run_windows_service<F>(service_name: &str, runner: F) -> Result<(), ServerError>
where
    F: FnOnce(watch::Receiver<bool>) -> Result<(), ServerError> + Send + 'static,
{
    use std::ffi::c_void;
    use std::ptr;
    use std::sync::{Mutex, OnceLock};
    use windows_sys::Win32::Foundation::{ERROR_SUCCESS, NO_ERROR};
    use windows_sys::Win32::System::Services::{
        RegisterServiceCtrlHandlerExW, SERVICE_ACCEPT_SHUTDOWN, SERVICE_ACCEPT_STOP,
        SERVICE_CONTROL_INTERROGATE, SERVICE_CONTROL_SHUTDOWN, SERVICE_CONTROL_STOP,
        SERVICE_RUNNING, SERVICE_START_PENDING, SERVICE_STATUS, SERVICE_STATUS_HANDLE,
        SERVICE_STOP_PENDING, SERVICE_STOPPED, SERVICE_TABLE_ENTRYW, SERVICE_WIN32_OWN_PROCESS,
        SetServiceStatus, StartServiceCtrlDispatcherW,
    };

    type ServicePayload = Box<dyn FnOnce(watch::Receiver<bool>) -> Result<(), ServerError> + Send>;

    static RUNNER_SLOT: OnceLock<Mutex<Option<ServicePayload>>> = OnceLock::new();
    static SHUTDOWN_TX: OnceLock<Mutex<Option<watch::Sender<bool>>>> = OnceLock::new();
    static STATUS_HANDLE: OnceLock<isize> = OnceLock::new();
    static SERVICE_RESULT: OnceLock<Mutex<Option<Result<(), ServerError>>>> = OnceLock::new();

    unsafe fn report_status(handle: SERVICE_STATUS_HANDLE, state: u32, controls: u32) {
        let mut status = SERVICE_STATUS {
            dwServiceType: SERVICE_WIN32_OWN_PROCESS,
            dwCurrentState: state,
            dwControlsAccepted: controls,
            dwWin32ExitCode: NO_ERROR,
            dwServiceSpecificExitCode: 0,
            dwCheckPoint: 0,
            dwWaitHint: 0,
        };
        // SAFETY: `handle` is a valid `SERVICE_STATUS_HANDLE` returned by `RegisterServiceCtrlHandlerExW`.
        unsafe {
            SetServiceStatus(handle, &raw mut status);
        }
    }

    unsafe extern "system" fn ctrl_handler(
        control: u32,
        _event_type: u32,
        _event_data: *mut c_void,
        _context: *mut c_void,
    ) -> u32 {
        match control {
            SERVICE_CONTROL_STOP | SERVICE_CONTROL_SHUTDOWN => {
                if let Some(&raw_handle) = STATUS_HANDLE.get() {
                    let handle = raw_handle as SERVICE_STATUS_HANDLE;
                    // SAFETY: `handle` was stored after `RegisterServiceCtrlHandlerExW`.
                    unsafe { report_status(handle, SERVICE_STOP_PENDING, 0) };
                }
                if let Some(lock) = SHUTDOWN_TX.get()
                    && let Ok(guard) = lock.lock()
                    && let Some(tx) = guard.as_ref()
                {
                    let _ = tx.send(true);
                }
                NO_ERROR
            }
            SERVICE_CONTROL_INTERROGATE => NO_ERROR,
            _ => ERROR_SUCCESS,
        }
    }

    unsafe extern "system" fn service_main(_argc: u32, _argv: *mut *mut u16) {
        let name_wide: Vec<u16> = "money-flow\0".encode_utf16().collect();
        // SAFETY: `name_wide` is NUL-terminated UTF-16 and `ctrl_handler` matches Win32 signature.
        let handle = unsafe {
            RegisterServiceCtrlHandlerExW(name_wide.as_ptr(), Some(ctrl_handler), ptr::null_mut())
        };
        if handle.is_null() {
            return;
        }
        let _ = STATUS_HANDLE.set(handle as isize);
        // SAFETY: `handle` is valid.
        unsafe { report_status(handle, SERVICE_START_PENDING, 0) };

        let (tx, rx) = watch::channel(false);
        let _ = SHUTDOWN_TX
            .get_or_init(|| Mutex::new(None))
            .lock()
            .map(|mut g| *g = Some(tx));

        // SAFETY: `handle` is valid.
        unsafe {
            report_status(
                handle,
                SERVICE_RUNNING,
                SERVICE_ACCEPT_STOP | SERVICE_ACCEPT_SHUTDOWN,
            );
        }

        let res = if let Some(slot) = RUNNER_SLOT.get()
            && let Ok(mut guard) = slot.lock()
            && let Some(task) = guard.take()
        {
            task(rx)
        } else {
            Err(ServerError::Config("service runner missing".to_owned()))
        };

        if let Some(res_slot) = SERVICE_RESULT.get()
            && let Ok(mut g) = res_slot.lock()
        {
            *g = Some(res);
        }
        // SAFETY: `handle` is valid.
        unsafe { report_status(handle, SERVICE_STOPPED, 0) };
    }

    let slot = RUNNER_SLOT.get_or_init(|| Mutex::new(None));
    *slot
        .lock()
        .map_err(|_| ServerError::Config("service runner lock poisoned".to_owned()))? =
        Some(Box::new(runner));
    let _ = SERVICE_RESULT.get_or_init(|| Mutex::new(None));

    let mut svc_name: Vec<u16> = service_name
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let table = [
        SERVICE_TABLE_ENTRYW {
            lpServiceName: svc_name.as_mut_ptr(),
            lpServiceProc: Some(service_main),
        },
        SERVICE_TABLE_ENTRYW {
            lpServiceName: ptr::null_mut(),
            lpServiceProc: None,
        },
    ];

    // SAFETY: `table` is properly NUL-entry-terminated and `svc_name` outlives `StartServiceCtrlDispatcherW`.
    let ok = unsafe { StartServiceCtrlDispatcherW(table.as_ptr()) };
    if ok == 0 {
        return Err(ServerError::Io(std::io::Error::last_os_error()));
    }

    if let Some(res_slot) = SERVICE_RESULT.get()
        && let Ok(mut guard) = res_slot.lock()
        && let Some(res) = guard.take()
    {
        return res;
    }
    Ok(())
}

/// Non-Windows stub returning an explicit configuration error.
#[cfg(not(windows))]
pub fn run_windows_service<F>(_service_name: &str, _runner: F) -> Result<(), ServerError>
where
    F: FnOnce(watch::Receiver<bool>) -> Result<(), ServerError> + Send + 'static,
{
    Err(ServerError::Config(
        "Windows Service mode (--service) is only supported on Windows".to_owned(),
    ))
}
