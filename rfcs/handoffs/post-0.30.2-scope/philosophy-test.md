# Philosophy test — candidate 2's disposition

**Architect, 2026-12-13.** Written because the owner withheld acceptance pending this test. The
philosophy is quoted from `rfcs/handoffs/post-0.28.0-carry-forward/philosophy-test.md` §1 verbatim,
not paraphrased. **The test changed the recommendation**; §8 states how.

## 1. What is being tested

The disposition of candidate 2 — the absence of any gate asserting that tracked markdown holds no
unresolved placeholder, after two `{B}` tokens leaked from a generation script into
`rfcs/README.md` during `0.27.1` and passed 21 PASS and CI.

My recommendation at `rfcs/handoffs/post-0.30.2-scope/scope-and-decision-points.md` §10.4 was **a
register row with a trigger**. That is what this document tests.

## 2. P1 — clean

> *"I prefer to remove something unused to `#[allow(dead_code)]`. Dead code can harm as technical
> debt in the future."* The principle is **remove, do not suppress**; its subject is **anything
> carried without a live purpose**, not only Rust items a lint would name.

**The subject clause is decisive, and it is the clause I had not applied.** A register row is a
thing carried. Its live purpose is to name the condition under which an item returns. So the P1
test of a row is: **can its condition be observed?**

For candidate 2 the honest answer is **no**. The condition would be *"a second instance occurs"*,
and the whole premise of the item is that **no gate looks** — the first instance passed 21 PASS and
CI precisely because nothing observes it. A row whose condition can only be met by a person
noticing is a row carried without a live purpose. Under P1 that is not a control; it is the
documentation analogue the owner's second consequence names.

**And P1 asks what removal would mean here.** Not removing the gate — there is none. The thing with
no live purpose is **the item itself**:

- the instance was fixed during `0.27.1`;
- **0** live instances exist, measured across the tree;
- **0** files from `rfcs/` or `docs/` ship in any package, measured with `cargo package --list`, so
  no user could ever meet it;
- the one markdown file that does ship, the root `README.md`, holds **0** brace tokens and has its
  most substitution-prone region asserted against **compiled, tested** code.

So nothing is owed. A row would record an obligation that does not exist, which is a false claim in
a tracked document — the condition P5 exists to prevent, in a governance file rather than an API.

## 3. P2 — safe and secure

**Neutral, and tested rather than assumed.** An unsubstituted placeholder is a legibility defect,
not a vulnerability: it cannot execute, cannot widen a trust boundary, and the documents it reached
are not inputs to any build. The one zone where a document is machine-read is the README-to-example
match, and that comparison is of text to compiled source, so a corrupted README fails the gate
rather than propagating.

## 4. P3 — robust

Read as: **it holds without a person remembering.**

**The register mechanism itself passes.** RFC 068 §7, as narrowed by Amendment 2, makes a row
survive a cycle only if the register and the newest scope document are both edited for it, row by
row, and `doc-currency` asserts that — proved to fire today on both halves, naming `D7` and `D8`.
So rows do not rot silently.

**The proposed row fails anyway**, for the §2 reason: the mechanism reliably prompts a human to
re-read a condition that no mechanism can evaluate. P3 is satisfied about the *bookkeeping* and
unsatisfied about the *thing booked*.

**One residual genuinely fails P3 and belongs on the record.** The root cause was not braces; it
was **interpolating into tracked prose**. The safe form is literal text, and where interpolation is
unavoidable, an assertion that the substitution applied — the pattern used throughout this cycle,
where every edit asserts its anchor matched exactly once. That is a **practice**, and a practice is
by definition what P3 distrusts. No gate can assert it, because a gate that read generation scripts
would be reading intent. **Recorded as a known weakness, not a controlled item**, because calling
it controlled would repeat the error §2 identifies.

## 5. P4 — sophisticated design

Read as: **the mechanism is the right one, not the one that happens to pass.**

