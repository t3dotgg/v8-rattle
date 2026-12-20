// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/wrap_iter.h

use crate::lib::__compare::ordering::strong_ordering;
use crate::lib::__iterator::wrap_iter::__wrap_iter_usize_ptr;
use crate::src::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_const_f64_ptr, __wrap_iter_const_i8_ptr_ptr, __wrap_iter_f64_ptr, __wrap_iter_isize_ptr,
};
use crate::src::copies::lib::__vector::vector::vector_isize;
use crate::test_::benchmarks::cpp::copies::lib::__memory::pointer_traits::{__to_address_Run, __to_address_const_Run};
use crate::test_::benchmarks::cpp::copies::lib::__memory::unique_ptr::unique_ptr_Benchmark;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::BenchmarkReporter_Run;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::{BigO, Statistics};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::sysinfo::CPUInfo_CacheInfo;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_api_internal::BenchmarkInstance;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_runner::BenchmarkRunner;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Run_ptr {
    pub __i_: *mut BenchmarkReporter_Run,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_BigO_ptr {
    pub __i_: *mut BigO,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_CacheInfo_ptr {
    pub __i_: *mut CPUInfo_CacheInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_BenchmarkInstance_ptr {
    pub __i_: *mut BenchmarkInstance,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_BenchmarkRunner_ptr {
    pub __i_: *mut BenchmarkRunner,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Statistics_ptr {
    pub __i_: *mut Statistics,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Run_ptr {
    pub __i_: *const BenchmarkReporter_Run,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_CacheInfo_ptr {
    pub __i_: *const CPUInfo_CacheInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_BenchmarkInstance_ptr {
    pub __i_: *const BenchmarkInstance,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Statistics_ptr {
    pub __i_: *const Statistics,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_vector_isize_ptr {
    pub __i_: *const vector_isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_Benchmark_ptr {
    pub __i_: *mut unique_ptr_Benchmark,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_vector_isize_ptr {
    pub __i_: *mut vector_isize,
}

impl __wrap_iter_const_Run_ptr {
    #[inline]
    pub unsafe fn new_Run_ptr_0(__u: __wrap_iter_Run_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_Run_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut BenchmarkReporter_Run { self.__i_ }
}

impl __wrap_iter_const_Run_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const BenchmarkReporter_Run { self.__i_ }
}

impl __wrap_iter_const_vector_isize_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const vector_isize { self.__i_ }
}

impl __wrap_iter_Run_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut BenchmarkReporter_Run { __to_address_Run(self.__i_) }
}

impl __wrap_iter_const_Run_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const BenchmarkReporter_Run { __to_address_const_Run(self.__i_) }
}

impl __wrap_iter_Run_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_Run_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_vector_isize_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_i8_ptr_ptr {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let tmp = *this;
        Self::op_inc(this);
        tmp
    }
}

impl __wrap_iter_const_f64_ptr {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let tmp = *this;
        Self::op_inc(this);
        tmp
    }
}

impl __wrap_iter_f64_ptr {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.sub(1);
        this
    }
}

impl __wrap_iter_isize_ptr {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.sub(1);
        this
    }
}

impl __wrap_iter_usize_ptr {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.sub(1);
        this
    }
}

impl __wrap_iter_Run_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_f64_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_Run_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_f64_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_Run_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut BenchmarkReporter_Run { self.__i_.offset(__n) }
}

impl __wrap_iter_CacheInfo_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut CPUInfo_CacheInfo { self.__i_.offset(__n) }
}

impl __wrap_iter_BenchmarkInstance_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut BenchmarkInstance { self.__i_.offset(__n) }
}

impl __wrap_iter_BenchmarkRunner_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut BenchmarkRunner { self.__i_.offset(__n) }
}

impl __wrap_iter_Statistics_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Statistics { self.__i_.offset(__n) }
}

impl __wrap_iter_unique_ptr_Benchmark_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_Benchmark { self.__i_.offset(__n) }
}

impl __wrap_iter_vector_isize_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut vector_isize { self.__i_.offset(__n) }
}

impl __wrap_iter_Run_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut BenchmarkReporter_Run) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_BigO_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut BigO) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_CacheInfo_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut CPUInfo_CacheInfo) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_BenchmarkInstance_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut BenchmarkInstance) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_BenchmarkRunner_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut BenchmarkRunner) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Statistics_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Statistics) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_Run_ptr {
    #[inline]
    pub unsafe fn new(__x: *const BenchmarkReporter_Run) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_CacheInfo_ptr {
    #[inline]
    pub unsafe fn new(__x: *const CPUInfo_CacheInfo) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_BenchmarkInstance_ptr {
    #[inline]
    pub unsafe fn new(__x: *const BenchmarkInstance) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_Statistics_ptr {
    #[inline]
    pub unsafe fn new(__x: *const Statistics) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_vector_isize_ptr {
    #[inline]
    pub unsafe fn new(__x: *const vector_isize) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_Benchmark_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_Benchmark) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_vector_isize_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut vector_isize) -> Self { Self { __i_: __x } }
}

#[inline]
pub unsafe fn op_eq(p1: __wrap_iter_const_Run_ptr, p2: __wrap_iter_const_Run_ptr) -> bool { p1.__i_ == p2.__i_ }

#[inline]
pub unsafe fn op_eq___wrap_iter_const_vector_isize_ptr_ref(
    p1: __wrap_iter_const_vector_isize_ptr,
    p2: __wrap_iter_const_vector_isize_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_cmp_f64_ptr(__x: __wrap_iter_f64_ptr, __y: __wrap_iter_f64_ptr) -> strong_ordering {
    if __x.__i_ < __y.__i_ {
        strong_ordering::less
    } else if __x.__i_ > __y.__i_ {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_cmp_isize_ptr(__x: __wrap_iter_isize_ptr, __y: __wrap_iter_isize_ptr) -> strong_ordering {
    if __x.__i_ < __y.__i_ {
        strong_ordering::less
    } else if __x.__i_ > __y.__i_ {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_cmp_usize_ptr(__x: __wrap_iter_usize_ptr, __y: __wrap_iter_usize_ptr) -> strong_ordering {
    if __x.__i_ < __y.__i_ {
        strong_ordering::less
    } else if __x.__i_ > __y.__i_ {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_sub_Run_ptr___wrap_iter_const_Run_ptr_ref(
    __x: __wrap_iter_const_Run_ptr,
    __y: __wrap_iter_Run_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_Run_ptr(__x: __wrap_iter_Run_ptr, __y: __wrap_iter_Run_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}
