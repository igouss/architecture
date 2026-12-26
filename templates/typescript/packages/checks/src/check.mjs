#!/usr/bin/env node
/**
 * Architecture Checker — TypeScript Profile (Run: C)
 * Run with `--list` to print the exact rules enforced by this checker.
 * Messages follow: "<rule> <path>: <one-sentence fix>".
 */
import fs from "node:fs"
import path from "node:path"

const ENFORCED_RULES = [
  ["F1.1", "Pure hostless domain/api/kit (no node:* imports or host globals)"],
  ["F1.2", "No `any` type escapes"],
  ["F1.5", "Workspace packages declare valid `arch.role` and package `tsconfig.json`"],
  ["F2.3", "No `console.*` output in domain/api/core"],
  ["F2.9", "Domain packages stay synchronous (no async/await/Promise)"],
  ["F2.12", "Domain/kit tests live outside `src/` (in `tests/`)"],
  ["F3.1", "No silent lint/type suppressions in domain/api/kit `src/`"],
  ["F3.2", "No `@deprecated` backward-compatibility shims in `src/`"],
  ["F3.3", "Public API surface in `src/index.ts` stays within the minimal export budget"],
  ["F4.1", "Workspace dependencies obey the role matrix"],
  ["F4.2", "External domain/api/kit deps are allow-listed in `foundations/domain-deps.txt`"],
  ["F4.4", "Testing packages stay in `devDependencies`"],
  ["F4.6", "Driven adapters declare `arch.port` (and `arch.calls` when calling another app)"],
  ["F4.7", "Synchronous cross-context calls stay inside one entry quantum"],
  ["F5.3", "Ambient host authority is granted in `foundations/ambient.toml`"],
  ["F7.6", "ADRs under `docs/adr/` are current (`Accepted`|`Proposed`) with `## Revisit When` and `## Trade-offs`"],
  ["F7.7", "Relative Markdown links resolve to existing files on disk"],
]

if (process.argv.includes("--list")) {
  for (const [id, desc] of ENFORCED_RULES) {
    console.log(`${id}\t${desc}`)
  }
  process.exit(0)
}

const ROOT = path.resolve(process.argv[2] ?? process.cwd())
const findings = []

const fail = (rule, file, fix) => {
  const rel = typeof file === "string" && file.startsWith(ROOT) ? path.relative(ROOT, file) : file
  findings.push(`${rule} ${rel || "."}: ${fix}`)
}

const VALID_ROLES = new Set([
  "kit",
  "kit-ports",
  "kit-testing",
  "test",
  "api",
  "domain",
  "ports",
  "app",
  "adapter-driven",
  "adapter-driving",
  "entry",
  "shell",
  "checks",
])

const AMBIENT_SCOPED = new Set([
  "kit",
  "kit-ports",
  "api",
  "domain",
  "ports",
  "app",
  "adapter-driven",
  "adapter-driving",
])

const ALLOWED_WORKSPACE_DEPS = {
  kit: new Set([]),
  "kit-ports": new Set(["kit"]),
  api: new Set(["kit"]),
  domain: new Set(["kit", "api"]),
  ports: new Set(["kit", "kit-ports", "api", "domain"]),
  app: new Set(["kit", "kit-ports", "api", "domain", "ports"]),
  "adapter-driven": new Set(["kit", "kit-ports", "api", "domain", "ports", "app"]),
  "adapter-driving": new Set(["kit", "api", "app"]),
  entry: new Set(["kit", "kit-ports", "api", "domain", "ports", "app", "adapter-driven", "adapter-driving"]),
  shell: new Set(["kit", "api"]),
  "kit-testing": new Set(["kit"]),
  test: new Set(["kit", "kit-ports", "kit-testing", "api", "domain", "ports", "app", "adapter-driven", "adapter-driving", "entry", "test"]),
  checks: new Set([]),
}

function walkFiles(dir, predicate, out = []) {
  if (!fs.existsSync(dir)) return out
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    if (entry.name === "node_modules" || entry.name === "dist" || entry.name === "repos" || entry.name === ".git") {
      continue
    }
    const full = path.join(dir, entry.name)
    if (entry.isDirectory()) walkFiles(full, predicate, out)
    else if (predicate(full, entry.name)) out.push(full)
  }
  return out
}

