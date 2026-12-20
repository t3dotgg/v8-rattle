// Copyright 2018 The Abseil Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// -----------------------------------------------------------------------------
// File: sample_recorder.h
// -----------------------------------------------------------------------------
//
// This header file defines a lock-free linked list for recording samples
// collected from a random/stochastic process.
//
// This utility is internal-only. Use at your own risk.
//
// From third_party/abseil-cpp/absl/profiling/internal/sample_recorder.h

use crate::imports::forget_deadlock_info;
use crate::lib::absl::synchronization::mutex::{Mutex, MutexLock};
use crate::lib::atomic::{
    AtomicBaseTrue, AtomicPtr, MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_RELAXED, MEMORY_ORDER_RELEASE, __atomic_base,
    __cxx_atomic_base_impl, atomic,
};
use crate::third_party::abseil_cpp::absl::container::internal::hashtablez_sampler::HashtablezInfo;

/// Sample<T> that has members required for linking samples in the linked list of
/// samples maintained by the SampleRecorder.  Type T defines the sampled data.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Sample {
    /// Guards the ability to restore the sample to a pristine state.  This
    /// prevents races with sampling and resurrecting an object.
    pub init_mu: Mutex,
    pub next: *mut HashtablezInfo,
    pub dead: *mut HashtablezInfo,
    /// How many sampling events were required to sample this one.
    pub weight: isize,
}

impl Sample {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            init_mu: Mutex::new(),
            next: std::ptr::null_mut::<HashtablezInfo>(),
            dead: std::ptr::null_mut::<HashtablezInfo>(),
            weight: 0,
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
/// Holds samples and their associated stack traces with a soft limit of
/// `set_hashtablez_max_samples()`.
///
/// Thread safe.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashtablezSampler {
    pub dropped_samples: atomic<usize, AtomicBaseTrue<usize>>,
    pub size_estimate: atomic<usize, AtomicBaseTrue<usize>>,
    pub max_samples: atomic<usize, AtomicBaseTrue<usize>>,
    /// Intrusive lock free linked lists for tracking samples.
    ///
    /// `all` records all samples (they are never removed from this list) and is
    /// terminated with a `nullptr`.
    ///
    /// `graveyard.dead` is a circular linked list.  When it is empty,
    /// `graveyard.dead == &graveyard`.  The list is circular so that
    /// every item on it (even the last) has a non-null dead pointer.  This allows
    /// `iterate` to determine if a given sample is live or dead using only
    /// information on the sample itself.
    ///
    /// For example, nodes [A, B, C, D, E] with [A, C, E] alive and [B, D] dead
    /// looks like this (G is the Graveyard):
    ///
    ///           +---+    +---+    +---+    +---+    +---+
    ///    all -->| A |--->| B |--->| C |--->| D |--->| E |
    ///           |   |    |   |    |   |    |   |    |   |
    ///   +---+   |   | +->|   |-+  |   | +->|   |-+  |   |
    ///   | G |   +---+ |  +---+ |  +---+ |  +---+ |  +---+
    ///   |   |         |        |        |        |
    ///   |   | --------+        +--------+        |
    ///   +---+                                    |
    ///     ^                                      |
    ///     +--------------------------------------+
    pub all: AtomicPtr<*mut HashtablezInfo>,
    pub graveyard: HashtablezInfo,
    pub dispose: AtomicPtr<Option<unsafe fn(*const HashtablezInfo)>>,
}

impl HashtablezSampler {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn construct(this: *mut Self) {
        (*this).dropped_samples = atomic::<usize, AtomicBaseTrue<usize>>::from_d(0);
        (*this).size_estimate = atomic::<usize, AtomicBaseTrue<usize>>::from_d(0);
        (*this).max_samples = atomic::<usize, AtomicBaseTrue<usize>>::from_d((1i32 << 20) as usize);
        (*this).all = AtomicPtr::<*mut HashtablezInfo>::from_d(std::ptr::null_mut::<HashtablezInfo>());
        HashtablezInfo::construct(&raw mut (*this).graveyard);
        (*this).dispose = AtomicPtr::<Option<unsafe fn(*const HashtablezInfo)>>::from_d(None);
        rt::object!(l = MutexLock::construct(&raw mut (*(&raw mut (*this).graveyard as *mut Sample)).init_mu));
        (*(&raw mut (*this).graveyard as *mut Sample)).dead = &raw mut (*this).graveyard;
    }

    pub unsafe fn push_new(this: *mut Self, sample: *mut HashtablezInfo) {
        (*(sample as *mut Sample)).next = __atomic_base::<
            *mut HashtablezInfo,
            __cxx_atomic_base_impl<*mut HashtablezInfo>,
        >::load(&raw const (*this).all.base, MEMORY_ORDER_RELAXED);
        while !__atomic_base::<*mut HashtablezInfo, __cxx_atomic_base_impl<*mut HashtablezInfo>>::compare_exchange_weak_with_f(&raw mut (*this).all.base, &raw mut (*(sample as *mut Sample)).next, sample, MEMORY_ORDER_RELEASE, MEMORY_ORDER_RELAXED) {}
    }

