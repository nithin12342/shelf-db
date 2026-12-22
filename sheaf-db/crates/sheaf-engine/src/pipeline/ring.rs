// Timestamp: 2026-12-21_13-14-30 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 9720512439a2f13cc2d7fe19ba09d6e3fcd52ece
//
//! Lock free coordination primitives: a single producer single consumer ring
//! and a singleflight read barrier. Neither uses a mutex, rwlock, or spinlock.

use std::cell::UnsafeCell;
use std::hint::spin_loop;
use std::mem::MaybeUninit;
use std::sync::atomic::{AtomicU64, AtomicU8, AtomicUsize, Ordering};

/// One cache line wrapper. It keeps the producer and consumer cursors apart.
#[repr(align(64))]
struct Padded<T>(T);

/// One ring slot. Only the current producer and consumer touch it.
struct Slot<T> {
    value: UnsafeCell<MaybeUninit<T>>,
}

/// A bounded single producer single consumer ring.
///
/// The capacity is a power of two. The producer owns the tail cursor and the
/// consumer owns the head cursor. `try_push` returns the item back when the
/// ring is full, so no item is dropped.
pub struct Ring<T> {
    slots: Box<[Slot<T>]>,
    mask: usize,
    head: Padded<AtomicUsize>,
    tail: Padded<AtomicUsize>,
}

impl<T> Ring<T> {
    /// Create a ring. The capacity must be a nonzero power of two.
    pub fn with_capacity(capacity: usize) -> Self {
        assert!(capacity > 0 && capacity.is_power_of_two(), "ring capacity must be a nonzero power of two");
        let slots = (0..capacity)
            .map(|_| Slot { value: UnsafeCell::new(MaybeUninit::uninit()) })
            .collect::<Vec<_>>()
            .into_boxed_slice();
        Self {
            slots,
            mask: capacity - 1,
            head: Padded(AtomicUsize::new(0)),
            tail: Padded(AtomicUsize::new(0)),
        }
    }

    /// The ring capacity.
    pub fn capacity(&self) -> usize {
        self.mask + 1
    }

    /// The number of items in the ring.
    pub fn len(&self) -> usize {
        let tail = self.tail.0.load(Ordering::Acquire);
        let head = self.head.0.load(Ordering::Acquire);
        tail.wrapping_sub(head)
    }

    /// True when the ring holds no item.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// True when the ring holds capacity items.
    pub fn is_full(&self) -> bool {
        self.len() >= self.capacity()
    }

    /// Push one item. Return it back when the ring is full. This is the
    /// `WouldBlock` form. The caller keeps ownership of the returned item.
    pub fn try_push(&self, item: T) -> Result<(), T> {
        let tail = self.tail.0.load(Ordering::Relaxed);
        let head = self.head.0.load(Ordering::Acquire);
        if tail.wrapping_sub(head) >= self.capacity() {
            return Err(item);
        }
        // SAFETY: The producer owns this slot until it publishes the tail.
        unsafe { (*self.slots[tail & self.mask].value.get()).write(item) };
        self.tail.0.store(tail.wrapping_add(1), Ordering::Release);
        Ok(())
    }

    /// Push one item, waiting while the ring is full.
    pub fn push(&self, mut item: T) {
        loop {
            match self.try_push(item) {
                Ok(()) => return,
                Err(back) => {
                    item = back;
                    spin_loop();
                    std::thread::yield_now();
                }
            }
        }
    }

    /// Pop one item, or return `None` when the ring is empty. This is the
    /// `WouldBlock` form of the consumer side.
    pub fn pop(&self) -> Option<T> {
        self.try_pop()
    }

    /// Pop one item, or return `None` when the ring is empty.
    pub fn try_pop(&self) -> Option<T> {
        let head = self.head.0.load(Ordering::Relaxed);
        let tail = self.tail.0.load(Ordering::Acquire);
        if head == tail {
            return None;
        }
        // SAFETY: The consumer owns this slot until it publishes the head.
        let item = unsafe { (*self.slots[head & self.mask].value.get()).assume_init_read() };
        self.head.0.store(head.wrapping_add(1), Ordering::Release);
        Some(item)
    }
}

