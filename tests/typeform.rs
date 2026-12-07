use laravel::config::Env;
use laravel::http::client;
use laravel::testing::prelude::*;
use laravel_rust_typeform::{Listing, Typeform, TypeformConfig, TypeformError};
use serde_json::{Value, json};

fn typeform() -> Typeform {
    Typeform::new(TypeformConfig {
        api_key: "tfp_key".into(),
        ..TypeformConfig::default()
    })
}

fn app() -> Application {
    Application::configure()
        .replace_env(Env::default())
        .create()
}

#[tokio::test]
async fn calls_the_api() {
    app()
        .scope(async || {
            let http = client::fake().with("*", json!({ "items": [] }));
            let typeform = typeform();
            typeform.forms(&Listing { page_size: Some(10), search: Some("NPS"), ..Listing::default() }).await?;
            typeform.create_form("Feedback", Some("ws1")).await?;
            typeform.responses("f1", &[("since", "2026-12-01T00:00:00Z"), ("completed", "true")]).await?;
            typeform.delete_responses("f1", &["r1", "r2"]).await?;
            typeform.create_webhook("f1", "crm", "https://acme.com/hook", true).await?;

            let sent = http.sent();
            assert_eq!(sent[0].url(), "https://api.typeform.com/forms?page_size=10&search=NPS");
            assert_eq!(sent[0].header("authorization"), Some("Bearer tfp_key"));
            assert_eq!(
                sent[1].json::<Value>().unwrap(),
                json!({ "title": "Feedback", "workspace": { "href": "https://api.typeform.com/workspaces/ws1" } })
            );
            assert_eq!(
                sent[2].url(),
                "https://api.typeform.com/forms/f1/responses?since=2026-12-01T00%3A00%3A00Z&completed=true"
            );
            assert_eq!(sent[3].method(), "DELETE");
            assert_eq!(sent[3].url(), "https://api.typeform.com/forms/f1/responses?included_response_ids=r1%2Cr2");
            assert_eq!(sent[4].method(), "PUT");
            assert_eq!(sent[4].json::<Value>().unwrap(), json!({ "url": "https://acme.com/hook", "enabled": true }));
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn reports_errors() {
    app()
        .scope(async || {
            let _http = client::fake().with(
                "*",
                client::response().status(404).json(json!({ "code": "FORM_NOT_FOUND", "description": "Non existing form with uid x" })),
            );
            match typeform().form("x").await {
                Err(TypeformError::Api { status, message, .. }) => {
                    assert_eq!((status, message.as_str()), (404, "Non existing form with uid x"));
                }
                other => panic!("{other:?}"),
            }
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}
