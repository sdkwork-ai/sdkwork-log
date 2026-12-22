import { readFileSync, existsSync } from "node:fs";
import { fileURLToPath } from "node:url";
import path from "node:path";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = JSON.parse(readFileSync(path.join(root, "specs/log.contract.json"), "utf8"));
const thresholds = JSON.parse(
  readFileSync(path.join(root, "specs/conformance/coverage-thresholds.json"), "utf8"),
);

const testFiles = {
  rust: ["packages/sdkwork-log-rust/tests/conformance.rs"],
  typescript: ["packages/sdkwork-log-typescript/tests/conformance.test.ts"],
  python: ["packages/sdkwork-log-python/tests/test_conformance.py"],
  go: ["packages/sdkwork-log-go/conformance_test.go"],
  java: ["packages/sdkwork-log-java/src/test/java/com/sdkwork/log/ConformanceTest.java"],
  csharp: ["packages/sdkwork-log-csharp/Sdkwork.Log.Tests/ConformanceTests.cs"],
  php: ["packages/sdkwork-log-php/tests/ConformanceTest.php"],
};

const operations = [];
for (const [moduleName, moduleOperations] of Object.entries(contract.modules)) {
  for (const operationName of Object.keys(moduleOperations)) {
    operations.push({ moduleName, operationName });
  }
}

function covered(text, moduleName, operationName) {
  const pairs = [
    `${moduleName}.${operationName}`,
    `["${moduleName}"]["${operationName}"]`,
    `['${moduleName}']['${operationName}']`,
    `fixtures.${moduleName}.${operationName}`,
  ];
  if (pairs.some((pattern) => text.includes(pattern))) return true;
  const moduleMentioned = text.includes(`"${moduleName}"`) || text.includes(`'${moduleName}'`);
  const operationMentioned = text.includes(`"${operationName}"`) || text.includes(`'${operationName}'`);
  return moduleMentioned && operationMentioned && text.includes("fixtures");
}

let failed = false;
console.log("Conformance coverage audit:");
for (const language of contract.supportedLanguages) {
  const paths = testFiles[language] ?? [];
  const presentPaths = paths.filter((entry) => existsSync(path.join(root, entry)));
  if (presentPaths.length !== paths.length) {
    console.log(`- ${language}: FAIL (missing test source)`);
    failed = true;
    continue;
  }
  const text = presentPaths.map((entry) => readFileSync(path.join(root, entry), "utf8")).join("\n");
  const count = operations.filter((op) => covered(text, op.moduleName, op.operationName)).length;
  const percent = Math.round((count / operations.length) * 100);
  const required = thresholds.thresholds[language] ?? 0;
  const ok = percent >= required;
  if (!ok) failed = true;
  console.log(`- ${language}: ${count}/${operations.length} (${percent}%) [required ${required}%] ${ok ? "ok" : "FAIL"}`);
}

if (failed) {
  console.error("\nConformance coverage below required thresholds.");
  process.exit(1);
}
console.log("\nConformance coverage thresholds satisfied.");
