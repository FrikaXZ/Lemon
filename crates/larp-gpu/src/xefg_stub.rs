//! Stub implementation of Intel XeSS frame generation when the `xess` Cargo
//! feature is disabled (default NVIDIA-only build).

use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Direct3D12::{
    D3D12_RESOURCE_STATES, ID3D12CommandQueue, ID3D12Device, ID3D12GraphicsCommandList,
    ID3D12Resource,
};
use windows::Win32::Graphics::Dxgi::{DXGI_SWAP_CHAIN_DESC1, IDXGIFactory2, IDXGISwapChain3};

pub(crate) fn on() -> bool {
    false
}

pub(crate) fn reserved_generated_each() -> u32 {
    0
}

pub(crate) fn presents() -> bool {
    false
}

pub(crate) fn failed() -> bool {
    false
}

pub(crate) fn installed() -> bool {
    false
}

pub(crate) fn reserves_latency() -> bool {
    false
}

pub(crate) fn status() -> Option<(String, u32)> {
    None
}

pub(crate) fn capped() -> Option<(u32, u32)> {
    None
}

pub(crate) fn most() -> u32 {
    0
}

pub(crate) fn swap_chain(
    _factory: &IDXGIFactory2,
    _device: &ID3D12Device,
    _queue: &ID3D12CommandQueue,
    _hwnd: HWND,
    _desc: &DXGI_SWAP_CHAIN_DESC1,
) -> Option<IDXGISwapChain3> {
    None
}

#[must_use]
pub(crate) fn tag(
    _list: &ID3D12GraphicsCommandList,
    _hudless: &ID3D12Resource,
    _hudless_state: D3D12_RESOURCE_STATES,
    _size: [u32; 2],
) -> Option<[ID3D12Resource; 2]> {
    None
}

pub(crate) fn before_present() {}

pub(crate) fn after_present() {}
