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
// What libv8.so has in another form than lib/absl/profiling/internal/sample_recorder.rs, or alone.

use super::*;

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
    pub all: AtomicPtr<*mut HashtablezInfo, __cxx_atomic_base_impl<*mut HashtablezInfo>>,
    pub graveyard: HashtablezInfo,
    pub dispose: AtomicPtr<
        Option<unsafe fn(*const HashtablezInfo)>,
        __cxx_atomic_base_impl<Option<unsafe fn(*const HashtablezInfo)>>,
    >,
}

impl HashtablezSampler {
    pub unsafe fn construct(this: *mut Self) {
        (*this).dropped_samples = atomic::<usize, AtomicBaseTrue<usize>>::from_d(0);
        (*this).size_estimate = atomic::<usize, AtomicBaseTrue<usize>>::from_d(0);
        (*this).max_samples = atomic::<usize, AtomicBaseTrue<usize>>::from_d((1i32 << 20) as usize);
        (*this).all = AtomicPtr::<*mut HashtablezInfo, __cxx_atomic_base_impl<*mut HashtablezInfo>>::from_d(
            std::ptr::null_mut::<HashtablezInfo>(),
        );
        HashtablezInfo::construct(&raw mut (*this).graveyard);
        (*this).dispose = AtomicPtr::<
            Option<unsafe fn(*const HashtablezInfo)>,
            __cxx_atomic_base_impl<Option<unsafe fn(*const HashtablezInfo)>>,
        >::from_d(None);
        rt::object!(l = MutexLock::construct(&raw mut (*(&raw mut (*this).graveyard as *mut Sample)).init_mu));
        (*(&raw mut (*this).graveyard as *mut Sample)).dead = &raw mut (*this).graveyard;
    }
}
