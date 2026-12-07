//! Typeform API client for Laravel for Rust: forms, responses, webhooks, themes, images and
//! workspaces.

use std::fmt;

use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;
use laravel::http::client::{self, PendingRequest};
use serde_json::{Value, json};

/// Package config, read from `TYPEFORM_*` env vars.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeformConfig {
    /// Personal access token, `TYPEFORM_API_KEY`.
    pub api_key: String,
    /// `TYPEFORM_BASE_URL`, default `https://api.typeform.com` (`https://api.eu.typeform.com` for
    /// EU data residency).
    pub base_url: String,
}

impl Default for TypeformConfig {
    fn default() -> Self {
        Self {
            api_key: String::new(),
            base_url: "https://api.typeform.com".into(),
        }
    }
}

/// A failed call.
#[derive(Debug)]
pub enum TypeformError {
    /// Typeform refused the call: its `description` (or `code`), the HTTP status and the whole
    /// body.
    Api {
        status: u16,
        message: String,
        body: Value,
    },
    Http(client::Error),
}

impl fmt::Display for TypeformError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Api { message, .. } => f.write_str(message),
            Self::Http(error) => write!(f, "Typeform request failed: {error}"),
        }
    }
}

impl std::error::Error for TypeformError {}

pub type Result<T> = std::result::Result<T, TypeformError>;

/// Listing filters; unset ones are not sent.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Listing<'a> {
    pub page_size: Option<u32>,
    pub page: Option<u32>,
    pub search: Option<&'a str>,
    /// Forms only.
    pub workspace_id: Option<&'a str>,
}

impl Listing<'_> {
    fn query(&self) -> Vec<(&'static str, String)> {
        let mut query = Vec::new();
        query.extend(self.page_size.map(|n| ("page_size", n.to_string())));
        query.extend(self.page.map(|n| ("page", n.to_string())));
        query.extend(self.workspace_id.map(|v| ("workspace_id", v.to_owned())));
        query.extend(self.search.map(|v| ("search", v.to_owned())));
        query
    }
}

/// Typeform API client.
#[derive(Debug, Clone, Default)]
pub struct Typeform {
    config: TypeformConfig,
}

#[allow(clippy::missing_errors_doc)]
impl Typeform {
    #[must_use]
    pub fn new(config: TypeformConfig) -> Self {
        Self { config }
    }

    async fn send(&self, request: impl FnOnce(PendingRequest) -> PendingRequest) -> Result<Value> {
        let pending = PendingRequest::new()
            .base_url(self.config.base_url.trim_end_matches('/'))
            .token(&self.config.api_key)
            .accept_json();
        let response = request(pending).send().await.map_err(TypeformError::Http)?;
        let body: Value = response.json().unwrap_or(Value::Null);
        if response.failed() {
            let status = response.status().as_u16();
            let message = body["description"]
                .as_str()
                .or_else(|| body["code"].as_str())
                .map_or_else(
                    || format!("Typeform API error (HTTP {status})."),
                    str::to_owned,
                );
            return Err(TypeformError::Api {
                status,
                message,
                body,
            });
        }
        Ok(body)
    }

    pub async fn get(&self, path: &str, query: Vec<(&str, String)>) -> Result<Value> {
        self.send(|r| r.get(path).query(query)).await
    }

    pub async fn post(&self, path: &str, body: Value) -> Result<Value> {
        self.send(|r| r.post(path).json(body)).await
    }

    pub async fn put(&self, path: &str, body: Value) -> Result<Value> {
        self.send(|r| r.put(path).json(body)).await
    }

    /// Deletes answer `204 No Content`: `Value::Null`.
    pub async fn delete(&self, path: &str, query: Vec<(&str, String)>) -> Result<Value> {
        self.send(|r| r.delete(path).query(query)).await
    }

    // Forms

    pub async fn forms(&self, listing: &Listing<'_>) -> Result<Value> {
        self.get("/forms", listing.query()).await
    }

    pub async fn form(&self, id: &str) -> Result<Value> {
        self.get(&format!("/forms/{id}"), Vec::new()).await
    }

