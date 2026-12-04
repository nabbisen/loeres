# RFC 060 - A README That Names An Installable Minor

**Status.** Accepted (design frozen 2026-12-05)

**Author tier.** `architect`.

**Governing scoping.** Authorized by the owner on 2026-12-05 ("Agreed. Authorized."), on the
recommendation in that exchange. The defect was found by running the gate during the `0.26.0` cut
on 2026-12-04 and is recorded in `rfcs/handoffs/release-0.26.0/cut-plan.md` §7.1, together with the
withdrawal of that cut's tag. RFC 047 property **B** — *no claim without a gate* — and property
**G**, which turns **B** on this project's own current-facing documents; this RFC repairs a gate
that enforced the wrong claim.

**Target release: `0.26.0`.** The `0.26.0` tag was created, distributed and then withdrawn on the
owner's instruction (§7.1); this RFC lands **before** the re-tag, so `0.26.0` carries RFCs 058, 059
and 060. Nothing here changes a published crate: the whole change is inside `xtask`, whose
`Cargo.toml:10` is `publish = false`.

**Supersedes RFC 049 §3.1 as to clause 1's source field only.** Everything else in RFC 049 S4 —
clause 2, the failure-message shape, the exempt paths — stands unchanged.

## 1. The defect, measured

The `0.26.0` cut could not complete its post-release commit. Three `doc-currency` assertions form a
chain, each found by running the gate and quoted verbatim:

```text
README VERSION: README.md:25 `loeres-cluster` requires `0.25`, expected the released minor `0.26`
RELEASE TABLE: docs/src/specifications.md's last row is `0.26.0`, but the apex block's last
  reconciled release is `0.25.2`
RELEASE TABLE: CHANGELOG.md marks `0.26.0` released, but docs/src/specifications.md's table has
  no row for it
```

The first fires at `README.md:25`, `:26`, `:29` and `:30` — every requirement site.
`check_readme_requirements` derives `expected_minor` from `last_reconciled`'s `MAJOR.MINOR`
(`doc_currency.rs:1041-1042`). The second requires the release table's last row to equal
`Last reconciled`; the third is its mirror, requiring a row for every version the CHANGELOG marks
released.

**So the chain is forced.** Marking a version released in `CHANGELOG.md` requires a release-table
row, which requires `Last reconciled` to name it, which requires `README.md` to advertise its
minor. For `0.26.0` that minor is not on crates.io, so completing the cut would have told every
reader to write `version = "0.26"` against a registry that has only `0.25.2`.

**This is the first minor since RFC 049 S4 existed.** The last two releases were patches, where the
minor did not move, so clause 1 had never been asked to advance.

## 2. What RFC 049 §3.1 decided, and the case it did not reach

§3.1 is explicit that the README must "always name a minor a user can actually install", and it
rejected `workspace.package.version` for precisely the failure this RFC repairs:

> the moment the workspace bumps to `0.25.0`, it would demand the README advertise `"0.25"`
> **before anything is published at `0.25`**. A user following it would get a resolution failure.
> The gate would be enforcing a wrong instruction.

It then chose `Last reconciled` because "the README always names a minor a user can actually
install". **That inference holds only while *reconciled* implies *installable*.** §3.1 weighed two
candidates and never considered a third, because when it was written released and published always
coincided for every version the predicate could see.

