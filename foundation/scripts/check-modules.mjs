import { existsSync, readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import path from "node:path";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = JSON.parse(readFileSync(path.join(root, "specs/log.contract.json"), "utf8"));

const expectations = {
  rust: (moduleName) =>
    path.join(root, "packages/sdkwork-log-rust/src", `${moduleName}.rs`),
  typescript: (moduleName) =>
    path.join(root, "packages/sdkwork-log-typescript/src", `${moduleName}.ts`),
  python: (moduleName) =>
    path.join(root, "packages/sdkwork-log-python/sdkwork_log", `${moduleName}.py`),
  go: (moduleName) =>
    path.join(root, "packages/sdkwork-log-go", `${moduleName}.go`),
  java: (moduleName) =>
    path.join(
      root,
      "packages/sdkwork-log-java/src/main/java/com/sdkwork/log",
      `${pascal(moduleName)}.java`,
    ),
  csharp: (moduleName) =>
    path.join(root, "packages/sdkwork-log-csharp", `${pascal(moduleName)}.cs`),
  php: (moduleName) =>
    path.join(root, "packages/sdkwork-log-php/src", `${pascal(moduleName)}.php`),
};

function pascal(value) {
  const special = {
    error: "Errors",
    record: "Records",
    context_pack: "ContextPacks",
  };
  return special[value] ?? value
    .split("_")
    .map((part) => part.charAt(0).toUpperCase() + part.slice(1))
    .join("");
}

const missing = [];
for (const language of contract.supportedLanguages) {
  const resolver = expectations[language];
  if (!resolver) {
    missing.push(`${language}: no module resolver registered`);
    continue;
  }
  for (const moduleName of Object.keys(contract.modules)) {
    const filePath = resolver(moduleName);
    if (!existsSync(filePath)) missing.push(`${language}: ${path.relative(root, filePath)}`);
  }
}

if (missing.length) {
  console.error("Module parity check failed:");
  for (const entry of missing) console.error(`- ${entry}`);
  process.exit(1);
}

console.log(
  `Module parity passed: ${Object.keys(contract.modules).length} modules across ${contract.supportedLanguages.length} languages.`,
);
