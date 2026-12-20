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
use crate::lib::__iterator::size::size_SpinLockWaitTransition_3;
use crate::lib::third_party::abseil_cpp::absl::base::call_once::{
    ControlWord, SchedulingHelper, kOnceDone, kOnceInit, kOnceRunning, kOnceWaiter, once_flag,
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
    control: *mut atomic_u32,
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
    let mut old_control: u32 = kOnceInit;
    if __atomic_base_u32_0::compare_exchange_strong(
        &raw mut (*control).base.base,
        &raw mut old_control,
        kOnceRunning,
        memory_order_relaxed,
    ) || SpinLockWait(
        control,
        size_SpinLockWaitTransition_3(base_internal_CallOnceImpl_Lambda_Prog_ptr_trans_169_0d4d8.p()) as i32,
        base_internal_CallOnceImpl_Lambda_Prog_ptr_trans_169_0d4d8.p() as *const SpinLockWaitTransition,
        scheduling_mode,
    ) == kOnceInit
    {
        __Cr_invoke_Lambda_Prog_ptr_Lambda_ref_Prog_ptr_ref_28_91e0e(fn_, *args);
        old_control = __atomic_base_u32_0::exchange(&raw mut (*control).base.base, kOnceDone, memory_order_release);
        if old_control == kOnceWaiter {
            SpinLockWake(control, true);
        }
    }
}

pub unsafe fn base_internal_CallOnceImpl_Lambda_Prog_ptr_atomic_u32_ptr_SchedulingMode_Lambda_ref_Prog_p_485c8(
    control: *mut atomic_u32,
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
    let mut old_control: u32 = kOnceInit;
    if __atomic_base_u32_0::compare_exchange_strong(
        &raw mut (*control).base.base,
        &raw mut old_control,
        kOnceRunning,
        memory_order_relaxed,
    ) || SpinLockWait(
        control,
        size_SpinLockWaitTransition_3(base_internal_CallOnceImpl_Lambda_Prog_ptr_trans_169_89fd2.p()) as i32,
        base_internal_CallOnceImpl_Lambda_Prog_ptr_trans_169_89fd2.p() as *const SpinLockWaitTransition,
        scheduling_mode,
    ) == kOnceInit
    {
        __Cr_invoke_Lambda_Prog_ptr_Lambda_ref_Prog_ptr_ref_28_6c1c4(fn_, *args);
        old_control = __atomic_base_u32_0::exchange(&raw mut (*control).base.base, kOnceDone, memory_order_release);
        if old_control == kOnceWaiter {
            SpinLockWake(control, true);
        }
    }
}

pub unsafe fn base_internal_CallOnceImpl_Lambda_Prog_ptr_atomic_u32_ptr_SchedulingMode_Lambda_ref_Prog_p_30609(
    control: *mut atomic_u32,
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
    let mut old_control: u32 = kOnceInit;
    if __atomic_base_u32_0::compare_exchange_strong(
        &raw mut (*control).base.base,
        &raw mut old_control,
        kOnceRunning,
        memory_order_relaxed,
    ) || SpinLockWait(
        control,
        size_SpinLockWaitTransition_3(base_internal_CallOnceImpl_Lambda_Prog_ptr_trans_169_402a2.p()) as i32,
        base_internal_CallOnceImpl_Lambda_Prog_ptr_trans_169_402a2.p() as *const SpinLockWaitTransition,
        scheduling_mode,
    ) == kOnceInit
    {
        __Cr_invoke_Lambda_Prog_ptr_Lambda_ref_Prog_ptr_ref_28_ae26f(fn_, *args);
        old_control = __atomic_base_u32_0::exchange(&raw mut (*control).base.base, kOnceDone, memory_order_release);
        if old_control == kOnceWaiter {
            SpinLockWake(control, true);
        }
    }
}

pub unsafe fn base_internal_CallOnceImpl_Lambda_atomic_u32_ptr_SchedulingMode_Lambda_ref_153_bf544(
    control: *mut atomic_u32,
    scheduling_mode: SchedulingMode,
    fn_: *mut RE2_Init_Lambda,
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
        size_SpinLockWaitTransition_3(base_internal_CallOnceImpl_Lambda_trans_169_058ed.p()) as i32,
        base_internal_CallOnceImpl_Lambda_trans_169_058ed.p() as *const SpinLockWaitTransition,
        scheduling_mode,
    ) == kOnceInit
    {
        __Cr_invoke_Lambda_Lambda_ref_28_a095b(fn_);
        old_control = __atomic_base_u32_0::exchange(&raw mut (*control).base.base, kOnceDone, memory_order_release);
        if old_control == kOnceWaiter {
            SpinLockWake(control, true);
        }
    }
}

