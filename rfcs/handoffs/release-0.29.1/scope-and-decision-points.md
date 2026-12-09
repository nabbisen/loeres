# `0.29.1` — scope and decision points

**Status.** Architect scope, 2026-12-09. **Nothing here is authorized.** Written after the owner
rejected the architect's framing that the next artifact was an RFC with no release scope and no
schedule.

## 0. The correction this document exists because of

Asked whether it was time to scope `0.30`, the architect answered *no* — that nothing designed was
waiting, so the next artifact was an RFC rather than a release scope. **That was wrong in two ways,
and the owner named the first one: an RFC with no release to land in and no schedule is design with
no delivery.** Scheduling delivery is the architect's role; separating the two left the half the
architect owns empty and handed back a design task with no container.

**The precedent refutes the framing outright.** Measured:
`rfcs/handoffs/release-0.28.0/scope-and-decision-points.md` was created **2026-12-05** (`53ca743`);
RFC 064 was accepted **2026-12-07** (`e750cde`), **two days later**. The release scope came first
and the RFC was designed *inside* the cycle it would ship in. That is this project's actual order of
work, and the architect inverted it.

**The second error was narrowing the input.** The *no* rested on the carry-forward pile being thin.
A release scope is not limited to carried-forward findings; `rfcs/destination-sequence.md` and RFC
047's properties are the standing source of work, and reading them is what found the gap in §2.
A thin carry-forward pile is not an empty project.

## 1. The version is `0.29.1`, not `0.30.0` — and what would change that

**Measured against `docs/src/development.md:365-397`'s own table.** Every item below adds a gate or
edits documentation; `xtask` is `publish = false`, so **no published API moves**. That table's first
row — *"fixes a defect, or only measures or documents → the patch already on `main` → nobody bumps;
the placeholder was right"* — puts this release at the placeholder `main` already carries: **`0.29.1`**.

`0.25.2` is the precedent: a release that *"changes no library code at all"* and shipped as a patch.

**It becomes `0.30.0` only if the owner adds functionality a caller can call** — Phase IV or Phase
VI work would do it, and §4 argues against pulling either in. **The version follows the content; it
is not chosen.** Naming the next release `0.30` in advance would be the same mistake as copying a
previous cut's §6: deciding an outcome before measuring what forces it.

## 2. Item 1 — the printed output is the one claim in property B with no gate

**RFC 047 property B:** *"Every claim a user can read is asserted by a gate — the install command,
the version pin, the usage snippet, **the printed output**, the supported scope."*

**Measured.** `check_door_contract` in `xtask/src/checks/doc_currency.rs` extends exactly three
check sets: `door_install_findings`, `door_config_defaults_findings`, `door_exit_status_findings`.
**None reads `docs/src/cli.md`'s printed-output block.** Corroborated by searching the whole
repository outside `target/`: the string `0.500000` — which that block prints — appears in **no**
`.rs` or `.toml` file, and nothing in `xtask/` reads `step_scale = ` or `max_constraint_violation`
from the chapter.

**So property B's own enumeration has five items and four gates.** The missing one is the most
concrete thing a stranger reads: the ten lines the door actually prints.

**This is not theoretical — it is a manual step.** The architect ran that comparison **four times
today**: `0.28.0`'s published install, `0.29.0`'s local install, `0.29.0`'s published install, and
the registry probe. Each time by hand, each time 10 of 10 lines by `diff`. If a `[config]` default,
a format string or the iteration count drifts, **the book lies to a user and nothing catches it
except the architect remembering to look.** That is exactly the dependency property B exists to
remove.

**It needs an RFC**, written inside this cycle as RFC 064 was: it adds a gate, and gates in this
project come from RFCs (052, 062, 063, 064 I6). The RFC's job is to settle one design question.

**The design question, with the costs the RFC must weigh.**

- **(a) Run the built binary in the gate and `diff` its output against the chapter's fence.**
  *Benefit:* asserts the real artifact's real output — no second implementation to drift.
  *Cost:* `cargo xtask check` must build and execute a binary, which it does not do today;
  `release-gate` already builds, so the cheaper placement may be there rather than in `check`. That
  is a capability decision, not a detail, and the RFC must make it.
- **(b) Have the gate recompute the solve and format it, comparing to the fence.**
  *Cost:* **rejected on sight** — it duplicates the door's formatting in `xtask`, which is a
  resemblance check, the thing RFC 047 §3.1 forbids and the reason `loeres_cli::contract` exists.
