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
  ["F7.7", "Projected `requirements.toon` (`format: 3`, `igouss/hashid`) IDs are covered by tests with zero dangling citations"],
  ["F7.8", "Test `evidence:` classes obey the claim-strength lattice against `requirements.toon` declared `claim`"],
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

// 5 & 6. Check F7.7 (req projection traceability) and F7.8 (claim-strength lattice)
const MAX_U32 = 4_294_967_295
const isAsciiLower = (c) => c >= 97 && c <= 122
const isAsciiDigit = (c) => c >= 48 && c <= 57
const isPrefixChar = (c) =>
  isAsciiLower(c) || isAsciiDigit(c) || c === 95 || c === 45 || c === 46 || c === 58 || c === 35

const isValidHashId = (raw) => {
  const dashIdx = raw.lastIndexOf("-")
  if (dashIdx <= 0) return false
  const prefix = raw.slice(0, dashIdx)
  if (prefix.length > 64) return false
  for (let i = 0; i < prefix.length; i += 1) {
    if (!isPrefixChar(prefix.charCodeAt(i))) return false
  }
  const rest = raw.slice(dashIdx + 1)
  const dotIdx = rest.indexOf(".")
  const hash = dotIdx === -1 ? rest : rest.slice(0, dotIdx)
  if (hash.length === 0 || hash.length > 40) return false
  for (let i = 0; i < hash.length; i += 1) {
    const c = hash.charCodeAt(i)
    if (!isAsciiLower(c) && !isAsciiDigit(c)) return false
  }
  if (dotIdx !== -1) {
    for (const seg of rest.slice(dotIdx + 1).split(".")) {
      if (seg.length === 0 || seg.length > 10) return false
      for (let i = 0; i < seg.length; i += 1) {
        if (!isAsciiDigit(seg.charCodeAt(i))) return false
      }
      const n = Number(seg)
      if (!Number.isInteger(n) || n > MAX_U32) return false
    }
  }
  return true
}

const CLAIM_RANK = {
  benchmark: 1,
  slo: 2,
  statistical: 3,
  bounded_model: 4,
  proof: 5,
  invariant: 6,
}

const VALID_KINDS = new Set(["requirement", "invariant", "property", "decision"])
const VALID_VERIFICATIONS = new Set(["test", "exempt"])

const parseTableHeader = (line, name, fields) => {
  if (!line || !line.startsWith(`${name}[`)) return null
  const splitIdx = line.indexOf("]{")
  if (splitIdx === -1) return null
  if (line.slice(splitIdx) !== `]{${fields}}:`) return null
  const countStr = line.slice(name.length + 1, splitIdx)
  if (countStr.length === 0) return null
  const count = Number(countStr)
  return Number.isInteger(count) && count >= 0 ? count : null
}

const toonRel = ["requirements.toon", path.join("spec", "requirements.toon")].find((rel) =>
  fs.existsSync(path.join(ROOT, rel)),
)

