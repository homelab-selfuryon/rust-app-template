//! An app on the homelab-selfuryon paved road.
//!
//! - [`config`]: non-secret settings from the environment
//! - [`secrets`]: secrets from files, wrapped in `secrecy`
//! - [`auth`]: verification of projected ServiceAccount tokens
//! - [`metrics`]: Prometheus metrics on `METRICS_PORT`
//! - [`routes`]: the HTTP routes; `/healthz` and `/readyz` for the kubelet

pub mod auth;
pub mod config;
pub mod metrics;
pub mod routes;
pub mod secrets;
pub mod state;

pub use state::AppState;
