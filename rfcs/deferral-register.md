# The deferral register

**Every deferral this project makes is controlled from here, against the release schedule.**
Written 2026-12-12 on the owner's instruction, after `0.30.1`: *"All what were deferred or will be
deferred should be controlled with relation to the schedule. When, what trigger or what
condition."*

**Why it exists.** Before this file, deferrals lived in prose in whatever document happened to make
them, with no return date. Three costs were measured rather than supposed:

- `rfcs/handoffs/release-0.28.0/cut-plan.md:534-539` deferred **F23** *"for a future slice"*. F23
  was closed in `0.29.0` by `paragraph_states_newest_published`
  (`xtask/src/checks/doc_currency.rs:2419-2425`), and the note outlived the item by three releases.
  It then misled the `0.30.1` scope for one search before the code refuted it.
- `rfcs/destination-sequence.md:105-111` says *"Recorded for a later scope"*. Two consecutive scope
  documents were that later scope. The first omitted the item entirely and had to be corrected
  after authorization; the second deferred it again.
- A deferral stated only as a reach ranking is never re-measured. `ROADMAP.md`'s `## Next` section
  sat in the residual list at *"reach zero to one reader"* for two cycles while `README.md:114`
  sent every reader to it. The rank was an assumption that no cycle re-took.

## 1. The rules

1. **A deferral is not deferred until it has a row here.** No tracked document may defer work with
   prose alone. Where a document explains a deferral at length, the prose stays and the row is the
   control; the row is what the next cycle reads.
2. **Every row carries a trigger, of exactly one kind**, named in the owner's three words:
   - **`release:`** — *when*. A named release or scope document brings it back.
   - **`event:`** — *what trigger*. A specific occurrence brings it back.
   - **`condition:`** — *what condition*. A measurable predicate brings it back.
3. **Every row carries a closure check**: the command whose result says whether the item is still
   open, so no row can outlive its item the way F23's note did. Where no command can decide it, the
   row says **`judgement at the trigger`** in that column, explicitly rather than by omission.
4. **Every row is re-read at every scope document**, and `Confirmed` records the cycle that last
   did it. Re-reading means running the closure check, not reading the row.
5. **Two cycles without re-confirmation escalates.** A row whose `Confirmed` is two or more cycles
   stale must be **scheduled or retired** in that cycle, not carried a third time. Carrying on cost
   alone is what rule 5 forbids.
6. **A retired row is deleted, not struck through**, with the release that closed it named in the
   `CHANGELOG.md` entry. A register of dead rows is the defect this file exists to prevent (P1).
7. **A row born after the newest scope document froze is cited by a dated in-place amendment to
   that document**, naming the RFC or release that created it. It is not owed a new scope document,
   and it is never exempted: an exemption is prose asserting that a mechanism does not apply, which
   is what this file exists to replace. Added by RFC 068 Amendment 2 after D14 — created by that
   RFC's own Amendment 1, mid-cycle — had no honest home and the mechanism correctly said so.

## 2. Deferred by a named authority

| # | item | why deferred | trigger | closure check | Confirmed |
|---|---|---|---|---|---|
| D1 | **Phase V — the channel.** Distribution through the user's own package manager and trust root. | `rfcs/accepted/047-the-state-worth-aiming-at.md:235` §5 item 2: the binary-identity question. **Answered 2026-12-13 by RFC 069**, which defines a binary's release identity as the triple (RFC 028 source anchor, exact `rustc` version, target triple) bound to a recorded digest. The blocker is no longer the absence of a definition but RFC 069 §4's obligations, of which item 2 is **unmeasured**: reproducibility was measured across build paths (identical digest) and fails across a single `rustc` patch release (different digest *and* size), while the cross-machine axis has not been measured at all. A channel entered now would ship a binary whose identity this project has defined and cannot yet demonstrate. RFC 047 is **not** amended: its §5 item 2 says that RFC supplies no answer, which stays true. | **`condition:`** a cross-machine measurement of the release binary returns **identical** digests under a recipe whose inputs are all named. **The previous trigger fired and was discharged at architect review 174**: the measurement was made and the answer is *negative* — the CI runner produced `d954953…` at 1 476 488 bytes and this machine `b2b1651…` at 1 476 496 bytes, from the same commit, the same `rustc 1.100.1` and the same target triple. The cause is identified, not guessed: the binary carries `GCC: (GNU) 16.2.1 20261122`, this host's C toolchain version from the system CRT objects the linker pulls in, plus a `.note.gnu.build-id`. So the phase is blocked by a build recipe, not by an open question, and the row is replaced rather than removed. **The first candidate recipe has since failed too, at architect review 176**: a musl static build, whose C runtime comes from rustup rather than the host, differs across machines by sixteen bytes — and its `.comment` section is identical everywhere, so the cause is the **host linker's** layout rather than anything written in. Linking with the toolchain's own `rust-lld` would close it, but `-C link-self-contained=+linker` is rejected on stable and this project pins `channel = "stable"`. A pinned build container remains untested and is the owner's decision. | the two digests recorded in this row differ ⇒ still deferred. They are the measurement, so the check is a comparison of recorded facts rather than a search for a sentence — the previous check read RFC 047 for a sentence that will always be there and so could never have closed this row. | post-`0.30.2` |

