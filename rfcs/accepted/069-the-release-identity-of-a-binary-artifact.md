# RFC 069 - The Release Identity Of A Binary Artifact

**Status.** Accepted (design frozen 2026-12-13). Amendments 1, 2 and 3 were made while Accepted, under RFC 000's in-place-amendment rule.

**Design approval.** Project owner authorized this scope on 2026-12-13 ("Understood. Accepted.
Proceed."), on `rfcs/handoffs/post-0.30.2-scope/scope-and-decision-points.md` §8 decisions 1 and 3.
Decision 3 retired the standing instruction to scope `0.31` and put **this question** in its place
as the project's standing open decision, so this RFC is the cycle's substance rather than a item
ranked into it.

**Author tier.** `architect`.

**Governing scoping.** RFC 047 **§5 item 2**, *"the binary-identity question"*, which that RFC
names as a thing it deliberately does not decide: *"What the release identity of a binary artifact
is, in a project whose anchor is RFC 028's uncompressed-tar SHA-256 of source. Property **C**
depends on its answer; this RFC does not supply one, and no channel that ships a prebuilt artifact
can be entered honestly before it has one."* It is deferral **D1** of
`rfcs/deferral-register.md` and the blocker of `rfcs/destination-sequence.md`'s **Phase V**. This
RFC **answers** the question. It does not enter a channel, choose one, or ship a binary.

## 0.1 Amendment 1 — the triple is necessary but not sufficient (2026-12-13)

**Made while Accepted, under RFC 000's in-place-amendment rule, on the measurement §4 item 2
required.** Recorded at architect review 174.

**§1's definition is incomplete as frozen.** It names the identity of a binary as the triple
(RFC 028 source anchor, exact `rustc` version, target triple) bound to a recorded digest. Measured
at commit `c9777ab`, that triple **does not determine the binary**: holding all three fixed, the CI
runner produced `d954953…` at 1 476 488 bytes and a local host `b2b1651…` at 1 476 496 bytes.

**The fourth input is the build environment that supplies the linker and the C runtime objects.**
The binary carries `GCC: (GNU) 16.2.1 20261122` — the host's C toolchain version, from the system
CRT objects the linker pulls in — and a `.note.gnu.build-id`. Neither is named by the triple, and
both reach the bytes.

**So the definition reads, corrected:** a binary's release identity is the source anchor, the exact
`rustc` version, the target triple **and the build environment**, bound to a recorded digest. The
original three are each necessary; they are **not jointly sufficient**, and §1's claim that a
stranger can falsify the binding by rebuilding holds only once the fourth is named too.

**What this does not change.** §1.1's rejection of a signature, a second anchor and a record-only
digest stands unaltered — each was rejected on grounds independent of how many build inputs there
are. §2's argument that the project adds no new identity concept also stands: a fourth input makes
the function's domain larger, not the concept different.

**What it changes about §4 and §5.** Item 2 is **discharged** — the measurement was made, and it
came back negative. Phase V is therefore blocked by a **build recipe**, not by an open question,
which is a narrower and more tractable state than before. Two remedies would remove the offending
input: a target that links no system CRT, such as `x86_64-unknown-linux-musl` with a static CRT, or
a pinned build container. **Neither is chosen here**, because choosing between them is a scoping
decision with the owner, and §0 of this RFC declines to implement a channel.

**The honest reading of §6's named risk.** It said the honest answer may be that this project cannot
ship binaries. That outcome is **not** reached: what failed is one build recipe, measured, with its
cause identified. It would be reached only if no recipe whose inputs are all nameable produces
identical bytes across machines, which is a different and so-far untested claim.

## 0.2 Amendment 2 — what the build environment contains, and the blocker stated exactly (2026-12-14)

**Made while Accepted, under RFC 000's in-place-amendment rule, on the cross-machine measurement of
a candidate remedy.** Recorded at architect review 176.

**Amendment 1 named a fourth input, "the build environment", without saying what is in it.** This
amendment says, because a candidate remedy was tested against it and failed.

**The measurement.** At commit `08004e6`, one dispatch, one environment, both targets:

| build | CI runner | this project's development host |
| --- | --- | --- |
| gnu, dynamic | `d954953…`, 1 476 488 bytes | — |
| musl, static | `3940417…`, 1 533 640 bytes | `5b09ce5…`, 1 533 656 bytes |

**The musl static build is not reproducible across machines**, sixteen bytes apart, even though
its C runtime comes from rustup rather than the host.

**Why the candidate failed, and it is not a string.** `readelf -p .comment` on the musl binary holds
exactly `GCC: (GNU) 9.4.0` and `rustc version 1.100.1 (20ddd0171 2026-11-25)` — both
toolchain-supplied and identical on every machine that installs that toolchain. **Nothing written
into the binary varies.** The difference is the **host linker's** layout and padding: Rust's
`x86_64-unknown-linux-musl` still drives linking through the host `cc`/`ld`, and the hosts carry
different `binutils`.

**So the fourth input is, at minimum, the C runtime objects *and the linker*.** Amendment 1's
correction stands and is now specific: musl removes the first from host control and leaves the
second.

**The remedy this points at is not available on this project's channel.** `rust-lld` ships inside
the toolchain, so linking with it would make the linker toolchain-supplied too. Measured:
`-C link-self-contained=+linker` is **rejected on stable** — *"only `y`/`yes`/`on`/`n`/`no`/`off`/
`-linker` are stable"* — and this project pins `channel = "stable"` and runs an `msrv` workflow. A
`-B` plus `-fuse-ld=lld` workaround exists, still invokes the host driver, and its own cross-machine
reproducibility is unmeasured.

**Phase V's blocker, stated exactly.** A reproducible binary requires **pinning the linker**, and
stable Rust offers this project no supported way to use the toolchain's own. The consequence is
that a **pinned build container** — which pins the linker along with everything else — is no longer
the costlier option that buys nothing, as this RFC's scope document once argued; it buys precisely
the input that is missing. Its costs are unchanged: an image to build, host, pin and maintain by one
owner, and a trust question moved from *which compiler* to *which image* rather than removed.
**That choice, and whether to make it at all, is the owner's.**

**§6's named risk is still not reached.** Two recipes have failed with their causes identified. The
claim that no nameable recipe reproduces across machines remains untested, and a container is an
untested nameable recipe.

## 0.3 Amendment 3 — a nameable recipe reproduces, and Amendment 2 overstated its cost (2026-12-14)

**Made while Accepted, under RFC 000's in-place-amendment rule, on a positive cross-machine
measurement.** Recorded at architect review 177.

**The measurement.** `loeres-cli` built inside the official Rust image pinned **by digest**,
`rust@sha256:6a8589f7477584a6dc4e8a573a3469fd8ce973e6c8124089da5bf37820d1c780`
(`rust:1.100.1-slim`, amd64 linux), source mounted read-only, `CARGO_TARGET_DIR` outside the
workspace, `RUSTUP_TOOLCHAIN=1.100.1`:

| where | runtime | digest | size |
| --- | --- | --- | --- |
| CI runner, `540b473` | `docker` | `689da626…` | 1 476 320 |
| development host, `540b473` | `podman` | `689da626…` | 1 476 320 |

**Identical, across two machines and two container runtimes**, with an identical `.comment`:
`GCC: (Debian 14.2.0-19) 14.2.0`, `rustc version 1.100.1 (20ddd0171 2026-11-25)`,
`Linker: LLD 23.1.5`.

**Why it works, against Amendments 1 and 2.** The image pins the **linker**, which Amendment 2
identified as the residual input after musl removed the C runtime from host control. It also
insulates the build from the runner's environment: `docker run` passes only the two named
variables, so the job's `CARGO_INCREMENTAL` and `CARGO_TERM_COLOR` never enter. **Every input that
reaches the bytes is now named by the image digest or by the source.** The runtime difference was
deliberate and did not reach the bytes, so the recipe names its inputs without naming the runtime.

**The identity this RFC defines therefore holds, with a fourth element.** The triple of §1 —
source anchor, exact `rustc` version, target triple — is sufficient **when the recipe also names
the build image by digest**. The `rustc` version is then implied by the image, and is printed
rather than assumed.

### What this amendment corrects in Amendment 2

**Amendment 2's cost statement is wrong.** It says a pinned container means *"an image to build,
host, pin and maintain by one owner."* Measured: an **existing official image pinned by digest**
means nobody builds and nobody hosts. The real costs are narrower and are stated here in their
place — trusting the official image, updating one digest when the toolchain moves, and the pull in
CI. **Amendment 2's reasoning from that cost was sound; its premise was not**, and the error was the
architect's, stated in `rfcs/handoffs/post-0.30.2-scope/scope-and-decision-points.md` §13.2 before
it was repeated here.

### What is still not decided

**This does not mean the project ships binaries.** §4's remaining obligations stand: item 3, a gate
asserting that the identity binds to the recorded digest, and item 4, a reader-findable place for
that digest. Beyond them lies the channel decision itself — whether this project distributes
binaries at all — which is a scope question the owner authorizes and no measurement answers.

**§6's named risk is closed.** The risk was that no nameable recipe reproduces across machines. One
does.

## 0. What this RFC decides, and what it deliberately does not

**Decides.** What the release identity of a binary artifact *is*, as a definition this project can
hold, and what that definition obliges before any channel can be entered honestly.

**Does not decide.** Which channel (RFC 047 §5 item 4 still stands), when to enter one, or whether
to ship binaries at all. It does not implement anything: no gate, no workflow, no recorded digest.
An implementation RFC is owed after §4's obligations are met, and §5 says why that order is not
negotiable.

**Why the split is real and not ceremony.** §3's measurements show the answer is *available* on one
axis and *unverified* on the axis that matters most for a stranger. An RFC that both answered and
implemented would have to assume the unmeasured axis, and property **B** forbids shipping a claim
no gate asserts.

## 1. The answer

**A binary artifact has no release identity of its own. It inherits the source anchor, through a
build every input of which is named.**

Concretely, the identity of a binary this project distributes is the triple

> ( RFC 028 uncompressed-tar SHA-256 of the source, the **exact** `rustc` version, the target
> triple )

bound to a recorded SHA-256 of the resulting binary. The binding is a **claim a stranger can
falsify**: install that `rustc`, obtain the source whose tar matches the anchor, build, and compare
digests. Nothing in that procedure requires trusting this project, which is the same standard RFC
068 item A set for source artifacts — *"no trust in this project and no clone of it"* becomes, for
a binary, *no trust in this project, and a clone only because building needs one*.

### 1.1 The three answers this rejects, and why

**A signature or attestation over the binary.** The identity would be *"the artifact this project
says it built"*. It is cheap, it is what most ecosystems do, and it **inverts the project's
stance**: RFC 068 item A exists precisely so a reader need not trust us, and `docs/src/
verification.md` now documents a procedure that requires no trust. Adding a channel whose identity
rests on our signature would mean the binary is the one artifact a user must take on faith, which
under the owner's fifth principle is the worst place to put it — the user cannot see that the
assurance changed kind.

**A second anchor, native to binaries.** Two identity models, each needing its own gate, its own
documentation and its own reader explanation. P1 prefers removing surface to carrying it and P4
asks for the right mechanism rather than the one that works; a second anchor is additional
machinery to express something the first anchor already determines.

**A recorded digest with no reproducibility claim.** This detects substitution *by the channel* and
is strictly better than nothing — but it is not verifiable. A reader could compare only against a
number we publish, which makes it a claim about our own honesty. Worse, it is a claim **no gate can
assert**, and property B is the project's rule that such claims do not ship.

## 2. Why this answer is the one the project can hold

It adds no identity concept. RFC 028's anchor already fixes "the source of release X"; this
definition says a binary is a *function* of that anchor plus two named build inputs, and that the
function's result is recorded so a stranger can check it. Property **C** — *"the published artifact
is the reviewed deliverable, and the identity anchor covers what users receive"* — is satisfiable
under it, because the anchor does cover the binary, by way of the build.

It also states the honest precondition: **if the build is not reproducible, this project has no
binary identity and must not enter a binary channel.** That is a conclusion the project can live
with, and §3 shows it is not hypothetical.

## 3. The measurements, run 2026-12-13 against `d23cf9b`

Binary: `loeres`, from `loeres-cli`, `cargo build --release -p loeres-cli`, host
`x86_64-unknown-linux-gnu`, 1 477 352 bytes. Each build used a separate `CARGO_TARGET_DIR`, so no
result is an artifact of incremental reuse.

| axis varied | result | digest |
| --- | --- | --- |
| nothing (two builds, same source path) | **reproducible** | `70cec5c9c9f6022f31bcd27adfd3d12ffdc8cc8a78d43aaeb78e473c4105d06e` |
| the absolute source path (a detached worktree elsewhere) | **reproducible** | `70cec5c9c9f6022f31bcd27adfd3d12ffdc8cc8a78d43aaeb78e473c4105d06e` |
| `rustc` 1.100.1 → 1.100.0, one patch release | **NOT reproducible** | `736d6eb88543768188cc573f0b6f04402932153d5e5fce90bc9690038b84fee1` |
| the machine | **NOT MEASURED** | — |

**Measured 2026-12-13, and it changes §1: the machine axis is no longer unmeasured, and the
triple above is incomplete.** At commit `c9777ab` the CI runner produced
`d95495370c3c909579d3640b1cbbf721515752320c188e8542d485660873443d` at 1 476 488 bytes while a
local build produced `b2b16510315396bdf916ded9d4e81ec69d5a41a94fae953948a0d8240eac553d` at
1 476 496 bytes — same commit, same `rustc 1.100.1`, same target triple. The binary carries
`GCC: (GNU) 16.2.1 20261122`, the host's C toolchain version from the system CRT objects, and a
`.note.gnu.build-id`. **So a fourth input — the C toolchain and linker environment — contributes
bytes, and the triple does not determine the binary.** Recorded at architect review 174.

**The correction this forces is §0.1, Amendment 1.**

**Three facts follow, and the third is the one that decides §4.**

**Path independence is real and was not assumed.** The classic reason a Rust binary is
irreproducible is embedded absolute paths in debug info; this workspace sets no
`[profile.release]` section, so the default `debug = false` applies and no path reaches the bytes.
Measured rather than reasoned: a build from a worktree at a completely different absolute path
produced a byte-identical binary.

**One patch release of the toolchain changes the bytes.** Not merely the digest — the **size**
changes too, 1 477 352 against 1 477 240. So the toolchain is not a detail to record for
completeness; it is a load-bearing input, and *"built with stable"* names nothing.

**`rust-toolchain.toml` pins `channel = "stable"`, which floats.** The pin that exists is exactly
the pin this answer cannot use. A stranger following "build it yourself and compare" today would
get whatever `stable` means on the day they try, and the comparison would fail for a reason that
has nothing to do with the artifact's integrity — a false alarm, which under P5 is worse than no
check, because the reader cannot tell a real substitution from a toolchain drift.

**The machine axis is unmeasured and I will not infer it.** Both reproducible results come from one
host. Linker version, `glibc`, and the C toolchain used for any `build.rs` or linked object are all
plausible sources of divergence that this experiment cannot see. Stating the two local results as
though they generalize would be the same error as reporting a locally-green gate as CI's verdict,
which this project has already paid for once this month.

## 4. What the answer obliges, before any channel is entered

In dependency order. None is implemented by this RFC.

1. **Pin the toolchain to an exact version.** `rust-toolchain.toml`'s `channel = "stable"` becomes
   a concrete version, or the identity triple cannot be populated. This has costs beyond this RFC
   — a floating `stable` is how the project currently gets compiler fixes without action — so the
   implementation RFC must decide *whose* toolchain is pinned: the repository's, or only the
   release build's. **Pinning the repository's would change every contributor's build**, which is
   a P5 question about a different audience than this RFC's.
2. **Measure cross-machine reproducibility.** At minimum: a second host with a different `glibc`,
   and the CI runner, which is the one environment a stranger can inspect. Until this is measured
   the definition in §1 is a definition without evidence that it is satisfiable here.
3. **A gate that asserts the triple against the recorded digest**, because property B admits no
   readable claim without one, and the claim here is the strongest the project would ever publish:
   *this binary is what that source becomes*.
4. **A place for the recorded digest that a reader finds without being told.** RFC 066 put source
   digests in the released `CHANGELOG.md` entry; whether binary digests belong there or beside the
   artifact is an implementation question, but it is not optional that a reader can find it.

## 5. Phase V stays deferred, and D1 stays open

**Answering the question does not unblock the phase.** RFC 047 §5 item 2 says no channel can be
entered honestly *"before it has one"* — an answer — and this RFC supplies the answer. But §4's
obligations are the content of "honestly", and obligation 2 is **unmeasured**. A channel entered
now would ship a binary whose identity this project has defined and cannot yet demonstrate.

So **D1 stays in the register**, with its text updated to record that the question is answered and
the blocker is now §4's obligations rather than the absence of a definition. Its trigger changes
accordingly: it is no longer *"RFC 047 §5 item 2 is answered"* — that fires today — but the
completion of §4 item 2, the measurement that decides whether the answer is satisfiable.

**RFC 047 itself is not amended.** Its §5 item 2 says the RFC does not supply an answer, and that
remains true of RFC 047; this RFC supplies it, as a descendant, which is the mechanism §5's own
preamble describes for everything it declines to decide. Nothing in RFC 047 becomes false.

## 6. Risks

**The honest answer may be that this project cannot ship binaries.** If cross-machine
reproducibility fails and cannot be made to hold at acceptable cost, §1's definition stands and
yields: no binary channel. That is a real possible outcome of §4 item 2, and naming it now is
cheaper than discovering it after a channel is announced. RFC 047 §6 already says which way to cut:
*"cut breadth of distribution"*, and *"do not cut property C"*.

**An exact toolchain pin is a maintenance obligation with a schedule.** A pinned compiler stops
receiving fixes until someone moves it, and the project has one owner. The implementation RFC must
give the pin a trigger of the owner's three kinds, like any other deferred obligation, rather than
leaving it to be noticed.

**This RFC's own claim is unasserted by a gate.** It states a definition, not a behaviour, so there
is nothing yet to assert — but that is exactly the condition property **G** watches, and the
implementation RFC inherits the obligation. Recorded here so that it is a known debt rather than an
oversight.
