mod manifest;
mod planner;
mod store;
mod sync;

pub use manifest::{DefinitionManifest, DefinitionPayload};
pub use planner::{
    plan_definitions, Change, DefinitionOperation, DefinitionOptions, DefinitionPlan,
};
pub use store::{
    DefinitionSession, DefinitionSnapshot, DefinitionState, DefinitionStore, FileDefinitionStore,
    MemoryDefinitionStore,
};
pub use sync::{DefinitionOutcome, DefinitionRemote, DefinitionReport, Definitions};

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;

pub(super) fn failure(message: &'static str) -> Box<dyn std::error::Error + Send + Sync> {
    std::io::Error::other(message).into()
}
#[cfg(feature = "tooling-sql")]
mod sql;
#[cfg(feature = "tooling-sql")]
pub use sql::{
    DefinitionDialect, SqlDefinitionStore, MYSQL_DEFINITION_SCHEMA, POSTGRES_DEFINITION_SCHEMA,
    SQLITE_DEFINITION_SCHEMA,
};
