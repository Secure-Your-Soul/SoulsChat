pub mod backend;
pub mod frontend;

// Backward-compatible crate paths
pub use backend::actions;
pub use backend::crypto;
pub use backend::network;
pub use backend::platforms;
pub use backend::state;
pub use backend::storage;
pub use frontend::components;
pub use frontend::views;
