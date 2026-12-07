![Laravel Rust Typeform](banners/laravel-rust-typeform.png)

# Laravel Rust Typeform

[![Release](https://img.shields.io/github/v/release/jeffersongoncalves/laravel-rust-typeform?style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-typeform/releases)
[![Tests](https://img.shields.io/github/actions/workflow/status/jeffersongoncalves/laravel-rust-typeform/tests.yml?branch=main&label=tests&style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-typeform/actions/workflows/tests.yml)
[![License](https://img.shields.io/github/license/jeffersongoncalves/laravel-rust-typeform?style=flat-square)](LICENSE.md)

[Typeform](https://www.typeform.com/) API client for [Laravel for Rust](https://laravel.com/rust): forms, responses, webhooks, themes, images and workspaces.

Rust port of [jeffersongoncalves/laravel-typeform](https://github.com/jeffersongoncalves/laravel-typeform). The PHP package hands back the raw `Response`; here calls return the decoded JSON and failures are `Err` with Typeform's status and `description`.

> Laravel for Rust is in beta (0.x). This crate follows it and may break with it until 1.0.

## Installation

```toml
[dependencies]
laravel-rust-typeform = { git = "https://github.com/jeffersongoncalves/laravel-rust-typeform" }
```

```rust
providers.add(laravel_rust_typeform::TypeformServiceProvider);
```

| Env | Default | |
|---|---|---|
| `TYPEFORM_API_KEY` | empty | Personal access token |
| `TYPEFORM_BASE_URL` | `https://api.typeform.com` | `https://api.eu.typeform.com` for EU data |

## Usage

```rust
use laravel::container::Inject;
use laravel_rust_typeform::{Listing, Typeform};

async fn feedback(typeform: Inject<Typeform>) -> laravel::Result<()> {
    let forms = typeform.forms(&Listing { search: Some("NPS"), ..Listing::default() }).await?;
    let answers = typeform.responses("abc123", &[("since", "2026-12-01T00:00:00Z"), ("completed", "true")]).await?;
    typeform.create_webhook("abc123", "crm", "https://acme.com/typeform", true).await?;
    Ok(())
}
```

| Area | Calls |
|---|---|
| Forms | `forms(&listing)`, `form(id)`, `create_form(title, workspace)`, `update_form(id, def)`, `delete_form(id)` |
| Responses | `responses(form, filters)`, `delete_responses(form, ids)` |
| Webhooks | `webhooks(form)`, `webhook(form, tag)`, `create_webhook(form, tag, url, enabled)`, `delete_webhook(form, tag)` |
| Themes | `themes(&listing)`, `theme(id)`, `create_theme(name, font)`, `delete_theme(id)` |
| Images, workspaces | `images()`, `image(id)`, `workspaces(&listing)`, `workspace(id)` |

`Listing { page_size, page, search, workspace_id }`. Every call returns the API's JSON as `serde_json::Value` (`Null` for `204` deletes); `get/post/put/delete` reach any other endpoint.

## Errors

`Result<Value, TypeformError>`: `Api { status, message, body }`, `Http(..)`.

## Testing

```bash
cargo test
```

## License

The MIT License (MIT). See [LICENSE](LICENSE.md).
