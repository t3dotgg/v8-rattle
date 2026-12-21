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

use crate::imports::spin_lock_wait;
use crate::lib::absl::base::call_once::{
    CALL_ONCE_IMPL_TRANS, ONCE_DONE, ONCE_INIT, ONCE_RUNNING, ONCE_WAITER, SchedulingHelper, control_word, once_flag,
};
use crate::lib::absl::base::internal::scheduling_mode::{SCHEDULE_COOPERATIVE_AND_KERNEL, SchedulingMode};
use crate::lib::absl::base::internal::spinlock_wait::{SpinLockWaitTransition, spin_lock_wake};
use crate::lib::atomic::{MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_RELAXED, MEMORY_ORDER_RELEASE, __atomic_base, atomic};
use crate::lib::functional::{invoke_2, invoke_closure};
use crate::lib::iterator::size_array_4;
use crate::third_party::re2::src::re2::prog::Prog;
use crate::third_party::re2::src::re2::re2::RE2;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn call_once_impl_prog(
    control: Ptr<atomic<u32, __atomic_base<u32>>>,
    scheduling_mode: SchedulingMode,
    fn_: impl Fn(Ptr<Prog>) + Copy,
    args: Ptr<Ptr<Prog>>,
) {
    // Must do this before potentially modifying control word's state.
    let _maybe_disable_scheduling = rt::scoped(SchedulingHelper::new(scheduling_mode));
    // Short circuit the simplest case to avoid procedure call overhead.
    // The base_internal::spin_lock_wait() call returns either ONCE_INIT or
    // ONCE_DONE. If it returns ONCE_DONE, it must have loaded the control word
    // with std::memory_order_acquire and seen a value of ONCE_DONE.
    let mut old_control = ONCE_INIT;
    if control.compare_exchange_strong(old_control.p(), ONCE_RUNNING, MEMORY_ORDER_RELAXED)
        || spin_lock_wait(
            control.raw(),
            size_array_4::<SpinLockWaitTransition, 3>(CALL_ONCE_IMPL_TRANS.p()) as i32,
            CALL_ONCE_IMPL_TRANS.p().raw() as *const SpinLockWaitTransition,
            scheduling_mode,
        ) == ONCE_INIT
    {
        invoke_closure(fn_, *args);
        old_control = control.exchange(ONCE_DONE, MEMORY_ORDER_RELEASE);
        if old_control == ONCE_WAITER {
            spin_lock_wake(control, true);
        }
    } // else *control is already ONCE_DONE
}

pub unsafe fn call_once_impl_prog_2(
    control: Ptr<atomic<u32, __atomic_base<u32>>>,
    scheduling_mode: SchedulingMode,
    fn_: impl Fn(Ptr<Prog>) + Copy,
    args: Ptr<Ptr<Prog>>,
) {
    // Must do this before potentially modifying control word's state.
    let _maybe_disable_scheduling = rt::scoped(SchedulingHelper::new(scheduling_mode));
    // Short circuit the simplest case to avoid procedure call overhead.
    // The base_internal::spin_lock_wait() call returns either ONCE_INIT or
    // ONCE_DONE. If it returns ONCE_DONE, it must have loaded the control word
    // with std::memory_order_acquire and seen a value of ONCE_DONE.
    let mut old_control = ONCE_INIT;
    if control.compare_exchange_strong(old_control.p(), ONCE_RUNNING, MEMORY_ORDER_RELAXED)
        || spin_lock_wait(
            control.raw(),
            size_array_4::<SpinLockWaitTransition, 3>(CALL_ONCE_IMPL_TRANS.p()) as i32,
            CALL_ONCE_IMPL_TRANS.p().raw() as *const SpinLockWaitTransition,
            scheduling_mode,
        ) == ONCE_INIT
    {
        invoke_closure(fn_, *args);
        old_control = control.exchange(ONCE_DONE, MEMORY_ORDER_RELEASE);
        if old_control == ONCE_WAITER {
            spin_lock_wake(control, true);
        }
    } // else *control is already ONCE_DONE
}

