use serde_json::{Map, Value};

const TOKEN_KINDS: &[&str] = &[
    "AGE",
    "AMOUNT",
    "BUILDINGNUM",
    "CATASTO",
    "CF",
    "CITY",
    "CREDITCARDNUMBER",
    "DATE",
    "DOCID",
    "EMAIL",
    "FULLNAME",
    "GENDER",
    "IBAN",
    "ID_DOC",
    "IPADDR",
    "ORG",
    "PIVA",
    "PROVINCE",
    "STREET",
    "TARGA",
    "TELEPHONENUM",
    "TIME",
    "URL",
    "ZIPCODE",
];

const RESOLVERS: &[&str] = &[
    "chat_attachment_protected_text",
    "chat_attachment_ocr_pii",
    "chat_attachment_direct_text_pii",
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct Privacy {
    pub(crate) protected: bool,
    pub(crate) protected_attachments: bool,
}

pub(crate) fn message(body: &Value) -> Result<Privacy, &'static str> {
    let fields = body.as_object().ok_or("message must be an object")?;
    reject_aliases(
        fields,
        &[
            "anonymize",
            "dictionary",
            "attachment_ids",
            "protected_context",
            "tool_pii_fields",
            "resume_after_seq",
        ],
    )?;
    let protected = match fields.get("anonymize") {
        None => false,
        Some(Value::Bool(value)) => *value,
        _ => return Err("anonymize must be a boolean"),
    };
    if let Some(value) = fields.get("protected_context") {
        if !protected || crate::contract::validate_schema("ProtectedContextInput", value).is_err() {
            return Err("invalid certified protected context");
        }
        dictionary(
            value
                .get("dictionary")
                .ok_or("missing certified dictionary")?,
            true,
        )?;
    }
    if let Some(value) = fields.get("resume_after_seq") {
        let cursor = value
            .as_u64()
            .filter(|n| *n <= 4503599627370495)
            .ok_or("invalid protected resume cursor")?;
        if !protected
            || fields
                .get("protected_context")
                .and_then(|ctx| ctx.get("source_seq"))
                .and_then(Value::as_u64)
                .is_some_and(|seq| seq > cursor)
        {
            return Err("invalid protected resume cursor");
        }
    }
    if fields.contains_key("tool_pii_fields")
        && crate::contract::validate_schema("ChatMessageRequest", body).is_err()
    {
        return Err("invalid tool privacy selections");
    }
    if let Some(value) = fields.get("dictionary") {
        let dictionary = dictionary(value, true)?;
        if !dictionary.is_empty() && !protected {
            return Err("a nonempty dictionary requires anonymize=true");
        }
    }
    let has_attachments = match fields.get("attachment_ids") {
        None => false,
        Some(Value::Array(ids)) if ids.iter().all(Value::is_string) => !ids.is_empty(),
        _ => return Err("attachment_ids must be an array of strings"),
    };
    Ok(Privacy {
        protected,
        protected_attachments: protected && has_attachments,
    })
}

pub(crate) fn check_capabilities(
    privacy: Privacy,
    features: &[String],
) -> Result<(), &'static str> {
    if privacy.protected && !features.iter().any(|f| f == "pii_anonymization") {
        return Err("server does not advertise pii_anonymization");
    }
    if privacy.protected_attachments && !features.iter().any(|f| RESOLVERS.contains(&f.as_str())) {
        return Err("server does not advertise a protected attachment resolver");
    }
    Ok(())
}

pub(crate) fn check_acceptance(status: u16, body: &Value) -> Result<(), &'static str> {
    const REASON: &str =
        "protected message acceptance did not confirm privacy; do not retry an uncertain mutation";
    let fields = body.as_object().ok_or(REASON)?;
    if status != 202
        || reject_aliases(fields, &["status", "anonymize", "turn_id"]).is_err()
        || fields.get("status").and_then(Value::as_str) != Some("accepted")
        || fields.get("anonymize").and_then(Value::as_bool) != Some(true)
        || !fields
            .get("turn_id")
            .and_then(Value::as_str)
            .is_some_and(|id| valid_id(id, "cmpl_"))
    {
        return Err(REASON);
    }
    Ok(())
}

pub(crate) fn check_recovery(
    body: &Value,
    chat_id: &str,
    turn_id: Option<&str>,
) -> Result<(), &'static str> {
    const SCOPE: &str = "dictionary recovery did not match the requested scope";
    let fields = body.as_object().ok_or(SCOPE)?;
    if !valid_id(chat_id, "cht_")
        || fields.get("chat_id").and_then(Value::as_str) != Some(chat_id)
        || fields
            .get("dictionary_revision")
            .and_then(Value::as_u64)
            .unwrap_or_default()
            == 0
    {
        return Err(SCOPE);
    }
    let key = match turn_id {
        None if fields.len() == 3 => "dictionary",
        Some(id)
            if fields.len() == 4
                && valid_id(id, "cmpl_")
                && fields.get("turn_id").and_then(Value::as_str) == Some(id) =>
        {
            "dictionary_delta"
        }
        _ => return Err(SCOPE),
    };
    dictionary(fields.get(key).ok_or(SCOPE)?, false)?;
    Ok(())
}

