# RFC 057 — implementation handoff

**Author tier.** `architect`. **Date:** 2026-12-02.
**Governing text.** `rfcs/accepted/057-the-release-run-is-the-gates-verdict.md`, Accepted
(design frozen 2026-12-01), **including `## 0.1 Amendment 1`**, which measured the three
mechanics §4.3 had left assumed and **changed S1's guard**. Where this file and the RFC
disagree, **the RFC is the contract** — report it rather than choosing.
**Evidence.** Architect review 138 is the measurement of the defect. The owner ratified
RFC 057 §3 and authorized the direction on 2026-12-01.
**Base.** `5ea3305` — RFC 057 Amendment 1.
**Target release.** `0.25.2`. No public surface, no position forced: a patch.
**Order: S1, then S2.** The assertions hold a file that must already exist.

## 0. What is already measured, so you do not re-measure it

Amendment 1 measured three mechanics; a fourth was measured while writing this handoff. **Take
these as given** — if one turns out false in practice, that is a finding to report, not a
reason to redesign.

1. **Cross-run artifact download works** with the triggering run's id plus a token, and
   `digest-mismatch` defaults to `error`, so the download verifies the bundle's digest. Hidden
   paths (`.git-exclude/`) are an upload-side concern only and arrive intact. (A1.1.)
2. **`workflow_run.head_branch` carries the tag name** for a tag push. The payload carries
   **no** `ref` or `ref_type`, and this context's own `GITHUB_REF` is **the default branch** —
   which is why the existing `if: startsWith(github.ref, 'refs/tags/')` guard **cannot** come
   along. (A1.2.)
3. **`workflow_run` runs the default branch's copy of the downstream file.** That is the whole
   point: a later fix reaches a re-run for an already-pushed tag, which RFC 057 §2.4 is the
   defect of. (A1.3.)
4. **`workflow_run.head_sha` is the tagged commit**, so the artifact's name is recoverable
   downstream. Measured on this repository, 2026-12-02:

```text
run 45389343021  head_sha bf17394e0c904bcc902ed312d6c2137d26033674  head_branch 0.25.0
tag 0.25.0       commit   bf17394e0c904bcc902ed312d6c2137d26033674
artifact         loeres-release-evidence-bf17394e0c904bcc902ed312d6c2137d26033674
```

**One residual, recorded rather than closed (A1.3):** no source states that an upstream run
triggered by a *tag* push produces the `workflow_run` event at all. The failure mode is benign
and observable — **no downstream run appears** — and the fallback is a page posted by hand
once, as `0.25.1`'s was. **You cannot prove this**, and you are not asked to: see §5.

## 1. S1 — the page leaves the gated workflow

### 1.1 `.github/workflows/release.yml` — delete the second job

All line numbers below are **as of base `5ea3305`**; each is anchored to quoted text as well,
so locate by the text if a number has moved and say so in your report.

**Delete lines 67–117 inclusive** — the blank separator, the comment block opening
`# RFC 056 S2: a Release is a consequence of the gate succeeding on a tag,` and the whole
`github-release:` job through its closing `fi`. The file then has 66 lines.

**Replace the comment block at lines 64–66**, opening
`# RFC 019 performs no registry publication.` — it names the deleted job, and S2's new negative
assertion reads that name — with exactly:

```yaml
      # RFC 019 performs no registry publication, and RFC 057 S1 keeps this
      # workflow to one job, so its run conclusion is the gate's verdict and
      # nothing else — which is what RFC 021 §11 clause 6 reads. The Release
      # page is posted by `.github/workflows/release-page.yml`, which this
      # workflow's completion triggers.
```

**Change nothing else in this file.** The trigger, the workflow-level
`permissions: contents: read`, the concurrency group, every step and every pin stay
byte-identical. `name: release` on line 1 is now load-bearing (§2.2) — do not touch it.

### 1.2 `.github/workflows/release-page.yml` — new file, this exact content

