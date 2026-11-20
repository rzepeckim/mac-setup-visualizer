use clap::{Parser, Subcommand};
use msv::{extract, hardware};
use serde_json::json;
use shared::{CreateStackRequest, StackSummary};
use std::process::ExitCode;

#[derive(Parser)]
#[command(
    name = "msv",
    about = "Upload your macOS setup to mac-setup-visualizer"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Scan this Mac and upload the stack
    Sync {
        /// Print the payload as JSON instead of uploading it
        #[arg(long)]
        dry_run: bool,
        /// Stack nickname (defaults to $USER)
        #[arg(long)]
        nickname: Option<String>,
        #[arg(long, env = "MSV_API_URL", default_value = "http://localhost:3000")]
        api_url: String,
        /// Base URL of the web app, used for the printed link (defaults to the API URL)
        #[arg(long, env = "MSV_SITE_URL")]
        site_url: Option<String>,
        #[arg(long, env = "MSV_TOKEN", hide_env_values = true)]
        token: Option<String>,
    },
}

fn build_payload(nickname: Option<String>) -> CreateStackRequest {
    let hw = hardware::detect();
    let nickname = nickname
        .or_else(|| std::env::var("USER").ok())
        .unwrap_or_else(|| "mac".to_string());
    CreateStackRequest {
        nickname,
        os_version: hw.os_version.clone(),
        chip: hw.chip.clone(),
        cpu_model: None,
        ram_gb: hw.ram_gb,
        hardware_info: Some(hw.info()),
        items: extract::collect(),
    }
}

fn upload(
    payload: &CreateStackRequest,
    api_url: &str,
    token: &str,
) -> Result<StackSummary, String> {
    let url = format!("{}/api/stacks", api_url.trim_end_matches('/'));
    let response = reqwest::blocking::Client::new()
        .post(url)
        .bearer_auth(token)
        .json(payload)
        .send()
        .map_err(|e| format!("request failed: {e}"))?;
    if !response.status().is_success() {
        let status = response.status();
        let body = response.text().unwrap_or_default();
        return Err(format!("server returned {status}: {body}"));
    }
    response
        .json()
        .map_err(|e| format!("invalid response: {e}"))
}

fn sync(
    dry_run: bool,
    nickname: Option<String>,
    api_url: String,
    site_url: Option<String>,
    token: Option<String>,
) -> Result<(), String> {
    let payload = build_payload(nickname);
    let counts = extract::counts(&payload.items);

    if dry_run {
        let out = json!({ "dry_run": true, "counts": counts, "payload": payload });
        println!(
            "{}",
            serde_json::to_string_pretty(&out).map_err(|e| e.to_string())?
        );
        return Ok(());
    }

    let token = token.ok_or("missing token: pass --token or set MSV_TOKEN")?;
    let stack = upload(&payload, &api_url, &token)?;

    println!(
        "Synced \"{}\" ({} items)",
        stack.nickname,
        payload.items.len()
    );
    for (category, n) in &counts {
        let label = json!(category);
        println!("  {:<10} {n}", label.as_str().unwrap_or_default());
    }
    let site = site_url.unwrap_or(api_url);
    println!("{}/stacks/{}", site.trim_end_matches('/'), stack.slug);
    Ok(())
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let Command::Sync {
        dry_run,
        nickname,
        api_url,
        site_url,
        token,
    } = cli.command;

    match sync(dry_run, nickname, api_url, site_url, token) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}
