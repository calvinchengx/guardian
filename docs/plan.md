# Guardian: implementation plan

This document captures design and implementation goals for **Guardian**: crate layout, public API, pipeline behavior, and internals. Implementation is **clean room** in this repository; when building features, contributors may consult external reference code on their own, but shipped Guardian code must not be a derivative copy.

---

## Project objective

**Guardian** is a supply chain security scanner that catches dangerous dependencies before they reach production. It targets three main threats:

1. **Hallucinated packages** — AI code generators (Copilot, Claude, and similar tools) sometimes invent package names that do not exist on registries. Attackers can register those names later and plant malware.
2. **Typosquatting** — Attackers publish packages whose names resemble popular ones (for example `lod-ash` instead of `lodash`), hoping developers mistype installs.
3. **Policy violations** — Teams want to enforce approved package choices (for example “use dayjs, not moment”) and to flag suspicious metadata: new packages, recent publisher changes, install scripts, and related signals.

Guardian scans **eight ecosystems**: npm, PyPI, Cargo, Go, Ruby, PHP, JVM, and .NET. It runs a **pipeline of checks**: existence verification, mutation-based similarity detection, canonical enforcement, metadata analysis (version age, install scripts, maintainer changes), and known vulnerability lookups via [OSV.dev](https://osv.dev/).

**Key security properties:**

- **Fail closed.** If registry checks cannot complete (network errors, rate limits, or similar), the tool **blocks the build** rather than silently passing.
- **Config isolation.** Guardian **does not read configuration from the project directory**, because an AI agent with shell access could rewrite that config to allowlist its own hallucinated dependencies.

---

## Standards mapping: A03:2025 and CICD-SEC-3

Guardian’s checks align with **[OWASP Top 10:2025 — A03: Software Supply Chain Failures](https://owasp.org/Top10/2025/A03_2025-Software_Supply_Chain_Failures/)** and **[OWASP CI/CD Top 10 — CICD-SEC-3: Dependency Chain Abuse](https://owasp.org/www-project-top-10-ci-cd-security-risks/CICD-SEC-03-Dependency-Chain-Abuse)**. The table below maps common attack vectors to the **Guardian check** that addresses them (names follow the `checks/` modules).

| OWASP / supply-chain attack vector | Guardian check |
|------------------------------------|----------------|
| Typosquatting | `similarity` (mutation generators) |
| Hallucinated / nonexistent packages | `existence` |
| Known vulnerabilities (e.g. Log4Shell) | `malicious` (OSV) |
| Maintainer account takeover | `metadata` / maintainer-change |
| Malicious install scripts | `metadata` / install-script-risk |
| Recently published versions | `metadata` / version-age |

This mapping is **coverage**, not certification: gaps below are intentional backlog items.

### New capabilities worth adding

1. **Dependency confusion detection (CICD-SEC-3)** — OWASP calls this out as a top vector. A design that only tracks internal package names without querying the **public** registry misses the real attack: a public package shadows a private one. **Check:** for each internal package, query the public registry and flag if it exists.

2. **Lockfile integrity / hash verification (A03:2025, CICD-SEC-3)** — OWASP recommends checksum verification for pulled artifacts. Resolution alone is not enough; **check:** flag lockfile entries missing integrity fields (`integrity` in `package-lock.json`, checksum lines in `Cargo.lock`, etc.) or detect hash mismatches vs registry expectations where applicable.

3. **SBOM generation (A03:2025)** — OWASP recommends maintaining a Software Bill of Materials. Once manifests and lockfiles across eight ecosystems are parsed and transitive dependencies resolved, **extension:** emit CycloneDX or SPDX from scan results, e.g. `guardian sbom --format cyclonedx`.

4. **Signature / provenance verification (A03:2025, OWASP SCVS)** — Verify package signatures where ecosystems support it (e.g. npm audit signatures, Sigstore-related flows for PyPI/npm/Ruby). **Check:** flag packages lacking provenance attestations, especially when other signals already flag them.

5. **Abandoned / unmaintained package detection** — Implied by “unsupported or outdated components” in A03:2025. With metadata fetched, **check:** no release in 2+ years, archived repositories, deprecated registry flags, etc.

6. **License compliance** — OWASP SCVS includes license risk. Many registries expose license fields. **Check:** flag copyleft (e.g. GPL) where policy expects permissive, or missing license metadata.

7. **Brandjacking detection (CICD-SEC-3)** — Distinct from typosquatting: names that mimic a trusted brand or scope (e.g. packages impersonating AWS). Similarity can target popular names but should **also** model brand/scope impersonation via targeted heuristics or patterns.

8. **Pinning enforcement** — OWASP recommends pinning to pre-vetted versions over open ranges. Unresolved / floating versions may be surfaced as warnings; a **strict policy mode** (“no floating ranges”) would align with that guidance.

### Highest-impact additions

**Dependency confusion (#1)** and **lockfile integrity (#2)** are the highest impact: they address top OWASP-listed vectors not covered by the core pipeline above, and both fit naturally into an architecture built on registry queries plus lockfile parsing.

### Sources

- [OWASP Top 10:2025 A03 — Software Supply Chain Failures](https://owasp.org/Top10/2025/A03_2025-Software_Supply_Chain_Failures/)
- [OWASP CI/CD Top 10 — CICD-SEC-3 Dependency Chain Abuse](https://owasp.org/www-project-top-10-ci-cd-security-risks/CICD-SEC-03-Dependency-Chain-Abuse)
- [OWASP Software Component Verification Standard (SCVS)](https://owasp.org/www-project-scvs/)
- [OWASP Software Supply Chain Security Cheat Sheet](https://cheatsheetseries.owasp.org/cheatsheets/Software_Supply_Chain_Security_Cheat_Sheet.html)

---

## Priority summary

Work in this order unless blocked by dependencies:

| Tier | Focus | Items |
|------|--------|--------|
| **P1 — Security-relevant (do first)** | Silent failures hide gaps in a security tool; users must see *which* packages failed and why. | **#6**, **#7** |
| **P2 — API quality** | Fewer foot-guns at call sites; one pipeline definition to maintain. | **#2**, **#10** |
| **P3 — Correctness risk** | Wrong times → wrong staleness conclusions. | **#4** |
| **P4 — Code cleanliness** | Duplication, clones, and noise without changing semantics. | **#1**, **#3**, **#8**, **#9**, **#12** |

**Also in this doc (pair with related work):** **#5** with P3/#4 (same `cache` / date story); **#11** with P2/#10 (pipeline and OSV cache surface).

---

## 1. Single `scan_hash` and `cache_base` _(P4 — cleanliness)_

**Problem:** `scan_hash()` may run twice around a scan—before and after the same work. Inputs are unchanged, so the hash is deterministic and redundant.

**Goal:** Compute once and reuse:

```rust
let hash = scan_hash(project_dir, &all_deps);
// use `hash` for pre-check and post-save
```

**Also:** `cache_base` is built the same way in both places; extract it once before the scan next to `hash`.

---

## 2. Public API: `ScanOptions` instead of boolean explosion _(P2 — API)_

**Problem:** Many positional parameters including several booleans (`deep`, `paranoid`, `no_cache`) is error-prone. Prefer a single options type as the public surface.

**Goal:** Expose a single options type and one primary entry point:

```rust
pub async fn scan_with_source(
    project_dir: &Path,
    project_type: Option<&str>,
    config_source: Option<&str>,
    opts: &ScanOptions<'_>,
) -> Result<ScanReport>
```

**Also:** Avoid multiple near-identical entry points that differ only by which flags they pass; route through one API.

---

## 3. Avoid cloning dependency lists _(P4 — cleanliness)_

**Problem:**

- Flattening dependency sets into `Vec<Dependency>` with `cloned()` may allocate more than necessary where references suffice.
- `scan_with_services_inner`-style helpers that take `deps: Vec<Dependency>` by value force `deps.clone()` at call sites when only reads are needed.

**Goal:** Prefer `deps: &[Dependency]` (or equivalent) anywhere the function only reads dependencies; reduce clones at collection boundaries.

---

## 4. Metadata date parsing: `age_in_hours` _(P3 — correctness)_

**Problem:** Hand-rolled ISO 8601 parsing plus ad-hoc epoch math is brittle: no general timezone offset handling, inconsistent fractional seconds, and easy to get wrong vs registry reality.

**Goal:** Use a proper date/time library (e.g. **`time`** — lightweight, usable in constrained environments) **or** document strictly that only UTC Zulu timestamps are supported and fail fast on unsupported formats. Call out that offsets like `+05:30` must not be silently mis-parsed.

---

## 5. `date_to_epoch` clarity and leap years _(with P3 / #4)_

**Problem:** Year-by-year loops plus a separate `month > 2` leap adjustment can work but are hard to follow; `days_per_month` with 28 for February in all years plus a compensating `+1` is easy to misread.

**Goal:** Keep leap-day logic in one place, e.g. `let days_per_month = [31, if is_leap { 29 } else { 28 }, 31, ...]` so it matches how other epoch helpers in the same module express time.

---

## 6. Surface metadata fetch failures _(P1 — security-relevant)_

**Problem:** `Err(_) => { error_count += 1; }` swallows errors. The package name is known but is not logged or reported.

**Goal:** For a security-oriented tool, failed fetches must be attributable. At minimum: `eprintln!` package name and error; better: include in report/structured diagnostics.

---

## 7. Same for existence checks _(P1 — security-relevant)_

**Problem:** Same pattern—`Err(_) => { error_count += 1; }` with no visibility into which packages failed.

**Goal:** Same as §6: log or report package + error so “2 of 10 failed” is actionable.

---

## 8. `HashMap` keys without extra allocations _(P4 — cleanliness)_

**Problem:** Lookup maps may clone package/version strings for every entry; lookups may clone again.

**Goal:** Use borrowed keys:

```rust
let lookup_map: HashMap<(&str, Option<&str>), bool> = lookups
    .iter()
    .map(|l| (
        (l.package.as_str(), l.version.as_deref()),
        l.exists,
    ))
    .collect();

// lookup:
lookup_map.get(&(dep.name.as_str(), dep.version.as_deref()))
```

---

## 9. Remove redundant `is_case_insensitive` wrapper _(P4 — cleanliness)_

**Problem:** Thin wrapper that only calls `ecosystem.is_case_insensitive()`.

**Goal:** Call `ecosystem.is_case_insensitive()` at use sites; delete the wrapper.

---

## 10. Transitive pipeline without duplication _(P2 — API)_

**Problem:** Alternate pipelines that manually duplicate subsets of the default list drift when new checks are added.

**Goal:** Derive from a single source of truth, e.g.:

```rust
pub fn pipeline_without(exclude: &[&str]) -> Vec<Box<dyn Check>> {
    default_pipeline()
        .into_iter()
        .filter(|c| !exclude.contains(&c.name()))
        .collect()
}
```

(Adjust `name()` / type bounds to match the real `Check` trait.)

---

## 11. MaliciousCheck / OSV cache: one code path _(with P2 / #10)_

**Problem:** Two branches on a “disable disk cache for tests” flag that call different functions leak test-only concerns into production pipeline construction.

**Goal:** Single function taking `Option<&Path>` for cache directory: `None` = no disk cache, `Some` = use that path. Tests pass `None` or a temp dir explicitly.

---

## 12. `atomic_write_json` vs `atomic_write_json_checked` _(P4 — cleanliness)_

**Problem:** Nearly identical logic; one ignores errors, one returns them.

**Goal:** Implement once (e.g. `atomic_write_json_checked`), then:

```rust
pub fn atomic_write_json<T: Serialize>(path: &Path, data: &T) {
    let _ = atomic_write_json_checked(path, data);
}
```

---

## Implementation order (by priority)

1. **P1 — Security:** §6 (metadata fetch failures), §7 (existence failures). Structured report fields are preferable to stderr-only long term.
2. **P2 — API:** §2 (`ScanOptions`, single entry point), §10 (`pipeline_without` / one source of truth), then §11 (OSV cache `Option<&Path>` on the same pipeline path).
3. **P3 — Correctness:** §4 (ISO 8601 / library or strict UTC contract), §5 (`date_to_epoch` table clarity in the same module).
4. **P4 — Cleanliness:** §1 (`scan_hash` + `cache_base` once), §3 (`&[Dependency]`), §8 (borrowed `HashMap` keys), §9 (drop wrapper), §12 (factor `atomic_write_json*`).

Earlier tiers should not wait on P4; P3 can overlap with P2 once P1 behavior for failures is defined (e.g. report schema includes optional per-package errors).

---

## References (planned layout)

| Area | Path |
|------|------|
| Scan orchestration | `src/lib.rs` |
| Cache / epoch | `src/cache.rs` |
| Metadata checks | `src/checks/metadata.rs` |
| Existence | `src/checks/existence.rs` |
| Similarity | `src/checks/similarity/mod.rs` |
| Pipeline | `src/checks/pipeline.rs` |
