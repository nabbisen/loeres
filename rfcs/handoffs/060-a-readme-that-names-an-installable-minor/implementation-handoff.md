# RFC 060 — implementation handoff

**Authority.** `rfcs/accepted/060-a-readme-that-names-an-installable-minor.md`, which authorizes
exactly this and nothing more. **Base.** `e2d7e0f` or later on `main`.

**Scope: one predicate's input field, and the tests that forces.** All of it is in
`xtask/src/checks/doc_currency.rs`. No library crate is touched. No gate is added or removed; the
count stays **20 named gates and 21 PASS lines**.

**Why this exists.** The `0.26.0` cut was tagged, distributed, then withdrawn
(`rfcs/handoffs/release-0.26.0/cut-plan.md` §7.1). Its post-release commit could not complete
because three assertions chain into a demand that `README.md` advertise a minor crates.io does not
have. This handoff removes that demand. **The re-cut of `0.26.0` waits on it.**

## 0. Facts already measured — do not re-derive these

1. **`newest_published_version` already exists and already does the work.**
   `doc_currency.rs:1465-1485`. It filters `changelog_heading_versions` to those whose
   `parse_changelog_release_status` is `"released"` **and** whose `is_published` reads true, then
   takes the `max` over `parse_version_triple`. Returns `(Option<String>, Vec<String>)`.
2. **Its second element is fail-closed findings**, raised when `is_published` cannot parse a
   version's publication clause. `:1461-1464`'s own comment records that every released entry in
   the committed tree carries one of the two accepted literals, so the vector is empty there and
   that path is exercised only by unit tests.
3. **The existing consumer is the release-table check**, `doc_currency.rs:1528-1559`. It already
   calls `newest_published_version` and already handles `None` by returning early.
4. **Clause 1's current source** is `check_readme_requirements(last_reconciled, …)` at
   `:1041-1042`: `let expected_minor = last_reconciled.and_then(major_minor);`.
5. **`major_minor` is the single site of the `MAJOR.MINOR` derivation**, per `:1034-1036`'s comment.
   Keep it that way — reduce the new value through the same function.
6. **The pure predicate `readme_requirement_findings`** (`:1570`) takes `expected_minor:
   Option<&str>` and needs **no signature change**. Its unit tests at `:3124-3183` pass literals
   and stay valid.
7. **`README.md` is at `0.25`** on four sites (`:25`, `:26`, `:29`, `:30`) and **must stay there** —
   crates.io holds `0.25.2`. Do not edit `README.md`.

## 1. S1 and S2 — the change

Compute `newest_published_version` **once**, and give its value to both consumers.

**S2 is not a style preference: a second call duplicates fact 2's findings in the report.** So the
call site moves to wherever both consumers can be reached from, and the `(Option<String>,
Vec<String>)` pair is threaded — not recomputed. `:1492`'s comment already states the one-parser
preference; honour it.

Clause 1's `expected_minor` becomes `newest_published.as_deref().and_then(major_minor)`.

## 2. S3 — `None` now means two things, and the comment must say so

Before: `None` meant the apex block failed to parse, and clause 1 was skipped so as not to pile a
derived complaint onto an error `check_apex_currency` already reported.

After, `None` **also** means nothing in `CHANGELOG.md` is marked published. Clause 1 is skipped
then too: with nothing published there is no installable minor, and asserting a literal would
invent one.

**Clause 2 must still run in both cases.** It needs no version, and it is the supply-chain-shaped
half of RFC 049 S4.

Update `check_readme_requirements`'s doc comment to state **both** meanings. A reader who knows
only the first will misread the skip as a parse failure.

## 3. S4 — the message must stop saying "released"

`:1595` reads `expected the released minor \`{expected_minor}\``. After S1 that misdescribes its own
source and sends a reader to the wrong field. Reword it to name the newest **published** minor.
Keep the rest of the message shape: the crate and the site, not the file (RFC 049 S4 clause 3).

## 4. Proofs to report individually

RFC 060 §5, restated as what to run. Report each with its observed text.

1. **The real tree passes with the state the withdrawn cut could not reach.** Temporarily set the
   seven apex docs' `Last reconciled` to `0.26.0` and mark `0.26.0` released in `CHANGELOG.md`,
   leaving `README.md` at `0.25`; `doc-currency` must pass clause 1. **Revert all of it** — this is
   a measurement, not a commit. The re-cut makes those edits properly.
2. **Clause 1 still catches a stale README.** In a fixture with `0.26.0` published, a README at
   `0.25` is reported, naming the crate and the site.
3. **Clause 1 skipped, clause 2 not**, when nothing is marked published: a wildcard requirement in
   the same fixture is still reported.
4. **No duplicated findings.** A fixture whose publication clause is unparseable yields that
   finding **exactly once**. Assert the count, not its presence — a `contains` check passes on a
   duplicate. This is the one regression a careless S2 produces.
5. **Published-older beats released-newer.** With `0.25.2` published and `0.26.0`
   released-not-published, `expected_minor` is `0.25`.

## 5. What must not be swept in

- **No edit to `README.md`.** Fact 7.
- **No change to the three release-table assertions**, including the `Last reconciled`/last-row
  equality. RFC 060 §4 puts them out of scope: which releases the docs are reconciled to is a
  different question from what a user can install.
- **No change to `newest_published_version` or `is_published`'s two literals.**
- **No new gate**, no rename of an existing one, no change to the 21 PASS lines.
- **No `#[allow(dead_code)]`.** If threading the value leaves something unused, delete it.
- **No apex, CHANGELOG or version edit.** The `0.26.0` re-cut owns those, and proof 1's edits are
  reverted.
- **No tag, no push of a tag, no publication.**

## 6. Verification

```text
cargo fmt --all -- --check
cargo clippy --workspace --all-features --all-targets -- -D warnings
cargo test --workspace --all-features
cargo xtask check
```

`cargo xtask check` must **exit 0 with 21 PASS lines**. Cap concurrency: `CARGO_BUILD_JOBS=8`,
`RUST_TEST_THREADS=8`. `bc` is not installed; use `awk`. Report the workspace test total and
`xtask`'s own line, each named with its scope.

## 7. Report back

1. Where the single `newest_published_version` call site ended up, and how the pair reaches both
   consumers.
2. Each proof in §4 individually, with observed text — proof 4 as a **count**.
3. Both `None` meanings as the doc comment now states them.
4. The four commands' exit statuses and the 21 PASS count.
5. Any judgment call this file did not settle.
6. **Anything here you believe is wrong.** Four rounds running this has surfaced a real architect
   defect, and RFC 060 §8 already names two places I may be wrong — including that my §4 scope
   enumeration may miss a fourth coupling, exactly as the `0.26.0` plan's §7 did. **If you find
   one, report it rather than absorbing it.**

**Do not push.** Review acceptance precedes a push in this project.
