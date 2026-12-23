# Philosophy test — RFC 076

**Architect, 2026-12-23**, at the owner's direction on accepting RFC 076: *"Verify carefully it
matches my fundamental philosophy."*

**Result: RFC 076 passes P1, P2, P3 and P4 as written, and failed P5's application in §9.**
Amendment 1 corrects that. The test is recorded whole, including what it cleared, because a test that
only lists failures cannot be audited.

## 1. The philosophy, as the owner states it

- **P1 — clean.** *"I prefer to remove something unused to `#[allow(dead_code)]`. Dead code can harm
  as technical debt in the future."* The principle is **remove, do not suppress**.
- **P2 — safe and secure. P3 — robust. P4 — sophisticated design**: the mechanism is the right one,
  not the one that happens to pass.
- **P5 — APIs and UI/UX such that users are not confused or misled.** *"Very important."*
- **Consequence 1 — P5 ranks by reach.** *"A defect a user can meet by typing a command outranks one
  a maintainer meets while editing a governance file."*
- **Consequence 2 — P1 and P5 collide on disclaimers.** *"Prose that says 'this is not supported'
  does not remove unsupported surface… a doc comment is the documentation analogue of
  `#[allow(dead_code)]`."*

## 2. P1 — pass, and measured rather than asserted

**§8.1 claims RFC 013's two placeholder categories are "not the `#[allow(dead_code)]` shape". The
claim is true, and stronger than it was stated.**

- **There is not one `#[allow(dead_code)]` in the entire workspace** — `crates/` and `xtask/`
  together. P1 is not aspirational in this repository; it is already absolute.
- **The two fields are genuinely read**, on four paths: the aggregate's `.passed()`, the per-fixture
  print, the summary's `record`, and the summary's `print`. They need no suppression because the
  compiler does not consider them dead either.

**The 37 unenforced fixtures are not "unused surface" under P1.** They are used — by the command the
architect runs, and by the corpus README's standing instruction. P1 asks for the removal of what
nothing uses, not of what no *gate* uses.

**One P1 point against the RFC, accepted and not evaded:** Amendment 1 adds a reporting form rather
than removing anything, so it grows the surface slightly. It is justified because the thing added is
a *statement of a gap*, which is the opposite of a suppression.

## 3. P2 and P3 — the reason §9 had to flip

**P2.** A consumer acting on a returned solution that is infeasible beyond tolerance is a safety
matter, not a documentation matter. The nearly-parallel boundary is disclosed and the kernels report
`NotConverged` rather than claiming an exactness they did not compute, so the product is honest
today. **What P2 asks is that the boundary not move silently.**

**P3.** §9 as written left the pin enforced **only when a person remembers to run the suite**. That
is the weakest possible form of a mechanism, and it is the form this project has been systematically
replacing all week. **This is where the RFC failed**, and Amendment 1 is the repair.

## 4. P4 — pass on the core mechanism

**Pinning the failing ids as a set, not the count, is the right mechanism.** A count of five is
satisfied by five *different* fixtures failing; the ids are the fact and the count is a lossy summary
of it. **Refusing an unexpected pass as well as a new failure** is likewise correct: it forces a
kernel improvement to narrow the pin deliberately, under review, instead of drifting.

**The alternative was considered and is refused**: filing the five as a defect to fix. The threshold
is a conditioning limit of the geometry — the active-set system's smallest singular value scales with
the angle — so filing it would schedule work against mathematics rather than against a mistake.

## 5. P5 — where the RFC failed, and the correction

**§9's claimed cost was false.** It held that making expected failures part of the green path
*"invites reading a green `check` as 'the adversarial geometry works'"*. That assumed a bare `PASS`.
**This project already states qualifications in the gate line** — `review-evidence` prints
`PASS (2 near-miss)` today — so `PASS (5 pinned expected failures)` tells the reader precisely what a
green run covers.

**And §9 had the defect it was guarding against.** Under it, a maintainer running `cargo xtask check`
learns **nothing at all** about the adversarial boundary. **Silence is a worse P5 outcome than a
stated qualification**, and the RFC had ranked them the wrong way round.

**Consequence 1 was misapplied, and this is the precise error.** §9 invoked P5 to defeat a P3
concern. But both options are **maintainer-facing** — a contributor running a gate command, not a
user typing a product command — so the reach consequence is **silent between them** and cannot serve
as a tiebreak. **Invoking P5 at a reach where P5 does not rank is how the wrong answer got a
philosophical justification.** With the false cost removed and the reach argument withdrawn,
robustness decides.

## 6. Consequence 2 — tested, and the RFC is on the right side of it

**Is the user guide's disclosure of the nearly-parallel limit "prose that says this is not
supported"?** No, and the distinction matters.

- Dead code can be **removed**; a conditioning limit of a geometry cannot. There is no "unsupported
  surface" to delete short of refusing to solve nearly-parallel problems, which would be worse for
  users than solving them and reporting `NotConverged`.
- So **disclosing the limit is correct**, and is not the documentation analogue of
  `#[allow(dead_code)]`.

**But the RFC's own §3 identifies the real Consequence-2 instance, and is right about it:** the
disclosure is **qualitative** — *"the fixtures fail"*, with no count — while the fact is
**quantitative**. Prose doing a mechanism's job is exactly the shape the owner's consequence warns
about, and §4 replaces it with a mechanism. **That is the RFC earning its existence.**

## 7. Verdict

**RFC 076 as accepted, with Amendment 1, matches the philosophy.** Without Amendment 1 it did not:
§9's recommendation failed P3, misapplied Consequence 1, and chose silence over a stated
qualification, which P5 ranks the other way.

**The cost accepted in writing:** 12 seconds added to every `cargo xtask check` run, measured
against the smoke suite's 1 second. The owner has not been asked to approve that separately because
§9 was already theirs to decide and the recommendation now reads *should*, with the price stated
in both the RFC and here.
