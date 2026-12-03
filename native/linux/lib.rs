mod abi;

use serde_json::Value;

fn dispatch(operation: &str, _: &Value) -> Result<Value, String> {
    match operation {
        "feedback" | "vibrate" => {
            Err("Linux desktop has no standardized device haptic feedback API.".into())
        }
        _ => Err("Unknown haptics operation.".into()),
    }
}
