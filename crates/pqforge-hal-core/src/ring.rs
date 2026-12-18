//! Fixed-capacity single-producer/single-consumer descriptor ring.
//!
//! The ring stores descriptor words in atomics, so concurrent `push` from one
//! producer context and `pop` from one consumer context are data-race-free
//! without `unsafe`. Indices use acquire/release ordering: the producer owns
//! the slot at `tail` until it publishes the new tail, and the consumer owns
//! the slot at `head` until it publishes the new head.
//!
//! Sequence numbers start at one and increase by exactly one per accepted
//! descriptor; the ring rejects gaps and duplicates on both sides.

use core::sync::atomic::{AtomicU32, AtomicUsize, Ordering};

use pqforge_hal_regs::{Error, Result};

use crate::descriptor::{DESCRIPTOR_WORDS, Descriptor};

const DETAIL_RING_FULL: u32 = 0x0701;
const DETAIL_RING_EMPTY: u32 = 0x0702;
const DETAIL_SLOT: u32 = 0x0703;
const DETAIL_SEQUENCE: u32 = 0x0704;
const DETAIL_SEQUENCE_OVERFLOW: u32 = 0x0705;

/// One descriptor-sized slot of atomic words.
struct DescriptorSlot {
    words: [AtomicU32; DESCRIPTOR_WORDS],
}

impl DescriptorSlot {
    const fn new() -> Self {
        Self {
            words: [const { AtomicU32::new(0) }; DESCRIPTOR_WORDS],
        }
    }

    fn store(&self, words: [u32; DESCRIPTOR_WORDS]) {
        for (slot, word) in self.words.iter().zip(words.iter()) {
            slot.store(*word, Ordering::Relaxed);
        }
    }

    fn load(&self) -> [u32; DESCRIPTOR_WORDS] {
        let mut words = [0_u32; DESCRIPTOR_WORDS];
        for (slot, word) in self.words.iter().zip(words.iter_mut()) {
            *word = slot.load(Ordering::Relaxed);
        }
        words
    }
}

/// A fixed-capacity SPSC ring of validated descriptors.
///
/// `N` slots hold at most `N - 1` descriptors. Values of `N` below two are
/// degenerate but safe: the ring reports itself full and every push fails.
pub struct DescriptorRing<const N: usize> {
    slots: [DescriptorSlot; N],
    head: AtomicUsize,
    tail: AtomicUsize,
    last_pushed: AtomicU32,
    last_popped: AtomicU32,
}

impl<const N: usize> DescriptorRing<N> {
    /// Creates an empty ring.
    pub const fn new() -> Self {
        Self {
            slots: [const { DescriptorSlot::new() }; N],
            head: AtomicUsize::new(0),
            tail: AtomicUsize::new(0),
            last_pushed: AtomicU32::new(0),
            last_popped: AtomicU32::new(0),
        }
    }

    /// Returns the maximum number of queued descriptors.
    pub const fn capacity(&self) -> usize {
        N.saturating_sub(1)
    }

    /// Returns the number of queued descriptors.
    ///
    /// Concurrently with a producer or consumer this is a snapshot.
    pub fn len(&self) -> usize {
        let head = self.head.load(Ordering::Acquire);
        let tail = self.tail.load(Ordering::Acquire);
        if tail >= head {
            tail - head
        } else {
            N.saturating_sub(head.saturating_sub(tail))
        }
    }

    /// Returns `true` when no descriptor is queued.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Returns `true` when no further descriptor can be queued.
    pub fn is_full(&self) -> bool {
        self.len() >= self.capacity()
    }

    /// Queues one validated descriptor.
    ///
    /// Call from exactly one producer context. Sequence numbers must start at
    /// one and increase by one.
    ///
    /// # Errors
    ///
    /// Returns [`ErrorCode::InvalidState`] when the ring is full,
    /// [`ErrorCode::InvalidArgument`] for a sequence gap, and
    /// [`ErrorCode::Overflow`] after the sequence space is exhausted.
    ///
    /// [`ErrorCode::InvalidState`]: pqforge_hal_regs::ErrorCode::InvalidState
    /// [`ErrorCode::InvalidArgument`]: pqforge_hal_regs::ErrorCode::InvalidArgument
    /// [`ErrorCode::Overflow`]: pqforge_hal_regs::ErrorCode::Overflow
    pub fn push(&self, descriptor: Descriptor) -> Result<()> {
        descriptor.validate()?;
        let tail = self.tail.load(Ordering::Relaxed);
        let next = Self::next_index(tail);
        if self.capacity() == 0 || next == self.head.load(Ordering::Acquire) {
            return Err(Error::invalid_state(DETAIL_RING_FULL));
        }
        let expected = self
            .last_pushed
            .load(Ordering::Relaxed)
            .checked_add(1)
            .ok_or(Error::overflow(DETAIL_SEQUENCE_OVERFLOW))?;
        if descriptor.sequence() != expected {
            return Err(Error::invalid_argument(DETAIL_SEQUENCE));
        }
        let slot = self.slots.get(tail).ok_or(Error::internal(DETAIL_SLOT))?;
        slot.store(descriptor.to_words());
        self.last_pushed
            .store(descriptor.sequence(), Ordering::Relaxed);
        self.tail.store(next, Ordering::Release);
        Ok(())
    }

    /// Dequeues one descriptor.
    ///
    /// Call from exactly one consumer context.
    ///
    /// # Errors
    ///
    /// Returns [`ErrorCode::InvalidState`] when the ring is empty and
    /// [`ErrorCode::Internal`] when a queued slot fails to decode or the
    /// sequence ordering was corrupted.
    ///
    /// [`ErrorCode::InvalidState`]: pqforge_hal_regs::ErrorCode::InvalidState
    /// [`ErrorCode::Internal`]: pqforge_hal_regs::ErrorCode::Internal
    pub fn pop(&self) -> Result<Descriptor> {
        let head = self.head.load(Ordering::Relaxed);
        if head == self.tail.load(Ordering::Acquire) {
            return Err(Error::invalid_state(DETAIL_RING_EMPTY));
        }
        let slot = self.slots.get(head).ok_or(Error::internal(DETAIL_SLOT))?;
        let descriptor = Descriptor::from_words(slot.load())?;
        let expected = self
            .last_popped
            .load(Ordering::Relaxed)
            .checked_add(1)
            .ok_or(Error::overflow(DETAIL_SEQUENCE_OVERFLOW))?;
        if descriptor.sequence() != expected {
            return Err(Error::internal(DETAIL_SEQUENCE));
        }
        self.last_popped
            .store(descriptor.sequence(), Ordering::Relaxed);
        self.head.store(Self::next_index(head), Ordering::Release);
        Ok(descriptor)
    }

    fn next_index(index: usize) -> usize {
        match index.checked_add(1) {
            Some(next) if next == N => 0,
            Some(next) => next,
            None => 0,
        }
    }
}

impl<const N: usize> Default for DescriptorRing<N> {
    fn default() -> Self {
        Self::new()
    }
}
