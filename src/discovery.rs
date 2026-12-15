use napi::bindgen_prelude::*;
use tokio_stream::StreamExt;

use crate::{DiscoveredDevice, DiscoveryFailure, DiscoveryReport};

/// Send the Tapo discovery query to `target` and collect every answer.
///
/// `target` can be a broadcast address (finds every device on that segment)
/// or a single device IP (unicast, which also works across routed subnets).
/// Devices that answer but can't be logged into are returned as failures
/// instead of being dropped, so the caller can tell the user why.
pub async fn run_discovery(
    email: &str,
    password: &str,
    target: &str,
    timeout_secs: u32,
) -> Result<DiscoveryReport> {
    let client = tapo::ApiClient::new(email, password);

    let mut stream = client
        .discover_devices(target, timeout_secs as u64)
        .await
        .map_err(|e| Error::from_reason(format!("Discovery failed: {e}")))?;

    let mut devices = Vec::new();
    let mut errors = Vec::new();

    while let Some(result) = stream.next().await {
        match result {
            Ok(device) => {
                devices.push(DiscoveredDevice {
                    device_id: device.device_id().to_string(),
                    model: device.model().to_string(),
                    device_type: device.device_type().to_string(),
                    ip: device.ip().to_string(),
                    nickname: device.nickname().to_string(),
                });
            }
            Err(e) => {
                errors.push(DiscoveryFailure {
                    ip: e.ip,
                    message: error_chain(&e.source),
                });
            }
        }
    }

    Ok(DiscoveryReport { devices, errors })
}

/// Join an error with its causes ("context: cause: root cause"), since the
/// top-level message alone is often too vague to act on.
fn error_chain(err: &(dyn std::error::Error + 'static)) -> String {
    let mut message = err.to_string();
    let mut source = err.source();
    while let Some(cause) = source {
        let text = cause.to_string();
        if !message.contains(&text) {
            message.push_str(": ");
            message.push_str(&text);
        }
        source = cause.source();
    }
    message
}
