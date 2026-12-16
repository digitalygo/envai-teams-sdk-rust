use crate::{models::ChatAttachment, Client, Error, Operation, Params, Payload};
use reqwest::multipart::{Form, Part};
use serde_json::Value;
use std::time::Duration;
use tokio::time::{sleep_until, timeout_at, Instant};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AttachmentMode {
    Native,
    ProtectedText,
}

impl AttachmentMode {
    fn wire(self) -> &'static str {
        match self {
            Self::Native => "native",
            Self::ProtectedText => "protected_text",
        }
    }
}

impl Client {
    /// Uploads a named file part. None omits the mode field and preserves the native default.
    pub async fn upload_attachment(
        &self,
        params: Params,
        file: Part,
        mode: Option<AttachmentMode>,
    ) -> Result<ChatAttachment, Error> {
        if params
            .headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case("idempotency-key"))
            .is_none_or(|(_, value)| value.trim().is_empty())
        {
            return Err(Error::Parameter("Idempotency-Key".into()));
        }
        let features = self.privacy_capabilities().await?;
        for feature in ["chat_attachments", "chat_attachment_originals"] {
            if !features.iter().any(|value| value == feature) {
                return Err(Error::Unsupported(feature));
            }
        }
        if mode == Some(AttachmentMode::ProtectedText)
            && !features
                .iter()
                .any(|value| value == "chat_attachment_protected_text")
        {
            return Err(Error::Unsupported("chat_attachment_protected_text"));
        }
        let mut form = Form::new().part("file", file);
        if let Some(mode) = mode {
            form = form.text("mode", mode.wire());
        }
        let value: Value = self
            .json(
                Operation::UploadChatAttachment,
                params,
                Payload::Multipart(form),
            )
            .await?;
        if mode == Some(AttachmentMode::ProtectedText)
            && (value.get("mode").and_then(Value::as_str) != Some("protected_text")
                || value.as_object().is_some_and(|fields| {
                    fields
                        .keys()
                        .any(|key| key != "mode" && key.eq_ignore_ascii_case("mode"))
                }))
        {
            return Err(Error::Protocol(
                "upload did not confirm protected_text mode; outcome is unknown",
            ));
        }
        Ok(serde_json::from_value(value)?)
    }

    pub async fn wait_for_attachment(
        &self,
        workspace_id: &str,
        chat_id: &str,
        attachment_id: &str,
        interval: Duration,
        timeout: Duration,
    ) -> Result<ChatAttachment, Error> {
        if interval.is_zero() || timeout.is_zero() {
            return Err(Error::Parameter("polling bounds".into()));
        }
        let deadline = Instant::now()
            .checked_add(timeout)
            .ok_or_else(|| Error::Parameter("timeout".into()))?;
        loop {
            let params = Params {
                path: [
                    ("workspace_id".into(), workspace_id.into()),
                    ("chat_id".into(), chat_id.into()),
                    ("attachment_id".into(), attachment_id.into()),
                ]
                .into(),
                ..Params::default()
            };
            let attachment = timeout_at(deadline, self.get_chat_attachment(params))
                .await
                .map_err(|_| Error::Protocol("attachment wait elapsed"))??;
            if attachment.workspace_id != workspace_id
                || attachment.chat_id != chat_id
                || attachment.attachment_id != attachment_id
            {
                return Err(Error::Protocol("attachment identity mismatch"));
            }
            if matches!(attachment.lifecycle.as_str(), "deleting" | "deleted")
                || attachment.conversion.status == "completed"
                || attachment.conversion.status == "failed" && !attachment.conversion.recoverable
                || attachment.conversion.status == "not_required" && attachment.lifecycle == "ready"
            {
                return Ok(attachment);
            }
            let wake = Instant::now()
                .checked_add(interval)
                .unwrap_or(deadline)
                .min(deadline);
            sleep_until(wake).await;
            if Instant::now() >= deadline {
                return Err(Error::Protocol("attachment wait elapsed"));
            }
        }
    }
}
