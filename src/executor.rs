//! JavaScript script executor for configuration transformation
//! Adapted from Clash Verge Rev's script execution engine

use anyhow::{anyhow, Result};
use boa_engine::{Context, JsString, JsValue, Source, native_function::NativeFunction};
use log::{debug, warn};
use parking_lot::Mutex;
use serde_json::Value;
use std::sync::Arc;

const MAX_OUTPUTS: usize = 1000;
const MAX_OUTPUT_SIZE: usize = 1024 * 1024; // 1MB
const MAX_JSON_SIZE: usize = 10 * 1024 * 1024; // 10MB

/// Configuration for the script executor
#[derive(Debug, Clone)]
pub struct ExecutorConfig {
    /// Maximum number of log outputs
    pub max_outputs: usize,
    /// Maximum total size of log outputs (bytes)
    pub max_output_size: usize,
    /// Maximum size of JSON configuration (bytes)
    pub max_json_size: usize,
}

impl Default for ExecutorConfig {
    fn default() -> Self {
        Self {
            max_outputs: MAX_OUTPUTS,
            max_output_size: MAX_OUTPUT_SIZE,
            max_json_size: MAX_JSON_SIZE,
        }
    }
}

/// Log entry from script execution
#[derive(Debug, Clone)]
pub struct ScriptLog {
    pub level: String,
    pub message: String,
}

/// JavaScript script executor
pub struct ScriptExecutor {
    config: ExecutorConfig,
}

impl ScriptExecutor {
    /// Create a new executor with default configuration
    pub fn new(config: ExecutorConfig) -> Self {
        Self { config }
    }

    /// Execute a script with the given configuration
    ///
    /// # Arguments
    ///
    /// * `script` - JavaScript code containing a `main(config, name)` function
    /// * `config` - JSON configuration to transform
    /// * `name` - Name of the script (for logging/identification)
    ///
    /// # Returns
    ///
    /// A tuple of (transformed_config, script_logs)
    ///
    /// # Errors
    ///
    /// Returns an error if script execution fails or if limits are exceeded
    pub fn execute(
        &self,
        script: &str,
        config: &Value,
        name: &str,
    ) -> Result<(Value, Vec<ScriptLog>)> {
        let mut context = Context::default();
        let outputs = Arc::new(Mutex::new(vec![]));
        let total_size = Arc::new(Mutex::new(0usize));

        let outputs_clone = Arc::clone(&outputs);
        let total_size_clone = Arc::clone(&total_size);
        let max_outputs = self.config.max_outputs;
        let max_output_size = self.config.max_output_size;

        // Register the logging function
        let _ = context.register_global_builtin_callable("__verge_log__".into(), 2, unsafe {
            NativeFunction::from_closure(move |_: &JsValue, args: &[JsValue], context: &mut Context| {
                let level = args
                    .first()
                    .ok_or_else(|| boa_engine::JsError::from_opaque(JsString::from("Missing level argument").into()))?;
                let level = level.to_string(context)?;
                let level = level.to_std_string().map_err(|_| {
                    boa_engine::JsError::from_opaque(JsString::from("Failed to convert level to string").into())
                })?;

                let data = args
                    .get(1)
                    .ok_or_else(|| boa_engine::JsError::from_opaque(JsString::from("Missing data argument").into()))?;
                let data = data.to_string(context)?;
                let data = data.to_std_string().map_err(|_| {
                    boa_engine::JsError::from_opaque(JsString::from("Failed to convert data to string").into())
                })?;

                // Check output limits
                if outputs_clone.lock().len() >= max_outputs {
                    return Err(boa_engine::JsError::from_opaque(
                        JsString::from("Maximum number of log outputs exceeded").into(),
                    ));
                }

                let mut size = total_size_clone.lock();
                let new_size = *size + level.len() + data.len();
                if new_size > max_output_size {
                    return Err(boa_engine::JsError::from_opaque(
                        JsString::from("Maximum output size exceeded").into(),
                    ));
                }
                *size = new_size;
                drop(size);
                outputs_clone.lock().push(ScriptLog {
                    level,
                    message: data,
                });
                Ok(JsValue::undefined())
            })
        });

        // Setup console object
        let _ = context.eval(Source::from_bytes(
            r#"var console = Object.freeze({
        log(data){__verge_log__("log",JSON.stringify(data, null, 2))},
        info(data){__verge_log__("info",JSON.stringify(data, null, 2))},
        error(data){__verge_log__("error",JSON.stringify(data, null, 2))},
        debug(data){__verge_log__("debug",JSON.stringify(data, null, 2))},
        warn(data){__verge_log__("warn",JSON.stringify(data, null, 2))},
        table(data){__verge_log__("table",JSON.stringify(data, null, 2))},
      });"#,
        ));

        // Convert config to JSON string
        let config_str = serde_json::to_string(config)?;
        if config_str.len() > self.config.max_json_size {
            return Err(anyhow!("Configuration size exceeds maximum allowed size"));
        }

        // Safely escape the name parameter
        let safe_name = escape_js_string_for_single_quote(name);
        if safe_name.len() > 1024 {
            return Err(anyhow!("Name parameter too long"));
        }

        // Build the complete script to execute
        let code = format!(
            r"try{{
        {script};
        JSON.stringify(main({config_str},'{safe_name}')||'')
      }} catch(err) {{
        `__error_flag__ ${{err.toString()}}`
      }}"
        );

        debug!("Executing script: {}", name);

        if let Ok(result) = context.eval(Source::from_bytes(code.as_str())) {
            if !result.is_string() {
                return Err(anyhow!("main function should return object"));
            }
            let result = result
                .to_string(&mut context)
                .map_err(|e| anyhow!("Failed to convert JS result to string: {}", e))?;
            let result = result
                .to_std_string()
                .map_err(|_| anyhow!("Failed to convert JS string to std string"))?;

            if result.len() > self.config.max_json_size {
                return Err(anyhow!("Script result exceeds maximum allowed size"));
            }

            let res: Result<Value, _> = parse_json_safely(&result);

            match res {
                Ok(config) => {
                    debug!("Script executed successfully: {}", name);
                    Ok((config, outputs.lock().to_vec()))
                }
                Err(err) => {
                    warn!("Script execution failed: {}", err);
                    outputs.lock().push(ScriptLog {
                        level: "exception".to_string(),
                        message: "Script execution failed".to_string(),
                    });
                    Ok((config.clone(), outputs.lock().to_vec()))
                }
            }
        } else {
            Err(anyhow!("main function should return object"))
        }
    }
}