- **(c) Expose the door's formatting through `contract` and have the gate call it.**
  *Cost:* widens the published surface `0.29.0` just narrowed, for a gate's convenience — the exact
  trade `0.29.0` item A rejected. Named so the RFC rejects it on the record rather than by silence.

**The architect's lean is (a), placed in `release-gate`**, but the RFC decides it, not this scope.

## 3. Item 2 — the carry-forward, as fill and nothing more

Cheap, no user reach, and included only because the release exists anyway:

- **Close item D by measurement.** `0.29.0` shipped item A, so `loeres-cli` offers no supported
  library API and `docs/specs/loeres-external-design-v1.md`'s ED-001 *"five public crates"* should
  now be plainly correct. **Measure, then confirm no edit is needed** — do not edit pre-emptively,
  and record the measurement so the question stops recurring.
- **`docs/src/development.md:166`** is 87 characters where its paragraph wraps at 75–79 (review
  `158` §4). Cosmetic.

**Explicitly not fill:** `device-size-reference`'s missing test target (§6.5 of the `0.29.0` scope —
`publish = false`, outside the main workspace, no gate sees it) and the apex-field content gap
(deliberately reworded rather than enforced, per authorized decision 3). Both stay recorded and
unscheduled.

## 4. Not in scope — Phase IV and Phase V

`rfcs/destination-sequence.md` closes with its own assessment: *"Phases IV and V are the expensive
half and the half with standing obligations."* Phase IV carries property **C** — *"the published
artifact is the reviewed deliverable, and the identity anchor covers what users receive, not only
what this project archives"* — which is precisely RFC 028's limit: the anchor is `git archive` of
the source tree, not the `.crate` files `cargo install` downloads.

**That gap is real and the architect met it today**, verifying the published artifact by hand and
recording in review `157` that no gate here can assert it. **It is still the wrong thing to pull
into a patch release.** It needs its own cycle, its own RFC, and the owner's deliberate
authorization — not inclusion as a third bullet. Item 1 is the cheap half of the same idea and does
not depend on it.

## 5. Reviewed against the philosophy

- **P5 — users must not be confused or misled.** **Item 1 is the only item that serves it, and it
  serves it directly:** the printed output is what a stranger compares their own run against. Item 2
  serves it not at all, and is labelled fill rather than dressed up.
- **P1 — remove, do not suppress.** Item 1 removes a *manual* step rather than documenting it. Item
  2's first half removes a recurring question by measuring it closed.
- **P3 — robust.** Item 1 converts "the architect remembers to run a `diff`" into a gate. A check
  that exists only in a person's habit is the weakest form of the vacuous-assertion class `0.29.0`
  item B was about.
- **P4 — sophisticated design.** The whole content of item 1's RFC. Option (b) and option (c) are
  both the wrong mechanism, and both are named so they are rejected explicitly.
- **P2 — safe and secure.** **Not engaged by anything in this scope.** Stated so the scope claims no
  security benefit it does not have. The nearest real P2 work is Phase IV's trust-root question,
  which §4 keeps out.

**Honest summary: this is a small release with one item that matters.** It is worth cutting because
the item it carries removes a manual verification from every future release, not because the pile
was due.

## 6. Decisions, the owner's

1. **Authorize item 1 and its RFC?** If no, there is no release: item 2 alone does not justify a cut
   and should wait to ride along with whatever comes next.
2. **Item 2's inclusion** — fill, or leave both out and keep the release to one item. The architect
   leans to including the item-D closure (it ends a recurring question) and dropping the nit.
3. **Phase IV** — not now, per §4, or now anyway. If now, this stops being `0.29.1` and the scope is
   rewritten; the roadmap's own words are *"the expensive half."*

## 7. Schedule, which is the architect's to propose

1. **RFC** for item 1 — architect writes; owner authorizes acceptance. It settles the design
   question in §2 and names its own gate.
2. **Implementation handoff** → dev team → architect review, as `0.29.0`'s items ran.
3. **Cut plan**, with §6 **derived** again rather than copied from `0.29.0`'s — review `158` and the
   `0.29.0` plan both say one use proves little, and the enumeration is to be re-run, not trusted.
4. **Cut, then publication** — authorized separately, as always.

**Item 1's RFC does not start until decision 1 is answered**, so that this document does not repeat
the error in §0 by producing a design with no scheduled delivery.
