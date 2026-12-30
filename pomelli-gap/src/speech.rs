use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use base64::Engine as _;
use serde_json::{Value, json};
use tokio::process::Command;

const MAX_AUDIO_BYTES: usize = 15 * 1024 * 1024;
const STT_TIMEOUT: Duration = Duration::from_secs(60);

struct TempDirGuard(PathBuf);

impl Drop for TempDirGuard {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn extension_for_mime(mime: Option<&str>) -> &'static str {
    let lower = mime.unwrap_or("").to_ascii_lowercase();
    if lower.contains("wav") {
        "wav"
    } else if lower.contains("ogg") || lower.contains("opus") {
        "ogg"
    } else if lower.contains("mp4") || lower.contains("m4a") || lower.contains("aac") {
        "m4a"
    } else if lower.contains("mpeg") || lower.contains("mp3") {
        "mp3"
    } else if lower.contains("flac") {
        "flac"
    } else {
        "webm"
    }
}

fn resolve_whisper_bin() -> Option<PathBuf> {
    if let Ok(explicit) = std::env::var("POMELLI_WHISPER_BIN") {
        let p = PathBuf::from(explicit.trim());
        if p.is_file() {
            return Some(p);
        }
    }

    if let Ok(home) = std::env::var("HOME") {
        let home_dir = PathBuf::from(home);
        let py_installs = home_dir.join(".asdf/installs/python");
        if let Ok(entries) = std::fs::read_dir(&py_installs) {
            let mut candidates: Vec<(String, PathBuf)> = entries
                .filter_map(Result::ok)
                .filter_map(|e| {
                    let name = e.file_name().to_string_lossy().into_owned();
                    let bin = e.path().join("bin/whisper");
                    bin.is_file().then_some((name, bin))
                })
                .collect();
            candidates.sort_by(|a, b| b.0.cmp(&a.0));
            if let Some((_, best)) = candidates.into_iter().next() {
                return Some(best);
            }
        }
        let p = home_dir.join(".asdf/shims/whisper");
        if p.is_file() {
            return Some(p);
        }
    }

    for abs in ["/usr/local/bin/whisper", "/opt/homebrew/bin/whisper"] {
        let p = Path::new(abs);
        if p.is_file() {
            return Some(p.to_path_buf());
        }
    }
    None
}

fn resolve_whisper_model() -> String {
    if let Ok(explicit) = std::env::var("POMELLI_WHISPER_MODEL") {
        let m = explicit.trim();
        if !m.is_empty() {
            return m.to_owned();
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        let cache = PathBuf::from(home).join(".cache/whisper");
        if cache.join("base.pt").is_file() {
            return "base".to_owned();
        }
        if cache.join("tiny.pt").is_file() {
            return "tiny".to_owned();
        }
    }
    "base".to_owned()
}

fn normalize_lang(lang: Option<&str>) -> Option<String> {
    let raw = lang?.trim().to_ascii_lowercase();
    if raw.is_empty() || raw == "auto" {
        return None;
    }
    let code = raw.split(['-', '_']).next().unwrap_or("");
    if code.len() == 2 && code.bytes().all(|b| b.is_ascii_lowercase()) {
        Some(code.to_owned())
    } else {
        None
    }
}

fn build_augmented_path() -> String {
    let existing = std::env::var("PATH").unwrap_or_default();
    let mut parts: Vec<&str> = Vec::new();
    for extra in ["/usr/local/bin", "/opt/homebrew/bin"] {
        if !existing.split(':').any(|p| p == extra) {
            parts.push(extra);
        }
    }
    if !existing.is_empty() {
        parts.push(&existing);
    }
    parts.join(":")
}

pub async fn transcribe_audio_base64(
    audio_base64: &str,
    mime_type: Option<&str>,
    lang: Option<&str>,
) -> Value {
    let started = Instant::now();
    let trimmed = audio_base64.trim();
    let raw_b64 = if let Some(idx) = trimmed.find(";base64,") {
        &trimmed[idx + 8..]
    } else {
        trimmed
    };
    if raw_b64.is_empty() {
        return json!({ "ok": false, "text": "", "error": "Audio payload is empty" });
    }

    let bytes = match base64::engine::general_purpose::STANDARD.decode(raw_b64) {
        Ok(b) => b,
        Err(e) => {
            return json!({ "ok": false, "text": "", "error": format!("Invalid base64 audio: {e}") });
        }
    };
    if bytes.is_empty() {
        return json!({ "ok": false, "text": "", "error": "Decoded audio is empty" });
    }
    if bytes.len() > MAX_AUDIO_BYTES {
        return json!({ "ok": false, "text": "", "error": "Audio exceeds 15 MiB limit" });
    }

    let Some(whisper_bin) = resolve_whisper_bin() else {
        return json!({
            "ok": false,
            "text": "",
            "error": "Local Whisper CLI not found (set POMELLI_WHISPER_BIN to enable offline dictation)"
        });
    };

    let tmp_dir = std::env::temp_dir().join(format!("pomelli-stt-{}", uuid::Uuid::new_v4()));
    if let Err(e) = std::fs::create_dir_all(&tmp_dir) {
        return json!({ "ok": false, "text": "", "error": format!("Temp dir error: {e}") });
    }
    let _guard = TempDirGuard(tmp_dir.clone());

    let ext = extension_for_mime(mime_type);
    let input_path = tmp_dir.join(format!("clip.{ext}"));
    if let Err(e) = std::fs::write(&input_path, &bytes) {
        return json!({ "ok": false, "text": "", "error": format!("Audio write error: {e}") });
    }

    let model = resolve_whisper_model();
    let mut cmd = Command::new(&whisper_bin);
    cmd.arg(&input_path)
        .arg("--model")
        .arg(&model)
        .arg("--output_format")
        .arg("txt")
        .arg("--output_dir")
        .arg(&tmp_dir)
        .arg("--fp16")
        .arg("False")
        .arg("--verbose")
        .arg("False")
        .env("PATH", build_augmented_path());

    if let Some(code) = normalize_lang(lang) {
        cmd.arg("--language").arg(code);
    }

    let out = match tokio::time::timeout(STT_TIMEOUT, cmd.output()).await {
        Ok(Ok(o)) => o,
        Ok(Err(e)) => {
            return json!({ "ok": false, "text": "", "error": format!("Failed to spawn Whisper: {e}") });
        }
        Err(_) => {
            return json!({ "ok": false, "text": "", "error": "Local Whisper transcription timed out (60s)" });
        }
    };

    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        let msg = stderr
            .lines()
            .rev()
            .find(|l| !l.trim().is_empty())
            .unwrap_or("Whisper exited with error")
            .trim();
        return json!({ "ok": false, "text": "", "error": msg });
    }

    let txt_path = tmp_dir.join("clip.txt");
    let text = match std::fs::read_to_string(&txt_path) {
        Ok(s) => s.trim().to_owned(),
        Err(e) => {
            return json!({ "ok": false, "text": "", "error": format!("Missing Whisper transcript: {e}") });
        }
    };

    json!({
        "ok": true,
        "text": text,
        "engine": format!("whisper-local:{model}"),
        "latencyMs": started.elapsed().as_millis() as u64,
    })
}
