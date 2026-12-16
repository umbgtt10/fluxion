// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

/// Extension trait providing the `on_error` operator for streams.
///
/// This trait allows any stream of `StreamItem<T>` to handle errors
/// with a custom handler function.
///
/// Use [`OnErrorExt::on_error`](crate::stream::on_error::on_error_ext::OnErrorExt::on_error) to use this operator.
///
/// # Behavior
///
/// - The handler receives a reference to each error and returns:
///     - `true` to consume the error (remove from stream)
///     - `false` to propagate the error downstream
///
/// Use `on_error` for side effects (logging) or error recovery (suppression).
///
/// # Examples
///
/// ## Basic Error Consumption
///
/// ```rust
/// use fluxion_rx::stream::into_fluxion_stream::into_fluxion_stream::IntoFluxionStream;
/// use fluxion_rx::stream::on_error::on_error_ext::OnErrorExt;
/// use fluxion_test_utils::sequenced::Sequenced;
/// use futures::StreamExt;
///
/// # async fn example() {
/// let (tx, rx) = async_channel::unbounded();
/// let stream = rx.into_fluxion_stream();
///
/// let mut stream = stream
///     .on_error(|err| {
///         eprintln!("Error: {}", err);
///         true // Consume all errors
///     });
///
/// tx.try_send(Sequenced::new(1)).unwrap();
/// assert_eq!(stream.next().await.unwrap().unwrap().into_inner(), 1);
/// # }
/// ```
///
/// # See Also
///
/// - [`OnErrorExt::on_error`](crate::stream::on_error::on_error_ext::OnErrorExt::on_error)
pub mod on_error_ext;
