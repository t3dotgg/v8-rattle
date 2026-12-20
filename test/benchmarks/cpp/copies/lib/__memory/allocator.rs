// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocator.h

use crate::lib::__new::exceptions::__throw_bad_array_new_length;
use crate::src::copies::lib::__vector::vector::vector_isize;
use crate::test_::benchmarks::cpp::copies::lib::__memory::allocator_traits::{
    allocator_traits_04c7, allocator_traits_6953, allocator_traits_8bed, allocator_traits_allocator_BenchmarkInstance,
    allocator_traits_allocator_BenchmarkRunner, allocator_traits_allocator_BigO, allocator_traits_allocator_CacheInfo,
    allocator_traits_allocator_Run, allocator_traits_allocator_Statistics,
    allocator_traits_allocator_unique_ptr_Benchmark, allocator_traits_allocator_vector_isize, allocator_traits_bfc0,
};
use crate::test_::benchmarks::cpp::copies::lib::__memory::unique_ptr::unique_ptr_Benchmark;
use crate::test_::benchmarks::cpp::copies::lib::__new::allocate::{
    __libcpp_allocate_2d6e, __libcpp_allocate_4980, __libcpp_allocate_BenchmarkInstance,
    __libcpp_allocate_BenchmarkRunner, __libcpp_allocate_BigO, __libcpp_allocate_CacheInfo, __libcpp_allocate_Run,
    __libcpp_allocate_Statistics, __libcpp_allocate_bd59, __libcpp_allocate_d0a6,
    __libcpp_allocate_unique_ptr_Benchmark, __libcpp_allocate_vector_isize, __libcpp_deallocate_3120,
    __libcpp_deallocate_BenchmarkInstance, __libcpp_deallocate_BenchmarkRunner, __libcpp_deallocate_BigO,
    __libcpp_deallocate_CacheInfo, __libcpp_deallocate_Run, __libcpp_deallocate_Statistics, __libcpp_deallocate_b816,
    __libcpp_deallocate_bca0, __libcpp_deallocate_d6a8, __libcpp_deallocate_unique_ptr_Benchmark,
    __libcpp_deallocate_vector_isize,
};
use crate::test_::benchmarks::cpp::copies::lib::__tree::{
    __tree_node_1bea, __tree_node_3459, __tree_node_8d61, __tree_node_d867,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::BenchmarkReporter_Run;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::{BigO, Statistics};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::sysinfo::CPUInfo_CacheInfo;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_api_internal::BenchmarkInstance;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_runner::BenchmarkRunner;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Run {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_BigO {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_CacheInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_BenchmarkInstance {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_BenchmarkRunner {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Statistics {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_e322 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_1715 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_c034 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_2dd9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_Benchmark {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_vector_isize {
    pub _empty: u8,
}

impl allocator_Run {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut BenchmarkReporter_Run {
        if __n > allocator_traits_allocator_Run::max_size_allocator_Run_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Run(__n, align_of::<BenchmarkReporter_Run>())
    }
}

impl allocator_BigO {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut BigO {
        if __n > allocator_traits_allocator_BigO::max_size_allocator_BigO_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_BigO(__n, align_of::<BigO>())
    }
}

impl allocator_CacheInfo {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut CPUInfo_CacheInfo {
        if __n > allocator_traits_allocator_CacheInfo::max_size_allocator_CacheInfo_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_CacheInfo(__n, align_of::<CPUInfo_CacheInfo>())
    }
}

impl allocator_BenchmarkInstance {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut BenchmarkInstance {
        if __n > allocator_traits_allocator_BenchmarkInstance::max_size_allocator_BenchmarkInstance_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_BenchmarkInstance(__n, align_of::<BenchmarkInstance>())
    }
}

impl allocator_BenchmarkRunner {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut BenchmarkRunner {
        if __n > allocator_traits_allocator_BenchmarkRunner::max_size_allocator_BenchmarkRunner_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_BenchmarkRunner(__n, align_of::<BenchmarkRunner>())
    }
}

impl allocator_Statistics {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Statistics {
        if __n > allocator_traits_allocator_Statistics::max_size_allocator_Statistics_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Statistics(__n, align_of::<Statistics>())
    }
}

impl allocator_e322 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_1bea {
        if __n > allocator_traits_04c7::max_size_5214(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_2d6e(__n, align_of::<__tree_node_1bea>())
    }
}

impl allocator_1715 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_d867 {
        if __n > allocator_traits_6953::max_size_76c1(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_d0a6(__n, align_of::<__tree_node_d867>())
    }
}

impl allocator_c034 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_3459 {
        if __n > allocator_traits_8bed::max_size_75a1(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_bd59(__n, align_of::<__tree_node_3459>())
    }
}

impl allocator_2dd9 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_8d61 {
        if __n > allocator_traits_bfc0::max_size_7745(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_4980(__n, align_of::<__tree_node_8d61>())
    }
}

impl allocator_unique_ptr_Benchmark {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_Benchmark {
        if __n > allocator_traits_allocator_unique_ptr_Benchmark::max_size_allocator_unique_ptr_Benchmark_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_Benchmark(__n, align_of::<unique_ptr_Benchmark>())
    }
}

impl allocator_vector_isize {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut vector_isize {
        if __n > allocator_traits_allocator_vector_isize::max_size_allocator_vector_isize_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_vector_isize(__n, align_of::<vector_isize>())
    }
}

impl allocator_Run {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut BenchmarkReporter_Run, __n: usize) {
        __libcpp_deallocate_Run(__p, __n, align_of::<BenchmarkReporter_Run>());
    }
}

impl allocator_BigO {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut BigO, __n: usize) {
        __libcpp_deallocate_BigO(__p, __n, align_of::<BigO>());
    }
}

impl allocator_CacheInfo {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut CPUInfo_CacheInfo, __n: usize) {
        __libcpp_deallocate_CacheInfo(__p, __n, align_of::<CPUInfo_CacheInfo>());
    }
}

impl allocator_BenchmarkInstance {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut BenchmarkInstance, __n: usize) {
        __libcpp_deallocate_BenchmarkInstance(__p, __n, align_of::<BenchmarkInstance>());
    }
}

impl allocator_BenchmarkRunner {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut BenchmarkRunner, __n: usize) {
        __libcpp_deallocate_BenchmarkRunner(__p, __n, align_of::<BenchmarkRunner>());
    }
}

impl allocator_Statistics {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Statistics, __n: usize) {
        __libcpp_deallocate_Statistics(__p, __n, align_of::<Statistics>());
    }
}

impl allocator_e322 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_1bea, __n: usize) {
        __libcpp_deallocate_bca0(__p, __n, align_of::<__tree_node_1bea>());
    }
}

impl allocator_1715 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_d867, __n: usize) {
        __libcpp_deallocate_b816(__p, __n, align_of::<__tree_node_d867>());
    }
}

impl allocator_c034 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_3459, __n: usize) {
        __libcpp_deallocate_d6a8(__p, __n, align_of::<__tree_node_3459>());
    }
}

impl allocator_2dd9 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_8d61, __n: usize) {
        __libcpp_deallocate_3120(__p, __n, align_of::<__tree_node_8d61>());
    }
}

impl allocator_unique_ptr_Benchmark {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_Benchmark, __n: usize) {
        __libcpp_deallocate_unique_ptr_Benchmark(__p, __n, align_of::<unique_ptr_Benchmark>());
    }
}

impl allocator_vector_isize {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut vector_isize, __n: usize) {
        __libcpp_deallocate_vector_isize(__p, __n, align_of::<vector_isize>());
    }
}
