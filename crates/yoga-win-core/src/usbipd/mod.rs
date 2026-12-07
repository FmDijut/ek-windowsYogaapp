// usbipd/mod.rs — Integrazione usbipd-win

pub mod client;
pub mod bridge;

pub use client::UsbipdClient;
pub use bridge::UsbipdBridge;
