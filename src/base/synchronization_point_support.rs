// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/synchronization-point-support.cc, src/base/synchronization-point-support.h

use crate::include::v8_maybe::Destroy;
use crate::lib::atomic::{AtomicBool, MEMORY_ORDER_RELAXED, __atomic_base, __cxx_atomic_base_impl};
use crate::lib::compare::{CmpUnspecifiedParam, le_2};
use crate::lib::map::{MapIteratorSyncPointState, MapSyncPointState, eq, ne};
use crate::lib::memory::{Construct, default_delete, make_unique_3, unique_ptr};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tree::__tree_node;
use crate::lib::tuple::{IGNORE_STATIC, __ignore_type};
use crate::lib::utility::PairStringBasicStringSyncPointState;
use crate::opaque::ValueTypeSyncPointState;
use crate::src::base::platform::condition_variable::ConditionVariable;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::base::thread_id::ThreadId;

/// Singleton that backs up the synchronization point functionality, which allows
/// blocking the V8 execution at potentially interesting places in tests/fuzzers
/// to simulate specific timings.
///
/// The C++ code should use the `SYNCHRONIZATION_POINT` macro in order to let the
/// execution there be controlled via the %BlockAt/%Resume/%wait_until_blocked
/// native APIs.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SynchronizationPointSupport {
    pub any_requested: AtomicBool,
    pub mutex: Mutex,
    pub states: MapSyncPointState,
}

impl SynchronizationPointSupport {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).any_requested = AtomicBool::from_d(false);
        Mutex::construct(&raw mut (*this).mutex);
        MapSyncPointState::construct(&raw mut (*this).states);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SyncPointState {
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

impl SynchronizationPointSupport {
    #[inline(always)]
    pub unsafe fn get() -> *mut Self { *SYNCHRONIZATION_POINT_SUPPORT_INSTANCE.p() }

    /// Called when the synchronization point is reached; blocks if requested.
    #[inline(always)]
    pub unsafe fn block_if_requested(this: *mut Self, synchronization_point: string_view) {
        if !__atomic_base::<bool, __cxx_atomic_base_impl<bool>>::load(
            &raw const (*this).any_requested.base,
            MEMORY_ORDER_RELAXED,
        ) {
            return;
        }
        Self::block_if_requested_slow(this, synchronization_point);
    }
}

impl SyncPointState {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConditionVariable::construct(&raw mut (*this).cv);
        (*this).block_requested = false;
        (*this).blocked_threads = 0;
        (*this).block_requester_thread = ThreadId::invalid();
        (*this).block_timeout = TimeDelta::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ConditionVariable::destroy(&raw mut (*this).cv); }
}

