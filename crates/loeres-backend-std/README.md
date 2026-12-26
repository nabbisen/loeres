# loeres-backend-std

Dynamic dense and sparse storage for the server. **Server-only.**

- **Environment:** `std`, heap-backed
- **Depends on:** `loeres`

## Public surface

- `dense` (feature `dense`, default): `DenseVector<S>` (a `Vec<S>`) with
  `VectorAccess` / `VectorAccessMut` / `ContiguousVectorAccess` /
  `ContiguousVectorAccessMut`; `DenseMatrix<S>` (row-major) with `MatrixAccess` /
  `MatrixAccessMut` / `ContiguousMatrixAccess`. Constructors `from_vec` /
  `from_row_major_vec` (+ `_with_options` taking `DenseIngestOptions`), plus
  `validate_finite`.
- `sparse` (feature `sparse`): `SparseMatrix<S>`, a CSR matrix with implicit-zero
  `MatrixAccess::get`, a `try_get_stored` stored-vs-implicit extension, `nnz`,
  `from_triplets` ingestion (`SparseIngestOptions`, duplicate rejection), and
  `validate_finite`.

There are no adapters to third-party numerical libraries: the features that
name them are reserved and add nothing.

## Features

Off unless marked *on*. A feature marked *reserved; no effect yet* is declared but
gates no code today: enabling it changes nothing.

| Feature | Default | What it does |
|---|---|---|
| `dense` | on | heap-backed dense storage (`DenseVector`, `DenseMatrix`) |
| `sparse` | off | heap-backed CSR sparse storage (`SparseMatrix`) |
| `serde` | off | reserved; no effect yet |
| `parallel-rayon` | off | reserved; no effect yet |
| `adapter-ndarray` | off | reserved; no effect yet |
| `adapter-nalgebra` | off | reserved; no effect yet |
| `native-linalg` | off | reserved; no effect yet |

See the workspace [README](https://github.com/nabbisen/loeres), the [architecture](https://github.com/nabbisen/loeres/blob/main/docs/src/architecture.md)
chapter, and the [RFC index](https://github.com/nabbisen/loeres/blob/main/rfcs/README.md).

Licensed under Apache-2.0.
