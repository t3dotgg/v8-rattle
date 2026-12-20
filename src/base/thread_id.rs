// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/thread-id.cc, src/base/thread-id.h

use std::marker::PhantomData;
use crate::lib::atomic::{
    AtomicBaseTrue, MEMORY_ORDER_SEQ_CST, __atomic_base, __cxx_atomic_base_impl, __cxx_atomic_impl, atomic,
};
use crate::src::base::flags::Eq;
use crate::src::base::logging::check_le_2;

/// Platform-independent, unique thread identifier.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadId {
    pub id: i32,
}

impl ThreadId {
    /// Returns ThreadId for current thread.
    #[inline]
    pub unsafe fn current() -> Self { Self::new(Self::get_current_thread_id()) }

    /// Returns invalid ThreadId (guaranteed not to be equal to any thread).
    #[inline]
    pub unsafe fn invalid() -> Self { Self::new(Self::INVALID_ID) }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.id == other.id }

    #[inline]
    pub unsafe fn ne(self, other: Self) -> bool { self.id != other.id }

    /// Checks whether this ThreadId refers to any thread.
    #[inline]
    pub unsafe fn is_valid(self) -> bool { self.id != Self::INVALID_ID }

    /// Converts ThreadId to an integer representation.
    #[inline]
    pub unsafe fn to_integer(self) -> i32 { self.id }

    pub const INVALID_ID: i32 = -1;

    #[inline]
    pub unsafe fn new(id: i32) -> Self { Self { id } }
}

rt::forward!(ThreadId as Eq<ThreadId>: eq(this: Self, other: Self) -> bool = Self::eq);

rt::thread_local! { pub static THREAD_ID: i32; }

pub static NEXT_THREAD_ID: rt::Global<atomic<i32, AtomicBaseTrue<i32>>> =
    rt::Global::new(atomic::<i32, AtomicBaseTrue<i32>> {
        base: AtomicBaseTrue::<i32> {
            base: __atomic_base::<i32, __cxx_atomic_base_impl<i32>> {
                __a: __cxx_atomic_impl::<i32, __cxx_atomic_base_impl<i32>> {
                    base: __cxx_atomic_base_impl::<i32> { __a_value: 1 },
                    _of: PhantomData,
                },
                _of: PhantomData,
            },
        },
        _of: PhantomData,
    });

impl ThreadId {
    pub unsafe fn try_get_current() -> Self {
        if *THREAD_ID.p() == 0 { Self::invalid() } else { Self::new(*THREAD_ID.p()) }
    }

    pub unsafe fn get_current_thread_id() -> i32 {
        if *THREAD_ID.p() == 0 {
            *THREAD_ID.p() =
                AtomicBaseTrue::fetch_add(NEXT_THREAD_ID.p() as *mut AtomicBaseTrue<i32>, 1, MEMORY_ORDER_SEQ_CST);
            check_le_2!(1, *THREAD_ID.p(), c"1 <= thread_id");
        }
        *THREAD_ID.p()
    }
}
