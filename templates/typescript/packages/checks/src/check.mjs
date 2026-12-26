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
  ["F4.1", "Workspace dependencies obey the role matrix"],
  ["F4.2", "External domain/api/kit deps are allow-listed in `foundations/domain-deps.txt`"],
  ["F4.4", "Testing packages stay in `devDependencies`"],
  ["F4.6", "Driven adapters declare `arch.port` (and `arch.calls` when calling another app)"],
  ["F4.7", "Synchronous cross-context calls stay inside one entry quantum"],
  ["F5.3", "Ambient host authority is granted in `foundations/ambient.toml`"],
  ["F7.6", "ADRs under `docs/adr/` include a `## Trade-offs` table"],
  ["F7.7", "Spec IDs (`REQ-*`, `INV-*`, `P<N>`) in `spec/README.md` are unique and covered by tests"],
  ["F7.8", "Declared `foundations/claims.toml` entries obey the claim-strength lattice"],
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

  const srcFiles = walkFiles(srcDir, (_, n) => /\.[cm]?[jt]sx?$/.test(n))
  for (const srcFile of srcFiles) {
    const lines = fs.readFileSync(srcFile, "utf8").split(/\r?\n/)
    const relSrc = path.relative(ROOT, srcFile)

    lines.forEach((line, idx) => {
      const loc = `${relSrc}:${idx + 1}`
      const trimmed = line.trim()
      if (trimmed.startsWith("//") || trimmed.startsWith("*")) {
        if ((role === "domain" || role === "api" || role === "kit")) {
          if (/@ts-ignore|@ts-expect-error|eslint-disable/.test(line)) {
            fail("F3.1", loc, "Remove type/lint suppression from domain/api src/.")
          } else if (/biome-ignore/.test(line) && !/noDeprecated:\s*F11\.1:\s*until\s+\d{4}-\d{2}-\d{2}/.test(line)) {
            fail("F3.1", loc, "Remove biome-ignore from domain/api src/ (only F11.1 dated noDeprecated is permitted).")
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

// 4. Check F7.6: ADRs must contain a `## Trade-offs` table
const adrDir = path.join(ROOT, "docs", "adr")
for (const adrFile of walkFiles(adrDir, (_, n) => /^D\d+-.*\.md$/.test(n))) {
  const text = fs.readFileSync(adrFile, "utf8")
  if (!/^##\s+Trade-offs\b/m.test(text) || !/\|\s*Characteristic\s*\|\s*Effect\s*\|\s*Why\s*\|/i.test(text)) {
    fail("F7.6", adrFile, "Add a `## Trade-offs` table with columns `Characteristic | Effect | Why` referencing spec AC<N> IDs.")
  }
}

// 5. Check F7.7: Spec IDs in spec/README.md are unique and covered by test `covers:` annotations
const stripFencedBlocks = (md) => {
  const out = []
  let inFence = false
  for (const line of md.split(/\r?\n/)) {
    const trimmed = line.trimStart()
    if (trimmed.startsWith("```") || trimmed.startsWith("~~~")) {
      inFence = !inFence
      continue
    }
    if (!inFence) out.push(line)
  }
  return out
}

const isValidSpecId = (token) => {
  if (token.length < 2) return false
  const first = token.charCodeAt(0)
  if (first < 65 || first > 90) return false
  if (first === 80 || first === 83 || first === 68) {
    let allDigits = true
    for (let i = 1; i < token.length; i += 1) {
      const c = token.charCodeAt(i)
      if (c < 48 || c > 57) {
        allDigits = false
        break
      }
    }
    if (allDigits) return true
  }
  const parts = token.split("-")
  if (parts.length < 2 || parts[0].length < 2) return false
  for (let i = 0; i < parts[0].length; i += 1) {
    const c = parts[0].charCodeAt(i)
    if (c < 65 || c > 90) return false
  }
  for (let p = 1; p < parts.length; p += 1) {
    if (parts[p].length === 0) return false
    for (let i = 0; i < parts[p].length; i += 1) {
      const c = parts[p].charCodeAt(i)
      if (!((c >= 65 && c <= 90) || (c >= 48 && c <= 57))) return false
    }
  }
  return true
}

const extractSpecDecl = (line) => {
  const trimmed = line.trimStart()
  let rest = null
  if (trimmed.startsWith("- **`")) rest = trimmed.slice(5)
  else if (trimmed.startsWith("- `")) rest = trimmed.slice(3)
  else if (trimmed.startsWith("`")) rest = trimmed.slice(1)
  if (rest === null) return null
  const end = rest.indexOf("`")
  if (end <= 0) return null
  const candidate = rest.slice(0, end)
  if (
    isValidSpecId(candidate) &&
    (candidate.startsWith("REQ-") || candidate.startsWith("INV-") || (candidate.startsWith("P") && candidate.length >= 2))
  ) {
    return candidate
  }
  return null
}

const specPath = path.join(ROOT, "spec", "README.md")
if (fs.existsSync(specPath)) {
  const declared = new Set()
  for (const line of stripFencedBlocks(fs.readFileSync(specPath, "utf8"))) {
    const id = extractSpecDecl(line)
    if (id !== null) {
      if (declared.has(id)) {
        fail("F7.7", specPath, `Remove duplicate spec ID \`${id}\`.`)
      }
      declared.add(id)
    }
  }
  const covered = new Set()
  const testRoots = [path.join(ROOT, "packages"), path.join(ROOT, "tests")]
  for (const rootDir of testRoots) {
    for (const file of walkFiles(rootDir, (_, n) => /\.(test|spec)\.[cm]?[jt]sx?$/.test(n))) {
      const rel = path.relative(ROOT, file).split(path.sep).join("/")
      if (rel.includes("fixtures/")) continue
      for (const line of fs.readFileSync(file, "utf8").split(/\r?\n/)) {
        const idx = line.indexOf("covers:")
        if (idx === -1) continue
        const tail = line.slice(idx + "covers:".length)
        let token = ""
        for (let i = 0; i <= tail.length; i += 1) {
          const ch = tail[i] ?? ""
          const isIdentChar =
            (ch >= "A" && ch <= "Z") || (ch >= "a" && ch <= "z") || (ch >= "0" && ch <= "9") || ch === "-"
          if (isIdentChar) {
            token += ch
          } else {
            if (token.length > 0 && isValidSpecId(token)) covered.add(token)
            token = ""
          }
        }
      }
    }
  }
  for (const id of declared) {
    if (!covered.has(id)) {
      fail("F7.7", specPath, `Add a test referencing \`covers: ${id}\` or retire the requirement.`)
    }
  }
}

// 6. Check F7.8: Claim-strength lattice in foundations/claims.toml
const CLAIM_RANK = {
  benchmark: 1,
  slo: 2,
  statistical: 3,
  bounded_model: 4,
  proof: 5,
  invariant: 6,
}

const parseTomlString = (block, key) => {
  for (const rawLine of block.split(/\r?\n/)) {
    const trimmed = rawLine.trim()
    if (!trimmed.startsWith(key)) continue
    const afterKey = trimmed.slice(key.length).trimStart()
    if (!afterKey.startsWith("=")) continue
    const val = afterKey.slice(1).trim()
    if (val.startsWith('"') && val.endsWith('"') && val.length >= 2) {
      return val.slice(1, -1)
    }
  }
  return null
}

const claimsPath = path.join(ROOT, "foundations", "claims.toml")
if (fs.existsSync(claimsPath)) {
  const blocks = fs.readFileSync(claimsPath, "utf8").split("[[claim]]").slice(1)
  blocks.forEach((block, idx) => {
    const id = parseTomlString(block, "id") ?? `claim#${idx + 1}`
    const claimed = parseTomlString(block, "claimed") ?? ""
    const evidence = parseTomlString(block, "evidence") ?? ""
    const claimedRank = CLAIM_RANK[claimed]
    const evidenceRank = CLAIM_RANK[evidence]
    if (claimedRank === undefined || evidenceRank === undefined) {
      fail(
        "F7.8",
        claimsPath,
        `Entry "${id}" must use valid claim classes (benchmark|slo|statistical|bounded_model|proof|invariant).`,
      )
    } else if (evidenceRank < claimedRank) {
      fail(
        "F7.8",
        claimsPath,
        `Entry "${id}" evidence class "${evidence}" cannot justify stronger claim "${claimed}"; strengthen verification or downgrade claim.`,
      )
    }
  })
}

if (findings.length > 0) {
  for (const f of findings) console.error(f)
  process.exit(1)
}
console.log(`checks ok (${packages.size} workspace packages verified)`)
