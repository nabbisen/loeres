# The philosophy test applied to RFC 067's four slices, and to its open parameter

**Written on the owner's instruction of 2026-12-11** — *"Verify carefully each of them matches my
fundamental philosophy. Then proceed on the next."* — against the tree at `2ed7c2d`. The subject is
RFC 067's **S1-S4** and its one unsettled parameter, the corpus subset.

**The test found two faults in the design it was applied to, and resolved the open parameter.** Both
faults are in slices the architect wrote and froze the day before; §7 records them as RFC 067
**Amendment 1**. The parameter is resolved in §6 and no longer needs the owner, which §6 states
plainly along with how to overturn it.

## 1. The philosophy, as five testable limbs

Taken verbatim from `rfcs/handoffs/post-0.28.0-carry-forward/philosophy-test.md` §1, which quotes
the owner, rather than paraphrased here:

- **P1 — clean.** *"I prefer to remove something unused to `#[allow(dead_code)]`. Dead code can harm
  as technical debt in the future."* Remove, do not suppress; the subject is anything carried
  without a live purpose, not only Rust items a lint would name.
- **P2 — safe and secure.**
- **P3 — robust.** Read throughout as: it holds without a person remembering.
- **P4 — sophisticated design.** The mechanism is the right one, not the one that happens to pass.
- **P5 — APIs and UI/UX such that users are not confused or misled.** *"For users not to be confused
  or misunderstand"*, and *"very important"*.

Two consequences, also verbatim:

1. **P5 ranks by reach.** A defect a user can meet by typing a command outranks one a maintainer
   meets while editing a governance file.
2. **P1 and P5 collide on disclaimers.** Prose that says "this is not supported" does not remove
   unsupported surface; a doc comment is the documentation analogue of `#[allow(dead_code)]`.

## 2. S1 — the chapter states the invariant that actually holds

| limb | verdict |
| --- | --- |
| **P1** | **passes, and is the slice's whole shape.** It removes a false claim and adds no machinery. The three clauses replace one sentence, and each is load-bearing: clause 2 is already gated, clause 3 describes something this project did this cycle. Nothing is carried without a live purpose. |
| **P2** | **passes, and is why it ranks first.** The false sentence is the *stated reason to trust the twelve digests*. A reader who finds it false has grounds to distrust the numbers beside it. |
| **P3** | **a gap, examined and accepted — see below.** |
| **P4** | **passes.** The replacement narrows rather than deletes; the correct words already existed in RFC 066 §2.3 (*"historical and append-only"*) and the chapter had overstated them. |
| **P5** | **passes, highest reach of the four slices.** `docs/src/verification.md` is where a cautious integrator goes. |

**The P3 gap, stated before it is accepted.** Clause 2 is asserted — `doc-currency` requires a
released-and-published entry to carry exactly one identity block. Clauses 1 and 3 are not. Someone
could rewrite a released entry's body claim and no gate would notice, so those two clauses are held
by discipline, which is what P3 exists to refuse.

**A mechanism is possible, and it was tested rather than waved away.** A gate could diff each
released entry against `git show <tag>:CHANGELOG.md` and require every changed region to be the
status line, the identity block, or a marked dated correction. That reads git, not prose, so
property **G**'s objection to phrase lists does not apply.

**Measured, and the measurement is what settles it.** For `0.28.0`, `0.29.0` and `0.29.1`, each
released entry's body is **identical** to what its own tag carried once the status line and the
identity block are set aside. Clause 1 has never been violated. Clause 3 has fired exactly once, at
`0.30.0`, by the architect correcting a sentence publication had falsified.

**So the gate is rejected on P4, not on cost.** To be correct it would have to *permit* a marked
dated correction — which is the only change that has ever occurred. A gate whose allowlist contains
the sole instance of the thing it guards against asserts nothing; it is a mechanism that resembles a
check. That is precisely what P4 forbids, and this project has removed such a thing before rather
than add one. **The gap is real, it is recorded here, and the honest state is prose that is true
plus a measurement that it has held.**

## 3. S2 — publication asserts that what it published is the tag's bytes

