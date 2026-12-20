//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocate_at_least.h

use crate::src::copies::lib::__vector::vector::vector_isize;
use crate::test_::benchmarks::cpp::copies::lib::__memory::allocator::{
    allocator_BenchmarkInstance, allocator_BenchmarkRunner, allocator_BigO, allocator_CacheInfo, allocator_Run,
    allocator_Statistics, allocator_unique_ptr_Benchmark, allocator_vector_isize,
};
use crate::test_::benchmarks::cpp::copies::lib::__memory::unique_ptr::unique_ptr_Benchmark;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::BenchmarkReporter_Run;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::{BigO, Statistics};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::sysinfo::CPUInfo_CacheInfo;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_api_internal::BenchmarkInstance;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_runner::BenchmarkRunner;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Run_ptr {
    pub ptr: *mut BenchmarkReporter_Run,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_BigO_ptr {
    pub ptr: *mut BigO,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_CacheInfo_ptr {
    pub ptr: *mut CPUInfo_CacheInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_BenchmarkInstance_ptr {
    pub ptr: *mut BenchmarkInstance,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_BenchmarkRunner_ptr {
    pub ptr: *mut BenchmarkRunner,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Statistics_ptr {
    pub ptr: *mut Statistics,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_Benchmark_ptr {
    pub ptr: *mut unique_ptr_Benchmark,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_vector_isize_ptr {
    pub ptr: *mut vector_isize,
    pub count: usize,
}

impl __allocation_result_Run_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut BenchmarkReporter_Run, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_BigO_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut BigO, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_CacheInfo_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut CPUInfo_CacheInfo, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_BenchmarkInstance_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut BenchmarkInstance, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_BenchmarkRunner_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut BenchmarkRunner, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Statistics_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Statistics, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_unique_ptr_Benchmark_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_Benchmark, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_vector_isize_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut vector_isize, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_Run_2c1a(
    __alloc: *mut allocator_Run,
    __n: usize,
) -> __allocation_result_Run_ptr {
    __allocation_result_Run_ptr::new(allocator_Run::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_BigO_d69b(
    __alloc: *mut allocator_BigO,
    __n: usize,
) -> __allocation_result_BigO_ptr {
    __allocation_result_BigO_ptr::new(allocator_BigO::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_bb95(
    __alloc: *mut allocator_CacheInfo,
    __n: usize,
) -> __allocation_result_CacheInfo_ptr {
    __allocation_result_CacheInfo_ptr::new(allocator_CacheInfo::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_6906(
    __alloc: *mut allocator_BenchmarkInstance,
    __n: usize,
) -> __allocation_result_BenchmarkInstance_ptr {
    __allocation_result_BenchmarkInstance_ptr::new(allocator_BenchmarkInstance::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_cbb3(
    __alloc: *mut allocator_BenchmarkRunner,
    __n: usize,
) -> __allocation_result_BenchmarkRunner_ptr {
    __allocation_result_BenchmarkRunner_ptr::new(allocator_BenchmarkRunner::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_7a85(
    __alloc: *mut allocator_Statistics,
    __n: usize,
) -> __allocation_result_Statistics_ptr {
    __allocation_result_Statistics_ptr::new(allocator_Statistics::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_215b(
    __alloc: *mut allocator_unique_ptr_Benchmark,
    __n: usize,
) -> __allocation_result_unique_ptr_Benchmark_ptr {
    __allocation_result_unique_ptr_Benchmark_ptr::new(allocator_unique_ptr_Benchmark::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_bb55(
    __alloc: *mut allocator_vector_isize,
    __n: usize,
) -> __allocation_result_vector_isize_ptr {
    __allocation_result_vector_isize_ptr::new(allocator_vector_isize::allocate(__alloc, __n), __n)
}
