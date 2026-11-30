//! Data models for tracked temporary directories.

use std::path::PathBuf;

use jiff::civil::DateTime;
use serde::{Deserialize, Serialize};

fn default_prefix() -> String {
    "tempit".to_string()
}

/// Metadata for a tracked temporary directory (persisted as JSON).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DirectoryInfo {
    pub path: PathBuf,
    pub created: DateTime,
    #[serde(default = "default_prefix")]
    pub prefix: String,
}

/// Runtime statistics for a directory (computed on demand, not persisted).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DirectoryStats {
    pub size_bytes: u64,
    pub human_size: String,
    pub file_count: usize,
    pub dir_count: usize,
    pub age: String,
}

#[cfg(test)]
mod tests {
    use jiff::civil::date;

    use super::*;

    /// Storage files written by tempit <= 2.1.0 (chrono `NaiveDateTime`) must still load.
    #[test]
    fn deserializes_legacy_chrono_timestamps() {
        let json = r#"[
            {"path": "/tmp/a", "created": "2026-11-21T12:34:56.123456789", "prefix": "a"},
            {"path": "/tmp/b", "created": "2026-11-21T12:34:56"}
        ]"#;
        let dirs: Vec<DirectoryInfo> = serde_json::from_str(json).unwrap();
        assert_eq!(
            dirs[0].created,
            date(2026, 11, 21).at(12, 34, 56, 123_456_789)
        );
        assert_eq!(dirs[1].created, date(2026, 11, 21).at(12, 34, 56, 0));
        assert_eq!(dirs[1].prefix, "tempit");
    }

    #[test]
    fn created_roundtrips_through_json() {
        let info = DirectoryInfo {
            path: PathBuf::from("/tmp/a"),
            created: date(2026, 11, 21).at(12, 34, 56, 123_456_789),
            prefix: "a".to_string(),
        };
        let json = serde_json::to_string(&info).unwrap();
        assert!(json.contains(r#""created":"2026-11-21T12:34:56.123456789""#));
        assert_eq!(serde_json::from_str::<DirectoryInfo>(&json).unwrap(), info);
    }
}
