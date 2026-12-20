// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__split_buffer

use crate::lib::__type_traits::integral_constant::false_type;
use crate::lib::__utility::swap::swap_usize;
use crate::src::copies::lib::__memory::allocator_traits::allocator_traits_allocator_f64;
use crate::src::copies::lib::__memory::pointer_traits::__to_address_f64;
use crate::src::copies::lib::__split_buffer::{__split_buffer_f64_6d1d, __split_buffer_size_layout_67a5};
use crate::src::copies::lib::__vector::vector::vector_isize;
use crate::test_::benchmarks::cpp::copies::lib::__iterator::wrap_iter::__wrap_iter_Run_ptr;
use crate::test_::benchmarks::cpp::copies::lib::__memory::allocate_at_least::{
    __allocate_at_least_215b, __allocate_at_least_6906, __allocate_at_least_7a85,
    __allocate_at_least_allocator_Run_2c1a, __allocate_at_least_bb55, __allocate_at_least_bb95,
    __allocate_at_least_cbb3,
};
use crate::test_::benchmarks::cpp::copies::lib::__memory::allocator::{
    allocator_BenchmarkInstance, allocator_BenchmarkRunner, allocator_CacheInfo, allocator_Run, allocator_Statistics,
    allocator_unique_ptr_Benchmark, allocator_vector_isize,
};
use crate::test_::benchmarks::cpp::copies::lib::__memory::allocator_traits::{
    allocator_traits_allocator_BenchmarkInstance, allocator_traits_allocator_BenchmarkRunner,
    allocator_traits_allocator_CacheInfo, allocator_traits_allocator_Run, allocator_traits_allocator_Statistics,
    allocator_traits_allocator_unique_ptr_Benchmark, allocator_traits_allocator_vector_isize,
};
use crate::test_::benchmarks::cpp::copies::lib::__memory::pointer_traits::{
    __to_address_BenchmarkInstance, __to_address_BenchmarkRunner, __to_address_CacheInfo, __to_address_Run,
    __to_address_Statistics, __to_address_unique_ptr_Benchmark, __to_address_vector_isize,
};
use crate::test_::benchmarks::cpp::copies::lib::__memory::uninitialized_algorithms::{
    __uninitialized_allocator_relocate_2808, __uninitialized_allocator_relocate_3bd2,
    __uninitialized_allocator_relocate_4d6a, __uninitialized_allocator_relocate_5c1d,
    __uninitialized_allocator_relocate_6d59, __uninitialized_allocator_relocate_a0e2,
    __uninitialized_allocator_relocate_allocator_Run_Run_ptr,
};
use crate::test_::benchmarks::cpp::copies::lib::__memory::unique_ptr::unique_ptr_Benchmark;
use crate::test_::benchmarks::cpp::copies::lib::__utility::swap::{
    swap_BenchmarkInstance_ptr, swap_BenchmarkRunner_ptr, swap_CacheInfo_ptr, swap_Run_ptr, swap_Statistics_ptr,
    swap_unique_ptr_Benchmark_ptr, swap_vector_isize_ptr,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::BenchmarkReporter_Run;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::Statistics;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::sysinfo::CPUInfo_CacheInfo;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_api_internal::BenchmarkInstance;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_runner::BenchmarkRunner;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_e946 {
    pub __front_cap_: *mut BenchmarkReporter_Run,
    pub __begin_: *mut BenchmarkReporter_Run,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_3c49 {
    pub __front_cap_: *mut CPUInfo_CacheInfo,
    pub __begin_: *mut CPUInfo_CacheInfo,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_ba6f {
    pub __front_cap_: *mut BenchmarkInstance,
    pub __begin_: *mut BenchmarkInstance,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_76f2 {
    pub __front_cap_: *mut BenchmarkRunner,
    pub __begin_: *mut BenchmarkRunner,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_47fd {
    pub __front_cap_: *mut Statistics,
    pub __begin_: *mut Statistics,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_8809 {
    pub __front_cap_: *mut unique_ptr_Benchmark,
    pub __begin_: *mut unique_ptr_Benchmark,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_a31b {
    pub __front_cap_: *mut vector_isize,
    pub __begin_: *mut vector_isize,
    pub __size_: usize,
    pub __cap_: usize,
}

impl __split_buffer_size_layout_e946 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_Run) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<BenchmarkReporter_Run>(),
            __begin_: std::ptr::null_mut::<BenchmarkReporter_Run>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_3c49 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_CacheInfo) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<CPUInfo_CacheInfo>(),
            __begin_: std::ptr::null_mut::<CPUInfo_CacheInfo>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_ba6f {
    #[inline]
    pub unsafe fn new(__alloc: allocator_BenchmarkInstance) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<BenchmarkInstance>(),
            __begin_: std::ptr::null_mut::<BenchmarkInstance>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_76f2 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_BenchmarkRunner) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<BenchmarkRunner>(),
            __begin_: std::ptr::null_mut::<BenchmarkRunner>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_47fd {
    #[inline]
    pub unsafe fn new(__alloc: allocator_Statistics) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<Statistics>(),
            __begin_: std::ptr::null_mut::<Statistics>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_8809 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_unique_ptr_Benchmark) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<unique_ptr_Benchmark>(),
            __begin_: std::ptr::null_mut::<unique_ptr_Benchmark>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_a31b {
    #[inline]
    pub unsafe fn new(__alloc: allocator_vector_isize) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<vector_isize>(),
            __begin_: std::ptr::null_mut::<vector_isize>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_e946 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut BenchmarkReporter_Run { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_3c49 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut CPUInfo_CacheInfo { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_ba6f {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut BenchmarkInstance { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_76f2 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut BenchmarkRunner { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_47fd {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut Statistics { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_8809 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut unique_ptr_Benchmark { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_a31b {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut vector_isize { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_e946 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut BenchmarkReporter_Run { (*this).__begin_ }
}

impl __split_buffer_size_layout_3c49 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut CPUInfo_CacheInfo { (*this).__begin_ }
}

impl __split_buffer_size_layout_ba6f {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut BenchmarkInstance { (*this).__begin_ }
}

impl __split_buffer_size_layout_76f2 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut BenchmarkRunner { (*this).__begin_ }
}

impl __split_buffer_size_layout_47fd {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut Statistics { (*this).__begin_ }
}

impl __split_buffer_size_layout_8809 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut unique_ptr_Benchmark { (*this).__begin_ }
}

impl __split_buffer_size_layout_a31b {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut vector_isize { (*this).__begin_ }
}

impl __split_buffer_size_layout_e946 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut BenchmarkReporter_Run { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_3c49 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut CPUInfo_CacheInfo { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_ba6f {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut BenchmarkInstance { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_76f2 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut BenchmarkRunner { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_47fd {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut Statistics { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_8809 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut unique_ptr_Benchmark { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_a31b {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut vector_isize { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_e946 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_3c49 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_ba6f {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_76f2 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_47fd {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_8809 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_a31b {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_e946 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_Run { this as *mut allocator_Run }
}

impl __split_buffer_size_layout_3c49 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_CacheInfo { this as *mut allocator_CacheInfo }
}

impl __split_buffer_size_layout_ba6f {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_BenchmarkInstance {
        this as *mut allocator_BenchmarkInstance
    }
}

impl __split_buffer_size_layout_76f2 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_BenchmarkRunner {
        this as *mut allocator_BenchmarkRunner
    }
}

impl __split_buffer_size_layout_47fd {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_Statistics { this as *mut allocator_Statistics }
}

impl __split_buffer_size_layout_8809 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_unique_ptr_Benchmark {
        this as *mut allocator_unique_ptr_Benchmark
    }
}

impl __split_buffer_size_layout_a31b {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_vector_isize {
        this as *mut allocator_vector_isize
    }
}

impl __split_buffer_size_layout_e946 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut BenchmarkReporter_Run) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_3c49 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut CPUInfo_CacheInfo) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_ba6f {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut BenchmarkInstance) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_76f2 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut BenchmarkRunner) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_47fd {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut Statistics) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_8809 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut unique_ptr_Benchmark) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_a31b {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut vector_isize) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_e946 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut BenchmarkReporter_Run,
        __new_end: *mut BenchmarkReporter_Run,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_3c49 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut CPUInfo_CacheInfo,
        __new_end: *mut CPUInfo_CacheInfo,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_ba6f {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut BenchmarkInstance,
        __new_end: *mut BenchmarkInstance,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_76f2 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut BenchmarkRunner,
        __new_end: *mut BenchmarkRunner,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_47fd {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut Statistics, __new_end: *mut Statistics) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_8809 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut unique_ptr_Benchmark,
        __new_end: *mut unique_ptr_Benchmark,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_a31b {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut vector_isize, __new_end: *mut vector_isize) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_e946 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut BenchmarkReporter_Run) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_3c49 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut CPUInfo_CacheInfo) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_ba6f {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut BenchmarkInstance) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_76f2 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut BenchmarkRunner) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_47fd {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut Statistics) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_8809 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut unique_ptr_Benchmark) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_a31b {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut vector_isize) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_e946 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_3c49 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_ba6f {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_76f2 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_47fd {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_8809 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_a31b {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_e946 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut BenchmarkReporter_Run,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_Run_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_3c49 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut CPUInfo_CacheInfo,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_CacheInfo_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_ba6f {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut BenchmarkInstance,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_BenchmarkInstance_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_76f2 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut BenchmarkRunner,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_BenchmarkRunner_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_47fd {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut Statistics,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_Statistics_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_8809 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut unique_ptr_Benchmark,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_unique_ptr_Benchmark_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_a31b {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut vector_isize,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_vector_isize_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_e946 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut BenchmarkReporter_Run,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut BenchmarkReporter_Run = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut BenchmarkReporter_Run = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_Run_Run_ptr(
            this as *mut allocator_Run,
            __to_address_Run(*__first),
            __to_address_Run(last),
            __to_address_Run(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_3c49 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut CPUInfo_CacheInfo,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut CPUInfo_CacheInfo = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut CPUInfo_CacheInfo = (*__first).add(*__n);
        __uninitialized_allocator_relocate_3bd2(
            this as *mut allocator_CacheInfo,
            __to_address_CacheInfo(*__first),
            __to_address_CacheInfo(last),
            __to_address_CacheInfo(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_ba6f {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut BenchmarkInstance,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut BenchmarkInstance = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut BenchmarkInstance = (*__first).add(*__n);
        __uninitialized_allocator_relocate_5c1d(
            this as *mut allocator_BenchmarkInstance,
            __to_address_BenchmarkInstance(*__first),
            __to_address_BenchmarkInstance(last),
            __to_address_BenchmarkInstance(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_76f2 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut BenchmarkRunner,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut BenchmarkRunner = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut BenchmarkRunner = (*__first).add(*__n);
        __uninitialized_allocator_relocate_a0e2(
            this as *mut allocator_BenchmarkRunner,
            __to_address_BenchmarkRunner(*__first),
            __to_address_BenchmarkRunner(last),
            __to_address_BenchmarkRunner(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_47fd {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __first: *mut *mut Statistics, __n: *mut usize, __capacity: *mut usize) {
        let new_begin: *mut Statistics = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut Statistics = (*__first).add(*__n);
        __uninitialized_allocator_relocate_4d6a(
            this as *mut allocator_Statistics,
            __to_address_Statistics(*__first),
            __to_address_Statistics(last),
            __to_address_Statistics(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_8809 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut unique_ptr_Benchmark,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut unique_ptr_Benchmark = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut unique_ptr_Benchmark = (*__first).add(*__n);
        __uninitialized_allocator_relocate_6d59(
            this as *mut allocator_unique_ptr_Benchmark,
            __to_address_unique_ptr_Benchmark(*__first),
            __to_address_unique_ptr_Benchmark(last),
            __to_address_unique_ptr_Benchmark(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_a31b {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut vector_isize,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut vector_isize = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut vector_isize = (*__first).add(*__n);
        __uninitialized_allocator_relocate_2808(
            this as *mut allocator_vector_isize,
            __to_address_vector_isize(*__first),
            __to_address_vector_isize(last),
            __to_address_vector_isize(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_e946 {
    #[inline]
    pub unsafe fn __relocate_with_pivot(
        this: *mut Self,
        __pivot: *mut BenchmarkReporter_Run,
        __first: *mut *mut BenchmarkReporter_Run,
        __n: *mut usize,
        __capacity: *mut usize,
    ) -> *mut BenchmarkReporter_Run {
        let result = (*this).__begin_;
        let last: *mut BenchmarkReporter_Run = (*__first).add(*__n);
        // We relocate elements in reverse order to ensure that a throwing relocation operation leaves the
        // buffer in a valid state.
        __uninitialized_allocator_relocate_allocator_Run_Run_ptr(
            this as *mut allocator_Run,
            __to_address_Run(__pivot),
            __to_address_Run(last),
            __to_address_Run(Self::end(this)),
        );
        let relocated_so_far: isize = rt::ptr_diff(last, __pivot);
        (*this).__size_ = (*this).__size_.wrapping_add(relocated_so_far as usize);
        *__n = (*__n).wrapping_sub(relocated_so_far as usize);
        let new_begin: *mut BenchmarkReporter_Run = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        __uninitialized_allocator_relocate_allocator_Run_Run_ptr(
            this as *mut allocator_Run,
            __to_address_Run(*__first),
            __to_address_Run(__pivot),
            __to_address_Run(new_begin),
        );
        (*this).__begin_ = new_begin;
        (*this).__size_ = (*this).__size_.wrapping_add(*__n);
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
        result
    }
}

// `__split_buffer` is a contiguous array data structure. It may hold spare capacity at both ends of
// the sequence. This allows for a `__split_buffer` to grow from both the front and the back without
// relocating its contents until it runs out of room. This characteristic sets it apart from
// `std::vector`, which only holds spare capacity at its end. As such, `__split_buffer` is useful
// for implementing both `std::vector` and `std::deque`.
//
// The sequence is stored as a contiguous chunk of memory delimited by the following "pointers" (`o` denotes
// uninitialized memory and `x` denotes a valid object):
//
//     |oooooooooooooooooooxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxoooooooooooooooooooooooo|
//      ^                  ^                                    ^                       ^
//  __front_cap_        __begin_                              __end_               __back_cap_
//
// The range [__front_cap_, __begin_) contains uninitialized memory. It is referred to as the "front spare capacity".
// The range [__begin_, __end_) contains valid objects. It is referred to as the "valid range".
// The range [__end_, __back_cap_) contains uninitialized memory. It is referred to as the "back spare capacity".
//
// The layout of `__split_buffer` is determined by the `_Layout` template template parameter. This
// `_Layout` allows the above pointers to be stored as different representations, such as integer
// offsets. A layout class template must provide the following interface:
//
//    template<class _Tp, class _Allocator, class _Layout>
//    class __layout {
//    protected:
//      using value_type                     = _Tp;
//      using allocator_type                 = _Allocator;
//      using __alloc_traits                 = allocator_traits<allocator_type>;
//      using reference                      = value_type&;
//      using const_reference                = const value_type&;
//      using size_type                      = typename __alloc_traits::size_type;
//      using difference_type                = typename __alloc_traits::difference_type;
//      using pointer                        = typename __alloc_traits::pointer;
//      using const_pointer                  = typename __alloc_traits::const_pointer;
//      using iterator                       = pointer;
//      using const_iterator                 = const_pointer;
//      using __sentinel_type                = /* type that represents the layout's sentinel */;
//
//    public:
//      __layout() = default;
//      explicit __layout(const allocator_type&);
//
//      pointer __front_cap();
//      const_pointer __front_cap() const;
//
//      pointer begin();
//      const_pointer begin() const;
//
//      pointer end();
//      pointer end() const;
//
//      size_type size() const;
//      bool empty() const;
//      size_type capacity() const;
//
//      allocator_type& __get_allocator();
//      allocator_type const& __get_allocator() const;
//
//      __sentinel_type __raw_sentinel() const;
//      __sentinel_type __raw_capacity() const;
//
//      void __set_data(pointer);
//      void __set_valid_range(pointer __begin, pointer __end);
//      void __set_valid_range(pointer __begin, size_type __size);
//      void __set_sentinel(pointer __end);
//      void __set_sentinel(size_type __size);
//
//      void __set_capacity(size_type __capacity);
//      void __set_capacity(pointer __capacity);
//
//      size_type __front_spare() const;
//      size_type __back_spare() const;
//
//      reference back();
//      const_reference back() const;
//
//      template<class _OtherLayout>
//      void __swap_without_allocator(_OtherLayout&);
//      void swap(__layout&);
//
//      void __reset();
//      void __copy_without_alloc(__layout const&);
//    };
//
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Run_1acd {
    pub base: __split_buffer_size_layout_e946,
}

impl rt::Destroy for __split_buffer_Run_1acd {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Run_1acd) { __split_buffer_Run_1acd::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_CacheInfo_6125 {
    pub base: __split_buffer_size_layout_3c49,
}

impl rt::Destroy for __split_buffer_CacheInfo_6125 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_CacheInfo_6125) { __split_buffer_CacheInfo_6125::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_4c01 {
    pub base: __split_buffer_size_layout_ba6f,
}

impl rt::Destroy for __split_buffer_4c01 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_4c01) { __split_buffer_4c01::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_BenchmarkRunner_10a1 {
    pub base: __split_buffer_size_layout_76f2,
}

impl rt::Destroy for __split_buffer_BenchmarkRunner_10a1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_BenchmarkRunner_10a1) {
        __split_buffer_BenchmarkRunner_10a1::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Statistics_6bb6 {
    pub base: __split_buffer_size_layout_47fd,
}

impl rt::Destroy for __split_buffer_Statistics_6bb6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Statistics_6bb6) { __split_buffer_Statistics_6bb6::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_e035 {
    pub base: __split_buffer_size_layout_8809,
}

impl rt::Destroy for __split_buffer_e035 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_e035) { __split_buffer_e035::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_vector_isize_8556 {
    pub base: __split_buffer_size_layout_a31b,
}

impl rt::Destroy for __split_buffer_vector_isize_8556 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_vector_isize_8556) { __split_buffer_vector_isize_8556::dtor(this) }
}

impl __split_buffer_Run_1acd {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_e946::begin(this as *mut __split_buffer_size_layout_e946),
        );
    }
}

impl __split_buffer_CacheInfo_6125 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_3c49::begin(this as *mut __split_buffer_size_layout_3c49),
        );
    }
}

impl __split_buffer_4c01 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_ba6f::begin(this as *mut __split_buffer_size_layout_ba6f),
        );
    }
}

impl __split_buffer_BenchmarkRunner_10a1 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_76f2::begin(this as *mut __split_buffer_size_layout_76f2),
        );
    }
}

impl __split_buffer_Statistics_6bb6 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_47fd::begin(this as *mut __split_buffer_size_layout_47fd),
        );
    }
}

impl __split_buffer_e035 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_8809::begin(this as *mut __split_buffer_size_layout_8809),
        );
    }
}

impl __split_buffer_vector_isize_8556 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_a31b::begin(this as *mut __split_buffer_size_layout_a31b),
        );
    }
}

impl __split_buffer_Run_1acd {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut BenchmarkReporter_Run) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_CacheInfo_6125 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut CPUInfo_CacheInfo) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_4c01 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut BenchmarkInstance) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_BenchmarkRunner_10a1 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut BenchmarkRunner) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_Statistics_6bb6 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut Statistics) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_e035 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut unique_ptr_Benchmark) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_vector_isize_8556 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut vector_isize) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Run_1acd__ConstructTransaction {
    pub __pos_: *mut BenchmarkReporter_Run,
    pub __end_: *mut BenchmarkReporter_Run,
    pub __parent_: *mut __split_buffer_Run_1acd,
}

impl rt::Destroy for __split_buffer_Run_1acd__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Run_1acd__ConstructTransaction) {
        __split_buffer_Run_1acd__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_f64_6d1d__ConstructTransaction {
    pub __pos_: *mut f64,
    pub __end_: *mut f64,
    pub __parent_: *mut __split_buffer_f64_6d1d,
}

impl rt::Destroy for __split_buffer_f64_6d1d__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_f64_6d1d__ConstructTransaction) {
        __split_buffer_f64_6d1d__ConstructTransaction::dtor(this)
    }
}

impl __split_buffer_Run_1acd__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__parent: *mut __split_buffer_Run_1acd, __p: *mut BenchmarkReporter_Run, __n: usize) -> Self {
        Self { __pos_: __p, __end_: __p.add(__n), __parent_: __parent }
    }
}

impl __split_buffer_f64_6d1d__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__parent: *mut __split_buffer_f64_6d1d, __p: *mut f64, __n: usize) -> Self {
        Self { __pos_: __p, __end_: __p.add(__n), __parent_: __parent }
    }
}

impl __split_buffer_Run_1acd__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __split_buffer_size_layout_e946::__set_sentinel(
            (*this).__parent_ as *mut __split_buffer_size_layout_e946,
            (*this).__pos_,
        );
    }
}

impl __split_buffer_f64_6d1d__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __split_buffer_size_layout_67a5::__set_sentinel(
            (*this).__parent_ as *mut __split_buffer_size_layout_67a5,
            (*this).__pos_,
        );
    }
}

