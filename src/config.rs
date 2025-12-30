//! Configuration file handling

use crate::{executor::ScriptExecutor, Error, Result};
use log::info;
use serde_json::Value;
use std::path::Path;

/// Main configuration transform interface
pub struct ConfigTransform {
    executor: ScriptExecutor,
}

impl ConfigTransform {
    /// Create a new ConfigTransform with default executor
    pub fn new() -> Self {
        Self::with_executor(ScriptExecutor::new(Default::default()))
    }

    /// Create a new ConfigTransform with custom executor
    pub fn with_executor(executor: ScriptExecutor) -> Self {
        Self { executor }
    }

    /// Load YAML configuration from a file
    pub fn load_config<P: AsRef<Path>>(path: P) -> Result<Value> {
        let path = path.as_ref();
        info!("Loading configuration from: {:?}", path);

        let content = std::fs::read_to_string(path)?;
        Self::load_config_from_string(&content)
    }

    /// Load YAML configuration from a string
    pub fn load_config_from_string(content: &str) -> Result<Value> {
        // Parse YAML and convert to JSON
        let yaml_value: serde_yaml::Value = serde_yaml::from_str(content)?;
        let json_value = serde_json::to_value(yaml_value)
            .map_err(|e| Error::Json(e))?;

        Ok(json_value)
    }

    /// Load JavaScript script from a file
    pub fn load_script<P: AsRef<Path>>(path: P) -> Result<String> {
        let path = path.as_ref();
        info!("Loading script from: {:?}", path);

        let content = std::fs::read_to_string(path)?;
        Ok(content)
    }

    /// Load JavaScript script from a string
    pub fn load_script_from_string(content: &str) -> Result<String> {
        Ok(content.to_string())
    }

    /// Transform configuration using a script
    pub fn transform<P: AsRef<Path>>(
        &self,
        config_path: P,
        script_path: P,
    ) -> Result<(Value, Vec<crate::ScriptLog>)> {
        let config = Self::load_config(&config_path)?;
        let script = Self::load_script(&script_path)?;

        self.transform_with_script(&config, &script, "script.js")
    }

    /// Transform configuration using a script content string
    pub fn transform_with_string<P: AsRef<Path>>(
        &self,
        config_path: P,
        script: &str,
    ) -> Result<(Value, Vec<crate::ScriptLog>)> {
        let config = Self::load_config(&config_path)?;
        self.transform_with_script(&config, script, "inline.js")
    }

    /// Transform configuration using an already-loaded configuration and script
    pub fn transform_with_script(
        &self,
        config: &Value,
        script: &str,
        name: &str,
    ) -> Result<(Value, Vec<crate::ScriptLog>)> {
        info!("Transforming configuration using script: {}", name);

        self.executor
            .execute(script, config, name)
            .map_err(|e| Error::ScriptExecution(e.to_string()))
    }

    /// Save configuration to YAML file
    pub fn save_config<P: AsRef<Path>>(config: &Value, path: P) -> Result<()> {
        let path = path.as_ref();
        info!("Saving configuration to: {:?}", path);

        // Convert JSON back to YAML
        let yaml_value: serde_yaml::Value = serde_json::from_value(config.clone())?;
        let yaml_string = serde_yaml::to_string(&yaml_value)?;

        std::fs::write(path, yaml_string)?;

        Ok(())
    }
}

impl Default for ConfigTransform {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_load_config_from_string() {
        let yaml_content = r#"
port: 8080
rules:
  - rule1
  - rule2
"#;

        let config = ConfigTransform::load_config_from_string(yaml_content).unwrap();

        assert_eq!(config["port"], 8080);
        assert_eq!(config["rules"][0], "rule1");
        assert_eq!(config["rules"][1], "rule2");
    }

    #[test]
    fn test_save_and_load() {
        use tempfile::NamedTempFile;

        let config = serde_json::json!({
            "port": 8080,
            "name": "test"
        });

        let temp_file = NamedTempFile::new().unwrap();
        let path = temp_file.path();

        ConfigTransform::save_config(&config, path).unwrap();

        let loaded = ConfigTransform::load_config(path).unwrap();
        assert_eq!(loaded["port"], 8080);
        assert_eq!(loaded["name"], "test");
    }
}
