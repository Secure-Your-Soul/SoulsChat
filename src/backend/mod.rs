#[allow(dead_code)]
pub mod actions;
#[allow(dead_code)]
pub mod crypto;
pub mod network;
#[allow(dead_code)]
pub mod platforms;
pub mod state;
#[allow(dead_code)]
#[cfg(all(feature = "storage", not(target_arch = "wasm32")))]
pub mod storage;
#[cfg(not(all(feature = "storage", not(target_arch = "wasm32"))))]
pub mod storage {
    pub mod fjall_store {}
}
