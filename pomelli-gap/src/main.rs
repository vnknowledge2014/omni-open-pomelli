#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::todo,
    clippy::unimplemented
)]

use std::net::SocketAddr;
use std::path::PathBuf;
use std::process::ExitCode;

use pomelli_gap::{
    POMELLI_SCHEMA_SDL, PomelliGapConfig, PomelliGapRuntime, PomelliSafetyProfile, run_doctor,
    serve_stdio,
};

fn parse_args() -> Result<(String, PomelliGapConfig), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut cmd = "serve".to_owned();
    let mut idx = 0_usize;
    if let Some(first) = args.first()
        && !first.starts_with('-')
    {
        cmd = first.clone();
        idx = 1;
    }

    let mut cfg = PomelliGapConfig::default();
    while idx < args.len() {
        let flag = &args[idx];
        match flag.as_str() {
            "--listen" => {
                idx += 1;
                let v = args.get(idx).ok_or("--listen requires addr")?;
                cfg.listen_addr = v
                    .parse::<SocketAddr>()
                    .map_err(|e| format!("invalid --listen `{v}`: {e}"))?;
            }
            "--web-dir" => {
                idx += 1;
                let v = args.get(idx).ok_or("--web-dir requires path")?;
                cfg.web_dir = Some(PathBuf::from(v));
            }
            "--db" => {
                idx += 1;
                let v = args.get(idx).ok_or("--db requires path")?;
                cfg.db_path = PathBuf::from(v);
            }
            "--state-dir" => {
                idx += 1;
                let v = args.get(idx).ok_or("--state-dir requires path")?;
                cfg.state_dir = PathBuf::from(v);
            }
            "--project-root" => {
                idx += 1;
                let v = args.get(idx).ok_or("--project-root requires path")?;
                cfg.project_root = PathBuf::from(v);
            }
            "--uds" => {
                idx += 1;
                let v = args.get(idx).ok_or("--uds requires path")?;
                cfg.uds_path = Some(PathBuf::from(v));
            }
            "--no-uds" => {
                cfg.uds_path = None;
            }
            "--no-s1-bridge" => {
                cfg.enable_s1_bridge = false;
            }
            "--safety" => {
                idx += 1;
                let v = args.get(idx).ok_or("--safety requires strict|standard|permissive")?;
                cfg.safety_profile = PomelliSafetyProfile::parse(v)?;
            }
            "-h" | "--help" => {
                return Ok(("help".to_owned(), cfg));
            }
            other => {
                return Err(format!("unknown argument `{other}`"));
            }
        }
        idx += 1;
    }
    Ok((cmd, cfg))
}

#[tokio::main]
async fn main() -> ExitCode {
    let (cmd, cfg) = match parse_args() {
        Ok(x) => x,
        Err(err) => {
            eprintln!("error: {err}");
            return ExitCode::FAILURE;
        }
    };

    match cmd.as_str() {
        "help" => {
            println!(
                "pomelli-gap v0.2.0 (GraphProtocol GAP v2.2.0)\n\n\
                 Subcommands:\n  serve       Start embedded GAP gateway + SPA server\n  \
                 serve-stdio Run serverless NGC peer over stdin/stdout\n  \
                 doctor      Run SQLite/Cedar/GAP/Ollama diagnostics\n  \
                 print-sdl   Print POMELLI_SCHEMA_SDL\n"
            );
            ExitCode::SUCCESS
        }
        "print-sdl" => {
            print!("{POMELLI_SCHEMA_SDL}");
            ExitCode::SUCCESS
        }
        "doctor" => {
            let report = run_doctor(cfg).await;
            println!(
                "{}",
                serde_json::to_string_pretty(&report).unwrap_or_else(|_| "{}".to_owned())
            );
            ExitCode::SUCCESS
        }
        "serve-stdio" => match serve_stdio(cfg).await {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("serve-stdio failed: {e}");
                ExitCode::FAILURE
            }
        },
        "serve" => {
            let listen = cfg.listen_addr;
            let web_dir = cfg.web_dir.clone();
            match PomelliGapRuntime::assemble(cfg).await {
                Ok(rt) => match rt.serve(listen, web_dir).await {
                    Ok(()) => ExitCode::SUCCESS,
                    Err(e) => {
                        eprintln!("server error: {e}");
                        ExitCode::FAILURE
                    }
                },
                Err(e) => {
                    eprintln!("startup error: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        other => {
            eprintln!("unknown subcommand `{other}` (use serve|serve-stdio|doctor|print-sdl)");
            ExitCode::FAILURE
        }
    }
}
