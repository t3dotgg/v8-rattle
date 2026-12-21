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
use crate::imports::{__thread_local_data, dispose_46, pthread_setspecific, sched_yield, terminate};
use crate::include::v8_maybe::{New, NewWithZone};
use crate::lib::chrono::{cmp, cmp_nano, cmp_ratio, duration, duration_cast_duration, nanoseconds};
use crate::lib::compare::{CmpUnspecifiedParam, gt_strong_ordering_2, lt, lt_strong_ordering_2};
use crate::lib::functional::InvokeHandleReplacementFieldClosure;
use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::ratio::ratio;
use crate::lib::tuple::{get_mut_1, get_mut_2_2, tuple};
use crate::lib::utility::{__exchange, __integer_sequence_0, __integer_sequence_2};
use crate::opaque::__thread_struct_imp;
use rt::{Place as _, Ptr, Text as _};
use std::ptr;
use std::marker::PhantomData;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::tuple::get_mut_0;

#[inline]
pub unsafe fn __libcpp_thread_get_id(__t: Ptr<usize>) -> usize { *__t }

#[inline]
pub unsafe fn __libcpp_thread_isnull(__t: Ptr<usize>) -> bool { __libcpp_thread_get_id(__t) == 0 }

#[inline]
pub unsafe fn __libcpp_thread_create(
    __t: Ptr<usize>,
    __func: Option<unsafe fn(*mut rt::c_void) -> *mut rt::c_void>,
    __arg: Ptr<rt::c_void>,
) -> i32 {
    rt::pthread_create(__t.raw(), ptr::null_mut::<rt::c_void>(), __func, __arg.raw())
}

#[inline]
pub unsafe fn __libcpp_thread_yield() { sched_yield(); }

#[inline]
pub unsafe fn __libcpp_tls_set(__key: u32, __p: Ptr<rt::c_void>) -> i32 { pthread_setspecific(__key, __p.raw()) }

pub unsafe fn sleep_for<const N: isize, const M: i64, const K: isize, const L: i64>(__d: duration<i64, ratio<1, N>>) {
    if gt_strong_ordering_2(cmp(__d, duration::<i64, ratio<1, N>>::zero()), CmpUnspecifiedParam { _empty: 0 }) {
        // The standard guarantees a 64bit signed integer resolution for nanoseconds,
        // so use INT64_MAX / 1e9 as cut-off point. Use a constant to avoid <climits>
        // and issues with long double folding on PowerPC with GCC.
        let max =
            duration::<rt::f80, ratio<1>> { __rep: rt::f80_from_bits(0x89705f4100000000, 0x4020), _of: PhantomData };
        let ns: nanoseconds;
        if lt(cmp_ratio::<_, M>(__d, max), CmpUnspecifiedParam { _empty: 0 }) {
            ns = duration_cast_duration::<_, _, 1000000000, K, L>(__d);
            if lt_strong_ordering_2(cmp_nano::<_, K, L>(ns, __d), CmpUnspecifiedParam { _empty: 0 }) {
                ns.inc();
            }
        } else {
            ns = nanoseconds::max();
        }
        imports::sleep_for(ns.p().raw());
    }
}