pub unsafe fn base_internal_CallOnceImpl_Lambda_const_RE2_ptr_atomic_u32_ptr_SchedulingMode_Lambda_ref_RE2_pt_415df(
    control: *mut atomic_u32,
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
    let mut old_control: u32 = kOnceInit;
    if __atomic_base_u32_0::compare_exchange_strong(
        &raw mut (*control).base.base,
        &raw mut old_control,
        kOnceRunning,
        memory_order_relaxed,
    ) || SpinLockWait(
        control,
        size_SpinLockWaitTransition_3(base_internal_CallOnceImpl_Lambda_const_RE2_ptr_trans_169_18160.p()) as i32,
        base_internal_CallOnceImpl_Lambda_const_RE2_ptr_trans_169_18160.p() as *const SpinLockWaitTransition,
        scheduling_mode,
    ) == kOnceInit
    {
        __Cr_invoke_Lambda_const_RE2_ptr_Lambda_ref_RE2_ptr_ref_28_b9068(fn_, *args);
        old_control = __atomic_base_u32_0::exchange(&raw mut (*control).base.base, kOnceDone, memory_order_release);
        if old_control == kOnceWaiter {
            SpinLockWake(control, true);
        }
    }
}

pub unsafe fn base_internal_CallOnceImpl_Lambda_const_RE2_ptr_atomic_u32_ptr_SchedulingMode_Lambda_ref_RE2_pt_b002e(
    control: *mut atomic_u32,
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
    let mut old_control: u32 = kOnceInit;
    if __atomic_base_u32_0::compare_exchange_strong(
        &raw mut (*control).base.base,
        &raw mut old_control,
        kOnceRunning,
        memory_order_relaxed,
    ) || SpinLockWait(
        control,
        size_SpinLockWaitTransition_3(base_internal_CallOnceImpl_Lambda_const_RE2_ptr_trans_169_22690.p()) as i32,
        base_internal_CallOnceImpl_Lambda_const_RE2_ptr_trans_169_22690.p() as *const SpinLockWaitTransition,
        scheduling_mode,
    ) == kOnceInit
    {
        __Cr_invoke_Lambda_const_RE2_ptr_Lambda_ref_RE2_ptr_ref_28_abdf8(fn_, *args);
        old_control = __atomic_base_u32_0::exchange(&raw mut (*control).base.base, kOnceDone, memory_order_release);
        if old_control == kOnceWaiter {
            SpinLockWake(control, true);
        }
    }
}

pub unsafe fn base_internal_CallOnceImpl_Lambda_const_RE2_ptr_atomic_u32_ptr_SchedulingMode_Lambda_ref_RE2_pt_ea520(
    control: *mut atomic_u32,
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
    let mut old_control: u32 = kOnceInit;
    if __atomic_base_u32_0::compare_exchange_strong(
        &raw mut (*control).base.base,
        &raw mut old_control,
        kOnceRunning,
        memory_order_relaxed,
    ) || SpinLockWait(
        control,
        size_SpinLockWaitTransition_3(base_internal_CallOnceImpl_Lambda_const_RE2_ptr_trans_169_7c9b3.p()) as i32,
        base_internal_CallOnceImpl_Lambda_const_RE2_ptr_trans_169_7c9b3.p() as *const SpinLockWaitTransition,
        scheduling_mode,
    ) == kOnceInit
    {
        __Cr_invoke_Lambda_const_RE2_ptr_Lambda_ref_RE2_ptr_ref_28_cfb82(fn_, *args);
        old_control = __atomic_base_u32_0::exchange(&raw mut (*control).base.base, kOnceDone, memory_order_release);
        if old_control == kOnceWaiter {
            SpinLockWake(control, true);
        }
    }
}

pub unsafe fn base_internal_CallOnceImpl_Lambda_atomic_u32_ptr_SchedulingMode_Lambda_ref_153_93f8c(
    control: *mut atomic_u32,
    scheduling_mode: SchedulingMode,
    fn_: *mut Regexp_Incref_Lambda,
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
        size_SpinLockWaitTransition_3(base_internal_CallOnceImpl_Lambda_trans_169_bd8ab.p()) as i32,
        base_internal_CallOnceImpl_Lambda_trans_169_bd8ab.p() as *const SpinLockWaitTransition,
        scheduling_mode,
    ) == kOnceInit
    {
        __Cr_invoke_Lambda_Lambda_ref_28_a7881(fn_);
        old_control = __atomic_base_u32_0::exchange(&raw mut (*control).base.base, kOnceDone, memory_order_release);
        if old_control == kOnceWaiter {
            SpinLockWake(control, true);
        }
    }
}

pub static base_internal_CallOnceImpl_Lambda_const_RE2_ptr_trans_169_18160: rt::Const<[SpinLockWaitTransition; 3]> =
    rt::Const::new([
        SpinLockWaitTransition { from: kOnceInit, to: kOnceRunning, done: true },
        SpinLockWaitTransition { from: kOnceRunning, to: kOnceWaiter, done: false },
        SpinLockWaitTransition { from: kOnceDone, to: kOnceDone, done: true },
    ]);