```yaml
name: release page

# RFC 057 S1: the Release page is posted by a workflow that the gated workflow
# triggers on completion, never by a job inside it. Three consequences, each
# one a reason this is a separate file rather than a second job:
#   1. the page cannot colour the gated run, whose conclusion RFC 021 §11
#      clause 6 reads as the release predicate;
#   2. the page runs only after a successful gate, by the condition below
#      rather than by `needs:`;
#   3. the file GitHub executes is **the default branch's copy**, not the
#      tag's — so a later fix reaches a re-run for an already-pushed tag,
#      which RFC 057 §2.4 is the defect of.
on:
  workflow_run:
    # Matched by the triggering workflow's `name:`, never its filename.
    # `release.yml` declares `name: release`; the assertion in
    # `xtask/src/checks/release_gate.rs` holds both halves of that coupling,
    # because a rename on either side would silently post no page ever again.
    workflows: ["release"]
    types: [completed]
  # Every workflow carries one (commit `b5e03ac`): a run GitHub never created
  # could not be asked for. A dispatched run here carries no
  # `github.event.workflow_run`, so the job's condition is false and the run
  # proves only that this file parses — which is the point.
  workflow_dispatch:

permissions:
  contents: read

concurrency:
  group: release-page-${{ github.event.workflow_run.head_branch }}
  cancel-in-progress: false

jobs:
  github-release:
    runs-on: ubuntu-latest
    # `event == 'push'` **is** the tag test: `release.yml`'s only push trigger
    # is `tags: ["[0-9]+.[0-9]+.[0-9]+"]`. A `workflow_run` payload carries no
    # ref or ref_type and this context's `GITHUB_REF` is the default branch,
    # so the old `startsWith(github.ref, 'refs/tags/')` guard cannot be used
    # here (RFC 057 A1.2). It also excludes a dispatched gate run, which
    # RFC 056 S2 forbids from creating a Release. Do **not** use
    # `workflow_run`'s `branches:` filter for this: it filters the triggering
    # workflow's branches, and tags are not branches.
    #
    # This condition carries what `needs: release-gate` used to carry — no
    # Release for a revision whose gate failed — and a condition is a weaker
    # mechanism than a job dependency, which is why S2 asserts its presence.
    if: >-
      github.event.workflow_run.event == 'push' &&
      github.event.workflow_run.conclusion == 'success'
    permissions:
      # Job-level permissions replace the workflow's, so both are named.
      # `actions: read` reaches the gate run's artifact (RFC 057 A1.1);
      # `contents: write` creates the Release and reaches nothing else,
      # because this job never checks the repository out.
      actions: read
      contents: write
    steps:
      - name: Download the candidate evidence from the gate run
        uses: actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333 # v8.0.2
        with:
          # `head_sha` is the tagged commit, which is the suffix the gate's
          # upload step used. Named rather than omitted: an unnamed download
          # takes whatever artifacts the run happens to carry, where a name
          # that stops matching fails closed.
          name: loeres-release-evidence-${{ github.event.workflow_run.head_sha }}
          path: evidence
          run-id: ${{ github.event.workflow_run.id }}
          github-token: ${{ secrets.GITHUB_TOKEN }}

      - name: Resolve the one evidence directory
        id: evidence
        run: |
          mapfile -t dirs < <(find evidence -mindepth 1 -maxdepth 1 -type d)
          if [ "${#dirs[@]}" -ne 1 ]; then
            echo "expected exactly one evidence directory in the downloaded bundle, found ${#dirs[@]}:" >&2
            printf '  %s\n' "${dirs[@]}" >&2
            exit 1
          fi
          echo "dir=${dirs[0]}" >> "$GITHUB_OUTPUT"

      # RFC 056 S2: idempotent on a re-run. `gh release create` with no assets
      # does not pre-check for an existing release and fails on the raw API
      # error if one exists for this tag, so a re-run edits the existing
      # release's notes instead of trying to create a duplicate.
      - name: Create or update the GitHub Release
        env:
          GH_TOKEN: ${{ secrets.GITHUB_TOKEN }}
          # RFC 057 S2. `gh` resolves its target repository from git remotes,
          # and this job deliberately never checks the repository out — it
          # holds the notes file and nothing else. Without this, every
          # `gh release` call fails with `fatal: not a git repository`, which
          # is exactly how `0.25.1`'s page failed.
          GH_REPO: ${{ github.repository }}
          # The triggering run's ref_name: a tag name for a tag push
          # (RFC 057 A1.2). `GITHUB_REF_NAME` here would be the default branch.
          TAG: ${{ github.event.workflow_run.head_branch }}
        run: |
          notes="${{ steps.evidence.outputs.dir }}/RELEASE_NOTES.md"
          if gh release view "${TAG}" >/dev/null 2>&1; then
            gh release edit "${TAG}" \
              --notes-file "$notes" \
              --title "${TAG}"
          else
            gh release create "${TAG}" \
              --notes-file "$notes" \
              --verify-tag \
              --title "${TAG}"
          fi
```

### 1.3 `xtask/src/checks/release_gate/package.rs` — the new file is a release input

`REQUIRED_FILES` — lines 13–27 as of `5ea3305` — lists the workflows a release artifact must
carry. Add, directly after the `".github/workflows/release.yml",` entry:

