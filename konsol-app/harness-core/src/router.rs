use crate::{LayerState, MockRequest};

pub fn status() -> LayerState {
    LayerState::Unimplemented
}

/// Validate the explicit selection for M1, without automatic routing.
pub fn route_mock(request: MockRequest<'_>, profile_allowed: bool) -> Result<MockRequest<'_>, &'static str> {
    if request.text.trim().is_empty() {
        return Err("Message cannot be empty.");
    }
    if !profile_allowed {
        return Err("Profile does not belong to the selected area.");
    }
    Ok(request)
}
