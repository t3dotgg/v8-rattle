// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/synchronization-point-support.cc, src/base/synchronization-point-support.h

use crate::lib::atomic::{AtomicBaseFalse, AtomicBool, MEMORY_ORDER_RELAXED, __cxx_atomic_base_impl};
use crate::lib::compare::{CmpUnspecifiedParam, le_2};
use crate::lib::map::{MapSyncPointState, eq, ne};
use crate::lib::memory::make_unique_sync_point_state;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::IGNORE_STATIC;
use crate::src::base::platform::condition_variable::ConditionVariable;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::base::thread_id::ThreadId;
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn construct(&self) {
        self.m().any_requested = AtomicBool::from_value(false);
        self.mutex.construct();
        self.states.construct();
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
    pub unsafe fn get() -> Ptr<Self> { *SYNCHRONIZATION_POINT_SUPPORT_INSTANCE.p() }

    /// Called when the synchronization point is reached; blocks if requested.
    #[inline(always)]
    pub unsafe fn block_if_requested(&self, synchronization_point: string_view) {
        if !AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(&self.any_requested, MEMORY_ORDER_RELAXED) {
            return;
        }
        self.block_if_requested_slow(synchronization_point);
    }
}

impl SyncPointState {
    #[inline]
    pub unsafe fn construct(&self) {
        self.cv.construct();
        self.m().block_requested = false;
        self.m().blocked_threads = 0;
        self.m().block_requester_thread = ThreadId::invalid();
        self.m().block_timeout = TimeDelta::new();
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.cv.destroy(); }
}

// A synchronization point that allows a thread reaching it to be predictably
// blocked and resumed by JS testing intrinsics (%block_at and %Resume).
macro_rules! synchronization_point {
    ($sync_point_name:expr) => {
        crate::src::base::synchronization_point_support::SynchronizationPointSupport::get()
            .block_if_requested($sync_point_name)
    };
}
pub(crate) use synchronization_point;

macro_rules! synchronization_point_test_only {
    ($sync_point_name:expr) => {
        crate::src::base::synchronization_point_support::SynchronizationPointSupport::get()
            .block_if_requested($sync_point_name)
    };
}
pub(crate) use synchronization_point_test_only;

pub static SYNCHRONIZATION_POINT_SUPPORT_INSTANCE: rt::Global<Ptr<SynchronizationPointSupport>> =
    rt::Global::new(Ptr::null());

impl SynchronizationPointSupport {
    pub unsafe fn initialize() {
        if (*SYNCHRONIZATION_POINT_SUPPORT_INSTANCE.p()).is_null() {
            let p = rt::operator_new(size_of::<Self>()).cast::<Self>();
            *p.m() = rt::zeroed!(Self);
            p.construct();
            *SYNCHRONIZATION_POINT_SUPPORT_INSTANCE.p().m() = p;
        }
    }

    /// Requests a block at the given synchronization point. When a thread reaches
    /// it, it will block for the specified timeout (or less, if it is resumed).
    pub unsafe fn request_block_at(&self, synchronization_point: Ptr<string>, timeout: TimeDelta) {
        self.any_requested.assign(true);
        let _lock = rt::scoped(MutexGuard::new(self.mutex.p()));
        let state = self.states.index_2(synchronization_point);
        if !state.to_bool() {
            state.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(make_unique_sync_point_state()).0));
        }
        state.m().block_requested = true;
        state.m().block_requester_thread = ThreadId::current();
        state.m().block_timeout = timeout;
    }

    /// Resumes a thread currently blocked at the given synchronization point.
    /// Returns false if a block wasn't requested.
    pub unsafe fn resume(&self, synchronization_point: string_view) -> bool {
        let _lock = rt::scoped(MutexGuard::new(self.mutex.p()));
        let it = self.states.find_mut_less(synchronization_point.p());
        if ne(it, self.states.end_mut()) {
            let state = it.arrow().second.get();
            if state.block_requested {
                state.m().block_requested = false;
                state.cv.notify_all();
                return true;
            }
        }
        OS::print_error(c"Synchronization point not armed\n".p(), rt::va!());
        false
    }

    /// Waits until the given synchronization point is reached by some thread.
    /// Returns false if a block wasn't requested or on timeout. Note: this does
    /// not request a block; it must be requested first.
    pub unsafe fn wait_until_blocked(&self, synchronization_point: string_view, timeout: TimeDelta) -> bool {
        let _lock = rt::scoped(MutexGuard::new(self.mutex.p()));
        let it = self.states.find_mut_less(synchronization_point.p());
        if eq(it, self.states.end_mut()) {
            OS::print_error(c"Synchronization point not armed\n".p(), rt::va!());
            return false;
        }
        let state = it.arrow().second.get();
        let start = TimeTicks::now();
        while state.blocked_threads == 0 {
            if !state.block_requested {
                OS::print_error(c"Synchronization point not armed\n".p(), rt::va!());
                return false;
            }
            let remaining = start.add(timeout).sub(TimeTicks::now());
            if le_2(remaining.cmp(TimeDelta::new()), CmpUnspecifiedParam { _empty: 0 }) {
                OS::print_error(c"Synchronization point wait timed out\n".p(), rt::va!());
                return false;
            }
            IGNORE_STATIC.p().assign(Ptr::to(&mut state.cv.wait_for(self.mutex.p(), remaining.p())));
        }
        true
    }

    #[inline(never)]
    pub unsafe fn block_if_requested_slow(&self, synchronization_point: string_view) {
        // Safe: map elements are never removed, so the pointer is stable.
        let state: Ptr<SyncPointState>;
        {
            let _lock = rt::scoped(MutexGuard::new(self.mutex.p()));
            let it = self.states.find_mut_less(synchronization_point.p());
            if eq(it, self.states.end_mut()) {
                return;
            }
            state = it.arrow().second.get();
            if !state.block_requested {
                return;
            }
            let a = ThreadId::current();
            if state.block_requester_thread.eq(a) {
                OS::print_error(
                    c"Warning: ignoring self-deadlock at synchronization point '%.*s'\n".p(),
                    rt::va!(synchronization_point.length() as i32, synchronization_point.data()),
                );
                return;
            }
        }
        let start = TimeTicks::now();
        let _lock = rt::scoped(MutexGuard::new(self.mutex.p()));
        state.m().blocked_threads = state.blocked_threads.wrapping_add(1);
        state.cv.notify_all();
        while state.block_requested {
            let remaining = start.add(state.block_timeout).sub(TimeTicks::now());
            if le_2(remaining.cmp(TimeDelta::new()), CmpUnspecifiedParam { _empty: 0 }) {
                break;
            }
            IGNORE_STATIC.p().assign(Ptr::to(&mut state.cv.wait_for(self.mutex.p(), remaining.p())));
        }
        state.m().blocked_threads = state.blocked_threads.wrapping_sub(1);
        if state.block_requested {
            OS::print_error(
                c"Warning: Synchronization point '%.*s' timed out after %ld ms. Resuming automatically.\n".p(),
                rt::va!(
                    synchronization_point.length() as i32,
                    synchronization_point.data(),
                    state.block_timeout.in_milliseconds()
                ),
            );
        }
    }
}