## 3. Phase work, deferred on sequence

| # | item | why deferred | trigger | closure check | Confirmed |
|---|---|---|---|---|---|
| D2 | **Phase VI — the gates half.** `xtask` is `publish = false`, so running a gate still means cloning. | The only shape that reaches a user adds public surface to a door `0.29.0` deliberately narrowed, and would force a minor. **The measurement this cell demanded has been made.** RFC 068 item A shipped in `0.30.2` and delivered the phase's user-facing goal with **no** new surface: a reader verifies a download with `sha256sum`, `tar` and a documented manifest algorithm, without cloning and without trusting this project. What remains of the gates half is therefore not *"a user cannot check our claims"* but *"an auditor who wants our gate, rather than their own check, must clone"* — and that person can clone. Ranked third of four against the philosophy in `rfcs/handoffs/post-0.30.2-scope/scope-and-decision-points.md` §4, where P1 opposes unwithdrawable surface on a narrowed door and P4 holds that a published gate binary is the mechanism that would work rather than the right one. Deferred a third time, on substance rather than cost. | **`event:`** an auditor or consumer asks to run **this project's** gates or corpus against a published artifact, rather than verifying its identity and running their own tests. That request is the only evidence that the clone requirement actually blocks someone; until it arrives the gap is one this project asserts on their behalf. **The previous trigger — the first scope document after RFC 068 item A ships — fired and was discharged** by that document's §4, so this row would otherwise have been left without a live condition. | `grep -A 2 '^## Phase VI' rfcs/destination-sequence.md \| grep -c 'deferred'` returns `1` ⇒ still deferred. | post-`0.30.2` |
| D3 | **Phase VI — the corpus remainder.** `conformance/smoke`'s 28 fixtures are carried inside `loeres-cluster` and `loeres-device`; the rest of `conformance/` is not. | The owner decided the 28-file subset after `0.30.0` on the stated cost that every consumer downloads whatever is carried. **The figure that decision was given was wrong**: it read *"all 78 files"*, and the tree held **68** at tag `0.30.0` — 28 smoke, 32 adversarial, 7 extended, one `README.md`. The choice was all-or-smoke, which 68 against 78 does not flip, so the decision stands and the figure is corrected here. | **`condition:`** a fixture group is added outside `conformance/smoke/`, or a consumer asks for the extended corpus. Either makes the carried subset's narrowness a new fact rather than the one already disclosed. | `find conformance -type f \| wc -l` returns `68` ⇒ the corpus is unchanged since the decision and the row stands. | post-`0.30.2` |

## 4. Mechanisms deferred, with the escalation rule already engaged

