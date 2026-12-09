# `0.29.1` — the five recommendations tested against the philosophy

**Status.** Architect self-review, 2026-12-10. Written because the owner asked whether **each**
recommendation in §8 of `rfcs/handoffs/release-0.29.1/scope-and-decision-points.md` matches the
fundamental philosophy. **Result: two hold, three change, and one of the two that hold had the
wrong reason.**

## 0. The limbs, and the method

The philosophy as the owner states it: *"finally clean, safe and secure, and robust and
sophisticated design"*, with APIs and UI/UX *"for users not to be confused or misunderstand"* also
very important.

| | limb | operative test |
| --- | --- | --- |
| **P1** | clean | remove rather than suppress; added machinery is a cost, not a neutral |
| **P2** | safe and secure | what is actually exposed, measured — not what sounds exposed |
| **P3** | robust | does it hold without a person remembering |
| **P4** | sophisticated design | the right mechanism, not a resembling one |
| **P5** | users not confused or misled | **ranks by reach** |

**Method, chosen because the last two attempts failed the other way.** The
`post-0.28.0-carry-forward` test found four of five positions wrong because the ordering came from
reading a document rather than measuring. §0 of the scope document found four defects of its own,
two of which were *costs asserted without measurement*. So this test **measured every cost a
recommendation rested on before testing it**, and that is where all three changes came from. None
came from re-reading my own prose.

## 1. R1 — authorize item 1 (gate the door's printed output) and its RFC

| limb | verdict |
| --- | --- |
| P5 | **strong.** Widest reach of anything outstanding: every user who runs the door compares what they see against `docs/src/cli.md:61-72`, and nothing stops the two diverging. |
| P1 | **yes.** Removes a manual step rather than documenting one. |
| P3 | **yes.** Converts "the architect remembers to run a `diff`" — four times on 2026-12-09 — into a mechanism. |
| P4 | **yes.** The chapter is the fixture: its problem file exists nowhere else in the repository, so input and expectation have one source and cannot drift. |
| P2 | not engaged. |

**HOLDS, unchanged.** Four limbs positive, one not engaged.

## 2. R2 — placement: `release-gate` rather than `check`

**CHANGED. The recommendation was wrong, and so was the question.**

The measurement was meant to price the two options. `xtask/src/checks/basic.rs:7` runs `cargo check
--workspace --all-features`, which performs no codegen, so running the door inside `check` is a
real build. `xtask/src/checks/release_gate.rs:93` runs `cargo +stable test --workspace
--all-features`, which already builds bin targets, so there the marginal cost is ~zero. That
priced my recommendation correctly — and then found that **both options were the wrong mechanism.**

**`crates/loeres-cli/tests/exit_statuses.rs:30` already runs the real binary**, via
`env!("CARGO_BIN_EXE_loeres")`. The door's own crate already has the idiomatic mechanism for
asserting the door's behaviour, with the binary path supplied by cargo.

| limb | the posed options (`check` / `release-gate`) | an integration test beside `exit_statuses.rs` |
| --- | --- | --- |
| P1 | a new gate, a 22nd summary line, new machinery in `xtask` | **no new gate, no summary line, no new machinery** |
| P3 | `check`: every run. `release-gate`: **unasserted between releases** — drift found at cut time | **every `cargo test`, every CI run, and `release-gate`** — strictly better than my recommendation |
| P4 | `xtask` reaches across into another crate's observable behaviour | **the mechanism already used for exactly this**, in the same crate |
| P5 | equal — the claim reaches a user only at release, which `release-gate` blocks either way | equal |
| cost | a real build in `check`; ~zero in `release-gate` | **~zero: `cargo test --workspace` already builds the bin** |

**So decision 2 dissolves rather than being answered.** The robustness-versus-build-time trade I
asked the owner to carry was an artifact of my framing: the better mechanism is cheaper *and* more
robust, and it adds nothing to `xtask`. **P1's "added machinery is a cost" is what I had missed** —
I was choosing where to put a gate without asking whether a gate was the right thing.

One consequence to keep: a test is not a reported summary line, so nothing announces it. That is
already this project's pattern for assertions of this kind —
`xtask/src/checks/refusal_vocabulary.rs:5` states it of itself: *"**Not a gate, and not a reported
command.** `#[cfg(test)]`-only"* — and it is how property **D** is asserted today.

## 3. R3 — Phase IV / property C not in this release

**HOLDS — but the reason I gave was wrong, and my statement of the cost was an overstatement.**

The scope document said excluding C leaves the gap *"closed only by the architect remembering to
check by hand"*, and that the reason for excluding it was cycle size. **Measured instead:** the
crates.io index entry for `loeres 0.29.0` carries
`cksum 929ad06ecde5e4078429ec2a1259d1a3e60bf3268232630f86154c77f1e888b2`, which cargo verifies on
download.

