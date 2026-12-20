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
use crate::lib::__atomic::atomic::{__Cr___atomic_base_b8bb1, __Cr_atomic_d82f7, __atomic_base_ForceState_0};
use crate::lib::__atomic::memory_order::{memory_order_acquire, memory_order_relaxed, memory_order_release};
use crate::lib::__iterator::size::size_34;
use crate::lib::third_party::abseil_cpp::absl::base::call_once::{
    CallOnceImpl_trans, ControlWord, SchedulingHelper, kOnceDone, kOnceInit, kOnceRunning, kOnceWaiter, once_flag,
};
use crate::lib::third_party::abseil_cpp::absl::base::internal::scheduling_mode::{
    SCHEDULE_COOPERATIVE_AND_KERNEL, SchedulingMode,
};
use crate::lib::third_party::abseil_cpp::absl::base::internal::spinlock_wait::{SpinLockWaitTransition, SpinLockWake};
use crate::test_::unittests::copies::lib::__functional::invoke::{
    __Cr_invoke_Lambda_Lambda_ref_28_a095b, __Cr_invoke_Lambda_Lambda_ref_28_a7881,
    __Cr_invoke_Lambda_Prog_ptr_Lambda_ref_Prog_ptr_ref_28_6c1c4,
    __Cr_invoke_Lambda_Prog_ptr_Lambda_ref_Prog_ptr_ref_28_91e0e,
    __Cr_invoke_Lambda_Prog_ptr_Lambda_ref_Prog_ptr_ref_28_ae26f,
    __Cr_invoke_Lambda_const_RE2_ptr_Lambda_ref_RE2_ptr_ref_28_abdf8,
    __Cr_invoke_Lambda_const_RE2_ptr_Lambda_ref_RE2_ptr_ref_28_b9068,
    __Cr_invoke_Lambda_const_RE2_ptr_Lambda_ref_RE2_ptr_ref_28_cfb82,
};
use crate::third_party::re2::src::re2::dfa::{Prog_GetDFA_Lambda_1810, Prog_GetDFA_Lambda_1815, Prog_GetDFA_Lambda_1820};
use crate::third_party::re2::src::re2::prog::Prog;
use crate::third_party::re2::src::re2::re2::{
    RE2, RE2_CapturingGroupNames_Lambda, RE2_Init_Lambda, RE2_NamedCapturingGroups_Lambda, RE2_ReverseProg_Lambda,
};
use crate::third_party::re2::src::re2::regexp::Regexp_Incref_Lambda;

pub unsafe fn base_internal_CallOnceImpl_Lambda_Prog_ptr_atomic_u32_ptr_SchedulingMode_Lambda_ref_Prog_p_97199(
    control: *mut __Cr_atomic_d82f7<u32, __Cr___atomic_base_b8bb1<u32>>,
    scheduling_mode: SchedulingMode,
    fn_: *mut Prog_GetDFA_Lambda_1810,
    args: *mut *mut Prog,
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
        __Cr_invoke_Lambda_Prog_ptr_Lambda_ref_Prog_ptr_ref_28_91e0e(fn_, *args);
        old_control =
            __atomic_base_ForceState_0::exchange(&raw mut (*control).base.base, kOnceDone, memory_order_release);
        if old_control == kOnceWaiter {
            SpinLockWake(control, true);
        }
    } // else *control is already kOnceDone
}

pub unsafe fn base_internal_CallOnceImpl_Lambda_Prog_ptr_atomic_u32_ptr_SchedulingMode_Lambda_ref_Prog_p_485c8(
    control: *mut __Cr_atomic_d82f7<u32, __Cr___atomic_base_b8bb1<u32>>,
    scheduling_mode: SchedulingMode,
    fn_: *mut Prog_GetDFA_Lambda_1815,
    args: *mut *mut Prog,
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
        __Cr_invoke_Lambda_Prog_ptr_Lambda_ref_Prog_ptr_ref_28_6c1c4(fn_, *args);
        old_control =
            __atomic_base_ForceState_0::exchange(&raw mut (*control).base.base, kOnceDone, memory_order_release);
        if old_control == kOnceWaiter {
            SpinLockWake(control, true);
        }
    } // else *control is already kOnceDone
}