| # | item | why deferred | trigger | closure check | Confirmed |
|---|---|---|---|---|---|
| D4 | **Phase claims live in sentences, so no gate can check them.** Two instances: `governing_scoping_findings` reads **any** phase numeral in a `Governing scoping` field citing `rfcs/destination-sequence.md` as a governing claim, so RFC 067's *"Phase V is not entered"* failed the gate (R4); and a phase's `**State.**` word is checked only for folder consistency, never against its own paragraph (`rfcs/destination-sequence.md:105-111`). | A field format that declares phases in a list rather than in prose would close both; neither closes well alone. Deferred on cost: it touches the sequence file, every `Governing scoping` field across 67 done RFCs, and the two gates that read them, for an audience of two readers. The wrong mechanism is known — reading negation in prose is a phrase blocklist, which property **G** exists to condemn. | **`event:`** a **third** instance of a phase claim a gate cannot check, in any form. **This row is on its second deferral**, so rule 5 applies at the next cycle regardless: it is scheduled or retired then, and cost alone is no longer a sufficient reason. | `judgement at the trigger` — no command can count instances of a class whose detection is the open problem. The register's own escalation, not a check, is what controls this row. | post-`0.30.2` |

## 5. Residuals — reach zero to one reader, each re-measured where a command could do it

None is a correctness defect and all are disclosed where a reader could meet them.

| # | item | trigger | closure check | Confirmed |
|---|---|---|---|---|
| D5 | **probe-B** — `doc-currency`'s door-chapter §7 scan reads `loeres::`-prefixed names only, so a trait named without the prefix is invisible to it. | **`condition:`** the chapter names a door trait without the `loeres::` prefix. | `grep -o 'loeres::[A-Za-z]*' docs/src/cli.md \| wc -l` returns `4`, equal to `DOOR_EXIT_TRAITS`' member count ⇒ every door trait is still prefixed and the scan still sees them all. **Counts occurrences, not lines**: the four names sit on three lines, so `grep -c` returns `3` and would open this row falsely. | post-`0.30.2` |
| D6 | **`DOOR_EXIT_TRAITS` is hand-maintained** (`xtask/src/checks/doc_currency.rs:1110-1122`) — the trait set is a `contract` constant a person edits, asserted in both directions against the chapter but not against the compiler. | **`event:`** a door trait is added or removed. | `grep -c 'DOOR_EXIT_TRAITS' xtask/src/checks/doc_currency.rs` returns `≥2` ⇒ the constant is still the source. | post-`0.30.2` |
| D7 | **The escape clause's absolute-literal and `parent()` blind spots** — `published-metadata`'s rule forbidding a test path resolving outside its package root cannot see two path shapes. Zero instances measured. | **`condition:`** a test file under a publishable crate uses an absolute literal or a `parent()` climb. | `cargo xtask published-metadata` real exit `0` ⇒ no instance exists today; the clause's blindness is unchanged. | post-`0.30.2` |
| D8 | **`device-size-reference` has no runnable test target** — `publish = false`, no `tests/` directory, **0** `#[test]` items. | **`condition:`** the crate gains an assertion worth running, or a release needs a figure from it. | `find device-size-reference -name '*.rs' \| xargs grep -c '#\[test\]'` returns `0` ⇒ unchanged. | post-`0.30.2` |
| D9 | **The `-v<version>` evidence-directory suffix on non-publishing runs** — `release-gate` names its evidence directory `<sha>-v<version>` even when the run is a non-publishing candidate, which reads as a release that happened. | **`condition:`** someone other than the architect reads `.git-exclude/release-evidence/`. The directory is excluded from the repository, so reach is one reader today. | `ls .git-exclude/release-evidence/ \| tail -1` shows the `-v` suffix ⇒ unchanged. | post-`0.30.2` |
| D10 | **`EVIDENCE.md:13`'s publication line** — reads *"**Publication:** not performed or authorized"* inside the evidence directory of a release that **was** published, so the line is now false rather than stale. Reach: the architect, since the directory is under `.git-exclude/`. | **`event:`** the evidence directory becomes readable by anyone but the architect, or a release's evidence is cited outside the repository. | `sed -n '13p' .git-exclude/release-evidence/<sha>-v<version>/EVIDENCE.md` still reads the line ⇒ unchanged. | post-`0.30.2` |
| D11 | **`docs/src/development.md:166` at 87 characters** — over the 80-character prose convention, under the 100-character gate. | **`condition:`** the file is edited in that region for another reason. | `awk 'NR==166 {print length($0)}' docs/src/development.md` returns `87` ⇒ unchanged. | post-`0.30.2` |
| D12 | **`CHANGELOG.md`'s long prose lines** — **19** non-table lines over 100 characters, the longest **129**. Restated by count because the previous list named *"`CHANGELOG.md:26` at 103"*, and line 26 is **96** characters: a line number into this file goes stale at every release, since the file grows at the top. | **`condition:`** the count rises above 19, which means a new entry added one rather than inheriting them. | `awk '!/^\|/ && length($0)>100' CHANGELOG.md \| wc -l` returns `19` ⇒ unchanged. | post-`0.30.2` |
| D13 | **The two `review-evidence` near-misses** — the token `11` adjacent to `review` at `rfcs/handoffs/release-0.29.1/philosophy-test.md:134` and `rfcs/handoffs/release-0.29.1/scope-and-decision-points.md:306`, each a citation-shaped token that is not a citation. | **`condition:`** the count moves from 2, which would mean a real citation was missed or a third false shape appeared. | `cargo xtask check` reports exactly `2` citation-shaped near-misses ⇒ unchanged. | post-`0.30.2` |

