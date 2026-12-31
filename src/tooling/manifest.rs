use super::{failure, Result};
use serde::de::{Error as _, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::path::Path;

pub type DefinitionPayload = BTreeMap<String, Value>;

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct DefinitionManifest {
    pub format_version: String,
    pub tools: BTreeMap<String, DefinitionPayload>,
    pub agents: BTreeMap<String, DefinitionPayload>,
    pub teams: BTreeMap<String, DefinitionPayload>,
}

impl Default for DefinitionManifest {
    fn default() -> Self {
        Self {
            format_version: "1".into(),
            tools: BTreeMap::new(),
            agents: BTreeMap::new(),
            teams: BTreeMap::new(),
        }
    }
}

pub(crate) fn hash(value: &impl Serialize) -> Result<String> {
    let canonical = serde_json_canonicalizer::to_vec(value)?;
    Ok(format!("sha256:{:x}", Sha256::digest(canonical)))
}

pub(crate) fn field<'a>(p: &'a DefinitionPayload, key: &str) -> &'a str {
    p.get(key).and_then(Value::as_str).unwrap_or_default()
}

pub(crate) fn named_set(value: &Value) -> Value {
    let mut by = BTreeMap::new();
    if let Some(items) = value.as_array() {
        for item in items {
            if let Some(name) = item
                .get("name")
                .and_then(Value::as_str)
                .filter(|n| !n.is_empty())
            {
                by.entry(name).or_insert(item.clone());
            }
        }
    }
    Value::Array(by.into_values().collect())
}

pub(crate) fn resource_hash(kind: &str, key: &str, value: &DefinitionPayload) -> Result<String> {
    let mut manifest = DefinitionManifest::default();
    match kind {
        "tool" => &mut manifest.tools,
        "agent" => &mut manifest.agents,
        "team" => &mut manifest.teams,
        _ => return Err(failure("unknown resource type")),
    }
    .insert(key.into(), value.clone());
    manifest.hash()
}

struct NoDuplicates(Value);

impl<'de> Deserialize<'de> for NoDuplicates {
    fn deserialize<D: Deserializer<'de>>(de: D) -> std::result::Result<Self, D::Error> {
        struct Unique;
        impl<'de> Visitor<'de> for Unique {
            type Value = NoDuplicates;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("JSON without duplicate keys")
            }
            fn visit_bool<E: serde::de::Error>(
                self,
                x: bool,
            ) -> std::result::Result<Self::Value, E> {
                Ok(NoDuplicates(Value::Bool(x)))
            }
            fn visit_i64<E: serde::de::Error>(self, x: i64) -> std::result::Result<Self::Value, E> {
                Ok(NoDuplicates(Value::from(x)))
            }
            fn visit_u64<E: serde::de::Error>(self, x: u64) -> std::result::Result<Self::Value, E> {
                Ok(NoDuplicates(Value::from(x)))
            }
            fn visit_f64<E: serde::de::Error>(self, x: f64) -> std::result::Result<Self::Value, E> {
                Ok(NoDuplicates(Value::from(x)))
            }
            fn visit_str<E: serde::de::Error>(
                self,
                x: &str,
            ) -> std::result::Result<Self::Value, E> {
                Ok(NoDuplicates(Value::from(x)))
            }
            fn visit_unit<E: serde::de::Error>(self) -> std::result::Result<Self::Value, E> {
                Ok(NoDuplicates(Value::Null))
            }
            fn visit_seq<A: SeqAccess<'de>>(
                self,
                mut a: A,
            ) -> std::result::Result<Self::Value, A::Error> {
                let mut out = Vec::new();
                while let Some(NoDuplicates(v)) = a.next_element()? {
                    out.push(v);
                }
                Ok(NoDuplicates(Value::Array(out)))
            }
            fn visit_map<A: MapAccess<'de>>(
                self,
                mut a: A,
            ) -> std::result::Result<Self::Value, A::Error> {
                let mut out = serde_json::Map::new();
                while let Some((k, NoDuplicates(v))) = a.next_entry()? {
                    if out.insert(k, v).is_some() {
                        return Err(A::Error::custom("duplicate JSON key"));
                    }
                }
                Ok(NoDuplicates(Value::Object(out)))
            }
        }
        de.deserialize_any(Unique)
    }
}

pub(crate) fn unique_json(data: &[u8]) -> Result<Value> {
    Ok(serde_json::from_slice::<NoDuplicates>(data)?.0)
}

impl DefinitionManifest {
    pub fn compile(data: &[u8]) -> Result<Self> {
        let m: Self = serde_json::from_value(unique_json(data)?)?;
        m.validate(None)?;
        Ok(m)
    }