So the honest P2 position: **users are not exposed to an unverified artifact.** Transport and
registry integrity are already mechanical, and they do not depend on anyone remembering anything.
What property C adds is **provenance and an independent trust root** — our own anchor over what
users receive, tied to the reviewed deliverable, verifiable without trusting crates.io as the sole
record. Real, and worth a cycle; **not a hole admitting an attacker today.**

| limb | verdict |
| --- | --- |
| P2 | the exposure I implied does not exist. The remaining gap is provenance, not integrity. |
| P3 | unaffected: cargo's verification is mechanical. |
| P5 | not engaged — C's risk was never confusion. |

**HOLDS with a corrected rationale**, which is a stronger basis than the one it replaces. The scope
document's §5 is amended, because *"no P2 content in this release"* read as *"users are exposed"*,
and that is the **blast-radius** error this project has recorded before: a defect stated without
saying what it does **not** reach.

## 4. R4 — item 3 (make property E's map visible) out

**CHANGED to in, with a constraint on placement.**

My reason was that it *"adds a second gated claim to a release whose point is finishing the first"*
— **cycle coherence, which is P4, ranked above P5.** Under a philosophy that calls users not being
confused very important and ranks it by reach, that is inverted. Tested properly:

- **P5, and the asymmetry is the point.** `docs/src/getting-started.md:11-14` already points
  *into* the door for a reader who does not want to write Rust. **Nothing points out of it.** A
  user who outgrows the door reaches `docs/src/cli.md` §6, *"What this door does not do"*, which
  lists limitations and no path onward. The map RFC 047 §3.1 says exists — the keys mapping onto
  `BoxBounds` and `LinearInequalities` — is real, gated, and **invisible to the person it is for.**
- **Verified before recommending the text**, per the rule that an identifier is never typed
  unread: both traits exist, `crates/loeres/src/problem.rs:121` and `:136`.
- **P1.** The claim is a few lines; the assertion is that two named traits remain public, which
  `xtask/src/checks/public_api.rs` already tracks. Small.
- **P4.** Low: it is prose plus a name check, not a mechanism.

**The constraint, which is itself a P5 finding.** The chapter's audience is explicitly someone with
*"no wish to write Rust at all"*. A trait pointer placed inside the door's instructions would
**add** confusion. It belongs at the **end of §6, as an exit** — "if you outgrow this, here is
where the same problem is expressed in Rust" — not among the things a first-time reader must
understand. Recommending the item without that constraint would have been a P5 regression dressed
as a P5 improvement.

## 5. R5 — cadence: ship on the measured rhythm, or write the RFC now and cut when settled

**CHANGED: this was not a recommendation at all.**

§8.5 presented two options with costs and no position. The owner's standing division is that
**making the schedule is the architect's role and authorizing it is theirs** — so offering a bare
pair here, on the one decision that is purely scheduling, failed the role rather than any limb.

**Recommendation: proceed on the measured cadence** (RFC today, review 12-10/11, cut 12-11/12).

- **P3.** This project's expensive cut errors came from **complex** cut plans — `0.26.0` cost a
  tag, `0.27.0`'s §6 omitted six steps. A one-item patch release is the low-risk shape, and
  deferring leaves a known-unasserted claim in the tree longer for no gain.
- **P1.** The "wait for the tree to settle" option has no content now that the RFC has a scheduled
  release to land in; it was attractive mainly as insurance against the error the owner had already
  corrected at the start of this cycle.
- **The reservation stays, narrowed and honest:** nothing here is urgent, because the gated claim
  is **correct today** — the documented optimum was verified exact. The cost of waiting is the
  drift window, not a live defect. If the owner wants the tree to settle, that is a legitimate call
  and this release loses nothing by it; the architect simply should not have left the choice
  unaccompanied by a position.

## 6. Result

| | recommendation | verdict |
| --- | --- | --- |
| R1 | authorize item 1 and its RFC | **holds** |
| R2 | placement in `release-gate` | **wrong mechanism** — an integration test beside `exit_statuses.rs`; decision 2 dissolves |
| R3 | Phase IV not now | **holds, wrong reason** — cargo verifies a registry checksum; the gap is provenance, not integrity, and §5 overstated it |
| R4 | E's visibility out | **inverted** — ranked cycle coherence over user reach; now in, with placement constrained to §6's end |
| R5 | cadence, two bare options | **not a recommendation** — now: proceed on the measured cadence |

**Three of five changed, and all three changes came from measuring a cost I had asserted.** None
came from reading my own reasoning again. The pattern across this cycle and the last is consistent
and worth stating plainly: **the architect's recommendations fail where they were reasoned rather
than measured**, and the philosophy functions as a test only when each limb is checked against a
measurement instead of against the recommendation's own rationale.
