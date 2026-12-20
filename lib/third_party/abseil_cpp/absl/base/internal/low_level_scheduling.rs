// Copyright 2017 The Abseil Authors.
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
// Core interfaces and definitions used by by low-level interfaces such as
// SpinLock.
//
// From third_party/abseil-cpp/absl/base/internal/low_level_scheduling.h

use crate::imports::CurrentThreadIdentityIfPresent;
use crate::lib::__atomic::atomic::__Cr___atomic_base_65f19;
use crate::lib::__atomic::memory_order::memory_order_relaxed;

/// SchedulingGuard
/// Provides guard semantics that may be used to disable cooperative rescheduling
/// of the calling thread within specific program blocks.  This is used to
/// protect resources (e.g. low-level SpinLocks or Domain code) that cooperative
/// scheduling depends on.
///
/// Domain implementations capable of rescheduling in reaction to involuntary
/// kernel thread actions (e.g blocking due to a pagefault or syscall) must
/// guarantee that an annotated thread is not allowed to (cooperatively)
/// reschedule until the annotated region is complete.
///
/// It is an error to attempt to use a cooperatively scheduled resource (e.g.
/// Mutex) within a rescheduling-disabled region.
///
/// All methods are async-signal safe.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulingGuard {
    pub _empty: u8,
}

impl SchedulingGuard {
    /// Disable cooperative rescheduling of the calling thread.  It may still
    /// initiate scheduling operations (e.g. wake-ups), however, it may not itself
    /// reschedule.  Nestable.  The returned result is opaque, clients should not
    /// attempt to interpret it.
    /// REQUIRES: Result must be passed to a pairing EnableScheduling().
    /// We don't use [[nodiscard]] here as some clients (e.g.
    /// FinishPotentiallyBlockingRegion()) cannot yet properly consume it.
    #[inline]
    pub unsafe fn DisableRescheduling() -> bool {
        let identity = CurrentThreadIdentityIfPresent();
        if !identity.is_null() {
            // The depth is accessed concurrently from other threads, so it must be
            // atomic, but it's only mutated from this thread, so we don't need an
            // atomic increment.
            let old_val = <__Cr___atomic_base_65f19<i32>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*identity).scheduler_state.scheduling_disabled_depth.base.base,
                memory_order_relaxed,
            );
            <__Cr___atomic_base_65f19<i32>>::store(
                &raw mut (*identity).scheduler_state.scheduling_disabled_depth.base.base,
                old_val.wrapping_add(1),
                memory_order_relaxed,
            );
            true
        } else {
            false
        }
    }

    /// Marks the end of a rescheduling disabled region, previously started by
    /// DisableRescheduling().
    /// REQUIRES: Pairs with innermost call (and result) of DisableRescheduling().
    #[inline]
    pub unsafe fn EnableRescheduling(disable_result: bool) {
        if !disable_result {
            // There was no installed thread identity at the time that scheduling was
            // disabled, so we have nothing to do.  This is an implementation detail
            // that may change in the future, clients may not depend on it.
            // EnableRescheduling() must always be called.
            return;
        }
        // A thread identity exists, see above
        let identity = CurrentThreadIdentityIfPresent();
        // The depth is accessed concurrently from other threads, so it must be
        // atomic, but it's only mutated from this thread, so we don't need an atomic
        // decrement.
        let old_val = <__Cr___atomic_base_65f19<i32>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*identity).scheduler_state.scheduling_disabled_depth.base.base,
            memory_order_relaxed,
        );
        <__Cr___atomic_base_65f19<i32>>::store(
            &raw mut (*identity).scheduler_state.scheduling_disabled_depth.base.base,
            old_val.wrapping_sub(1),
            memory_order_relaxed,
        );
    }
}
