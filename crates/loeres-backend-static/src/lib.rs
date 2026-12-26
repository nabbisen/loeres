#![cfg_attr(docsrs, feature(doc_cfg))]
//! `loeres-backend-static` — fixed-size, allocation-free storage for the edge.
//!
//! `#![no_std]`, no `alloc`. Owned fixed arrays, and borrowed views over
//! caller-owned memory (peripheral buffers, DMA regions, state an RTOS control
//! loop owns), which implement the `loeres` access contracts and report
//! [`dimension::DimensionKind::Static`]. Depends on `loeres` only.
//!
//! - [`dimension`]: the dimension descriptors.
//! - [`view`]: borrowed contiguous views with sizes fixed at compile time.
//! - [`workspace`]: [`workspace::WorkspaceFootprint`], the size of a block of
//!   storage in bytes.
//! - `array` (feature `owned-arrays`): the owned `FixedVector` and `FixedMatrix`,
//!   which also implement `WorkspaceFootprint`.
//!
//! The `static-views` and `diagnostic-snapshot` features are reserved and add
//! nothing: there are no strided, column or sub-matrix views.
#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]

#[cfg(feature = "owned-arrays")]
#[cfg_attr(docsrs, doc(cfg(feature = "owned-arrays")))]
pub mod array;
pub mod dimension;
pub mod view;
pub mod workspace;
