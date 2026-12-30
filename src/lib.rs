#![forbid(unsafe_code)]

//! Async client for the published Envai Teams project API.
pub mod attachments;
pub mod background;
pub mod client_tools;
pub mod contract;
pub mod event_models;
pub mod file_call_store;
mod methods;
pub mod models;
mod operations;
pub mod pagination;
mod privacy;
mod scoped;
mod scoped_methods;
pub mod signatures;
mod sse;
pub mod tooling;
mod transport;
pub mod waiters;
pub mod wiki_webhooks;
pub mod wire;

pub use operations::Operation;
pub use reqwest::multipart;
pub use scoped::{
    BillingServiceClient, HumanSessionClient, InternalServiceClient, PublicCallbackClient,
};
pub use scoped_methods::{
    CreateCompanyBillingTopupNullField, CreateProjectNullField, ReleaseBillingNullField,
    ReserveBillingNullField, SettleBillingNullField, UpdateCompanyAutoRechargeNullField,
    UpdateProjectNullField,
};
pub use transport::{Client, Error, Event, EventStream, Params, Payload, RetryPolicy};

pub const CONTRACT_PROVENANCE: &str = include_str!("../contracts/provenance.json");

#[cfg(feature = "tooling-sql")]
pub mod postgres_call_store;
