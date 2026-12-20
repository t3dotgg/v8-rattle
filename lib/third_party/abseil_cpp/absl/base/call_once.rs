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
// -----------------------------------------------------------------------------
// File: call_once.h
// -----------------------------------------------------------------------------
//
// This header file provides an Abseil version of `std::call_once` for invoking
// a given function at most once, across all threads. This Abseil version is
// faster than the C++11 version and incorporates the C++17 argument-passing
// fix, so that (for example) non-const references may be passed to the invoked
// function.
//
// From third_party/abseil-cpp/absl/base/call_once.h

use crate::imports::SpinLockWait;
use crate::lib::__atomic::atomic::{__atomic_base_u32_0, atomic_u32};
use crate::lib::__atomic::memory_order::{memory_order_acquire, memory_order_relaxed, memory_order_release};
use crate::lib::__functional::invoke::invoke_Lambda;
use crate::lib::__iterator::size::size_SpinLockWaitTransition_3;
use crate::lib::third_party::abseil_cpp::absl::base::internal::low_level_scheduling::SchedulingGuard;
use crate::lib::third_party::abseil_cpp::absl::base::internal::scheduling_mode::{
    SCHEDULE_COOPERATIVE_AND_KERNEL, SCHEDULE_KERNEL_ONLY, SchedulingMode,
};
use crate::lib::third_party::abseil_cpp::absl::base::internal::spinlock_wait::{SpinLockWaitTransition, SpinLockWake};
use crate::third_party::abseil_cpp::absl::status::statusor::BadStatusOrAccess_InitWhat_Lambda;

// once_flag
//
// Objects of this type are used to distinguish calls to `call_once()` and
// ensure the provided function is only invoked once across all threads. This
// type is not copyable or movable. However, it has a `constexpr`
// constructor, and is safe to use as a namespace-scoped global variable.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct once_flag {
    pub control_: atomic_u32,
}

impl once_flag {
    #[inline]
    pub unsafe fn new() -> Self { Self { control_: atomic_u32::new_u32(0) } }
}

// Disables scheduling while on stack when scheduling mode is non-cooperative.
// No effect for cooperative scheduling modes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulingHelper {
    pub mode_: SchedulingMode,
    pub guard_result_: bool,
}

impl rt::Destroy for SchedulingHelper {
    #[inline(always)]
    unsafe fn destroy(this: *mut SchedulingHelper) { SchedulingHelper::dtor(this) }
}

impl SchedulingHelper {
    #[inline]
    pub unsafe fn new(mode: SchedulingMode) -> Self {
        let mut this = Self { mode_: mode, guard_result_: false };
        if this.mode_ as i32 == SCHEDULE_KERNEL_ONLY as i32 {
            this.guard_result_ = SchedulingGuard::DisableRescheduling();
        }
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).mode_ as i32 == SCHEDULE_KERNEL_ONLY as i32 {
            SchedulingGuard::EnableRescheduling((*this).guard_result_);
        }
    }
}

// Bit patterns for call_once state machine values.  Internal implementation
// detail, not for use by clients.
//
// The bit patterns are arbitrarily chosen from unlikely values, to aid in
// debugging.  However, kOnceInit must be 0, so that a zero-initialized
// once_flag will be valid for immediate use.
pub type Enum = u32;
pub const kOnceInit: Enum = 0;
pub const kOnceRunning: Enum = 0x65C2937B;
pub const kOnceWaiter: Enum = 0x05A308D2;
pub const kOnceDone: Enum = 221;

pub unsafe fn CallOnceImpl_Lambda(
    control: *mut atomic_u32,
    scheduling_mode: SchedulingMode,
    fn_: *mut BadStatusOrAccess_InitWhat_Lambda,
) {
    // Must do this before potentially modifying control word's state.
    let _maybe_disable_scheduling = rt::scoped(SchedulingHelper::new(scheduling_mode));
    // Short circuit the simplest case to avoid procedure call overhead.
    // The base_internal::SpinLockWait() call returns either kOnceInit or
    // kOnceDone. If it returns kOnceDone, it must have loaded the control word
    // with std::memory_order_acquire and seen a value of kOnceDone.
    let mut old_control: u32 = kOnceInit;
    if __atomic_base_u32_0::compare_exchange_strong(
        &raw mut (*control).base.base,
        &raw mut old_control,
        kOnceRunning,
        memory_order_relaxed,
    ) || SpinLockWait(
        control,
        size_SpinLockWaitTransition_3(CallOnceImpl_Lambda_trans.p()) as i32,
        CallOnceImpl_Lambda_trans.p() as *const SpinLockWaitTransition,
        scheduling_mode,
    ) == kOnceInit
    {
        invoke_Lambda(fn_);
        old_control = __atomic_base_u32_0::exchange(&raw mut (*control).base.base, kOnceDone, memory_order_release);
        if old_control == kOnceWaiter {
            SpinLockWake(control, true);
        }
    }
}

pub static CallOnceImpl_Lambda_trans: rt::Const<[SpinLockWaitTransition; 3]> = rt::Const::new([
    SpinLockWaitTransition { from: kOnceInit, to: kOnceRunning, done: true },
    SpinLockWaitTransition { from: kOnceRunning, to: kOnceWaiter, done: false },
    SpinLockWaitTransition { from: kOnceDone, to: kOnceDone, done: true },
]);

#[inline]
pub unsafe fn ControlWord(flag: *mut once_flag) -> *mut atomic_u32 { &raw mut (*flag).control_ }

pub unsafe fn call_once_Lambda(flag: *mut once_flag, fn_: *mut BadStatusOrAccess_InitWhat_Lambda) {
    let once = ControlWord(flag);
    let s = __atomic_base_u32_0::load(&raw const (*once).base.base, memory_order_acquire);
    if s != kOnceDone {
        CallOnceImpl_Lambda(once, SCHEDULE_COOPERATIVE_AND_KERNEL, fn_);
    }
}
