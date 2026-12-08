//! Optional out-of-process `markitdown` CLI adapter (`app::ports::DocumentTextExtractor`).

use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use app::AppError;
use app::ports::{DocumentTextExtractor, ExtractedDocument};
use tempfile::Builder;

const ALLOWED_EXTENSIONS: &[&str] = &[
    "pdf", "docx", "xlsx", "xls", "pptx", "msg", "html", "htm", "csv", "txt",
];

/// Configuration for the optional `markitdown` CLI sidecar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MarkitdownConfig {
    /// Whether `markitdown` extraction is enabled (`MARKITDOWN_ENABLED`, default `false`).
    pub enabled: bool,
    /// Path or binary name for `markitdown` (`MARKITDOWN_BIN`, default `"markitdown"`).
    pub bin: String,
    /// Maximum execution time in milliseconds (`MARKITDOWN_TIMEOUT_MS`, default `15000`).
    pub timeout_ms: u64,
    /// Maximum input payload size in bytes (`MARKITDOWN_MAX_BYTES`, default `10_485_760`).
    pub max_bytes: usize,
}

impl Default for MarkitdownConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            bin: "markitdown".to_owned(),
            timeout_ms: 15_000,
            max_bytes: 10 * 1024 * 1024,
        }
    }
}

/// Invokes `markitdown` out-of-process on a temporary file with allowlist, size, and timeout guards.
#[derive(Debug, Clone)]
pub struct SubprocessMarkitdownExtractor {
    cfg: MarkitdownConfig,
}

impl SubprocessMarkitdownExtractor {
    /// Creates a new [`SubprocessMarkitdownExtractor`] from `cfg`.
    #[must_use]
    pub fn new(cfg: MarkitdownConfig) -> Self {
        Self { cfg }
    }
}

impl DocumentTextExtractor for SubprocessMarkitdownExtractor {
    fn extract_markdown(
        &self,
        filename: &str,
        bytes: &[u8],
    ) -> Result<ExtractedDocument, AppError> {
        if !self.cfg.enabled {
            return Err(AppError::Storage(
                "markitdown extractor is disabled (set MARKITDOWN_ENABLED=true)".to_owned(),
            ));
        }
        if bytes.is_empty() {
            return Err(AppError::Validation(
                "document body must not be empty".to_owned(),
            ));
        }
        if bytes.len() > self.cfg.max_bytes {
            return Err(AppError::Validation(format!(
                "document exceeds MARKITDOWN_MAX_BYTES ({} > {})",
                bytes.len(),
                self.cfg.max_bytes
            )));
        }

        let ext = validated_extension(filename)?;
        let suffix = format!(".{ext}");
        let mut temp = Builder::new()
            .prefix("mf-md-")
            .suffix(&suffix)
            .tempfile()
            .map_err(|e| AppError::Storage(format!("failed to create temp file: {e}")))?;
        temp.write_all(bytes)
            .and_then(|()| temp.flush())
            .map_err(|e| AppError::Storage(format!("failed to write temp file: {e}")))?;

        let mut child = Command::new(&self.cfg.bin)
            .arg(temp.path())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| AppError::Storage(format!("failed to spawn markitdown: {e}")))?;

        let timeout = Duration::from_millis(self.cfg.timeout_ms.max(100));
        let start = Instant::now();
        loop {
            match child.try_wait() {
                Ok(Some(_status)) => break,
                Ok(None) => {
                    if start.elapsed() >= timeout {
                        let _ = child.kill();
                        let _ = child.wait();
                        return Err(AppError::Storage(format!(
                            "markitdown timed out after {} ms",
                            self.cfg.timeout_ms
                        )));
                    }
                    thread::sleep(Duration::from_millis(15));
                }
                Err(e) => {
                    let _ = child.kill();
                    return Err(AppError::Storage(format!("markitdown wait failed: {e}")));
                }
            }
        }

        let output = child
            .wait_with_output()
            .map_err(|e| AppError::Storage(format!("markitdown output error: {e}")))?;
        if !output.status.success() {
            return Err(AppError::Storage(format!(
                "markitdown exited with status {}",
                output.status
            )));
        }
        let markdown = String::from_utf8(output.stdout)
            .map_err(|e| AppError::Storage(format!("markitdown produced non-UTF-8 output: {e}")))?;

        Ok(ExtractedDocument {
            markdown,
            extractor: "markitdown".to_owned(),
        })
    }
}

fn validated_extension(filename: &str) -> Result<String, AppError> {
    let ext = Path::new(filename)
        .extension()
        .and_then(|s| s.to_str())
        .map(str::to_ascii_lowercase)
        .ok_or_else(|| AppError::Validation("filename must include an extension".to_owned()))?;

    if ALLOWED_EXTENSIONS.contains(&ext.as_str()) {
        Ok(ext)
    } else {
        Err(AppError::Validation(format!(
            "unsupported document extension '.{ext}'"
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn disabled_extractor_and_validation_guards_work() {
        let disabled = SubprocessMarkitdownExtractor::new(MarkitdownConfig::default());
        assert!(matches!(
            disabled.extract_markdown("a.pdf", b"data"),
            Err(AppError::Storage(_))
        ));

        let enabled = SubprocessMarkitdownExtractor::new(MarkitdownConfig {
            enabled: true,
            max_bytes: 4,
            ..MarkitdownConfig::default()
        });
        assert!(matches!(
            enabled.extract_markdown("a.pdf", b""),
            Err(AppError::Validation(_))
        ));
        assert!(matches!(
            enabled.extract_markdown("a.pdf", b"12345"),
            Err(AppError::Validation(_))
        ));
        assert!(matches!(
            enabled.extract_markdown("run.exe", b"12"),
            Err(AppError::Validation(_))
        ));
    }

    #[test]
    fn subprocess_extractor_runs_stub_binary_and_returns_markdown() {
        let dir = tempdir().expect("tempdir");
        #[cfg(windows)]
        let script_path = {
            let p = dir.path().join("fake_markitdown.cmd");
            std::fs::write(&p, "@echo off\r\necho # Extracted %~x1\r\n").expect("write cmd");
            p
        };
        #[cfg(not(windows))]
        let script_path = {
            use std::os::unix::fs::PermissionsExt;
            let p = dir.path().join("fake_markitdown.sh");
            std::fs::write(&p, "#!/bin/sh\necho '# Extracted .pdf'\n").expect("write sh");
            std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).expect("chmod");
            p
        };

        let extractor = SubprocessMarkitdownExtractor::new(MarkitdownConfig {
            enabled: true,
            bin: script_path.to_string_lossy().into_owned(),
            timeout_ms: 5_000,
            max_bytes: 1024,
        });
        let doc = extractor
            .extract_markdown("invoice.pdf", b"%PDF-1.4")
            .expect("extract");
        assert_eq!(doc.extractor, "markitdown");
        assert!(doc.markdown.contains("# Extracted .pdf"));
    }
}
