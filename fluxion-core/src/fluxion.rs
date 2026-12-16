// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::Timestamped;
use core::fmt::Debug;

/// The standard trait for items flowing through Fluxion streams.
///
/// This trait aggregates all the necessary bounds for a type to be used
/// with Fluxion operators. It ensures the type is:
/// - Timestamped (for ordering)
/// - Thread-safe (Send + Sync)
/// - Movable (Unpin)
/// - Debuggable
/// - Orderable
/// - 'static (owned data)
///
/// # Automatic Implementation
///
/// This trait is automatically implemented for any type that satisfies the bounds.
///
/// With the `multi-threaded` feature on, which fluxion-rx's tokio, smol and
/// async-std runtimes switch on, this requires `Send + Sync`. Without it, as
/// under the WASM and Embassy runtimes, and on `wasm32`, these bounds are not
/// required.
#[cfg(all(feature = "multi-threaded", not(target_arch = "wasm32")))]
pub trait Fluxion: Timestamped + Clone + Send + Sync + Unpin + 'static + Debug + Ord
where
    Self::Inner: Clone + Send + Sync + Unpin + 'static + Debug + Ord,
{
}

#[cfg(all(feature = "multi-threaded", not(target_arch = "wasm32")))]
impl<T> Fluxion for T
where
    T: Timestamped + Clone + Send + Sync + Unpin + 'static + Debug + Ord,
    T::Inner: Clone + Send + Sync + Unpin + 'static + Debug + Ord,
{
}

#[cfg(not(all(feature = "multi-threaded", not(target_arch = "wasm32"))))]
pub trait Fluxion: Timestamped + Clone + Unpin + 'static + Debug + Ord
where
    Self::Inner: Clone + Unpin + 'static + Debug + Ord,
{
}

#[cfg(not(all(feature = "multi-threaded", not(target_arch = "wasm32"))))]
impl<T> Fluxion for T
where
    T: Timestamped + Clone + Unpin + 'static + Debug + Ord,
    T::Inner: Clone + Unpin + 'static + Debug + Ord,
{
}