impl __split_buffer_f64_6d1d {
    //  Default constructs __n objects starting at `end()`
    //  throws if construction throws
    //  Precondition:  __n > 0
    //  Precondition:  size() + __n <= capacity()
    //  Postcondition:  size() == size() + __n
    #[inline]
    pub unsafe fn __construct_at_end(this: *mut Self, __n: usize) {
        let mut tx = __split_buffer_f64_6d1d__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_67a5::end(this as *mut __split_buffer_size_layout_67a5),
            __n,
        );
        let ___tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits_allocator_f64::construct_f64_0(
                *__split_buffer_size_layout_67a5::__get_allocator(this as *mut __split_buffer_size_layout_67a5),
                __to_address_f64(tx.__pos_),
            );
            tx.__pos_ = tx.__pos_.add(1);
        }
    }
}

impl __split_buffer_Run_1acd {
    #[inline]
    pub unsafe fn __construct_at_end_with_size___wrap_iter_Run_ptr(
        this: *mut Self,
        mut __first: __wrap_iter_Run_ptr,
        __n: usize,
    ) {
        let mut tx = __split_buffer_Run_1acd__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_e946::end(this as *mut __split_buffer_size_layout_e946),
            __n,
        );
        let ___tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits_allocator_Run::__Cr_construct_Run_Run_ref_0_allocator_Run_ref_Run_ptr_Run_ref_361_66bf0(
                *__split_buffer_size_layout_e946::__get_allocator(this as *mut __split_buffer_size_layout_e946),
                __to_address_Run(tx.__pos_),
                __first.op_deref(),
            );
            tx.__pos_ = tx.__pos_.add(1);
            __wrap_iter_Run_ptr::op_inc(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut BenchmarkReporter_Run,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_e946::end(this as *mut __split_buffer_size_layout_e946);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_Run::destroy_Run_0(
                *__split_buffer_size_layout_e946::__get_allocator(this as *mut __split_buffer_size_layout_e946),
                __to_address_Run(end),
            );
        }
        __split_buffer_size_layout_e946::__set_sentinel(this as *mut __split_buffer_size_layout_e946, end);
    }
}