    pub async fn create_form(&self, title: &str, workspace_id: Option<&str>) -> Result<Value> {
        let mut body = json!({ "title": title });
        if let Some(id) = workspace_id {
            body["workspace"] =
                json!({ "href": format!("https://api.typeform.com/workspaces/{id}") });
        }
        self.post("/forms", body).await
    }

    /// Replaces the whole form definition.
    pub async fn update_form(&self, id: &str, attributes: Value) -> Result<Value> {
        self.put(&format!("/forms/{id}"), attributes).await
    }

    pub async fn delete_form(&self, id: &str) -> Result<Value> {
        self.delete(&format!("/forms/{id}"), Vec::new()).await
    }

    // Responses

    /// `filters`: `page_size`, `since`, `until`, `after`, `before`, `completed`, `query`, ...
    pub async fn responses(&self, form_id: &str, filters: &[(&str, &str)]) -> Result<Value> {
        let query = filters.iter().map(|(k, v)| (*k, (*v).to_owned())).collect();
        self.get(&format!("/forms/{form_id}/responses"), query)
            .await
    }

    pub async fn delete_responses(&self, form_id: &str, response_ids: &[&str]) -> Result<Value> {
        self.delete(
            &format!("/forms/{form_id}/responses"),
            vec![("included_response_ids", response_ids.join(","))],
        )
        .await
    }

    // Webhooks

    pub async fn webhooks(&self, form_id: &str) -> Result<Value> {
        self.get(&format!("/forms/{form_id}/webhooks"), Vec::new())
            .await
    }

    pub async fn webhook(&self, form_id: &str, tag: &str) -> Result<Value> {
        self.get(&format!("/forms/{form_id}/webhooks/{tag}"), Vec::new())
            .await
    }

    /// Creates or updates the webhook named `tag`.
    pub async fn create_webhook(
        &self,
        form_id: &str,
        tag: &str,
        url: &str,
        enabled: bool,
    ) -> Result<Value> {
        self.put(
            &format!("/forms/{form_id}/webhooks/{tag}"),
            json!({ "url": url, "enabled": enabled }),
        )
        .await
    }

    pub async fn delete_webhook(&self, form_id: &str, tag: &str) -> Result<Value> {
        self.delete(&format!("/forms/{form_id}/webhooks/{tag}"), Vec::new())
            .await
    }

    // Themes, images, workspaces

    pub async fn themes(&self, listing: &Listing<'_>) -> Result<Value> {
        self.get("/themes", listing.query()).await
    }

    pub async fn theme(&self, id: &str) -> Result<Value> {
        self.get(&format!("/themes/{id}"), Vec::new()).await
    }

    pub async fn create_theme(&self, name: &str, font: Option<&str>) -> Result<Value> {
        let mut body = json!({ "name": name });
        if let Some(font) = font {
            body["font"] = json!(font);
        }
        self.post("/themes", body).await
    }

    pub async fn delete_theme(&self, id: &str) -> Result<Value> {
        self.delete(&format!("/themes/{id}"), Vec::new()).await
    }

    pub async fn images(&self) -> Result<Value> {
        self.get("/images", Vec::new()).await
    }

    pub async fn image(&self, id: &str) -> Result<Value> {
        self.get(&format!("/images/{id}"), Vec::new()).await
    }

    pub async fn workspaces(&self, listing: &Listing<'_>) -> Result<Value> {
        self.get("/workspaces", listing.query()).await
    }

    pub async fn workspace(&self, id: &str) -> Result<Value> {
        self.get(&format!("/workspaces/{id}"), Vec::new()).await
    }
}

/// Reads `TYPEFORM_*` and registers a shared [`Typeform`] (`Inject<Typeform>`).
pub struct TypeformServiceProvider;

impl ServiceProvider for TypeformServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        let defaults = TypeformConfig::default();
        config.set(TypeformConfig {
            api_key: env.get("TYPEFORM_API_KEY").unwrap_or_default(),
            base_url: env
                .get::<String>("TYPEFORM_BASE_URL")
                .filter(|v| !v.is_empty())
                .unwrap_or(defaults.base_url),
        });
    }

    fn register(&self, app: &mut Registrar) {
        let config = app.config().section::<TypeformConfig>().clone();
        app.instance(Typeform::new(config));
    }
}
