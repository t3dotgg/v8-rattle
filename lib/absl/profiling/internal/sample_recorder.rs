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
    AtomicPtr, MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_RELAXED, MEMORY_ORDER_RELEASE, __atomic_base, atomic,
};
use crate::third_party::abseil_cpp::absl::container::internal::hashtablez_sampler::HashtablezInfo;
use rt::{Place as _, Ptr, Text as _};

/// Sample<T> that has members required for linking samples in the linked list of
/// samples maintained by the SampleRecorder.  Type T defines the sampled data.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Sample {
    /// Guards the ability to restore the sample to a pristine state.  This
    /// prevents races with sampling and resurrecting an object.
    pub init_mu: Mutex,
    pub next: Ptr<HashtablezInfo>,
    pub dead: Ptr<HashtablezInfo>,
    /// How many sampling events were required to sample this one.
    pub weight: isize,
}

impl Sample {
    #[inline]
    pub unsafe fn new() -> Self { Self { init_mu: Mutex::new(), next: Ptr::null(), dead: Ptr::null(), weight: 0 } }
}

#[cfg(not(feature = "libv8.so"))]
/// Holds samples and their associated stack traces with a soft limit of
/// `set_hashtablez_max_samples()`.
///
/// Thread safe.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashtablezSampler {
    pub dropped_samples: atomic<usize, __atomic_base<usize>>,
    pub size_estimate: atomic<usize, __atomic_base<usize>>,
    pub max_samples: atomic<usize, __atomic_base<usize>>,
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
    pub all: AtomicPtr<Ptr<HashtablezInfo>>,
    pub graveyard: HashtablezInfo,
    pub dispose: AtomicPtr<Option<unsafe fn(*const HashtablezInfo)>>,
}

impl HashtablezSampler {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn construct(&self) {
        self.m().dropped_samples = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().size_estimate = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().max_samples = atomic::<usize, __atomic_base<usize>>::from_value((1i32 << 20) as usize);
        self.m().all = AtomicPtr::<Ptr<HashtablezInfo>>::from_value(Ptr::null());
        self.graveyard.construct();
        self.m().dispose = AtomicPtr::<Option<unsafe fn(*const HashtablezInfo)>>::from_value(None);
        rt::object!(l = MutexLock::construct(self.graveyard.init_mu.p()));
        self.m().graveyard.dead = self.graveyard.p();
    }

    pub unsafe fn push_new(&self, sample: Ptr<HashtablezInfo>) {
        sample.m().next = self.all.load(MEMORY_ORDER_RELAXED);
        while !self.all.compare_exchange_weak_with_memory_order(
            sample.next.p(),
            sample,
            MEMORY_ORDER_RELEASE,
            MEMORY_ORDER_RELAXED,
        ) {}
    }

    pub unsafe fn push_dead(&self, sample: Ptr<HashtablezInfo>) {
        let dispose = self.dispose.load(MEMORY_ORDER_RELAXED);
        if dispose.is_some() {
            rt::known(dispose)(sample.raw());
        }
        rt::object!(graveyard_lock = MutexLock::construct(self.graveyard.init_mu.p()));
        rt::object!(sample_lock = MutexLock::construct(sample.init_mu.p()));
        sample.m().dead = self.graveyard.dead;
        self.m().graveyard.dead = sample;
    }

    pub unsafe fn pop_dead(
        &self,
        args: isize,
        args_2: usize,
        args_3: usize,
        args_4: usize,
        args_5: u16,
    ) -> Ptr<HashtablezInfo> {
        let sample: Ptr<HashtablezInfo>;
        {
            rt::object!(graveyard_lock = MutexLock::construct(self.graveyard.init_mu.p()));
            // The list is circular, so eventually it collapses down to
            //   graveyard.dead == &graveyard
            // when it is empty.
            sample = self.graveyard.dead;
            if sample == self.graveyard.p() {
                return Ptr::null();
            }
            self.m().graveyard.dead = sample.dead;
            // Release the global graveyard lock early, before the potentially slow
            // preparation.
        }
        // `sample` is detached from the graveyard and will not be used in pop_dead.
        // SampleRecorder<T>::iterate will acquire per sample lock, so there will be
        // no data race either.
        rt::object!(sample_lock = MutexLock::construct(sample.init_mu.p()));
        // Note: consider prepare_for_sampling out of the lock.
        // Currently many clients have prepare_for_sampling marked as
        // ABSL_EXCLUSIVE_LOCKS_REQUIRED.
        sample.prepare_for_sampling(args, args_2, args_3, args_4, args_5);
        sample.m().dead = Ptr::null();
        sample
    }

    /// Registers for sampling.  Returns an opaque registration info.
    pub unsafe fn register(
        &self,
        args: Ptr<isize>,
        args_2: Ptr<usize>,
        args_3: Ptr<usize>,
        args_4: Ptr<usize>,
        args_5: Ptr<u16>,
    ) -> Ptr<HashtablezInfo> {
        let size = self.size_estimate.fetch_add(1, MEMORY_ORDER_RELAXED);
        if size > self.max_samples.load(MEMORY_ORDER_RELAXED) {
            self.size_estimate.fetch_sub(1, MEMORY_ORDER_RELAXED);
            self.dropped_samples.fetch_add(1, MEMORY_ORDER_RELAXED);
            return Ptr::null();
        }
        let mut sample = self.pop_dead(*args, *args_2, *args_3, *args_4, *args_5);
        if sample.is_null() {
            // Resurrection failed.  Hire a new warlock.
            let p = rt::operator_new(size_of::<HashtablezInfo>()).cast::<HashtablezInfo>();
            p.construct();
            sample = p;
            {
                rt::object!(sample_lock = MutexLock::construct(sample.init_mu.p()));
                // If flag initialization happens to occur (perhaps in another thread)
                // while in this block, it will lock `graveyard` which is usually always
                // locked before any sample. This will appear as a lock inversion.
                // However, this code is run exactly once per sample, and this sample
                // cannot be accessed until after it is returned from this method.  This
                // means that this lock state can never be recreated, so we can safely
                // inform the deadlock detector to ignore it.
                forget_deadlock_info(sample.init_mu.p().raw());
                sample.prepare_for_sampling(*args, *args_2, *args_3, *args_4, *args_5);
            }
            self.push_new(sample);
        }
        sample
    }

    /// Unregisters the sample.
    pub unsafe fn unregister(&self, sample: Ptr<HashtablezInfo>) {
        self.push_dead(sample);
        self.size_estimate.fetch_sub(1, MEMORY_ORDER_RELAXED);
    }

    pub unsafe fn set_max_samples(&self, max: usize) { self.max_samples.store(max, MEMORY_ORDER_RELEASE); }

    pub unsafe fn get_max_samples(&self) -> usize { self.max_samples.load(MEMORY_ORDER_ACQUIRE) }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../../embed/lib/absl/profiling/internal/sample_recorder.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