impl __split_buffer_CacheInfo_6125 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut CPUInfo_CacheInfo, p2: false_type) {
        let mut end = __split_buffer_size_layout_3c49::end(this as *mut __split_buffer_size_layout_3c49);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_CacheInfo::destroy_CacheInfo_0(
                *__split_buffer_size_layout_3c49::__get_allocator(this as *mut __split_buffer_size_layout_3c49),
                __to_address_CacheInfo(end),
            );
        }
        __split_buffer_size_layout_3c49::__set_sentinel(this as *mut __split_buffer_size_layout_3c49, end);
    }
}

impl __split_buffer_4c01 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut BenchmarkInstance, p2: false_type) {
        let mut end = __split_buffer_size_layout_ba6f::end(this as *mut __split_buffer_size_layout_ba6f);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_BenchmarkInstance::destroy_BenchmarkInstance_0(
                *__split_buffer_size_layout_ba6f::__get_allocator(this as *mut __split_buffer_size_layout_ba6f),
                __to_address_BenchmarkInstance(end),
            );
        }
        __split_buffer_size_layout_ba6f::__set_sentinel(this as *mut __split_buffer_size_layout_ba6f, end);
    }
}

impl __split_buffer_BenchmarkRunner_10a1 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut BenchmarkRunner, p2: false_type) {
        let mut end = __split_buffer_size_layout_76f2::end(this as *mut __split_buffer_size_layout_76f2);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_BenchmarkRunner::destroy_BenchmarkRunner_0(
                *__split_buffer_size_layout_76f2::__get_allocator(this as *mut __split_buffer_size_layout_76f2),
                __to_address_BenchmarkRunner(end),
            );
        }
        __split_buffer_size_layout_76f2::__set_sentinel(this as *mut __split_buffer_size_layout_76f2, end);
    }
}