if (toonRel !== undefined) {
  const toonPath = path.join(ROOT, toonRel)
  const lines = fs.readFileSync(toonPath, "utf8").split(/\r?\n/)
  let cursor = 0
  const nextLine = () => {
    const line = lines[cursor]
    cursor += 1
    return line
  }

  let parseOk = true
  if (nextLine() !== "format: 3") {
    fail("F7.7", toonPath, "Expected `format: 3` emitted by `igouss/req`.")
    parseOk = false
  }

  const allIds = new Set()
  const requiredReqs = new Set()
  const reqsWithCriteria = new Set()
  const requiredCriteria = new Set()
  const claimsById = new Map()
  const parentByCriterion = new Map()

  if (parseOk) {
    const reqCount = parseTableHeader(nextLine(), "requirements", "id,kind,verification,claim,digest")
    if (reqCount === null) {
      fail("F7.7", toonPath, "Malformed `requirements` header in requirements.toon.")
      parseOk = false
    } else {
      for (let i = 0; i < reqCount; i += 1) {
        const line = nextLine()
        if (!line || !line.startsWith("  ")) {
          fail("F7.7", toonPath, `\`requirements\` row count mismatch (expected ${reqCount}).`)
          parseOk = false
          break
        }
        const cols = line.slice(2).split(",")
        if (cols.length !== 5) {
          fail("F7.7", toonPath, `Malformed requirement row "${line.slice(2)}".`)
          continue
        }
        const [id, kind, ver, claim] = cols
        if (!isValidHashId(id)) {
          fail("F7.7", toonPath, `Requirement ID "${id}" violates igouss/hashid grammar.`)
          continue
        }
        if (!VALID_KINDS.has(kind)) fail("F7.7", toonPath, `Invalid kind "${kind}" on "${id}".`)
        if (!VALID_VERIFICATIONS.has(ver)) fail("F7.7", toonPath, `Invalid verification "${ver}" on "${id}".`)
        if (claim !== "none" && CLAIM_RANK[claim] === undefined) {
          fail("F7.8", toonPath, `Invalid claim class "${claim}" on "${id}".`)
        } else if (claim !== "none") {
          claimsById.set(id, claim)
        }
        allIds.add(id)
        if (ver === "test") requiredReqs.add(id)
      }
    }
  }

  if (parseOk) {
    const critCount = parseTableHeader(nextLine(), "criteria", "id,requirement,digest")
    if (critCount === null) {
      fail("F7.7", toonPath, "Malformed `criteria` header in requirements.toon.")
      parseOk = false
    } else {
      for (let i = 0; i < critCount; i += 1) {
        const line = nextLine()
        if (!line || !line.startsWith("  ")) {
          fail("F7.7", toonPath, `\`criteria\` row count mismatch (expected ${critCount}).`)
          parseOk = false
          break
        }
        const cols = line.slice(2).split(",")
        if (cols.length !== 3 || !isValidHashId(cols[0]) || !isValidHashId(cols[1])) {
          fail("F7.7", toonPath, `Malformed criterion row "${line.slice(2)}".`)
          continue
        }
        allIds.add(cols[0])
        reqsWithCriteria.add(cols[1])
        requiredCriteria.add(cols[0])
        parentByCriterion.set(cols[0], cols[1])
      }
    }
  }

  if (parseOk) {
    const exCount = parseTableHeader(nextLine(), "criteria_exempt", "id,requirement,digest,reason")
    if (exCount === null) {
      fail("F7.7", toonPath, "Malformed `criteria_exempt` header in requirements.toon.")
      parseOk = false
    } else {
      for (let i = 0; i < exCount; i += 1) {
        const line = nextLine()
        if (!line || !line.startsWith("  ")) {
          fail("F7.7", toonPath, `\`criteria_exempt\` row count mismatch (expected ${exCount}).`)
          parseOk = false
          break
        }
        const raw = line.slice(2)
        const c1 = raw.indexOf(",")
        const c2 = c1 === -1 ? -1 : raw.indexOf(",", c1 + 1)
        if (c1 === -1 || c2 === -1) {
          fail("F7.7", toonPath, `Malformed exempt row "${raw}".`)
          continue
        }
        const id = raw.slice(0, c1)
        const parent = raw.slice(c1 + 1, c2)
        if (!isValidHashId(id) || !isValidHashId(parent)) {
          fail("F7.7", toonPath, `Invalid hashid in exempt row "${raw}".`)
          continue
        }
        allIds.add(id)
        reqsWithCriteria.add(parent)
        parentByCriterion.set(id, parent)
      }
    }
  }

  if (parseOk) {
    const requiredIds = new Set(requiredCriteria)
    for (const reqId of requiredReqs) {
      if (!reqsWithCriteria.has(reqId)) requiredIds.add(reqId)
    }

    const covered = new Set()
    const evidences = []
    const isHashTokenChar = (ch) =>
      (ch >= "a" && ch <= "z") ||
      (ch >= "0" && ch <= "9") ||
      ch === "_" ||
      ch === "-" ||
      ch === "." ||
      ch === ":" ||
      ch === "#"

    for (const rootDir of [path.join(ROOT, "packages"), path.join(ROOT, "tests")]) {
      for (const file of walkFiles(rootDir, (_, n) => /\.(test|spec)\.[cm]?[jt]sx?$/.test(n))) {
        const rel = path.relative(ROOT, file).split(path.sep).join("/")
        if (rel.includes("fixtures/")) continue
        let lastCovers = []
        for (const line of fs.readFileSync(file, "utf8").split(/\r?\n/)) {
          const cIdx = line.indexOf("covers:")
          if (cIdx !== -1) {
            const tail = line.slice(cIdx + "covers:".length)
            const lineCovers = []
            let tok = ""
            for (let i = 0; i <= tail.length; i += 1) {
              const ch = tail[i] ?? ""
              if (isHashTokenChar(ch)) {
                tok += ch
              } else {
                if (tok.length > 0 && isValidHashId(tok)) {
                  covered.add(tok)
                  lineCovers.push(tok)
                }
                tok = ""
              }
            }
            if (lineCovers.length > 0) lastCovers = lineCovers
          }
          const eIdx = line.indexOf("evidence:")
          if (eIdx !== -1) {
            const tail = line.slice(eIdx + "evidence:".length).trimStart()
            let ev = ""
            for (let i = 0; i < tail.length; i += 1) {
              const ch = tail[i]
              if ((ch >= "a" && ch <= "z") || ch === "_") ev += ch
              else break
            }
            if (ev.length > 0) {
              for (const id of lastCovers) evidences.push([id, ev])
            }
          }
        }
      }
    }

    for (const id of requiredIds) {
      if (!covered.has(id)) {
        fail("F7.7", toonPath, `Add a test referencing \`covers: ${id}\` or mark its requirement exempt in \`.req.md\`.`)
      }
    }
    for (const cited of covered) {
      if (!allIds.has(cited)) {
        fail("F7.7", toonPath, `Test cites unknown hashid "${cited}" not present in ${toonRel}.`)
      }
    }
    for (const [citedId, evidence] of evidences) {
      const reqId = parentByCriterion.get(citedId) ?? citedId
      const claimed = claimsById.get(reqId)
      if (claimed === undefined) continue
      const cRank = CLAIM_RANK[claimed]
      const eRank = CLAIM_RANK[evidence]
      if (cRank === undefined || eRank === undefined) {
        fail("F7.8", toonPath, `Evidence class "${evidence}" on "${citedId}" is outside the claim lattice.`)
      } else if (eRank < cRank) {
        fail(
          "F7.8",
          toonPath,
          `Evidence class "${evidence}" on "${citedId}" cannot justify stronger claim "${claimed}" declared on "${reqId}".`,
        )
      }
    }
  }
}

if (findings.length > 0) {
  for (const f of findings) console.error(f)
  process.exit(1)
}
console.log(`checks ok (${packages.size} workspace packages verified)`)
