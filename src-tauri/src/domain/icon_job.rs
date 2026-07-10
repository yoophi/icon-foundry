use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub const MASTER_SIZE: u32 = 1024;
pub const CONTENT_SIZE: u32 = 824;
pub const CONTENT_OFFSET: u32 = (MASTER_SIZE - CONTENT_SIZE) / 2;
pub const CORNER_RADIUS: f32 = 185.0;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildIconRequest {
    pub source_path: PathBuf,
    pub output_dir: PathBuf,
    pub output_name: String,
}

impl BuildIconRequest {
    pub fn validate(self) -> Result<Self, IconBuildError> {
        if self.source_path.as_os_str().is_empty() {
            return Err(IconBuildError::InvalidRequest(
                "Source image path is required.".into(),
            ));
        }
        if self.output_dir.as_os_str().is_empty() {
            return Err(IconBuildError::InvalidRequest(
                "Output directory is required.".into(),
            ));
        }
        if self.output_name.trim().is_empty() {
            return Err(IconBuildError::InvalidRequest(
                "Output name is required.".into(),
            ));
        }
        let output_name = sanitize_output_name(&self.output_name);
        if output_name.is_empty() {
            return Err(IconBuildError::InvalidRequest(
                "Output name must contain a letter or number.".into(),
            ));
        }
        Ok(Self {
            output_name,
            ..self
        })
    }

    pub fn iconset_path(&self) -> PathBuf {
        self.output_dir
            .join(format!("{}.iconset", self.output_name))
    }

    pub fn icns_path(&self) -> PathBuf {
        self.output_dir.join(format!("{}.icns", self.output_name))
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildIconResult {
    pub icns_path: PathBuf,
    pub iconset_path: PathBuf,
    pub generated_files: usize,
}

#[derive(Debug, Error)]
pub enum IconBuildError {
    #[error("{0}")]
    InvalidRequest(String),
    #[error("Source image does not exist: {0}")]
    MissingSource(PathBuf),
    #[error("Output directory does not exist: {0}")]
    MissingOutputDirectory(PathBuf),
    #[error("Unsupported image format. Use PNG, JPEG, or WebP.")]
    UnsupportedFormat,
    #[error("Could not decode the source image: {0}")]
    Decode(String),
    #[error("Could not write icon resources: {0}")]
    Write(String),
    #[error("macOS iconutil failed: {0}")]
    IconUtil(String),
    #[cfg(not(target_os = "macos"))]
    #[error("macOS icon generation is only available on macOS.")]
    UnsupportedPlatform,
}

fn sanitize_output_name(raw: &str) -> String {
    let cleaned: String = raw
        .trim()
        .chars()
        .map(|character| {
            if character.is_alphanumeric() || matches!(character, '-' | '_' | ' ') {
                character
            } else {
                '-'
            }
        })
        .collect();
    cleaned.trim_matches([' ', '-', '_']).to_string()
}

pub fn is_supported_image(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .map(|extension| {
            matches!(
                extension.to_ascii_lowercase().as_str(),
                "png" | "jpg" | "jpeg" | "webp"
            )
        })
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_output_name() {
        let request = BuildIconRequest {
            source_path: "dog.png".into(),
            output_dir: "/tmp".into(),
            output_name: "  My: App/Icon  ".into(),
        }
        .validate()
        .unwrap();

        assert_eq!(request.output_name, "My- App-Icon");
        assert_eq!(request.icns_path(), PathBuf::from("/tmp/My- App-Icon.icns"));
    }

    #[test]
    fn recognizes_supported_extensions_case_insensitively() {
        assert!(is_supported_image(Path::new("photo.JPEG")));
        assert!(is_supported_image(Path::new("art.webp")));
        assert!(!is_supported_image(Path::new("vector.svg")));
    }
}