    pub unsafe fn push_dead(this: *mut Self, sample: *mut HashtablezInfo) {
        let dispose = __atomic_base::<
            Option<unsafe fn(*const HashtablezInfo)>,
            __cxx_atomic_base_impl<Option<unsafe fn(*const HashtablezInfo)>>,
        >::load(&raw const (*this).dispose.base, MEMORY_ORDER_RELAXED);
        if dispose.is_some() {
            rt::known(dispose)(sample);
        }
        rt::object!(
            graveyard_lock = MutexLock::construct(&raw mut (*(&raw mut (*this).graveyard as *mut Sample)).init_mu)
        );
        rt::object!(sample_lock = MutexLock::construct(&raw mut (*(sample as *mut Sample)).init_mu));
        (*(sample as *mut Sample)).dead = (*(&raw mut (*this).graveyard as *mut Sample)).dead;
        (*(&raw mut (*this).graveyard as *mut Sample)).dead = sample;
    }

    pub unsafe fn pop_dead(
        this: *mut Self,
        args: isize,
        args_2: usize,
        args_3: usize,
        args_4: usize,
        args_5: u16,
    ) -> *mut HashtablezInfo {
        let sample: *mut HashtablezInfo;
        {
            rt::object!(
                graveyard_lock = MutexLock::construct(&raw mut (*(&raw mut (*this).graveyard as *mut Sample)).init_mu)
            );
            // The list is circular, so eventually it collapses down to
            //   graveyard.dead == &graveyard
            // when it is empty.
            sample = (*(&raw mut (*this).graveyard as *mut Sample)).dead;
            if sample == &raw mut (*this).graveyard {
                return std::ptr::null_mut::<HashtablezInfo>();
            }
            (*(&raw mut (*this).graveyard as *mut Sample)).dead = (*(sample as *mut Sample)).dead;
            // Release the global graveyard lock early, before the potentially slow
            // preparation.
        }
        // `sample` is detached from the graveyard and will not be used in pop_dead.
        // SampleRecorder<T>::iterate will acquire per sample lock, so there will be
        // no data race either.
        rt::object!(sample_lock = MutexLock::construct(&raw mut (*(sample as *mut Sample)).init_mu));
        // Note: consider prepare_for_sampling out of the lock.
        // Currently many clients have prepare_for_sampling marked as
        // ABSL_EXCLUSIVE_LOCKS_REQUIRED.
        HashtablezInfo::prepare_for_sampling(sample, args, args_2, args_3, args_4, args_5);
        (*(sample as *mut Sample)).dead = std::ptr::null_mut::<HashtablezInfo>();
        sample
    }

    /// Registers for sampling.  Returns an opaque registration info.
    pub unsafe fn register(
        this: *mut Self,
        args: *const isize,
        args_2: *mut usize,
        args_3: *mut usize,
        args_4: *mut usize,
        args_5: *mut u16,
    ) -> *mut HashtablezInfo {
        let size = AtomicBaseTrue::<usize>::fetch_add(&raw mut (*this).size_estimate.base, 1, MEMORY_ORDER_RELAXED);
        if size
            > __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
                &raw const (*this).max_samples.base.base,
                MEMORY_ORDER_RELAXED,
            )
        {
            AtomicBaseTrue::<usize>::fetch_sub(&raw mut (*this).size_estimate.base, 1, MEMORY_ORDER_RELAXED);
            AtomicBaseTrue::<usize>::fetch_add(&raw mut (*this).dropped_samples.base, 1, MEMORY_ORDER_RELAXED);
            return std::ptr::null_mut::<HashtablezInfo>();
        }
        let mut sample = Self::pop_dead(this, *args, *args_2, *args_3, *args_4, *args_5);
        if sample.is_null() {
            // Resurrection failed.  Hire a new warlock.
            let p = rt::operator_new(size_of::<HashtablezInfo>()) as *mut HashtablezInfo;
            HashtablezInfo::construct(p);
            sample = p;
            {
                rt::object!(sample_lock = MutexLock::construct(&raw mut (*(sample as *mut Sample)).init_mu));
                // If flag initialization happens to occur (perhaps in another thread)
                // while in this block, it will lock `graveyard` which is usually always
                // locked before any sample. This will appear as a lock inversion.
                // However, this code is run exactly once per sample, and this sample
                // cannot be accessed until after it is returned from this method.  This
                // means that this lock state can never be recreated, so we can safely
                // inform the deadlock detector to ignore it.
                forget_deadlock_info(&raw mut (*(sample as *mut Sample)).init_mu);
                HashtablezInfo::prepare_for_sampling(sample, *args, *args_2, *args_3, *args_4, *args_5);
            }
            Self::push_new(this, sample);
        }
        sample
    }

    /// Unregisters the sample.
    pub unsafe fn unregister(this: *mut Self, sample: *mut HashtablezInfo) {
        Self::push_dead(this, sample);
        AtomicBaseTrue::<usize>::fetch_sub(&raw mut (*this).size_estimate.base, 1, MEMORY_ORDER_RELAXED);
    }

    pub unsafe fn set_max_samples(this: *mut Self, max: usize) {
        __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::store(
            &raw mut (*this).max_samples.base.base,
            max,
            MEMORY_ORDER_RELEASE,
        );
    }

    pub unsafe fn get_max_samples(this: *const Self) -> usize {
        __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
            &raw const (*this).max_samples.base.base,
            MEMORY_ORDER_ACQUIRE,
        )
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../../embed/lib/absl/profiling/internal/sample_recorder.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