impl __split_buffer_Statistics_6bb6 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut Statistics, p2: false_type) {
        let mut end = __split_buffer_size_layout_47fd::end(this as *mut __split_buffer_size_layout_47fd);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_Statistics::destroy_Statistics_0(
                *__split_buffer_size_layout_47fd::__get_allocator(this as *mut __split_buffer_size_layout_47fd),
                __to_address_Statistics(end),
            );
        }
        __split_buffer_size_layout_47fd::__set_sentinel(this as *mut __split_buffer_size_layout_47fd, end);
    }
}

impl __split_buffer_e035 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut unique_ptr_Benchmark, p2: false_type) {
        let mut end = __split_buffer_size_layout_8809::end(this as *mut __split_buffer_size_layout_8809);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_unique_ptr_Benchmark::destroy_unique_ptr_Benchmark_0(
                *__split_buffer_size_layout_8809::__get_allocator(this as *mut __split_buffer_size_layout_8809),
                __to_address_unique_ptr_Benchmark(end),
            );
        }
        __split_buffer_size_layout_8809::__set_sentinel(this as *mut __split_buffer_size_layout_8809, end);
    }
}

impl __split_buffer_vector_isize_8556 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut vector_isize, p2: false_type) {
        let mut end = __split_buffer_size_layout_a31b::end(this as *mut __split_buffer_size_layout_a31b);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_vector_isize::destroy_vector_isize_0(
                *__split_buffer_size_layout_a31b::__get_allocator(this as *mut __split_buffer_size_layout_a31b),
                __to_address_vector_isize(end),
            );
        }
        __split_buffer_size_layout_a31b::__set_sentinel(this as *mut __split_buffer_size_layout_a31b, end);
    }
}

