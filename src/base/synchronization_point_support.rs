// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/synchronization-point-support.cc, src/base/synchronization-point-support.h

use crate::lib::__atomic::atomic::{__Cr___atomic_base_65f19, __Cr_atomic_d82f7};
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__compare::ordering::{_CmpUnspecifiedParam, __Cr_op_le_strong_ordering__CmpUnspecifiedParam_20143};
use crate::lib::__memory::unique_ptr::{make_unique_SyncPointState_0, unique_ptr_SyncPointState};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::{__Cr___tree_node_c55ed, __tree_iterator_f3e2};
use crate::lib::__tuple::ignore::{__ignore_type, ignore_};
use crate::lib::__utility::pair::pair_const_string_4bbf;
use crate::lib::map::{__Cr_op_eq_T_T_414b9, __Cr_op_ne_T_T_c0603, __map_iterator, map_string_222b};
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::opaque::__value_type_string_unique_ptr_SyncPointState;
use crate::src::base::platform::condition_variable::ConditionVariable;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::base::thread_id::ThreadId;

pub static SynchronizationPointSupport_instance_: rt::Global<*mut SynchronizationPointSupport> =
    rt::Global::new(std::ptr::null_mut::<SynchronizationPointSupport>());

impl SynchronizationPointSupport {
    pub unsafe fn Initialize() {
        if (*SynchronizationPointSupport_instance_.p()).is_null() {
            let p_1 = rt::operator_new(size_of::<Self>()) as *mut Self;
            *p_1 = rt::zeroed!(Self);
            Self::ctor(p_1);
            *SynchronizationPointSupport_instance_.p() = p_1;
        }
    }

    /// Requests a block at the given synchronization point. When a thread reaches
    /// it, it will block for the specified timeout (or less, if it is resumed).
    pub unsafe fn RequestBlockAt(this: *mut Self, synchronization_point: *mut basic_string<i8>, timeout: TimeDelta) {
        <__Cr_atomic_d82f7<bool>>::op_assign(&raw mut (*this).any_requested_, true);
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let state = map_string_222b::__Cr_op_index_string_ref_b0bf4(&raw mut (*this).states_, synchronization_point);
        if !(*state).to_bool() {
            unique_ptr_SyncPointState::op_assign_unique_ptr_SyncPointState_ref(
                state,
                &mut rt::scoped(make_unique_SyncPointState_0()).0,
            );
        }
        (*(*state).op_arrow()).block_requested = true;
        (*(*state).op_arrow()).block_requester_thread = ThreadId::Current();
        (*(*state).op_arrow()).block_timeout = timeout;
    }

    /// Resumes a thread currently blocked at the given synchronization point.
    /// Returns false if a block wasn't requested.
    pub unsafe fn Resume(this: *mut Self, synchronization_point: basic_string_view<i8, char_traits_i8>) -> bool {
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let it = map_string_222b::find_string_view_ref_1398(&raw mut (*this).states_, &raw const synchronization_point);
        if __Cr_op_ne_T_T_c0603::<
            basic_string<i8>,
            unique_ptr_SyncPointState,
            __Cr___tree_node_c55ed<__value_type_string_unique_ptr_SyncPointState, pair_const_string_4bbf>,
        >(
            it,
            map_string_222b::end::<
                __Cr___tree_node_c55ed<__value_type_string_unique_ptr_SyncPointState, pair_const_string_4bbf>,
            >(&raw mut (*this).states_),
        ) {
            let state =
                (*__map_iterator::<__tree_iterator_f3e2>::__Cr_op_arrow_const_f7497(&raw const it)).second.get();
            if (*state).block_requested {
                (*state).block_requested = false;
                ConditionVariable::NotifyAll(&raw mut (*state).cv);
                return true;
            }
        }
        OS::PrintError(c"Synchronization point not armed\n".as_ptr(), rt::va!());
        false
    }

    /// Waits until the given synchronization point is reached by some thread.
    /// Returns false if a block wasn't requested or on timeout. Note: this does
    /// not request a block; it must be requested first.
    pub unsafe fn WaitUntilBlocked(
        this: *mut Self,
        synchronization_point: basic_string_view<i8, char_traits_i8>,
        timeout: TimeDelta,
    ) -> bool {
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let it = map_string_222b::find_string_view_ref_1398(&raw mut (*this).states_, &raw const synchronization_point);
        if __Cr_op_eq_T_T_414b9::<
            basic_string<i8>,
            unique_ptr_SyncPointState,
            __Cr___tree_node_c55ed<__value_type_string_unique_ptr_SyncPointState, pair_const_string_4bbf>,
        >(
            it,
            map_string_222b::end::<
                __Cr___tree_node_c55ed<__value_type_string_unique_ptr_SyncPointState, pair_const_string_4bbf>,
            >(&raw mut (*this).states_),
        ) {
            OS::PrintError(c"Synchronization point not armed\n".as_ptr(), rt::va!());
            return false;
        }
        let state = (*__map_iterator::<__tree_iterator_f3e2>::__Cr_op_arrow_const_f7497(&raw const it)).second.get();
        let start = TimeTicks::Now();
        while (*state).blocked_threads == 0 {
            if !(*state).block_requested {
                OS::PrintError(c"Synchronization point not armed\n".as_ptr(), rt::va!());
                return false;
            }
            let remaining =
                start.base.time_internal_op_add_TimeDelta_const_e8bf3(timeout).base.op_sub_TimeTicks(TimeTicks::Now());
            if __Cr_op_le_strong_ordering__CmpUnspecifiedParam_20143(
                remaining.op_cmp(TimeDelta::new()),
                _CmpUnspecifiedParam { _empty: 0 },
            ) {
                OS::PrintError(c"Synchronization point wait timed out\n".as_ptr(), rt::va!());
                return false;
            }
            __ignore_type::op_assign::<bool>(
                ignore_.p(),
                &ConditionVariable::WaitFor(&raw mut (*state).cv, &raw mut (*this).mutex_, &raw const remaining),
            );
        }
        true
    }

