/**
 * Example JavaScript transformation script
 * Demonstrates how to modify Clash configuration dynamically
 */

function main(config, name) {
    console.log(`Processing configuration: ${name}`);

    // 1. Modify basic settings
    config["log-level"] = "debug";
    config["allow-lan"] = false;

    console.log("Updated log level to: debug");
    console.log("Disabled allow-lan");

    // 2. Add new proxies
    if (!Array.isArray(config.proxies)) {
        config.proxies = [];
    }

    config.proxies.push({
        name: "CustomProxy",
        type: "ss",
        server: "custom.example.com",
        port: 8388,
        cipher: "aes-256-gcm",
        password: "custompassword"
    });

    console.log("Added custom proxy");

    // 3. Modify proxy groups
    if (Array.isArray(config["proxy-groups"])) {
        // Find and update the Proxy group
        for (let i = 0; i < config["proxy-groups"].length; i++) {
            if (config["proxy-groups"][i].name === "Proxy") {
                // Add the new proxy to the selection
                if (!config["proxy-groups"][i].proxies.includes("CustomProxy")) {
                    config["proxy-groups"][i].proxies.push("CustomProxy");
                    console.log("Updated 'Proxy' group with new proxy");
                }
            }
        }
    }

    // 4. Modify rules (prepend custom rules)
    if (Array.isArray(config.rules)) {
        config.rules.unshift("DOMAIN,custom.example.com,CustomProxy");
        console.log("Added custom rule to the beginning");
    }

    // 5. Update DNS settings
    if (config.dns) {
        config.dns["enable"] = true;
        config.dns["ipv6"] = true;

        // Add custom nameserver
        if (Array.isArray(config.dns.nameserver)) {
            if (!config.dns.nameserver.includes("1.1.1.1")) {
                config.dns.nameserver.push("1.1.1.1");
                console.log("Added Cloudflare DNS");
            }
        }
    }

    // 6. Port customization (example with conditional)
    if (config.port > 7890) {
        config.port = 7890;
        console.log("Normalized port to 7890");
    }

    console.log("Configuration transformation completed successfully");

    return config;
}
