//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/unwrap_iter.h

use crate::src::copies::lib::__algorithm::unwrap_iter::__unwrap_iter_impl_isize_ptr_1;
use crate::src::copies::lib::__memory::pointer_traits::__to_address_isize;
use crate::test_::benchmarks::cpp::copies::lib::__iterator::wrap_iter::__wrap_iter_Run_ptr;
use crate::test_::benchmarks::cpp::copies::lib::__memory::pointer_traits::{
    __to_address_BigO, __to_address_Run, __to_address___wrap_iter_Run_ptr_0, __to_address_const_BigO,
};
use crate::test_::common::copies::lib::__memory::pointer_traits::__to_address_const_isize;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::BenchmarkReporter_Run;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::BigO;

// It's a contiguous iterator, so we can use a raw pointer instead
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Run_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_BigO_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_BigO_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_isize_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_Run_ptr_1 {
    pub _empty: u8,
}

impl __unwrap_iter_impl_Run_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut BenchmarkReporter_Run,
        __unwrapped_iter: *mut BenchmarkReporter_Run,
    ) -> *mut BenchmarkReporter_Run {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_Run(__orig_iter)))
    }
}

impl __unwrap_iter_impl_BigO_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut BigO, __unwrapped_iter: *mut BigO) -> *mut BigO {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_BigO(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_BigO_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *const BigO, __unwrapped_iter: *const BigO) -> *const BigO {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_BigO(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_isize_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *const isize, __unwrapped_iter: *const isize) -> *const isize {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_isize(__orig_iter)))
    }
}

impl __unwrap_iter_impl_isize_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut isize, __unwrapped_iter: *mut isize) -> *mut isize {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_isize(__orig_iter)))
    }
}

impl __unwrap_iter_impl___wrap_iter_Run_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_Run_ptr,
        __unwrapped_iter: *mut BenchmarkReporter_Run,
    ) -> __wrap_iter_Run_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address___wrap_iter_Run_ptr_0(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Run_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut BenchmarkReporter_Run) -> *mut BenchmarkReporter_Run { __to_address_Run(__i) }
}

impl __unwrap_iter_impl_BigO_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut BigO) -> *mut BigO { __to_address_BigO(__i) }
}

impl __unwrap_iter_impl_const_BigO_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const BigO) -> *const BigO { __to_address_const_BigO(__i) }
}

impl __unwrap_iter_impl_const_isize_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const isize) -> *const isize { __to_address_const_isize(__i) }
}

impl __unwrap_iter_impl___wrap_iter_Run_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_Run_ptr) -> *mut BenchmarkReporter_Run {
        __to_address___wrap_iter_Run_ptr_0(__i)
    }
}

#[inline]
pub unsafe fn __unwrap_iter_Run_ptr_eb39(__i: *mut BenchmarkReporter_Run) -> *mut BenchmarkReporter_Run {
    __unwrap_iter_impl_Run_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_BigO_ptr_3c99(__i: *mut BigO) -> *mut BigO { __unwrap_iter_impl_BigO_ptr_1::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_const_BigO_ptr_96be(__i: *const BigO) -> *const BigO {
    __unwrap_iter_impl_const_BigO_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_const_isize_ptr_51aa(__i: *const isize) -> *const isize {
    __unwrap_iter_impl_const_isize_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_9284(__i: __wrap_iter_Run_ptr) -> *mut BenchmarkReporter_Run {
    __unwrap_iter_impl___wrap_iter_Run_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __rewrap_iter_Run_ptr_Run_ptr_ea8d(
    __orig_iter: *mut BenchmarkReporter_Run,
    __iter: *mut BenchmarkReporter_Run,
) -> *mut BenchmarkReporter_Run {
    __unwrap_iter_impl_Run_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_BigO_ptr_5c9c(__orig_iter: *mut BigO, __iter: *mut BigO) -> *mut BigO {
    __unwrap_iter_impl_BigO_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_const_BigO_ptr_7fa5(__orig_iter: *const BigO, __iter: *const BigO) -> *const BigO {
    __unwrap_iter_impl_const_BigO_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_const_isize_ptr_2f59(__orig_iter: *const isize, __iter: *const isize) -> *const isize {
    __unwrap_iter_impl_const_isize_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_isize_ptr_2f67(__orig_iter: *mut isize, __iter: *mut isize) -> *mut isize {
    __unwrap_iter_impl_isize_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_8e16(
    __orig_iter: __wrap_iter_Run_ptr,
    __iter: *mut BenchmarkReporter_Run,
) -> __wrap_iter_Run_ptr {
    __unwrap_iter_impl___wrap_iter_Run_ptr_1::__rewrap(__orig_iter, __iter)
}
