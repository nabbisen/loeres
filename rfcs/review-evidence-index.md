# Architecture Review Evidence Index

Tracked integrity register for the architecture reviews cited by this
repository's normative documents. Each row fixes the identity of one review
document by SHA-256 so that a citation such as "architecture review 024" in
`rfcs/done/`, `docs/specs/`, `ROADMAP.md`, or `CHANGELOG.md` resolves to a
named, hash-pinned artifact rather than to an unreachable file.

**This index binds evidence identity, not authority.** RFC 020 §11.1
classifies archived review bundles as historical/private review input, not a
public normative source; this index does not change that. A review is
evidence that a decision was considered, never the source of its authority —
design authority rests with the architect role, and approval with the project
owner. Citing prose must not state that a review *accepted*, *approved*, or
*authorized* anything unless that row's **author tier** is `architect`,
`owner`, or `external`. A row tiered `implementer` or `unrecorded` may only be
cited as having *found*, *reported*, or *recommended* — the checker validates
that every row carries a tier from the closed set, but the authority-verb rule
itself is human review's to apply; a bounded checker cannot read surrounding
prose for intent.

**This index is not a lifecycle.** It records evidence identity and
provenance only. RFC status remains governed exclusively by RFC 000's
folder-as-source-of-truth rule, and nothing here grants, withdraws, or
modifies an RFC state. It must never acquire status columns, approval
semantics, or its own state folders — RFC 000's handoff anti-pattern, one
layer over.

**Review bodies are not tracked.** They are maintainer-held working
documents. This repository tracks their identity, not their contents, so a
released artifact can prove *which* evidence a decision rested on without
carrying the deliberation into the distribution.

**Cited reviews are immutable.** Once a review is cited by a tracked
normative document, its file must never be edited — not even a typographical
correction. A correction is issued as a new review document with its own
reference number. If a cited review could be edited, this index would record
a hash that silently stopped matching, and the project would be unable to
distinguish an innocent fix from evidence tampering.

**Author tier is captured at request time, never reconstructed.** The closed
set is `owner`, `architect`, `implementer`, `external`, `unrecorded`.
`unrecorded` is the correct, honest value wherever provenance was not
captured when the review was requested — it must never be guessed from a
filename, a title, a tone, or a review's own self-description. The incident
that motivated this column is exactly that: two reviews requested and cited
as independent architecture review, and later identified as implementer-tier
output only by direct project-owner statement, well after one of their
recommendations had already been adopted and had to be reversed. New reviews
must record their tier in the request document itself, at request time.

**Verification.** `cargo xtask check` enforces three assertions from tracked
bytes alone, fail-closed: every review reference appearing in a tracked
normative document resolves to a row below, every row carries a tier from the
closed set, and the **Cited in release** column agrees exactly with the cited
set the checker derives at run time — a row cited by a tracked document but
left unticked fails, and so does a tick no tracked document justifies
(Amendment 3, §0.5). A ticked row carrying `—` instead of a reference number
fails too: there is nothing there for a citation to resolve to.

Three further assertions need the maintainer-held corpus under
`.git-exclude/reviewed/`, and are enforced when it is present: each row's
SHA-256 is recomputed and a mismatch fails, **coverage is symmetric** — every
corpus file must be registered by some row, so forgetting to register a newly
written review fails the gate rather than drifting silently (Amendment 2, §0.4)
— and the row count equals the corpus file count. Hash verification and
symmetry both reason over sets, so a row entered twice is invisible to each of
them; the count assertion is what catches it (Amendment 3, §0.5). When the
corpus is absent — as in a clean extraction — all three are reported
**unavailable**, never as passed.

A citation shaped like a review reference but not matching the recognized
grammar is reported as a near-miss finding rather than silently ignored, so an
unrecognized citation format cannot escape enforcement quietly. Near misses do
not fail the gate; the count appears in the summary and verdict lines.

**Disposition is deliberately absent from v1.** Recording an outcome per
review requires reading each document; transcribing it from the prose that
cites the review would be circular. Populating a disposition column is a
separate, reviewed pass.