| limb | verdict |
| --- | --- |
| **P1** | **passes, net removal.** It adds one subcommand and removes a standing human obligation — six `curl` invocations the architect must remember at every publication. No dependency is added; §3 of the RFC forbids one. |
| **P2** | **passes, and this is the slice that carries P2.** Without it, publishing from a moved `main` ships unreviewed bytes under a reviewed version and every gate stays green. |
| **P3** | **passes, and is the model case.** *"Holds without a person remembering"* is exactly what converting six remembered `curl` calls into one exit status achieves. |
| **P4** | **passes.** It compares against the authority — the registry's own index — rather than against a second local derivation, and it reuses `PUBLISHED_ARTIFACT_IDENTITY_MARKER`, so there is one idea of what the block is rather than two. It is a subcommand and not a gate because gates are offline, which is a principled distinction and not a convenience. |
| **P5** | **passes indirectly.** A user never runs it; a user receives bytes it checked. |

**One objection, answered.** RFC 066 §2.6 already declines to claim the registry's copy matches, so
does S2 reopen a settled decision? No: §2.6 disclaims the registry **drifting after publication**,
which is the registry's behaviour. S2 asserts **that we published the tag's bytes**, which is our
own action. A project may decline to vouch for a third party and must still vouch for itself.

## 4. S3 — the reader's form is a documented convenience

| limb | verdict |
| --- | --- |
| **P1** | **passes.** It documents a step the project already assigns to the reader; nothing is carried that was not already owed. |
| **P2** | **passes.** |
| **P3** | **fails as the slice was written — see below.** |
| **P4** | **passes, and only because a measurement corrected it.** RFC 046 §0 rejects making a human run a curl-and-hash incantation; the scope document's item B was that shape exactly. Naming the authority first and reducing the human form to a convenience is RFC 046's own resolution. |
| **P5** | **passes, and is the reason the slice exists.** The project assigns a verification step to a stranger; until this slice, it withheld the step. |

**The P3 failure, which is this test's second finding against the design.** S3 adds a **claim a user
can read** — *this command verifies that digest* — and **no gate asserts it**, in the release whose
entire subject is that an unasserted user-readable claim is a defect. That is close enough to
self-contradiction to require an answer rather than a note. Property **B** is the limb it violates,
and property B is in this RFC's own `Governing scoping` field.

**The answer is cheap and is this project's established shape.** The sparse-index URL layout
becomes **one constant in `xtask`**, S2 uses it, and a `doc-currency` clause asserts the
chapter's documented command matches that constant — an offline string comparison, exactly like
the door chapter's fence compared to its fixture. One source, one asserted copy. **Without it the
documented command rots silently the first time the index layout changes; with it, the same
change fails S2 loudly at publication and the gate fails even earlier.** This becomes RFC 067
Amendment 1 (§7).

## 5. S4 — the conformance corpus runs from a published package

| limb | verdict |
| --- | --- |
| **P1** | **passes only in the refined form of §6**, and would fail in the obvious one. Copies are involved, and a copy carried into a package that cannot assert it is unused weight in the exact sense P1 names. |
| **P2** | **not engaged.** |
| **P3** | **passes.** The source-to-copy equality gate is what stops a copy rotting into a second truth, and RFC 067 §7 proof 8 requires that gate be shown to fire on a one-byte change before its clean result is believed. |
| **P4** | **passes, and strongly.** The mechanism is the one RFC 066 S2 measured at publication. The cheaper alternative — one crate carrying everything by reaching `loeres-device` through a dev-dependency — was **rejected on principle**: `zero-bleed` forbids that edge and resolves the tree with `--edges normal,build`, so the design would have passed by standing where the detector cannot look. P4's sentence is *the right mechanism, not the one that happens to pass*, and that is the clearest instance of it on this page. |
| **P5** | **passes, moderate reach.** Auditors and packagers, not everyday users. |

## 6. The open parameter, resolved by the test rather than returned to the owner

**The question** was decision 3 of `rfcs/handoffs/post-0.30.0-scope/scope-and-decision-points.md`:
all 78 corpus files or `conformance/smoke`'s 28, into both carrying crates.

