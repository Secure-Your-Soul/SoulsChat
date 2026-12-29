#[cfg(all(feature = "storage", not(target_arch = "wasm32")))]
pub mod fjall_store;