function parseTomlStringArray(block, key) {
  const re = new RegExp(`^${key}\\s*=\\s*\\[([^\\]]*)\\]`, "m")
  const m = block.match(re)
  if (!m) return []
  return [...m[1].matchAll(/"([^"]+)"/g)].map((x) => x[1])
}

function loadAmbient(root) {
  const p = path.join(root, "foundations", "ambient.toml")
  if (!fs.existsSync(p)) return []
  return fs
    .readFileSync(p, "utf8")
    .split("[[authority]]")
    .slice(1)
    .map((block) => ({
      name: (block.match(/^name\s*=\s*"([^"]+)"/m) ?? [])[1] ?? "unknown",
      globals: parseTomlStringArray(block, "globals"),
      imports: parseTomlStringArray(block, "imports"),
      granted: new Set(parseTomlStringArray(block, "granted")),
    }))
}

const authorities = loadAmbient(ROOT)

// 1. Discover workspace packages under packages/ (excluding tests/fixtures)
const pkgFiles = walkFiles(path.join(ROOT, "packages"), (_, name) => name === "package.json")

const packages = new Map()
for (const file of pkgFiles) {
  const pkg = JSON.parse(fs.readFileSync(file, "utf8"))
  const arch = pkg.arch
  if (!arch || typeof arch.role !== "string" || !VALID_ROLES.has(arch.role)) {
    fail("F1.5", file, 'Declare a valid `"arch": { "role": "<role>" }` in package.json.')
    continue
  }
  const tsconfigPath = path.join(path.dirname(file), "tsconfig.json")
  if (!fs.existsSync(tsconfigPath)) {
    fail("F1.5", file, "Add a package-level tsconfig.json extending tsconfig.base.json.")
  }
  packages.set(pkg.name, { file, dir: path.dirname(file), pkg, arch })
}

// 2. Load F4.2 domain-deps allow-list
const domainDepsPath = path.join(ROOT, "foundations", "domain-deps.txt")
const domainDepsAllow = new Set(
  fs.existsSync(domainDepsPath)
    ? fs
        .readFileSync(domainDepsPath, "utf8")
        .split(/\r?\n/)
        .map((l) => l.trim())
        .filter((l) => l && !l.startsWith("#"))
    : []
)