**The premise is not one this project holds.** `CHANGELOG.md` records versions
`released … ; not published to crates.io` — `:1097` is the standing precedent — and
`render_release_notes` prints the count on every release page ("5 releases of this project were
distributed and never published"). Five such releases exist; all predate RFC 049 S4, which is why
the contradiction stayed latent. The owner has now twice declined to publish `0.26.0`, so the
divergence is a normal state rather than an incident.

**This RFC therefore fills a gap rather than reversing a judgement.** §3.1's *goal* — a README
naming an installable minor — is adopted unchanged; only its proxy for "installable" is corrected.

## 3. The change, exactly

**S1. Clause 1's source becomes the newest *published* version.**
`check_readme_requirements`'s `expected_minor` is derived from `newest_published_version`'s result
instead of from the apex block's `Last reconciled` field. The predicate on each requirement site is
otherwise identical: equality against `MAJOR.MINOR`.

`newest_published_version` (`doc_currency.rs:1465-1485`) already computes exactly this value — the
newest `CHANGELOG.md` heading whose status parses as `released` **and** whose publication clause
`is_published` reads as published, maximised over the parsed version triple. It is the value the
release-table paragraph assertion already trusts, so S1 adds **no new parser and no second source
of truth**.

**S2. It is computed once and shared, not called twice.** `newest_published_version` returns
`(Option<String>, Vec<String>)`, where the vector is fail-closed findings `is_published` raised. A
second call would **duplicate those findings** in the report. The value and its findings are
therefore produced at one site and passed to both consumers. `doc_currency.rs:1492`'s own comment
already records the preference for one parser over a second.

**S3. `None` acquires a second meaning, and clause 1 is skipped for both.** Today `None` means the
apex block failed to parse, and clause 1 is skipped so as not to add a derived complaint over an
error `check_apex_currency` already reported. After S1, `None` also means **nothing in
`CHANGELOG.md` is marked published**. Clause 1 is skipped then too: with nothing published there is
no installable minor to name, and asserting any literal would be inventing one. **Clause 2 still
runs in both cases**, exactly as today — it needs no version. The doc comment must state both
meanings, because a reader who knows only the first will misread the skip.

**S4. The failure message stops saying "released".** `the released minor` becomes wording that
names what the value is — the newest published minor — since after S1 a message blaming "the
released minor" would misdescribe its own source and send a reader to the wrong field.

## 4. What must not change

- **Clause 2** — no wildcard requirement in `README.md` or any `crates/*/README.md`. Untouched, and
  it keeps running when clause 1 is skipped.
- **The three release-table assertions** of §1, including the `Last reconciled`/last-row equality.
  They are about which releases the documents are reconciled to, which is a different question from
  what a user can install. Changing them is **not** in scope.
- **`newest_published_version` itself**, and `is_published`'s two accepted literals.
- **`Last reconciled`'s own couplings**: `This tree` must still strictly exceed it, and
  `changelog_marks_released` is still called on it.
- **The root README's link exemption** and the per-crate README exemption from clause 1.

## 5. Proofs required

1. **The real tree passes** with `README.md` at `0.25` while `Last reconciled` is `0.26.0` — the
   state the withdrawn cut could not reach. This is the measurement proving the defect is gone.
2. **Clause 1 still catches a stale README**: with `0.26.0` marked published in a fixture, a README
   at `0.25` is reported, naming the crate and the site.
3. **Clause 1 is skipped, and clause 2 is not**, when nothing is marked published: a wildcard
   requirement in the same fixture is still reported.
4. **The findings are not duplicated**: a fixture whose publication clause is unparseable yields
   that finding exactly **once**, not twice. This is S2's whole point and the one regression a
   careless implementation produces.
5. **A published-but-older version wins over a released-but-unpublished newer one**: with `0.25.2`
   published and `0.26.0` released-not-published, `expected_minor` is `0.25`.

## 6. Non-goals

- **No change to what is published, and no publication.** `docs/src/development.md` reserves
  `cargo publish` to the architect and the owner, run separately from distribution.
- **No new gate**, no new check name, no change to the 20-gate count or the 21 PASS lines.
- **No change to `README.md`'s own content.** It stays at `0.25`, which is correct both before and
  after this RFC. If it must ever move, publication moves it.
- **No rewrite of RFC 049's S1-S3 or its non-goals.**
- **No PSD check** — still the first open item on its own account.

## 7. Risks

- **Functional — Low.** One predicate's input field, inside a crate that is `publish = false`. No
  library code is reachable from this change.
- **Business — Low, and it is the point.** The instruction a user copies becomes one that resolves,
  in the state this project actually occupies rather than only in the state RFC 049 assumed.
- **Operational — Low, with one real gain.** The `0.26.0` re-cut completes its post-release commit
  in one commit without requiring publication, which is what blocked it.
- **Security — Low.** No channel, artifact or trust-root change. Clause 2, which is the
  supply-chain-shaped half of RFC 049 S4, is untouched.

## 8. What I could be wrong about

- **S3's second `None` meaning is a judgement.** A tree with nothing published gets no clause-1
  assertion at all. The alternative — demanding the README name *something* — would mean inventing
  a minor, so I judge the skip correct; but it does mean a brand-new repository's README is
  unchecked by clause 1 until its first publication. The owner may prefer a hard finding there
  instead.
- **I am repairing a predicate I also mis-specified in the plan.** `cut-plan.md` §7 asserted both
  `Last reconciled → 0.26.0` and "`README.md` is not touched", which cannot both hold. The gate
  caught it; the plan did not. That is an argument for this RFC and also a reason to doubt my
  enumeration in §4 — an implementer who finds a fourth coupling should report it rather than
  absorb it.
- **§2 claims §3.1 "never considered" publication.** That is read from §3.1's two bullets and its
  closing sentence. If the owner recalls the third candidate being weighed and rejected, this RFC's
  framing as a gap-filling rather than a reversal is wrong, and its §2 should be rewritten as a
  reversal with that cost stated.
