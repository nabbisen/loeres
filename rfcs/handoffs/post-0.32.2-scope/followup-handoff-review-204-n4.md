# Follow-up handoff — `RFC_INDEX_PATH` and the literal it duplicates

**Architect, 2026-12-23.** Derived at `616aba3`. One slice, **S1**, in `xtask` only. **Nothing under
`crates/` is in scope.** This is a refactor with no intended behaviour change, which is why §3 asks
for a proof that a check still *fires* rather than a proof that something now fails.

## 1. Why this exists now

Architect review 204 raised N4 and deferred it with a stated condition: **fold it into the next slice
that touches `xtask/src/checks/doc_currency.rs`.** The RFC 075 §4.3.1 slice touched exactly that
file, and **the architect did not fold it in.** The condition fired and was missed; recording that
here is cheaper than carrying it silently to a third cycle.

## 2. S1 — route the RFC index read through the constant that names it

**N4's scope, re-measured, is narrower than N4 stated.** N4 said the constant is *"used once beside
six bare `rfcs/README.md` literals"*, which reads as six substitutions. Measured at `616aba3`:

| site | what it is | in scope |
| --- | --- | --- |
| `check_rfc_index`'s own `read_required` | reads the index by bare literal, in the function whose entire subject is that file | **yes — the one genuine duplicate** |
| the apex/stale-phrase document list | one entry in a literal table of many paths | no |
| the marker list beside `rfcs/done/000-…` | one entry in a literal table of many paths | no |
| two sites under `#[cfg(test)]` | fixtures reading the real tree | no |

**So the slice is one substitution**, not six. The architect's earlier figure counted occurrences
rather than duplicates-by-meaning and is corrected here rather than handed over as written.

**Why it matters at all, stated so you can judge the cost against it.** `RFC_INDEX_PATH` exists
because a check intended for the RFC index read `README_PATH` — the **root** README — and passed
vacuously as a result. A constant that names the index while the function dedicated to the index
reaches past it to a literal does not prevent the next instance of that confusion; it only records
that someone once noticed.

## 3. Proof required — the one that matters, and why the usual one is unavailable

**There is no mutation that makes this slice fail, because it changes no behaviour.** Do not
manufacture one. The real risk is the **original defect's own shape**: a substitution that reaches
for the wrong constant — `README_PATH` instead of `RFC_INDEX_PATH` — compiles, passes, and makes
`check_rfc_index` read the root README and find nothing to complain about. **A green gate is exactly
what that mistake looks like.**

So the required proof is that the check still *fires* through the new path:

1. **Discrimination, after the substitution.** Break one RFC index row in `rfcs/README.md` — move a
   row to a table its own link does not name, which is the §4.6 defect this project has already had
   — assert the mutation applied, and show `cargo xtask check` at real exit **1** with the finding
   naming the row. Restore and verify byte-identical by `sha256sum`.
2. **The constant is the right one.** State in the review request which constant the call now uses,
   by name, and that `RFC_INDEX_PATH` and `README_PATH` remain distinct values.
3. **Counts.** The production bare-literal count for `rfcs/README.md` drops by exactly one; the two
   table entries and two test sites are unchanged unless §4 says otherwise.
4. `cargo xtask check` real exit **0**, `cargo test --workspace --all-features` real exit **0**,
   `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets --all-features -- -D
   warnings` real exit **0**.

## 4. Judgement call that is yours

**The two literal table entries.** The architect's leaning is to **leave them**: a lone named
constant among a column of literal neighbours reads worse than the literal, and those tables are
data, not references to the index as a subject. If you disagree — for instance because a future
rename would then have to find them — say so and convert them, but convert the whole table's
entries or none of it, not just the one this handoff happens to name.

## 5. Out of scope

- **`crates/`**, `require_crates_changed_since_previous_tag` (RFC 075 §4.1), and the cut-trigger
  marker and its predicate, which were settled this cycle.
- **Decision 0.4's artifacts** — the `0.33.0` changelog entry, the manifest version, the apex blocks
  and the lockfiles. The owner authorized Option A; nothing here revisits it.
- **Review 204's N3** — the cross-gate coupling at `check_rfcs.rs`'s widened functions. Its condition
  is a slice touching **that** file, which this is not. It stays open.
