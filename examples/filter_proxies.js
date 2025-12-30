/**
 * Advanced example: Filter and categorize proxies
 * Demonstrates array filtering, object creation, and conditional logic
 */

function main(config, name) {
    console.log("Starting proxy filtering and categorization");

    // 1. Analyze current proxies
    if (!Array.isArray(config.proxies)) {
        console.warn("No proxies found in configuration");
        return config;
    }

    console.log(`Total proxies: ${config.proxies.length}`);

    // 2. Categorize proxies by type
    const proxysByType = {};

    for (const proxy of config.proxies) {
        const type = proxy.type || "unknown";
        if (!proxysByType[type]) {
            proxysByType[type] = [];
        }
        proxysByType[type].push(proxy.name);
    }

    console.log("Proxy types found:");
    for (const [type, names] of Object.entries(proxysByType)) {
        console.log(`  ${type}: ${names.join(", ")}`);
    }

    // 3. Filter to keep only SS and VMess proxies
    const filteredProxies = config.proxies.filter(proxy =>
        proxy.type === "ss" || proxy.type === "vmess"
    );

    console.log(`Filtered proxies (SS+VMess): ${filteredProxies.length}`);

    // 4. Create new proxy groups based on type
    if (!Array.isArray(config["proxy-groups"])) {
        config["proxy-groups"] = [];
    }

    // Remove old dynamic groups if they exist
    config["proxy-groups"] = config["proxy-groups"].filter(group =>
        !group.name.startsWith("Dynamic_")
    );

    // Add new groups for each type
    for (const [type, names] of Object.entries(proxysByType)) {
        if (names.length > 0) {
            config["proxy-groups"].push({
                name: `Dynamic_${type.toUpperCase()}`,
                type: "select",
                proxies: names,
                icon: `https://img.icons8.com/color/96/000000/connection-sync.png`
            });
            console.log(`Created group: Dynamic_${type.toUpperCase()}`);
        }
    }

    // 5. Add fallback group
    const allProxyNames = config.proxies.map(p => p.name);
    if (allProxyNames.length > 0) {
        config["proxy-groups"].push({
            name: "FALLBACK",
            type: "fallback",
            proxies: allProxyNames,
            url: "http://www.gstatic.com/generate_204",
            interval: 300,
            tolerance: 100
        });
        console.log("Created FALLBACK group");
    }

    // 6. Update rules to use new groups
    if (Array.isArray(config.rules)) {
        // Add a rule to use the fallback group
        config.rules.push("MATCH,FALLBACK");
        console.log("Updated rules to use FALLBACK group");
    }

    console.log("Proxy filtering and categorization completed");

    return config;
}
