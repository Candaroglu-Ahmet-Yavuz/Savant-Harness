//! M1 harness layer interfaces and the local, side-effect-free mock path.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayerState {
    Unimplemented,
    Ready,
}

pub struct MockRequest<'a> {
    pub model: &'a str,
    pub effort: &'a str,
    pub text: &'a str,
}

pub(crate) struct MockContext<'a> {
    pub model: &'a str,
    pub effort: &'a str,
}

pub mod router;
pub mod files;
pub mod keyring;
pub mod paths;
pub mod runner;
pub mod state;
pub mod executor;
pub mod playbook;
pub mod verify;
pub mod optimize;

pub mod subq;
