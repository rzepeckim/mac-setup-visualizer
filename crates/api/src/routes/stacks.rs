use crate::{
    auth::{AuthUser, IngestUser},
    error::AppError,
    slug,
};
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use serde::{de::DeserializeOwned, Serialize};
use serde_json::Value;
use shared::{CreateStackRequest, ItemCategory, SoftwareItem, StackDetail, StackSummary};
use sqlx::{FromRow, PgConnection, PgPool};
use std::collections::BTreeMap;
use uuid::Uuid;

const MAX_NICKNAME_LEN: usize = 40;
const MAX_ITEMS: usize = 10_000;
const SLUG_ATTEMPTS: usize = 10;

const STACK_COLUMNS: &str =
    "id, custom_nickname, slug, os_version, chip, cpu_model, ram_gb, hardware_info, created_at";

#[derive(FromRow)]
struct StackRow {
    id: Uuid,
    custom_nickname: String,
    slug: String,
    os_version: Option<String>,
    chip: Option<String>,
    cpu_model: Option<String>,
    ram_gb: Option<i32>,
    hardware_info: Value,
    created_at: chrono::DateTime<chrono::Utc>,
}

impl From<StackRow> for StackSummary {
    fn from(row: StackRow) -> Self {
        StackSummary {
            slug: row.slug,
            nickname: row.custom_nickname,
            os_version: row.os_version,
            chip: row.chip,
            cpu_model: row.cpu_model,
            ram_gb: row.ram_gb,
            hardware_info: row.hardware_info,
            created_at: row.created_at,
        }
    }
}

#[derive(FromRow)]
struct ItemRow {
    name: String,
    category: String,
    source: String,
    version: Option<String>,
    install_path: Option<String>,
}

fn to_text<T: Serialize>(value: &T) -> Result<String, AppError> {
    serde_json::to_value(value)
        .ok()
        .and_then(|v| v.as_str().map(String::from))
        .ok_or_else(|| AppError::Internal("enum serialization failed".into()))
}

fn from_text<T: DeserializeOwned>(text: String) -> Result<T, AppError> {
    serde_json::from_value(Value::String(text)).map_err(|e| AppError::Internal(e.to_string()))
}

fn validate(req: &CreateStackRequest) -> Result<(), AppError> {
    let nickname = req.nickname.trim();
    if nickname.is_empty() || nickname.chars().count() > MAX_NICKNAME_LEN {
        return Err(AppError::BadRequest(format!(
            "nickname must be 1-{MAX_NICKNAME_LEN} characters"
        )));
    }
    if req.items.len() > MAX_ITEMS {
        return Err(AppError::BadRequest(format!(
            "too many items (max {MAX_ITEMS})"
        )));
    }
    if req.items.iter().any(|i| i.name.trim().is_empty()) {
        return Err(AppError::BadRequest("item name cannot be empty".into()));
    }
    Ok(())
}

async fn insert_stack(
    conn: &mut PgConnection,
    user_id: Uuid,
    nickname: &str,
    req: &CreateStackRequest,
) -> Result<StackRow, AppError> {
    let sql = format!(
        "INSERT INTO tech_stacks (user_id, custom_nickname, slug, os_version, chip, cpu_model, ram_gb, hardware_info) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, COALESCE($8, '{{}}'::jsonb)) \
         ON CONFLICT (slug) DO NOTHING RETURNING {STACK_COLUMNS}"
    );
    for _ in 0..SLUG_ATTEMPTS {
        let row = sqlx::query_as::<_, StackRow>(&sql)
            .bind(user_id)
            .bind(nickname)
            .bind(slug::generate(nickname))
            .bind(&req.os_version)
            .bind(&req.chip)
            .bind(&req.cpu_model)
            .bind(req.ram_gb)
            .bind(&req.hardware_info)
            .fetch_optional(&mut *conn)
            .await?;
        if let Some(row) = row {
            return Ok(row);
        }
    }
    Err(AppError::Conflict(
        "could not allocate a unique slug".into(),
    ))
}

