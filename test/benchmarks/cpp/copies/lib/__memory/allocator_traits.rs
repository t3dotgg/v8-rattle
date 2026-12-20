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

use crate::include::v8_persistent_handle::Global;
use crate::include::v8_template::ObjectTemplate;
use crate::lib::__memory::allocator::{allocator, allocator_e322};
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__memory::unique_ptr::unique_ptr_Benchmark;
use crate::lib::__thread::thread::thread;
use crate::lib::__tree::{__tree_node_3459, __tree_node_8d61, __tree_node_d867};
use crate::lib::__utility::pair::{pair, pair_6126};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::__vector::vector::vector_f64;
use crate::lib::string::string;
use crate::lib::tuple::{__Cr_tuple_39ed7, __Cr_tuple_ae173};
use crate::test_::benchmarks::cpp::bindings::WrapperTypeInfo;
use crate::test_::benchmarks::cpp::copies::lib::__memory::construct_at::{
    __Cr___construct_at_Run_Run_ref_Run_ptr_Run_ptr_Run_ref_43_1e819,
    __Cr___construct_at_Run_Run_ref_Run_ptr_Run_ptr_Run_ref_43_b0068, __construct_at_02fc, __construct_at_1e8f,
    __construct_at_6cc1, __construct_at_BenchmarkRunner_4f8a, __construct_at_BenchmarkRunner_b99f,
    __construct_at_CacheInfo_6c33, __construct_at_CacheInfo_bd6c, __construct_at_Run_Run_Run_ptr,
    __construct_at_Statistics_af12, __construct_at_Statistics_ba19, __construct_at_bc3b, __construct_at_c595,
    __construct_at_c619, __construct_at_f64_Counter_ref_f64_ptr, __construct_at_thread_thread_ptr, __destroy_at_890e,
    __destroy_at_BenchmarkInstance, __destroy_at_BenchmarkRunner, __destroy_at_CacheInfo, __destroy_at_Run,
    __destroy_at_Statistics, __destroy_at_pair_const_string_CounterStat, __destroy_at_unique_ptr_Benchmark,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::counter::Counter;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::{
    BenchmarkReporter_PerFamilyRunReports, BenchmarkReporter_Run,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::{StatisticUnit, Statistics};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::sysinfo::CPUInfo_CacheInfo;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_api_internal::BenchmarkInstance;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_runner::BenchmarkRunner;
use crate::third_party::google_benchmark_chrome::src::src::perf_counters::PerfCountersMeasurement;
use crate::third_party::google_benchmark_chrome::src::src::statistics::ComputeStats_CounterStat;

impl allocator_traits<allocator<BenchmarkReporter_Run>> {
    #[inline]
    pub unsafe fn __Cr_construct_Run_Run_ref_0_allocator_Run_ref_Run_ptr_Run_ref_361_66bf0(
        p1: allocator<BenchmarkReporter_Run>,
        __p: *mut BenchmarkReporter_Run,
        __args: *mut BenchmarkReporter_Run,
    ) {
        __Cr___construct_at_Run_Run_ref_Run_ptr_Run_ptr_Run_ref_43_b0068(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_Run_Run_0(
        p1: allocator<BenchmarkReporter_Run>,
        __p: *mut BenchmarkReporter_Run,
        __args: *mut BenchmarkReporter_Run,
    ) {
        __construct_at_Run_Run_Run_ptr(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_construct_Run_Run_ref_0_allocator_Run_ref_Run_ptr_Run_ref_361_28caf(
        p1: allocator<BenchmarkReporter_Run>,
        __p: *mut BenchmarkReporter_Run,
        __args: *const BenchmarkReporter_Run,
    ) {
        __Cr___construct_at_Run_Run_ref_Run_ptr_Run_ptr_Run_ref_43_1e819(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_Run_0(p1: allocator<BenchmarkReporter_Run>, __p: *mut BenchmarkReporter_Run) {
        __destroy_at_Run(__p);
    }
}

impl allocator_traits<allocator<CPUInfo_CacheInfo>> {
    #[inline]
    pub unsafe fn construct_CacheInfo_CacheInfo_0(
        p1: allocator<CPUInfo_CacheInfo>,
        __p: *mut CPUInfo_CacheInfo,
        __args: *mut CPUInfo_CacheInfo,
    ) {
        __construct_at_CacheInfo_6c33(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_CacheInfo_CacheInfo_ref_0(
        p1: allocator<CPUInfo_CacheInfo>,
        __p: *mut CPUInfo_CacheInfo,
        __args: *const CPUInfo_CacheInfo,
    ) {
        __construct_at_CacheInfo_bd6c(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_CacheInfo_0(p1: allocator<CPUInfo_CacheInfo>, __p: *mut CPUInfo_CacheInfo) {
        __destroy_at_CacheInfo(__p);
    }
}

impl allocator_traits<allocator<BenchmarkInstance>> {
    #[inline]
    pub unsafe fn construct_8abe(
        p1: allocator<BenchmarkInstance>,
        __p: *mut BenchmarkInstance,
        __args: *mut BenchmarkInstance,
    ) {
        __construct_at_02fc(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_BenchmarkInstance_0(p1: allocator<BenchmarkInstance>, __p: *mut BenchmarkInstance) {
        __destroy_at_BenchmarkInstance(__p);
    }
}

impl allocator_traits<allocator<BenchmarkRunner>> {
    #[inline]
    pub unsafe fn construct_BenchmarkRunner_47bb(
        p1: allocator<BenchmarkRunner>,
        __p: *mut BenchmarkRunner,
        __args: *mut BenchmarkRunner,
    ) {
        __construct_at_BenchmarkRunner_b99f(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_BenchmarkRunner_a841(
        p1: allocator<BenchmarkRunner>,
        __p: *mut BenchmarkRunner,
        __args: *const BenchmarkInstance,
        __args_4: *mut PerfCountersMeasurement,
        __args_5: *mut BenchmarkReporter_PerFamilyRunReports,
    ) {
        __construct_at_BenchmarkRunner_4f8a(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn destroy_BenchmarkRunner_0(p1: allocator<BenchmarkRunner>, __p: *mut BenchmarkRunner) {
        __destroy_at_BenchmarkRunner(__p);
    }
}

impl allocator_traits<allocator<Statistics>> {
    #[inline]
    pub unsafe fn construct_Statistics_Statistics_0(
        p1: allocator<Statistics>,
        __p: *mut Statistics,
        __args: *mut Statistics,
    ) {
        __construct_at_Statistics_af12(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_Statistics_fa1b(
        p1: allocator<Statistics>,
        __p: *mut Statistics,
        __args: *const string,
        __args_4: Option<unsafe fn(*const vector_f64) -> f64>,
        __args_5: StatisticUnit,
    ) {
        __construct_at_Statistics_ba19(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn destroy_Statistics_0(p1: allocator<Statistics>, __p: *mut Statistics) {
        __destroy_at_Statistics(__p);
    }
}

impl allocator_traits<allocator<f64>> {
    #[inline]
    pub unsafe fn construct_f64_Counter_ref_0(p1: allocator<f64>, __p: *mut f64, __args: *const Counter) {
        __construct_at_f64_Counter_ref_f64_ptr(__p, __args);
    }
}

impl allocator_traits<allocator_e322> {
    #[inline]
    pub unsafe fn construct_e79d(
        p1: allocator_e322,
        __p: *mut pair_6126,
        __args: *mut WrapperTypeInfo,
        __args_4: *mut Global<ObjectTemplate>,
    ) {
        __construct_at_c595(__p, __args, __args_4);
    }
}

impl allocator_traits<allocator<__tree_node_d867>> {
    #[inline]
    pub unsafe fn construct_d9da(
        p1: allocator<__tree_node_d867>,
        __p: *mut pair<i32, BenchmarkReporter_PerFamilyRunReports>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*mut i32>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_1e8f(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn destroy_0780(
        p1: allocator<__tree_node_d867>,
        __p: *mut pair<i32, BenchmarkReporter_PerFamilyRunReports>,
    ) {
        __destroy_at_890e(__p);
    }
}

impl allocator_traits<allocator<__tree_node_3459>> {
    #[inline]
    pub unsafe fn construct_4676(
        p1: allocator<__tree_node_3459>,
        __p: *mut pair<string, ComputeStats_CounterStat>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const string>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_c619(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn construct_377c(
        p1: allocator<__tree_node_3459>,
        __p: *mut pair<string, ComputeStats_CounterStat>,
        __args: *const string,
        __args_4: *mut ComputeStats_CounterStat,
    ) {
        __construct_at_6cc1(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn destroy_pair_const_string_CounterStat_0(
        p1: allocator<__tree_node_3459>,
        __p: *mut pair<string, ComputeStats_CounterStat>,
    ) {
        __destroy_at_pair_const_string_CounterStat(__p);
    }
}

impl allocator_traits<allocator<__tree_node_8d61>> {
    #[inline]
    pub unsafe fn construct_d7ea(
        p1: allocator<__tree_node_8d61>,
        __p: *mut pair<string, Counter>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const string>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_bc3b(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<allocator<thread>> {
    #[inline]
    pub unsafe fn construct_thread_0(p1: allocator<thread>, __p: *mut thread) { __construct_at_thread_thread_ptr(__p); }
}

impl allocator_traits<allocator<unique_ptr_Benchmark>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_Benchmark_0(p1: allocator<unique_ptr_Benchmark>, __p: *mut unique_ptr_Benchmark) {
        __destroy_at_unique_ptr_Benchmark(__p);
    }
}