impl __split_buffer_Run_1acd {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_Run) {
        *(this as *mut __split_buffer_size_layout_e946) = __split_buffer_size_layout_e946::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_allocator_Run_2c1a(
                __split_buffer_size_layout_e946::__get_allocator(this as *mut __split_buffer_size_layout_e946),
                __cap,
            );
            __split_buffer_size_layout_e946::__set_data(this as *mut __split_buffer_size_layout_e946, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut BenchmarkReporter_Run =
            __split_buffer_size_layout_e946::__front_cap(this as *mut __split_buffer_size_layout_e946).add(__start);
        __split_buffer_size_layout_e946::__set_valid_range(this as *mut __split_buffer_size_layout_e946, begin, begin);
        __split_buffer_size_layout_e946::__set_capacity(this as *mut __split_buffer_size_layout_e946, __cap);
    }
}

impl __split_buffer_CacheInfo_6125 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_CacheInfo) {
        *(this as *mut __split_buffer_size_layout_3c49) = __split_buffer_size_layout_3c49::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_bb95(
                __split_buffer_size_layout_3c49::__get_allocator(this as *mut __split_buffer_size_layout_3c49),
                __cap,
            );
            __split_buffer_size_layout_3c49::__set_data(this as *mut __split_buffer_size_layout_3c49, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut CPUInfo_CacheInfo =
            __split_buffer_size_layout_3c49::__front_cap(this as *mut __split_buffer_size_layout_3c49).add(__start);
        __split_buffer_size_layout_3c49::__set_valid_range(this as *mut __split_buffer_size_layout_3c49, begin, begin);
        __split_buffer_size_layout_3c49::__set_capacity(this as *mut __split_buffer_size_layout_3c49, __cap);
    }
}

