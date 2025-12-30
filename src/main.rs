use clap::Parser;
use config_script_transform::ConfigTransform;
use log::info;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(
    name = "config-script-transform",
    version = "0.1.0",
    about = "Transform YAML configurations using JavaScript scripts",
    long_about = "A CLI tool to dynamically modify YAML configuration files using JavaScript. Perfect for transforming proxy configurations (Clash, etc.) or any YAML-based config files."
)]
struct Args {
    /// Path to the YAML configuration file
    #[arg(short, long, value_name = "FILE")]
    config: PathBuf,

    /// Path to the JavaScript transformation script (required if --inline-script is not provided)
    #[arg(short, long, value_name = "FILE")]
    script: Option<PathBuf>,

    /// Path to save the transformed configuration (optional, prints to stdout if not provided)
    #[arg(short, long, value_name = "FILE")]
    output: Option<PathBuf>,

    /// Enable verbose logging
    #[arg(short, long)]
    verbose: bool,

    /// Inline JavaScript script (alternative to --script)
    #[arg(short = 'S', long)]
    inline_script: Option<String>,
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();

    // Initialize logging
    let log_level = if args.verbose { "debug" } else { "info" };
    env_logger::Builder::from_default_env()
        .filter_level(log_level.parse()?)
        .format_timestamp(None)
        .init();

    info!("config-script-transform started");
    info!("Config file: {:?}", args.config);

    // Validate that either --script or --inline-script is provided
    if args.script.is_none() && args.inline_script.is_none() {
        anyhow::bail!("Either --script <FILE> or --inline-script <SCRIPT> must be provided");
    }

    // Create transformer
    let transformer = ConfigTransform::new();

    // Load configuration
    let config = ConfigTransform::load_config(&args.config)?;
    info!("Configuration loaded successfully");

    // Load script
    let script = if let Some(inline_script) = args.inline_script {
        info!("Using inline script");
        inline_script
    } else if let Some(script_path) = args.script {
        info!("Script file: {:?}", script_path);
        ConfigTransform::load_script(&script_path)?
    } else {
        anyhow::bail!("No script provided");
    };

    // Execute transformation
    let (transformed_config, logs) = transformer.transform_with_script(&config, &script, "transform.js")?;

    // Print script logs
    if !logs.is_empty() {
        println!("\n=== Script Output ===");
        for log in logs {
            println!("[{}] {}", log.level, log.message);
        }
        println!();
    }

    // Handle output
    if let Some(output_path) = args.output {
        ConfigTransform::save_config(&transformed_config, &output_path)?;
        info!("Configuration saved to: {:?}", output_path);
        println!("✓ Transformation complete. Output saved to: {}", output_path.display());
    } else {
        // Print to stdout
        let yaml_output = serde_yaml::to_string(&transformed_config)?;
        println!("{}", yaml_output);
    }

    info!("config-script-transform completed successfully");
    Ok(())
}