| Ref | Date | Subject | SHA-256 | Author tier | Cited in release |
|---|---|---|---|---|:--:|
| `001` | 2026-07-15 | prepare architecture review | `5160b5476c722c901b172f0c065fffa8a7722b9cc763e2a4400aee77969652da` | `unrecorded` |  |
| `001` | 2026-07-17 | prepare architecture review | `a076e16d419082f19f99bca9838a8bc4237e7de88cd99b7e5c557b8a14d65a2c` | `unrecorded` |  |
| `002` | 2026-07-15 | rfc019 rfc020 design review | `33772bc0cf270c71efa57116bcc184758ab86317d6c4e8000c26aa8b67f5f2eb` | `unrecorded` |  |
| `003` | 2026-07-15 | rfc019 rfc020 r0 rereview | `9cf71e52a361899a711d393d5affb92ebfbe99c022e61657cf831dc1dec6ed6b` | `unrecorded` |  |
| `004` | 2026-07-15 | rfc019 rfc020 r05 lifecycle review | `fa4673fdbe0ca76a1e4cae0183c9d98768ca329d051d1b15f55d62087b67d241` | `unrecorded` |  |
| `005` | 2026-07-15 | rfc019 rfc020 r05 lifecycle rereview | `e9ace59d782a47c19aeb5f17a4b4ca783a7a858b6c955352f41d64451e118450` | `unrecorded` |  |
| `006` | 2026-07-15 | rfc019 r1 s1 s3 architecture review | `eb39b320bf90ed1fcd98018f2eee0995cdf05d450c1ed24ded887bc1feded2d1` | `unrecorded` |  |
| `007` | 2026-07-15 | rfc020 r1 s1 traceability review | `149218aa7647e3aa34969f53565aaa5af50c8acf7305de939731fb0c606940d4` | `unrecorded` |  |
| `008` | 2026-07-15 | rfc020 r1 s1 traceability rereview | `dcd1bb66ba2773c88442597c0cde1463913c0885329117c912da0c0ca53d54cf` | `unrecorded` |  |
| `009` | 2026-07-15 | rfc020 r1 s2 apex reconciliation review | `b845b248baba1141a3ba75b912aa43936309a34c7f9931c24a9827aa591e2229` | `unrecorded` |  |
| `010` | 2026-07-15 | rfc020 r1 s3 supporting documentation review | `59179e1964f74607ca0e9983a84e9642bec976297624ae6816cc421dbccfb130` | `unrecorded` |  |
| `011` | 2026-07-15 | rfc020 r1 s3 supporting documentation rereview | `6fcecef698a5382351ccff467739a584df2176585e4cf668904066405b2ed277` | `unrecorded` |  |
| `012` | 2026-07-15 | rfc020 r1 s4 doc currency tooling review | `9c0ef374efa3fc59b5e18912b27ec762556cd7c7776529c913381ab1665ea960` | `unrecorded` |  |
| `013` | 2026-07-16 | rfc020 r1 s4 doc currency tooling rereview | `4a8bd05896b2937c19d7021637c21127aa5c27990af1477c2fe98805e2055c6d` | `unrecorded` |  |
| `014` | 2026-07-16 | rfc020 r1 s5 integrated documentation review | `97c76eb4dea1b449d73af86556e01646b118cd7e1b992a381715f99d111653d5` | `unrecorded` |  |
| `015` | 2026-07-16 | rfc020 r1 s5 integrated documentation rereview | `fa8a7dcd39a2beb48f25d0274cbb9b194f553d525c6be10de0c113879dbdfd8f` | `unrecorded` |  |
| `016` | 2026-07-16 | rfc019 r1 s4 s5 package gate review | `327c604fced02465f8fa8c78f52aee910fc6672af170ee99cbfc61c63c56a274` | `unrecorded` |  |
| `017` | 2026-07-17 | rfc019 r1 s4 s5 package gate rereview | `cd429ae8631847d3b6efe63ce40d20b2bf4bac240bf1fa005a6e8c2336edf119` | `unrecorded` |  |
| `018` | 2026-07-17 | rfc019 r1 s4 s5 validation doc rereview | `8c72f8a73993551dae212440c377abe5078f7eaffdbda3edea63541d4325d229` | `unrecorded` |  |
| `019` | 2026-07-17 | rfc019 r1 s4 s5 private path rereview | `5a3fde6cf7e5975fde133c7ae4685659a8b76b482491a27f2cdd73620bfbd573` | `unrecorded` |  |
| `020` | 2026-07-17 | rfc019 r1 s4 s5 private path final rereview | `dd0da904f761b095f4fb755112e1d14fb99e6aaf806df987a2bd319f637a8b02` | `unrecorded` |  |
| `021` | 2026-07-17 | rfc019 rfc020 r2 s6 joint closeout evidence review | `4282e799dff562b9db09be252b5e819c18222e79e569398a8185ef88bda68a02` | `unrecorded` | ✓ |
| `022` | 2026-07-17 | rfc019 rfc020 r2 v0.20.1 local evidence review | `fb0963787f74e27d4f363c1dbde482230a59209dbd10020cc1dd593900ce43ae` | `unrecorded` | ✓ |
| `023` | 2026-07-17 | rfc019 rfc020 r2 0.20.1 b5 rereview | `1bebfc0a15f9e52ead09adc5d74b5c64325313a2b544cc040f745a4d384e13d9` | `unrecorded` |  |
| `024` | 2026-07-17 | rfc019 rfc020 r2 0.20.1 tagged evidence review | `e6c822c092dc483282699ed691555cfccc952f1a43f3dcbd8025daad4215cf2e` | `unrecorded` | ✓ |
| `025` | 2026-07-17 | rfc019 rfc020 r2 s6 post tag closeout review | `72f70d10168cc6e0b04b736b9c2e38597974115c8d63807d681ca2e0e210e3d8` | `unrecorded` | ✓ |
| `026` | 2026-07-17 | rfc021 conditional release finalization design review | `a586264178faca2fe0d3a966968a5e3e618750e381f7a3c67e277adf3c599b10` | `unrecorded` |  |
| `027` | 2026-07-18 | rfc021 conditional release finalization design rereview | `362f8a4c3ede464985bed9cae4583209c3a31b26a836f873364da16df54c8dc4` | `unrecorded` | ✓ |
| `028` | 2026-07-18 | rfc021 q0.5 lifecycle activation review | `4e804ca9d67a4e4e8e7e7662ea140d15a13195ded086c552721e8073b1f42ccb` | `unrecorded` |  |
| `029` | 2026-07-18 | rfc021 q0.5 lifecycle activation rereview | `c348464201d6baabb2ef3ec7d10ce20b00d1d386fd5415193511588f6697eefa` | `unrecorded` |  |
| `030` | 2026-07-22 | rfc021 s1 conditional finalization tooling review | `b4ca244fb08cf2609467d0f6b9ca38f544caf78aba3bd5d6a89b60fc6ff96385` | `unrecorded` | ✓ |
| `031` | 2026-07-22 | rfc021 s1 conditional finalization tooling rereview | `55ec96178c3491d23bea717d95836ffa998a16940cf084ce3d876483126247ac` | `unrecorded` | ✓ |
| `032` | 2026-07-22 | rfc021 s2 conditional preparation review | `5b5a211592c1ad3eaf15215baf62198d588ed8e8f467ccee6fceed35ee6257d3` | `unrecorded` | ✓ |
| `033` | 2026-07-22 | rfc021 q2 exact finalization local evidence review | `992c9b0dff378f59f851f6854fc4e524fc7076881b3bf1e99166289ae2e0aee2` | `unrecorded` | ✓ |
| `034` | 2026-07-22 | rfc021 q2 b13 exact finalization rereview | `498b3c7a283a0615b882f8d46b530231be99bba63e8af8071887172304be2045` | `unrecorded` |  |
| `035` | 2026-07-22 | rfc021 q3 tag bound evidence review | `042b52ea6304e2304b627e72a9859514b86e3f0cc447c078ea85ec979b5bd63d` | `unrecorded` |  |
| `036` | 2026-07-31 | rfc024 implementation architecture review | `949e3356e6685fd35328fa70b07637f48bcde6dffeae60e16ee5c489428496fb` | `implementer` | ✓ |
| `037` | 2026-07-31 | rfc024 amendment1 rereview | `caaeda6ab04d8c17f898eea2ffa5ae54a3445e02c56925fc30a417135a2a7ae9` | `implementer` | ✓ |
| `038` | 2026-09-09 | rfc024 implementation architect review | `bfb95d2773463ca8f3321e8868b2337f659212b153607e962e302d4f09afac62` | `architect` | ✓ |
| `039` | 2026-09-09 | rfc022 implementation architect review | `9383c42eb538c59ea9b7c1f034427e4ecbe8bf04d40cbed8509946e9638e6591` | `architect` | ✓ |
| `040` | 2026-09-12 | rfc022 followups architect review | `d6c723ae87ec95913a7baead5c086432ea5c06005a6f23dbc981b5a9667c19d7` | `architect` |  |
| `041` | 2026-09-12 | rfc022 amendment2 architect review | `c677e43f3d02be37abea06d01e418a626b22ca0a4bde87387aae256b84c4d0e1` | `architect` |  |
| `042` | 2026-09-12 | rfc022 index currency architect review | `17086cc062c18d8c8540af115a6d6b5f22aeb442e6323790e983ff5425467c95` | `architect` |  |
| `043` | 2026-09-12 | rfc027 design review | `046aa262f30bc7c8251df3b78bb86e8aeec5605c0aac92b6685cbce2a29a8a09` | `architect` | ✓ |
| `044` | 2026-09-12 | rfc026 and rfc024 am2 architect review | `0b49007e10966da1c1c70aafe97724078819680812832e897d2ef2709155f126` | `architect` | ✓ |
| `045` | 2026-09-12 | rfc022am3 rfc025 rfc023 architect review | `a275815a4699872ae723bee9c21c311a4bb63b09acab7cdd7d546c135af3e315` | `architect` | ✓ |
| `046` | 2026-09-12 | rfc023am2 and 045 followups architect review | `614985a822cb9678ca2d8f8aff6443bd8d5b15521ef114b744388c6349beec2b` | `architect` | ✓ |
| `047` | 2026-09-12 | rfc025 assertion defect architect review | `fcbbd0382ec011c7f9522a1ee4985294e51ac3c8578c17969e3117c13c93fa42` | `architect` | ✓ |
| `048` | 2026-09-12 | 0.21.0 finalization F architect review | `bc2c619f3227a65837e7e0f6d37c3a477c299bf0db46a20f5afe8a07aef41d94` | `architect` | ✓ |
| `049` | 2026-09-12 | 0.21.0 release readiness and recommendation | `a537c4b7a352e643c9acddb7d073c96f76a70f674a742bb13f3efb33b30df031` | `architect` | ✓ |
| `050` | 2026-09-12 | 0.21.0 distribution closeout | `8aa5918b602e88d8bcfcb43c133d45623865396f9f1c1bd7ead178ef8733b475` | `architect` | ✓ |
| `051` | 2026-09-15 | 0.21.1 post-release commit architect review | `66b67c988318864b7309ef9cb7cf5efe3227fb1774eed1810be57ede747645c8` | `architect` |  |
| `052` | 2026-09-15 | rfc027 s1 core qp contract architect review | `b8fcc44adf05c79b1d40425c1fd3654421825e6d2974e741639801cb850b1ed5` | `architect` | ✓ |
| `053` | 2026-09-23 | rfc028 cross environment archive identity architect review | `f5c1587e216a63781f1503ed0adefe9ed58258c6acdecde7ad25f01d902749cd` | `architect` | ✓ |
| `054` | 2026-09-23 | rfc027 s2 constrained device kernel architect review | `0d254cebd7ca285dafed3686c1651db44a7f2fa11cac635eecdaf8ffd8a278d2` | `architect` | ✓ |
| `055` | 2026-09-23 | rfc027 s2 corrections architect review | `48198cb8c084ddd7a54d313802ca3d08ea853bbf57d29a7b95e576843d0e00fb` | `architect` | ✓ |
| `056` | 2026-09-23 | rfc027 s3 constrained cluster kernel architect review | `cad8e84157a37f2488cc9c3f2bdc384fe4b5d8adb610193710acf65744ba18b6` | `architect` | ✓ |
| `057` | 2026-09-24 | rfc027 s4 conformance architect review | `1793e8ce5d188acd88cbfe9d8ae79b367d6b35fb0bce896f1360271057d1c13f` | `architect` | ✓ |
| `058` | 2026-09-24 | rfc027 s4 c1 c3 feasible status architect review | `643d61025eaa8d7c8b938516bd330a738c877c093fc45e45fec4950fc891c62d` | `architect` | ✓ |
| `059` | 2026-09-24 | rfc029 terminal convergence architect review | `53d894d2dbb8a2a1fb20263b30bc9b1bdd70d463586c427fe3cc0905a014015b` | `architect` | ✓ |
| `060` | 2026-09-24 | rfc027 s5 documentation architect review | `203e9ecdf3938d31f929f66e11c6d3fc615bdeb5f0680aaafc12951fea374217` | `architect` | ✓ |
| `061` | 2026-09-24 | rfc027 s5 d1 d3 architect review | `70dbde021ee4322100585f9eed055429f996ea280d4dbbf8cba0e9248fbcb448` | `architect` | ✓ |
| `062` | 2026-09-24 | rfc027 closeout and exit criteria | `da54109b11c2c95ae7af5956c2f546978851e95baf50acbba26c98db51b44812` | `architect` | ✓ |
| `063` | 2026-09-24 | 0.21.1 distribution closeout | `d586a570cc312fac113ed64c518408b3dd92f2217d0bf61eb276620be08ad813` | `architect` | ✓ |
| `064` | 2026-09-24 | rfc030 s1 s3 differential testing architect review | `c73e67701d273d3d96d7ffaba9b75bdd21e35c1084f043cfd1023447dcc987f4` | `architect` | ✓ |
| `065` | 2026-09-24 | post 0.21.2 capability theme scoping | `77ed407c529ab715d70a8e39f6e04a29d76a42d33148115e7ca40fa08f2fe00d` | `architect` | ✓ |
| `066` | 2026-09-24 | post 0.21.2 release schedule | `cb6bad0f753ce7cbad0466aae4d300a1b91b65b055e80cb9033aeeb46ea3e086` | `architect` | ✓ |
| `067` | 2026-09-24 | rfc031 s1 s2 conformance depth architect review | `31f2a1afc40beb90cf90753d17d003ee2e1a6c7b3f7ae603222f65f40f613da1` | `architect` | ✓ |
| `068` | 2026-09-24 | rfc031 f1 rfc032 rfc033 architect review | `a408bbe3d49b095fb191c3abbdde823674eb7e2d961ab108cb72f2969da59ed6` | `architect` | ✓ |
| `069` | 2026-09-24 | rfc032 f1 and cycle 1 completion | `1b1d012d5d5c58582fba01fd92bacdf054710b869910916dbbaa2de0e66897fe` | `architect` |  |
| `070` | 2026-09-24 | rfc034 s1 architect review | `e9fd91b928232a76562121fce866b32f8d2fc2987b55febc4241cbd73b34f9dd` | `architect` | ✓ |
| `071` | 2026-09-24 | rfc034 c1 architect review | `e8e4b707ab76bf3991fd81565a96959f10e319ffb320d0cce1c44a20a1bcffe9` | `architect` | ✓ |
| `072` | 2026-09-24 | rfc034 c2 s2 architect review | `b10d9bdd4d1d91b0751c575cee6b52d6d4a53eadf005816045f9319353aefbdc` | `architect` | ✓ |
| `073` | 2026-09-24 | rfc034 c3 and completion | `a420b66c05745e3848ba2e3fbf3e6cbfe9516b20c9717a54246a17e13e3ed485` | `architect` | ✓ |
| `074` | 2026-09-24 | release 0.22.0 prep architect review | `230eacf444276bdeaace8d1ce59b8aeb9474a6e16d9771d4c2a55053b6afee7a` | `architect` |  |
| `075` | 2026-09-25 | visitor facing documentation assessment | `b9eb3d0b02a08c4e20b969cb2672ee5731fcb9491e34af2282c75ee3408c1d8c` | `architect` | ✓ |
| `076` | 2026-10-06 | rfc035 s1 s4 architect review | `7bea38b641efb7f1e2ef54ba47baf15f57e37ae138e7fa4e18f802468b763a3c` | `architect` | ✓ |
| `077` | 2026-10-06 | c1 clippy release blocker architect review | `a6c09dc5de758cfa698fb1ce2b11917cda97bf01b67538c3bc28e5728584697b` | `architect` | ✓ |
| `078` | 2026-10-06 | c2 model identity contract tests architect review | `9668424dd7619c22f47ebdbfd3bce5b39aff93876e28a9523f1c1c6a0227020f` | `architect` | ✓ |
| `079` | 2026-10-07 | publication investigation and rfc036 | `b39dec2223668cdabb5894d1f014c51da822f2f68199ebc2a72164ca6039335d` | `architect` | ✓ |
| `080` | 2026-10-07 | rfc036 a b architect review | `d95b48f7bce5aa342f423c4ff793fedd7b70f74a783e556243172add4ee058e6` | `architect` | ✓ |
| `081` | 2026-10-07 | rfc036 c corrections architect review | `bee6bf3a8266b246c08609c75b537e60514dc4d52455df90a40fa3e632d740d4` | `architect` | ✓ |
| `082` | 2026-10-07 | rfc036 c7 architect review | `b415c53a31b1a0710f370743bf8edd41e9f2108a20ce16de5e26732eb058e91c` | `architect` | ✓ |
| `083` | 2026-10-07 | 0.22.1 cut release gate failure | `8752cc659d150ad44de1bf208ba9b4bffc5de364e754817be047a7f33e48016d` | `architect` | ✓ |
| `084` | 2026-10-07 | rfc036 c8 architect review | `ac0952c5db610f1953ea10e10d620656ff1e1a2da8bd9518699763bfe702dee1` | `architect` | ✓ |
| `085` | 2026-10-07 | rfc036 c9 architect review | `6a679075184fc984587abed7c5d9392dc4fab83bbc3778da06de5333ada00748` | `architect` | ✓ |
| `086` | 2026-10-07 | theme t4 benchmark harness scoping | `f1c23511364608a8b5af28129981e79e15517c9546e443b0837f3ae12bc8cfd5` | `architect` | ✓ |
| `087` | 2026-10-07 | rfc037 a b c architect review | `15e94796996ec59bdcfd838e1edbbac2d5ebaa307c56c2435d8565da0c5513f9` | `architect` | ✓ |
| `088` | 2026-10-07 | rfc037 s6 and corrections architect review | `fc7a0dc4dbb0e8411d7650db0c67486e6eaf937d87d39b8378fc3401c25f33ae` | `architect` | ✓ |
| `089` | 2026-10-07 | rfc037 c4 architect review | `074f4dfee0455dcdd670c579d816dc76299473150f33c02ad9d03489cff646e9` | `architect` | ✓ |
| `090` | 2026-10-07 | rfc038 entry guide architect review | `4db8c7cd8e7f153c5e9c386b7ac9a0bfb15b795ea48cc37f39938983b5e2968a` | `architect` | ✓ |
| `091` | 2026-10-07 | theme t5 lp scoping and the device budget | `cc01bb075c8da292de1360f4ba8574dd3c5ff97ad40e8e960e553f9217d73ef5` | `architect` | ✓ |
| `092` | 2026-10-07 | rfc039 a c and rfc040 a b architect review | `203e490878eafa476b919aea9486f37a7563f39ec59491e581313ba3040abfb4` | `architect` | ✓ |
| `093` | 2026-10-07 | rfc039 b architect review | `10c83e3622e0a86db9def961100a6957d987f5c8a35c86623583cefc85cddc14` | `architect` | ✓ |
| `094` | 2026-10-07 | theme t7 fixed point scoping | `496d89c6fb843dedd0b08cbd58687ac93e44bc50ac92ff1eec51afac14fb0756` | `architect` | ✓ |
| `095` | 2026-10-07 | rfc041 a b c and rfc042 architect review | `b201c13cd043df2338c4613ce3e4ecca51d53dc0e30cb72d21d38b3ab82f2e0c` | `architect` | ✓ |
| `096` | 2026-10-08 | theme the constrained kernel over q32 scoping | `52e6f9084f6fdf3135c3b606ef0a8527593c2b02f8db4687770b34253c3307c9` | `architect` | ✓ |
| `097` | 2026-10-08 | rfc043 a architect review | `6102842758c6684c564aa46f4ee054acdf65fad712929a3e9cb42ca652cc1ad6` | `architect` | ✓ |
| `098` | 2026-10-08 | rfc043 a1 architect review | `63e29aa4845e922f0d74d59899783177ddb9b7bf07f86961d0ed279043d692f4` | `architect` | ✓ |
| `099` | 2026-10-08 | rfc043 b and a2 architect review | `aaa7f1ac06aa446586e9ab14be071cd285ba446c94f6927ca766932fb096f2fb` | `architect` | ✓ |
| `100` | 2026-10-08 | rfc043 s6 and rfc044 architect review | `5619a890ed9243be412ed3ab7060d78d661f8d954a78a6d2ce6a5f727b957a4c` | `architect` | ✓ |
| `101` | 2026-10-08 | rfc044 g1 architect review | `ea85420e53a8b07f3fb57bf57add61148516ae8280567496dc5e03eae8ccd435` | `architect` | ✓ |
| `102` | 2026-10-08 | rfc043 c d e and the bump architect review | `a60054fad120b6afe9f096119ac2e58a0b50fd3041f64ac04c655e8a2fb6515e` | `architect` | ✓ |
| `103` | 2026-10-28 | the path from cratesio to a running program scoping | `1f8c114d058ac67562c55e35c541a622dcb57e9b86ba7a0b11290c17b734f638` | `architect` |✓ |
| `104` | 2026-10-28 | a front door that is not cargo add scoping | `9f27ba5e4f6d9e5f8e5ffee821bf60a6e905b6bae755c7ffd4071bc0656e6836` | `architect` |  |
| `105` | 2026-10-28 | three owner corrections to the front door scoping | `3f1540b2edae78cbbaed3dbebf98714de44c20671405462b63abbe33ba85ed55` | `architect` |✓ |
| `106` | 2026-10-28 | overall strategy the state worth aiming at | `4222b181bbec4400f95d12328089cf4603572e4d514588981b52cfa3d842028e` | `architect` |✓ |
| `107` | 2026-10-29 | how the assurance apparatus is actually run | `706832bdeb2d78cc7ca2178f16d8ea9be6ed64a1ee6e2d8590751fed3cdc64d2` | `architect` |✓ |
| `108` | 2026-10-29 | rfc045 a and b architect review | `e03ac36f15ed241cea25cf6b7a5538015e4082f78a8f8cab486841a5dee8e4cb` | `architect` |✓ |
| `109` | 2026-10-29 | rfc046 a and b architect review | `6fe98ab9c9eef36e898fb5aaeff4ad9dbca7fcb42074bec0ffddaff92b1de64b` | `architect` |✓ |
| `110` | 2026-10-29 | rfc046 c architect review | `5528f8c8df1e1aa138491dea6703e5e6a2131654d4144570444df8b22249de34` | `architect` |✓ |
| `111` | 2026-10-29 | rfc046 d architect review | `f2d46b2e62f58083a85a5aed6f10d28f820f49eddf35b7cfd7bf58423951b510` | `architect` |✓ |
| `112` | 2026-10-29 | rfc046 e architect review | `bbbfdbe4a5aab7d91582d9680984893be1ea27b77f646754ece77af529b7de1f` | `architect` |✓ |
| `113` | 2026-10-29 | rfc046 f architect review | `b1f077b68daa761b8c485159e8b18984634a4aed77b07357b5bd6f82c696baf1` | `architect` |✓ |
| `114` | 2026-10-29 | three open strategy decisions | `e98ef85368ff86165f646f15e9fa1db55fec305b91c3a8fc1fdd14544fd4b1f7` | `architect` |✓ |
| `115` | 2026-10-29 | rfc048 architect review | `a27e3de788ad8b9bc9ba187d229f26074a85d3e29dbd13aa6daf3b73605a262b` | `architect` |✓ |
| `116` | 2026-10-30 | rfc049 measurement was half architect review | `33f052c94cee3bbc7124ab16758ba1285950a5c4a6e425455c574fe1ef9cf150` | `architect` |✓ |
| `117` | 2026-10-30 | rfc049 architect review | `f52b4b3629b96c44421a76a1175574344ca3dfb936cb590f271c90b0bbc8f8ec` | `architect` |✓ |
| `118` | 2026-10-30 | rfc052 three defects before dispatch architect review | `4778eb209a19721f5b795dc4a6e2fdaf12fe7e666021895f17cb53914b2ce831` | `architect` |✓ |
| `119` | 2026-10-30 | rfc051 rfc052 architect review | `0b2e71e6984ba17454c84bb94cf34e59fd4d74430ffca02000ff5c3f42db7b18` | `architect` |✓ |
| `120` | 2026-10-31 | rfc052 corrections architect review | `477ec9ee348531c31cd424cca51603c0631a721b3494d5c79558cdaab4aaf5cc` | `architect` |  |
| `121` | 2026-10-31 | rfc050 architect review | `e8c8907aa4636c07dc57e4dff60acae4f69b88aea72c111d4ee86db51433e211` | `architect` |✓ |
| `122` | 2026-10-31 | rfc053 architect review | `68248562fb137ffd40a0b494ee9b829c85f055a5b7ece472e6f843bf2a1a8367` | `architect` |✓ |
| `123` | 2026-10-31 | rfc053 corrections architect review | `8f89a044372a44f84828e3f51cb581d6450fa4ca58c8c90c240cf7cb982015ba` | `architect` |✓ |
| `124` | 2026-10-31 | rfc053 clause 4 bound architect review | `7a6c87c9d5b24050082e0f2f854f31689a0c8c22d6d19565f4ce46aecaea1157` | `architect` |✓ |
| `125` | 2026-10-31 | phase ii the audience question reviewed | `2ac2aac48649207582460a3b24bec572874bdac6a54d8aedad4cede719373e1a` | `architect` |✓ |
| `126` | 2026-11-01 | rfc055 architect review | `fcec5b63197e2be341be157c8efa3c867d8b665336c0db538cf300cdc4c884a9` | `architect` |✓ |
| `127` | 2026-11-23 | rfc055 f1 and a toolchain break | `17341451df3ee9175b9d3104192933184c1c0c3225e07476fb71e15b97fdf5f0` | `architect` |✓ |
| `128` | 2026-11-23 | size budget object path architect review | `fdad37d5bf2e4b7afb44d87bd5a44203d26e65580908194beeae1e836eab2fb4` | `architect` |✓ |
| `129` | 2026-11-23 | size budget incremental architect review | `2feca32527b67f7debdf704ba7eae843c180eb142e6e2e0bd9b8d6f10451e835` | `architect` |✓ |
| `130` | 2026-11-24 | size budget declared env architect review | `11b98ef9eafda2324bdb56bc08915764cc9f02d1eda2aa0d023c74ac5537f914` | `architect` |✓ |
| `131` | 2026-11-24 | rfc054 architect review | `df7d81cbecc374d6152312c1ac4afa46de8900c93fd7305c69b08ecda827b7f2` | `architect` |✓ |
| `132` | 2026-11-24 | rfc054 completeness architect review | `8e05761bbf4c355eeb832f47f234d6d5f54a88055a69cbb3e1381c2e49ab8da5` | `architect` |✓ |
| `133` | 2026-11-24 | cut prep architect review | `cecc46617566bf88036f349f176afe6c4ab7c96ddef5013d54f90fb3b58912f3` | `architect` |✓ |
| `134` | 2026-11-29 | the machine is part of the budget | `38ce5f310d4cfb6217515e66cfbe64e56dccda0826ef8714f69134be78254fb6` | `architect` |✓ |
| `135` | 2026-11-30 | cpu budget convention architect review | `ecbed906e923a8600b2515daf010ef6328887f7e7e6d0be4c4a380a914f4fdf3` | `architect` |✓ |
| `136` | 2026-11-30 | rfc056 architect review | `62e206d5b11e0ac5f9ac278186288a5a5acd7ff9f4c40a0520a90fa62e6a576d` | `architect` |✓ |
| `137` | 2026-11-30 | rfc056 workflow assertions architect review | `7a87dd4c2d83621e694b0720e139d8e2a5b470bd57c650150b00f976d92b4a1a` | `architect` |✓ |
| `138` | 2026-12-01 | release run versus release gate architect review | `8b0c71155fbddc91fc6f334d16e8bae1f7dee5bc8c472f622b72fd64ebb1da46` | `architect` |✓ |
| `139` | 2026-12-02 | rfc057 implementation architect review | `8db9f40121b7777008a34d8a900b3e25daa129173a7a112ed87c51716a02dbb8` | `architect` |✓ |
| `140` | 2026-12-02 | rfc057 corrections accepted architect review | `34fefc3936d8fd0fed6b91083842dd9bb2d9d1f52a0f251a5371460f47f8ecaa` | `architect` |✓ |
| `141` | 2026-12-04 | rfc059 implementation architect review | `2970ad850a138155358cba72a34aa37ac865e71791b149bf40992eecb1c38925` | `architect` |✓ |
| `142` | 2026-12-04 | rfc059 corrections accepted architect review | `862e9f3b282eacbca094ab1406b00d57bf90ccd02e8905d862d2715316dcb22c` | `architect` |✓ |
| `143` | 2026-12-04 | rfc058 implementation architect review | `6204058182cbcc5797995c0e93a36ba7b88a8e3e325f39a8787f940bc5a5ff2a` | `architect` |✓ |
| `144` | 2026-12-04 | rfc058 correlated q fixture architect review | `2cde5d1b08b6ee6c5350eb658dc3f822ddb2e4314873ded2362ff7528bc489f6` | `architect` |✓ |
| `145` | 2026-12-05 | rfc060 readme installable minor architect review | `f1483a2c5b7956d3ca86649f1747ed932922ba0383172c90186ba9ff28bfca83` | `architect` |✓ |
| `146` | 2026-12-05 | epsilon rename and rfc061 tolerance architect review | `5102a51a70b55c81aa174f90fd6067d5fcba96a566971ade0217e81699a11952` | `architect` |✓ |
| `147` | 2026-12-05 | rfc061 implementation architect review | `16a35e46de46b93c6345c7821e18b1fc63f439bbcc7479d8c938d7005311ec0b` | `architect` |✓ |
| `148` | 2026-12-05 | rfc062 implementation architect review | `f19a1f35d219c1d52863560102d67e5315bc4eccf040ee78e96b26efc6628b6a` | `architect` | ✓ |
| `149` | 2026-12-05 | rfc061 corrections architect review | `404b01808512e8e398a8a0cc0cbc937bf7a5f3c593fea2324d8d0d98cfaffc7d` | `architect` | ✓ |
| `150` | 2026-12-06 | rfc063 implementation architect review | `c85f38fcc23d3670acb4456d89728b3507d2efbd13abdbd71536aca90449a59f` | `architect` | ✓ |
| `151` | 2026-12-07 | release 0.27.2 implementation architect review | `f3094f65950b2633540eb80e39ef007beccc99b32f610e13775d9b41252c0d72` | `architect` | ✓ |
| `152` | 2026-12-07 | rfc064 implementation architect review | `ba506c86d12eef152f61bcd0b87982c8b29f99f090e5736be4b10f6c1cb3e1e3` | `architect` | ✓ |
| `153` | 2026-12-07 | rfc064 corrections architect review | `05ecf49333d243d858e3ea447dd76fb71eb4e271111d1cbb7ecb30b555411dfe` | `architect` | ✓ |
| `154` | 2026-12-07 | rfc064 m1 m2 architect review | `8c183c1ff36a2e5b78214c202ad396d12f89a3c30c5b1a7f656941cb57a452a9` | `architect` |  |
| `155` | 2026-12-08 | release 0.28.0 pre-cut corrections architect review | `f8ea1280ec79793d238e9bc513c7c42b4e450783a2e380b33b848ce579373795` | `architect` | ✓ |
| `156` | 2026-12-08 | release 0.28.0 crate inventory corrections architect review | `6c0a330c82f1adba8cc9d2f73d25a10407d429264e9cf6c9613c09ec3c9a5b33` | `architect` | ✓ |
| `157` | 2026-12-09 | release 0.29.0 implementation architect review | `a262f25da7bde6609ddb81877140339698ddb2002b1fe52ab910a8a4f6970ac4` | `architect` | ✓ |
| `158` | 2026-12-09 | release 0.29.0 review 157 findings architect review | `af3e74a7dc2d001a13400436f60c7a1019ebdec83dfa8af89298eccab19cb6d3` | `architect` | ✓ |
| `159` | 2026-12-10 | release 0.29.1 implementation architect review | `1f5e333116fa15c9779d1f6189e80c3ce28710a1d6f3784935a27a4aaaed3450` | `architect` | ✓ |
| `160` | 2026-12-10 | release 0.29.1 review 159 findings architect review | `55afd3ea9142290def6da2bcd5842f494a2807ddba0b551eb4b0b05e839c896c` | `architect` | ✓ |
| `161` | 2026-12-10 | release 0.30.0 implementation architect review | `1a9016bc269749a568bd929c1ffc5a97dbc0b7820b93b36c6b8d6d806f6fe023` | `architect` | ✓ |
| `162` | 2026-12-10 | release 0.30.0 review 161 followup architect review | `c7a14b58b8fac2bad7f25d94d9a4d13479bccdd9de3251d27b763a9470e39de5` | `architect` |  |
| `163` | 2026-12-11 | release 0.30.0 review 162 followup architect review | `0bfbcf57b6dcbf92d0071bc470b4a67a7a619fe8a9fc483430b5afed99f18725` | `architect` | ✓ |
| `164` | 2026-12-11 | release 0.30.0 review 163 followup architect review | `f9622b33ed37e6597239f3bd4ac6d0bb50665258adc08b137d13ef521e1b4fd0` | `architect` | ✓ |
| `165` | 2026-12-11 | release 0.30.1 implementation RFC 067 S1-S4 architect review | `54555f94e32af74d385a49e3e5fe506188eb99f357f9f33089c27952a5401e7d` | `architect` | ✓ |
| `166` | 2026-12-12 | release 0.30.1 review 165 followup architect review | `de4f7cb82602b139da71593e10c879fdfe27cb525a672edf0df15827fa3e5311` | `architect` | ✓ |
| `167` | 2026-12-12 | release 0.30.1 review 166 followup architect review | `6110e34a09e7ed012c1d76e73bf77f27fdc202ccd9c9aaa2a6c20d581c3bc123` | `architect` | ✓ |
| `168` | 2026-12-12 | release 0.30.1 review 167 followup architect review | `211469d87eae159d791ba71321e54a5de90464c4964e6edb266343eae0647419` | `architect` | ✓ |
| `169` | 2026-12-12 | release 0.30.1 review 168 followup architect review | `9d7c8f7ca6c545698ceb4a8df29fa081a9f5bf596484a25b93ec88cbade7105c` | `architect` | ✓ |
| `170` | 2026-12-12 | release 0.30.2 slices 1-6 architect review | `23d25248f1d5e6281d90c4ef69371830ae40cb26f786cead93d10894641b101b` | `architect` | ✓ |
| `171` | 2026-12-12 | release 0.30.2 review 170 followup architect review | `9f92484ebc29b9d2f02705b88cc68da3f9c62b0c29bddbc689fdd20997f8627d` | `architect` | ✓ |
| `172` | 2026-12-12 | release 0.30.2 cut held ci red architect review | `90e47f79b4d1ffb17d4e74dcf7f8ddac48a0f677153d0d2cde325a0665806f7b` | `architect` | ✓ |
| `173` | 2026-12-12 | release 0.30.2 review 172 followup architect review | `80892f35257e65a9b38037dbe6469490482852b63b2804b550f30794d2c078bb` | `architect` | ✓ |
| `174` | 2026-12-13 | release 0.30.3 rfc069 s2 reproducibility architect review | `ea37e0f58ab4f3b49c81d2db4a58d181584f7489eabe6657ee70159a8a2f09b9` | `architect` | ✓ |
| `175` | 2026-12-13 | release 0.30.3 rfc status amendment clause architect review | `66e8774f054e1f2cb445501652ace0e093e4c1267443b5d04311b35a62c6aa84` | `architect` | ✓ |
| `176` | 2026-12-14 | release 0.30.3 rfc069 musl cross machine architect review | `c03e3b6fcc18c0d133ca41f9fdeb4f35ddf530d451b64ce5adbe1aff8db71bb2` | `architect` | ✓ |
| `177` | 2026-12-14 | release 0.30.3 rfc069 container cross machine architect review | `aa018f824b948b3ddff673d48ffcf03df094d93120439736b97ebfad5571c37e` | `architect` | ✓ |
| `178` | 2026-12-14 | release 0.30.3 rfc070 s1 reproducibility pins architect review | `5447894732a46ab470f6fa20575944cd184c7583a753a6df769206d7e354e44a` | `architect` | ✓ |
| `179` | 2026-12-14 | release 0.30.3 review 178 followup architect review | `b903b36ad5a8dc29ce65215bf737268802c6f7226b0e39e8833b757fe96f4fad` | `architect` | ✓ |
| `180` | 2026-12-15 | release 0.31.0 rfc071 s1 s2 door preconditions architect review | `ec3e038899faf98d392e57d9b081a9b19d8e0e9f8d27f57a4379dd96dbdd1c35` | `architect` | ✓ |
| `181` | 2026-12-15 | release 0.31.0 review 180 followup architect review | `633d2ff54948cb89660550e5ea86342b4168bc84ba17ccd0b7fa595595d8da9c` | `architect` | ✓ |
| `182` | 2026-12-15 | release 0.31.1 rfc072 s1 door diagnosis architect review | `f13ab95f5322b935f952ab3a9096a75a539ce1f5a893b740a3c6fc2d2663fdae` | `architect` | ✓ |
| `183` | 2026-12-15 | release 0.31.1 rfc072 s1 amendment2 corrections architect review | `4166f92d2602b0be7f300404a8a95f9db9dfc635d8470b57a96233a4ab37810e` | `architect` | ✓ |
| `184` | 2026-12-16 | release 0.31.1 rfc072 s2 remaining refusal classes architect review | `7b2f37961ed24b12d45a0fc8a4676dd21cda0c1b8616632994fbcbd6f0b1fba0` | `architect` | ✓ |
| `185` | 2026-12-16 | release 0.31.1 rfc072 s2 corrections amendment4 architect review | `edfbc4201ddb2004fcde8fa2b126bd826161f007526bedf9123f9e8c1b146cf9` | `architect` | ✓ |
| `186` | 2026-12-19 | release 0.32.0 slice1 report rendering architect review | `a08a3deb207e205fe1d9db63d14accf32f915a2890e725ceecd9e699aae16c54` | `architect` |  |
| `187` | 2026-12-19 | release 0.32.0 review 186 followup architect review | `d468b8a1620ae44ab61c8ec4097a47261b20f55215cfcb12769c866143856e86` | `architect` |  |
| `188` | 2026-12-19 | release 0.32.0 slice2 infeasibility evidence architect review | `d8a69bc4aa6f80775f526a12ee0a69487778fcf3ee1ea33b114c1e3232c686c5` | `architect` | ✓ |
| `189` | 2026-12-19 | release 0.32.0 review 188 followup and slice4b architect review | `936c38d7c14fa319f2e4fed8f47f008b47d8a48033bc859b3d297bdcac5badbf` | `architect` |✓ |
| `190` | 2026-12-19 | release 0.32.0 review 189 followup architect review | `a6a5ee831a30af2d4d44e1960f78801f5bf93f144fae4795d7e5beee8be09dff` | `architect` |✓ |
| `191` | 2026-12-19 | release 0.32.0 slice4 C5-C8 architect review | `2dbd73abbf183b30d1b36139b1a34b08765b494c693c025e34f80799907ed4e3` | `architect` | ✓ |
| `192` | 2026-12-19 | release 0.32.0 review 191 followup architect review | `381d420e8329cb88e1df6e6cd27212c021c16497c968dabb002eaf28ab68215c` | `architect` | ✓ |
| `193` | 2026-12-19 | release 0.32.0 review 192 followup architect review | `5bd107e7780afca554b019c83d2a18959078919370c1d1a1ddcec06b254e2139` | `architect` |✓ |
| `194` | 2026-12-20 | release 0.32.0 slice6 one report rendered architect review | `7c46bf62deb4e1425a587ce72ec899d0874cf28966625bdd2c863317c259f55c` | `architect` | ✓ |
| `195` | 2026-12-20 | release 0.32.0 slice7 book stops promising architect review | `eaed8cb81ec43a0434d1d545df2681d4d5ccf624c12e12faca8ba5e2020c83ba` | `architect` |  |
| `196` | 2026-12-20 | release 0.32.1 repair s1 s4 architect review | `6b7cfbee5fb77fa9353e1cc91bd5d6fe4a61491c746a55a202520e85dcb7e1dd` | `architect` |✓ |
| `197` | 2026-12-20 | release 0.32.1 review 196 followup architect review | `17ca9ac2d15d0b6236d469bd49d32b4803b4a9ab145abd2a87d10deeb24ce0ce` | `architect` |✓ |
| `198` | 2026-12-21 | post 0.32.1 repair s0 s4 architect review | `2b8e2c2ac8b058e234846310bd1eba605c4bfa28717ddc9dd9970afbca7c8b3a` | `architect` |✓ |
| `199` | 2026-12-21 | post 0.32.1 repair review 198 followup architect review | `9d353628ea95e4b0ace335fb2082b7c164dece7547243e4ea59a7695e102d5f5` | `architect` |✓ |
| `200` | 2026-12-21 | ci tag availability repair architect review | `0d900e7c424e8c77ea26a619d41502f02245f49384aeb0a8c738987f5977cb29` | `architect` |  |
| `201` | 2026-12-21 | ci tag availability repair review 200 followup architect review | `ce2dec0b36bfbfaaaebac36e9b13f5466a414892bf78f616b082abf6888f639f` | `architect` |  |
| `202` | 2026-12-22 | rfc074 citation form s1 s4 architect review | `a48471bc7ef6ddf2e80a01f351fab07d100264eecd653a3283bc3491fbeae287` | `architect` |  |
| `203` | 2026-12-22 | rfc074 citation form r1 r2 s5 architect review | `9e6299cc3e50dc27e27df360319a508066da40b7f08d5123adf5d95f26cf7840` | `architect` |  |
| `204` | 2026-12-23 | rfc075 version event s1 s6 architect review | `ad013193a34ebc8ee636e366c1216492346fe67b7a12f461cc90f6dba280f44e` | `architect` | ✓ |
| `205` | 2026-12-23 | rfc076 adversarial pin s1 s2 architect review | `bf74b952232fed57291f3071f44cf9bb09d5810226283820ec341a6810513421` | `architect` | ✓ |
| `206` | 2026-12-23 | rfc076 followup r1 r2 architect review | `92deb54e9b357b72f0b3918b4866d55bf3629d82937e5df54e77bceb64d3bd7e` | `architect` | ✓ |
| `207` | 2026-12-23 | rfc076 followup r3 architect review | `1d2f465530dc65aab1d044492b6f21001b71242d584cfae87c06ef9c90fd458d` | `architect` |  |
| `208` | 2026-12-23 | rfc075 cut trigger marker s1 architect review | `5367271151922ea345f2cf33467b09212df56205c425443e171171022ebbedd2` | `architect` | ✓ |
| `209` | 2026-12-23 | review 204 n4 rfc index path architect review | `92b2518b7c979031bc9e1fdd5ef93370c2fc0357fc1914d3b5e9ba82d99c9388` | `architect` |  |
| `210` | 2026-12-23 | cycle directory naming s1 architect review | `7ce29401b60db5b20a0f01244cd2efe38bc19dcefa39e5cda73faccf7db27104` | `architect` |  |
| `211` | 2026-12-23 | register closure checks s1 architect review | `d79da3b99378b6d819a3571818987e6effe110225ab0b32109fa187c0d79a0a0` | `architect` | ✓ |
| `212` | 2026-12-23 | 0.33.0 s0 s1 architect review | `ccdd327441494de77f2357fb08f731b697ebea2f374c68b50df5822bf2c33c49` | `architect` | ✓ |
| `213` | 2026-12-24 | 0.33.0 s2 architect review | `3fc62e2c6a4839fdf2718144710dd69b04a76529801d5c48a5b90625e8170472` | `architect` | ✓ |
| `214` | 2026-12-24 | 0.33.0 s2 round 2 architect review | `6cee32eac2100712090a6d71cf3f17c248c869db722fb834db8415e886c709fa` | `architect` | ✓ |
| `215` | 2026-12-24 | 0.33.0 s2 go withdrawn architect review | `3d8f2d467d5292049b6cbf28a334cfc202ba3a365e21ec15905d01f781c775c3` | `architect` | ✓ |
| `216` | 2026-12-24 | 0.33.0 s2 round 3 architect review | `57dcdde1bda512f59f6354fda7c1f23e0e9ce7b437e0d67122e254b4ed0284f4` | `architect` | ✓ |
| `217` | 2026-12-24 | 0.33.0 s2 round 4 architect review | `dd392f7c5235826c2c78d8678e951649e173d7178f3ea858cf7b86c00012324f` | `architect` | ✓ |
| `218` | 2026-12-24 | 0.33.0 s3 architect review | `5478640270b62d661768d2acf0c5083dbeca624f199be5744246fa4eb78f7a10` | `architect` | ✓ |
| `219` | 2026-12-24 | 0.33.0 s4 architect review | `0652486aa933af3e9eb5ee0e7c0baef3974e2234e116997e553c1e1cdf64fea6` | `architect` | ✓ |
| `220` | 2026-12-24 | 0.33.0 s5 architect review | `62f803bbbb9f81107fe0779038cac959af3bc28ec915de11e46c8ea06064b0eb` | `architect` | ✓ |
| `221` | 2026-12-24 | 0.33.0 s6 architect review | `c76979e6665b2772a5e6af963b6990f2b2f3a8def3a75d49057152afe33c765c` | `architect` |  |
| `222` | 2026-12-27 | 0.34.0 s1 architect review | `5ab416d815d880abb73429179d21cde94ccbcc9fb4f371db52e5bcd09b7d3b42` | `architect` |  |
| `223` | 2026-12-27 | 0.34.0 s2 architect review | `733078cc377c9ed42d80d20374f3f5004e05cdba307639704d9439b2c7f9699f` | `architect` |  |
| `224` | 2026-12-27 | 0.34.0 s2 second round architect review | `38d9efa45e8bf39549a0e45208a15044e8d553c300700469f36fafb71a0a35e0` | `architect` |  |
| `225` | 2026-12-28 | 0.34.0 s3a architect review | `992ef2b40447c46f64628f5306e6171745a385d61b3b3870d1ca9e05424fa419` | `architect` |  |
| `226` | 2026-12-28 | 0.34.0 s3b architect review | `b341e624cf70f7aaef65fa92b4b08c5611a06df98cf1a657c6e553bdf6b9c2b7` | `architect` |  |
| `227` | 2026-12-29 | 0.34.0 s4a architect review | `47a4ca9b02fc8bd13b018caa7fe7473b0ef7296a7d907c1ffbe317af48b4dbc6` | `architect` |  |
| `228` | 2026-12-30 | 0.34.0 s4b architect review | `a0460682135099166fe4dea01799a80abe03706169847880572dacbb6e4fdd1b` | `architect` |  |
| `229` | 2026-12-30 | 0.34.0 s4b correction architect review | `f56489f7f488ace8ef11610d3b89adf82c4dc754a4e10a8e5d9f8f520fb0af23` | `architect` |  |
| `230` | 2026-12-30 | 0.34.0 s4b final architect review | `394b43f5d0bd3577f031d3de57f58415007972114af8810e34d43272f1dcca57` | `architect` |  |
| `231` | 2026-12-31 | 0.34.0 s5 architect review | `5b92a754da658ac7e0d8018c1f45c8136de2e642274f21211a7e83362bf766cd` | `architect` |  |
| `232` | 2026-12-31 | 0.34.0 s5 correction architect review | `99f95c4d8262595938ec5d7ccf0685ebe67d1f2fc3c2c6081a57b264875e9749` | `architect` |  |
| `233` | 2026-12-31 | 0.34.0 s5 modes architect review | `bd5da76dbda91ac42631531cb07cfebcd0aabef8576279b23faa3e816fca3f3a` | `architect` |  |
| `234` | 2027-01-02 | 0.34.0 s6 architect review | `bf4520e49cd4d8b79f85dc388467ce855c6ef363a04297fd514edc2b4639077b` | `architect` |  |
| `235` | 2027-01-02 | 0.34.0 s6 correction architect review | `0ef68af00f5bf03ecc986a2d28de1f7591e0eb3cc15f37b720d1d7ad0326ca60` | `architect` |  |
| `—` | — | loeres rfc009 architect design review v1 | `d80d14533252eae46b7198abcaeceeb1e9dec1389cb0becc61118b03f027bedc` | `unrecorded` |  |
| `—` | — | loeres rfc009 impl decision and patch review v1 | `80908d7680c8d5ce14be6553b7c25e0e7ab51f96c5817a54591ef908073f16ca` | `unrecorded` |  |
| `—` | — | loeres rfc010 xtask verification governance review v0.1 | `d017955a2f268118a1d2457c89178d1400f6061ba15d06f52c95f2ac081cdc20` | `unrecorded` |  |
| `—` | — | loeres rfc011 design freeze review v0.1 | `123d0c51ff8ed29fc0cfbab10af69ea0227ca2a80ca7bc1ecc29166d31a9e551` | `unrecorded` |  |
| `—` | — | loeres rfc013 design freeze review v0.1 | `7636d43b31f04749be20bfc309b3059cad12e0a60f719825d76ad94e5a83911e` | `unrecorded` |  |
| `—` | — | loeres rfc015 design freeze review v0.1 | `904eaa331478a0d7281d912240bb8762f2c94ad0f8c4d298032c8519f9888625` | `unrecorded` |  |
| `—` | — | loeres rfc015 patched design freeze review v0.1 | `6867bc46115912adb9c30e1f3e70b42d8f0b7a1fdb893e333e1359bb51ccb2a6` | `unrecorded` |  |
| `—` | — | loeres rfc017 design draft review v0.1 | `13ca5086e124ebc6afc21ab06ee0c42250e7d633dbedc30ffd82909a3f0e9aab` | `unrecorded` |  |
| `—` | — | loeres rfc017 trusted cache conformance fixtures | `9f4578d29b1eae8bec3590b29fbf616393be336f01c3895fcb15a3cf3eff4cd2` | `unrecorded` |  |
| `—` | — | loeres rfc018 architect review v1 | `854fb09ac472fcb568b751fbed24327529a1c382d62f9482596b77ab976089a1` | `unrecorded` |  |
| `—` | — | loeres v0.19.0 rfc015 implementation review v0.1 | `75c76ec613935338b5b1c32bfe2889f1576cd7bec4b114ea86fbfc4813045708` | `unrecorded` |  |
| `—` | — | loeres v0.20.0 rfc017 implementation review v0.1 | `1e966e1e586040c365c189fa80db98264fc7cf2d1695e5b55d1fe8216a8f0f33` | `unrecorded` |  |

## Summary

Counts are not recorded here. `cargo xtask review-evidence` reports the
registered row count, the distinct citations it resolved, the unresolved ones,
and the near-miss count on every run, and its output is the authority. A
hand-maintained echo of a derived number is debt: it drifts, and policing it
would mean enforcing a restatement rather than the thing itself (Amendment 3
follow-up, architect review 045). The **Cited in release** column is the
exception, and only because it is now itself enforced against the derived set
rather than remembered (§0.5).

### Author-tier provenance

Tiers were captured at request time or set by direct project-owner statement,
never reconstructed from a filename, a title, or a review's own
self-description.

- `036` and `037` are `implementer`, on direct project-owner statement
  (2026-09-12). They had been requested and cited as independent architecture
  review; the correction is the incident that motivated this column.
- `038`–`042` are `architect`, on direct project-owner statement (2026-09-12),
  following the `036`/`037` precedent.
- `043` onward are `architect`, on the owner's explicit authorization of the
  architect to perform those reviews.
- Every other row is `unrecorded`: provenance was not captured when the review
  was requested, and `unrecorded` is the honest value rather than a guess.

No row awaits owner confirmation.
