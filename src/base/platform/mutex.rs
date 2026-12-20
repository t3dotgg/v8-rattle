// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/platform/mutex.cc, src/base/platform/mutex.h

use crate::experimental::fuzztests::modules_fuzztest::{Destroy, New};
use crate::experimental::redline::base::json_parser;
use crate::imports::{lock, try_lock, unlock};
use crate::lib::absl::synchronization::mutex;
use crate::lib::atomic::{AtomicBaseI32, AtomicI32};
use crate::lib::optional::OptionalMutexGuard;
use crate::src::base::platform::platform::OS;

// Mutex - a replacement for std::mutex
//
// This class is a synchronization primitive that can be used to protect shared
// data from being simultaneously accessed by multiple threads. A mutex offers
// exclusive, non-recursive ownership semantics:
// - A calling thread owns a mutex from the time that it successfully calls
//   either |Lock()| or |try_lock()| until it calls |Unlock()|.
// - When a thread owns a mutex, all other threads will block (for calls to
//   |Lock()|) or receive a |false| return value (for |try_lock()|) if they
//   attempt to claim ownership of the mutex.
// A calling thread must not own the mutex prior to calling |Lock()| or
// |try_lock()|. The behavior of a program is undefined if a mutex is destroyed
// while still owned by some thread. The Mutex class is non-copyable.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mutex {
    pub native_handle: mutex::Mutex,
}

impl Mutex {
    #[inline(always)]
    pub unsafe fn assert_held(this: *const Self) {
        // If this access results in a race condition being detected by TSan, this
        // means that you in fact did *not* hold the mutex.
    }
}

impl rt::Destroy for Mutex {
    #[inline(always)]
    unsafe fn destroy(this: *mut Mutex) { Mutex::destroy(this) }
}

// RecursiveMutex - a replacement for std::recursive_mutex
//
// This class is a synchronization primitive that can be used to protect shared
// data from being simultaneously accessed by multiple threads. A recursive
// mutex offers exclusive, recursive ownership semantics:
// - A calling thread owns a recursive mutex for a period of time that starts
//   when it successfully calls either |Lock()| or |try_lock()|. During this
//   period, the thread may make additional calls to |Lock()| or |try_lock()|.
//   The period of ownership ends when the thread makes a matching number of
//   calls to |Unlock()|.
// - When a thread owns a recursive mutex, all other threads will block (for
//   calls to |Lock()|) or receive a |false| return value (for |try_lock()|) if
//   they attempt to claim ownership of the recursive mutex.
// - The maximum number of times that a recursive mutex may be locked is
//   unspecified, but after that number is reached, calls to |Lock()| will
//   probably abort the process and calls to |try_lock()| return false.
// The behavior of a program is undefined if a recursive mutex is destroyed
// while still owned by some thread. The RecursiveMutex class is non-copyable.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecursiveMutex {
    pub thread_id: AtomicI32,
    pub level_: i32,
    pub mutex: Mutex,
}

impl RecursiveMutex {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).thread_id = AtomicI32::from_d(0);
        (*this).level_ = 0;
        Mutex::construct(&raw mut (*this).mutex);
    }
}

impl rt::Destroy for RecursiveMutex {
    #[inline(always)]
    unsafe fn destroy(this: *mut RecursiveMutex) { RecursiveMutex::destroy(this) }
}

pub trait Construct: Sized {
    unsafe fn construct(this: *mut Self);
}

impl Construct for RecursiveMutex {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { RecursiveMutex::construct(this) }
}

// LockGuard
//
// This class is a mutex wrapper that provides a convenient RAII-style mechanism
// for owning a mutex for the duration of a scoped block.
// When a LockGuard object is created, it attempts to take ownership of the
// mutex it is given. When control leaves the scope in which the LockGuard
// object was created, the LockGuard is destructed and the mutex is released.
// The LockGuard class is non-copyable.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LockGuard<Mutex> {
    pub mutex: *mut Mutex,
}

impl<Mutex: Copy> LockGuard<Mutex> {
    #[inline]
    pub unsafe fn new(mutex: *mut Mutex) -> Self
    where
        Mutex: Lock,
    {
        let this = Self { mutex };
        <Mutex as Lock>::lock(this.mutex);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        Mutex: Unlock,
    {
        if !(*this).mutex.is_null() {
            // mutex may have been moved away.
            <Mutex as Unlock>::unlock((*this).mutex);
        }
    }
}

impl<Mutex: Copy> rt::Destroy for LockGuard<Mutex>
where
    Mutex: Unlock,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut LockGuard<Mutex>) { LockGuard::<Mutex>::destroy(this) }
}

impl New<*mut Mutex, false, (), (), (), false> for LockGuard<Mutex> {
    #[inline(always)]
    unsafe fn new(mutex: *mut Mutex) -> Self { LockGuard::<Mutex>::new(mutex) }
}

impl New<*mut RecursiveMutex, false, (), (), (), false> for LockGuard<RecursiveMutex> {
    #[inline(always)]
    unsafe fn new(mutex: *mut RecursiveMutex) -> Self { LockGuard::<RecursiveMutex>::new(mutex) }
}

#[cfg(feature = "v8")]
impl New<*mut LockGuard<Mutex>, false, (), (), (), false> for LockGuard<Mutex> {
    #[inline(always)]
    unsafe fn new(other: *mut Self) -> Self { LockGuard::<Mutex>::new_move(other) }
}