pub unsafe fn call_once_impl_prog_3(
    control: Ptr<atomic<u32, __atomic_base<u32>>>,
    scheduling_mode: SchedulingMode,
    fn_: impl Fn(Ptr<Prog>) + Copy,
    args: Ptr<Ptr<Prog>>,
) {
    // Must do this before potentially modifying control word's state.
    let _maybe_disable_scheduling = rt::scoped(SchedulingHelper::new(scheduling_mode));
    // Short circuit the simplest case to avoid procedure call overhead.
    // The base_internal::spin_lock_wait() call returns either ONCE_INIT or
    // ONCE_DONE. If it returns ONCE_DONE, it must have loaded the control word
    // with std::memory_order_acquire and seen a value of ONCE_DONE.
    let mut old_control = ONCE_INIT;
    if control.compare_exchange_strong(old_control.p(), ONCE_RUNNING, MEMORY_ORDER_RELAXED)
        || spin_lock_wait(
            control.raw(),
            size_array_4::<SpinLockWaitTransition, 3>(CALL_ONCE_IMPL_TRANS.p()) as i32,
            CALL_ONCE_IMPL_TRANS.p().raw() as *const SpinLockWaitTransition,
            scheduling_mode,
        ) == ONCE_INIT
    {
        invoke_closure(fn_, *args);
        old_control = control.exchange(ONCE_DONE, MEMORY_ORDER_RELEASE);
        if old_control == ONCE_WAITER {
            spin_lock_wake(control, true);
        }
    } // else *control is already ONCE_DONE
}

pub unsafe fn call_once_impl_u32(
    control: Ptr<atomic<u32, __atomic_base<u32>>>,
    scheduling_mode: SchedulingMode,
    fn_: impl Fn() + Copy,
) {
    // Must do this before potentially modifying control word's state.
    let _maybe_disable_scheduling = rt::scoped(SchedulingHelper::new(scheduling_mode));
    // Short circuit the simplest case to avoid procedure call overhead.
    // The base_internal::spin_lock_wait() call returns either ONCE_INIT or
    // ONCE_DONE. If it returns ONCE_DONE, it must have loaded the control word
    // with std::memory_order_acquire and seen a value of ONCE_DONE.
    let mut old_control = ONCE_INIT;
    if control.compare_exchange_strong(old_control.p(), ONCE_RUNNING, MEMORY_ORDER_RELAXED)
        || spin_lock_wait(
            control.raw(),
            size_array_4::<SpinLockWaitTransition, 3>(CALL_ONCE_IMPL_TRANS.p()) as i32,
            CALL_ONCE_IMPL_TRANS.p().raw() as *const SpinLockWaitTransition,
            scheduling_mode,
        ) == ONCE_INIT
    {
        invoke_2(fn_);
        old_control = control.exchange(ONCE_DONE, MEMORY_ORDER_RELEASE);
        if old_control == ONCE_WAITER {
            spin_lock_wake(control, true);
        }
    } // else *control is already ONCE_DONE
}

pub unsafe fn call_once_impl_re2(
    control: Ptr<atomic<u32, __atomic_base<u32>>>,
    scheduling_mode: SchedulingMode,
    fn_: impl Fn(Ptr<RE2>) + Copy,
    args: Ptr<Ptr<RE2>>,
) {
    // Must do this before potentially modifying control word's state.
    let _maybe_disable_scheduling = rt::scoped(SchedulingHelper::new(scheduling_mode));
    // Short circuit the simplest case to avoid procedure call overhead.
    // The base_internal::spin_lock_wait() call returns either ONCE_INIT or
    // ONCE_DONE. If it returns ONCE_DONE, it must have loaded the control word
    // with std::memory_order_acquire and seen a value of ONCE_DONE.
    let mut old_control = ONCE_INIT;
    if control.compare_exchange_strong(old_control.p(), ONCE_RUNNING, MEMORY_ORDER_RELAXED)
        || spin_lock_wait(
            control.raw(),
            size_array_4::<SpinLockWaitTransition, 3>(CALL_ONCE_IMPL_TRANS.p()) as i32,
            CALL_ONCE_IMPL_TRANS.p().raw() as *const SpinLockWaitTransition,
            scheduling_mode,
        ) == ONCE_INIT
    {
        invoke_closure(fn_, *args);
        old_control = control.exchange(ONCE_DONE, MEMORY_ORDER_RELEASE);
        if old_control == ONCE_WAITER {
            spin_lock_wake(control, true);
        }
    } // else *control is already ONCE_DONE
}

