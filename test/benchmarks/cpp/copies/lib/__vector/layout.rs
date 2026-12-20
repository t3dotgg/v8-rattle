//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/layout.h

use crate::lib::__thread::thread::thread;
use crate::lib::__utility::exchange::__exchange_usize_i32;
use crate::src::copies::lib::__memory::allocator::allocator_isize;
use crate::src::copies::lib::__memory::pointer_traits::__to_address_f64;
use crate::src::copies::lib::__utility::pair::pair_isize_isize;
use crate::src::copies::lib::__vector::layout::{
    __vector_layout_f64_allocator_f64, __vector_layout_isize_allocator_isize, __vector_layout_thread_allocator_thread,
};
use crate::src::copies::lib::__vector::vector::vector_isize;
use crate::test_::benchmarks::cpp::copies::lib::__memory::allocator::{
    allocator_BenchmarkInstance, allocator_BenchmarkRunner, allocator_BigO, allocator_CacheInfo, allocator_Run,
    allocator_Statistics, allocator_unique_ptr_Benchmark, allocator_vector_isize,
};
use crate::test_::benchmarks::cpp::copies::lib::__memory::unique_ptr::unique_ptr_Benchmark;
use crate::test_::benchmarks::cpp::copies::lib::__split_buffer::{
    __split_buffer_4c01, __split_buffer_BenchmarkRunner_10a1, __split_buffer_CacheInfo_6125, __split_buffer_Run_1acd,
    __split_buffer_Statistics_6bb6, __split_buffer_e035, __split_buffer_size_layout_3c49,
    __split_buffer_size_layout_47fd, __split_buffer_size_layout_76f2, __split_buffer_size_layout_8809,
    __split_buffer_size_layout_a31b, __split_buffer_size_layout_ba6f, __split_buffer_size_layout_e946,
    __split_buffer_vector_isize_8556,
};
use crate::test_::benchmarks::cpp::copies::lib::__utility::exchange::{
    __exchange_Run_ptr_mutrtcvoid, __exchange_isize_ptr_mutrtcvoid,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::BenchmarkReporter_Run;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::{BigO, Statistics};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::sysinfo::CPUInfo_CacheInfo;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_api_internal::BenchmarkInstance;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_runner::BenchmarkRunner;

// Defines `std::vector`'s storage layout and any operations that are affected by a change in the
// layout.
//
// `std::vector` can be represented in a variety of ways. Each representation strongly influences
// the codegen when calling vector operations, which can significantly impact runtime performance
// and memory utilisation. libc++ provides two alternative layouts for `std::vector`, although only
// one can be active for an entire binary:
//
//   * pointer-based layout (stable ABI default)
//   * size-based layout (unstable ABI alternative)
//
// We describe these layouts below. All vector representations have a pointer that points to where
// the memory is allocated (called `__begin_`).
//
// **Pointer-based layout**
//
// The pointer-based layout uses two more pointers in addition to `__begin_`. The second pointer
// (called `__end_`) points past the end of the part of the buffer that holds valid elements.
// Another pointer (called `__capacity_`) points past the end of the allocated buffer. The original
// libc++ `std::vector` implementation only provided the pointer-based layout. libc++ continues to
// use the pointer-based layout, by default, in order to maintain binary compatibility with
// existing software.
//
// The `__end_` pointer has three primary use-cases:
//   * to compute the size of the vector; and
//   * to construct the past-the-end iterator; and
//   * to indicate where the next element should be appended.
//
// The `__capacity_` is used to compute the capacity of the vector, which lets the vector know how
// many elements can be added to the vector before a reallocation is necessary.
//
//    __begin_ = 0xE4FD0, __end_ = 0xE4FF0, __capacity_ = 0xE5000
//                 0xE4FD0                             0xE4FF0           0xE5000
//                    v                                   v                 v
//    +---------------+--------+--------+--------+--------+--------+--------+---------------------+
//    | ????????????? |   3174 |   5656 |    648 |    489 | ------ | ------ | ??????????????????? |
//    +---------------+--------+--------+--------+--------+--------+--------+---------------------+
//                    ^                                   ^                 ^
//                __begin_                             __end_          __capacity_
//
//    Figure 1: A visual representation of a pointer-based `std::vector<short>`. This vector has
//    four elements, with the capacity to store six. Boxes with numbers are valid elements within
//    the vector, and boxes with `xx` have been allocated, but aren't being used as elements right
//    now.
//
// This is the default layout for libc++.
//
// **Size-based layout**
//
// The size-based layout uses integers to track its size and capacity, and computes pointers to
// past-the-end of the valid range and the whole buffer only when it's necessary. Programs using
// the size-based layout have been measured to yield improved compute and memory performance over
// the pointer-based layout. Despite these promising measurements, the size-based layout is opt-in,
// to preserve ABI compatibility with prebuilt binaries. Given the improved performance, we
// recommend preferring the size-based layout in the absence of such ABI constraints.
//
//    __begin_ = 0xE4FD0, __size_ = 4, __capacity_ = 6
//                 0xE4FD0
//                    v
//    +---------------+--------+--------+--------+--------+--------+--------+---------------------+
//    | ????????????? |   3174 |   5656 |    648 |    489 | ------ | ------ | ??????????????????? |
//    +---------------+--------+--------+--------+--------+--------+--------+---------------------+
//                    ^
//                __begin_
//
//    Figure 2: A visual representation of this a size-based layout. Blank boxes are not a part
//    of the vector's allocated buffer.
//
// **Class design**
//
// __vector_layout was designed with the following goals:
//    1. to abstractly represent the buffer's boundaries; and
//    2. to limit the number of `#ifdef` blocks that a reader needs to pass through; and
//    3. given (1) and (2), to have no logically identical components in multiple `#ifdef` clauses.
//
// To facilitate these goals, there is a single `__vector_layout` definition. Users must choose
// their vector's layout when libc++ is being configured, so there is no need to manage multiple
// vector layout types (e.g. `__vector_size_layout`, `__vector_pointer_layout`, etc.). In doing so,
// we reduce a significant portion of duplicate code.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_Run_allocator_Run {
    pub __begin_: *mut BenchmarkReporter_Run,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_BigO_allocator_BigO {
    pub __begin_: *mut BigO,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_CacheInfo_allocator_CacheInfo {
    pub __begin_: *mut CPUInfo_CacheInfo,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_3d6f {
    pub __begin_: *mut BenchmarkInstance,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_BenchmarkRunner_13a6 {
    pub __begin_: *mut BenchmarkRunner,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_Statistics_allocator_Statistics {
    pub __begin_: *mut Statistics,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_pair_isize_isize_8c42 {
    pub __begin_: *mut pair_isize_isize,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_f05f {
    pub __begin_: *mut unique_ptr_Benchmark,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_vector_isize_11af {
    pub __begin_: *mut vector_isize,
    pub __size_: usize,
    pub __capacity_: usize,
}

impl __vector_layout_Run_allocator_Run {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<BenchmarkReporter_Run>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_BigO_allocator_BigO {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<BigO>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_CacheInfo_allocator_CacheInfo {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<CPUInfo_CacheInfo>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_3d6f {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<BenchmarkInstance>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_BenchmarkRunner_13a6 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<BenchmarkRunner>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_Statistics_allocator_Statistics {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<Statistics>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_f05f {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<unique_ptr_Benchmark>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_vector_isize_11af {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<vector_isize>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_isize_allocator_isize {
    #[inline]
    pub unsafe fn new_allocator_isize_ref(__a: allocator_isize) -> Self {
        Self { __begin_: std::ptr::null_mut::<isize>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_Run_allocator_Run {
    // Returns a reference to the stored allocator.
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_Run { this as *mut allocator_Run }
}

impl __vector_layout_BigO_allocator_BigO {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_BigO { this as *mut allocator_BigO }
}

impl __vector_layout_CacheInfo_allocator_CacheInfo {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_CacheInfo { this as *mut allocator_CacheInfo }
}

impl __vector_layout_3d6f {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_BenchmarkInstance {
        this as *mut allocator_BenchmarkInstance
    }
}

impl __vector_layout_BenchmarkRunner_13a6 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_BenchmarkRunner { this as *mut allocator_BenchmarkRunner }
}

impl __vector_layout_Statistics_allocator_Statistics {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_Statistics { this as *mut allocator_Statistics }
}

impl __vector_layout_f05f {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_unique_ptr_Benchmark {
        this as *mut allocator_unique_ptr_Benchmark
    }
}

impl __vector_layout_vector_isize_11af {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_vector_isize { this as *mut allocator_vector_isize }
}

impl __vector_layout_Run_allocator_Run {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_Run { this as *const allocator_Run }
}

impl __vector_layout_BigO_allocator_BigO {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_BigO { this as *const allocator_BigO }
}

impl __vector_layout_CacheInfo_allocator_CacheInfo {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_CacheInfo { this as *const allocator_CacheInfo }
}

impl __vector_layout_3d6f {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_BenchmarkInstance {
        this as *const allocator_BenchmarkInstance
    }
}

impl __vector_layout_BenchmarkRunner_13a6 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_BenchmarkRunner {
        this as *const allocator_BenchmarkRunner
    }
}

impl __vector_layout_Statistics_allocator_Statistics {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_Statistics {
        this as *const allocator_Statistics
    }
}

impl __vector_layout_f05f {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_unique_ptr_Benchmark {
        this as *const allocator_unique_ptr_Benchmark
    }
}

impl __vector_layout_vector_isize_11af {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_vector_isize {
        this as *const allocator_vector_isize
    }
}

impl __vector_layout_Run_allocator_Run {
    // Returns a pointer to the beginning of the buffer.
    //
    // `__begin_ptr()` is not called `data()` because `vector::data()` returns `T*`, but `__begin_`
    // is allowed to be a fancy pointer.
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut BenchmarkReporter_Run { (*this).__begin_ }
}

impl __vector_layout_BigO_allocator_BigO {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut BigO { (*this).__begin_ }
}

impl __vector_layout_CacheInfo_allocator_CacheInfo {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut CPUInfo_CacheInfo { (*this).__begin_ }
}

impl __vector_layout_3d6f {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut BenchmarkInstance { (*this).__begin_ }
}

impl __vector_layout_BenchmarkRunner_13a6 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut BenchmarkRunner { (*this).__begin_ }
}

impl __vector_layout_Statistics_allocator_Statistics {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut Statistics { (*this).__begin_ }
}

impl __vector_layout_f05f {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut unique_ptr_Benchmark { (*this).__begin_ }
}

impl __vector_layout_vector_isize_11af {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut vector_isize { (*this).__begin_ }
}

impl __vector_layout_Run_allocator_Run {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const BenchmarkReporter_Run { (*this).__begin_ }
}

impl __vector_layout_CacheInfo_allocator_CacheInfo {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const CPUInfo_CacheInfo { (*this).__begin_ }
}

impl __vector_layout_3d6f {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const BenchmarkInstance { (*this).__begin_ }
}

impl __vector_layout_Statistics_allocator_Statistics {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const Statistics { (*this).__begin_ }
}

impl __vector_layout_isize_allocator_isize {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const isize { (*this).__begin_ }
}

impl __vector_layout_pair_isize_isize_8c42 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *const Self) -> *const pair_isize_isize { (*this).__begin_ }
}

impl __vector_layout_vector_isize_11af {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const vector_isize { (*this).__begin_ }
}

impl __vector_layout_f64_allocator_f64 {
    // Returns a built-in pointer to the beginning of the buffer.
    #[inline]
    pub unsafe fn __data(this: *mut Self) -> *mut f64 { __to_address_f64((*this).__begin_) }
}

impl __vector_layout_Run_allocator_Run {
    #[inline]
    pub unsafe fn new___vector_layout_Run_allocator_Run_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_Run_ptr_mutrtcvoid(
                &raw mut (*__other).__begin_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_isize_allocator_isize {
    #[inline]
    pub unsafe fn new___vector_layout_isize_allocator_isize_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_isize_ptr_mutrtcvoid(
                &raw mut (*__other).__begin_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_Run_allocator_Run {
    #[inline]
    pub unsafe fn __remaining_capacity(this: *const Self) -> usize { (*this).__capacity_.wrapping_sub((*this).__size_) }
}

impl __vector_layout_BigO_allocator_BigO {
    #[inline]
    pub unsafe fn __set_layout(this: *mut Self, __new_begin: *mut BigO, __new_size: usize, __new_capacity: usize) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_thread_allocator_thread {
    #[inline]
    pub unsafe fn __set_layout(this: *mut Self, __new_begin: *mut thread, __new_size: usize, __new_capacity: usize) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_vector_isize_11af {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut vector_isize,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_Run_allocator_Run {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut BenchmarkReporter_Run) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_BigO_allocator_BigO {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut BigO) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_CacheInfo_allocator_CacheInfo {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut CPUInfo_CacheInfo) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_3d6f {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut BenchmarkInstance) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_BenchmarkRunner_13a6 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut BenchmarkRunner) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_Statistics_allocator_Statistics {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut Statistics) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_f05f {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut unique_ptr_Benchmark) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_vector_isize_11af {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut vector_isize) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_Run_allocator_Run {
    #[inline]
    pub unsafe fn __reset_without_allocator(this: *mut Self) {
        (*this).__begin_ = std::ptr::null_mut::<BenchmarkReporter_Run>();
        (*this).__size_ = 0;
        (*this).__capacity_ = 0;
    }

    #[inline]
    pub unsafe fn __move_assign_without_allocator(this: *mut Self, __other: *mut Self) {
        (*this).__begin_ = (*__other).__begin_;
        (*this).__size_ = (*__other).__size_;
        (*this).__capacity_ = (*__other).__capacity_;
        Self::__reset_without_allocator(__other);
    }

    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_Run_1acd) {
        __split_buffer_size_layout_e946::__relocate(
            __buffer as *mut __split_buffer_size_layout_e946,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_CacheInfo_allocator_CacheInfo {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_CacheInfo_6125) {
        __split_buffer_size_layout_3c49::__relocate(
            __buffer as *mut __split_buffer_size_layout_3c49,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_3d6f {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_4c01) {
        __split_buffer_size_layout_ba6f::__relocate(
            __buffer as *mut __split_buffer_size_layout_ba6f,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_BenchmarkRunner_13a6 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_BenchmarkRunner_10a1) {
        __split_buffer_size_layout_76f2::__relocate(
            __buffer as *mut __split_buffer_size_layout_76f2,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Statistics_allocator_Statistics {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_Statistics_6bb6) {
        __split_buffer_size_layout_47fd::__relocate(
            __buffer as *mut __split_buffer_size_layout_47fd,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_f05f {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_e035) {
        __split_buffer_size_layout_8809::__relocate(
            __buffer as *mut __split_buffer_size_layout_8809,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_vector_isize_11af {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_vector_isize_8556) {
        __split_buffer_size_layout_a31b::__relocate(
            __buffer as *mut __split_buffer_size_layout_a31b,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Run_allocator_Run {
    #[inline]
    pub unsafe fn __relocate_with_pivot(
        this: *mut Self,
        __buffer: *mut __split_buffer_Run_1acd,
        __pivot: *mut BenchmarkReporter_Run,
    ) -> *mut BenchmarkReporter_Run {
        let result = __split_buffer_size_layout_e946::__relocate_with_pivot(
            __buffer as *mut __split_buffer_size_layout_e946,
            __pivot,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
        result
    }

    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_BigO_allocator_BigO {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_CacheInfo_allocator_CacheInfo {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_3d6f {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_BenchmarkRunner_13a6 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_Statistics_allocator_Statistics {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_pair_isize_isize_8c42 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_f05f {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_vector_isize_11af {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_Run_allocator_Run {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_BigO_allocator_BigO {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_CacheInfo_allocator_CacheInfo {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_3d6f {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_BenchmarkRunner_13a6 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_Statistics_allocator_Statistics {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_f05f {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_vector_isize_11af {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_Run_allocator_Run {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_CacheInfo_allocator_CacheInfo {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_3d6f {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_BenchmarkRunner_13a6 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_Statistics_allocator_Statistics {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_f05f {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_vector_isize_11af {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_Run_allocator_Run {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut BenchmarkReporter_Run { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_BigO_allocator_BigO {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut BigO { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_CacheInfo_allocator_CacheInfo {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut CPUInfo_CacheInfo { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_3d6f {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut BenchmarkInstance { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_BenchmarkRunner_13a6 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut BenchmarkRunner { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Statistics_allocator_Statistics {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut Statistics { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_f05f {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut unique_ptr_Benchmark { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_vector_isize_11af {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut vector_isize { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Run_allocator_Run {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const BenchmarkReporter_Run {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_CacheInfo_allocator_CacheInfo {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const CPUInfo_CacheInfo {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_3d6f {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const BenchmarkInstance {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_Statistics_allocator_Statistics {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const Statistics { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_isize_allocator_isize {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const isize { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_vector_isize_11af {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const vector_isize { (*this).__begin_.add((*this).__size_) }
}