**The right mechanism already exists and is stronger than the one proposed.** The shipped README's
generated region must byte-match a marked region of `examples/device-mpc-step/src/main.rs`, which
is compiled and tested. A placeholder leaked there either fails the match or fails to compile. A
brace-shape rule beside it would be a second, weaker check of a different kind — the mechanism that
happens to pass.

**P4 also rejects the row.** Deferral is the right instrument for work that is owed and not yet
affordable. It is the wrong instrument for a matter that is finished, and using it as a filing
cabinet for anything once mentioned is how a register becomes an accumulating ledger of permanent
exemptions.

**A measurement, with its limit stated.** The register has gone 13 → 14 → 15 rows and **no id has
ever been removed**. That is true and nearly **vacuous**: the register was created 2026-12-12, one
day before this test. It is evidence of a *risk worth naming*, not of a trend, and presenting one
day as a trend would be the error this project has already paid for.

## 6. P5 — users are not confused or misled

**Passes, and by the widest margin of any limb.** Reach is zero: no user can receive the document
the defect appeared in. The document every user does receive is clean and partly machine-asserted.
Closing the item changes nothing a user can see, because there is nothing a user can see.

## 7. The two consequences

**Consequence 1 — P5 ranks by reach.** *"A defect a user can meet by typing a command outranks one
a maintainer meets while editing a governance file."* This defect is **exactly** the second kind,
named almost literally: a maintainer met it while reading a governance index. It ranks last, and
§10.2's three options all spend more than the rank warrants.

**Consequence 2 — P1 and P5 collide on disclaimers.** *"Prose that says 'this is not supported'
does not remove unsupported surface... a doc comment is the documentation analogue of
`#[allow(dead_code)]` — it suppresses the warning to a reader who reads it, and leaves the thing in
place for everyone else."*

**This is the clause that condemns my recommendation.** A register row saying *"we know a
placeholder could leak and are not gating it"* suppresses the concern for whoever reads the
register and leaves the exposure exactly as it was for everyone else. The only thing that
distinguishes it from a disclaimer is that it carries a trigger — and §2 shows this row's trigger
cannot be observed, which removes the distinction.

**Where the collision does not apply:** no unsupported *surface* exists to be left in place.
Nothing is carried in the product. That is why the answer is closure rather than construction.

## 8. Verdict — the test changed the recommendation

**My §10.4 recommendation does not pass. Candidate 2 should be closed, not deferred.**

| limb | verdict on a register row |
| --- | --- |
| P1 | **fails** — a row whose condition cannot be observed is carried without live purpose |
| P2 | neutral |
| P3 | **fails** — the bookkeeping holds; the thing booked cannot be evaluated by any mechanism |
| P4 | **fails** — the right mechanism exists and is stronger; deferral is the wrong instrument for a finished matter |
| P5 | passes, at zero reach |
| Consequence 2 | **fails** — a trigger that cannot fire makes the row a disclaimer |

**The disposition that passes:** record candidate 2 as **closed** — defect fixed, zero live
instances, zero reach, the high-reach zone already covered by a stronger mechanism — with the
reasoning in the scope document, which is tracked and gated. Closing is not deferring, so register
rule 1 is not engaged: rule 1 forbids deferring work by prose alone, and this is not deferred work.

**What is owed instead, and it is smaller than a gate:** the §4 residual, stated as a known
weakness. The root cause is interpolation into tracked prose; the safe form is literal text, or an
asserted substitution. It is a practice, it is P3-weak, and saying so plainly is the honest
alternative to filing it somewhere that implies control.

## 9. What this test cost, and what it caught

It reversed a recommendation I had already committed twice — once in the scope document's §8 and
again, with a better reason, in §10.4. Both were wrong in the same way: they treated *deferral* as
the conservative choice. Under P1 and the owner's second consequence, **deferral is not the
conservative choice**; it is a carried thing that must justify itself, and a finished matter cannot.