fn reject_aliases(fields: &Map<String, Value>, names: &[&str]) -> Result<(), &'static str> {
    if fields.keys().any(|key| {
        names
            .iter()
            .any(|name| key.as_str() != *name && key.eq_ignore_ascii_case(name))
    }) {
        return Err("ambiguous privacy field");
    }
    Ok(())
}

fn dictionary(value: &Value, check_total: bool) -> Result<&Map<String, Value>, &'static str> {
    let entries = value.as_object().ok_or("dictionary must be an object")?;
    if entries.len() > 10_000 {
        return Err("dictionary has too many entries");
    }
    let mut total = 0usize;
    for (key, value) in entries {
        let count = value
            .as_str()
            .ok_or("dictionary values must be strings")?
            .chars()
            .take(4097)
            .count();
        if !valid_token(key) || !(1..=4096).contains(&count) {
            return Err("dictionary does not satisfy the placeholder and value constraints");
        }
        total += count;
        if check_total && total > 1_048_576 {
            return Err("dictionary exceeds the aggregate character limit");
        }
    }
    Ok(entries)
}

fn valid_token(key: &str) -> bool {
    let Some((kind, number)) = key
        .strip_prefix('[')
        .and_then(|inner| inner.strip_suffix(']'))
        .and_then(|inner| inner.rsplit_once('_'))
    else {
        return false;
    };
    TOKEN_KINDS.contains(&kind)
        && (1..=9).contains(&number.len())
        && !number.starts_with('0')
        && number.bytes().all(|byte| byte.is_ascii_digit())
}

fn valid_id(id: &str, prefix: &str) -> bool {
    let Some(suffix) = id.strip_prefix(prefix) else {
        return false;
    };
    suffix.len() == 26
        && matches!(suffix.as_bytes().first(), Some(b'0'..=b'7'))
        && suffix
            .bytes()
            .all(|byte| (b"0123456789abcdefghjkmnpqrstvwxyz").contains(&byte.to_ascii_lowercase()))
}

impl From<crate::models::ProtectedContextResponse> for crate::models::ProtectedContextInput {
    fn from(snapshot: crate::models::ProtectedContextResponse) -> Self {
        Self {
            turn_id: snapshot.turn_id,
            source_seq: snapshot.source_seq,
            messages: snapshot.messages,
            dictionary_revision: snapshot.dictionary_revision,
            receipt: snapshot.receipt,
            dictionary: snapshot.dictionary,
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    const CHAT: &str = "cht_01j5abcdefghjkmnpqrstvwxyz";
    const TURN: &str = "cmpl_01j5abcdefghjkmnpqrstvwxyz";

    #[test]
    fn protected_message_fails_closed_before_request() {
        for input in [
            json!({"message":"x","dictionary":{"[CITY_1]":"Synthetic"}}),
            json!({"message":"x","anonymize":true,"dictionary":{"[CITY_01]":"Synthetic"}}),
            json!({"message":"x","anonymize":true,"dictionary":{"[CITY_1]":""}}),
            json!({"message":"x","anonymize":null}),
            json!({"message":"x","attachment_ids":null}),
            json!({"message":"x","Anonymize":true}),
        ] {
            assert!(message(&input).is_err());
        }
        let privacy = message(&json!({
            "message":"x","anonymize":true,"dictionary":{"[ID_DOC_2]":"Synthetic"},
            "attachment_ids":["catt_fixture"]
        }))
        .unwrap();
        assert!(check_capabilities(privacy, &["pii_anonymization".into()]).is_err());
        assert!(check_capabilities(
            privacy,
            &["pii_anonymization".into(), "chat_attachment_ocr_pii".into(),],
        )
        .is_ok());
    }

    #[test]
    fn acknowledgement_requires_exact_positive_fields_and_202() {
        let receipt = json!({"status":"accepted","anonymize":true,"turn_id":TURN});
        assert!(check_acceptance(202, &receipt).is_ok());
        assert!(check_acceptance(200, &receipt).is_err());
        assert!(check_acceptance(
            202,
            &json!({"status":"accepted","anonymize":true,"Anonymize":false,"turn_id":TURN})
        )
        .is_err());
        assert!(check_acceptance(202, &json!({"status":"accepted","turn_id":TURN})).is_err());
    }

    #[test]
    fn dictionary_response_is_scoped_and_contains_only_expected_fields() {
        let receipt = json!({"chat_id":CHAT,"turn_id":TURN,"dictionary_revision":1,
            "dictionary_delta":{"[CITY_1]":"Synthetic"}});
        assert!(check_recovery(&receipt, CHAT, Some(TURN)).is_ok());
        assert!(check_recovery(&receipt, CHAT, None).is_err());
        assert!(check_recovery(&receipt, CHAT, Some("cmpl_01j5abcdefghjkmnpqrstvwxy0")).is_err());
    }
}