    #[inline(never)]
    pub unsafe fn BlockIfRequestedSlow(this: *mut Self, synchronization_point: basic_string_view<i8, char_traits_i8>) {
        // Safe: map elements are never removed, so the pointer is stable.
        let state: *mut SynchronizationPointSupport_SyncPointState;
        {
            let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
            let it =
                map_string_222b::find_string_view_ref_1398(&raw mut (*this).states_, &raw const synchronization_point);
            if __Cr_op_eq_T_T_414b9::<
                basic_string<i8>,
                unique_ptr_SyncPointState,
                __Cr___tree_node_c55ed<__value_type_string_unique_ptr_SyncPointState, pair_const_string_4bbf>,
            >(
                it,
                map_string_222b::end::<
                    __Cr___tree_node_c55ed<__value_type_string_unique_ptr_SyncPointState, pair_const_string_4bbf>,
                >(&raw mut (*this).states_),
            ) {
                return;
            }
            state = (*__map_iterator::<__tree_iterator_f3e2>::__Cr_op_arrow_const_f7497(&raw const it)).second.get();
            if !(*state).block_requested {
                return;
            }
            let a_1 = ThreadId::Current();
            if (*state).block_requester_thread.op_eq(a_1) {
                OS::PrintError(
                    c"Warning: ignoring self-deadlock at synchronization point '%.*s'\n".as_ptr(),
                    rt::va!(synchronization_point.length() as i32, synchronization_point.data()),
                );
                return;
            }
        }
        let start = TimeTicks::Now();
        let _lock_2 = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        (*state).blocked_threads = (*state).blocked_threads.wrapping_add(1);
        ConditionVariable::NotifyAll(&raw mut (*state).cv);
        while (*state).block_requested {
            let remaining = start
                .base
                .time_internal_op_add_TimeDelta_const_e8bf3((*state).block_timeout)
                .base
                .op_sub_TimeTicks(TimeTicks::Now());
            if __Cr_op_le_strong_ordering__CmpUnspecifiedParam_20143(
                remaining.op_cmp(TimeDelta::new()),
                _CmpUnspecifiedParam { _empty: 0 },
            ) {
                break;
            }
            __ignore_type::op_assign::<bool>(
                ignore_.p(),
                &ConditionVariable::WaitFor(&raw mut (*state).cv, &raw mut (*this).mutex_, &raw const remaining),
            );
        }
        (*state).blocked_threads = (*state).blocked_threads.wrapping_sub(1);
        if (*state).block_requested {
            OS::PrintError(
                c"Warning: Synchronization point '%.*s' timed out after %ld ms. Resuming automatically.\n".as_ptr(),
                rt::va!(
                    synchronization_point.length() as i32,
                    synchronization_point.data(),
                    TimeDelta::InMilliseconds(&raw const (*state).block_timeout)
                ),
            );
        }
    }
}

/// Singleton that backs up the synchronization point functionality, which allows
/// blocking the V8 execution at potentially interesting places in tests/fuzzers
/// to simulate specific timings.
///
/// The C++ code should use the `SYNCHRONIZATION_POINT` macro in order to let the
/// execution there be controlled via the %BlockAt/%Resume/%WaitUntilBlocked
/// native APIs.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SynchronizationPointSupport {
    pub any_requested_: __Cr_atomic_d82f7<bool>,
    pub mutex_: Mutex,
    pub states_: map_string_222b,
}

impl SynchronizationPointSupport {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).any_requested_ = <__Cr_atomic_d82f7<bool>>::__Cr_new_T_e4ee5(false);
        Mutex::ctor(&raw mut (*this).mutex_);
        map_string_222b::ctor(&raw mut (*this).states_);
    }

    #[inline(always)]
    pub unsafe fn Get() -> *mut Self { *SynchronizationPointSupport_instance_.p() }

    /// Called when the synchronization point is reached; blocks if requested.
    #[inline(always)]
    pub unsafe fn BlockIfRequested(this: *mut Self, synchronization_point: basic_string_view<i8, char_traits_i8>) {
        if !<__Cr___atomic_base_65f19<bool>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).any_requested_.base,
            memory_order_relaxed,
        ) {
            return;
        }
        Self::BlockIfRequestedSlow(this, synchronization_point);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SynchronizationPointSupport_SyncPointState {
    pub cv: ConditionVariable,
    /// Set to true to signal that any thread that reaches this point should
    /// block.
    pub block_requested: bool,
    /// Number of threads that have reached the point and are currently blocked.
    pub blocked_threads: i32,
    /// The identity of the thread that set the `block_requested` flag.
    pub block_requester_thread: ThreadId,
    /// How long a thread should remain blocked, unless resumed.
    pub block_timeout: TimeDelta,
}

impl SynchronizationPointSupport_SyncPointState {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConditionVariable::ctor(&raw mut (*this).cv);
        (*this).block_requested = false;
        (*this).blocked_threads = 0;
        (*this).block_requester_thread = ThreadId::Invalid();
        (*this).block_timeout = TimeDelta::new();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConditionVariable::dtor(&raw mut (*this).cv); }
}
