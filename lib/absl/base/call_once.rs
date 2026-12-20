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

use crate::experimental::redline::commands::roundtrip_command::Call;
use crate::imports::spin_lock_wait;
use crate::lib::absl::base::internal::low_level_scheduling::SchedulingGuard;
use crate::lib::absl::base::internal::scheduling_mode::{
    SCHEDULE_COOPERATIVE_AND_KERNEL, SCHEDULE_KERNEL_ONLY, SchedulingMode,
};
use crate::lib::absl::base::internal::spinlock_wait::{SpinLockWaitTransition, spin_lock_wake};
use crate::lib::atomic::{
    AtomicBasePerThreadSynchState, AtomicU32, MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_RELAXED, MEMORY_ORDER_RELEASE,
};
use crate::lib::functional::{invoke_move, invoke_move_3};
use crate::lib::iterator::size_array_3;
use crate::src::builtins::builtins_array_gen;
use crate::third_party::abseil_cpp::absl::status::statusor::InitWhatClosure;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::dfa::{ProgGetDFAClosure, ProgGetDFAClosure_2, ProgGetDFAClosure_3};
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::prog::Prog;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::re2::{
    CapturingGroupNamesClosure, NamedCapturingGroupsClosure, RE2, RE2InitClosure, ReverseProgClosure,
};
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::regexp::IncrefClosure;

/// once_flag
///
/// Objects of this type are used to distinguish calls to `call_once()` and
/// ensure the provided function is only invoked once across all threads. This
/// type is not copyable or movable. However, it has a `constexpr`
/// constructor, and is safe to use as a namespace-scoped global variable.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct once_flag {
    pub control: AtomicU32,
}

impl once_flag {
    #[inline]
    pub unsafe fn new() -> Self { Self { control: AtomicU32::from_d(0) } }
}

/// Disables scheduling while on stack when scheduling mode is non-cooperative.
/// No effect for cooperative scheduling modes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulingHelper {
    pub mode: SchedulingMode,
    pub guard_result: bool,
}

impl SchedulingHelper {
    #[inline]
    pub unsafe fn new(mode: SchedulingMode) -> Self {
        let mut this = Self { mode, guard_result: false };
        if this.mode == SCHEDULE_KERNEL_ONLY {
            this.guard_result = SchedulingGuard::disable_rescheduling();
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*this).mode == SCHEDULE_KERNEL_ONLY {
            SchedulingGuard::enable_rescheduling((*this).guard_result);
        }
    }
}

impl rt::Destroy for SchedulingHelper {
    #[inline(always)]
    unsafe fn destroy(this: *mut SchedulingHelper) { SchedulingHelper::destroy(this) }
}

/// Bit patterns for call_once state machine values.  Internal implementation
/// detail, not for use by clients.
///
/// The bit patterns are arbitrarily chosen from unlikely values, to aid in
/// debugging.  However, ONCE_INIT must be 0, so that a zero-initialized
/// once_flag will be valid for immediate use.
pub type Enum = u32;
pub const ONCE_INIT: Enum = 0;
pub const ONCE_RUNNING: Enum = 0x65C2937B;
pub const ONCE_WAITER: Enum = 0x05A308D2;
/// A very small constant is chosen for ONCE_DONE so that it fit in a single
/// compare with immediate instruction for most common ISAs.  This is verified
/// for x86, POWER and ARM.
/// Random Number
pub const ONCE_DONE: Enum = 221;

pub unsafe fn call_once_impl<Callable: Copy>(
    control: *mut AtomicU32,
    scheduling_mode: SchedulingMode,
    fn_: *mut Callable,
) where
    Callable: Trans_2 + Call,
{
    // Must do this before potentially modifying control word's state.
    let _maybe_disable_scheduling = rt::scoped(SchedulingHelper::new(scheduling_mode));
    // Short circuit the simplest case to avoid procedure call overhead.
    // The base_internal::spin_lock_wait() call returns either ONCE_INIT or
    // ONCE_DONE. If it returns ONCE_DONE, it must have loaded the control word
    // with std::memory_order_acquire and seen a value of ONCE_DONE.
    let mut old_control = ONCE_INIT;
    if AtomicBasePerThreadSynchState::compare_exchange_strong(
        &raw mut (*control).base.base,
        &raw mut old_control,
        ONCE_RUNNING,
        MEMORY_ORDER_RELAXED,
    ) || spin_lock_wait(
        control,
        size_array_3::<SpinLockWaitTransition, 3>(<Callable as Trans_2>::value().p()) as i32,
        <Callable as Trans_2>::value().p() as *const SpinLockWaitTransition,
        scheduling_mode,
    ) == ONCE_INIT
    {
        invoke_move_3::<Callable>(fn_);
        old_control =
            AtomicBasePerThreadSynchState::exchange(&raw mut (*control).base.base, ONCE_DONE, MEMORY_ORDER_RELEASE);
        if old_control == ONCE_WAITER {
            spin_lock_wake(control, true);
        }
    } // else *control is already ONCE_DONE
}

