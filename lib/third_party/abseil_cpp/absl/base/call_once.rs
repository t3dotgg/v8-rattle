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

use crate::copies::lib::__functional::invoke::invoke_Lambda;
use crate::imports::SpinLockWait;
use crate::lib::__atomic::atomic::{__Cr___atomic_base_b8bb1, __Cr_atomic_d82f7, __atomic_base_ForceState_0};
use crate::lib::__atomic::memory_order::{memory_order_acquire, memory_order_relaxed, memory_order_release};
use crate::lib::__iterator::size::size_34;
use crate::lib::third_party::abseil_cpp::absl::base::internal::low_level_scheduling::SchedulingGuard;
use crate::lib::third_party::abseil_cpp::absl::base::internal::scheduling_mode::{
    SCHEDULE_COOPERATIVE_AND_KERNEL, SCHEDULE_KERNEL_ONLY, SchedulingMode,
};
use crate::lib::third_party::abseil_cpp::absl::base::internal::spinlock_wait::{SpinLockWaitTransition, SpinLockWake};
use crate::third_party::abseil_cpp::absl::status::statusor::BadStatusOrAccess_InitWhat_Lambda;

/// once_flag
///
/// Objects of this type are used to distinguish calls to `call_once()` and
/// ensure the provided function is only invoked once across all threads. This
/// type is not copyable or movable. However, it has a `constexpr`
/// constructor, and is safe to use as a namespace-scoped global variable.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct once_flag {
    pub control_: __Cr_atomic_d82f7<u32, __Cr___atomic_base_b8bb1<u32>>,
}

impl once_flag {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { control_: __Cr_atomic_d82f7::<u32, __Cr___atomic_base_b8bb1<u32>>::__Cr_new_T_c444d(0) }
    }
}

/// Disables scheduling while on stack when scheduling mode is non-cooperative.
/// No effect for cooperative scheduling modes.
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
        if this.mode_ == SCHEDULE_KERNEL_ONLY {
            this.guard_result_ = SchedulingGuard::DisableRescheduling();
        }
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).mode_ == SCHEDULE_KERNEL_ONLY {
            SchedulingGuard::EnableRescheduling((*this).guard_result_);
        }
    }
}

/// Bit patterns for call_once state machine values.  Internal implementation
/// detail, not for use by clients.
///
/// The bit patterns are arbitrarily chosen from unlikely values, to aid in
/// debugging.  However, kOnceInit must be 0, so that a zero-initialized
/// once_flag will be valid for immediate use.
pub type Enum = u32;
pub const kOnceInit: Enum = 0;
pub const kOnceRunning: Enum = 0x65C2937B;
pub const kOnceWaiter: Enum = 0x05A308D2;
/// A very small constant is chosen for kOnceDone so that it fit in a single
/// compare with immediate instruction for most common ISAs.  This is verified
/// for x86, POWER and ARM.
/// Random Number
pub const kOnceDone: Enum = 221;

pub unsafe fn CallOnceImpl_Lambda(
    control: *mut __Cr_atomic_d82f7<u32, __Cr___atomic_base_b8bb1<u32>>,
    scheduling_mode: SchedulingMode,
    fn_: *mut BadStatusOrAccess_InitWhat_Lambda,
) {
    // Must do this before potentially modifying control word's state.
    let _maybe_disable_scheduling = rt::scoped(SchedulingHelper::new(scheduling_mode));
    // Short circuit the simplest case to avoid procedure call overhead.
    // The base_internal::SpinLockWait() call returns either kOnceInit or
    // kOnceDone. If it returns kOnceDone, it must have loaded the control word
    // with std::memory_order_acquire and seen a value of kOnceDone.
    let mut old_control = kOnceInit;
    if __atomic_base_ForceState_0::compare_exchange_strong(
        &raw mut (*control).base.base,
        &raw mut old_control,
        kOnceRunning,
        memory_order_relaxed,
    ) || SpinLockWait(
        control,
        size_34::<SpinLockWaitTransition, 3>(CallOnceImpl_trans.p()) as i32,
        CallOnceImpl_trans.p() as *const SpinLockWaitTransition,
        scheduling_mode,
    ) == kOnceInit
    {
        invoke_Lambda(fn_);
        old_control =
            __atomic_base_ForceState_0::exchange(&raw mut (*control).base.base, kOnceDone, memory_order_release);
        if old_control == kOnceWaiter {
            SpinLockWake(control, true);
        }
    } // else *control is already kOnceDone
}

pub static CallOnceImpl_trans: rt::Const<[SpinLockWaitTransition; 3]> = rt::Const::new([
    SpinLockWaitTransition { from: kOnceInit, to: kOnceRunning, done: true },
    SpinLockWaitTransition { from: kOnceRunning, to: kOnceWaiter, done: false },
    SpinLockWaitTransition { from: kOnceDone, to: kOnceDone, done: true },
]);

#[inline]
pub unsafe fn ControlWord(flag: *mut once_flag) -> *mut __Cr_atomic_d82f7<u32, __Cr___atomic_base_b8bb1<u32>> {
    &raw mut (*flag).control_
}

/// call_once()
///
/// For all invocations using a given `once_flag`, invokes a given `fn` exactly
/// once across all threads. The first call to `call_once()` with a particular
/// `once_flag` argument (that does not throw an exception) will run the
/// specified function with the provided `args`; other calls with the same
/// `once_flag` argument will not run the function, but will wait
/// for the provided function to finish running (if it is still running).
///
/// This mechanism provides a safe, simple, and fast mechanism for one-time
/// initialization in a multi-threaded process.
///
/// Example:
///
/// class MyInitClass {
///  public:
///  ...
///  mutable absl::once_flag once_;
///
///  MyInitClass* init() const {
///    absl::call_once(once_, &MyInitClass::Init, this);
///    return ptr_;
///  }
///
pub unsafe fn call_once_Lambda(flag: *mut once_flag, fn_: *mut BadStatusOrAccess_InitWhat_Lambda) {
    let once = ControlWord(flag);
    let s = __atomic_base_ForceState_0::__Cr_load_memory_order_const_a0a8f(
        &raw const (*once).base.base,
        memory_order_acquire,
    );
    if s != kOnceDone {
        CallOnceImpl_Lambda(once, SCHEDULE_COOPERATIVE_AND_KERNEL, fn_);
    }
}
