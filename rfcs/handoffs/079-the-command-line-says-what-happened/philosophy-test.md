# RFC 079 against the owner's philosophy

**Architect, 2026-12-24.** Asked for by the owner on accepting the RFC. The two tests:

1. *finally clean, safe and secure, and robust and sophisticated design*;
2. *APIs and UI/UX for users not to be confused by or misunderstand*.

This time the binary was built and given files: ordinary ones, each refusal path, overflow during a
solve, hostile nesting and large files, on this tree and on `0.32.1`. Each line it printed was read
as a stranger would read it.

| part | verdict | |
|---|---|---|
| §3.1 `converged` | **failed**, twice | `converged, but refused` also exists and was not considered. The word alone still reads as *found the minimum* to someone who does not open the book. |
| §3.2 numbers | passes | Less tidy. Nothing is hidden. |
| §3.3 status `1` | passes, completed | Extended to the third case. |
| §3.4 limits | **failed** | 64 MiB could take nearly 7 GiB to read. My figures had measured solving, not reading. |
| §3.5 shape errors | passes | |
| §3.6 finiteness | passes; its exit criterion **failed** | |
| §3.7 `--help` | **failed** | It would have listed keys without saying what is minimized. `½` decides every answer. |
| the rule itself | **failed** | An overflow during a solve printed `overflow` and nothing else, on `main`. |
| the rule itself | **failed**, smaller | Messages named `u32`, `suggested_step_scale` and `clamp`. |

All are corrected in Amendment 1.

**Later, review 219:** the reading figure was again measured on one shape only. Long dotted keys
take 2.9 GiB at the 8 MiB limit, not under 850 MiB (RFC Amendment 2).

## Held up

- Deeply nested arrays and tables are refused as invalid TOML, not crashed on.
- Other overflow during a solve still names what happened.

## The regression is also a miss of review 214

The slice that introduced it was reviewed Go. Its reviews looked at the kernels and not at what the
command line says when a kernel's error changes. **For later slices:** a change to which error a
kernel returns is checked at the command line too.

## Found and not fixed here

- A run can take hours and print nothing: `max_iterations` times `projection_max_sweeps` is 5·10⁸
  sweeps at the defaults. Read, not run. Time limits are `0.34.0`'s work.
- `converged` can be far from the minimum. It is now said; the criterion is `0.34.0`'s work.

## What the test does not establish

It is the architect testing the architect's own design. The proposed messages do not exist yet, so
they were judged as text; review of the slice reads them as printed.
