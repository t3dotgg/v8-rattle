// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/construct_at.h

use crate::include::v8_persistent_handle::Global;
use crate::include::v8_template::ObjectTemplate;
use crate::lib::__memory::allocator::{allocator, allocator_2dd9, allocator_37d1, allocator_c034, allocator_e322};
use crate::lib::__memory::construct_at::__Cr_construct_at_T_T_35_d9053;
use crate::lib::__memory::unique_ptr::unique_ptr_Benchmark;
use crate::lib::__thread::thread::thread;
use crate::lib::__tree::{__Cr___tree_node_c55ed, __tree_node_d867};
use crate::lib::__utility::pair::{
    pair, pair_6126, pair_const_string_Counter, pair_const_string_CounterStat, pair_const_string_const_string,
};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::__vector::vector::vector_f64;
use crate::lib::string::basic_string;
use crate::lib::tuple::{__Cr_tuple_39ed7, __Cr_tuple_ae173};
use crate::opaque::{
    __value_type_const_string_const_string, __value_type_d5ee, __value_type_string_Counter,
    __value_type_string_CounterStat,
};
use crate::test_::benchmarks::cpp::bindings::WrapperTypeInfo;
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

// construct_at

#[inline]
pub unsafe fn __Cr_construct_at_Run_Run_ptr_Run_ptr_Run_ref_35_ccc83(
    __location: *mut BenchmarkReporter_Run,
    p1: *const BenchmarkReporter_Run,
) -> *mut BenchmarkReporter_Run {
    BenchmarkReporter_Run::benchmark_ctor_Run_ref_c0a71(__location, p1);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_Run_Run_ptr_Run_ptr_Run_ref_35_d37fe(
    __location: *mut BenchmarkReporter_Run,
    p1: *mut BenchmarkReporter_Run,
) -> *mut BenchmarkReporter_Run {
    BenchmarkReporter_Run::benchmark_ctor_Run_ref_1b9d3(__location, p1);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_CacheInfo_CacheInfo_ptr_CacheInfo_ptr_CacheInfo_ref_35_d8793(
    __location: *mut CPUInfo_CacheInfo,
    p1: *const CPUInfo_CacheInfo,
) -> *mut CPUInfo_CacheInfo {
    CPUInfo_CacheInfo::benchmark_ctor_CacheInfo_ref_13c62(__location, p1);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_CacheInfo_CacheInfo_ptr_CacheInfo_ptr_CacheInfo_ref_35_c5d64(
    __location: *mut CPUInfo_CacheInfo,
    p1: *mut CPUInfo_CacheInfo,
) -> *mut CPUInfo_CacheInfo {
    CPUInfo_CacheInfo::benchmark_ctor_CacheInfo_ref_deb8e(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_bd3c(
    __location: *mut BenchmarkInstance,
    p1: *mut BenchmarkInstance,
) -> *mut BenchmarkInstance {
    BenchmarkInstance::ctor(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_BenchmarkRunner_3039(
    __location: *mut BenchmarkRunner,
    b_: *const BenchmarkInstance,
    pcm_: *mut PerfCountersMeasurement,
    reports_for_family: *mut BenchmarkReporter_PerFamilyRunReports,
) -> *mut BenchmarkRunner {
    BenchmarkRunner::ctor_BenchmarkInstance_ref(__location, b_, pcm_, reports_for_family);
    __location
}

#[inline]
pub unsafe fn construct_at_BenchmarkRunner_6a08(
    __location: *mut BenchmarkRunner,
    p1: *mut BenchmarkRunner,
) -> *mut BenchmarkRunner {
    BenchmarkRunner::ctor(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_Statistics_Statistics_ptr_string_ref(
    __location: *mut Statistics,
    name: *const basic_string<i8>,
    compute: Option<unsafe fn(*const vector_f64) -> f64>,
    unit: StatisticUnit,
) -> *mut Statistics {
    Statistics::ctor_string_ref(__location, name, compute, unit);
    __location
}

#[inline]
pub unsafe fn construct_at_Statistics_Statistics_ptr(
    __location: *mut Statistics,
    p1: *mut Statistics,
) -> *mut Statistics {
    Statistics::ctor(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_3082(
    __location: *mut __Cr___tree_node_c55ed<__value_type_d5ee, pair_6126>,
    __na: allocator_e322,
    __args: *mut WrapperTypeInfo,
    __args_2: *mut Global<ObjectTemplate>,
) -> *mut __Cr___tree_node_c55ed<__value_type_d5ee, pair_6126> {
    __Cr___tree_node_c55ed::<__value_type_d5ee, pair_6126>::ctor_233e(__location, __na, __args, __args_2);
    __location
}

#[inline]
pub unsafe fn construct_at_1f21(
    __location: *mut __tree_node_d867,
    __na: allocator<__tree_node_d867>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*mut i32>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __tree_node_d867 {
    __tree_node_d867::ctor_5618(__location, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_bd39(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_CounterStat, pair_const_string_CounterStat>,
    __na: allocator_c034,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_CounterStat, pair_const_string_CounterStat> {
    __Cr___tree_node_c55ed::<__value_type_string_CounterStat, pair_const_string_CounterStat>::ctor_907d(
        __location, __na, __args, __args_2, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_4241(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_CounterStat, pair_const_string_CounterStat>,
    __na: allocator_c034,
    __args: *const basic_string<i8>,
    __args_2: *mut ComputeStats_CounterStat,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_CounterStat, pair_const_string_CounterStat> {
    __Cr___tree_node_c55ed::<__value_type_string_CounterStat, pair_const_string_CounterStat>::ctor_3cfa(
        __location, __na, __args, __args_2,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_a3f0(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
    __na: allocator_2dd9,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter> {
    __Cr___tree_node_c55ed::<__value_type_string_Counter, pair_const_string_Counter>::ctor_10aa(
        __location, __na, __args, __args_2, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_353a(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
    __na: allocator_2dd9,
    __args: *const pair_const_string_Counter,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter> {
    __Cr___tree_node_c55ed::<__value_type_string_Counter, pair_const_string_Counter>::ctor_4026(
        __location, __na, __args,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_de7e(
    __location: *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
    __na: allocator_37d1,
    __args: *const basic_string<i8>,
    __args_2: *const basic_string<i8>,
) -> *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string> {
    __Cr___tree_node_c55ed::<__value_type_const_string_const_string, pair_const_string_const_string>::ctor_d12e(
        __location, __na, __args, __args_2,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_4589(
    __location: *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
    __na: allocator_37d1,
    __args: *mut basic_string<i8>,
    __args_2: *mut basic_string<i8>,
) -> *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string> {
    __Cr___tree_node_c55ed::<__value_type_const_string_const_string, pair_const_string_const_string>::ctor_9aec(
        __location, __na, __args, __args_2,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_4d1d(
    __location: *mut pair_6126,
    __u1: *mut WrapperTypeInfo,
    __u2: *mut Global<ObjectTemplate>,
) -> *mut pair_6126 {
    pair_6126::ctor_200f(__location, __u1, __u2);
    __location
}

#[inline]
pub unsafe fn construct_at_168f(
    __location: *mut pair_const_string_CounterStat,
    __pc: piecewise_construct_t,
    __first_args: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __second_args: __Cr_tuple_ae173,
) -> *mut pair_const_string_CounterStat {
    pair_const_string_CounterStat::__Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_83c18(
        __location,
        __pc,
        __first_args,
        __second_args,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_3a03(
    __location: *mut pair_const_string_CounterStat,
    __u1: *const basic_string<i8>,
    __u2: *mut ComputeStats_CounterStat,
) -> *mut pair_const_string_CounterStat {
    pair_const_string_CounterStat::ctor_string_ref_CounterStat_0(__location, __u1, __u2);
    __location
}

#[inline]
pub unsafe fn construct_at_9405(
    __location: *mut pair_const_string_Counter,
    __pc: piecewise_construct_t,
    __first_args: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __second_args: __Cr_tuple_ae173,
) -> *mut pair_const_string_Counter {
    pair_const_string_Counter::__Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_b1e66(
        __location,
        __pc,
        __first_args,
        __second_args,
    );
    __location
}

#[inline]
pub unsafe fn __Cr___construct_at_Run_Run_ref_Run_ptr_Run_ptr_Run_ref_43_b0068(
    __location: *mut BenchmarkReporter_Run,
    __args: *mut BenchmarkReporter_Run,
) -> *mut BenchmarkReporter_Run {
    __Cr_construct_at_Run_Run_ptr_Run_ptr_Run_ref_35_ccc83(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Run_Run_Run_ptr(
    __location: *mut BenchmarkReporter_Run,
    __args: *mut BenchmarkReporter_Run,
) -> *mut BenchmarkReporter_Run {
    __Cr_construct_at_Run_Run_ptr_Run_ptr_Run_ref_35_d37fe(__location, __args)
}

#[inline]
pub unsafe fn __Cr___construct_at_Run_Run_ref_Run_ptr_Run_ptr_Run_ref_43_1e819(
    __location: *mut BenchmarkReporter_Run,
    __args: *const BenchmarkReporter_Run,
) -> *mut BenchmarkReporter_Run {
    __Cr_construct_at_Run_Run_ptr_Run_ptr_Run_ref_35_ccc83(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_CacheInfo_6c33(
    __location: *mut CPUInfo_CacheInfo,
    __args: *mut CPUInfo_CacheInfo,
) -> *mut CPUInfo_CacheInfo {
    __Cr_construct_at_CacheInfo_CacheInfo_ptr_CacheInfo_ptr_CacheInfo_ref_35_c5d64(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_CacheInfo_bd6c(
    __location: *mut CPUInfo_CacheInfo,
    __args: *const CPUInfo_CacheInfo,
) -> *mut CPUInfo_CacheInfo {
    __Cr_construct_at_CacheInfo_CacheInfo_ptr_CacheInfo_ptr_CacheInfo_ref_35_d8793(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_02fc(
    __location: *mut BenchmarkInstance,
    __args: *mut BenchmarkInstance,
) -> *mut BenchmarkInstance {
    construct_at_bd3c(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_BenchmarkRunner_b99f(
    __location: *mut BenchmarkRunner,
    __args: *mut BenchmarkRunner,
) -> *mut BenchmarkRunner {
    construct_at_BenchmarkRunner_6a08(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_BenchmarkRunner_4f8a(
    __location: *mut BenchmarkRunner,
    __args: *const BenchmarkInstance,
    __args_3: *mut PerfCountersMeasurement,
    __args_4: *mut BenchmarkReporter_PerFamilyRunReports,
) -> *mut BenchmarkRunner {
    construct_at_BenchmarkRunner_3039(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_Statistics_af12(__location: *mut Statistics, __args: *mut Statistics) -> *mut Statistics {
    construct_at_Statistics_Statistics_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Statistics_ba19(
    __location: *mut Statistics,
    __args: *const basic_string<i8>,
    __args_3: Option<unsafe fn(*const vector_f64) -> f64>,
    __args_4: StatisticUnit,
) -> *mut Statistics {
    construct_at_Statistics_Statistics_ptr_string_ref(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_f64_Counter_ref_f64_ptr(__location: *mut f64, __args: *const Counter) -> *mut f64 {
    __Cr_construct_at_T_T_35_d9053::<f64>(__location, *Counter::to_f64_ref_const(__args))
}

#[inline]
pub unsafe fn __construct_at_e247(
    __location: *mut __Cr___tree_node_c55ed<__value_type_d5ee, pair_6126>,
    __args: allocator_e322,
    __args_3: *mut WrapperTypeInfo,
    __args_4: *mut Global<ObjectTemplate>,
) -> *mut __Cr___tree_node_c55ed<__value_type_d5ee, pair_6126> {
    construct_at_3082(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_046e(
    __location: *mut __tree_node_d867,
    __args: allocator<__tree_node_d867>,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*mut i32>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __tree_node_d867 {
    construct_at_1f21(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_0d57(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_CounterStat, pair_const_string_CounterStat>,
    __args: allocator_c034,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_CounterStat, pair_const_string_CounterStat> {
    construct_at_bd39(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_a105(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_CounterStat, pair_const_string_CounterStat>,
    __args: allocator_c034,
    __args_3: *const basic_string<i8>,
    __args_4: *mut ComputeStats_CounterStat,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_CounterStat, pair_const_string_CounterStat> {
    construct_at_4241(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_4167(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
    __args: allocator_2dd9,
    __args_3: *const pair_const_string_Counter,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter> {
    construct_at_353a(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_9fc1(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
    __args: allocator_2dd9,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter> {
    construct_at_a3f0(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_7473(
    __location: *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
    __args: allocator_37d1,
    __args_3: *const basic_string<i8>,
    __args_4: *const basic_string<i8>,
) -> *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string> {
    construct_at_de7e(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_1804(
    __location: *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
    __args: allocator_37d1,
    __args_3: *mut basic_string<i8>,
    __args_4: *mut basic_string<i8>,
) -> *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string> {
    construct_at_4589(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_c595(
    __location: *mut pair_6126,
    __args: *mut WrapperTypeInfo,
    __args_3: *mut Global<ObjectTemplate>,
) -> *mut pair_6126 {
    construct_at_4d1d(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_1e8f(
    __location: *mut pair<i32, BenchmarkReporter_PerFamilyRunReports>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*mut i32>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<i32, BenchmarkReporter_PerFamilyRunReports> {
    __Cr_construct_at_T_T_35_d9053::<pair<i32, BenchmarkReporter_PerFamilyRunReports>>(__location, pair::<i32, BenchmarkReporter_PerFamilyRunReports>::__Cr_new_i32_ref_piecewise_construct_t_tuple_i32_ref_tuple_213_5dace(__args, __args_3, __args_4))
}

#[inline]
pub unsafe fn __construct_at_c619(
    __location: *mut pair_const_string_CounterStat,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair_const_string_CounterStat {
    construct_at_168f(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_6cc1(
    __location: *mut pair_const_string_CounterStat,
    __args: *const basic_string<i8>,
    __args_3: *mut ComputeStats_CounterStat,
) -> *mut pair_const_string_CounterStat {
    construct_at_3a03(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_bc3b(
    __location: *mut pair_const_string_Counter,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair_const_string_Counter {
    construct_at_9405(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_thread_thread_ptr(__location: *mut thread) -> *mut thread {
    __Cr_construct_at_T_T_35_d9053::<thread>(__location, thread::new())
}

// destroy_at

// The internal functions are available regardless of the language version (with the exception of the `__destroy_at`
// taking an array).

#[inline]
pub unsafe fn __destroy_at_Run(__loc: *mut BenchmarkReporter_Run) { BenchmarkReporter_Run::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_CacheInfo(__loc: *mut CPUInfo_CacheInfo) { CPUInfo_CacheInfo::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_BenchmarkInstance(__loc: *mut BenchmarkInstance) { BenchmarkInstance::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_BenchmarkRunner(__loc: *mut BenchmarkRunner) { BenchmarkRunner::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_Statistics(__loc: *mut Statistics) { Statistics::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_890e(__loc: *mut pair<i32, BenchmarkReporter_PerFamilyRunReports>) {
    pair::<i32, BenchmarkReporter_PerFamilyRunReports>::__Cr_dtor_92022(__loc);
}

#[inline]
pub unsafe fn __destroy_at_pair_const_string_CounterStat(__loc: *mut pair_const_string_CounterStat) {
    pair_const_string_CounterStat::__Cr_dtor_89e24(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_Benchmark(__loc: *mut unique_ptr_Benchmark) {
    unique_ptr_Benchmark::__Cr_dtor_ab6dd(__loc);
}
