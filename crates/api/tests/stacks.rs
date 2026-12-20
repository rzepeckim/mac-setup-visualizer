use api::app;
use axum::{
    body::{to_bytes, Body},
    http::{header, Request, StatusCode},
    Router,
};
use serde_json::{json, Value};
use sqlx::PgPool;
use tower::ServiceExt;

async fn send(app: &Router, req: Request<Body>) -> (StatusCode, Value) {
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let body = to_bytes(res.into_body(), 1024 * 256).await.unwrap();
    let value = serde_json::from_slice(&body).unwrap_or(Value::Null);
    (status, value)
}

fn json_request(method: &str, uri: &str, token: Option<&str>, body: Value) -> Request<Body> {
    let mut builder = Request::builder()
        .method(method)
        .uri(uri)
        .header(header::CONTENT_TYPE, "application/json");
    if let Some(token) = token {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    builder.body(Body::from(body.to_string())).unwrap()
}

fn plain_request(method: &str, uri: &str, token: Option<&str>) -> Request<Body> {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(token) = token {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    builder.body(Body::empty()).unwrap()
}

async fn login(app: &Router, username: &str) -> String {
    let email = format!("{username}@example.com");
    let credentials =
        json!({ "username": username, "email": email, "password": "secret_password" });
    send(
        app,
        json_request("POST", "/api/auth/register", None, credentials),
    )
    .await;
    let (_, body) = send(
        app,
        json_request(
            "POST",
            "/api/auth/login",
            None,
            json!({ "email": email, "password": "secret_password" }),
        ),
    )
    .await;
    body["token"].as_str().unwrap().to_string()
}

fn is_valid_slug(slug: &str) -> bool {
    match slug.rsplit_once('-') {
        Some((head, tail)) => {
            !head.is_empty()
                && head
                    .chars()
                    .all(|c| matches!(c, 'a'..='z' | '0'..='9' | '_' | '-'))
                && tail.len() == 4
                && tail.chars().all(|c| c.is_ascii_digit())
        }
        None => false,
    }
}

fn stack_payload(nickname: &str, ram_gb: i32, items: Value) -> Value {
    json!({
        "nickname": nickname,
        "os_version": "macOS 15.1",
        "chip": "M3 Pro",
        "ram_gb": ram_gb,
        "hardware_info": { "disk_gb": 512 },
        "items": items
    })
}

fn item(name: &str, category: &str, source: &str) -> Value {
    json!({ "name": name, "category": category, "source": source, "version": "1.0", "install_path": null })
}

async fn create_stack(app: &Router, token: &str, payload: Value) -> String {
    let (status, body) = send(
        app,
        json_request("POST", "/api/stacks", Some(token), payload),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    body["slug"].as_str().unwrap().to_string()
}

#[sqlx::test]
async fn same_nickname_gets_distinct_valid_slugs(pool: PgPool) {
    let app = app(pool);
    let token = login(&app, "alice").await;

    let mut slugs = Vec::new();
    for _ in 0..5 {
        slugs.push(create_stack(&app, &token, stack_payload("My Mac!", 16, json!([]))).await);
    }

    for slug in &slugs {
        assert!(is_valid_slug(slug), "{slug}");
        assert!(slug.starts_with("my-mac-"), "{slug}");
    }
    slugs.sort();
    slugs.dedup();
    assert_eq!(slugs.len(), 5);
}

#[sqlx::test]
async fn ingest_and_public_read_groups_by_category(pool: PgPool) {
    let app = app(pool);
    let jwt = login(&app, "bob").await;
    let items = json!([
        item("Firefox", "gui_app", "cask"),
        item("ripgrep", "cli_tool", "brew"),
        item("fd", "cli_tool", "brew"),
        item("Rust", "language", "brew"),
    ]);
    let slug = create_stack(&app, &jwt, stack_payload("bobs-rig", 32, items)).await;

    let (status, body) = send(
        &app,
        plain_request("GET", &format!("/api/stacks/{slug}"), None),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["slug"], slug);
    assert_eq!(body["nickname"], "bobs-rig");
    assert_eq!(body["ram_gb"], 32);
    assert_eq!(body["hardware_info"]["disk_gb"], 512);
    assert_eq!(body["items"]["gui_app"].as_array().unwrap().len(), 1);
    assert_eq!(body["items"]["cli_tool"][0]["name"], "fd");
    assert_eq!(body["items"]["cli_tool"][1]["name"], "ripgrep");
    assert_eq!(body["items"]["language"][0]["source"], "brew");
    assert!(body["items"].get("framework").is_none());

    let (status, _) = send(&app, plain_request("GET", "/api/stacks/nope-0000", None)).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn ingest_accepts_api_token_and_mine_lists_own_stacks(pool: PgPool) {
    let app = app(pool);
    let jwt = login(&app, "carol").await;
    let other = login(&app, "dave").await;

    let (_, created) = send(
        &app,
        json_request("POST", "/api/tokens", Some(&jwt), json!({ "name": "cli" })),
    )
    .await;
    let api_token = created["token"].as_str().unwrap();

    let slug = create_stack(&app, api_token, stack_payload("carol", 8, json!([]))).await;
    create_stack(&app, &other, stack_payload("dave", 8, json!([]))).await;

    let (status, body) = send(&app, plain_request("GET", "/api/stacks/mine", Some(&jwt))).await;
    assert_eq!(status, StatusCode::OK);
    let mine = body.as_array().unwrap();
    assert_eq!(mine.len(), 1);
    assert_eq!(mine[0]["slug"], slug);

    let (status, _) = send(&app, plain_request("GET", "/api/stacks/mine", None)).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[sqlx::test]
async fn ingest_rejects_invalid_payloads(pool: PgPool) {
    let app = app(pool);
    let token = login(&app, "erin").await;

    let (status, _) = send(
        &app,
        json_request(
            "POST",
            "/api/stacks",
            Some(&token),
            stack_payload("  ", 8, json!([])),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let bad_item = json!([item("x", "no_such_category", "brew")]);
    let (status, _) = send(
        &app,
        json_request(
            "POST",
            "/api/stacks",
            Some(&token),
            stack_payload("erin", 8, bad_item),
        ),
    )
    .await;
    assert!(status.is_client_error());

    let (status, _) = send(
        &app,
        json_request(
            "POST",
            "/api/stacks",
            None,
            stack_payload("erin", 8, json!([])),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let (_, mine) = send(&app, plain_request("GET", "/api/stacks/mine", Some(&token))).await;
    assert!(mine.as_array().unwrap().is_empty());
}

#[sqlx::test]
async fn foreign_stack_cannot_be_deleted(pool: PgPool) {
    let app = app(pool);
    let owner = login(&app, "frank").await;
    let intruder = login(&app, "grace").await;
    let slug = create_stack(
        &app,
        &owner,
        stack_payload("frank", 16, json!([item("git", "cli_tool", "brew")])),
    )
    .await;
    let uri = format!("/api/stacks/{slug}");

    let (status, _) = send(&app, plain_request("DELETE", &uri, Some(&intruder))).await;
    assert!(
        status == StatusCode::FORBIDDEN || status == StatusCode::NOT_FOUND,
        "{status}"
    );
    let (status, _) = send(&app, plain_request("GET", &uri, None)).await;
    assert_eq!(status, StatusCode::OK);

    let (status, _) = send(&app, plain_request("DELETE", &uri, None)).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let (status, _) = send(&app, plain_request("DELETE", &uri, Some(&owner))).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = send(&app, plain_request("GET", &uri, None)).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn battle_uses_stored_stacks_and_persists_result(pool: PgPool) {
    let app = app(pool.clone());
    let token = login(&app, "heidi").await;
    let strong = create_stack(
        &app,
        &token,
        stack_payload(
            "strong",
            64,
            json!([
                item("Rust", "language", "brew"),
                item("Go", "language", "brew"),
                item("fd", "cli_tool", "brew")
            ]),
        ),
    )
    .await;
    let weak = create_stack(&app, &token, stack_payload("weak", 8, json!([]))).await;

    let battle = json!({ "challenger": strong, "opponent": weak });
    let (status, body) = send(
        &app,
        json_request("POST", "/api/battles", Some(&token), battle),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    assert_eq!(body["winner"], strong);
    assert_eq!(body["score"]["challenger"], 3);
    assert_eq!(body["score"]["opponent"], 0);

    let uri = format!("/api/battles/{}", body["id"].as_str().unwrap());
    let (status, stored) = send(&app, plain_request("GET", &uri, None)).await;
    assert_eq!(status, StatusCode::OK, "{stored}");
    assert_eq!(stored["challenger"], strong);
    assert_eq!(stored["winner"], strong);
    let (status, _) = send(
        &app,
        plain_request("GET", "/api/battles/00000000-0000-0000-0000-000000000000", None),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (winner_slug, score): (String, Value) = sqlx::query_as(
        "SELECT w.slug, b.score FROM stack_battles b JOIN tech_stacks w ON w.id = b.winner_stack_id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(winner_slug, strong);
    assert_eq!(score["rounds"].as_array().unwrap().len(), 5);

    let (status, _) = send(
        &app,
        json_request(
            "POST",
            "/api/battles",
            Some(&token),
            json!({ "challenger": strong, "opponent": "missing-0000" }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, _) = send(
        &app,
        json_request(
            "POST",
            "/api/battles",
            Some(&token),
            json!({ "challenger": strong, "opponent": strong }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let (status, _) = send(
        &app,
        json_request(
            "POST",
            "/api/battles",
            None,
            json!({ "challenger": strong, "opponent": weak }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}
