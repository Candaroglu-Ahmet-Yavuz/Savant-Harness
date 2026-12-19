use crate::{LayerState, MockContext};

pub fn status() -> LayerState {
    LayerState::Unimplemented
}

/// Produce only local mock text, with no process execution or I/O.
pub(crate) fn reply_mock(context: &MockContext<'_>) -> String {
    format!("Engine not connected (mock). Selection: {} · Effort: {}", context.model, context.effort)
}