```rust
    // RFC 057 S1: the Release page's workflow. Absent from an extraction, a
    // release would silently have no page.
    ".github/workflows/release-page.yml",
```

`release_inputs_require_lock_license_workflows_and_source_families` derives its fixture from
this constant, so **it needs no change** — confirm that by running it, do not edit it.

## 2. S2 — the assertions

Both live in `xtask/src/checks/release_gate.rs`, inside `mod tests`.

### 2.1 The existing test: `release_workflow_and_its_pinned_tool_table_match_what_was_reviewed`

Four changes, and nothing else in this test:

1. **The SHA-pin loop must see the new file.** Its list — line 918,
   `for workflow in ["ci.yml", "msrv.yml", "no-std.yml", "release.yml"] {` — becomes:

```rust
        for workflow in [
            "ci.yml",
            "msrv.yml",
            "no-std.yml",
            "release.yml",
            "release-page.yml",
        ] {
```

2. **Count per workflow, not once.** `external_action_count` — declared at line 917,
   incremented at 941, asserted at 960 — counts `release.yml` only and asserts `5`. Replace the
   single counter with two, so each file's expected count is stated:

```rust
                match workflow {
                    "release.yml" => release_action_count += 1,
                    "release-page.yml" => release_page_action_count += 1,
                    _ => {}
                }
```

   declared as `let mut release_action_count = 0;` and `let mut release_page_action_count = 0;`
   where the old single counter was, and asserted where `assert_eq!(external_action_count, 5)`
   is:

```rust
        // actions/checkout, two dtolnay/rust-toolchain installs and
        // actions/upload-artifact. RFC 057 S1 moved actions/download-artifact
        // out of this workflow: 5 becoming 4 is what proves the job moved
        // rather than being copied.
        assert_eq!(release_action_count, 4);
        // The download is `release-page.yml`'s only external action.
        assert_eq!(release_page_action_count, 1);
```

3. **Delete lines 989–1009** — the `let release_job = source` binding and the three assertions
   it anchors (`needs: release-gate`, `permissions:\n      contents: write`, and
   `if: startsWith(github.ref, 'refs/tags/')`). They move to §2.2, changed. **Keep lines
   983–988 exactly as they are**: the workflow-level `permissions:\n  contents: read` assertion
   stays.

4. **Rewrite the comment block at lines 971–982**, opening
   `// RFC 056 §3.2's three properties for the `github-release` job`. It describes assertions
   that no longer live here. Replacement, which also introduces the negatives in the next step:

```rust
        // The workflow-level grant, and then three negatives: RFC 057 S1
        // keeps this workflow to one job, so its run conclusion is the gate's
        // verdict and nothing else. The job-scoped assertions that used to
        // follow moved, changed, to
        // `the_release_page_workflow_is_reachable_only_from_a_successful_tagged_gate`.
        // Substring checks, not a parsed structure, because no YAML-parsing
        // crate is a workspace dependency and this test already reads the
        // file as a string for everything above.
```

5. **Add three negatives** directly after line 988, so a page job re-added to this file fails:

```rust
        // Each of the three is a way the page could come back into the gated
        // workflow and make an action RFC 021 §7 excludes from `D_release`
        // able to falsify the conclusion §11 clause 6 reads.
        assert!(
            !source.contains("github-release"),
            "RFC 057 S1: the Release page must not live in `release.yml` — it belongs to \
             `.github/workflows/release-page.yml`, triggered by this workflow's completion"
        );
        assert!(
            !source.contains("contents: write"),
            "RFC 057 S1: `release.yml` must grant write access nowhere, at any level — the \
             twenty-gate workflow reads the tree and writes nothing outward"
        );
        assert!(
            !source.contains("gh release"),
            "RFC 057 S1: `release.yml` must not post a Release — a failed page would redden \
             the run whose conclusion is the gate's verdict"
        );
```

### 2.2 The new test

Add after it, in the same `mod tests`:

```rust
    /// RFC 057 S1/S2. Six preconditions, none of which any gate held when
    /// `0.25.1`'s page failed on a job whose text every assertion passed
    /// (RFC 057 §2.3): the trigger's two halves, the two clauses of the
    /// condition that now carries what `needs:` carried, the `GH_REPO` the
    /// job cannot work without, and the absence of a checkout beside
    /// `contents: write`.
    ///
    /// This asserts declared text, not runnability, which no mechanism
    /// available to a gate can assert (RFC 057 §6). It closes the one
    /// instance and names the class; **a reader must not take it as proof
    /// that the job runs.**
    #[test]
    fn the_release_page_workflow_is_reachable_only_from_a_successful_tagged_gate() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../.github/workflows");
        let gate = std::fs::read_to_string(dir.join("release.yml")).unwrap();
        let page = std::fs::read_to_string(dir.join("release-page.yml"))
            .unwrap_or_else(|e| panic!(".github/workflows/release-page.yml must exist: {e}"));

        // `workflow_run` matches the triggering workflow's `name:`, not its
        // filename, and a rename on either side posts no page ever again
        // while failing nothing. Both halves, held together.
        assert!(
            gate.starts_with("name: release\n"),
            "`release.yml` must keep `name: release` — `release-page.yml`'s `workflow_run` \
             trigger names it, and a rename would silently stop every future Release page"
        );
        assert!(
            page.contains("workflows: [\"release\"]"),
            "`release-page.yml` must trigger on the workflow named `release`"
        );
        assert!(
            page.contains("types: [completed]"),
            "`release-page.yml` must trigger on the gate run's completion"
        );

        // Exactly one job, so every assertion below is anchored by
        // construction and no decoy job can satisfy them from elsewhere in
        // the file (architect review 137 F1).
        let jobs = page
            .split_once("\njobs:\n")
            .expect("release-page.yml must declare a `jobs:` block")
            .1;
        let job_keys: Vec<&str> = jobs
            .lines()
            .filter(|line| line.starts_with("  ") && !line.starts_with("   "))
            .filter(|line| !line.trim_start().starts_with('#'))
            .filter(|line| line.trim_end().ends_with(':'))
            .collect();
        assert_eq!(
            job_keys,
            vec!["  github-release:"],
            "release-page.yml must declare exactly one job"
        );

        for clause in [
            "github.event.workflow_run.event == 'push'",
            "github.event.workflow_run.conclusion == 'success'",
        ] {
            assert!(
                jobs.contains(clause),
                "the page job must guard on `{clause}` — the two together are the whole of \
                 what `needs: release-gate` and the tag guard used to carry, and either one \
                 missing admits a Release for a dispatched or failed gate run (RFC 057 A1.2)"
            );
        }
        assert!(
            jobs.contains("GH_REPO: ${{ github.repository }}"),
            "the page job must set `GH_REPO` — it never checks the repository out, so `gh` has \
             no remote to resolve and every `gh release` call fails with `fatal: not a git \
             repository`, which is how `0.25.1`'s page failed (RFC 057 §2.3)"
        );
        assert!(
            jobs.contains("actions: read"),
            "the page job must declare `actions: read` — reading the gate run's artifact is a \
             cross-run download (RFC 057 A1.1)"
        );
        assert!(
            jobs.contains("contents: write"),
            "the page job must declare its own `contents: write` — the grant belongs to this \
             job, never to a workflow that runs gates"
        );
        assert!(
            !jobs.contains("actions/checkout"),
            "the page job must not check the repository out — the write-scoped job holds the \
             rendered notes file and never the source tree (RFC 057 §4.2)"
        );
        assert!(
            !page.contains("continue-on-error"),
            "RFC 057 §5: `continue-on-error` would buy a green run by making a failed page \
             silent, and silence is what this release cycle removed"
        );
    }
```

## 3. The mutation proofs — required, and reported individually

Every assertion above must be shown to **fail** under a deliberate mutation. Apply each, run
the named test, record the assertion message you saw, **revert the mutation**, and move on. A
proof you cannot produce is a finding: report it, do not adjust the assertion until it passes.

1. Drop `GH_REPO` from the page job's `env:` — the new test.
2. Drop the `conclusion == 'success'` clause — the new test.
3. Drop the `event == 'push'` clause — the new test.
4. `release.yml` line 1 → `name: release gate` — the new test.
5. `release-page.yml` → `workflows: ["Release"]` — the new test.
6. Add a second job to `release-page.yml` carrying every asserted string, and delete those
   strings from `github-release` — the new test, failing on the one-job assertion. It must
   **not** pass because the decoy carries them (architect review 137 F1).
7. Add `actions/checkout@...` as the page job's first step — the new test.
8. Re-add the deleted `github-release` job to `release.yml` — the existing test, on **all
   three** negatives and on `release_action_count`.
9. `release-page.yml`'s download pin → `actions/download-artifact@v8` — the existing test's pin
   loop. This is the proof that the loop's list was extended.
10. Delete `.github/workflows/release-page.yml` — the new test's `unwrap_or_else` panic **and**
    `release_inputs_require_lock_license_workflows_and_source_families`.

## 4. Verification

