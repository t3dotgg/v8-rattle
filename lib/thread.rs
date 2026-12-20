// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__thread/support/pthread.h, third_party/libc++/src/include/__thread/this_thread.h, third_party/libc++/src/include/__thread/thread.h

use crate::imports;
use crate::experimental::fuzztests::modules_fuzztest;
use crate::experimental::redline::commands::roundtrip_command::Call;
use crate::experimental::redline::fast::scope::New;
use crate::imports::{destroy_47, pthread_setspecific, sched_yield, terminate};
use crate::lib::chrono::{DurationI64Nano, DurationRtf80Ratio, cmp, cmp_nano, cmp_ratio, duration, duration_cast};
use crate::lib::compare::{CmpUnspecifiedParam, gt_strong_ordering_2, lt, lt_strong_ordering_2};
use crate::lib::memory::UniquePtrThreadStruct;
use crate::lib::ratio::ratio;
use crate::lib::tuple::{get_1_tuple_ref, tuple_2};
use crate::lib::type_traits::__invoke_2;
use crate::lib::utility::{IntegerSequence0_3, __exchange};
use crate::opaque::__thread_struct_imp;

#[inline]
pub unsafe fn __libcpp_thread_get_id(__t: *const usize) -> usize { *__t }

#[inline]
pub unsafe fn __libcpp_thread_isnull(__t: *const usize) -> bool { __libcpp_thread_get_id(__t) == 0 }

#[inline]
pub unsafe fn __libcpp_thread_create(
    __t: *mut usize,
    __func: Option<unsafe fn(*mut rt::c_void) -> *mut rt::c_void>,
    __arg: *mut rt::c_void,
) -> i32 {
    rt::pthread_create(__t, std::ptr::null::<rt::c_void>(), __func, __arg)
}

#[inline]
pub unsafe fn __libcpp_thread_yield() { sched_yield(); }

#[inline]
pub unsafe fn __libcpp_tls_set(__key: u32, __p: *mut rt::c_void) -> i32 { pthread_setspecific(__key, __p) }

pub unsafe fn sleep_for<const N: isize, const M: i64, const K: isize, const L: i64>(__d: duration<i64, ratio<1, N>>) {
    if gt_strong_ordering_2(cmp::<N>(__d, duration::<i64, ratio<1, N>>::zero()), CmpUnspecifiedParam { _empty: 0 }) {
        // The standard guarantees a 64bit signed integer resolution for nanoseconds,
        // so use INT64_MAX / 1e9 as cut-off point. Use a constant to avoid <climits>
        // and issues with long double folding on PowerPC with GCC.
        let max =
            DurationRtf80Ratio { __rep: rt::f80_from_bits(0x89705f4100000000, 0x4020), _of: std::marker::PhantomData };
        let mut ns: DurationI64Nano;
        if lt(cmp_ratio::<N, M>(__d, max), CmpUnspecifiedParam { _empty: 0 }) {
            ns = duration_cast::<N, K, L>(__d);
            if lt_strong_ordering_2(cmp_nano::<N, K, L>(ns, __d), CmpUnspecifiedParam { _empty: 0 }) {
                DurationI64Nano::inc(&raw mut ns);
            }
        } else {
            ns = DurationI64Nano::max();
        }
        imports::sleep_for(&raw const ns);
    }
}

#[inline]
pub unsafe fn yield_() { __libcpp_thread_yield(); }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __thread_struct {
    pub __p: *mut __thread_struct_imp,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __thread_specific_ptr {
    pub __key: u32,
}

impl __thread_specific_ptr {
    pub unsafe fn set_pointer(this: *mut Self, __p: *mut __thread_struct) {
        __libcpp_tls_set((*this).__key, __p as *mut rt::c_void);
    }
}

#[inline]
pub unsafe fn __thread_execute<_Fp: Copy>(__t: *mut tuple_2<UniquePtrThreadStruct, _Fp>, p2: IntegerSequence0_3)
where
    _Fp: Call,
{
    __invoke_2::<_Fp>(get_1_tuple_ref::<UniquePtrThreadStruct, _Fp>(__t));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct thread {
    pub __t: usize,
}

impl thread {
    #[inline]
    pub unsafe fn new() -> Self { Self { __t: 0 } }

    #[inline]
    pub unsafe fn new_move(__t: *mut Self) -> Self { Self { __t: __exchange::<usize>(&raw mut (*__t).__t, 0) } }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, __t: *mut Self) -> *mut Self {
        if !__libcpp_thread_isnull(&raw const (*this).__t) {
            terminate();
        }
        (*this).__t = __exchange::<usize>(&raw mut (*__t).__t, 0);
        this
    }

    #[inline]
    pub unsafe fn joinable(this: *const Self) -> bool { !__libcpp_thread_isnull(&raw const (*this).__t) }
}

impl rt::Destroy for thread {
    #[inline(always)]
    unsafe fn destroy(this: *mut thread) { destroy_47(this) }
}

impl New for thread {
    #[inline(always)]
    unsafe fn new() -> Self { thread::new() }
}

impl modules_fuzztest::New<*mut thread, false, (), (), (), false> for thread {
    #[inline(always)]
    unsafe fn new(__t: *mut Self) -> Self { thread::new_move(__t) }
}