impl<Mutex: Copy> Destroy<(), (), (), 0, 0, 0> for LockGuard<Mutex>
where
    Mutex: Unlock,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { LockGuard::<Mutex>::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutexGuardIf {
    pub mutex: OptionalMutexGuard,
}

impl MutexGuardIf {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { OptionalMutexGuard::destroy(&raw mut (*this).mutex); }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct(this: *mut Self, mut mutex: *mut Mutex, enable_mutex: bool) {
        (*this).mutex = OptionalMutexGuard::new();
        if enable_mutex {
            OptionalMutexGuard::emplace::<Mutex>(&raw mut (*this).mutex, &raw mut mutex);
        }
    }
}

#[cfg(feature = "v8")]
impl rt::Destroy for MutexGuardIf {
    #[inline(always)]
    unsafe fn destroy(this: *mut MutexGuardIf) { MutexGuardIf::destroy(this) }
}

impl RecursiveMutex {
    pub unsafe fn destroy(this: *mut Self) { Mutex::destroy(&raw mut (*this).mutex); }
}

pub trait Lock: Sized {
    unsafe fn lock(this: *mut Self);
}

impl RecursiveMutex {
    /// Locks the mutex. If another thread has already locked the mutex, a call to
    /// |Lock()| will block execution until the lock is acquired. A thread may call
    /// |Lock()| on a recursive mutex repeatedly. Ownership will only be released
    /// after the thread makes a matching number of calls to |Unlock()|.
    /// The behavior is undefined if the mutex is not unlocked before being
    /// destroyed, i.e. some thread still owns it.
    pub unsafe fn lock(this: *mut Self) {
        let own_id = OS::get_current_thread_id();
        if AtomicBaseI32::to_i32(&raw const (*this).thread_id.base.base) == own_id {
            (*this).level_ = (*this).level_.wrapping_add(1);
            return;
        }
        Mutex::lock(&raw mut (*this).mutex);
        AtomicI32::assign(&raw mut (*this).thread_id, own_id);
        (*this).level_ = 1;
    }
}

impl Lock for RecursiveMutex {
    #[inline(always)]
    unsafe fn lock(this: *mut Self) { RecursiveMutex::lock(this) }
}

pub trait Unlock: Sized {
    unsafe fn unlock(this: *mut Self);
}

impl RecursiveMutex {
    /// Unlocks the mutex if its level of ownership is 1 (there was exactly one
    /// more call to |Lock()| than there were calls to unlock() made by this
    /// thread), reduces the level of ownership by 1 otherwise. The mutex must be
    /// locked by the current thread of execution, otherwise, the behavior is
    /// undefined.
    pub unsafe fn unlock(this: *mut Self) {
        (*this).level_ = (*this).level_.wrapping_sub(1);
        if (*this).level_ == 0 {
            AtomicI32::assign(&raw mut (*this).thread_id, 0);
            Mutex::unlock(&raw mut (*this).mutex);
        }
    }
}

impl Unlock for RecursiveMutex {
    #[inline(always)]
    unsafe fn unlock(this: *mut Self) { RecursiveMutex::unlock(this) }
}

impl RecursiveMutex {
    /// Tries to lock the given mutex. Returns whether the mutex was
    /// successfully locked.
    /// Note: Instead of `DCHECK(!mutex.try_lock())` use `mutex.assert_held()`.
    pub unsafe fn try_lock(this: *mut Self) -> bool {
        let own_id = OS::get_current_thread_id();
        if AtomicBaseI32::to_i32(&raw const (*this).thread_id.base.base) == own_id {
            (*this).level_ = (*this).level_.wrapping_add(1);
            return true;
        }
        if Mutex::try_lock(&raw mut (*this).mutex) {
            AtomicI32::assign(&raw mut (*this).thread_id, own_id);
            (*this).level_ = 1;
            return true;
        }
        false
    }
}

impl Mutex {
    pub unsafe fn construct(this: *mut Self) { (*this).native_handle = mutex::Mutex::new(); }
}

impl json_parser::Construct for Mutex {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { Mutex::construct(this) }
}

impl Mutex {
    pub unsafe fn destroy(this: *mut Self) {}
}

impl Destroy<(), (), (), 0, 0, 0> for Mutex {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { Mutex::destroy(this) }
}

impl Mutex {
    /// Locks the given mutex. If the mutex is currently unlocked, it becomes
    /// locked and owned by the calling thread, and immediately. If the mutex
    /// is already locked by another thread, suspends the calling thread until
    /// the mutex is unlocked.
    pub unsafe fn lock(this: *mut Self) {
        let mutex = &raw mut (*this).native_handle;
        if !take(mutex.cast()) {
            lock(mutex);
        }
    }
}

impl Lock for Mutex {
    #[inline(always)]
    unsafe fn lock(this: *mut Self) { Mutex::lock(this) }
}

impl Mutex {
    /// Unlocks the given mutex. The mutex is assumed to be locked and owned by
    /// the calling thread on entrance.
    pub unsafe fn unlock(this: *mut Self) {
        let mutex = &raw mut (*this).native_handle;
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
        unlock(mutex);
    }
}

impl Unlock for Mutex {
    #[inline(always)]
    unsafe fn unlock(this: *mut Self) { Mutex::unlock(this) }
}

impl Mutex {
    /// Tries to lock the given mutex. Returns whether the mutex was
    /// successfully locked.
    /// Note: Instead of `DCHECK(!mutex.try_lock())` use `mutex.assert_held()`.
    pub unsafe fn try_lock(this: *mut Self) -> bool {
        let mutex = &raw mut (*this).native_handle;
        take(mutex.cast()) || try_lock(mutex)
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
