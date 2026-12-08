//! The parts of the server that need nothing else of it: configuration, TLS,
//! telemetry, blob store, crypto, errors, events, rendering, languages.
//! Its own crate so `forgust-server` compiles in smaller pieces.

pub mod blob;
pub mod config;
pub mod crypto;
pub mod error;
pub mod events;
pub mod languages;
pub mod render;
pub mod telemetry;
pub mod tls;
