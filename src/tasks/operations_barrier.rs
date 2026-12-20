// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/tasks/operations-barrier.cc, src/tasks/operations-barrier.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::src::base::platform::condition_variable::ConditionVariable;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::small_vector::Construct_3;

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
///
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
    pub outer: *mut OperationsBarrier,
}

impl OperationsBarrierToken {
    #[inline]
    pub unsafe fn new() -> Self { Self { outer: std::ptr::null_mut::<OperationsBarrier>() } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if !(*this).outer.is_null() {
            OperationsBarrier::release((*this).outer);
        }
    }

    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool { !(*this).outer.is_null() }

    #[inline]
    pub unsafe fn with_outer(outer: *mut OperationsBarrier) -> Self { Self { outer } }
}

impl rt::Destroy for OperationsBarrierToken {
    #[inline(always)]
    unsafe fn destroy(this: *mut OperationsBarrierToken) { OperationsBarrierToken::destroy(this) }
}

impl OperationsBarrier {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Mutex::construct(&raw mut (*this).mutex);
        ConditionVariable::construct(&raw mut (*this).release_condition);
        (*this).cancelled = false;
        (*this).operations_count = 0;
    }

    /// Users must call cancel_and_wait() before destroying an instance of this
    /// class.
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ConditionVariable::destroy(&raw mut (*this).release_condition);
        Mutex::destroy(&raw mut (*this).mutex);
    }
}

impl Construct_3 for OperationsBarrier {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { OperationsBarrier::construct(this) }
}

impl Destroy<(), (), (), 0, 0, 0> for OperationsBarrier {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { OperationsBarrier::destroy(this) }
}

impl OperationsBarrier {
    /// Returns a RAII like object that implicitly converts to true if operations
    /// are allowed i.e. if this call happens-before cancel_and_wait(), otherwise the
    /// object will convert to false. On successful return, this OperationsBarrier
    /// will keep track of the operation until the returned object goes out of
    /// scope.
    pub unsafe fn try_lock(ret: *mut OperationsBarrierToken, this: *mut Self) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        if (*this).cancelled {
            *ret = OperationsBarrierToken::new();
            return;
        }
        (*this).operations_count = (*this).operations_count.wrapping_add(1);
        *ret = OperationsBarrierToken::with_outer(this);
    }

    /// Prevents further calls to try_lock() from succeeding and waits for
    /// all the ongoing operations to complete.
    ///
    /// Attention: Can only be called once.
    pub unsafe fn cancel_and_wait(this: *mut Self) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        (*this).cancelled = true;
        while (*this).operations_count > 0 {
            ConditionVariable::wait(&raw mut (*this).release_condition, &raw mut (*this).mutex);
        }
    }

    pub unsafe fn release(this: *mut Self) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        (*this).operations_count = (*this).operations_count.wrapping_sub(1);
        if (*this).operations_count == 0 && (*this).cancelled {
            ConditionVariable::notify_one(&raw mut (*this).release_condition);
        }
    }
}