rt::forward!(SyncPointState as Construct: construct(this: *mut Self) = Self::construct);
rt::forward!(SyncPointState as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

// A synchronization point that allows a thread reaching it to be predictably
// blocked and resumed by JS testing intrinsics (%block_at and %Resume).
macro_rules! synchronization_point {
    ($sync_point_name:expr) => {
        crate::src::base::synchronization_point_support::SynchronizationPointSupport::block_if_requested(
            crate::src::base::synchronization_point_support::SynchronizationPointSupport::get(),
            $sync_point_name,
        )
    };
}
pub(crate) use synchronization_point;

macro_rules! synchronization_point_test_only {
    ($sync_point_name:expr) => {
        crate::src::base::synchronization_point_support::SynchronizationPointSupport::block_if_requested(
            crate::src::base::synchronization_point_support::SynchronizationPointSupport::get(),
            $sync_point_name,
        )
    };
}
pub(crate) use synchronization_point_test_only;

pub static SYNCHRONIZATION_POINT_SUPPORT_INSTANCE: rt::Global<*mut SynchronizationPointSupport> =
    rt::Global::new(std::ptr::null_mut::<SynchronizationPointSupport>());

impl SynchronizationPointSupport {
    pub unsafe fn initialize() {
        if (*SYNCHRONIZATION_POINT_SUPPORT_INSTANCE.p()).is_null() {
            let p = rt::operator_new(size_of::<Self>()) as *mut Self;
            *p = rt::zeroed!(Self);
            Self::construct(p);
            *SYNCHRONIZATION_POINT_SUPPORT_INSTANCE.p() = p;
        }
    }

    /// Requests a block at the given synchronization point. When a thread reaches
    /// it, it will block for the specified timeout (or less, if it is resumed).
    pub unsafe fn request_block_at(this: *mut Self, synchronization_point: *mut string, timeout: TimeDelta) {
        AtomicBool::assign(&raw mut (*this).any_requested, true);
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        let state = MapSyncPointState::index(&raw mut (*this).states, synchronization_point);
        if !(*state).to_bool() {
            unique_ptr::<SyncPointState, default_delete<SyncPointState>>::assign_move_unique_ptr(
                state,
                &mut rt::scoped(make_unique_3::<SyncPointState>()).0,
            );
        }
        (*(*state).arrow()).block_requested = true;
        (*(*state).arrow()).block_requester_thread = ThreadId::current();
        (*(*state).arrow()).block_timeout = timeout;
    }

    /// Resumes a thread currently blocked at the given synchronization point.
    /// Returns false if a block wasn't requested.
    pub unsafe fn resume(this: *mut Self, synchronization_point: string_view) -> bool {
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        let it = MapSyncPointState::find_mut_less::<string_view, ()>(
            &raw mut (*this).states,
            &raw const synchronization_point,
        );
        if ne::<
            string,
            unique_ptr<SyncPointState, default_delete<SyncPointState>>,
            __tree_node<ValueTypeSyncPointState, PairStringBasicStringSyncPointState>,
        >(it, MapSyncPointState::end_mut(&raw mut (*this).states))
        {
            let state = (*MapIteratorSyncPointState::arrow(&raw const it)).second.get();
            if (*state).block_requested {
                (*state).block_requested = false;
                ConditionVariable::notify_all(&raw mut (*state).cv);
                return true;
            }
        }
        OS::print_error(c"Synchronization point not armed\n".as_ptr(), rt::va!());
        false
    }

    /// Waits until the given synchronization point is reached by some thread.
    /// Returns false if a block wasn't requested or on timeout. Note: this does
    /// not request a block; it must be requested first.
    pub unsafe fn wait_until_blocked(this: *mut Self, synchronization_point: string_view, timeout: TimeDelta) -> bool {
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        let it = MapSyncPointState::find_mut_less::<string_view, ()>(
            &raw mut (*this).states,
            &raw const synchronization_point,
        );
        if eq::<
            string,
            unique_ptr<SyncPointState, default_delete<SyncPointState>>,
            __tree_node<ValueTypeSyncPointState, PairStringBasicStringSyncPointState>,
        >(it, MapSyncPointState::end_mut(&raw mut (*this).states))
        {
            OS::print_error(c"Synchronization point not armed\n".as_ptr(), rt::va!());
            return false;
        }
        let state = (*MapIteratorSyncPointState::arrow(&raw const it)).second.get();
        let start = TimeTicks::now();
        while (*state).blocked_threads == 0 {
            if !(*state).block_requested {
                OS::print_error(c"Synchronization point not armed\n".as_ptr(), rt::va!());
                return false;
            }
            let remaining = start.base.add(timeout).base.sub(TimeTicks::now());
            if le_2(remaining.cmp(TimeDelta::new()), CmpUnspecifiedParam { _empty: 0 }) {
                OS::print_error(c"Synchronization point wait timed out\n".as_ptr(), rt::va!());
                return false;
            }
            __ignore_type::assign::<bool>(
                IGNORE_STATIC.p(),
                &ConditionVariable::wait_for(&raw mut (*state).cv, &raw mut (*this).mutex, &raw const remaining),
            );
        }
        true
    }

    #[inline(never)]
    pub unsafe fn block_if_requested_slow(this: *mut Self, synchronization_point: string_view) {
        // Safe: map elements are never removed, so the pointer is stable.
        let state: *mut SyncPointState;
        {
            let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
            let it = MapSyncPointState::find_mut_less::<string_view, ()>(
                &raw mut (*this).states,
                &raw const synchronization_point,
            );
            if eq::<
                string,
                unique_ptr<SyncPointState, default_delete<SyncPointState>>,
                __tree_node<ValueTypeSyncPointState, PairStringBasicStringSyncPointState>,
            >(it, MapSyncPointState::end_mut(&raw mut (*this).states))
            {
                return;
            }
            state = (*MapIteratorSyncPointState::arrow(&raw const it)).second.get();
            if !(*state).block_requested {
                return;
            }
            let a = ThreadId::current();
            if (*state).block_requester_thread.eq(a) {
                OS::print_error(
                    c"Warning: ignoring self-deadlock at synchronization point '%.*s'\n".as_ptr(),
                    rt::va!(synchronization_point.length() as i32, synchronization_point.data()),
                );
                return;
            }
        }
        let start = TimeTicks::now();
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        (*state).blocked_threads = (*state).blocked_threads.wrapping_add(1);
        ConditionVariable::notify_all(&raw mut (*state).cv);
        while (*state).block_requested {
            let remaining = start.base.add((*state).block_timeout).base.sub(TimeTicks::now());
            if le_2(remaining.cmp(TimeDelta::new()), CmpUnspecifiedParam { _empty: 0 }) {
                break;
            }
            __ignore_type::assign::<bool>(
                IGNORE_STATIC.p(),
                &ConditionVariable::wait_for(&raw mut (*state).cv, &raw mut (*this).mutex, &raw const remaining),
            );
        }
        (*state).blocked_threads = (*state).blocked_threads.wrapping_sub(1);
        if (*state).block_requested {
            OS::print_error(
                c"Warning: Synchronization point '%.*s' timed out after %ld ms. Resuming automatically.\n".as_ptr(),
                rt::va!(
                    synchronization_point.length() as i32,
                    synchronization_point.data(),
                    TimeDelta::in_milliseconds(&raw const (*state).block_timeout)
                ),
            );
        }
    }
}