pub unsafe fn base_internal_CallOnceImpl_Lambda_Prog_ptr_atomic_u32_ptr_SchedulingMode_Lambda_ref_Prog_p_30609(
    control: *mut __Cr_atomic_d82f7<u32, __Cr___atomic_base_b8bb1<u32>>,
    scheduling_mode: SchedulingMode,
    fn_: *mut Prog_GetDFA_Lambda_1820,
    args: *mut *mut Prog,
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
        __Cr_invoke_Lambda_Prog_ptr_Lambda_ref_Prog_ptr_ref_28_ae26f(fn_, *args);
        old_control =
            __atomic_base_ForceState_0::exchange(&raw mut (*control).base.base, kOnceDone, memory_order_release);
        if old_control == kOnceWaiter {
            SpinLockWake(control, true);
        }
    } // else *control is already kOnceDone
}

pub unsafe fn base_internal_CallOnceImpl_Lambda_atomic_u32_ptr_SchedulingMode_Lambda_ref_153_bf544(
    control: *mut __Cr_atomic_d82f7<u32, __Cr___atomic_base_b8bb1<u32>>,
    scheduling_mode: SchedulingMode,
    fn_: *mut RE2_Init_Lambda,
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
        __Cr_invoke_Lambda_Lambda_ref_28_a095b(fn_);
        old_control =
            __atomic_base_ForceState_0::exchange(&raw mut (*control).base.base, kOnceDone, memory_order_release);
        if old_control == kOnceWaiter {
            SpinLockWake(control, true);
        }
    } // else *control is already kOnceDone
}

pub unsafe fn base_internal_CallOnceImpl_Lambda_const_RE2_ptr_atomic_u32_ptr_SchedulingMode_Lambda_ref_RE2_pt_415df(
    control: *mut __Cr_atomic_d82f7<u32, __Cr___atomic_base_b8bb1<u32>>,
    scheduling_mode: SchedulingMode,
    fn_: *mut RE2_ReverseProg_Lambda,
    args: *mut *const RE2,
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
        __Cr_invoke_Lambda_const_RE2_ptr_Lambda_ref_RE2_ptr_ref_28_b9068(fn_, *args);
        old_control =
            __atomic_base_ForceState_0::exchange(&raw mut (*control).base.base, kOnceDone, memory_order_release);
        if old_control == kOnceWaiter {
            SpinLockWake(control, true);
        }
    } // else *control is already kOnceDone
}

pub unsafe fn base_internal_CallOnceImpl_Lambda_const_RE2_ptr_atomic_u32_ptr_SchedulingMode_Lambda_ref_RE2_pt_b002e(
    control: *mut __Cr_atomic_d82f7<u32, __Cr___atomic_base_b8bb1<u32>>,
    scheduling_mode: SchedulingMode,
    fn_: *mut RE2_NamedCapturingGroups_Lambda,
    args: *mut *const RE2,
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
        __Cr_invoke_Lambda_const_RE2_ptr_Lambda_ref_RE2_ptr_ref_28_abdf8(fn_, *args);
        old_control =
            __atomic_base_ForceState_0::exchange(&raw mut (*control).base.base, kOnceDone, memory_order_release);
        if old_control == kOnceWaiter {
            SpinLockWake(control, true);
        }
    } // else *control is already kOnceDone
}

