//! Stub implementation of Intel XeSS super resolution when the `xess` Cargo
//! feature is disabled (default NVIDIA-only build).

use crate::object::This;

const DISABLED: &str = "XeSS disabled (rebuild with --features xess)";

pub fn version() -> Option<String> {
    None
}

pub fn prepare() -> Result<String, String> {
    Err(DISABLED.to_owned())
}

pub fn ready() -> bool {
    false
}

pub fn loaded() -> bool {
    false
}

pub(crate) struct Context;

impl Context {
    pub(crate) fn skipped(&self) {}
}

pub(crate) struct Recorded {
    pub reset: bool,
    pub jitter: [f32; 2],
}

pub(crate) fn create(_desc: *const u8) -> (Context, u32) {
    (Context, 1)
}

#[allow(dead_code)]
pub(crate) struct Dispatch {
    pub color: This,
    pub depth: This,
    pub vectors: This,
    pub exposure: This,
    pub output: This,
    pub jitter: [f32; 2],
    pub vectors_scale: [f32; 2],
    pub render: [u32; 2],
    pub upscale: [u32; 2],
    pub pre_exposure: f32,
    pub reset: bool,
}

pub(crate) fn dispatch(
    _ctx: &Context,
    _list: &crate::host::HostList,
    _state: &mut crate::draw::State,
    _d: &Dispatch,
) -> Result<Recorded, ()> {
    Err(())
}

#[cfg(feature = "diagnostics")]
pub(crate) fn report(_frames: f64) -> String {
    String::new()
}