## 5.1 Added by RFC 068 Amendment 1

| # | item | why deferred | trigger | closure check | Confirmed |
|---|---|---|---|---|---|
| D14 | **No procedure exists for yanking a published version.** `docs/src/development.md:282` states that a published version *"can be yanked but never replaced"*, and nothing says what else must move if one ever is — which release entry records it, and what a reader of that entry is told. | RFC 066 **§2.6** is an explicit non-claim: *"Whether crates.io still serves those bytes is the registry's to answer."* So no standing assertion about yank state is owed, and writing a procedure for an event that has never occurred would be machinery ahead of its need. What is owed, if it ever occurs, is that the release's own entry say so. | **`event:`** this project yanks a published version. Not a clock: RFC 068 §0.1 records that a time-based watch would assert exactly what §2.6 declines to assert. | `grep -c 'yanked' CHANGELOG.md` finds only the sentence describing what `--against-registry` asserts, and no entry recording a yank ⇒ no version has been yanked and the row stands. | post-`0.30.2` |

## 5.2 Added by architect review 173

| # | item | why deferred | trigger | closure check | Confirmed |
|---|---|---|---|---|---|
| D15 | **`doc-build`'s failure diagnostics are colour-fragile, though its verdict is not.** `xtask/src/checks/doc_build.rs:27` filters `stderr.lines()` on `starts_with("error")`, and `failing_crates` looks for `` could not document ` ``. Measured at architect review 173: `CARGO_TERM_COLOR=always cargo doc --workspace --all-features --no-deps` emits escapes on **13** lines, so in coloured CI a failing doc build reports *"cargo doc failed; no crate name was reported"* instead of naming the crate. **And CI is always coloured**: the pinned `dtolnay/rust-toolchain` action runs a step named *"enable colors in Cargo output"* that sets `CARGO_TERM_COLOR=always` when it is unset, observed in the `published-identity` run at the `0.30.2` post-release commit. So this is not a possibility but the standing condition — which is why the row exists rather than being dismissed. | The **verdict is `output.status.success()`**, so no gate result is wrong and nothing ships differently — only the message a developer reads in a failure that has not occurred. Fixing it now would be a second instance of N7's fix written for a path with no observed failure; N7 itself was worth fixing because it made a *correct* tree go red. Enumerated and measured rather than left unknown: `cargo tree` emits **0** escapes, so `supply-chain`'s parsing is safe, and `published-metadata` reads `cargo metadata`'s JSON. | **`condition:`** the first time `doc-build` actually fails, or the first slice that edits `xtask/src/checks/doc_build.rs`. Whichever comes first makes the diagnostic load-bearing. | `grep -c 'CARGO_TERM_COLOR' xtask/src/checks/doc_build.rs` is `0` ⇒ unpinned and the row stands; `1` ⇒ the row is retired. | post-`0.30.2` |

## 6. What is **not** in this register, and why

- **Anything scheduled.** RFC 068's items A-E are authorized work, not deferrals: the identity
  instruction (A), the mechanism that fires it (B), R3's closure (C), `ROADMAP.md`'s `Next` section
  (D), and the deletion of F23's stale note (E).
- **Anything closed.** F23 is closed and its note is item E precisely so that no row is needed.
- **Anything undiscovered.** This register controls deferrals, not unknowns. A defect nobody has
  measured is not deferred; it is undetected, and that is what the gates are for.
