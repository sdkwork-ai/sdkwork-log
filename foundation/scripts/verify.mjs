import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import path from "node:path";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
// GitHub Actions sets CI=true. Local runs may skip an unavailable toolchain,
// but release CI must fail when a declared language cannot run.
const requireAll = process.argv.includes("--require-all") || process.env.CI === "true";

function run(label, command, args, cwd = root, env = {}, optional = false, probeArgs = ["--version"]) {
  if (optional) {
    const probe = spawnSync(command, probeArgs, { cwd, shell: true, stdio: "ignore", env: { ...process.env, ...env } });
    if (probe.status !== 0) {
      if (requireAll) {
        console.error(`\n==> ${label}\nFAIL: required toolchain '${command}' was not found.`);
        process.exit(1);
      }
      console.log(`\n==> ${label}\nSkipped: '${command}' is not available on PATH.`);
      return;
    }
  }
  console.log(`\n==> ${label}`);
  const result = spawnSync(command, args, {
    cwd,
    stdio: "inherit",
    shell: true,
    env: { ...process.env, ...env },
  });
  if (result.status !== 0) {
    process.exit(result.status ?? 1);
  }
}

for (const script of ["verify-contract.mjs", "check-modules.mjs", "audit-conformance-coverage.mjs"]) {
  run(`contract gate: ${script}`, process.execPath, [path.join("scripts", script)]);
}

// Rust
{
  const probe = spawnSync("cargo", ["--version"], { cwd: root, shell: true, stdio: "ignore" });
  if (probe.status === 0) {
    run("Rust", "cargo", ["test", "--workspace"], root);
  } else if (requireAll) {
    console.error("\n==> Rust\nFAIL: cargo is required but not available.");
    process.exit(1);
  } else {
    console.log("\n==> Rust\nSkipped: cargo is not available on PATH.");
  }
}

// TypeScript
{
  const probe = spawnSync("pnpm", ["--version"], { cwd: root, shell: true, stdio: "ignore" });
  if (probe.status === 0) {
    run("TypeScript", "pnpm", ["--dir", "packages/sdkwork-log-typescript", "test"], root);
  } else if (requireAll) {
    console.error("\n==> TypeScript\nFAIL: pnpm is required but not available.");
    process.exit(1);
  } else {
    console.log("\n==> TypeScript\nSkipped: pnpm is not available on PATH.");
  }
}

// Python
{
  const probe = spawnSync("python3", ["--version"], { cwd: root, shell: true, stdio: "ignore" });
  const python = probe.status === 0 ? "python3" : "python";
  const fallback = spawnSync(python, ["--version"], { cwd: root, shell: true, stdio: "ignore" });
  if (fallback.status === 0) {
    run(
      "Python",
      python,
      ["-m", "unittest", "discover", "-s", "tests", "-v"],
      path.join(root, "packages/sdkwork-log-python"),
    );
  } else if (requireAll) {
    console.error("\n==> Python\nFAIL: python3/python is required but not available.");
    process.exit(1);
  } else {
    console.log("\n==> Python\nSkipped: python3/python is not available on PATH.");
  }
}

// Go
run("Go", "go", ["test", "./..."], path.join(root, "packages/sdkwork-log-go"), {}, true, ["version"]);

// Java
run("Java", "mvn", ["-q", "test"], path.join(root, "packages/sdkwork-log-java"), {}, true);

// C#
run(
  "C#",
  "dotnet",
  ["test", "Sdkwork.Log.Tests/Sdkwork.Log.Tests.csproj"],
  path.join(root, "packages/sdkwork-log-csharp"),
  {},
  true,
);

// PHP
{
  const probe = spawnSync("php", ["--version"], { cwd: root, shell: true, stdio: "ignore" });
  if (probe.status === 0) {
    run("PHP", "php", ["tests/ConformanceTest.php"], path.join(root, "packages/sdkwork-log-php"));
  } else if (requireAll) {
    console.error("\n==> PHP\nFAIL: php is required but not available.");
    process.exit(1);
  } else {
    console.log("\n==> PHP\nSkipped: php is not available on PATH.");
  }
}

console.log("\nAll sdkwork-log verification checks passed.");
