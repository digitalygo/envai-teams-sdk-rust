use crate::Error;
use serde_json::Value;

pub fn capability_features(document: &Value) -> Result<Vec<String>, Error> {
    const ERROR: Error =
        Error::Protocol("capabilities features must be a string array or boolean map");
    match document.get("features") {
        Some(Value::Array(entries)) => entries
            .iter()
            .map(|value| value.as_str().map(str::to_owned).ok_or(ERROR))
            .collect(),
        Some(Value::Object(entries)) => entries
            .iter()
            .filter_map(|(name, value)| match value.as_bool() {
                Some(true) => Some(Ok(name.clone())),
                Some(false) => None,
                None => Some(Err(ERROR)),
            })
            .collect(),
        _ => Err(ERROR),
    }
}
use crate::Operation;
use std::sync::Arc;
use std::{
    collections::HashMap,
    sync::{Mutex, OnceLock},
};

pub(crate) fn native_mutation(op: Operation) -> Option<(&'static str, &'static [&'static str])> {
    match op {
        Operation::DeliverWorkflowResult => Some(("NativeDeliveryRequest", &["native_deliveries"])),
        Operation::DelegateToTeam => Some((
            "TeamDelegationRequest",
            &["cross_team_delegation", "delegated_job_lifecycle"],
        )),
        Operation::ClassifyPhase => Some(("PhaseClassificationRequest", &["phase_classification"])),
        Operation::ClassifyChoice => Some((
            "ChoiceClassificationRequest",
            &["finite_choice_classification"],
        )),
        Operation::StartIndependentJob => Some(("IndependentJobRequest", &["independent_jobs"])),
        _ => None,
    }
}

pub(crate) fn native_response(op: Operation) -> Option<&'static str> {
    match op {
        Operation::DeliverWorkflowResult => Some("NativeDeliveryReceipt"),
        Operation::DelegateToTeam => Some("TeamDelegationReceipt"),
        Operation::GetDetachedTask => Some("DetachedTaskSnapshot"),
        Operation::ClassifyPhase => Some("PhaseClassificationResult"),
        Operation::ClassifyChoice => Some("ChoiceClassificationResult"),
        Operation::StartIndependentJob => Some("IndependentJobReceipt"),
        _ => None,
    }
}

pub(crate) fn validate_schema(name: &'static str, value: &Value) -> Result<(), Error> {
    static VALIDATORS: OnceLock<Mutex<HashMap<&'static str, Arc<jsonschema::Validator>>>> =
        OnceLock::new();
    let validator = {
        let mut cache = VALIDATORS
            .get_or_init(|| Mutex::new(HashMap::new()))
            .lock()
            .map_err(|_| Error::Protocol("contract validator unavailable"))?;
        if let Some(validator) = cache.get(name) {
            validator.clone()
        } else {
            let openapi: Value =
                serde_json::from_str(include_str!("../contracts/openapi-effective.json"))?;
            let root = serde_json::json!({
                "$schema": "https://json-schema.org/draft/2020-12/schema",
                "components": openapi["components"],
                "$ref": format!("#/components/schemas/{name}")
            });
            let compiled = Arc::new(
                jsonschema::options()
                    .should_validate_formats(true)
                    .build(&root)
                    .map_err(|_| Error::Protocol("contract schema unavailable"))?,
            );
            cache.insert(name, compiled.clone());
            compiled
        }
    };
    if validator.is_valid(value) {
        Ok(())
    } else {
        Err(Error::Protocol(
            "payload does not match the published contract",
        ))
    }
}
pub(crate) fn native_extension(params: &crate::Params) -> bool {
    params.headers.iter().any(|(name, value)| {
        name.eq_ignore_ascii_case("x-envai-extensions") && value == "native-tasks-v1"
    })
}

/// Validate newly exposed operation payloads against the exact pinned schema,
/// including inline response objects. Existing project compatibility behavior
/// is intentionally not replaced by a global stricter decoder.
pub(crate) fn validate_scoped_schema(
    op: Operation,
    status: Option<u16>,
    value: &Value,
) -> Result<(), Error> {
    type ScopedValidators = HashMap<(String, Option<u16>), Arc<jsonschema::Validator>>;
    static VALIDATORS: OnceLock<Mutex<ScopedValidators>> = OnceLock::new();
    let key = (op.id().to_owned(), status);
    let validator = {
        let mut cache = VALIDATORS
            .get_or_init(|| Mutex::new(HashMap::new()))
            .lock()
            .map_err(|_| Error::Protocol("contract validator unavailable"))?;
        if let Some(validator) = cache.get(&key) {
            validator.clone()
        } else {
            let openapi: Value =
                serde_json::from_str(include_str!("../contracts/openapi-effective.json"))?;
            let spec = op.spec();
            let document = &openapi["paths"][spec.path][spec.method.to_ascii_lowercase()];
            let schema = match status {
                None => &document["requestBody"]["content"]["application/json"]["schema"],
                Some(status) => {
                    &document["responses"][status.to_string()]["content"]["application/json"]
                        ["schema"]
                }
            };
            if !schema.is_object() {
                return Err(Error::Protocol("scoped contract schema unavailable"));
            }
            let mut root = schema.clone();
            let object = root
                .as_object_mut()
                .ok_or(Error::Protocol("scoped contract schema unavailable"))?;
            object.insert(
                "$schema".into(),
                Value::String("https://json-schema.org/draft/2020-12/schema".into()),
            );
            object.insert("components".into(), openapi["components"].clone());
            let compiled = Arc::new(
                jsonschema::options()
                    .should_validate_formats(true)
                    .build(&root)
                    .map_err(|_| Error::Protocol("scoped contract schema unavailable"))?,
            );
            cache.insert(key, compiled.clone());
            compiled
        }
    };
    if validator.is_valid(value) {
        Ok(())
    } else {
        Err(Error::Protocol(
            "payload does not match the published scoped contract",
        ))
    }
}
