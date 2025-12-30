# Quick Start Guide

## Installation

### 1. Build from source

```bash
cd mihomo-config-tran
cargo build --release
```

The binary will be at `target/release/config-script-transform`

### 2. Add to PATH (optional)

```bash
sudo cp target/release/config-script-transform /usr/local/bin/
```

Then you can use it from anywhere:
```bash
config-script-transform --help
```

## Basic Usage

### Example 1: Transform with a script file

```bash
config-script-transform \
  --config clash.yaml \
  --script enhance.js \
  --output result.yaml
```

### Example 2: Transform and print to stdout

```bash
config-script-transform \
  --config clash.yaml \
  --script enhance.js
```

### Example 3: Use inline script

```bash
config-script-transform \
  --config clash.yaml \
  --inline-script 'function main(config) { config.mode = "rule"; return config; }'
```

### Example 4: Verbose mode (for debugging)

```bash
config-script-transform \
  --config clash.yaml \
  --script enhance.js \
  --output result.yaml \
  --verbose
```

## Writing Transformation Scripts

Your script must define a `main(config, name)` function:

```javascript
function main(config, name) {
    // Your transformation code here
    config.port = 8080;

    // Use console for output
    console.log("Port updated to 8080");

    return config;
}
```

### Available Console Methods

```javascript
console.log(msg)     // Print message
console.info(msg)    // Info message
console.warn(msg)    // Warning
console.error(msg)   // Error
console.debug(msg)   // Debug
console.table(data)  // Table format
```

### Script Examples

#### Example 1: Modify basic settings

```javascript
function main(config, name) {
    config["log-level"] = "debug";
    config["allow-lan"] = true;
    config.mode = "rule";

    console.log("Configuration updated");
    return config;
}
```

#### Example 2: Add a proxy

```javascript
function main(config, name) {
    if (!Array.isArray(config.proxies)) {
        config.proxies = [];
    }

    config.proxies.push({
        name: "MyProxy",
        type: "ss",
        server: "example.com",
        port: 8388,
        cipher: "aes-256-gcm",
        password: "password123"
    });

    console.log(`Added proxy: MyProxy`);
    return config;
}
```

#### Example 3: Filter and modify rules

```javascript
function main(config, name) {
    if (Array.isArray(config.rules)) {
        // Add a new rule at the beginning
        config.rules.unshift("DOMAIN,example.com,DIRECT");

        // Remove REJECT rules
        config.rules = config.rules.filter(r => !r.includes("REJECT"));

        console.log(`Total rules: ${config.rules.length}`);
    }

    return config;
}
```

#### Example 4: Modify proxy groups

```javascript
function main(config, name) {
    if (Array.isArray(config["proxy-groups"])) {
        for (const group of config["proxy-groups"]) {
            if (group.type === "select") {
                group.name = `[SELECT] ${group.name}`;
            }
        }
    }

    return config;
}
```

## Testing

Run the built-in tests:

```bash
cargo test
```

Run tests with output:

```bash
cargo test -- --nocapture
```

## Provided Examples

The `examples/` directory contains:

1. **clash_config.yaml** - Example Clash configuration
2. **enhance.js** - Basic transformation script
3. **filter_proxies.js** - Advanced proxy filtering example

Try them:

```bash
# Basic example
./target/release/config-script-transform \
  --config examples/clash_config.yaml \
  --script examples/enhance.js \
  --output /tmp/result.yaml

# Advanced example
./target/release/config-script-transform \
  --config examples/clash_config.yaml \
  --script examples/filter_proxies.js \
  --output /tmp/filtered.yaml
```

## Tips & Tricks

### 1. Check syntax without saving

```bash
config-script-transform \
  --config clash.yaml \
  --script enhance.js
```

If it prints the YAML without errors, the transformation succeeded.

### 2. Debug your script

Use `console.log()` to print values:

```javascript
function main(config, name) {
    console.log("Current config keys:", Object.keys(config));
    console.log("Proxies count:", config.proxies?.length || 0);

    // ... your code ...

    return config;
}
```

### 3. Safe property access

Use optional chaining to avoid errors:

```javascript
// Safe - won't error if proxies doesn't exist
config.proxies?.forEach(p => {
    console.log(p.name);
});

// Better - explicit check
if (Array.isArray(config.proxies)) {
    config.proxies.forEach(p => {
        console.log(p.name);
    });
}
```

### 4. Use helper functions

```javascript
function main(config, name) {
    // Helper function
    function findProxyByName(proxyName) {
        return (config.proxies || []).find(p => p.name === proxyName);
    }

    const proxy = findProxyByName("MyProxy");
    if (proxy) {
        console.log("Found proxy:", proxy.name);
    }

    return config;
}
```

## Troubleshooting

### Error: "No such file or directory"

Make sure file paths are correct:

```bash
# Check file exists
ls -la clash.yaml enhance.js

# Use absolute paths if needed
config-script-transform \
  --config /path/to/clash.yaml \
  --script /path/to/enhance.js
```

### Script returns an error

Enable verbose mode:

```bash
config-script-transform \
  --config clash.yaml \
  --script enhance.js \
  --verbose
```

This will show detailed logs including script execution details.

### JSON parsing error

Make sure your script returns a valid object:

```javascript
function main(config, name) {
    // WRONG - returns undefined
    config.port = 8080;
    // Missing: return config;
}

// CORRECT
function main(config, name) {
    config.port = 8080;
    return config;  // Don't forget!
}
```

## Integration with Clash Verge Rev / Mihomo

You can use this tool to pre-process configurations before using them:

```bash
# 1. Generate your configuration with your custom scripts
config-script-transform \
  --config base-config.yaml \
  --script my-enhancements.js \
  --output final-config.yaml

# 2. Use the final config with Clash Verge Rev or Mihomo
clash-verge-rev --config-file final-config.yaml
# or
./mihomo -f final-config.yaml
```

## Further Reading

- See [README.md](README.md) for detailed documentation
- Check `examples/` for more script examples
- Read [Clash documentation](https://docs.cfw.lbyczf.com/) for configuration details
