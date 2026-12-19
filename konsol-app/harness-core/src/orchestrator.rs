use crate::{executor, optimize, state, verify, LayerState, MockRequest};

pub fn status() -> LayerState {
    LayerState::Unimplemented
}

/// The only M1 path: a local reply. No agent, model, or tool is invoked.
pub fn run_mock(request: MockRequest<'_>) -> Result<String, &'static str> {
    let context = state::prepare_mock(request);
    let response = executor::reply_mock(&context);
    let checked = verify::check_mock(response)?;
    Ok(optimize::finish_mock(checked))
}
