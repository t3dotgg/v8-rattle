// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/tasks/operations-barrier.cc, src/tasks/operations-barrier.h

use crate::src::base::platform::condition_variable::ConditionVariable;
use crate::src::base::platform::mutex::{LockGuard, Mutex};

impl OperationsBarrier {
    /// Returns a RAII like object that implicitly converts to true if operations
    /// are allowed i.e. if this call happens-before CancelAndWait(), otherwise the
    /// object will convert to false. On successful return, this OperationsBarrier
    /// will keep track of the operation until the returned object goes out of
    /// scope.
    pub unsafe fn TryLock(ret: *mut OperationsBarrier_Token, this: *mut Self) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        if (*this).cancelled_ {
            *ret = OperationsBarrier_Token::new();
            return;
        }
        (*this).operations_count_ = (*this).operations_count_.wrapping_add(1);
        *ret = OperationsBarrier_Token::new_OperationsBarrier_ptr(this);
    }

    /// Prevents further calls to TryLock() from succeeding and waits for
    /// all the ongoing operations to complete.
    ///
    /// Attention: Can only be called once.
    pub unsafe fn CancelAndWait(this: *mut Self) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        (*this).cancelled_ = true;
        while (*this).operations_count_ > 0 {
            ConditionVariable::Wait(&raw mut (*this).release_condition_, &raw mut (*this).mutex_);
        }
    }

    pub unsafe fn Release(this: *mut Self) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        (*this).operations_count_ = (*this).operations_count_.wrapping_sub(1);
        if (*this).operations_count_ == 0 && (*this).cancelled_ {
            ConditionVariable::NotifyOne(&raw mut (*this).release_condition_);
        }
    }
}

/// A thread-safe barrier to manage lifetime of muti-threaded operations.
///
/// The barrier is used to determine if operations are allowed, and to keep track
/// of how many are currently active. Users will call TryLock() before starting
/// such operations. If the call succeeds the user can run the operation and the
/// barrier will keep track of it until the user signals that the operation is
/// completed. No operations are allowed after CancelAndWait() is called.
///
/// There is no explicit way of telling the barrier when an operation is
/// completed, instead for convenience TryLock() will return a RAII
/// like object that will do so on destruction.
///
/// For example:
///
/// OperationsBarrier barrier_;
///
/// void TearDown() {
///   barrier_.CancelAndWait();
/// }
///
/// void MaybeRunOperation() {
///   if (token = barrier_.TryLock()) Process();
/// }
///
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperationsBarrier {
    /// Mutex and condition variable enabling concurrent register and removing, as
    /// well as waiting for background tasks on {CancelAndWait}.
    pub mutex_: Mutex,
    pub release_condition_: ConditionVariable,
    pub cancelled_: bool,
    pub operations_count_: usize,
}

/// The owner of a Token which evaluates to true can safely perform an
/// operation while being certain it happens-before CancelAndWait(). Releasing
/// this Token relinquishes this right.
///
/// This class is thread-safe.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperationsBarrier_Token {
    pub outer_: *mut OperationsBarrier,
}

impl rt::Destroy for OperationsBarrier_Token {
    #[inline(always)]
    unsafe fn destroy(this: *mut OperationsBarrier_Token) { OperationsBarrier_Token::dtor(this) }
}

impl OperationsBarrier_Token {
    #[inline]
    pub unsafe fn new() -> Self { Self { outer_: std::ptr::null_mut::<OperationsBarrier>() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).outer_.is_null() {
            OperationsBarrier::Release((*this).outer_);
        }
    }

    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool { !(*this).outer_.is_null() }

    #[inline]
    pub unsafe fn new_OperationsBarrier_ptr(outer: *mut OperationsBarrier) -> Self { Self { outer_: outer } }
}

impl OperationsBarrier {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Mutex::ctor(&raw mut (*this).mutex_);
        ConditionVariable::ctor(&raw mut (*this).release_condition_);
        (*this).cancelled_ = false;
        (*this).operations_count_ = 0;
    }

    /// Users must call CancelAndWait() before destroying an instance of this
    /// class.
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ConditionVariable::dtor(&raw mut (*this).release_condition_);
        Mutex::dtor(&raw mut (*this).mutex_);
    }
}