impl __split_buffer_4c01 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_BenchmarkInstance) {
        *(this as *mut __split_buffer_size_layout_ba6f) = __split_buffer_size_layout_ba6f::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_6906(
                __split_buffer_size_layout_ba6f::__get_allocator(this as *mut __split_buffer_size_layout_ba6f),
                __cap,
            );
            __split_buffer_size_layout_ba6f::__set_data(this as *mut __split_buffer_size_layout_ba6f, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut BenchmarkInstance =
            __split_buffer_size_layout_ba6f::__front_cap(this as *mut __split_buffer_size_layout_ba6f).add(__start);
        __split_buffer_size_layout_ba6f::__set_valid_range(this as *mut __split_buffer_size_layout_ba6f, begin, begin);
        __split_buffer_size_layout_ba6f::__set_capacity(this as *mut __split_buffer_size_layout_ba6f, __cap);
    }
}

impl __split_buffer_BenchmarkRunner_10a1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_BenchmarkRunner) {
        *(this as *mut __split_buffer_size_layout_76f2) = __split_buffer_size_layout_76f2::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_cbb3(
                __split_buffer_size_layout_76f2::__get_allocator(this as *mut __split_buffer_size_layout_76f2),
                __cap,
            );
            __split_buffer_size_layout_76f2::__set_data(this as *mut __split_buffer_size_layout_76f2, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut BenchmarkRunner =
            __split_buffer_size_layout_76f2::__front_cap(this as *mut __split_buffer_size_layout_76f2).add(__start);
        __split_buffer_size_layout_76f2::__set_valid_range(this as *mut __split_buffer_size_layout_76f2, begin, begin);
        __split_buffer_size_layout_76f2::__set_capacity(this as *mut __split_buffer_size_layout_76f2, __cap);
    }
}

