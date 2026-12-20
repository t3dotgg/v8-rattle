// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/platform/mutex.cc, src/base/platform/mutex.h

use crate::imports::{absl_lock, absl_unlock, try_lock};
use crate::lib::__atomic::atomic::{__atomic_base_i32_0, atomic_i32};
use crate::lib::__optional::optional::optional_MutexGuard;
use crate::src::base::platform::platform::OS;

impl RecursiveMutex {
    pub unsafe fn dtor(this: *mut Self) { Mutex::dtor(&raw mut (*this).mutex_); }

    pub unsafe fn Lock(this: *mut Self) {
        let own_id = OS::GetCurrentThreadId();
        if __atomic_base_i32_0::to_i32(&raw const (*this).thread_id_.base.base) == own_id {
            (*this).level_ = (*this).level_.wrapping_add(1);
            return;
        }
        Mutex::Lock(&raw mut (*this).mutex_);
        atomic_i32::op_assign(&raw mut (*this).thread_id_, own_id);
        (*this).level_ = 1;
    }

    pub unsafe fn Unlock(this: *mut Self) {
        (*this).level_ = (*this).level_.wrapping_sub(1);
        if (*this).level_ == 0 {
            atomic_i32::op_assign(&raw mut (*this).thread_id_, 0);
            Mutex::Unlock(&raw mut (*this).mutex_);
        }
    }

    pub unsafe fn TryLock(this: *mut Self) -> bool {
        let own_id = OS::GetCurrentThreadId();
        if __atomic_base_i32_0::to_i32(&raw const (*this).thread_id_.base.base) == own_id {
            (*this).level_ = (*this).level_.wrapping_add(1);
            return true;
        }
        if Mutex::TryLock(&raw mut (*this).mutex_) {
            atomic_i32::op_assign(&raw mut (*this).thread_id_, own_id);
            (*this).level_ = 1;
            return true;
        }
        false
    }
}

impl Mutex {
    pub unsafe fn ctor(this: *mut Self) {
        (*this).native_handle_ = crate::lib::third_party::abseil_cpp::absl::synchronization::mutex::Mutex::new();
    }

    pub unsafe fn dtor(this: *mut Self) {}

    pub unsafe fn Lock(this: *mut Self) {
        let mutex = &raw mut (*this).native_handle_;
        if !take(mutex.cast()) {
            absl_lock(mutex);
        }
    }

    pub unsafe fn Unlock(this: *mut Self) {
        let mutex = &raw mut (*this).native_handle_;
        let word = rt::atomic_load(mutex.cast::<isize>(), rt::RELAXED);
        // A writer has it, nobody writes events, and either nobody waits or somebody was woken already.
        if (word ^ (WRITER | DESIG)) & (EVENT | WRITER | WAIT | DESIG) < (WAIT | DESIG)
            && rt::atomic_compare_and_swap(
                mutex.cast::<isize>(),
                word,
                word & !(WR_WAIT | WRITER),
                rt::RELEASE,
                rt::RELAXED,
            ) == word
        {
            return;
        }
        absl_unlock(mutex);
    }

    pub unsafe fn TryLock(this: *mut Self) -> bool {
        let mutex = &raw mut (*this).native_handle_;
        take(mutex.cast()) || try_lock(mutex)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mutex {
    pub native_handle_: crate::lib::third_party::abseil_cpp::absl::synchronization::mutex::Mutex,
}

impl rt::Destroy for Mutex {
    #[inline(always)]
    unsafe fn destroy(this: *mut Mutex) { Mutex::dtor(this) }
}

impl Mutex {
    #[inline(always)]
    pub unsafe fn AssertHeld(this: *const Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecursiveMutex {
    pub thread_id_: atomic_i32,
    pub level_: i32,
    pub mutex_: Mutex,
}

impl rt::Destroy for RecursiveMutex {
    #[inline(always)]
    unsafe fn destroy(this: *mut RecursiveMutex) { RecursiveMutex::dtor(this) }
}

impl RecursiveMutex {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).thread_id_ = atomic_i32::__Cr_new_T_c444d(0);
        (*this).level_ = 0;
        Mutex::ctor(&raw mut (*this).mutex_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LockGuard<Mutex> {
    pub mutex_: *mut Mutex,
}

impl rt::Destroy for LockGuard<Mutex> {
    #[inline(always)]
    unsafe fn destroy(this: *mut LockGuard<Mutex>) { LockGuard::<Mutex>::base_dtor_4ba6f(this) }
}

impl LockGuard<Mutex> {
    #[inline]
    pub unsafe fn new(mutex: *mut Mutex) -> Self {
        let this = Self { mutex_: mutex };
        Mutex::Lock(this.mutex_);
        this
    }

    #[inline]
    pub unsafe fn base_dtor_4ba6f(this: *mut Self) {
        if !(*this).mutex_.is_null() {
            // mutex_ may have been moved away.
            Mutex::Unlock((*this).mutex_);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutexGuardIf {
    pub mutex_: optional_MutexGuard,
}

#[cfg(feature = "v8")]
impl rt::Destroy for MutexGuardIf {
    #[inline(always)]
    unsafe fn destroy(this: *mut MutexGuardIf) { MutexGuardIf::dtor(this) }
}

impl MutexGuardIf {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { optional_MutexGuard::__Cr_dtor_02cad(&raw mut (*this).mutex_); }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut mutex: *mut Mutex, enable_mutex: bool) {
        (*this).mutex_ = optional_MutexGuard::__Cr_new_5e35f();
        if enable_mutex {
            optional_MutexGuard::emplace_Mutex_ptr_ref(&raw mut (*this).mutex_, &raw mut mutex);
        }
    }
}

/// The bits of absl's word, by its names for them (kMuReader ..). The higher ones are the list of those who wait.
const READER: isize = 1;

const DESIG: isize = 2;

const WAIT: isize = 4;

const WRITER: isize = 8;

const EVENT: isize = 0x10;

const WR_WAIT: isize = 0x20;

#[inline(always)]
unsafe fn take(mutex: *mut isize) -> bool {
    let word = rt::atomic_load(mutex, rt::RELAXED);
    word & (WRITER | READER | EVENT) == 0
        && rt::atomic_compare_and_swap(mutex, word, word | WRITER, rt::ACQUIRE, rt::RELAXED) == word
}