#[inline]
pub unsafe fn yield_() { __libcpp_thread_yield(); }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __thread_struct {
    pub __p: Ptr<__thread_struct_imp>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __thread_specific_ptr {
    pub __key: u32,
}

impl __thread_specific_ptr {
    pub unsafe fn set_pointer(&self, __p: Ptr<__thread_struct>) { __libcpp_tls_set(self.__key, __p.cast()); }
}

#[inline]
pub unsafe fn __thread_execute<_Fp: Copy, T: Copy>(__t: Ptr<T>, p2: __integer_sequence_0)
where
    Ptr<_Fp>: Invoke,
    Ptr<T>: Get<_Fp>,
{
    <Ptr<_Fp> as Invoke>::__invoke(<Ptr<T> as Get<_Fp>>::get(__t));
}

#[inline]
pub unsafe fn __thread_execute_2<_Fp: Copy, _Args0: Copy>(
    __t: Ptr<tuple<unique_ptr<__thread_struct, default_delete<__thread_struct>>, _Fp, _Args0>>,
    p2: __integer_sequence_2,
) where
    Ptr<_Fp>: InvokeHandleReplacementFieldClosure<_Args0, _Fp, _Args0, ()>,
{
    <Ptr<_Fp> as InvokeHandleReplacementFieldClosure<_Args0, _Fp, _Args0, ()>>::__invoke(
        get_mut_1(__t),
        *get_mut_2_2(__t),
    );
}

pub trait Invoke: Sized {
    unsafe fn __invoke(__args: Self);
}

pub trait Get<_Tp1>: Sized {
    unsafe fn get(__t: Self) -> Ptr<_Tp1>;
}

pub unsafe fn __thread_proxy<_Fp: Copy, T: Copy>(__vp: Ptr<rt::c_void>) -> Ptr<rt::c_void>
where
    unique_ptr<_Fp, default_delete<_Fp>>: rt::Destroy,
    Ptr<_Fp>: Get_2<T> + Get<T>,
    Ptr<T>: Invoke,
{
    // _Fp = tuple< unique_ptr<__thread_struct>, Functor, Args...>
    rt::scoped!(unique_ptr<_Fp, default_delete<_Fp>>, p = unique_ptr::<_Fp, default_delete<_Fp>>::with_ptr(__vp.cast()));
    (*__thread_local_data()).set_pointer(<Ptr<_Fp> as Get_2<T>>::get(p.get()).release());
    __thread_execute::<T, _>(p.get(), rt::zeroed!(__integer_sequence_0));
    Ptr::null()
}

#[cfg(feature = "testing")]
pub unsafe fn __thread_proxy_2<T: Copy, U: Copy>(__vp: Ptr<rt::c_void>) -> Ptr<rt::c_void>
where
    unique_ptr<
        tuple<unique_ptr<__thread_struct, default_delete<__thread_struct>>, T, U>,
        default_delete<tuple<unique_ptr<__thread_struct, default_delete<__thread_struct>>, T, U>>,
    >: rt::Destroy,
    Ptr<T>: InvokeHandleReplacementFieldClosure<U, T, U, ()>,
{
    // _Fp = tuple< unique_ptr<__thread_struct>, Functor, Args...>
    rt::scoped!(
        unique_ptr<
            tuple<unique_ptr<__thread_struct, default_delete<__thread_struct>>, T, U>,
            default_delete<tuple<unique_ptr<__thread_struct, default_delete<__thread_struct>>, T, U>>,
        >,
        p = unique_ptr::<
            tuple<unique_ptr<__thread_struct, default_delete<__thread_struct>>, T, U>,
            default_delete<tuple<unique_ptr<__thread_struct, default_delete<__thread_struct>>, T, U>>,
        >::with_ptr(__vp.cast())
    );
    (*__thread_local_data()).set_pointer(get_mut_0(p.get()).release());
    __thread_execute_2(p.get(), rt::zeroed!(__integer_sequence_2));
    Ptr::null()
}

pub trait Get_2<_Tp1>: Sized {
    unsafe fn get(__t: Self) -> Ptr<unique_ptr<__thread_struct, default_delete<__thread_struct>>>;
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
    pub unsafe fn new_move(__t: Ptr<Self>) -> Self { Self { __t: __exchange(__t.__t.p(), 0) } }

    #[inline]
    pub unsafe fn assign_move(&self, __t: Ptr<Self>) -> Ptr<Self> {
        if !__libcpp_thread_isnull(self.__t.p()) {
            terminate();
        }
        self.m().__t = __exchange(__t.__t.p(), 0);
        self.p()
    }

    #[inline]
    pub unsafe fn joinable(&self) -> bool { !__libcpp_thread_isnull(self.__t.p()) }
}

impl rt::Destroy for thread {
    #[inline(always)]
    unsafe fn destroy(this: *mut thread) { dispose_46(this) }
}

rt::forward!(thread as New: new() -> Self = Self::new);
rt::forward!(thread as NewWithZone<Ptr<thread>, false, (), (), (), false>: new(__t: Ptr<thread>) -> Self = Self::new_move);