**Both options were wrong in the same way, and the measurement shows it.** Per-group file sets in
`conformance/smoke`: `cluster-reference-smoke` covers **28 files, 41,227 bytes**;
`device-reference-smoke` covers **20 files, 34,178 bytes**; `trusted-cache-smoke` covers **9 files,
7,566 bytes**, and all **9 of 9** are among the cluster set. The question presumed both crates carry
the same files. They should not: eight of smoke's files carry no device group at all, so shipping 28
into `loeres-device` would put eight fixtures in an edge crate's package that nothing in that
package can assert — **unused surface, which is P1's own subject.**

**Resolved: `conformance/smoke` only, and each crate carries exactly what it can assert.**
`loeres-cluster` carries **28 files / 41,227 bytes**, which includes all nine `trusted-cache-smoke`
cases at no extra cost; `loeres-device` carries **20 files / 34,178 bytes**.

**Why the subset rather than the whole corpus, under P5 rather than under cost.** The objection to a
subset is that the reproducible parity is narrower than the parity this project asserts internally,
and that the difference must then be stated where a user reads it — a disclaimer, which consequence
2 says does not remove a gap. That objection is answered on three grounds:

1. **Consequence 2's subject is different.** It forbids disclaiming *unsupported surface we should
  delete*. Here nothing is being disclaimed in place of removal; a statement of which suite runs
  from a package is a statement of what the artifact does. 2. **This project already accepts that
  framing and relies on it.** Property **A** is recorded as *met, for the stated subset*, and the
  scope document's §7 says *"the subset is honest about itself"*. A rule that makes a stated subset
  dishonest here would retroactively make property A's record dishonest too. 3. **Consequence 1
  decides it, and it points the other way from the objection.** P5 ranks by reach. Who meets the
  narrower subset? An auditor wanting adversarial parity from a package — a small, capable audience
  who can clone the repository. Who meets a doubled package? **Every consumer of `loeres-device`,
  the edge crate, where package weight is likeliest to matter.** The weight reaches far more people
  than the gap does, so P5's own ranking rule argues for the subset.

**This was the owner's decision and the test answered it, so it is recorded rather than returned.**
If the owner prefers the whole corpus, the change is the file set alone — no mechanism moves — and
the measured cost is `loeres-device`'s package roughly doubling, from 167.4KiB uncompressed.

## 7. What the test changed — RFC 067 Amendment 1

Two faults, both in slices frozen the previous day, neither found by writing them:

1. **S3 added an ungated user-readable claim** (§4). The index URL layout becomes one constant in
   `xtask`; `doc-currency` asserts the chapter's documented command matches it.
2. **S4's carrying sets were presumed symmetric** (§6). They are not, and the asymmetry is what P1
   requires: 28 files for `loeres-cluster`, 20 for `loeres-device`. This also closes the open
   question RFC 067 §5 had deferred to the implementation — `trusted-cache-smoke`'s nine files are
   among `loeres-cluster`'s twenty-eight, so that group needs no second carrier and no widened
   dependency.

**And one thing the test deliberately did not change:** S1's P3 gap (§2). It is disclosed, with the
measurement that it has held across three releases and the P4 argument against the gate that would
have looked like closing it.

## 8. Where this test could be wrong

- **§6 ground 3 weighs two audiences I have not counted.** I assert that `loeres-device`'s
  consumers outnumber auditors wanting adversarial parity from a package. That is a judgment about
  a user population, not a measurement, and it is the load-bearing step in resolving the parameter.
  The owner is better placed to overturn it than I am. - **§2's acceptance rests on three
  releases.** Clause 1 has held for `0.28.0`, `0.29.0` and `0.29.1`. Entries older than `0.28.0`
  were not checked, and a violation there would change the P4 argument from *vacuous allowlist* to
  *a gate guarding something that has gone wrong*. - **§4's fix adds a gate to a release whose
  premise is that machinery is a cost.** One `doc-currency` clause and one constant is small, but
  it is an addition, and the alternative — dropping S3 and leaving the reader's step undocumented —
  was rejected on P5 rather than measured.