async fn insert_items(
    conn: &mut PgConnection,
    stack_id: Uuid,
    items: &[SoftwareItem],
) -> Result<(), AppError> {
    if items.is_empty() {
        return Ok(());
    }
    let names: Vec<&str> = items.iter().map(|i| i.name.trim()).collect();
    let categories = items
        .iter()
        .map(|i| to_text(&i.category))
        .collect::<Result<Vec<_>, _>>()?;
    let sources = items
        .iter()
        .map(|i| to_text(&i.source))
        .collect::<Result<Vec<_>, _>>()?;
    let versions: Vec<Option<&str>> = items.iter().map(|i| i.version.as_deref()).collect();
    let paths: Vec<Option<&str>> = items.iter().map(|i| i.install_path.as_deref()).collect();

    sqlx::query(
        "INSERT INTO software_items (tech_stack_id, name, category, source, version, install_path) \
         SELECT $1, * FROM UNNEST($2::text[], $3::text[]::item_category[], $4::text[]::item_source[], $5::text[], $6::text[])",
    )
    .bind(stack_id)
    .bind(names)
    .bind(categories)
    .bind(sources)
    .bind(versions)
    .bind(paths)
    .execute(conn)
    .await?;
    Ok(())
}

pub async fn create_stack(
    State(pool): State<PgPool>,
    IngestUser(user_id): IngestUser,
    Json(req): Json<CreateStackRequest>,
) -> Result<impl IntoResponse, AppError> {
    validate(&req)?;
    let nickname = req.nickname.trim();

    let mut tx = pool.begin().await?;
    let stack = insert_stack(&mut tx, user_id, nickname, &req).await?;
    insert_items(&mut tx, stack.id, &req.items).await?;
    tx.commit().await?;

    Ok((StatusCode::CREATED, Json(StackSummary::from(stack))))
}

pub async fn get_stack(
    State(pool): State<PgPool>,
    Path(slug): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let stack = sqlx::query_as::<_, StackRow>(&format!(
        "SELECT {STACK_COLUMNS} FROM tech_stacks WHERE slug = $1"
    ))
    .bind(slug)
    .fetch_optional(&pool)
    .await?
    .ok_or_else(|| AppError::NotFound("stack not found".into()))?;

    let rows = sqlx::query_as::<_, ItemRow>(
        "SELECT name, category::text AS category, source::text AS source, version, install_path \
         FROM software_items WHERE tech_stack_id = $1 ORDER BY name",
    )
    .bind(stack.id)
    .fetch_all(&pool)
    .await?;

    let mut items: BTreeMap<ItemCategory, Vec<SoftwareItem>> = BTreeMap::new();
    for row in rows {
        let item = SoftwareItem {
            name: row.name,
            category: from_text(row.category)?,
            source: from_text(row.source)?,
            version: row.version,
            install_path: row.install_path,
        };
        items.entry(item.category).or_default().push(item);
    }

    Ok(Json(StackDetail {
        stack: stack.into(),
        items,
    }))
}

pub async fn list_mine(
    State(pool): State<PgPool>,
    auth: AuthUser,
) -> Result<impl IntoResponse, AppError> {
    let rows = sqlx::query_as::<_, StackRow>(&format!(
        "SELECT {STACK_COLUMNS} FROM tech_stacks WHERE user_id = $1 ORDER BY created_at DESC"
    ))
    .bind(auth.id)
    .fetch_all(&pool)
    .await?;

    Ok(Json(
        rows.into_iter().map(StackSummary::from).collect::<Vec<_>>(),
    ))
}

pub async fn delete_stack(
    State(pool): State<PgPool>,
    auth: AuthUser,
    Path(slug): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let result = sqlx::query("DELETE FROM tech_stacks WHERE slug = $1 AND user_id = $2")
        .bind(slug)
        .bind(auth.id)
        .execute(&pool)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("stack not found".into()));
    }

    Ok(StatusCode::NO_CONTENT)
}
