use crate::LayerState;

pub fn status() -> LayerState {
    LayerState::Unimplemented
}

/// Check the mock label, not a model result or a terminal operation.
pub(crate) fn check_mock(response: String) -> Result<String, &'static str> {
    if !response.starts_with("Engine not connected (mock).") {
        return Err("Mock reply tag is missing.");
    }
    Ok(response)
}
