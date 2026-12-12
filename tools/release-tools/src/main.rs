//! Softmanager release engineering CLI (runs on trusted build hosts).

use serde::Serialize;
use std::env;
use std::fs;
use std::path::Path;
use std::process::ExitCode;
use update_core::{generate_patch, PATCH_FORMAT, PATCH_FORMAT_VERSION};

#[derive(Serialize)]
struct MetaOut {
    format: String,
    format_version: u32,
    base_sha256: String,
    result_sha256: String,
    patch_sha256: String,
    patch_size: u64,
    base_path: String,
    target_path: String,
    patch_path: String,
}

fn usage() -> ! {
    eprintln!(
        "Usage:
  softmanager-release gen-patch --base <file> --target <file> --out <patch.bin> [--meta <meta.json>]

Generates an sm-delta-v1 patch. Never run inside Cloudflare Workers."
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
        "gen-patch" => gen_patch(&args),
        "-h" | "--help" | "help" => usage(),
        other => {
            eprintln!("unknown command: {other}");
            usage();
        }
    }
}

fn gen_patch(args: &[String]) -> ExitCode {
    let mut base = None;
    let mut target = None;
    let mut out = None;
    let mut meta_path = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--base" => {
                i += 1;
                base = args.get(i).cloned();
            }
            "--target" => {
                i += 1;
                target = args.get(i).cloned();
            }
            "--out" => {
                i += 1;
                out = args.get(i).cloned();
            }
            "--meta" => {
                i += 1;
                meta_path = args.get(i).cloned();
            }
            other => {
                eprintln!("unknown flag: {other}");
                return ExitCode::from(2);
            }
        }
        i += 1;
    }
    let (Some(base), Some(target), Some(out)) = (base, target, out) else {
        eprintln!("--base, --target, and --out are required");
        return ExitCode::from(2);
    };

    let base_bytes = match fs::read(&base) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("read base: {e}");
            return ExitCode::FAILURE;
        }
    };
    let target_bytes = match fs::read(&target) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("read target: {e}");
            return ExitCode::FAILURE;
        }
    };

    let (patch, meta) = match generate_patch(&base_bytes, &target_bytes) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("generate: {e}");
            return ExitCode::FAILURE;
        }
    };

    if let Err(e) = fs::write(&out, &patch) {
        eprintln!("write patch: {e}");
        return ExitCode::FAILURE;
    }

    let meta_out = MetaOut {
        format: PATCH_FORMAT.into(),
        format_version: PATCH_FORMAT_VERSION,
        base_sha256: meta.base_sha256,
        result_sha256: meta.result_sha256,
        patch_sha256: meta.patch_sha256,
        patch_size: meta.patch_size,
        base_path: base.clone(),
        target_path: target.clone(),
        patch_path: out.clone(),
    };
    let json = serde_json::to_string_pretty(&meta_out).unwrap();
    let meta_file = meta_path.unwrap_or_else(|| {
        Path::new(&out)
            .with_extension("json")
            .to_string_lossy()
            .into_owned()
    });
    if let Err(e) = fs::write(&meta_file, json.as_bytes()) {
        eprintln!("write meta: {e}");
        return ExitCode::FAILURE;
    }

    println!("wrote {out}");
    println!("meta  {meta_file}");
    println!("format {} v{}", PATCH_FORMAT, PATCH_FORMAT_VERSION);
    println!("base   {}", meta_out.base_sha256);
    println!("result {}", meta_out.result_sha256);
    ExitCode::SUCCESS
}
