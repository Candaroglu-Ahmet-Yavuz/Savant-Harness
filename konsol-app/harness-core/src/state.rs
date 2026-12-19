use crate::{LayerState, MockContext, MockRequest};

pub fn status() -> LayerState {
    LayerState::Unimplemented
}

/// Carry the selected metadata only for this call; there is no persistence.
pub(crate) fn prepare_mock(request: MockRequest<'_>) -> MockContext<'_> {
    MockContext { model: request.model, effort: request.effort }
}