pub unsafe fn base_internal_CallOnceImpl_Lambda_const_RE2_ptr_atomic_u32_ptr_SchedulingMode_Lambda_ref_RE2_pt_ea520(
    control: *mut __Cr_atomic_d82f7<u32, __Cr___atomic_base_b8bb1<u32>>,
    scheduling_mode: SchedulingMode,
    fn_: *mut RE2_CapturingGroupNames_Lambda,
    args: *mut *const RE2,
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
        __Cr_invoke_Lambda_const_RE2_ptr_Lambda_ref_RE2_ptr_ref_28_cfb82(fn_, *args);
        old_control =
            __atomic_base_ForceState_0::exchange(&raw mut (*control).base.base, kOnceDone, memory_order_release);
        if old_control == kOnceWaiter {
            SpinLockWake(control, true);
        }
    } // else *control is already kOnceDone
}

pub unsafe fn base_internal_CallOnceImpl_Lambda_atomic_u32_ptr_SchedulingMode_Lambda_ref_153_93f8c(
    control: *mut __Cr_atomic_d82f7<u32, __Cr___atomic_base_b8bb1<u32>>,
    scheduling_mode: SchedulingMode,
    fn_: *mut Regexp_Incref_Lambda,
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
        __Cr_invoke_Lambda_Lambda_ref_28_a7881(fn_);
        old_control =
            __atomic_base_ForceState_0::exchange(&raw mut (*control).base.base, kOnceDone, memory_order_release);
        if old_control == kOnceWaiter {
            SpinLockWake(control, true);
        }
    } // else *control is already kOnceDone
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
pub unsafe fn absl_call_once_Lambda_Prog_ptr_once_flag_ref_Lambda_ref_Prog_ptr_ref_215_3cb50(
    flag: *mut once_flag,
    fn_: *mut Prog_GetDFA_Lambda_1810,
    args: *mut *mut Prog,
) {
    let once = ControlWord(flag);
    let s = __atomic_base_ForceState_0::__Cr_load_memory_order_const_a0a8f(
        &raw const (*once).base.base,
        memory_order_acquire,
    );
    if s != kOnceDone {
        base_internal_CallOnceImpl_Lambda_Prog_ptr_atomic_u32_ptr_SchedulingMode_Lambda_ref_Prog_p_97199(
            once,
            SCHEDULE_COOPERATIVE_AND_KERNEL,
            fn_,
            args,
        );
    }
}

pub unsafe fn absl_call_once_Lambda_Prog_ptr_once_flag_ref_Lambda_ref_Prog_ptr_ref_215_b7137(
    flag: *mut once_flag,
    fn_: *mut Prog_GetDFA_Lambda_1815,
    args: *mut *mut Prog,
) {
    let once = ControlWord(flag);
    let s = __atomic_base_ForceState_0::__Cr_load_memory_order_const_a0a8f(
        &raw const (*once).base.base,
        memory_order_acquire,
    );
    if s != kOnceDone {
        base_internal_CallOnceImpl_Lambda_Prog_ptr_atomic_u32_ptr_SchedulingMode_Lambda_ref_Prog_p_485c8(
            once,
            SCHEDULE_COOPERATIVE_AND_KERNEL,
            fn_,
            args,
        );
    }
}

pub unsafe fn absl_call_once_Lambda_Prog_ptr_once_flag_ref_Lambda_ref_Prog_ptr_ref_215_dc0f5(
    flag: *mut once_flag,
    fn_: *mut Prog_GetDFA_Lambda_1820,
    args: *mut *mut Prog,
) {
    let once = ControlWord(flag);
    let s = __atomic_base_ForceState_0::__Cr_load_memory_order_const_a0a8f(
        &raw const (*once).base.base,
        memory_order_acquire,
    );
    if s != kOnceDone {
        base_internal_CallOnceImpl_Lambda_Prog_ptr_atomic_u32_ptr_SchedulingMode_Lambda_ref_Prog_p_30609(
            once,
            SCHEDULE_COOPERATIVE_AND_KERNEL,
            fn_,
            args,
        );
    }
}

