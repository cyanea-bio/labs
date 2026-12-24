# Publishing Cyanea crates to crates.io

crates.io has **no organizations and no namespaces** — crate names live in one
flat global namespace, and the `cyanea-*` prefix is our de-facto namespace.
This document covers how ownership and publishing are set up for the org.

## Crate inventory

| Group | Crates | Registry |
|-------|--------|----------|
| Published | `cyanea-core`, `cyanea-seq`, `cyanea-io`, `cyanea-align`, `cyanea-omics`, `cyanea-stats`, `cyanea-ml`, `cyanea-chem`, `cyanea-struct`, `cyanea-phylo`, `cyanea-gpu`, `cyanea-meta`, `cyanea-epi`, `cyanea-proteomics`, `cyanea-network`, `cyanea-datasets` | crates.io |
| Bindings (`publish = false`) | `cyanea-py` (for PyPI), `cyanea-wasm` (for npm, `@cyanea/bio`) | not published yet |
| Not published | `benchmarks` (`publish = false`) | — |

## 1. Team ownership (the "org" mechanism)

crates.io lets a **GitHub team own a crate**: everyone in the team gets
publish/yank rights. Team owners *cannot* add/remove owners, so keep at least
one individual owner too.

```bash
# One-time: create a `publishers` team under the cyanea-bio GitHub org, then:
cargo login                       # a crates.io token that already owns the crates
TEAM=publishers ./scripts/crates-io-add-owners.sh
```

crates.io needs the GitHub `read:org` scope to read team membership — if
`cargo owner --add` reports a permission error, re-authenticate on crates.io and
grant it.

## 2. Trusted Publishing (token-less releases from CI)

Releases run through [`.github/workflows/release.yml`](../.github/workflows/release.yml),
which uses **Trusted Publishing**: GitHub Actions authenticates to crates.io via
OIDC (`rust-lang/crates-io-auth-action`), so **no crates.io token is stored** in
repo secrets.

One-time crates.io setup, **per publishable crate**
(Settings → Trusted Publishing → Add a GitHub Actions publisher):

| Field | Value |
|-------|-------|
| Repository owner | `cyanea-bio` |
| Repository name | `labs` |
| Workflow filename | `release.yml` |
| Environment | `crates-io` |

Also create a GitHub Environment named `crates-io` (repo → Settings →
Environments) — optionally with required reviewers to gate publishing.

## 3. Cutting a release

```bash
# 1. Bump `version` under [workspace.package] in Cargo.toml (e.g. 0.1.1 -> 0.1.2)
# 2. Commit, then tag and push:
git tag v0.1.2
git push origin v0.1.2
```

The `release.yml` workflow then validates (version-matches-tag, tests, a
`--dry-run` of the whole workspace), publishes every publishable member in
dependency order via `cargo publish --workspace`, and creates a GitHub Release.
