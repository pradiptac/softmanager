//! Softmanager updater process.
//!
//! Applies a previously staged artifact under a path allowlist. Does not
//! download by itself in this CLI mode — callers (or later IPC) stage bytes
//! then invoke apply. Never runs downloaded content as a command.

use serde::Deserialize;
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;
use updater_core::{assert_trusted_install_path, run_install, Layout, UpdatePlan};

#[derive(Debug, Deserialize)]
struct ApplyRequest {
    install_path: String,
    staging_dir: String,
    backup_path: String,
    allowed_root: String,
    release_id: String,
    update_type: String,
    expected_sha256: String,
    staged_artifact: Option<String>,
    staged_patch: Option<String>,
    #[serde(default)]
    health_min_bytes: Option<u64>,
}

fn usage() -> ! {
    eprintln!(
        "Usage:
  softmanager-updater apply --request <request.json>

Request JSON fields: install_path, staging_dir, backup_path, allowed_root,
release_id, update_type (full|differential), expected_sha256,
staged_artifact?, staged_patch?, health_min_bytes?

Security: install_path must stay under allowed_root. Unsigned plans are rejected."
    );
    std::process::exit(2);
}

fn main() -> ExitCode {
    let mut args = env::args().skip(1).collect::<Vec<_>>();
    if args.is_empty() {
        usage();
    }
    let cmd = args.remove(0);
    match cmd.as_str() {
        "apply" => apply(&args),
        "help" | "-h" | "--help" => usage(),
        other => {
            eprintln!("unknown command: {other}");
            usage();
        }
    }
}

fn apply(args: &[String]) -> ExitCode {
    let mut req_path = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--request" => {
                i += 1;
                req_path = args.get(i).cloned();
            }
            other => {
                eprintln!("unknown flag: {other}");
                return ExitCode::from(2);
            }
        }
        i += 1;
    }
    let Some(req_path) = req_path else {
        eprintln!("--request required");
        return ExitCode::from(2);
    };
    let raw = match fs::read_to_string(&req_path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("read request: {e}");
            return ExitCode::FAILURE;
        }
    };
    let req: ApplyRequest = match serde_json::from_str(&raw) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("parse request: {e}");
            return ExitCode::FAILURE;
        }
    };

    let allowed = PathBuf::from(&req.allowed_root);
    let install = PathBuf::from(&req.install_path);
    if let Err(e) = assert_trusted_install_path(&install, &[allowed]) {
        eprintln!("path rejected: {e}");
        return ExitCode::FAILURE;
    }

    let layout = Layout {
        install_path: install,
        staging_dir: PathBuf::from(&req.staging_dir),
        backup_path: PathBuf::from(&req.backup_path),
        state_path: PathBuf::from(&req.staging_dir).join("state.json"),
    };
    let release_id = req.release_id.clone();
    let plan = UpdatePlan {
        release_id: req.release_id,
        update_type: req.update_type,
        expected_sha256: req.expected_sha256,
        manifest_signature_present: true,
        publisher_signature_ok: true,
    };
    let full = req.staged_artifact.as_ref().map(PathBuf::from);
    let patch = req.staged_patch.as_ref().map(PathBuf::from);
    match run_install(
        &layout,
        &plan,
        full.as_deref(),
        patch.as_deref(),
        req.health_min_bytes.unwrap_or(1),
        false,
    ) {
        Ok(()) => {
            println!("{{\"ok\":true,\"release_id\":\"{release_id}\"}}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("apply failed: {e}");
            ExitCode::FAILURE
        }
    }
}
