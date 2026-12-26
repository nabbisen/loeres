# loeres-backend-static

Fixed-size, allocation-free storage and borrowed views over caller-owned memory for the edge.

- **Environment:** `#![no_std]`, no `alloc`
- **Depends on:** `loeres`

## Public surface

- `array` (feature `owned-arrays`): `FixedVector` and `FixedMatrix`, whose sizes
  are part of their types, implementing the `loeres` access contracts, the
  contiguous ones included.
- `view`: borrowed contiguous vector and matrix views over caller-owned memory.
- `dimension`: the dimension descriptors.
- `workspace`: `WorkspaceFootprint`, the size of a block of storage in bytes,
  implemented by the owned arrays.

There are no strided, column or sub-matrix views. No feature enables `std`,
`alloc`, server storage, async, logging or FFI.

## Features

Off unless marked *on*. A feature marked *reserved; no effect yet* is declared but
gates no code today: enabling it changes nothing.

| Feature | Default | What it does |
|---|---|---|
| `owned-arrays` | off | owned fixed-size wrappers around arrays; no heap allocation |
| `static-views` | off | reserved; no effect yet |
| `diagnostic-snapshot` | off | reserved; no effect yet |

See the workspace [README](https://github.com/nabbisen/loeres), the [architecture](https://github.com/nabbisen/loeres/blob/main/docs/src/architecture.md)
chapter, and the [RFC index](https://github.com/nabbisen/loeres/blob/main/rfcs/README.md).

Licensed under Apache-2.0.