impl __split_buffer_Statistics_6bb6 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_Statistics) {
        *(this as *mut __split_buffer_size_layout_47fd) = __split_buffer_size_layout_47fd::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_7a85(
                __split_buffer_size_layout_47fd::__get_allocator(this as *mut __split_buffer_size_layout_47fd),
                __cap,
            );
            __split_buffer_size_layout_47fd::__set_data(this as *mut __split_buffer_size_layout_47fd, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut Statistics =
            __split_buffer_size_layout_47fd::__front_cap(this as *mut __split_buffer_size_layout_47fd).add(__start);
        __split_buffer_size_layout_47fd::__set_valid_range(this as *mut __split_buffer_size_layout_47fd, begin, begin);
        __split_buffer_size_layout_47fd::__set_capacity(this as *mut __split_buffer_size_layout_47fd, __cap);
    }
}

impl __split_buffer_e035 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_unique_ptr_Benchmark) {
        *(this as *mut __split_buffer_size_layout_8809) = __split_buffer_size_layout_8809::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_215b(
                __split_buffer_size_layout_8809::__get_allocator(this as *mut __split_buffer_size_layout_8809),
                __cap,
            );
            __split_buffer_size_layout_8809::__set_data(this as *mut __split_buffer_size_layout_8809, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut unique_ptr_Benchmark =
            __split_buffer_size_layout_8809::__front_cap(this as *mut __split_buffer_size_layout_8809).add(__start);
        __split_buffer_size_layout_8809::__set_valid_range(this as *mut __split_buffer_size_layout_8809, begin, begin);
        __split_buffer_size_layout_8809::__set_capacity(this as *mut __split_buffer_size_layout_8809, __cap);
    }
}

