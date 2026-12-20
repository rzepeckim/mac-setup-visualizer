use crate::{
    auth::AuthUser,
    battle::{compare, Profile},
    error::AppError,
};
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use serde_json::Value;
use shared::{BattleRequest, BattleResponse, ItemCategory, Side};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

#[derive(FromRow)]
struct StackRef {
    id: Uuid,
    slug: String,
    ram_gb: Option<i32>,
}

#[derive(FromRow)]
struct BattleRow {
    id: Uuid,
    created_at: chrono::DateTime<chrono::Utc>,
}

async fn load_profile(pool: &PgPool, slug: &str) -> Result<(StackRef, Profile), AppError> {
    let stack =
        sqlx::query_as::<_, StackRef>("SELECT id, slug, ram_gb FROM tech_stacks WHERE slug = $1")
            .bind(slug)
            .fetch_optional(pool)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("stack {slug} not found")))?;

    let counts = sqlx::query_as::<_, (String, i64)>(
        "SELECT category::text, count(*) FROM software_items WHERE tech_stack_id = $1 GROUP BY category",
    )
    .bind(stack.id)
    .fetch_all(pool)
    .await?;

    let counts = counts
        .into_iter()
        .map(|(category, n)| {
            serde_json::from_value::<ItemCategory>(Value::String(category))
                .map(|c| (c, n))
                .map_err(|e| AppError::Internal(e.to_string()))
        })
        .collect::<Result<Vec<_>, _>>()?;

    let profile = Profile::from_counts(stack.ram_gb, counts);
    Ok((stack, profile))
}

pub async fn create_battle(
    State(pool): State<PgPool>,
    _auth: AuthUser,
    Json(req): Json<BattleRequest>,
) -> Result<impl IntoResponse, AppError> {
    if req.challenger == req.opponent {
        return Err(AppError::BadRequest("a stack cannot battle itself".into()));
    }

    let (challenger, challenger_profile) = load_profile(&pool, &req.challenger).await?;
    let (opponent, opponent_profile) = load_profile(&pool, &req.opponent).await?;
    let outcome = compare(&challenger_profile, &opponent_profile);

    let winner = outcome.winner.map(|side| match side {
        Side::Challenger => &challenger,
        Side::Opponent => &opponent,
    });
    let score_json =
        serde_json::to_value(&outcome.score).map_err(|e| AppError::Internal(e.to_string()))?;

    let row = sqlx::query_as::<_, BattleRow>(
        "INSERT INTO stack_battles (challenger_stack_id, opponent_stack_id, winner_stack_id, score) \
         VALUES ($1, $2, $3, $4) RETURNING id, created_at",
    )
    .bind(challenger.id)
    .bind(opponent.id)
    .bind(winner.map(|s| s.id))
    .bind(score_json)
    .fetch_one(&pool)
    .await?;

    Ok((
        StatusCode::CREATED,
        Json(BattleResponse {
            id: row.id,
            challenger: challenger.slug.clone(),
            opponent: opponent.slug.clone(),
            winner: winner.map(|s| s.slug.clone()),
            score: outcome.score,
            created_at: row.created_at,
        }),
    ))
}

#[derive(FromRow)]
struct StoredBattle {
    id: Uuid,
    challenger: String,
    opponent: String,
    winner: Option<String>,
    score: Value,
    created_at: chrono::DateTime<chrono::Utc>,
}

pub async fn get_battle(
    State(pool): State<PgPool>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    let row = sqlx::query_as::<_, StoredBattle>(
        "SELECT b.id, c.slug AS challenger, o.slug AS opponent, w.slug AS winner, b.score, b.created_at \
         FROM stack_battles b \
         JOIN tech_stacks c ON c.id = b.challenger_stack_id \
         JOIN tech_stacks o ON o.id = b.opponent_stack_id \
         LEFT JOIN tech_stacks w ON w.id = b.winner_stack_id \
         WHERE b.id = $1",
    )
    .bind(id)
    .fetch_optional(&pool)
    .await?
    .ok_or_else(|| AppError::NotFound("battle not found".into()))?;

    let score = serde_json::from_value(row.score).map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(Json(BattleResponse {
        id: row.id,
        challenger: row.challenger,
        opponent: row.opponent,
        winner: row.winner,
        score,
        created_at: row.created_at,
    }))
}
