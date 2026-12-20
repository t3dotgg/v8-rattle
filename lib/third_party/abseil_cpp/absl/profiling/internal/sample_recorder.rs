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

use crate::imports::ForgetDeadlockInfo;
use crate::lib::__atomic::atomic::{
    __Cr___atomic_base_b8bb1, __Cr___atomic_base_fn_0_6aba9, __Cr_atomic_d82f7, __Cr_atomic_d8969,
    __atomic_base_HashtablezInfo_ptr_0, __atomic_base_usize_0,
};
use crate::lib::__atomic::memory_order::{memory_order_acquire, memory_order_relaxed, memory_order_release};
use crate::lib::third_party::abseil_cpp::absl::synchronization::mutex::{Mutex, MutexLock};
use crate::third_party::abseil_cpp::absl::container::internal::hashtablez_sampler::HashtablezInfo;

/// Sample<T> that has members required for linking samples in the linked list of
/// samples maintained by the SampleRecorder.  Type T defines the sampled data.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Sample_HashtablezInfo {
    /// Guards the ability to restore the sample to a pristine state.  This
    /// prevents races with sampling and resurrecting an object.
    pub init_mu: Mutex,
    pub next: *mut HashtablezInfo,
    pub dead: *mut HashtablezInfo,
    /// How many sampling events were required to sample this one.
    pub weight: isize,
}

impl Sample_HashtablezInfo {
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

/// Holds samples and their associated stack traces with a soft limit of
/// `SetHashtablezMaxSamples()`.
///
/// Thread safe.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashtablezSampler {
    pub dropped_samples_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    pub size_estimate_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    pub max_samples_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    /// Intrusive lock free linked lists for tracking samples.
    ///
    /// `all_` records all samples (they are never removed from this list) and is
    /// terminated with a `nullptr`.
    ///
    /// `graveyard_.dead` is a circular linked list.  When it is empty,
    /// `graveyard_.dead == &graveyard`.  The list is circular so that
    /// every item on it (even the last) has a non-null dead pointer.  This allows
    /// `Iterate` to determine if a given sample is live or dead using only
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
    ///
    pub all_: __Cr_atomic_d8969<*mut HashtablezInfo>,
    pub graveyard_: HashtablezInfo,
    pub dispose_: __Cr_atomic_d8969<Option<unsafe fn(*const HashtablezInfo)>>,
}

impl HashtablezSampler {
    pub unsafe fn ctor(this: *mut Self) {
        (*this).dropped_samples_ = __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(0);
        (*this).size_estimate_ = __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(0);
        (*this).max_samples_ =
            __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d((1i32 << 20) as usize);
        (*this).all_ = __Cr_atomic_d8969::<*mut HashtablezInfo>::new_T(std::ptr::null_mut::<HashtablezInfo>());
        HashtablezInfo::ctor(&raw mut (*this).graveyard_);
        (*this).dispose_ = __Cr_atomic_d8969::<Option<unsafe fn(*const HashtablezInfo)>>::new_T(None);
        rt::local!(l, MutexLock);
        MutexLock::ctor(l, &raw mut (*this).graveyard_.base.init_mu);
        let _l = rt::guard(l);
        (*this).graveyard_.base.dead = &raw mut (*this).graveyard_;
    }

