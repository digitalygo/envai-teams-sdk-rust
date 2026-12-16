use crate::{Error, Event};
use serde_json::Value;

const LIMIT: usize = 1024 * 1024;

#[derive(Default)]
pub(crate) struct Decoder {
    line: Vec<u8>,
    data: String,
    kind: Option<String>,
    last_id: String,
    count: usize,
    after_cr: bool,
    saw_line: bool,
}

impl Decoder {
    pub(crate) fn feed(&mut self, byte: u8) -> Result<Option<Event>, Error> {
        if self.after_cr {
            self.after_cr = false;
            if byte == b'\n' {
                return Ok(None);
            }
        }
        self.count += 1;
        if self.count > LIMIT {
            return Err(Error::ResponseTooLarge);
        }
        if !matches!(byte, b'\r' | b'\n') {
            self.line.push(byte);
            return Ok(None);
        }
        self.after_cr = byte == b'\r';
        let bytes = std::mem::take(&mut self.line);
        let mut line = std::str::from_utf8(&bytes).map_err(|_| Error::EventStream)?;
        if !self.saw_line {
            self.saw_line = true;
            line = line.strip_prefix('\u{feff}').unwrap_or(line);
        }
        if line.is_empty() {
            self.count = 0;
            let name = self.kind.take();
            if self.data.is_empty() {
                return Ok(None);
            }
            let data = std::mem::take(&mut self.data);
            let value: Value = serde_json::from_str(&data).map_err(|_| Error::EventStream)?;
            let wire = crate::wire::WireEvent::decode(&value)?;
            if name
                .as_deref()
                .is_some_and(|kind| !kind.is_empty() && kind != "message" && kind != wire.kind)
            {
                return Err(Error::Protocol(
                    "SSE event kind does not match the envelope",
                ));
            }
            return Ok(Some(Event {
                id: self.last_id.clone(),
                kind: wire.kind,
                data: value,
            }));
        }
        if line.starts_with(':') {
            return Ok(None);
        }
        let (field, raw) = line.split_once(':').unwrap_or((line, ""));
        let value = raw.strip_prefix(' ').unwrap_or(raw);
        match field {
            "data" => {
                self.data.push_str(value);
                self.data.push('\n');
            }
            "event" => self.kind = Some(value.to_owned()),
            "id" if !value.contains('\0') => self.last_id = value.to_owned(),
            _ => {}
        }
        Ok(None)
    }
}