pub unsafe fn call_once_impl_re2_2(
    control: Ptr<atomic<u32, __atomic_base<u32>>>,
    scheduling_mode: SchedulingMode,
    fn_: impl Fn(Ptr<RE2>) + Copy,
    args: Ptr<Ptr<RE2>>,
) {
    // Must do this before potentially modifying control word's state.
    let _maybe_disable_scheduling = rt::scoped(SchedulingHelper::new(scheduling_mode));
    // Short circuit the simplest case to avoid procedure call overhead.
    // The base_internal::spin_lock_wait() call returns either ONCE_INIT or
    // ONCE_DONE. If it returns ONCE_DONE, it must have loaded the control word
    // with std::memory_order_acquire and seen a value of ONCE_DONE.
    let mut old_control = ONCE_INIT;
    if control.compare_exchange_strong(old_control.p(), ONCE_RUNNING, MEMORY_ORDER_RELAXED)
        || spin_lock_wait(
            control.raw(),
            size_array_4::<SpinLockWaitTransition, 3>(CALL_ONCE_IMPL_TRANS.p()) as i32,
            CALL_ONCE_IMPL_TRANS.p().raw() as *const SpinLockWaitTransition,
            scheduling_mode,
        ) == ONCE_INIT
    {
        invoke_closure(fn_, *args);
        old_control = control.exchange(ONCE_DONE, MEMORY_ORDER_RELEASE);
        if old_control == ONCE_WAITER {
            spin_lock_wake(control, true);
        }
    } // else *control is already ONCE_DONE
}

pub unsafe fn call_once_impl_re2_3(
    control: Ptr<atomic<u32, __atomic_base<u32>>>,
    scheduling_mode: SchedulingMode,
    fn_: impl Fn(Ptr<RE2>) + Copy,
    args: Ptr<Ptr<RE2>>,
) {
    // Must do this before potentially modifying control word's state.
    let _maybe_disable_scheduling = rt::scoped(SchedulingHelper::new(scheduling_mode));
    // Short circuit the simplest case to avoid procedure call overhead.
    // The base_internal::spin_lock_wait() call returns either ONCE_INIT or
    // ONCE_DONE. If it returns ONCE_DONE, it must have loaded the control word
    // with std::memory_order_acquire and seen a value of ONCE_DONE.
    let mut old_control = ONCE_INIT;
    if control.compare_exchange_strong(old_control.p(), ONCE_RUNNING, MEMORY_ORDER_RELAXED)
        || spin_lock_wait(
            control.raw(),
            size_array_4::<SpinLockWaitTransition, 3>(CALL_ONCE_IMPL_TRANS.p()) as i32,
            CALL_ONCE_IMPL_TRANS.p().raw() as *const SpinLockWaitTransition,
            scheduling_mode,
        ) == ONCE_INIT
    {
        invoke_closure(fn_, *args);
        old_control = control.exchange(ONCE_DONE, MEMORY_ORDER_RELEASE);
        if old_control == ONCE_WAITER {
            spin_lock_wake(control, true);
        }
    } // else *control is already ONCE_DONE
}

