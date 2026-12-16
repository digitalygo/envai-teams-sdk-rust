use std::pin::Pin;

use futures_core::Stream;
use futures_util::stream;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::{
    models::{
        CompletionCollection, ProjectActivityAnalytics, ProjectActivityAnalyticsResource,
        ProjectEventTypeFilters, ProjectEventTypeFiltersResource, ProjectLogCollection,
        UsageReportCollection,
    },
    Client, Error, Operation, Params, Payload,
};

pub type PageStream<T> = Pin<Box<dyn Stream<Item = Result<T, Error>> + Send>>;

struct Pages {
    client: Client,
    operation: Operation,
    params: Params,
    next: u64,
}

fn pages<T>(
    client: Client,
    operation: Operation,
    params: Params,
    meta: fn(&T) -> &Value,
) -> PageStream<T>
where
    T: DeserializeOwned + Send + 'static,
{
    let start = match params.query.get("page") {
        None => Some(1),
        Some(values) => match values.as_slice() {
            [value] => value.parse::<u64>().ok().filter(|page| *page > 0),
            _ => None,
        },
    };
    let Some(next) = start else {
        return Box::pin(stream::once(async { Err(Error::Parameter("page".into())) }));
    };
    let state = Pages {
        client,
        operation,
        params,
        next,
    };
    Box::pin(stream::unfold(Some(state), move |state| async move {
        let mut state = state?;
        let mut params = Params {
            path: state.params.path.clone(),
            query: state.params.query.clone(),
            headers: state.params.headers.clone(),
        };
        params
            .query
            .insert("page".into(), vec![state.next.to_string()]);
        let page: T = match state
            .client
            .json(state.operation, params, Payload::None)
            .await
        {
            Ok(page) => page,
            Err(error) => return Some((Err(error), None)),
        };
        let metadata = meta(&page);
        let last = metadata.get("last_page").and_then(Value::as_u64);
        if metadata.get("current_page").and_then(Value::as_u64) != Some(state.next)
            || last.is_none_or(|last| last < state.next)
        {
            return Some((Err(Error::Protocol("invalid pagination metadata")), None));
        }
        let next = if last != Some(state.next) {
            state.next += 1;
            Some(state)
        } else {
            None
        };
        Some((Ok(page), next))
    }))
}

impl Client {
    /// Follow numeric pages on the configured origin. Dropping the stream stops fetching.
    pub fn completion_pages(&self, params: Params) -> PageStream<CompletionCollection> {
        pages(self.clone(), Operation::ListCompletions, params, |page| {
            &page.meta
        })
    }

    pub fn project_usage_pages(&self, params: Params) -> PageStream<UsageReportCollection> {
        pages(self.clone(), Operation::GetProjectUsage, params, |page| {
            &page.meta
        })
    }

    pub fn project_log_pages(&self, mut params: Params) -> PageStream<ProjectLogCollection> {
        if params
            .query
            .get("view")
            .is_some_and(|view| !matches!(view.as_slice(), [name] if name == "events"))
        {
            return Box::pin(stream::once(async { Err(Error::Parameter("view".into())) }));
        }
        params.query.insert("view".into(), vec!["events".into()]);
        pages(self.clone(), Operation::GetProjectLogs, params, |page| {
            &page.meta
        })
    }
}

fn set_log_view(params: &mut Params, view: &'static str) -> Result<(), Error> {
    if params
        .query
        .get("view")
        .is_some_and(|value| !matches!(value.as_slice(), [name] if name == view))
    {
        return Err(Error::Parameter("view".into()));
    }
    params.query.insert("view".into(), vec![view.into()]);
    Ok(())
}

impl Client {
    pub async fn project_log_events(
        &self,
        mut params: Params,
    ) -> Result<ProjectLogCollection, Error> {
        set_log_view(&mut params, "events")?;
        let body = self.get_project_logs(params).await?;
        crate::contract::validate_schema("ProjectLogCollection", &body)?;
        Ok(serde_json::from_value(body)?)
    }

    pub async fn project_log_analytics(
        &self,
        mut params: Params,
    ) -> Result<ProjectActivityAnalytics, Error> {
        set_log_view(&mut params, "analytics")?;
        let body = self.get_project_logs(params).await?;
        crate::contract::validate_schema("ProjectActivityAnalyticsResource", &body)?;
        let result: ProjectActivityAnalyticsResource = serde_json::from_value(body)?;
        Ok(*result.data)
    }

    pub async fn project_log_filter_catalog(
        &self,
        mut params: Params,
    ) -> Result<ProjectEventTypeFilters, Error> {
        set_log_view(&mut params, "filters")?;
        let body = self.get_project_logs(params).await?;
        crate::contract::validate_schema("ProjectEventTypeFiltersResource", &body)?;
        let result: ProjectEventTypeFiltersResource = serde_json::from_value(body)?;
        Ok(*result.data)
    }
}

#[cfg(test)]
mod tests {
    use futures_util::StreamExt;
    use serde_json::json;
    use tokio::{
        io::{AsyncReadExt, AsyncWriteExt},
        net::TcpListener,
    };

    use super::*;

    #[tokio::test]
    async fn uses_numeric_pages_and_does_not_follow_links() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}/api/v1", listener.local_addr().unwrap());
        let client = Client::new(&base, Some("synthetic-key"), None).unwrap();
        let handler = tokio::spawn(async move {
            for number in [1, 2] {
                let (mut socket, _) = listener.accept().await.unwrap();
                let mut request = Vec::new();
                while !request.ends_with(b"\r\n\r\n") {
                    let mut part = [0; 512];
                    let n = socket.read(&mut part).await.unwrap();
                    assert!(n > 0);
                    request.extend_from_slice(&part[..n]);
                }
                let first = String::from_utf8_lossy(&request)
                    .lines()
                    .next()
                    .unwrap()
                    .to_owned();
                assert!(first.contains(&format!("page={number}")), "{first}");
                let body = json!({"data":[],"meta":{"current_page":number,"last_page":2},
                    "links":{"next":"https://example.invalid/do-not-follow"}})
                .to_string();
                let response=format!("HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",body.len());
                socket.write_all(response.as_bytes()).await.unwrap();
            }
        });
        let mut params = Params::default();
        params
            .path
            .insert("project_id".into(), "fixture-project".into());
        let mut pages = client.project_usage_pages(params);
        assert_eq!(pages.next().await.unwrap().unwrap().meta["current_page"], 1);
        assert_eq!(pages.next().await.unwrap().unwrap().meta["current_page"], 2);
        assert!(pages.next().await.is_none());
        handler.await.unwrap();
    }
}
