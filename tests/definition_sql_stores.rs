#![cfg(feature = "tooling-sql")]

use envai_teams_sdk::tooling::{
    DefinitionDialect, DefinitionSnapshot, DefinitionStore, SqlDefinitionStore,
};
use sqlx::{Connection, SqliteConnection};
use std::str::FromStr;

fn checkpoint(dialect: DefinitionDialect, url: &str) {
    let store = SqlDefinitionStore::new(dialect, url);
    let scope = format!("fixture-{}", uuid::Uuid::new_v4().simple());
    let mut lease = store.acquire(&scope).unwrap();
    assert!(store.acquire(&scope).is_err());
    let previous = lease.load().unwrap();
    assert_eq!(previous, DefinitionSnapshot::default());
    let saved = DefinitionSnapshot {
        ready_hash: "sha256:sdk-local-fixture".into(),
        ..previous
    };
    lease.save(&saved).unwrap();
    assert_eq!(lease.load().unwrap(), saved);
    drop(lease);
    assert_eq!(store.acquire(&scope).unwrap().load().unwrap(), saved);
}

#[tokio::test]
async fn sqlite_uses_explicit_schema_and_checkpoints_before_releasing() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("definitions.sqlite");
    let url = format!("sqlite://{}", path.display());
    let store = SqlDefinitionStore::new(DefinitionDialect::Sqlite, &url);
    assert!(store.acquire("fixture").is_err());
    assert!(!path.exists());
    let options = sqlx::sqlite::SqliteConnectOptions::from_str(&url)
        .unwrap()
        .create_if_missing(true);
    let mut conn = SqliteConnection::connect_with(&options).await.unwrap();
    assert!(store.acquire("fixture").is_err());
    for statement in DefinitionDialect::Sqlite.schema() {
        sqlx::query(statement).execute(&mut conn).await.unwrap();
    }
    checkpoint(DefinitionDialect::Sqlite, &url);
}

#[test]
#[ignore = "requires an isolated, pre-migrated PostgreSQL fixture"]
fn postgres_advisory_lock_and_checkpoint() {
    let url = std::env::var("ENVAI_TEST_POSTGRES_DSN").expect("configure isolated fixture");
    checkpoint(DefinitionDialect::Postgres, &url);
}

#[test]
#[ignore = "requires an isolated, pre-migrated MySQL fixture"]
fn mysql_owned_lock_and_checkpoint() {
    let url = std::env::var("ENVAI_TEST_MYSQL_DSN").expect("configure isolated fixture");
    checkpoint(DefinitionDialect::MySql, &url);
}
