// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/synchronization-point-support.cc, src/base/synchronization-point-support.h

use crate::lib::__atomic::atomic::{__atomic_base_bool_0, atomic_bool};
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__compare::ordering::{_CmpUnspecifiedParam, __Cr_op_le_strong_ordering__CmpUnspecifiedParam_20143};
use crate::lib::__memory::unique_ptr::{make_unique_SyncPointState_0, unique_ptr_SyncPointState};
use crate::lib::__tuple::ignore::{__ignore_type, ignore_};
use crate::lib::map::{__map_iterator_df77, map_string_222b, op_eq, op_ne};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::platform::condition_variable::ConditionVariable;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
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

    pub unsafe fn RequestBlockAt(this: *mut Self, synchronization_point: *mut string, timeout: TimeDelta) {
        atomic_bool::op_assign(&raw mut (*this).any_requested_, true);
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        let state: *mut unique_ptr_SyncPointState =
            map_string_222b::op_index(&raw mut (*this).states_, synchronization_point);
        if !(*state).to_bool() {
            unique_ptr_SyncPointState::op_assign(state, &mut rt::scoped(make_unique_SyncPointState_0()).0);
        }
        (*(*state).op_arrow()).block_requested = true;
        (*(*state).op_arrow()).block_requester_thread = ThreadId::Current();
        (*(*state).op_arrow()).block_timeout = timeout;
    }

    pub unsafe fn Resume(this: *mut Self, synchronization_point: string_view) -> bool {
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        let it = map_string_222b::find_string_view_less_0(&raw mut (*this).states_, &raw const synchronization_point);
        if op_ne(it, map_string_222b::end(&raw mut (*this).states_)) {
            let state: *mut SynchronizationPointSupport_SyncPointState =
                (*__map_iterator_df77::op_arrow(&raw const it)).second.get();
            if (*state).block_requested {
                (*state).block_requested = false;
                ConditionVariable::NotifyAll(&raw mut (*state).cv);
                return true;
            }
        }
        OS::PrintError(c"Synchronization point not armed\n".as_ptr(), rt::va!());
        false
    }

    pub unsafe fn WaitUntilBlocked(this: *mut Self, synchronization_point: string_view, timeout: TimeDelta) -> bool {
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        let it = map_string_222b::find_string_view_less_0(&raw mut (*this).states_, &raw const synchronization_point);
        if op_eq(it, map_string_222b::end(&raw mut (*this).states_)) {
            OS::PrintError(c"Synchronization point not armed\n".as_ptr(), rt::va!());
            return false;
        }
        let state: *mut SynchronizationPointSupport_SyncPointState =
            (*__map_iterator_df77::op_arrow(&raw const it)).second.get();
        let start = TimeTicks::Now();
        while (*state).blocked_threads == 0 {
            if !(*state).block_requested {
                OS::PrintError(c"Synchronization point not armed\n".as_ptr(), rt::va!());
                return false;
            }
            let remaining: TimeDelta = start.base.op_add(timeout).base.op_sub_TimeTicks(TimeTicks::Now());
            if __Cr_op_le_strong_ordering__CmpUnspecifiedParam_20143(
                remaining.op_cmp(TimeDelta::new()),
                _CmpUnspecifiedParam { _empty: 0 },
            ) {
                OS::PrintError(c"Synchronization point wait timed out\n".as_ptr(), rt::va!());
                return false;
            }
            __ignore_type::op_assign_bool(
                ignore_.p(),
                &ConditionVariable::WaitFor(&raw mut (*state).cv, &raw mut (*this).mutex_, &raw const remaining),
            );
        }
        true
    }

    #[inline(never)]
    pub unsafe fn BlockIfRequestedSlow(this: *mut Self, synchronization_point: string_view) {
        // Safe: map elements are never removed, so the pointer is stable.
        let mut state: *mut SynchronizationPointSupport_SyncPointState =
            std::ptr::null_mut::<SynchronizationPointSupport_SyncPointState>();
        {
            let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
            let it =
                map_string_222b::find_string_view_less_0(&raw mut (*this).states_, &raw const synchronization_point);
            if op_eq(it, map_string_222b::end(&raw mut (*this).states_)) {
                return;
            }
            state = (*__map_iterator_df77::op_arrow(&raw const it)).second.get();
            if !(*state).block_requested {
                return;
            }
            let a_1 = ThreadId::Current();
            if (*state).block_requester_thread.op_eq(a_1) {
                OS::PrintError(
                    c"Warning: ignoring self-deadlock at synchronization point '%.*s'\n".as_ptr(),
                    rt::va!(synchronization_point.length() as i32, synchronization_point.__Cr_data_const_6cc5d()),
                );
                return;
            }
        }
        let start = TimeTicks::Now();
        let _lock_2 = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        (*state).blocked_threads = (*state).blocked_threads.wrapping_add(1);
        ConditionVariable::NotifyAll(&raw mut (*state).cv);
        while (*state).block_requested {
            let remaining: TimeDelta =
                start.base.op_add((*state).block_timeout).base.op_sub_TimeTicks(TimeTicks::Now());
            if __Cr_op_le_strong_ordering__CmpUnspecifiedParam_20143(
                remaining.op_cmp(TimeDelta::new()),
                _CmpUnspecifiedParam { _empty: 0 },
            ) {
                break;
            }
            __ignore_type::op_assign_bool(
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
                    synchronization_point.__Cr_data_const_6cc5d(),
                    TimeDelta::InMilliseconds(&raw const (*state).block_timeout)
                ),
            );
        }
    }
}

// Singleton that backs up the synchronization point functionality, which allows
// blocking the V8 execution at potentially interesting places in tests/fuzzers
// to simulate specific timings.
//
// The C++ code should use the `SYNCHRONIZATION_POINT` macro in order to let the
// execution there be controlled via the %BlockAt/%Resume/%WaitUntilBlocked
// native APIs.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SynchronizationPointSupport {
    pub any_requested_: atomic_bool,
    pub mutex_: Mutex,
    pub states_: map_string_222b,
}

impl SynchronizationPointSupport {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).any_requested_ = atomic_bool::new_bool(false);
        Mutex::ctor(&raw mut (*this).mutex_);
        map_string_222b::ctor(&raw mut (*this).states_);
    }

    #[inline(always)]
    pub unsafe fn Get() -> *mut Self { *SynchronizationPointSupport_instance_.p() }

    #[inline(always)]
    pub unsafe fn BlockIfRequested(this: *mut Self, synchronization_point: string_view) {
        if !__atomic_base_bool_0::load(&raw const (*this).any_requested_.base, memory_order_relaxed) {
            return;
        }
        Self::BlockIfRequestedSlow(this, synchronization_point);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SynchronizationPointSupport_SyncPointState {
    pub cv: ConditionVariable,
    // Set to true to signal that any thread that reaches this point should
    // block.
    pub block_requested: bool,
    // Number of threads that have reached the point and are currently blocked.
    pub blocked_threads: i32,
    // The identity of the thread that set the `block_requested` flag.
    pub block_requester_thread: ThreadId,
    // How long a thread should remain blocked, unless resumed.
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
