// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/thread-id.cc, src/base/thread-id.h

use crate::lib::__atomic::atomic::{__Cr___atomic_base_65f19, __Cr___atomic_base_b8bb1, atomic_i32};
use crate::lib::__atomic::memory_order::memory_order_seq_cst;
use crate::lib::__atomic::support::__cxx_atomic_impl;
use crate::lib::__atomic::support::c11::__Cr___cxx_atomic_base_impl_4cd1b;
use crate::src::base::logging::{CmpLEImpl_i32_i32, V8_Fatal};

rt::thread_local! { pub static thread_id: i32; }

pub static next_thread_id: rt::Global<atomic_i32> = rt::Global::new(atomic_i32 {
    base: __Cr___atomic_base_b8bb1::<i32> {
        base: __Cr___atomic_base_65f19::<i32, __Cr___cxx_atomic_base_impl_4cd1b<i32>> {
            __a_: __cxx_atomic_impl::<i32, __Cr___cxx_atomic_base_impl_4cd1b<i32>> {
                base: __Cr___cxx_atomic_base_impl_4cd1b::<i32> { __a_value: 1 },
                _of: std::marker::PhantomData,
            },
            _of: std::marker::PhantomData,
        },
    },
    _of: std::marker::PhantomData,
});

impl ThreadId {
    pub unsafe fn TryGetCurrent() -> Self {
        if *thread_id.p() == 0 { Self::Invalid() } else { Self::new(*thread_id.p()) }
    }

    pub unsafe fn GetCurrentThreadId() -> i32 {
        if *thread_id.p() == 0 {
            *thread_id.p() = __Cr___atomic_base_b8bb1::<i32>::fetch_add(
                next_thread_id.p() as *mut __Cr___atomic_base_b8bb1<i32>,
                1,
                memory_order_seq_cst,
            );
            let _cmp = CmpLEImpl_i32_i32(1, *thread_id.p());
            rt::check!(_cmp, V8_Fatal, c"1 <= thread_id");
        }
        *thread_id.p()
    }
}

/// Platform-independent, unique thread identifier.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadId {
    pub id_: i32,
}

impl ThreadId {
    /// Returns ThreadId for current thread.
    #[inline]
    pub unsafe fn Current() -> Self { Self::new(Self::GetCurrentThreadId()) }

    /// Returns invalid ThreadId (guaranteed not to be equal to any thread).
    #[inline]
    pub unsafe fn Invalid() -> Self { Self::new(Self::kInvalidId) }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.id_ == other.id_ }

    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.id_ != other.id_ }

    /// Checks whether this ThreadId refers to any thread.
    #[inline]
    pub unsafe fn IsValid(self) -> bool { self.id_ != Self::kInvalidId }

    /// Converts ThreadId to an integer representation.
    #[inline]
    pub unsafe fn ToInteger(self) -> i32 { self.id_ }

    pub const kInvalidId: i32 = -1;

    #[inline]
    pub unsafe fn new(id: i32) -> Self { Self { id_: id } }
}