pub unsafe fn call_once_impl_u32_2(
    control: Ptr<atomic<u32, __atomic_base<u32>>>,
    scheduling_mode: SchedulingMode,
    fn_: impl Fn() + Copy,
) {
    // Must do this before potentially modifying control word's state.
    let _maybe_disable_scheduling = rt::scoped(SchedulingHelper::new(scheduling_mode));
    // Short circuit the simplest case to avoid procedure call overhead.
    // The base_internal::spin_lock_wait() call returns either ONCE_INIT or
    // ONCE_DONE. If it returns ONCE_DONE, it must have loaded the control word
    // with std::memory_order_acquire and seen a value of ONCE_DONE.
    let mut old_control = ONCE_INIT;
    if control.compare_exchange_strong(old_control.p(), ONCE_RUNNING, MEMORY_ORDER_RELAXED)
        || spin_lock_wait(
            control.raw(),
            size_array_4::<SpinLockWaitTransition, 3>(CALL_ONCE_IMPL_TRANS.p()) as i32,
            CALL_ONCE_IMPL_TRANS.p().raw() as *const SpinLockWaitTransition,
            scheduling_mode,
        ) == ONCE_INIT
    {
        invoke_2(fn_);
        old_control = control.exchange(ONCE_DONE, MEMORY_ORDER_RELEASE);
        if old_control == ONCE_WAITER {
            spin_lock_wake(control, true);
        }
    } // else *control is already ONCE_DONE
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
///  mutable absl::once_flag once;
///
///  MyInitClass* init() const {
///    absl::call_once(once, &MyInitClass::Init, this);
///    return ptr;
///  }
pub unsafe fn call_once_prog(flag: Ptr<once_flag>, fn_: impl Fn(Ptr<Prog>) + Copy, args: Ptr<Ptr<Prog>>) {
    let once = control_word(flag);
    let s = once.load(MEMORY_ORDER_ACQUIRE);
    if s != ONCE_DONE {
        call_once_impl_prog_2(once, SCHEDULE_COOPERATIVE_AND_KERNEL, fn_, args);
    }
}

pub unsafe fn call_once_prog_2(flag: Ptr<once_flag>, fn_: impl Fn(Ptr<Prog>) + Copy, args: Ptr<Ptr<Prog>>) {
    let once = control_word(flag);
    let s = once.load(MEMORY_ORDER_ACQUIRE);
    if s != ONCE_DONE {
        call_once_impl_prog_3(once, SCHEDULE_COOPERATIVE_AND_KERNEL, fn_, args);
    }
}

pub unsafe fn call_once_once_flag(flag: Ptr<once_flag>, fn_: impl Fn() + Copy) {
    let once = control_word(flag);
    let s = once.load(MEMORY_ORDER_ACQUIRE);
    if s != ONCE_DONE {
        call_once_impl_u32(once, SCHEDULE_COOPERATIVE_AND_KERNEL, fn_);
    }
}

pub unsafe fn call_once_re2(flag: Ptr<once_flag>, fn_: impl Fn(Ptr<RE2>) + Copy, args: Ptr<Ptr<RE2>>) {
    let once = control_word(flag);
    let s = once.load(MEMORY_ORDER_ACQUIRE);
    if s != ONCE_DONE {
        call_once_impl_re2_2(once, SCHEDULE_COOPERATIVE_AND_KERNEL, fn_, args);
    }
}

pub unsafe fn call_once_re2_2(flag: Ptr<once_flag>, fn_: impl Fn(Ptr<RE2>) + Copy, args: Ptr<Ptr<RE2>>) {
    let once = control_word(flag);
    let s = once.load(MEMORY_ORDER_ACQUIRE);
    if s != ONCE_DONE {
        call_once_impl_re2_3(once, SCHEDULE_COOPERATIVE_AND_KERNEL, fn_, args);
    }
}

pub unsafe fn call_once_once_flag_2(flag: Ptr<once_flag>, fn_: impl Fn() + Copy) {
    let once = control_word(flag);
    let s = once.load(MEMORY_ORDER_ACQUIRE);
    if s != ONCE_DONE {
        call_once_impl_u32_2(once, SCHEDULE_COOPERATIVE_AND_KERNEL, fn_);
    }
}
