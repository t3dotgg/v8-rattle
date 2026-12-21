// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/tasks/operations-barrier.cc, src/tasks/operations-barrier.h

use crate::src::base::platform::condition_variable::ConditionVariable;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use rt::{Place as _, Ptr, Text as _};

/// A thread-safe barrier to manage lifetime of muti-threaded operations.
///
/// The barrier is used to determine if operations are allowed, and to keep track
/// of how many are currently active. Users will call try_lock() before starting
/// such operations. If the call succeeds the user can run the operation and the
/// barrier will keep track of it until the user signals that the operation is
/// completed. No operations are allowed after cancel_and_wait() is called.
///
/// There is no explicit way of telling the barrier when an operation is
/// completed, instead for convenience try_lock() will return a RAII
/// like object that will do so on destruction.
///
/// For example:
///
/// OperationsBarrier barrier;
///
/// void tear_down() {
///   barrier.cancel_and_wait();
/// }
///
/// void MaybeRunOperation() {
///   if (token = barrier.try_lock()) Process();
/// }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperationsBarrier {
    /// Mutex and condition variable enabling concurrent register and removing, as
    /// well as waiting for background tasks on {cancel_and_wait}.
    pub mutex: Mutex,
    pub release_condition: ConditionVariable,
    pub cancelled: bool,
    pub operations_count: usize,
}

/// The owner of a Token which evaluates to true can safely perform an
/// operation while being certain it happens-before cancel_and_wait(). Releasing
/// this Token relinquishes this right.
///
/// This class is thread-safe.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperationsBarrierToken {
    pub outer: Ptr<OperationsBarrier>,
}

impl OperationsBarrierToken {
    #[inline]
    pub unsafe fn new() -> Self { Self { outer: Ptr::null() } }

    #[inline]
    pub unsafe fn destroy(&self) {
        if !self.outer.is_null() {
            self.outer.release();
        }
    }

    #[inline]
    pub unsafe fn to_bool(&self) -> bool { !self.outer.is_null() }

    #[inline]
    // DCHECK_NOT_NULL(outer);
    pub unsafe fn with_outer(outer: Ptr<OperationsBarrier>) -> Self { Self { outer } }
}

impl rt::Destroy for OperationsBarrierToken {
    #[inline(always)]
    unsafe fn destroy(this: *mut OperationsBarrierToken) { OperationsBarrierToken::destroy(&*this) }
}

impl OperationsBarrier {
    #[inline]
    pub unsafe fn construct(&self) {
        self.mutex.construct();
        self.release_condition.construct();
        self.m().cancelled = false;
        self.m().operations_count = 0;
    }

    /// Users must call cancel_and_wait() before destroying an instance of this
    /// class.
    #[inline]
    pub unsafe fn destroy(&self) {
        rt::dcheck!(self.cancelled);
        self.release_condition.destroy();
        self.mutex.destroy();
    }

    /// Returns a RAII like object that implicitly converts to true if operations
    /// are allowed i.e. if this call happens-before cancel_and_wait(), otherwise the
    /// object will convert to false. On successful return, this OperationsBarrier
    /// will keep track of the operation until the returned object goes out of
    /// scope.
    pub unsafe fn try_lock(&self, ret: Ptr<OperationsBarrierToken>) {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        if self.cancelled {
            *ret.m() = OperationsBarrierToken::new();
            return;
        }
        self.m().operations_count = self.operations_count.wrapping_add(1);
        *ret.m() = OperationsBarrierToken::with_outer(self.p());
    }

    /// Prevents further calls to try_lock() from succeeding and waits for
    /// all the ongoing operations to complete.
    ///
    /// Attention: Can only be called once.
    pub unsafe fn cancel_and_wait(&self) {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        rt::dcheck!(!self.cancelled);
        self.m().cancelled = true;
        while self.operations_count > 0 {
            self.release_condition.wait(self.mutex.p());
        }
    }

    pub unsafe fn release(&self) {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        self.m().operations_count = self.operations_count.wrapping_sub(1);
        if self.operations_count == 0 && self.cancelled {
            self.release_condition.notify_one();
        }
    }
}
