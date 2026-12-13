# Implementation handoff 2 — let an Accepted RFC carry both a design-freeze date and an amendment

**Architect handoff, 2026-12-13.** One slice, one function. Raised by architect review 174, which
measured the gap rather than reasoning about it.

## 0. The defect

An RFC in `rfcs/accepted/` **cannot be amended**, because two gate rules are mutually exclusive:

- `parse_design_freeze` (`xtask/src/checks/doc_currency.rs:1903`) does
  `strip_prefix("Accepted (design frozen ")` then **`strip_suffix(')')`**, so the Status line must
  be *exactly* `Accepted (design frozen YYYY-MM-DD)` with nothing after it.
- `unaccounted_amendments` (`xtask/src/checks/check_rfcs.rs:212`) requires that same Status line to
  **name every amendment ordinal** the body carries.

Measured at review 174: adding an `Amendment 1` heading plus a Status naming it gives
`cargo xtask check` real exit **1**, `RFC ACCEPTED: … lacks complete matching YYYY-MM-DD
design-freeze metadata`. RFC 068 never met this because its Status had become `Implemented` before
it was amended. **RFC 069 is the first Accepted RFC that needs amending while still Accepted**, and
it currently carries a prose note instead — a disclaimer, which is not a fix.

## 1. The decision, which is the architect's and is made here

**Tolerate a trailing clause after the parenthetical.** The freeze date does not stop being true
when an amendment is made — RFC 000's rule is *in-place amendment while Accepted* — so the Status
must be able to state both facts. The rejected alternative was a different Status shape for amended
RFCs, which would strip the freeze date from the index and change the README row's shape for every
amended RFC thereafter.

## 2. The change

In `parse_design_freeze`, after the `Accepted (design frozen ` prefix, take the text up to the
**first** `)` and require *that* to be a valid date; allow any text after it. One function. Do not
touch `check_rfcs.rs` — its rule is correct as it stands.

`parse_design_freeze` has **three** callers, all in `doc_currency.rs` — `:1865`, `:1866` and
`:1887`. The third is `index_status_matches`, which validates an `accepted/` RFC's **index row**, so
the same change must make the README row tolerate the clause too. Verify all three, not only the
pair that compares source against index.

## 3. Traps

1. **A trailing clause must not smuggle a bad date through.** `Accepted (design frozen 2026-12-1).
   Amendment 1.` must still be `None`. The date is what is between the prefix and the first `)`,
   not "whatever precedes some `)`".
2. **The source-against-index mismatch must still fire.** Two different dates must still produce
   `source freeze … differs from index …`.
3. **The bare form must keep working.** Every existing RFC uses it; RFC 047's row and body are the
   live example.
4. **Do not amend RFC 069.** The amendment's content is the architect's — §4 item 4 below asks only
   for a temporary probe proving the form is now admissible, reverted before you submit.

## 4. Proofs owed

1. **The gap is closed, by self-application.** Temporarily add an `Amendment 1` heading to
   `rfcs/accepted/069-…md` with the Status line naming it, run `cargo xtask check`, quote real exit
   **0**, then **revert** and show the file is byte-identical to `HEAD`. This is the whole point of
   the slice: before the fix the same probe was real exit 1.
2. **Each trap has a test, and each test is proved to have teeth** — revert the fix and show the
   new tests fail, naming them.
3. **The three callers were checked**, with the index-row direction exercised, not only the pair.
4. `cargo xtask check` real exit `0` with PASS and FAIL counts, the suite's passed and failed
   counts, and `fmt`, `clippy`, `check-public-api` real exit `0` each. Report the suite total; it
   should rise by the number of tests you add.
5. **Property F**: no `crates/` file touched.

## 5. Not in this slice

The stale doc comment at `xtask/src/checks/watch_runs.rs:8`, which says the expected push set is
*"**three** runs (`ci`, `msrv`, `no-std`)"* when it is four, and the test name
`expected_push_workflow_names_matches_the_real_five_files_shape`. Both went stale when
`published-identity.yml` landed in `0.30.2`. **They are the architect's debt, named here so they
are not rediscovered**, and fixing them here would mix a correction of mine into a slice of yours.
