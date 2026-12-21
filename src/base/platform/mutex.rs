// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/platform/mutex.cc, src/base/platform/mutex.h

use crate::imports::{lock, try_lock, unlock};
use crate::include::v8_maybe::NewWithZone;
use crate::lib::absl::synchronization::mutex;
use crate::lib::atomic::{__atomic_base, atomic};
use crate::lib::optional::{Destroy_3, OptionalMutexGuard};
use crate::src::base::platform::platform::OS;
use rt::{Place as _, Ptr, Text as _};

// Mutex - a replacement for std::mutex
//
// This class is a synchronization primitive that can be used to protect shared
// data from being simultaneously accessed by multiple threads. A mutex offers
// exclusive, non-recursive ownership semantics:
// - A calling thread owns a mutex from the time that it successfully calls
//   either |Lock()| or |try_lock()| until it calls |unlock()|.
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
    pub unsafe fn assert_held(&self) {
        // If this access results in a race condition being detected by TSan, this
        // means that you in fact did *not* hold the mutex.
        // DCHECK_EQ(1, level_);
    }
}

impl rt::Destroy for Mutex {
    #[inline(always)]
    unsafe fn destroy(this: *mut Mutex) { Mutex::destroy(&*this) }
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
//   calls to |unlock()|.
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
    pub thread_id: atomic<i32, __atomic_base<i32>>,
    pub level_: i32,
    pub mutex: Mutex,
}

impl RecursiveMutex {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().thread_id = atomic::<i32, __atomic_base<i32>>::from_value(0);
        self.m().level_ = 0;
        self.mutex.construct();
    }
}

impl rt::Destroy for RecursiveMutex {
    #[inline(always)]
    unsafe fn destroy(this: *mut RecursiveMutex) { RecursiveMutex::destroy(&*this) }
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
    pub mutex: Ptr<Mutex>,
}

pub type MutexGuard = LockGuard<Mutex>;

pub type RecursiveMutexGuard = LockGuard<RecursiveMutex>;

impl MutexGuard {
    #[inline]
    pub unsafe fn new(mutex: Ptr<Mutex>) -> Self {
        let this = Self { mutex };
        // DCHECK_NOT_NULL(mutex);
        Mutex::lock(this.mutex.raw());
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        if !self.mutex.is_null() {
            // mutex may have been moved away.
            Mutex::unlock(self.mutex.raw());
        }
    }
}

impl rt::Destroy for MutexGuard {
    #[inline(always)]
    unsafe fn destroy(this: *mut MutexGuard) { MutexGuard::destroy(&*this) }
}

rt::forward!(MutexGuard as NewWithZone<Ptr<Mutex>, false, (), (), (), false>: new(mutex: Ptr<Mutex>) -> Self = Self::new);
#[cfg(feature = "v8")]
rt::forward!(RecursiveMutexGuard as NewWithZone<Ptr<RecursiveMutex>, false, (), (), (), false>: new(mutex: Ptr<RecursiveMutex>) -> Self = Self::new);
#[cfg(feature = "v8")]
rt::forward!(MutexGuard as NewWithZone<Ptr<MutexGuard>, false, (), (), (), false>: new(other: Ptr<MutexGuard>) -> Self = Self::new_move);
rt::forward!(MutexGuard as Destroy_3: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(RecursiveMutexGuard as Destroy_3: destroy(&self) = Self::destroy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutexGuardIf {
    pub mutex: OptionalMutexGuard,
}

impl MutexGuardIf {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn destroy(&self) { self.mutex.destroy(); }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct(&self, mut mutex: Ptr<Mutex>, enable_mutex: bool) {
        self.m().mutex = OptionalMutexGuard::new();
        if enable_mutex {
            self.mutex.emplace_with_arg_2::<Ptr<Ptr<Mutex>>, Ptr<Mutex>>(mutex.p());
        }
    }
}

#[cfg(feature = "v8")]
impl rt::Destroy for MutexGuardIf {
    #[inline(always)]
    unsafe fn destroy(this: *mut MutexGuardIf) { MutexGuardIf::destroy(&*this) }
}

impl RecursiveMutex {
    pub unsafe fn destroy(&self) {
        rt::dcheck!(0 == self.level_);
        self.mutex.destroy();
    }

    /// Locks the mutex. If another thread has already locked the mutex, a call to
    /// |Lock()| will block execution until the lock is acquired. A thread may call
    /// |Lock()| on a recursive mutex repeatedly. Ownership will only be released
    /// after the thread makes a matching number of calls to |unlock()|.
    /// The behavior is undefined if the mutex is not unlocked before being
    /// destroyed, i.e. some thread still owns it.
    pub unsafe fn lock(&self) {
        let own_id = OS::get_current_thread_id();
        if self.thread_id.to_value() == own_id {
            self.m().level_ = self.level_.wrapping_add(1);
            return;
        }
        Mutex::lock(self.mutex.p().raw());
        rt::dcheck!(0 == self.level_);
        self.thread_id.assign(own_id);
        self.m().level_ = 1;
    }

    /// Unlocks the mutex if its level of ownership is 1 (there was exactly one
    /// more call to |Lock()| than there were calls to unlock() made by this
    /// thread), reduces the level of ownership by 1 otherwise. The mutex must be
    /// locked by the current thread of execution, otherwise, the behavior is
    /// undefined.
    pub unsafe fn unlock(&self) {
        self.m().level_ = self.level_.wrapping_sub(1);
        if self.level_ == 0 {
            self.thread_id.assign(0);
            Mutex::unlock(self.mutex.p().raw());
        }
    }

    /// Tries to lock the given mutex. Returns whether the mutex was
    /// successfully locked.
    /// Note: Instead of `DCHECK(!mutex.try_lock())` use `mutex.assert_held()`.
    pub unsafe fn try_lock(&self) -> bool {
        let own_id = OS::get_current_thread_id();
        if self.thread_id.to_value() == own_id {
            self.m().level_ = self.level_.wrapping_add(1);
            return true;
        }
        if Mutex::try_lock(self.mutex.p().raw()) {
            rt::dcheck!(0 == self.level_);
            self.thread_id.assign(own_id);
            self.m().level_ = 1;
            return true;
        }
        false
    }
}

impl Mutex {
    pub unsafe fn construct(&self) { self.m().native_handle = mutex::Mutex::new(); }

    // DCHECK_EQ(0, level_);
    pub unsafe fn destroy(&self) {}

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

    /// Unlocks the given mutex. The mutex is assumed to be locked and owned by
    /// the calling thread on entrance.
    pub unsafe fn unlock(this: *mut Self) {
        let mutex = &raw mut (*this).native_handle;
        let word = rt::atomic_load(mutex.cast::<isize>(), rt::RELAXED);
        // A writer has it, nobody writes events, and either nobody waits or somebody was woken already.
        if !cfg!(sanitizer)
            && (word ^ (WRITER | DESIG)) & (EVENT | WRITER | WAIT | DESIG) < (WAIT | DESIG)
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
    !cfg!(sanitizer)
        && word & (WRITER | READER | EVENT) == 0
        && rt::atomic_compare_and_swap(mutex, word, word | WRITER, rt::ACQUIRE, rt::RELAXED) == word
}
