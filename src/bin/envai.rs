use envai_teams_sdk::tooling::{
    DefinitionManifest, DefinitionOptions, DefinitionStore, Definitions, FileDefinitionStore,
    Result,
};
use envai_teams_sdk::Client;
use serde::Serialize;
use std::env;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;

const USAGE: &str = "usage: envai definitions:{validate,plan,sync,status,state} [--path PATH] [--connection SCOPE] [--state-path PATH] [--json]";

fn value(key: &str, fallback: &str) -> String {
    env::var(key)
        .ok()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| fallback.into())
}

fn invalid(message: &'static str) -> Box<dyn std::error::Error + Send + Sync> {
    io::Error::other(message).into()
}

fn emit(value: &impl Serialize, compact: bool) -> Result<()> {
    let mut out = io::stdout().lock();
    if compact {
        serde_json::to_writer(&mut out, value)?;
    } else {
        serde_json::to_writer_pretty(&mut out, value)?;
    }
    writeln!(out)?;
    Ok(())
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    match run().await {
        Ok(code) => ExitCode::from(code),
        Err(_) => {
            eprintln!("envai: definitions command failed; check configuration, input validation and server availability");
            ExitCode::FAILURE
        }
    }
}

async fn run() -> Result<u8> {
    let mut args = env::args().skip(1);
    let Some(command) = args.next() else {
        eprintln!("{USAGE}");
        return Ok(1);
    };
    if matches!(command.as_str(), "-h" | "--help") {
        println!("{USAGE}");
        return Ok(0);
    }
    let command = command.strip_prefix("definitions:").unwrap_or(&command);
    if !matches!(command, "validate" | "plan" | "sync" | "status" | "state") {
        eprintln!("{USAGE}");
        return Ok(1);
    }
    let mut options = DefinitionOptions::default();
    let mut path = value("ENVAI_DEFINITIONS_PATH", "definitions");
    let mut scope = value("ENVAI_CONNECTION", "");
    let mut store = value("ENVAI_STATE_DRIVER", "file");
    let mut state_path = value("ENVAI_STATE_PATH", ".envai-state");
    let mut compact = false;
    let mut strict = value("ENVAI_STRICT_VALIDATION", "false").parse::<bool>()?;
    while let Some(flag) = args.next() {
        let (key, inline) = flag
            .split_once('=')
            .map_or((flag.as_str(), None), |(k, v)| (k, Some(v)));
        let enabled = || -> Result<bool> { Ok(inline.map_or(Ok(true), str::parse::<bool>)?) };
        let mut next = || {
            inline
                .map(str::to_owned)
                .or_else(|| args.next())
                .ok_or_else(|| invalid("missing flag value"))
        };
        match key {
            "-h" | "--help" => {
                println!("{USAGE}");
                return Ok(0);
            }
            "--path" => path = next()?,
            "--connection" => scope = next()?,
            "--store" => store = next()?,
            "--state-path" => state_path = next()?,
            "--only" => options.scope = next()?,
            "--json" => compact = enabled()?,
            "--dry-run" => options.dry_run = enabled()?,
            "--adopt" => options.adopt = enabled()?,
            "--overwrite-drift" => options.overwrite_drift = enabled()?,
            "--recreate-missing" => options.recreate_missing = enabled()?,
            "--prune" => options.prune = enabled()?,
            "--fail-on-drift" => options.fail_on_drift = enabled()?,
            "--strict-validation" => strict = enabled()?,
            _ => return Err(invalid("unexpected flag")),
        }
    }
    let manifest = (command != "state")
        .then(|| DefinitionManifest::load(&path))
        .transpose()?;
    if command == "validate" {
        emit(
            &serde_json::json!({"format_version":"1","valid":true,"manifest_hash":manifest.as_ref().unwrap().hash()?}),
            compact,
        )?;
        return Ok(0);
    }
    if scope.is_empty() {
        return Err(invalid("a connection scope is required"));
    }
    let store: Box<dyn DefinitionStore> = if store == "file" {
        Box::new(FileDefinitionStore {
            directory: PathBuf::from(state_path),
        })
    } else {
        #[cfg(feature = "tooling-sql")]
        {
            use envai_teams_sdk::tooling::{DefinitionDialect, SqlDefinitionStore};
            Box::new(SqlDefinitionStore::new(
                store.parse::<DefinitionDialect>()?,
                value("ENVAI_STATE_DSN", ""),
            ))
        }
        #[cfg(not(feature = "tooling-sql"))]
        {
            return Err(invalid("unsupported store without tooling-sql feature"));
        }
    };
    if command == "state" {
        emit(&store.acquire(&scope)?.load()?, compact)?;
        return Ok(0);
    }
    let manifest = manifest.as_ref().unwrap();
    if command == "status" {
        let hash = manifest.hash()?;
        let ready = hash == store.acquire(&scope)?.load()?.ready_hash;
        emit(
            &serde_json::json!({"format_version":"1","manifest_hash":hash,"manifest_ready":ready}),
            compact,
        )?;
        return Ok(if ready { 0 } else { 2 });
    }
    if strict {
        return Err(invalid(
            "strict runtime validation is unavailable in this CLI",
        ));
    }
    let base = value("ENVAI_BASE_URL", "");
    let api_key = value("ENVAI_API_KEY", "");
    if api_key.is_empty() {
        return Err(invalid("missing ENVAI_API_KEY"));
    }
    let project = env::var("ENVAI_PROJECT_ID").ok().filter(|v| !v.is_empty());
    let client = Client::new(&base, Some(&api_key), project.as_deref())?;
    let definitions = Definitions {
        remote: &client,
        store: store.as_ref(),
        scope: &scope,
    };
    if command == "plan" {
        let plan = definitions.plan(manifest, options).await?;
        let blocked = plan.operations.iter().any(|op| op.blocking);
        emit(&plan, compact)?;
        return Ok(if blocked { 2 } else { 0 });
    }
    let report = definitions.sync(manifest, options).await?;
    emit(&report, compact)?;
    Ok(match report.status {
        "succeeded" | "dry_run" => 0,
        "blocked" => 2,
        _ => 1,
    })
}
