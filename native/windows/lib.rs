use serde_json::{json, Value};
use std::ffi::{c_char, CStr, CString};
type ResultValue = Result<Value, String>;

#[no_mangle]
pub extern "C" fn surface_plugin_abi_version() -> u32 {
    1
}
#[no_mangle]
pub extern "C" fn surface_plugin_id() -> *const c_char {
    b"haptics\0".as_ptr().cast()
}
#[no_mangle]
pub unsafe extern "C" fn surface_plugin_call(
    operation: *const c_char,
    payload: *const c_char,
) -> *mut c_char {
    let result = std::panic::catch_unwind(|| -> ResultValue {
        if operation.is_null() || payload.is_null() {
            return Err("Invalid request".into());
        }
        let operation = CStr::from_ptr(operation)
            .to_str()
            .map_err(|_| "Invalid operation")?;
        let payload: Value = serde_json::from_slice(CStr::from_ptr(payload).to_bytes())
            .map_err(|_| "Invalid payload")?;
        call(operation, &payload)
    })
    .unwrap_or_else(|_| Err("Plugin failed".into()));
    let envelope = match result {
        Ok(value) => json!({"ok": true, "value": value}),
        Err(error) => json!({"ok": false, "error": error}),
    };
    CString::new(envelope.to_string()).unwrap().into_raw()
}
#[no_mangle]
pub unsafe extern "C" fn surface_plugin_free(response: *mut c_char) {
    if !response.is_null() {
        drop(CString::from_raw(response));
    }
}

fn call(operation: &str, payload: &Value) -> ResultValue {
    let operation = operation.to_owned();
    let payload = payload.clone();
    std::thread::spawn(move || {
        use windows::Win32::System::WinRT::{RoInitialize, RoUninitialize, RO_INIT_MULTITHREADED};
        unsafe { RoInitialize(RO_INIT_MULTITHREADED) }.map_err(|e| e.to_string())?;
        struct Apartment;
        impl Drop for Apartment {
            fn drop(&mut self) {
                unsafe { RoUninitialize() }
            }
        }
        let _apartment = Apartment;
        platform_call(&operation, &payload).map_err(|e| e.to_string())
    })
    .join()
    .map_err(|_| "Windows worker failed".to_owned())?
}
use windows::{Devices::Haptics::*, Foundation::TimeSpan};
fn platform_call(operation: &str, payload: &Value) -> windows::core::Result<Value> {
    let invalid =
        || windows::core::Error::from_hresult(windows::core::HRESULT(0x80070057u32 as i32));
    let duration = match operation {
        "feedback" => None,
        "vibrate" => Some(
            payload["milliseconds"]
                .as_u64()
                .filter(|ms| (1..=1000).contains(ms))
                .ok_or_else(invalid)?,
        ),
        _ => return Err(invalid()),
    };
    if VibrationDevice::RequestAccessAsync()?.get()? != VibrationAccessStatus::Allowed {
        return Ok(json!(false));
    }
    let device = VibrationDevice::GetDefaultAsync()?.get()?;
    let controller = device.SimpleHapticsController()?;
    let waveform = if duration.is_some() {
        KnownSimpleHapticsControllerWaveforms::BuzzContinuous()?
    } else {
        KnownSimpleHapticsControllerWaveforms::Click()?
    };
    let supported = controller.SupportedFeedback()?;
    for index in 0..supported.Size()? {
        let feedback = supported.GetAt(index)?;
        if feedback.Waveform()? != waveform {
            continue;
        }
        if let Some(ms) = duration {
            controller.SendHapticFeedbackForDuration(
                &feedback,
                1.0,
                TimeSpan {
                    Duration: ms as i64 * 10_000,
                },
            )?;
        } else {
            controller.SendHapticFeedback(&feedback)?;
        }
        return Ok(json!(true));
    }
    Ok(json!(false))
}