fn parse_json_safely(json_str: &str) -> Result<Value> {
    if json_str.len() > MAX_JSON_SIZE {
        return Err(anyhow!("JSON string too large"));
    }

    let json_str = strip_outer_quotes(json_str);
    Ok(serde_json::from_str(json_str)?)
}

/// Safely remove outer quotes from a string
fn strip_outer_quotes(s: &str) -> &str {
    let s = s.trim();

    if s.len() < 2 {
        return s;
    }

    if (s.starts_with('"') && s.ends_with('"')) || (s.starts_with('\'') && s.ends_with('\'')) {
        &s[1..s.len() - 1]
    } else {
        s
    }
}

/// Safely escape special characters in a string for use in JavaScript single-quoted strings
fn escape_js_string_for_single_quote(s: &str) -> String {
    if s.len() > 10240 {
        return s[..10240]
            .replace('\\', "\\\\")
            .replace('\'', "\\'");
    }

    s.replace('\\', "\\\\")
        .replace('\'', "\\'")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_basic_script_execution() {
        let executor = ScriptExecutor::new(ExecutorConfig::default());

        let script = r#"
            function main(config) {
                config.name = "Modified";
                console.log("Script executed");
                return config;
            }
        "#;

        let config = json!({
            "name": "Original",
            "port": 8080
        });

        let (result, logs) = executor.execute(script, &config, "test.js").unwrap();

        assert_eq!(result["name"], "Modified");
        assert_eq!(result["port"], 8080);
        assert!(!logs.is_empty());
    }

    #[test]
    fn test_array_manipulation() {
        let executor = ScriptExecutor::new(ExecutorConfig::default());

        let script = r#"
            function main(config) {
                if (Array.isArray(config.rules)) {
                    config.rules.push("NEW_RULE");
                }
                return config;
            }
        "#;

        let config = json!({
            "rules": ["rule1", "rule2"]
        });

        let (result, _) = executor.execute(script, &config, "test.js").unwrap();

        assert_eq!(result["rules"][0], "rule1");
        assert_eq!(result["rules"][1], "rule2");
        assert_eq!(result["rules"][2], "NEW_RULE");
    }

    #[test]
    fn test_escape_special_characters() {
        let test_cases = vec![
            ("simple", "simple"),
            ("with'quote", "with\\'quote"),
            ("with\\backslash", "with\\\\backslash"),
            ("with\nnewline", "with\\nnewline"),
        ];

        for (input, expected) in test_cases {
            let result = escape_js_string_for_single_quote(input);
            assert_eq!(result, expected, "Failed for input: {}", input);
        }
    }

    #[test]
    fn test_strip_outer_quotes() {
        assert_eq!(strip_outer_quotes(""), "");
        assert_eq!(strip_outer_quotes("'"), "'");
        assert_eq!(strip_outer_quotes("\""), "\"");
        assert_eq!(strip_outer_quotes("''"), "");
        assert_eq!(strip_outer_quotes("\"\""), "");
        assert_eq!(strip_outer_quotes("'a'"), "a");
        assert_eq!(strip_outer_quotes("\"a\""), "a");
    }

    #[test]
    fn test_console_output() {
        let executor = ScriptExecutor::new(ExecutorConfig::default());

        let script = r#"
            function main(config) {
                console.log("Log message");
                console.info("Info message");
                console.error("Error message");
                return config;
            }
        "#;

        let config = json!({"test": "value"});

        let (_, logs) = executor.execute(script, &config, "test.js").unwrap();

        assert_eq!(logs.len(), 3);
        assert_eq!(logs[0].level, "log");
        assert_eq!(logs[1].level, "info");
        assert_eq!(logs[2].level, "error");
    }

    #[test]
    fn test_config_size_limit() {
        let executor = ScriptExecutor::new(ExecutorConfig::default());

        let script = "function main(config) { return config; }";

        // Create a large config
        let mut large_config = serde_json::Map::new();
        large_config.insert(
            "data".to_string(),
            Value::String("x".repeat(15 * 1024 * 1024)), // 15MB
        );

        let result = executor.execute(script, &Value::Object(large_config), "test.js");
        assert!(result.is_err(), "Should fail with large config");
    }
}
