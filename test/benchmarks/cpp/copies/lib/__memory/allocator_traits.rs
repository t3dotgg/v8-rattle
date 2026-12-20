// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocator_traits.h

use crate::include::v8_persistent_handle::Global_ObjectTemplate;
use crate::lib::__memory::allocator::allocator_3c13;
use crate::lib::__memory::allocator_traits::allocator_traits_eb5f;
use crate::lib::__thread::thread::thread;
use crate::lib::__utility::pair::pair_const_string_string;
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::string::string;
use crate::lib::tuple::{__Cr_tuple_string_ref_3e9f0, tuple};
use crate::src::copies::lib::__memory::allocator::{
    allocator_f64, allocator_isize, allocator_pair_string_f64, allocator_thread,
};
use crate::src::copies::lib::__memory::allocator_traits::{
    allocator_traits_allocator_f64, allocator_traits_allocator_isize, allocator_traits_allocator_pair_string_f64,
    allocator_traits_allocator_thread,
};
use crate::src::copies::lib::__memory::construct_at::__construct_at_90f9;
use crate::src::copies::lib::__utility::pair::pair_string_f64;
use crate::src::copies::lib::__vector::vector::{vector_f64, vector_isize};
use crate::src::copies::lib::tuple::__Cr_tuple_i32_ref_7cb02;
use crate::test_::benchmarks::cpp::bindings::WrapperTypeInfo;
use crate::test_::benchmarks::cpp::copies::lib::__memory::allocator::{
    allocator_1715, allocator_2dd9, allocator_BenchmarkInstance, allocator_BenchmarkRunner, allocator_BigO,
    allocator_CacheInfo, allocator_Run, allocator_Statistics, allocator_c034, allocator_e322,
    allocator_unique_ptr_Benchmark, allocator_vector_isize,
};
use crate::test_::benchmarks::cpp::copies::lib::__memory::construct_at::{
    __Cr___construct_at_Run_Run_ref_Run_ptr_Run_ptr_Run_ref_42_1e819,
    __Cr___construct_at_Run_Run_ref_Run_ptr_Run_ptr_Run_ref_42_b0068, __construct_at_02fc, __construct_at_1e8f,
    __construct_at_6cc1, __construct_at_BenchmarkRunner_4f8a, __construct_at_BenchmarkRunner_b99f,
    __construct_at_CacheInfo_6c33, __construct_at_CacheInfo_bd6c, __construct_at_Run_Run_Run_ptr,
    __construct_at_Statistics_af12, __construct_at_Statistics_ba19, __construct_at_a695, __construct_at_bc3b,
    __construct_at_c595, __construct_at_c619, __construct_at_e070, __construct_at_f036,
    __construct_at_f64_Counter_ref_f64_ptr, __construct_at_pair_string_f64_803c, __construct_at_thread_thread_ptr,
    __construct_at_vector_isize_3eca, __construct_at_vector_isize_f93e, __construct_at_vector_isize_vector_isize_ptr,
    __destroy_at_890e, __destroy_at_BenchmarkInstance, __destroy_at_BenchmarkRunner, __destroy_at_CacheInfo,
    __destroy_at_Run, __destroy_at_Statistics, __destroy_at_b4a6, __destroy_at_pair_const_string_Counter,
    __destroy_at_pair_const_string_CounterStat, __destroy_at_unique_ptr_Benchmark, __destroy_at_vector_isize,
};
use crate::test_::benchmarks::cpp::copies::lib::__memory::unique_ptr::unique_ptr_Benchmark;
use crate::test_::benchmarks::cpp::copies::lib::__tree::{
    __tree_node_1bea, __tree_node_3459, __tree_node_8d61, __tree_node_d867,
};
use crate::test_::benchmarks::cpp::copies::lib::__utility::pair::{
    pair_6126, pair_const_i32_PerFamilyRunReports, pair_const_string_Counter, pair_const_string_CounterStat,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::counter::Counter;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::{
    BenchmarkReporter_PerFamilyRunReports, BenchmarkReporter_Run,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::{BigO, StatisticUnit, Statistics};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::sysinfo::CPUInfo_CacheInfo;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_api_internal::BenchmarkInstance;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_runner::BenchmarkRunner;
use crate::third_party::google_benchmark_chrome::src::src::perf_counters::PerfCountersMeasurement;
use crate::third_party::google_benchmark_chrome::src::src::statistics::ComputeStats_CounterStat;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Run {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_BigO {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_CacheInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_BenchmarkInstance {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_BenchmarkRunner {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Statistics {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_04c7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_6953 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_8bed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_bfc0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_unique_ptr_Benchmark {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_vector_isize {
    pub _empty: u8,
}

impl allocator_traits_04c7 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_e322, __n: usize) -> *mut __tree_node_1bea {
        allocator_e322::allocate(__a, __n)
    }
}

impl allocator_traits_6953 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_1715, __n: usize) -> *mut __tree_node_d867 {
        allocator_1715::allocate(__a, __n)
    }
}

impl allocator_traits_8bed {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_c034, __n: usize) -> *mut __tree_node_3459 {
        allocator_c034::allocate(__a, __n)
    }
}

impl allocator_traits_bfc0 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_2dd9, __n: usize) -> *mut __tree_node_8d61 {
        allocator_2dd9::allocate(__a, __n)
    }
}

impl allocator_traits_allocator_Run {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Run, __p: *mut BenchmarkReporter_Run, __n: usize) {
        allocator_Run::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_BigO {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_BigO, __p: *mut BigO, __n: usize) {
        allocator_BigO::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_CacheInfo {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_CacheInfo, __p: *mut CPUInfo_CacheInfo, __n: usize) {
        allocator_CacheInfo::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_BenchmarkInstance {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_BenchmarkInstance, __p: *mut BenchmarkInstance, __n: usize) {
        allocator_BenchmarkInstance::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_BenchmarkRunner {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_BenchmarkRunner, __p: *mut BenchmarkRunner, __n: usize) {
        allocator_BenchmarkRunner::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Statistics {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Statistics, __p: *mut Statistics, __n: usize) {
        allocator_Statistics::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_04c7 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_e322, __p: *mut __tree_node_1bea, __n: usize) {
        allocator_e322::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_6953 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_1715, __p: *mut __tree_node_d867, __n: usize) {
        allocator_1715::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_8bed {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_c034, __p: *mut __tree_node_3459, __n: usize) {
        allocator_c034::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_bfc0 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_2dd9, __p: *mut __tree_node_8d61, __n: usize) {
        allocator_2dd9::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_unique_ptr_Benchmark {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_unique_ptr_Benchmark, __p: *mut unique_ptr_Benchmark, __n: usize) {
        allocator_unique_ptr_Benchmark::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_vector_isize {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_vector_isize, __p: *mut vector_isize, __n: usize) {
        allocator_vector_isize::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Run {
    #[inline]
    pub unsafe fn __Cr_construct_Run_Run_ref_0_allocator_Run_ref_Run_ptr_Run_ref_361_66bf0(
        p1: allocator_Run,
        __p: *mut BenchmarkReporter_Run,
        __args: *mut BenchmarkReporter_Run,
    ) {
        __Cr___construct_at_Run_Run_ref_Run_ptr_Run_ptr_Run_ref_42_b0068(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_Run_Run_0(
        p1: allocator_Run,
        __p: *mut BenchmarkReporter_Run,
        __args: *mut BenchmarkReporter_Run,
    ) {
        __construct_at_Run_Run_Run_ptr(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_construct_Run_Run_ref_0_allocator_Run_ref_Run_ptr_Run_ref_361_28caf(
        p1: allocator_Run,
        __p: *mut BenchmarkReporter_Run,
        __args: *const BenchmarkReporter_Run,
    ) {
        __Cr___construct_at_Run_Run_ref_Run_ptr_Run_ptr_Run_ref_42_1e819(__p, __args);
    }
}

impl allocator_traits_allocator_CacheInfo {
    #[inline]
    pub unsafe fn construct_CacheInfo_CacheInfo_0(
        p1: allocator_CacheInfo,
        __p: *mut CPUInfo_CacheInfo,
        __args: *mut CPUInfo_CacheInfo,
    ) {
        __construct_at_CacheInfo_6c33(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_CacheInfo_CacheInfo_ref_0(
        p1: allocator_CacheInfo,
        __p: *mut CPUInfo_CacheInfo,
        __args: *const CPUInfo_CacheInfo,
    ) {
        __construct_at_CacheInfo_bd6c(__p, __args);
    }
}

impl allocator_traits_allocator_BenchmarkInstance {
    #[inline]
    pub unsafe fn construct_8abe(
        p1: allocator_BenchmarkInstance,
        __p: *mut BenchmarkInstance,
        __args: *mut BenchmarkInstance,
    ) {
        __construct_at_02fc(__p, __args);
    }
}

impl allocator_traits_allocator_BenchmarkRunner {
    #[inline]
    pub unsafe fn construct_BenchmarkRunner_47bb(
        p1: allocator_BenchmarkRunner,
        __p: *mut BenchmarkRunner,
        __args: *mut BenchmarkRunner,
    ) {
        __construct_at_BenchmarkRunner_b99f(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_BenchmarkRunner_a841(
        p1: allocator_BenchmarkRunner,
        __p: *mut BenchmarkRunner,
        __args: *const BenchmarkInstance,
        __args_4: *mut PerfCountersMeasurement,
        __args_5: *mut BenchmarkReporter_PerFamilyRunReports,
    ) {
        __construct_at_BenchmarkRunner_4f8a(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_allocator_Statistics {
    #[inline]
    pub unsafe fn construct_Statistics_Statistics_0(
        p1: allocator_Statistics,
        __p: *mut Statistics,
        __args: *mut Statistics,
    ) {
        __construct_at_Statistics_af12(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_Statistics_fa1b(
        p1: allocator_Statistics,
        __p: *mut Statistics,
        __args: *const string,
        __args_4: Option<unsafe fn(*const vector_f64) -> f64>,
        __args_5: StatisticUnit,
    ) {
        __construct_at_Statistics_ba19(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_allocator_f64 {
    #[inline]
    pub unsafe fn construct_f64_Counter_ref_0(p1: allocator_f64, __p: *mut f64, __args: *const Counter) {
        __construct_at_f64_Counter_ref_f64_ptr(__p, __args);
    }
}

impl allocator_traits_04c7 {
    #[inline]
    pub unsafe fn construct_e79d(
        p1: allocator_e322,
        __p: *mut pair_6126,
        __args: *mut WrapperTypeInfo,
        __args_4: *mut Global_ObjectTemplate,
    ) {
        __construct_at_c595(__p, __args, __args_4);
    }
}

impl allocator_traits_6953 {
    #[inline]
    pub unsafe fn construct_d9da(
        p1: allocator_1715,
        __p: *mut pair_const_i32_PerFamilyRunReports,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_i32_ref_7cb02,
        __args_5: tuple,
    ) {
        __construct_at_1e8f(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_8bed {
    #[inline]
    pub unsafe fn construct_4676(
        p1: allocator_c034,
        __p: *mut pair_const_string_CounterStat,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_string_ref_3e9f0,
        __args_5: tuple,
    ) {
        __construct_at_c619(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn construct_377c(
        p1: allocator_c034,
        __p: *mut pair_const_string_CounterStat,
        __args: *const string,
        __args_4: *mut ComputeStats_CounterStat,
    ) {
        __construct_at_6cc1(__p, __args, __args_4);
    }
}

impl allocator_traits_bfc0 {
    #[inline]
    pub unsafe fn construct_734e(
        p1: allocator_2dd9,
        __p: *mut pair_const_string_Counter,
        __args: *const pair_const_string_Counter,
    ) {
        __construct_at_e070(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_d7ea(
        p1: allocator_2dd9,
        __p: *mut pair_const_string_Counter,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_string_ref_3e9f0,
        __args_5: tuple,
    ) {
        __construct_at_bc3b(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_eb5f {
    #[inline]
    pub unsafe fn construct_908b(
        p1: allocator_3c13,
        __p: *mut pair_const_string_string,
        __args: *const string,
        __args_4: *const string,
    ) {
        __construct_at_90f9(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_9088(
        p1: allocator_3c13,
        __p: *mut pair_const_string_string,
        __args: *mut string,
        __args_4: *mut string,
    ) {
        __construct_at_a695(__p, __args, __args_4);
    }
}

impl allocator_traits_allocator_pair_string_f64 {
    #[inline]
    pub unsafe fn construct_pair_string_f64_f0a8(
        p1: allocator_pair_string_f64,
        __p: *mut pair_string_f64,
        __args: *mut pair_string_f64,
    ) {
        __construct_at_pair_string_f64_803c(__p, __args);
    }
}

impl allocator_traits_allocator_thread {
    #[inline]
    pub unsafe fn construct_thread_0(p1: allocator_thread, __p: *mut thread) { __construct_at_thread_thread_ptr(__p); }
}

impl allocator_traits_allocator_unique_ptr_Benchmark {
    #[inline]
    pub unsafe fn construct_c07e(
        p1: allocator_unique_ptr_Benchmark,
        __p: *mut unique_ptr_Benchmark,
        __args: *mut unique_ptr_Benchmark,
    ) {
        __construct_at_f036(__p, __args);
    }
}

impl allocator_traits_allocator_vector_isize {
    #[inline]
    pub unsafe fn construct_vector_isize_0(p1: allocator_vector_isize, __p: *mut vector_isize) {
        __construct_at_vector_isize_vector_isize_ptr(__p);
    }

    #[inline]
    pub unsafe fn construct_vector_isize_vector_isize_ref_0(
        p1: allocator_vector_isize,
        __p: *mut vector_isize,
        __args: *const vector_isize,
    ) {
        __construct_at_vector_isize_3eca(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_vector_isize_vector_isize_0(
        p1: allocator_vector_isize,
        __p: *mut vector_isize,
        __args: *mut vector_isize,
    ) {
        __construct_at_vector_isize_f93e(__p, __args);
    }
}

impl allocator_traits_allocator_Run {
    #[inline]
    pub unsafe fn destroy_Run_0(p1: allocator_Run, __p: *mut BenchmarkReporter_Run) { __destroy_at_Run(__p); }
}

impl allocator_traits_allocator_CacheInfo {
    #[inline]
    pub unsafe fn destroy_CacheInfo_0(p1: allocator_CacheInfo, __p: *mut CPUInfo_CacheInfo) {
        __destroy_at_CacheInfo(__p);
    }
}

impl allocator_traits_allocator_BenchmarkInstance {
    #[inline]
    pub unsafe fn destroy_BenchmarkInstance_0(p1: allocator_BenchmarkInstance, __p: *mut BenchmarkInstance) {
        __destroy_at_BenchmarkInstance(__p);
    }
}

impl allocator_traits_allocator_BenchmarkRunner {
    #[inline]
    pub unsafe fn destroy_BenchmarkRunner_0(p1: allocator_BenchmarkRunner, __p: *mut BenchmarkRunner) {
        __destroy_at_BenchmarkRunner(__p);
    }
}

impl allocator_traits_allocator_Statistics {
    #[inline]
    pub unsafe fn destroy_Statistics_0(p1: allocator_Statistics, __p: *mut Statistics) { __destroy_at_Statistics(__p); }
}

impl allocator_traits_04c7 {
    #[inline]
    pub unsafe fn destroy_5b0e(p1: allocator_e322, __p: *mut pair_6126) { __destroy_at_b4a6(__p); }
}

impl allocator_traits_6953 {
    #[inline]
    pub unsafe fn destroy_0780(p1: allocator_1715, __p: *mut pair_const_i32_PerFamilyRunReports) {
        __destroy_at_890e(__p);
    }
}

impl allocator_traits_8bed {
    #[inline]
    pub unsafe fn destroy_pair_const_string_CounterStat_0(p1: allocator_c034, __p: *mut pair_const_string_CounterStat) {
        __destroy_at_pair_const_string_CounterStat(__p);
    }
}

impl allocator_traits_bfc0 {
    #[inline]
    pub unsafe fn destroy_pair_const_string_Counter_0(p1: allocator_2dd9, __p: *mut pair_const_string_Counter) {
        __destroy_at_pair_const_string_Counter(__p);
    }
}

impl allocator_traits_allocator_unique_ptr_Benchmark {
    #[inline]
    pub unsafe fn destroy_unique_ptr_Benchmark_0(p1: allocator_unique_ptr_Benchmark, __p: *mut unique_ptr_Benchmark) {
        __destroy_at_unique_ptr_Benchmark(__p);
    }
}

impl allocator_traits_allocator_vector_isize {
    #[inline]
    pub unsafe fn destroy_vector_isize_0(p1: allocator_vector_isize, __p: *mut vector_isize) {
        __destroy_at_vector_isize(__p);
    }
}

impl allocator_traits_allocator_Run {
    #[inline]
    pub unsafe fn max_size_allocator_Run_0(p1: allocator_Run) -> usize {
        usize::MAX / size_of::<BenchmarkReporter_Run>()
    }
}

impl allocator_traits_allocator_BigO {
    #[inline]
    pub unsafe fn max_size_allocator_BigO_0(p1: allocator_BigO) -> usize { usize::MAX / size_of::<BigO>() }
}

impl allocator_traits_allocator_CacheInfo {
    #[inline]
    pub unsafe fn max_size_allocator_CacheInfo_0(p1: allocator_CacheInfo) -> usize {
        usize::MAX / size_of::<CPUInfo_CacheInfo>()
    }
}

impl allocator_traits_allocator_BenchmarkInstance {
    #[inline]
    pub unsafe fn max_size_allocator_BenchmarkInstance_0(p1: allocator_BenchmarkInstance) -> usize {
        usize::MAX / size_of::<BenchmarkInstance>()
    }
}

impl allocator_traits_allocator_BenchmarkRunner {
    #[inline]
    pub unsafe fn max_size_allocator_BenchmarkRunner_0(p1: allocator_BenchmarkRunner) -> usize {
        usize::MAX / size_of::<BenchmarkRunner>()
    }
}

impl allocator_traits_allocator_Statistics {
    #[inline]
    pub unsafe fn max_size_allocator_Statistics_0(p1: allocator_Statistics) -> usize {
        usize::MAX / size_of::<Statistics>()
    }
}

impl allocator_traits_04c7 {
    #[inline]
    pub unsafe fn max_size_5214(p1: allocator_e322) -> usize { usize::MAX / size_of::<__tree_node_1bea>() }
}

impl allocator_traits_6953 {
    #[inline]
    pub unsafe fn max_size_76c1(p1: allocator_1715) -> usize { usize::MAX / size_of::<__tree_node_d867>() }
}

impl allocator_traits_8bed {
    #[inline]
    pub unsafe fn max_size_75a1(p1: allocator_c034) -> usize { usize::MAX / size_of::<__tree_node_3459>() }
}

impl allocator_traits_bfc0 {
    #[inline]
    pub unsafe fn max_size_7745(p1: allocator_2dd9) -> usize { usize::MAX / size_of::<__tree_node_8d61>() }
}

impl allocator_traits_allocator_unique_ptr_Benchmark {
    #[inline]
    pub unsafe fn max_size_allocator_unique_ptr_Benchmark_0(p1: allocator_unique_ptr_Benchmark) -> usize {
        usize::MAX / size_of::<unique_ptr_Benchmark>()
    }
}

impl allocator_traits_allocator_vector_isize {
    #[inline]
    pub unsafe fn max_size_allocator_vector_isize_0(p1: allocator_vector_isize) -> usize {
        usize::MAX / size_of::<vector_isize>()
    }
}

impl allocator_traits_allocator_isize {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_isize_0(__a: allocator_isize) -> allocator_isize {
        __a
    }
}

impl allocator_traits_bfc0 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_f675(__a: allocator_2dd9) -> allocator_2dd9 { __a }
}