pub static base_internal_CallOnceImpl_Lambda_Prog_ptr_trans_169_89fd2: rt::Const<[SpinLockWaitTransition; 3]> =
    rt::Const::new([
        SpinLockWaitTransition { from: kOnceInit, to: kOnceRunning, done: true },
        SpinLockWaitTransition { from: kOnceRunning, to: kOnceWaiter, done: false },
        SpinLockWaitTransition { from: kOnceDone, to: kOnceDone, done: true },
    ]);

pub static base_internal_CallOnceImpl_Lambda_Prog_ptr_trans_169_402a2: rt::Const<[SpinLockWaitTransition; 3]> =
    rt::Const::new([
        SpinLockWaitTransition { from: kOnceInit, to: kOnceRunning, done: true },
        SpinLockWaitTransition { from: kOnceRunning, to: kOnceWaiter, done: false },
        SpinLockWaitTransition { from: kOnceDone, to: kOnceDone, done: true },
    ]);

pub static base_internal_CallOnceImpl_Lambda_const_RE2_ptr_trans_169_22690: rt::Const<[SpinLockWaitTransition; 3]> =
    rt::Const::new([
        SpinLockWaitTransition { from: kOnceInit, to: kOnceRunning, done: true },
        SpinLockWaitTransition { from: kOnceRunning, to: kOnceWaiter, done: false },
        SpinLockWaitTransition { from: kOnceDone, to: kOnceDone, done: true },
    ]);

pub static base_internal_CallOnceImpl_Lambda_trans_169_058ed: rt::Const<[SpinLockWaitTransition; 3]> =
    rt::Const::new([
        SpinLockWaitTransition { from: kOnceInit, to: kOnceRunning, done: true },
        SpinLockWaitTransition { from: kOnceRunning, to: kOnceWaiter, done: false },
        SpinLockWaitTransition { from: kOnceDone, to: kOnceDone, done: true },
    ]);

pub static base_internal_CallOnceImpl_Lambda_trans_169_bd8ab: rt::Const<[SpinLockWaitTransition; 3]> =
    rt::Const::new([
        SpinLockWaitTransition { from: kOnceInit, to: kOnceRunning, done: true },
        SpinLockWaitTransition { from: kOnceRunning, to: kOnceWaiter, done: false },
        SpinLockWaitTransition { from: kOnceDone, to: kOnceDone, done: true },
    ]);

pub static base_internal_CallOnceImpl_Lambda_Prog_ptr_trans_169_0d4d8: rt::Const<[SpinLockWaitTransition; 3]> =
    rt::Const::new([
        SpinLockWaitTransition { from: kOnceInit, to: kOnceRunning, done: true },
        SpinLockWaitTransition { from: kOnceRunning, to: kOnceWaiter, done: false },
        SpinLockWaitTransition { from: kOnceDone, to: kOnceDone, done: true },
    ]);

pub static base_internal_CallOnceImpl_Lambda_const_RE2_ptr_trans_169_7c9b3: rt::Const<[SpinLockWaitTransition; 3]> =
    rt::Const::new([
        SpinLockWaitTransition { from: kOnceInit, to: kOnceRunning, done: true },
        SpinLockWaitTransition { from: kOnceRunning, to: kOnceWaiter, done: false },
        SpinLockWaitTransition { from: kOnceDone, to: kOnceDone, done: true },
    ]);

pub unsafe fn absl_call_once_Lambda_Prog_ptr_once_flag_ref_Lambda_ref_Prog_ptr_ref_215_3cb50(
    flag: *mut once_flag,
    fn_: *mut Prog_GetDFA_Lambda_1810,
    args: *mut *mut Prog,
) {
    let once = ControlWord(flag);
    let s = __atomic_base_u32_0::load(&raw const (*once).base.base, memory_order_acquire);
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
    let s = __atomic_base_u32_0::load(&raw const (*once).base.base, memory_order_acquire);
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
    let s = __atomic_base_u32_0::load(&raw const (*once).base.base, memory_order_acquire);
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
    let s = __atomic_base_u32_0::load(&raw const (*once).base.base, memory_order_acquire);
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
    let s = __atomic_base_u32_0::load(&raw const (*once).base.base, memory_order_acquire);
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
    let s = __atomic_base_u32_0::load(&raw const (*once).base.base, memory_order_acquire);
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
    let s = __atomic_base_u32_0::load(&raw const (*once).base.base, memory_order_acquire);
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
    let s = __atomic_base_u32_0::load(&raw const (*once).base.base, memory_order_acquire);
    if s != kOnceDone {
        base_internal_CallOnceImpl_Lambda_atomic_u32_ptr_SchedulingMode_Lambda_ref_153_93f8c(
            once,
            SCHEDULE_COOPERATIVE_AND_KERNEL,
            fn_,
        );
    }
}