pub unsafe fn call_once_impl_ptr<Callable: Copy, Args0: Copy>(
    control: *mut AtomicU32,
    scheduling_mode: SchedulingMode,
    fn_: *mut Callable,
    args: *mut Args0,
) where
    Callable: Trans<Args0> + builtins_array_gen::Call<Args0, ()>,
{
    // Must do this before potentially modifying control word's state.
    let _maybe_disable_scheduling = rt::scoped(SchedulingHelper::new(scheduling_mode));
    // Short circuit the simplest case to avoid procedure call overhead.
    // The base_internal::spin_lock_wait() call returns either ONCE_INIT or
    // ONCE_DONE. If it returns ONCE_DONE, it must have loaded the control word
    // with std::memory_order_acquire and seen a value of ONCE_DONE.
    let mut old_control = ONCE_INIT;
    if AtomicBasePerThreadSynchState::compare_exchange_strong(
        &raw mut (*control).base.base,
        &raw mut old_control,
        ONCE_RUNNING,
        MEMORY_ORDER_RELAXED,
    ) || spin_lock_wait(
        control,
        size_array_3::<SpinLockWaitTransition, 3>(<Callable as Trans<Args0>>::value().p()) as i32,
        <Callable as Trans<Args0>>::value().p() as *const SpinLockWaitTransition,
        scheduling_mode,
    ) == ONCE_INIT
    {
        invoke_move::<Callable, Args0>(fn_, *args);
        old_control =
            AtomicBasePerThreadSynchState::exchange(&raw mut (*control).base.base, ONCE_DONE, MEMORY_ORDER_RELEASE);
        if old_control == ONCE_WAITER {
            spin_lock_wake(control, true);
        }
    } // else *control is already ONCE_DONE
}

pub static CALL_ONCE_IMPL_TRANS: rt::Const<[SpinLockWaitTransition; 3]> = rt::Const::new([
    SpinLockWaitTransition { from: ONCE_INIT, to: ONCE_RUNNING, done: true },
    SpinLockWaitTransition { from: ONCE_RUNNING, to: ONCE_WAITER, done: false },
    SpinLockWaitTransition { from: ONCE_DONE, to: ONCE_DONE, done: true },
]);

pub trait Trans<Args0>: Sized {
    unsafe fn value() -> &'static rt::Const<[SpinLockWaitTransition; 3]>;
}

pub trait Trans_2: Sized {
    unsafe fn value() -> &'static rt::Const<[SpinLockWaitTransition; 3]>;
}

#[cfg(feature = "unittests")]
impl Trans<*const RE2> for ReverseProgClosure {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<[SpinLockWaitTransition; 3]> { &CALL_ONCE_IMPL_TRANS }
}

#[cfg(feature = "unittests")]
impl Trans<*mut Prog> for ProgGetDFAClosure_2 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<[SpinLockWaitTransition; 3]> { &CALL_ONCE_IMPL_TRANS }
}

#[cfg(feature = "unittests")]
impl Trans<*mut Prog> for ProgGetDFAClosure_3 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<[SpinLockWaitTransition; 3]> { &CALL_ONCE_IMPL_TRANS }
}

impl Trans_2 for InitWhatClosure {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<[SpinLockWaitTransition; 3]> { &CALL_ONCE_IMPL_TRANS }
}

#[cfg(feature = "unittests")]
impl Trans<*const RE2> for NamedCapturingGroupsClosure {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<[SpinLockWaitTransition; 3]> { &CALL_ONCE_IMPL_TRANS }
}

#[cfg(feature = "unittests")]
impl Trans_2 for RE2InitClosure {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<[SpinLockWaitTransition; 3]> { &CALL_ONCE_IMPL_TRANS }
}

#[cfg(feature = "unittests")]
impl Trans_2 for IncrefClosure {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<[SpinLockWaitTransition; 3]> { &CALL_ONCE_IMPL_TRANS }
}

#[cfg(feature = "unittests")]
impl Trans<*mut Prog> for ProgGetDFAClosure {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<[SpinLockWaitTransition; 3]> { &CALL_ONCE_IMPL_TRANS }
}

#[cfg(feature = "unittests")]
impl Trans<*const RE2> for CapturingGroupNamesClosure {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<[SpinLockWaitTransition; 3]> { &CALL_ONCE_IMPL_TRANS }
}

#[inline]
pub unsafe fn control_word(flag: *mut once_flag) -> *mut AtomicU32 { &raw mut (*flag).control }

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
///
pub unsafe fn call_once<Callable: Copy>(flag: *mut once_flag, fn_: *mut Callable)
where
    Callable: Trans_2 + Call,
{
    let once = control_word(flag);
    let s = AtomicBasePerThreadSynchState::load(&raw const (*once).base.base, MEMORY_ORDER_ACQUIRE);
    if s != ONCE_DONE {
        call_once_impl::<Callable>(once, SCHEDULE_COOPERATIVE_AND_KERNEL, fn_);
    }
}

pub unsafe fn call_once_ptr<Callable: Copy, Args0: Copy>(flag: *mut once_flag, fn_: *mut Callable, args: *mut Args0)
where
    Callable: Trans<Args0> + builtins_array_gen::Call<Args0, ()>,
{
    let once = control_word(flag);
    let s = AtomicBasePerThreadSynchState::load(&raw const (*once).base.base, MEMORY_ORDER_ACQUIRE);
    if s != ONCE_DONE {
        call_once_impl_ptr::<Callable, Args0>(once, SCHEDULE_COOPERATIVE_AND_KERNEL, fn_, args);
    }
}
