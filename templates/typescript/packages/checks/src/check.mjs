#!/usr/bin/env node
/**
 * Architecture Foundations Checker — TypeScript Profile (Run: C)
 * Enforces F1.5, F2.12, F3.1, F4.1, F4.2, F4.4, F4.6, F4.7, F7.6, F9.2, F9.3.
 * Messages follow Foundations: "<rule> <path>: <one-sentence fix>".
 */
import fs from "node:fs"
import path from "node:path"

const ROOT = process.cwd()
const findings = []

const fail = (rule, file, fix) => {
  findings.push(`${rule} ${path.relative(ROOT, file) || "."}: ${fix}`)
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

// 1. Discover workspace packages under packages/ and tests/
const pkgFiles = [
  ...walkFiles(path.join(ROOT, "packages"), (_, name) => name === "package.json"),
  ...walkFiles(path.join(ROOT, "tests"), (_, name) => name === "package.json"),
]

const packages = new Map()
for (const file of pkgFiles) {
  const pkg = JSON.parse(fs.readFileSync(file, "utf8"))
  const arch = pkg.arch
  if (!arch || typeof arch.role !== "string" || !VALID_ROLES.has(arch.role)) {
    fail("F1.5", file, 'Declare a valid `"arch": { "role": "<role>" }` in package.json.')
    continue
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

// 3. Check F4.1, F4.2, F4.4, F4.6, F4.7, F2.12, F3.1
for (const [, unit] of packages) {
  const { file, dir, pkg, arch } = unit
  const role = arch.role
  const prodDeps = { ...(pkg.dependencies ?? {}), ...(pkg.peerDependencies ?? {}) }
  const allDeps = { ...prodDeps, ...(pkg.devDependencies ?? {}) }

  // F4.6: driven adapters declare port
  if (role === "adapter-driven") {
    if (typeof arch.port !== "string" || !arch.port.includes("::")) {
      fail("F4.6", file, 'Add `"port": "<ctx>::<Port>"` (or `"kit::<Port>"`) to `"arch"` in package.json.')
    }
  }

  for (const depName of Object.keys(prodDeps)) {
    const depUnit = packages.get(depName)
    if (depUnit) {
      const depRole = depUnit.arch.role
      // F4.4: testing packages devDependencies only
      if ((depRole === "kit-testing" || depRole === "test") && role !== "test") {
        fail("F4.4", file, `Move testing dependency "${depName}" from dependencies to devDependencies.`)
      }
      // F4.1: role dependency matrix
      if (!ALLOWED_WORKSPACE_DEPS[role].has(depRole)) {
        fail("F4.1", file, `Remove forbidden workspace dependency "${depName}" (role "${depRole}") from "${role}".`)
      }
      // F4.1: context boundaries for ports/domain/adapter-driven
      if ((role === "ports" || role === "domain") && depRole === "domain" && depUnit.arch.context !== arch.context) {
        fail("F4.1", file, `Do not depend on another context's domain "${depName}"; depend on its api instead.`)
      }
      if (role === "adapter-driven" && depRole === "app" && depUnit.arch.context !== arch.calls) {
        fail("F4.6", file, `Declare \`"calls": "${depUnit.arch.context}"\` in "arch" to call another context's app.`)
      }
    } else if (role === "domain" || role === "api" || role === "kit") {
      // F4.2: domain/api external dependency allow-list
      if (!domainDepsAllow.has(depName)) {
        fail("F4.2", file, `Remove external dependency "${depName}" from ${role} or add it to foundations/domain-deps.txt via ADR.`)
      }
    }
  }

  // F4.7: entry units depending on a `calls` adapter must list both contexts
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

  // F2.12: no test files inside domain/src/
  const srcDir = path.join(dir, "src")
  if (role === "domain") {
    for (const testFile of walkFiles(srcDir, (_, n) => /\.(test|spec)\.[cm]?[jt]sx?$/.test(n))) {
      fail("F2.12", testFile, "Move domain tests out of src/ into the domain package's tests/ directory.")
    }
  }

  // F3.1: no lint/type suppressions in domain/api/kit src/
  if (role === "domain" || role === "api" || role === "kit") {
    for (const srcFile of walkFiles(srcDir, (_, n) => /\.[cm]?[jt]sx?$/.test(n))) {
      const lines = fs.readFileSync(srcFile, "utf8").split(/\r?\n/)
      lines.forEach((line, idx) => {
        if (/@ts-ignore|@ts-expect-error|eslint-disable/.test(line)) {
          fail("F3.1", `${srcFile}:${idx + 1}`, "Remove type/lint suppression from domain/api src/.")
        } else if (/biome-ignore/.test(line) && !/noDeprecated:\s*F11\.1:\s*until\s+\d{4}-\d{2}-\d{2}/.test(line)) {
          fail("F3.1", `${srcFile}:${idx + 1}`, "Remove biome-ignore from domain/api src/ (only F11.1 dated noDeprecated is permitted).")
        }
      })
    }
  }
}

// 4. Check F7.6: ADRs must contain a `## Trade-offs` table
const adrDir = path.join(ROOT, "docs", "adr")
for (const adrFile of walkFiles(adrDir, (_, n) => /^D\d+-.*\.md$/.test(n))) {
  const text = fs.readFileSync(adrFile, "utf8")
  if (!/^##\s+Trade-offs\b/m.test(text) || !/\|\s*Characteristic\s*\|\s*Effect\s*\|\s*Why\s*\|/i.test(text)) {
    fail("F7.6", adrFile, "Add a `## Trade-offs` table with columns `Characteristic | Effect | Why` referencing spec AC<N> IDs.")
  }
}

// 5. Check F9.2 & F9.3: EARS requirements and vague words in spec/
const VAGUE_RE = /\b(appropriate|adequate|fast|efficient|user-friendly|robust|as needed|etc\.|and\/or|should|may|support)\b/i
const specDir = path.join(ROOT, "spec")
for (const specFile of walkFiles(specDir, (_, n) => n.endsWith(".md"))) {
  const lines = fs.readFileSync(specFile, "utf8").split(/\r?\n/)
  lines.forEach((line, idx) => {
    const reqMatch = line.match(/^([A-Z][A-Z0-9]+-\d{3})\s+(.+)$/)
    if (!reqMatch) return
    const prose = reqMatch[2]
    if (!/^(The|When|While|If|Where)\b/.test(prose)) {
      fail("F9.2", `${specFile}:${idx + 1}`, "Start requirement prose with an EARS keyword (The, When, While, If, Where).")
    }
    const shallCount = (prose.match(/\bshall\b/g) ?? []).length
    if (shallCount !== 1) {
      fail("F9.2", `${specFile}:${idx + 1}`, `Requirement must contain exactly one \`shall\` (found ${shallCount}).`)
    }
    const stripped = prose.replace(/`[^`]*`/g, "")
    const vague = stripped.match(VAGUE_RE)
    if (vague) {
      fail("F9.3", `${specFile}:${idx + 1}`, `Replace vague word "${vague[0]}" with a measurable, concrete outcome.`)
    }
  })
}

if (findings.length > 0) {
  for (const f of findings) console.error(f)
  process.exit(1)
}
console.log(`checks ok (${packages.size} workspace packages verified)`)
