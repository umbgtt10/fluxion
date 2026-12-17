// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::runtime::fluxion_task::FluxionTask;
use alloc::boxed::Box;
use core::pin::Pin;
use fluxion_core::cancellation_token::CancellationToken;
use fluxion_core::fluxion_subject::FluxionSubject;
use fluxion_core::maybe_send::MaybeSend;
use fluxion_core::maybe_send_stream::MaybeSendStream;
use fluxion_core::maybe_sync::MaybeSync;
use fluxion_core::stream_item::StreamItem;
use fluxion_core::subject_error::SubjectError;
use futures::{
    future::{select, Either},
    Stream, StreamExt,
};

/// One subscriber's stream, as [`FluxionShared::subscribe`] returns it.
pub type SharedBoxStream<T> = Pin<Box<dyn MaybeSendStream<Item = StreamItem<T>> + 'static>>;

/// A source read once by a spawned task, whose items every subscriber receives: what
/// [`share`](crate::stream::share::share_ext::ShareExt::share) returns.
///
/// The task starts reading at the first subscription and forwards each item to a
/// [`FluxionSubject`]. It closes at the source's end or first error, and when the
/// `FluxionShared` is dropped, which also cancels the task.
pub struct FluxionShared<T: Clone + MaybeSend + MaybeSync + 'static> {
    subject: FluxionSubject<T>,
    awaiting_subscriber: CancellationToken,
    _task: FluxionTask,
}

impl<T: Clone + MaybeSend + MaybeSync + 'static> FluxionShared<T> {
    /// Spawns the task that reads `source` from the first subscription;
    /// [`share`](crate::stream::share::share_ext::ShareExt::share) calls this.
    pub fn new<S>(source: S) -> Self
    where
        S: Stream<Item = StreamItem<T>> + Unpin + MaybeSend + MaybeSync + 'static,
    {
        let subject = FluxionSubject::new();
        let subject_clone = subject.clone();
        let awaiting_subscriber = CancellationToken::new();
        let first_subscription = awaiting_subscriber.clone();

        let task = FluxionTask::spawn(|cancel| async move {
            if let Either::Right(_) =
                select(cancel.cancelled(), first_subscription.cancelled()).await
            {
                let mut stream = source;
                while let Either::Right((stream_item, _)) =
                    select(cancel.cancelled(), stream.next()).await
                {
                    match stream_item {
                        Some(StreamItem::Value(v)) => {
                            if subject_clone.next(v).is_err() {
                                break;
                            }
                        }
                        Some(StreamItem::Error(e)) => {
                            let _ = subject_clone.error(e);
                            break;
                        }
                        None => {
                            break;
                        }
                    }
                }
            }
            subject_clone.close();
        });

        Self {
            subject,
            awaiting_subscriber,
            _task: task,
        }
    }

    /// Whether the shared stream has closed: the source has ended or sent an error.
    ///
    /// # Example
    ///
    /// ```
    /// use fluxion_rx::stream::share::share_ext::ShareExt;
    /// use fluxion_test_utils::helpers::test_channel;
    /// use fluxion_test_utils::sequenced::Sequenced;
    /// use futures::StreamExt;
    ///
    /// # use anyhow::Result;
    /// # #[tokio::main(flavor = "current_thread")]
    /// # async fn main() -> Result<()> {
    /// let (tx, source) = test_channel::<Sequenced<i32>>();
    /// let shared = source.share();
    /// let subscriber = shared.subscribe()?;
    /// assert!(!shared.is_closed());
    ///
    /// drop(tx);
    /// let items: Vec<_> = subscriber.collect().await;
    /// assert!(items.is_empty());
    /// assert!(shared.is_closed());
    /// # Ok(())
    /// # }
    /// ```
    pub fn is_closed(&self) -> bool {
        self.subject.is_closed()
    }

    /// A new subscriber, which receives the items read from now on; the first one starts the
    /// reading.
    ///
    /// # Errors
    ///
    /// [`SubjectError::Closed`] once the shared stream has closed.
    ///
    /// # Example
    ///
    /// ```
    /// use fluxion_core::stream_item::StreamItem;
    /// use fluxion_core::subject_error::SubjectError;
    /// use fluxion_rx::stream::share::share_ext::ShareExt;
    /// use fluxion_test_utils::helpers::test_channel;
    /// use fluxion_test_utils::sequenced::Sequenced;
    /// use futures::StreamExt;
    ///
    /// # use anyhow::Result;
    /// # #[tokio::main(flavor = "current_thread")]
    /// # async fn main() -> Result<()> {
    /// let (tx, source) = test_channel::<Sequenced<i32>>();
    /// let shared = source.share();
    /// let mut early = shared.subscribe()?;
    ///
    /// tx.unbounded_send(Sequenced::with_timestamp(1, 1))?;
    /// assert_eq!(early.next().await, Some(StreamItem::Value(Sequenced::with_timestamp(1, 1))));
    ///
    /// let late = shared.subscribe()?;
    /// tx.unbounded_send(Sequenced::with_timestamp(2, 2))?;
    /// drop(tx);
    ///
    /// let second = vec![StreamItem::Value(Sequenced::with_timestamp(2, 2))];
    /// assert_eq!(early.collect::<Vec<_>>().await, second);
    /// assert_eq!(late.collect::<Vec<_>>().await, second);
    /// assert_eq!(shared.subscribe().err(), Some(SubjectError::Closed));
    /// # Ok(())
    /// # }
    /// ```
    pub fn subscribe(&self) -> Result<SharedBoxStream<T>, SubjectError> {
        let subscriber = self.subject.subscribe()?;
        self.awaiting_subscriber.cancel();
        Ok(Box::pin(subscriber))
    }

    /// The number of subscribers; one that has been dropped leaves at the next item sent.
    ///
    /// # Example
    ///
    /// ```
    /// use fluxion_rx::stream::share::share_ext::ShareExt;
    /// use fluxion_test_utils::helpers::test_channel;
    /// use fluxion_test_utils::sequenced::Sequenced;
    /// use futures::StreamExt;
    ///
    /// # use anyhow::Result;
    /// # #[tokio::main(flavor = "current_thread")]
    /// # async fn main() -> Result<()> {
    /// let (tx, source) = test_channel::<Sequenced<i32>>();
    /// let shared = source.share();
    /// let mut kept = shared.subscribe()?;
    /// let gone = shared.subscribe()?;
    /// assert_eq!(shared.subscriber_count(), 2);
    ///
    /// drop(gone);
    /// assert_eq!(shared.subscriber_count(), 2);
    ///
    /// tx.unbounded_send(Sequenced::with_timestamp(1, 1))?;
    /// assert!(kept.next().await.is_some());
    /// assert_eq!(shared.subscriber_count(), 1);
    /// # Ok(())
    /// # }
    /// ```
    pub fn subscriber_count(&self) -> usize {
        self.subject.subscriber_count()
    }
}

impl<T: Clone + MaybeSend + MaybeSync + 'static> Drop for FluxionShared<T> {
    fn drop(&mut self) {
        self.subject.close();
    }
}
