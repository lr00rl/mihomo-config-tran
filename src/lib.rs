//! Config Script Transform - Transform YAML configurations using JavaScript scripts
//!
//! This library provides a way to dynamically modify configuration files using JavaScript.
//! It's designed to work with proxy configurations (like Clash/Clash Verge Rev) but can
//! work with any YAML-based configuration.
//!
//! # Example
//!
//! ```rust,no_run
//! use config_script_transform::{ScriptExecutor, ExecutorConfig};
//! use serde_json::json;
//!
//! # fn main() -> anyhow::Result<()> {
//! let executor = ScriptExecutor::new(ExecutorConfig::default());
//!
//! let script = r#"
//!     function main(config) {
//!         config.name = "Modified";
//!         console.log("Script executed");
//!         return config;
//!     }
//! "#;
//!
//! let config = json!({
//!     "name": "Original",
//!     "port": 8080
//! });
//!
//! let (result, logs) = executor.execute(script, &config, "example.js")?;
//!
//! println!("Result: {:?}", result);
//! for log in logs {
//!     println!("[{}] {}", log.level, log.message);
//! }
//! # Ok(())
//! # }
//! ```

pub mod executor;
pub mod config;

pub use executor::{ScriptExecutor, ScriptLog, ExecutorConfig};
pub use config::ConfigTransform;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Script execution error: {0}")]
    ScriptExecution(String),

    #[error("Configuration parsing error: {0}")]
    ConfigParsing(#[from] serde_yaml::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::error::Error),

    #[error("File error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Invalid configuration: {0}")]
    InvalidConfig(String),
}

pub type Result<T> = std::result::Result<T, Error>;