pub unsafe fn absl_call_once_Lambda_once_flag_ref_Lambda_ref_215_768ee(
    flag: *mut once_flag,
    fn_: *mut RE2_Init_Lambda,
) {
    let once = ControlWord(flag);
    let s = __atomic_base_ForceState_0::__Cr_load_memory_order_const_a0a8f(
        &raw const (*once).base.base,
        memory_order_acquire,
    );
    if s != kOnceDone {
        base_internal_CallOnceImpl_Lambda_atomic_u32_ptr_SchedulingMode_Lambda_ref_153_bf544(
            once,
            SCHEDULE_COOPERATIVE_AND_KERNEL,
            fn_,
        );
    }
}

pub unsafe fn absl_call_once_Lambda_const_RE2_ptr_once_flag_ref_Lambda_ref_RE2_ptr_ref_215_92b45(
    flag: *mut once_flag,
    fn_: *mut RE2_ReverseProg_Lambda,
    args: *mut *const RE2,
) {
    let once = ControlWord(flag);
    let s = __atomic_base_ForceState_0::__Cr_load_memory_order_const_a0a8f(
        &raw const (*once).base.base,
        memory_order_acquire,
    );
    if s != kOnceDone {
        base_internal_CallOnceImpl_Lambda_const_RE2_ptr_atomic_u32_ptr_SchedulingMode_Lambda_ref_RE2_pt_415df(
            once,
            SCHEDULE_COOPERATIVE_AND_KERNEL,
            fn_,
            args,
        );
    }
}

pub unsafe fn absl_call_once_Lambda_const_RE2_ptr_once_flag_ref_Lambda_ref_RE2_ptr_ref_215_14434(
    flag: *mut once_flag,
    fn_: *mut RE2_NamedCapturingGroups_Lambda,
    args: *mut *const RE2,
) {
    let once = ControlWord(flag);
    let s = __atomic_base_ForceState_0::__Cr_load_memory_order_const_a0a8f(
        &raw const (*once).base.base,
        memory_order_acquire,
    );
    if s != kOnceDone {
        base_internal_CallOnceImpl_Lambda_const_RE2_ptr_atomic_u32_ptr_SchedulingMode_Lambda_ref_RE2_pt_b002e(
            once,
            SCHEDULE_COOPERATIVE_AND_KERNEL,
            fn_,
            args,
        );
    }
}

pub unsafe fn absl_call_once_Lambda_const_RE2_ptr_once_flag_ref_Lambda_ref_RE2_ptr_ref_215_2fd11(
    flag: *mut once_flag,
    fn_: *mut RE2_CapturingGroupNames_Lambda,
    args: *mut *const RE2,
) {
    let once = ControlWord(flag);
    let s = __atomic_base_ForceState_0::__Cr_load_memory_order_const_a0a8f(
        &raw const (*once).base.base,
        memory_order_acquire,
    );
    if s != kOnceDone {
        base_internal_CallOnceImpl_Lambda_const_RE2_ptr_atomic_u32_ptr_SchedulingMode_Lambda_ref_RE2_pt_ea520(
            once,
            SCHEDULE_COOPERATIVE_AND_KERNEL,
            fn_,
            args,
        );
    }
}

pub unsafe fn absl_call_once_Lambda_once_flag_ref_Lambda_ref_215_eb59d(
    flag: *mut once_flag,
    fn_: *mut Regexp_Incref_Lambda,
) {
    let once = ControlWord(flag);
    let s = __atomic_base_ForceState_0::__Cr_load_memory_order_const_a0a8f(
        &raw const (*once).base.base,
        memory_order_acquire,
    );
    if s != kOnceDone {
        base_internal_CallOnceImpl_Lambda_atomic_u32_ptr_SchedulingMode_Lambda_ref_153_93f8c(
            once,
            SCHEDULE_COOPERATIVE_AND_KERNEL,
            fn_,
        );
    }
}