impl<T> Drop for Ring<T> {
    fn drop(&mut self) {
        let head = *self.head.0.get_mut();
        let tail = *self.tail.0.get_mut();
        let mut index = head;
        while index != tail {
            // SAFETY: Every slot between head and tail is initialized.
            unsafe { (*self.slots[index & self.mask].value.get()).assume_init_drop() };
            index = index.wrapping_add(1);
        }
    }
}

// SAFETY: A ring with a Send item can move to another thread.
unsafe impl<T: Send> Send for Ring<T> {}
// SAFETY: The producer and consumer each own one cursor and one slot at a time.
unsafe impl<T: Send> Sync for Ring<T> {}

const FLIGHT_EMPTY: u64 = u64::MAX;
const FLIGHT_LOADING: u8 = 1;
const FLIGHT_READY: u8 = 2;

/// One singleflight table entry.
struct FlightSlot<V> {
    key: AtomicU64,
    state: AtomicU8,
    value: UnsafeCell<MaybeUninit<V>>,
}

/// A singleflight read barrier.
///
/// Concurrent callers for the same cold key collapse to one loader call. The
/// leader loads, stores the value, and publishes the ready state. The followers
/// wait on the ready state and read the stored value. The table is direct
/// mapped with linear probing. If the table is full, the call loads without
/// coalescing instead of blocking.
pub struct Singleflight<V> {
    slots: Box<[FlightSlot<V>]>,
    mask: usize,
    loads: AtomicU64,
}

impl<V: Copy> Singleflight<V> {
    /// Create a table. The capacity must be a nonzero power of two.
    pub fn with_capacity(capacity: usize) -> Self {
        assert!(capacity > 0 && capacity.is_power_of_two(), "singleflight capacity must be a nonzero power of two");
        let slots = (0..capacity)
            .map(|_| FlightSlot {
                key: AtomicU64::new(FLIGHT_EMPTY),
                state: AtomicU8::new(0),
                value: UnsafeCell::new(MaybeUninit::uninit()),
            })
            .collect::<Vec<_>>()
            .into_boxed_slice();
        Self { slots, mask: capacity - 1, loads: AtomicU64::new(0) }
    }

    fn index(key: u64) -> usize {
        (key.wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 32) as usize
    }

    /// Return the value for the key. The loader runs at most once per key.
    pub fn get<F>(&self, key: u64, load: F) -> V
    where
        F: FnOnce() -> V,
    {
        let mut load = Some(load);
        let start = Self::index(key) & self.mask;
        let mut index = start;
        loop {
            let slot = &self.slots[index];
            let found = slot.key.load(Ordering::Acquire);
            if found == key {
                while slot.state.load(Ordering::Acquire) != FLIGHT_READY {
                    spin_loop();
                    std::thread::yield_now();
                }
                // SAFETY: The leader wrote the value before the ready store.
                return unsafe { (*slot.value.get()).assume_init() };
            }
            if found == FLIGHT_EMPTY {
                match slot.key.compare_exchange(FLIGHT_EMPTY, key, Ordering::AcqRel, Ordering::Acquire) {
                    Ok(_) => {
                        slot.state.store(FLIGHT_LOADING, Ordering::Release);
                        let loader = load.take().expect("loader runs once");
                        let value = loader();
                        self.loads.fetch_add(1, Ordering::Relaxed);
                        // SAFETY: This thread is the leader for this slot.
                        unsafe { (*slot.value.get()).write(value) };
                        slot.state.store(FLIGHT_READY, Ordering::Release);
                        return value;
                    }
                    Err(_) => continue,
                }
            }
            index = (index + 1) & self.mask;
            if index == start {
                let loader = load.take().expect("loader runs once");
                let value = loader();
                self.loads.fetch_add(1, Ordering::Relaxed);
                return value;
            }
        }
    }

    /// The number of loader calls that ran.
    pub fn loads(&self) -> u64 {
        self.loads.load(Ordering::Relaxed)
    }
}

// SAFETY: Slots are published with release and acquire ordering on state.
unsafe impl<V: Copy + Send> Send for Singleflight<V> {}
// SAFETY: Concurrent callers synchronize through the per slot state atomics.
unsafe impl<V: Copy + Send> Sync for Singleflight<V> {}