impl __split_buffer_vector_isize_8556 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_vector_isize) {
        *(this as *mut __split_buffer_size_layout_a31b) = __split_buffer_size_layout_a31b::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_bb55(
                __split_buffer_size_layout_a31b::__get_allocator(this as *mut __split_buffer_size_layout_a31b),
                __cap,
            );
            __split_buffer_size_layout_a31b::__set_data(this as *mut __split_buffer_size_layout_a31b, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut vector_isize =
            __split_buffer_size_layout_a31b::__front_cap(this as *mut __split_buffer_size_layout_a31b).add(__start);
        __split_buffer_size_layout_a31b::__set_valid_range(this as *mut __split_buffer_size_layout_a31b, begin, begin);
        __split_buffer_size_layout_a31b::__set_capacity(this as *mut __split_buffer_size_layout_a31b, __cap);
    }
}

impl __split_buffer_Run_1acd {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_e946::__front_cap(this as *mut __split_buffer_size_layout_e946).is_null() {
            allocator_traits_allocator_Run::deallocate(
                __split_buffer_size_layout_e946::__get_allocator(this as *mut __split_buffer_size_layout_e946),
                __split_buffer_size_layout_e946::__front_cap(this as *mut __split_buffer_size_layout_e946),
                __split_buffer_size_layout_e946::capacity(this as *const __split_buffer_size_layout_e946),
            );
        }
    }
}

impl __split_buffer_CacheInfo_6125 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_3c49::__front_cap(this as *mut __split_buffer_size_layout_3c49).is_null() {
            allocator_traits_allocator_CacheInfo::deallocate(
                __split_buffer_size_layout_3c49::__get_allocator(this as *mut __split_buffer_size_layout_3c49),
                __split_buffer_size_layout_3c49::__front_cap(this as *mut __split_buffer_size_layout_3c49),
                __split_buffer_size_layout_3c49::capacity(this as *const __split_buffer_size_layout_3c49),
            );
        }
    }
}

impl __split_buffer_4c01 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_ba6f::__front_cap(this as *mut __split_buffer_size_layout_ba6f).is_null() {
            allocator_traits_allocator_BenchmarkInstance::deallocate(
                __split_buffer_size_layout_ba6f::__get_allocator(this as *mut __split_buffer_size_layout_ba6f),
                __split_buffer_size_layout_ba6f::__front_cap(this as *mut __split_buffer_size_layout_ba6f),
                __split_buffer_size_layout_ba6f::capacity(this as *const __split_buffer_size_layout_ba6f),
            );
        }
    }
}

impl __split_buffer_BenchmarkRunner_10a1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_76f2::__front_cap(this as *mut __split_buffer_size_layout_76f2).is_null() {
            allocator_traits_allocator_BenchmarkRunner::deallocate(
                __split_buffer_size_layout_76f2::__get_allocator(this as *mut __split_buffer_size_layout_76f2),
                __split_buffer_size_layout_76f2::__front_cap(this as *mut __split_buffer_size_layout_76f2),
                __split_buffer_size_layout_76f2::capacity(this as *const __split_buffer_size_layout_76f2),
            );
        }
    }
}

impl __split_buffer_Statistics_6bb6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_47fd::__front_cap(this as *mut __split_buffer_size_layout_47fd).is_null() {
            allocator_traits_allocator_Statistics::deallocate(
                __split_buffer_size_layout_47fd::__get_allocator(this as *mut __split_buffer_size_layout_47fd),
                __split_buffer_size_layout_47fd::__front_cap(this as *mut __split_buffer_size_layout_47fd),
                __split_buffer_size_layout_47fd::capacity(this as *const __split_buffer_size_layout_47fd),
            );
        }
    }
}

impl __split_buffer_e035 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_8809::__front_cap(this as *mut __split_buffer_size_layout_8809).is_null() {
            allocator_traits_allocator_unique_ptr_Benchmark::deallocate(
                __split_buffer_size_layout_8809::__get_allocator(this as *mut __split_buffer_size_layout_8809),
                __split_buffer_size_layout_8809::__front_cap(this as *mut __split_buffer_size_layout_8809),
                __split_buffer_size_layout_8809::capacity(this as *const __split_buffer_size_layout_8809),
            );
        }
    }
}

impl __split_buffer_vector_isize_8556 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_a31b::__front_cap(this as *mut __split_buffer_size_layout_a31b).is_null() {
            allocator_traits_allocator_vector_isize::deallocate(
                __split_buffer_size_layout_a31b::__get_allocator(this as *mut __split_buffer_size_layout_a31b),
                __split_buffer_size_layout_a31b::__front_cap(this as *mut __split_buffer_size_layout_a31b),
                __split_buffer_size_layout_a31b::capacity(this as *const __split_buffer_size_layout_a31b),
            );
        }
    }
}