Under review 134's caps — `CARGO_BUILD_JOBS=8 RUST_TEST_THREADS=8` — and gating on exit status,
never printing it:

```sh
cargo xtask check
cargo +stable xtask release-gate
```

**`--intended-tag` is deliberately absent.** Tag `0.25.1` exists and the workspace version is
still `0.25.1` until the architect's post-release reconciliation commit, so the tag-binding
check would fail closed. That is the gate working, not a finding. The bare form runs both
passes of the suite and produces full candidate evidence without creating or validating a tag
(`docs/src/development.md`, the *`release-gate` itself can be dispatched there* section).

**One commit**, or two if you prefer S1 and S2 separate. Push on acceptance, per
`docs/src/development.md`. A tag is not yours.

## 5. What you cannot verify, and must not try to

**The live behaviour.** No dispatch can exercise this: a dispatched `release-page` run has no
`workflow_run` payload, so its one job skips — which is the design, not a gap. The cheap probe
is a throwaway tag, and this repository's release glob would match it, run the full twenty-gate
suite, and leave a junk tag on the authoritative remote. **Do not create a tag.** The live
proof belongs to the `0.25.2` cut, whose plan is the architect's and will carry *read the
downstream run* as a step, with the hand-posted fallback RFC 057 A1.3 prices.

**`CHANGELOG.md`.** Do not create or edit a heading. If `## [0.25.2] — unreleased` already
exists when you start, add this paragraph to it, wrapped to the file's width:

> `release.yml` no longer posts the Release page. Its run conclusion is now the gate's verdict
> and
> nothing else, and the page is posted by `.github/workflows/release-page.yml`, which the gate
> run's successful completion triggers. At `0.25.1` the two could disagree for the first time,
> and
> did: the gate passed and the run failed, because the page job had no repository to resolve.
> The
> page's workflow file is now the default branch's rather than the tag's, so a fix for it can
> reach a tag already pushed.

If that heading does **not** exist, write nothing and say so in your report — the section is
created by a commit that is not yours and is gated on a decision that is the owner's.

## 6. What must not be swept in

RFC 057 §5, restated because this is the file you will be reading:

- **No `continue-on-error`** anywhere in the new workflow. A green run bought by silence is the
  opposite of this release cycle's finding.
- **No re-pointing or re-pushing of tag `0.25.1`.** A tag selects the revision a release is cut
  from; moving it changes the release's identity.
- **No re-rendering of `RELEASE_NOTES.md` outside the gate.** The notes are the gate's output
  (RFC 056 S1). The page copies them.
- **No assets.** *No channel without verifiable artifact identity* is unchanged.
- **No YAML-parsing dependency.** Every assertion here is a substring or line predicate on a
  file already read as a string, which is the existing test's idiom.

## 7. Carried out of scope — recorded here so it is not lost, and not yours to fix

- **`REQUIRED_FILES` omits `.github/workflows/no-std.yml`.** Found while writing §1.3.
  `ci.yml`, `msrv.yml` and `release.yml` are release inputs and `no-std.yml` is not, by the
  same argument, for no stated reason. Pre-existing, unrelated to RFC 057, and it needs an
  architect review entry rather than a line slipped into this slice. **Add only
  `release-page.yml`.**
- **`gh release view`'s failure is still indiscriminate.** Any failure — not only a 404 —
  routes to the `create` branch. Carried unchanged from RFC 056; with `GH_REPO` set, the
  failure that actually happened at `0.25.1` can no longer occur, and narrowing the branch is a
  separate question from this RFC's.

## 8. Risks

- **Functional — Low.** No crate source, no public API, no gate's verdict changes.
- **Business — Low.** The page's content and guarantees are unchanged; only who posts it moves.
- **Operational — Medium.** The residual in §0 is unproven and unprovable here, and its failure
  mode — no downstream run at all — is only visible to someone who looks. The `0.25.2` cut plan
  is where that looking becomes a step.
- **Security — Low, improved.** `contents: write` moves into a workflow that holds only the
  notes file, never a checkout, and is reachable only after a successful gate; the gated
  workflow returns to `contents: read` throughout and its
  `assert!(!source.contains("contents: write"))` now holds that.

## 9. Report back with

1. Each file changed, by path, with the commit.
2. The ten mutation proofs, each with the assertion message you saw.
3. `cargo xtask check` and `cargo +stable xtask release-gate` exit status, and the candidate
   evidence directory's **uncompressed-tar** anchor — never the archive bytes (RFC 028).
4. Anything in §1 or §2 you could not apply as written, quoted, with what you did instead.
5. Whether `## [0.25.2] — unreleased` existed when you started.