    pub fn load(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        if !fs::metadata(path)?.is_dir() {
            return Self::compile(&fs::read(path)?);
        }
        let mut m: Self = match fs::read(path.join("manifest.json")) {
            Ok(b) => serde_json::from_value(unique_json(&b)?)?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Self::default(),
            Err(e) => return Err(e.into()),
        };
        match fs::read_dir(path.join("agents")) {
            Ok(entries) => {
                for entry in entries {
                    let entry = entry?;
                    let p = entry.path();
                    if p.extension().and_then(|v| v.to_str()) != Some("md") {
                        continue;
                    }
                    if !entry.file_type()?.is_file() {
                        return Err(failure("agent definitions must be regular files"));
                    }
                    let text = fs::read_to_string(&p)?.replace("\r\n", "\n");
                    let text = text
                        .strip_prefix("---\n")
                        .ok_or_else(|| failure("missing agent YAML frontmatter"))?;
                    let (frontmatter, body) = text
                        .split_once("\n---\n")
                        .ok_or_else(|| failure("unclosed agent YAML frontmatter"))?;
                    let mut agent: DefinitionPayload = serde_yaml::from_str(frontmatter)?;
                    agent.insert("system_prompt".into(), Value::from(body.trim()));
                    for key in ["can_write_knowledge", "can_write_skills"] {
                        agent.entry(key.into()).or_insert(Value::Bool(false));
                    }
                    let key = p
                        .file_stem()
                        .and_then(|v| v.to_str())
                        .ok_or_else(|| failure("invalid agent filename"))?;
                    if m.agents.insert(key.into(), agent).is_some() {
                        return Err(failure("duplicate agent definition"));
                    }
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e.into()),
        }
        m.validate(None)?;
        Ok(m)
    }

    pub fn hash(&self) -> Result<String> {
        let mut copy = self.clone();
        for agent in copy.agents.values_mut() {
            for key in ["tools_enabled", "external_tools_enabled"] {
                if let Some(v) = agent.get_mut(key).filter(|v| !v.is_null()) {
                    *v = named_set(v);
                }
            }
        }
        hash(&copy)
    }

    pub(crate) fn resources(&self, kind: &str) -> &BTreeMap<String, DefinitionPayload> {
        match kind {
            "tool" => &self.tools,
            "agent" => &self.agents,
            "team" => &self.teams,
            _ => unreachable!("internal resource kind"),
        }
    }

    pub fn validate(&self, models: Option<&BTreeSet<String>>) -> Result<()> {
        if self.format_version != "1" {
            return Err(failure("definition format version must be 1"));
        }
        for kind in ["tool", "agent", "team"] {
            let mut names = BTreeSet::new();
            for (key, p) in self.resources(kind) {
                let name = field(p, "name");
                if key.is_empty() || name.is_empty() || !names.insert(name) {
                    return Err(failure("empty or duplicate definition name"));
                }
                match kind {
                    "tool" => {
                        if let Some(policy) = p.get("pii") {
                            crate::contract::validate_schema("ToolPIIPolicy", policy)
                                .map_err(|_| failure("invalid tool PII policy"))?;
                        }
                        let schema = p
                            .get("parameters")
                            .ok_or_else(|| failure("missing tool parameter schema"))?;
                        let bytes = name.as_bytes();
                        if key != name
                            || bytes.len() > 255
                            || !bytes[0].is_ascii_lowercase()
                            || !bytes
                                .iter()
                                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'_')
                            || field(p, "kind") != "client"
                            || schema.get("type").and_then(Value::as_str) != Some("object")
                            || !p
                                .get("timeout_seconds")
                                .and_then(Value::as_f64)
                                .is_some_and(|t| t.fract() == 0. && (1. ..=600.).contains(&t))
                        {
                            return Err(failure("invalid client tool definition"));
                        }
                        jsonschema::options()
                            .with_retriever(OfflineSchemas)
                            .build(schema)
                            .map_err(|_| failure("invalid client tool schema"))?;
                    }
                    "agent" => {
                        let model = field(p, "model");
                        if field(p, "system_prompt").trim().is_empty()
                            || !matches!(field(p, "mode"), "primary" | "subagent")
                            || ["can_write_knowledge", "can_write_skills"]
                                .iter()
                                .any(|k| p.get(*k).and_then(Value::as_bool).is_none())
                            || (!model.is_empty() && models.is_some_and(|m| !m.contains(model)))
                            || ["config", "permissions"]
                                .iter()
                                .any(|k| p.get(*k).is_some_and(|v| !v.is_null() && !v.is_object()))
                            || p.get("config").is_some_and(contains_max_tokens)
                        {
                            return Err(failure("invalid agent definition or model"));
                        }
                        for key in ["tools_enabled", "external_tools_enabled"] {
                            if let Some(v) = p.get(key).filter(|v| !v.is_null()) {
                                let refs = v
                                    .as_array()
                                    .ok_or_else(|| failure("invalid agent tool references"))?;
                                for item in refs {
                                    let name = item
                                        .get("name")
                                        .and_then(Value::as_str)
                                        .filter(|n| !n.is_empty())
                                        .ok_or_else(|| failure("invalid tool reference"))?;
                                    if key == "external_tools_enabled"
                                        && !self.tools.contains_key(name)
                                    {
                                        return Err(failure("unresolved client tool reference"));
                                    }
                                }
                            }
                        }
                    }
                    "team" => {
                        let primary = field(p, "orchestrator_id");
                        if !self
                            .agents
                            .get(primary)
                            .is_some_and(|a| field(a, "mode") == "primary")
                        {
                            return Err(failure("team requires a primary orchestrator"));
                        }
                        let mut seen = BTreeSet::from([primary]);
                        for item in p
                            .get("members")
                            .and_then(Value::as_array)
                            .ok_or_else(|| failure("team requires members array"))?
                        {
                            let id = item
                                .get("agent_definition_id")
                                .and_then(Value::as_str)
                                .ok_or_else(|| failure("invalid team member"))?;
                            if !seen.insert(id)
                                || !self
                                    .agents
                                    .get(id)
                                    .is_some_and(|a| field(a, "mode") == "subagent")
                            {
                                return Err(failure("duplicate or unresolved team member"));
                            }
                        }
                    }
                    _ => unreachable!(),
                }
            }
        }
        Ok(())
    }
}

fn contains_max_tokens(value: &Value) -> bool {
    match value {
        Value::Object(m) => m
            .iter()
            .any(|(k, v)| k == "max_tokens" || contains_max_tokens(v)),
        Value::Array(a) => a.iter().any(contains_max_tokens),
        _ => false,
    }
}

struct OfflineSchemas;

impl jsonschema::Retrieve for OfflineSchemas {
    fn retrieve(&self, _: &jsonschema::Uri<String>) -> Result<Value> {
        Err(failure("external schema references are not supported"))
    }
}