// 3. Check package & source rules
for (const [, unit] of packages) {
  const { file, dir, pkg, arch } = unit
  const role = arch.role
  const prodDeps = { ...(pkg.dependencies ?? {}), ...(pkg.peerDependencies ?? {}) }
  const allDeps = { ...prodDeps, ...(pkg.devDependencies ?? {}) }

  if (role === "adapter-driven") {
    if (typeof arch.port !== "string" || !arch.port.includes("::")) {
      fail("F4.6", file, 'Add `"port": "<ctx>::<Port>"` (or `"kit::<Port>"`) to `"arch"` in package.json.')
    }
  }

  for (const depName of Object.keys(prodDeps)) {
    const depUnit = packages.get(depName)
    if (depUnit) {
      const depRole = depUnit.arch.role
      if ((depRole === "kit-testing" || depRole === "test") && role !== "test") {
        fail("F4.4", file, `Move testing dependency "${depName}" from dependencies to devDependencies.`)
      }
      if (!ALLOWED_WORKSPACE_DEPS[role].has(depRole)) {
        fail("F4.1", file, `Remove forbidden workspace dependency "${depName}" (role "${depRole}") from "${role}".`)
      }
      if ((role === "ports" || role === "domain") && depRole === "domain" && depUnit.arch.context !== arch.context) {
        fail("F4.1", file, `Do not depend on another context's domain "${depName}"; depend on its api instead.`)
      }
      if (role === "adapter-driven" && depRole === "app" && depUnit.arch.context !== arch.calls) {
        fail("F4.6", file, `Declare \`"calls": "${depUnit.arch.context}"\` in "arch" to call another context's app.`)
      }
    } else if (role === "domain" || role === "api" || role === "kit") {
      if (!domainDepsAllow.has(depName)) {
        fail("F4.2", file, `Remove external dependency "${depName}" from ${role} or add it to foundations/domain-deps.txt via ADR.`)
      }
    }
  }

  if (role === "entry") {
    const entryContexts = new Set(Array.isArray(arch.contexts) ? arch.contexts : [])
    for (const depName of Object.keys(allDeps)) {
      const depUnit = packages.get(depName)
      if (depUnit?.arch.role === "adapter-driven" && typeof depUnit.arch.calls === "string") {
        const portCtx = String(depUnit.arch.port ?? "").split("::")[0]
        if (!entryContexts.has(portCtx) || !entryContexts.has(depUnit.arch.calls)) {
          fail("F4.7", file, `List both "${portCtx}" and "${depUnit.arch.calls}" in entry "arch.contexts" for synchronous call adapter "${depName}".`)
        }
      }
    }
  }

  const srcDir = path.join(dir, "src")
  if (role === "domain" || role === "kit") {
    for (const testFile of walkFiles(srcDir, (_, n) => /\.(test|spec)\.[cm]?[jt]sx?$/.test(n))) {
      fail("F2.12", testFile, "Move domain tests out of src/ into the package's tests/ directory.")
    }
  }

  if (["domain", "api", "kit", "app"].includes(role)) {
    const indexFile = path.join(srcDir, "index.ts")
    if (fs.existsSync(indexFile)) {
      const limit = typeof arch.maxExports === "number" ? arch.maxExports : 12
      let count = 0
      for (const rawLine of fs.readFileSync(indexFile, "utf8").split(/\r?\n/)) {
        const t = rawLine.trimStart()
        if (!t.startsWith("export ")) continue
        const brace = t.match(/^export\s+(?:type\s+)?\{([^}]*)\}/)
        if (brace) {
          count += brace[1].split(",").map((s) => s.trim()).filter(Boolean).length
        } else {
          count += 1
        }
      }
      if (count > limit) {
        fail("F3.3", indexFile, `Public API exceeds limit (${count} > ${limit}); keep internals unexported and expose only a minimal public boundary.`)
      }
    }
  }

  const srcFiles = walkFiles(srcDir, (_, n) => /\.[cm]?[jt]sx?$/.test(n))
  for (const srcFile of srcFiles) {
    const lines = fs.readFileSync(srcFile, "utf8").split(/\r?\n/)
    const relSrc = path.relative(ROOT, srcFile)

    lines.forEach((line, idx) => {
      const loc = `${relSrc}:${idx + 1}`
      const trimmed = line.trim()
      if (role !== "checks" && /@deprecated\b/.test(line)) {
        fail("F3.2", loc, "Refactor all callers and delete obsolete symbols instead of marking them `@deprecated`.")
      }
      if (trimmed.startsWith("//") || trimmed.startsWith("*") || trimmed.startsWith("/*")) {
        if (role === "domain" || role === "api" || role === "kit") {
          if (/@ts-ignore|@ts-expect-error|eslint-disable|biome-ignore/.test(line)) {
            fail("F3.1", loc, "Remove type/lint suppression from domain/api/kit src/.")
          }
        }
        return
      }

      // F1.1: pure hostless domain/api/kit
      if (role === "domain" || role === "api" || role === "kit") {
        if (/from\s+["']node:/.test(line)) {
          fail("F1.1", loc, "Remove Node built-in import from hostless domain/api/kit package.")
        }
        if (/\b(process\.|fetch\(|window\.|document\.|setTimeout\(|setInterval\()/.test(line)) {
          fail("F1.1", loc, "Remove host global access from pure domain/api/kit package.")
        }
      }

      // F1.2: no `any` escape hatches
      if (role !== "checks" && /:\s*any\b|\bas\s+any\b/.test(line)) {
        fail("F1.2", loc, "Replace `any` with a concrete type or Schema.")
      }

      // F2.3: no console output in domain/api/core
      if (["domain", "api", "kit", "kit-ports", "ports", "app"].includes(role) && /\bconsole\./.test(line)) {
        fail("F2.3", loc, "Remove console output from domain/api/core; emit telemetry in adapters/runtime.")
      }

      // F2.9: domain is synchronous
      if (role === "domain" && /\b(async\s+function|async\s*\(|await\b|Promise<)/.test(line)) {
        fail("F2.9", loc, "Keep domain synchronous; move async effects to ports/app.")
      }

      // F5.3: ambient authority checks
      if (AMBIENT_SCOPED.has(role)) {
        for (const auth of authorities) {
          if (auth.granted.has(pkg.name)) continue
          for (const imp of auth.imports) {
            if (line.includes(`"${imp}"`) || line.includes(`'${imp}'`)) {
              fail("F5.3", loc, `Ambient authority "${auth.name}" (${imp}) is not granted to "${pkg.name}" in foundations/ambient.toml.`)
            }
          }
          for (const glob of auth.globals) {
            if (line.includes(glob)) {
              fail("F5.3", loc, `Ambient authority "${auth.name}" (${glob}) is not granted to "${pkg.name}" in foundations/ambient.toml.`)
            }
          }
        }
      }
    })
  }
}

// 4. Check F7.6: current-only ADRs (`Accepted` | `Proposed`) with `## Revisit When` and `## Trade-offs`
const adrDir = path.join(ROOT, "docs", "adr")
for (const adrFile of walkFiles(adrDir, (_, n) => /^D\d+-.*\.md$/.test(n))) {
  const text = fs.readFileSync(adrFile, "utf8")
  if (!/^-\s+\*\*Status:\*\*\s*(Accepted|Proposed)\b/m.test(text)) {
    fail("F7.6", adrFile, "Set `- **Status:** Accepted` or `Proposed` (delete obsolete ADRs instead of Superseded/Deprecated; git holds history).")
  }
  if (!/^##\s+Revisit When\b/m.test(text)) {
    fail("F7.6", adrFile, "Add a `## Revisit When` section naming falsification triggers.")
  }
  if (!/^##\s+Trade-offs\b/m.test(text) || !/^\|\s*:?-{3,}:?\s*\|/m.test(text)) {
    fail("F7.6", adrFile, "Add a `## Trade-offs` section with a Markdown comparison table.")
  }
}

// 5. Check F7.7: relative Markdown links resolve to existing files on disk
const rootMd = fs.existsSync(ROOT)
  ? fs.readdirSync(ROOT, { withFileTypes: true }).filter((e) => e.isFile() && e.name.endsWith(".md")).map((e) => path.join(ROOT, e.name))
  : []
const mdFiles = [
  ...rootMd,
  ...walkFiles(path.join(ROOT, "docs"), (_, n) => n.endsWith(".md")),
  ...walkFiles(path.join(ROOT, "spec"), (_, n) => n.endsWith(".md")),
]
const MD_LINK_RE = /!?\[[^\]]*\]\(([^)\s]+)(?:\s+"[^"]*")?\)/g
for (const mdFile of mdFiles) {
  const lines = fs.readFileSync(mdFile, "utf8").split(/\r?\n/)
  let inFence = false
  lines.forEach((line, idx) => {
    if (line.trimStart().startsWith("```")) {
      inFence = !inFence
      return
    }
    if (inFence) return
    const stripped = line.replace(/`[^`]*`/g, "")
    for (const m of stripped.matchAll(MD_LINK_RE)) {
      const target = m[1]
      if (/^(#|https?:\/\/|mailto:|file:\/\/)/.test(target)) continue
      const pathPart = target.split("#")[0]
      if (!pathPart) continue
      if (!fs.existsSync(path.resolve(path.dirname(mdFile), pathPart))) {
        fail("F7.7", `${path.relative(ROOT, mdFile)}:${idx + 1}`, `Update or remove broken relative link "${target}" so docs never point at deleted files.`)
      }
    }
  })
}

if (findings.length > 0) {
  for (const f of findings) console.error(f)
  process.exit(1)
}
console.log(`checks ok (${packages.size} workspace packages verified)`)