    pub unsafe fn PushNew(this: *mut Self, sample: *mut HashtablezInfo) {
        (*sample).base.next = __atomic_base_HashtablezInfo_ptr_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).all_.base,
            memory_order_relaxed,
        );
        while !__atomic_base_HashtablezInfo_ptr_0::compare_exchange_weak_memory_order(
            &raw mut (*this).all_.base,
            &raw mut (*sample).base.next,
            sample,
            memory_order_release,
            memory_order_relaxed,
        ) {}
    }

    pub unsafe fn PushDead(this: *mut Self, sample: *mut HashtablezInfo) {
        let dispose = __Cr___atomic_base_fn_0_6aba9::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).dispose_.base,
            memory_order_relaxed,
        );
        if dispose.is_some() {
            rt::known(dispose)(sample);
        }
        rt::local!(graveyard_lock, MutexLock);
        MutexLock::ctor(graveyard_lock, &raw mut (*this).graveyard_.base.init_mu);
        let _graveyard_lock = rt::guard(graveyard_lock);
        rt::local!(sample_lock, MutexLock);
        MutexLock::ctor(sample_lock, &raw mut (*sample).base.init_mu);
        let _sample_lock = rt::guard(sample_lock);
        (*sample).base.dead = (*this).graveyard_.base.dead;
        (*this).graveyard_.base.dead = sample;
    }

    pub unsafe fn PopDead_isize_usize_usize_usize_u16(
        this: *mut Self,
        args: isize,
        args_2: usize,
        args_3: usize,
        args_4: usize,
        args_5: u16,
    ) -> *mut HashtablezInfo {
        let sample: *mut HashtablezInfo;
        {
            rt::local!(graveyard_lock, MutexLock);
            MutexLock::ctor(graveyard_lock, &raw mut (*this).graveyard_.base.init_mu);
            let _graveyard_lock = rt::guard(graveyard_lock);
            // The list is circular, so eventually it collapses down to
            //   graveyard_.dead == &graveyard_
            // when it is empty.
            sample = (*this).graveyard_.base.dead;
            if sample == &raw mut (*this).graveyard_ {
                return std::ptr::null_mut::<HashtablezInfo>();
            }
            (*this).graveyard_.base.dead = (*sample).base.dead;
            // Release the global graveyard lock early, before the potentially slow
            // preparation.
        }
        // `sample` is detached from the graveyard and will not be used in PopDead.
        // SampleRecorder<T>::Iterate will acquire per sample lock, so there will be
        // no data race either.
        rt::local!(sample_lock, MutexLock);
        MutexLock::ctor(sample_lock, &raw mut (*sample).base.init_mu);
        let _sample_lock = rt::guard(sample_lock);
        // Note: consider PrepareForSampling out of the lock.
        // Currently many clients have PrepareForSampling marked as
        // ABSL_EXCLUSIVE_LOCKS_REQUIRED.
        HashtablezInfo::PrepareForSampling(sample, args, args_2, args_3, args_4, args_5);
        (*sample).base.dead = std::ptr::null_mut::<HashtablezInfo>();
        sample
    }

    /// Registers for sampling.  Returns an opaque registration info.
    pub unsafe fn Register_isize_ref_6879(
        this: *mut Self,
        args: *const isize,
        args_2: *mut usize,
        args_3: *mut usize,
        args_4: *mut usize,
        args_5: *mut u16,
    ) -> *mut HashtablezInfo {
        let size = __Cr___atomic_base_b8bb1::<usize>::fetch_add_usize(
            &raw mut (*this).size_estimate_.base,
            1,
            memory_order_relaxed,
        );
        if size
            > __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).max_samples_.base.base,
                memory_order_relaxed,
            )
        {
            __Cr___atomic_base_b8bb1::<usize>::fetch_sub_usize(
                &raw mut (*this).size_estimate_.base,
                1,
                memory_order_relaxed,
            );
            __Cr___atomic_base_b8bb1::<usize>::fetch_add_usize(
                &raw mut (*this).dropped_samples_.base,
                1,
                memory_order_relaxed,
            );
            return std::ptr::null_mut::<HashtablezInfo>();
        }
        let mut sample = Self::PopDead_isize_usize_usize_usize_u16(this, *args, *args_2, *args_3, *args_4, *args_5);
        if sample.is_null() {
            // Resurrection failed.  Hire a new warlock.
            let p_1 = rt::operator_new(size_of::<HashtablezInfo>()) as *mut HashtablezInfo;
            HashtablezInfo::ctor(p_1);
            sample = p_1;
            {
                rt::local!(sample_lock, MutexLock);
                MutexLock::ctor(sample_lock, &raw mut (*sample).base.init_mu);
                let _sample_lock = rt::guard(sample_lock);
                // If flag initialization happens to occur (perhaps in another thread)
                // while in this block, it will lock `graveyard_` which is usually always
                // locked before any sample. This will appear as a lock inversion.
                // However, this code is run exactly once per sample, and this sample
                // cannot be accessed until after it is returned from this method.  This
                // means that this lock state can never be recreated, so we can safely
                // inform the deadlock detector to ignore it.
                ForgetDeadlockInfo(&raw mut (*sample).base.init_mu);
                HashtablezInfo::PrepareForSampling(sample, *args, *args_2, *args_3, *args_4, *args_5);
            }
            Self::PushNew(this, sample);
        }
        sample
    }

    /// Unregisters the sample.
    pub unsafe fn Unregister(this: *mut Self, sample: *mut HashtablezInfo) {
        Self::PushDead(this, sample);
        __Cr___atomic_base_b8bb1::<usize>::fetch_sub_usize(
            &raw mut (*this).size_estimate_.base,
            1,
            memory_order_relaxed,
        );
    }

    pub unsafe fn SetMaxSamples(this: *mut Self, max: usize) {
        __atomic_base_usize_0::store(&raw mut (*this).max_samples_.base.base, max, memory_order_release);
    }

    pub unsafe fn GetMaxSamples(this: *const Self) -> usize {
        __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).max_samples_.base.base,
            memory_order_acquire,
        )
    }
}
