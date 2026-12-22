import { readFileSync, readdirSync, existsSync } from "node:fs";
import { fileURLToPath } from "node:url";
import path from "node:path";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const read = (relativePath) =>
  JSON.parse(readFileSync(path.join(root, relativePath), "utf8"));

const contract = read("specs/log.contract.json");
const fixtures = read("specs/conformance/fixtures.json");
const aliases = read("specs/naming.aliases.json");
const thresholds = read("specs/conformance/coverage-thresholds.json");

const failures = [];
const modules = Object.keys(contract.modules);
const languages = contract.supportedLanguages;

const packageLanguages = readdirSync(path.join(root, "packages"), { withFileTypes: true })
  .filter((entry) => entry.isDirectory() && entry.name.startsWith("sdkwork-log-"))
  .map((entry) => entry.name.slice("sdkwork-log-".length));

const missingPackages = languages.filter((language) => !packageLanguages.includes(language));
const undeclaredPackages = packageLanguages.filter((language) => !languages.includes(language));
if (missingPackages.length) failures.push(`Declared languages without packages: ${missingPackages.join(", ")}`);
if (undeclaredPackages.length) failures.push(`Packages not declared in contract: ${undeclaredPackages.join(", ")}`);

for (const [label, document] of [
  ["fixtures", fixtures],
  ["aliases", aliases],
  ["coverage thresholds", thresholds],
]) {
  if (document.version !== contract.version) {
    failures.push(`${label} version ${document.version} differs from contract ${contract.version}`);
  }
}

const fixtureModules = Object.keys(fixtures).filter((key) => key !== "version");
const unknownModules = fixtureModules.filter((moduleName) => !modules.includes(moduleName));
const uncoveredModules = modules.filter((moduleName) => !fixtureModules.includes(moduleName));
if (unknownModules.length) failures.push(`Unknown fixture modules: ${unknownModules.join(", ")}`);
if (uncoveredModules.length) failures.push(`Modules without fixtures: ${uncoveredModules.join(", ")}`);

for (const [moduleName, operations] of Object.entries(contract.modules)) {
  for (const operationName of Object.keys(operations)) {
    const fixturesForOperation = fixtures[moduleName]?.[operationName];
    if (!Array.isArray(fixturesForOperation) || fixturesForOperation.length === 0) {
      failures.push(`Missing fixture: ${moduleName}.${operationName}`);
    }
    for (const [index, fixture] of (fixturesForOperation ?? []).entries()) {
      if (!fixture || typeof fixture !== "object" || !("args" in fixture) || !("output" in fixture)) {
        failures.push(`Malformed fixture: ${moduleName}.${operationName}[${index}]`);
      }
    }
    for (const language of languages) {
      if (!aliases.operations?.[`${moduleName}.${operationName}`]?.[language]) {
        failures.push(`Missing alias: ${language} ${moduleName}.${operationName}`);
      }
    }
    for (const language of languages) {
      if (!(language in (thresholds.thresholds ?? {}))) {
        failures.push(`Missing coverage threshold: ${language}`);
      }
    }
  }
}

for (const language of languages) {
  const dir = path.join(root, "packages", `sdkwork-log-${language}`);
  if (!existsSync(path.join(dir, "README.md"))) {
    failures.push(`Missing package README: ${language}`);
  }
}

if (failures.length) {
  console.error("Contract verification failed:");
  for (const failure of failures) console.error(`- ${failure}`);
  process.exit(1);
}

const operationCount = Object.values(contract.modules).reduce(
  (total, module) => total + Object.keys(module).length,
  0,
);
console.log(
  `Contract verified: ${modules.length} modules, ${operationCount} operations, ` +
    `${languages.length} languages, ${operationCount * languages.length} alias entries.`,
);
