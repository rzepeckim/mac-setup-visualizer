use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemCategory {
    GuiApp,
    CliTool,
    Framework,
    Language,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemSource {
    Brew,
    Cask,
    Npm,
    Cargo,
    App,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SoftwareItem {
    pub name: String,
    pub category: ItemCategory,
    pub source: ItemSource,
    pub version: Option<String>,
    pub install_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateStackRequest {
    pub nickname: String,
    pub os_version: Option<String>,
    pub chip: Option<String>,
    pub cpu_model: Option<String>,
    pub ram_gb: Option<i32>,
    pub hardware_info: Option<Value>,
    #[serde(default)]
    pub items: Vec<SoftwareItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StackSummary {
    pub slug: String,
    pub nickname: String,
    pub os_version: Option<String>,
    pub chip: Option<String>,
    pub cpu_model: Option<String>,
    pub ram_gb: Option<i32>,
    pub hardware_info: Value,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StackDetail {
    #[serde(flatten)]
    pub stack: StackSummary,
    pub items: BTreeMap<ItemCategory, Vec<SoftwareItem>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Side {
    Challenger,
    Opponent,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BattleRound {
    pub metric: String,
    pub challenger: i64,
    pub opponent: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BattleScore {
    pub challenger: u32,
    pub opponent: u32,
    pub rounds: Vec<BattleRound>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BattleRequest {
    pub challenger: String,
    pub opponent: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BattleResponse {
    pub id: Uuid,
    pub challenger: String,
    pub opponent: String,
    pub winner: Option<String>,
    pub score: BattleScore,
    pub created_at: DateTime<Utc>,
}
