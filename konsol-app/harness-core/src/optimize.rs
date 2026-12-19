use crate::LayerState;

pub fn status() -> LayerState {
    LayerState::Unimplemented
}

/// The optimization slot leaves the M1 response untouched.
pub(crate) fn finish_mock(response: String) -> String {
    response
}
