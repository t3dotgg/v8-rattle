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

use crate::include::v8_persistent_handle::Global_ObjectTemplate;
use crate::lib::__memory::allocator::allocator_3c13;
use crate::lib::__thread::thread::thread;
use crate::lib::__tree::__tree_node_7f6d;
use crate::lib::__utility::pair::pair_const_string_string;
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::string::string;
use crate::lib::tuple::{__Cr_tuple_string_ref_3e9f0, tuple};
use crate::src::copies::lib::__utility::pair::pair_string_f64;
use crate::src::copies::lib::__vector::vector::{vector_f64, vector_isize};
use crate::src::copies::lib::tuple::__Cr_tuple_i32_ref_7cb02;
use crate::test_::benchmarks::cpp::bindings::WrapperTypeInfo;
use crate::test_::benchmarks::cpp::copies::lib::__memory::allocator::{
    allocator_1715, allocator_2dd9, allocator_c034, allocator_e322,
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
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::{StatisticUnit, Statistics};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::sysinfo::CPUInfo_CacheInfo;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_api_internal::BenchmarkInstance;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_runner::BenchmarkRunner;
use crate::third_party::google_benchmark_chrome::src::src::perf_counters::PerfCountersMeasurement;
use crate::third_party::google_benchmark_chrome::src::src::statistics::ComputeStats_CounterStat;

#[inline]
pub unsafe fn __Cr_construct_at_Run_Run_ref_Run_ptr_Run_ptr_Run_ref_35_21a7c(
    __location: *mut BenchmarkReporter_Run,
    __args: *mut BenchmarkReporter_Run,
) -> *mut BenchmarkReporter_Run {
    BenchmarkReporter_Run::benchmark_ctor_Run_ref_c0a71(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_Run_Run_Run_ptr(
    __location: *mut BenchmarkReporter_Run,
    __args: *mut BenchmarkReporter_Run,
) -> *mut BenchmarkReporter_Run {
    BenchmarkReporter_Run::benchmark_ctor_Run_ref_1b9d3(__location, __args);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_Run_Run_ref_Run_ptr_Run_ptr_Run_ref_35_2c09c(
    __location: *mut BenchmarkReporter_Run,
    __args: *const BenchmarkReporter_Run,
) -> *mut BenchmarkReporter_Run {
    BenchmarkReporter_Run::benchmark_ctor_Run_ref_c0a71(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_CacheInfo_5ebe(
    __location: *mut CPUInfo_CacheInfo,
    __args: *mut CPUInfo_CacheInfo,
) -> *mut CPUInfo_CacheInfo {
    CPUInfo_CacheInfo::benchmark_ctor_CacheInfo_ref_deb8e(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_CacheInfo_8ef5(
    __location: *mut CPUInfo_CacheInfo,
    __args: *const CPUInfo_CacheInfo,
) -> *mut CPUInfo_CacheInfo {
    CPUInfo_CacheInfo::benchmark_ctor_CacheInfo_ref_13c62(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_c781(
    __location: *mut BenchmarkInstance,
    __args: *mut BenchmarkInstance,
) -> *mut BenchmarkInstance {
    BenchmarkInstance::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_BenchmarkRunner_419e(
    __location: *mut BenchmarkRunner,
    __args: *mut BenchmarkRunner,
) -> *mut BenchmarkRunner {
    BenchmarkRunner::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_BenchmarkRunner_4d57(
    __location: *mut BenchmarkRunner,
    __args: *const BenchmarkInstance,
    __args_3: *mut PerfCountersMeasurement,
    __args_4: *mut BenchmarkReporter_PerFamilyRunReports,
) -> *mut BenchmarkRunner {
    BenchmarkRunner::ctor_BenchmarkInstance_ref(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_Statistics_6dfa(__location: *mut Statistics, __args: *mut Statistics) -> *mut Statistics {
    Statistics::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_Statistics_2452(
    __location: *mut Statistics,
    __args: *const string,
    __args_3: Option<unsafe fn(*const vector_f64) -> f64>,
    __args_4: StatisticUnit,
) -> *mut Statistics {
    Statistics::ctor_string_ref(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_f64_Counter_ref_f64_ptr(__location: *mut f64, __args: *const Counter) -> *mut f64 {
    rt::new_at(__location, *Counter::to_f64_ref_const(__args))
}

#[inline]
pub unsafe fn construct_at_9802(
    __location: *mut __tree_node_1bea,
    __args: allocator_e322,
    __args_3: *mut WrapperTypeInfo,
    __args_4: *mut Global_ObjectTemplate,
) -> *mut __tree_node_1bea {
    __tree_node_1bea::ctor_233e(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_c1d6(
    __location: *mut __tree_node_d867,
    __args: allocator_1715,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_i32_ref_7cb02,
    __args_5: tuple,
) -> *mut __tree_node_d867 {
    __tree_node_d867::ctor_5618(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_8515(
    __location: *mut __tree_node_3459,
    __args: allocator_c034,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_string_ref_3e9f0,
    __args_5: tuple,
) -> *mut __tree_node_3459 {
    __tree_node_3459::ctor_907d(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_6254(
    __location: *mut __tree_node_3459,
    __args: allocator_c034,
    __args_3: *const string,
    __args_4: *mut ComputeStats_CounterStat,
) -> *mut __tree_node_3459 {
    __tree_node_3459::ctor_3cfa(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_b5cb(
    __location: *mut __tree_node_8d61,
    __args: allocator_2dd9,
    __args_3: *const pair_const_string_Counter,
) -> *mut __tree_node_8d61 {
    __tree_node_8d61::ctor_4026(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_8b0d(
    __location: *mut __tree_node_8d61,
    __args: allocator_2dd9,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_string_ref_3e9f0,
    __args_5: tuple,
) -> *mut __tree_node_8d61 {
    __tree_node_8d61::ctor_10aa(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_5d97(
    __location: *mut __tree_node_7f6d,
    __args: allocator_3c13,
    __args_3: *const string,
    __args_4: *const string,
) -> *mut __tree_node_7f6d {
    __tree_node_7f6d::ctor_d12e(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_bc63(
    __location: *mut __tree_node_7f6d,
    __args: allocator_3c13,
    __args_3: *mut string,
    __args_4: *mut string,
) -> *mut __tree_node_7f6d {
    __tree_node_7f6d::ctor_9aec(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_5023(
    __location: *mut pair_6126,
    __args: *mut WrapperTypeInfo,
    __args_3: *mut Global_ObjectTemplate,
) -> *mut pair_6126 {
    pair_6126::ctor_200f(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_bf61(
    __location: *mut pair_const_i32_PerFamilyRunReports,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_i32_ref_7cb02,
    __args_4: tuple,
) -> *mut pair_const_i32_PerFamilyRunReports {
    rt::new_at(__location, pair_const_i32_PerFamilyRunReports::new_i32_ref(__args, __args_3, __args_4))
}

#[inline]
pub unsafe fn construct_at_0620(
    __location: *mut pair_const_string_CounterStat,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_3e9f0,
    __args_4: tuple,
) -> *mut pair_const_string_CounterStat {
    pair_const_string_CounterStat::ctor_string_ref(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_8040(
    __location: *mut pair_const_string_CounterStat,
    __args: *const string,
    __args_3: *mut ComputeStats_CounterStat,
) -> *mut pair_const_string_CounterStat {
    pair_const_string_CounterStat::ctor_string_ref_CounterStat_0(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_ff30(
    __location: *mut pair_const_string_Counter,
    __args: *const pair_const_string_Counter,
) -> *mut pair_const_string_Counter {
    pair_const_string_Counter::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_3e60(
    __location: *mut pair_const_string_Counter,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_3e9f0,
    __args_4: tuple,
) -> *mut pair_const_string_Counter {
    pair_const_string_Counter::__Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_b1e66(
        __location, __args, __args_3, __args_4,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_d53a(
    __location: *mut pair_const_string_string,
    __args: *mut string,
    __args_3: *mut string,
) -> *mut pair_const_string_string {
    pair_const_string_string::ctor_string_string_0_string_ref(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_pair_string_f64_f8eb(
    __location: *mut pair_string_f64,
    __args: *mut pair_string_f64,
) -> *mut pair_string_f64 {
    pair_string_f64::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_thread_thread_ptr(__location: *mut thread) -> *mut thread {
    rt::new_at(__location, thread::new())
}

#[inline]
pub unsafe fn construct_at_2b39(
    __location: *mut unique_ptr_Benchmark,
    __args: *mut unique_ptr_Benchmark,
) -> *mut unique_ptr_Benchmark {
    rt::new_at(__location, unique_ptr_Benchmark::new(__args))
}

#[inline]
pub unsafe fn construct_at_vector_isize_4bbe(
    __location: *mut vector_isize,
    __args: *const vector_isize,
) -> *mut vector_isize {
    vector_isize::ctor_vector_isize_ref(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_vector_isize_vector_isize_ptr(__location: *mut vector_isize) -> *mut vector_isize {
    rt::new_at(__location, vector_isize::new())
}

#[inline]
pub unsafe fn construct_at_vector_isize_094c(
    __location: *mut vector_isize,
    __args: *mut vector_isize,
) -> *mut vector_isize {
    rt::new_at(__location, vector_isize::new_vector_isize_ref(__args))
}

#[inline]
pub unsafe fn __Cr___construct_at_Run_Run_ref_Run_ptr_Run_ptr_Run_ref_42_b0068(
    __location: *mut BenchmarkReporter_Run,
    __args: *mut BenchmarkReporter_Run,
) -> *mut BenchmarkReporter_Run {
    __Cr_construct_at_Run_Run_ref_Run_ptr_Run_ptr_Run_ref_35_21a7c(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Run_Run_Run_ptr(
    __location: *mut BenchmarkReporter_Run,
    __args: *mut BenchmarkReporter_Run,
) -> *mut BenchmarkReporter_Run {
    construct_at_Run_Run_Run_ptr(__location, __args)
}

#[inline]
pub unsafe fn __Cr___construct_at_Run_Run_ref_Run_ptr_Run_ptr_Run_ref_42_1e819(
    __location: *mut BenchmarkReporter_Run,
    __args: *const BenchmarkReporter_Run,
) -> *mut BenchmarkReporter_Run {
    __Cr_construct_at_Run_Run_ref_Run_ptr_Run_ptr_Run_ref_35_2c09c(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_CacheInfo_6c33(
    __location: *mut CPUInfo_CacheInfo,
    __args: *mut CPUInfo_CacheInfo,
) -> *mut CPUInfo_CacheInfo {
    construct_at_CacheInfo_5ebe(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_CacheInfo_bd6c(
    __location: *mut CPUInfo_CacheInfo,
    __args: *const CPUInfo_CacheInfo,
) -> *mut CPUInfo_CacheInfo {
    construct_at_CacheInfo_8ef5(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_02fc(
    __location: *mut BenchmarkInstance,
    __args: *mut BenchmarkInstance,
) -> *mut BenchmarkInstance {
    construct_at_c781(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_BenchmarkRunner_b99f(
    __location: *mut BenchmarkRunner,
    __args: *mut BenchmarkRunner,
) -> *mut BenchmarkRunner {
    construct_at_BenchmarkRunner_419e(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_BenchmarkRunner_4f8a(
    __location: *mut BenchmarkRunner,
    __args: *const BenchmarkInstance,
    __args_3: *mut PerfCountersMeasurement,
    __args_4: *mut BenchmarkReporter_PerFamilyRunReports,
) -> *mut BenchmarkRunner {
    construct_at_BenchmarkRunner_4d57(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_Statistics_af12(__location: *mut Statistics, __args: *mut Statistics) -> *mut Statistics {
    construct_at_Statistics_6dfa(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Statistics_ba19(
    __location: *mut Statistics,
    __args: *const string,
    __args_3: Option<unsafe fn(*const vector_f64) -> f64>,
    __args_4: StatisticUnit,
) -> *mut Statistics {
    construct_at_Statistics_2452(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_f64_Counter_ref_f64_ptr(__location: *mut f64, __args: *const Counter) -> *mut f64 {
    construct_at_f64_Counter_ref_f64_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_e247(
    __location: *mut __tree_node_1bea,
    __args: allocator_e322,
    __args_3: *mut WrapperTypeInfo,
    __args_4: *mut Global_ObjectTemplate,
) -> *mut __tree_node_1bea {
    construct_at_9802(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_046e(
    __location: *mut __tree_node_d867,
    __args: allocator_1715,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_i32_ref_7cb02,
    __args_5: tuple,
) -> *mut __tree_node_d867 {
    construct_at_c1d6(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_0d57(
    __location: *mut __tree_node_3459,
    __args: allocator_c034,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_string_ref_3e9f0,
    __args_5: tuple,
) -> *mut __tree_node_3459 {
    construct_at_8515(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_a105(
    __location: *mut __tree_node_3459,
    __args: allocator_c034,
    __args_3: *const string,
    __args_4: *mut ComputeStats_CounterStat,
) -> *mut __tree_node_3459 {
    construct_at_6254(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_4167(
    __location: *mut __tree_node_8d61,
    __args: allocator_2dd9,
    __args_3: *const pair_const_string_Counter,
) -> *mut __tree_node_8d61 {
    construct_at_b5cb(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_9fc1(
    __location: *mut __tree_node_8d61,
    __args: allocator_2dd9,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_string_ref_3e9f0,
    __args_5: tuple,
) -> *mut __tree_node_8d61 {
    construct_at_8b0d(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_7473(
    __location: *mut __tree_node_7f6d,
    __args: allocator_3c13,
    __args_3: *const string,
    __args_4: *const string,
) -> *mut __tree_node_7f6d {
    construct_at_5d97(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_1804(
    __location: *mut __tree_node_7f6d,
    __args: allocator_3c13,
    __args_3: *mut string,
    __args_4: *mut string,
) -> *mut __tree_node_7f6d {
    construct_at_bc63(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_c595(
    __location: *mut pair_6126,
    __args: *mut WrapperTypeInfo,
    __args_3: *mut Global_ObjectTemplate,
) -> *mut pair_6126 {
    construct_at_5023(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_1e8f(
    __location: *mut pair_const_i32_PerFamilyRunReports,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_i32_ref_7cb02,
    __args_4: tuple,
) -> *mut pair_const_i32_PerFamilyRunReports {
    construct_at_bf61(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_c619(
    __location: *mut pair_const_string_CounterStat,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_3e9f0,
    __args_4: tuple,
) -> *mut pair_const_string_CounterStat {
    construct_at_0620(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_6cc1(
    __location: *mut pair_const_string_CounterStat,
    __args: *const string,
    __args_3: *mut ComputeStats_CounterStat,
) -> *mut pair_const_string_CounterStat {
    construct_at_8040(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_e070(
    __location: *mut pair_const_string_Counter,
    __args: *const pair_const_string_Counter,
) -> *mut pair_const_string_Counter {
    construct_at_ff30(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_bc3b(
    __location: *mut pair_const_string_Counter,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_3e9f0,
    __args_4: tuple,
) -> *mut pair_const_string_Counter {
    construct_at_3e60(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_a695(
    __location: *mut pair_const_string_string,
    __args: *mut string,
    __args_3: *mut string,
) -> *mut pair_const_string_string {
    construct_at_d53a(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_pair_string_f64_803c(
    __location: *mut pair_string_f64,
    __args: *mut pair_string_f64,
) -> *mut pair_string_f64 {
    construct_at_pair_string_f64_f8eb(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_thread_thread_ptr(__location: *mut thread) -> *mut thread {
    construct_at_thread_thread_ptr(__location)
}

#[inline]
pub unsafe fn __construct_at_f036(
    __location: *mut unique_ptr_Benchmark,
    __args: *mut unique_ptr_Benchmark,
) -> *mut unique_ptr_Benchmark {
    construct_at_2b39(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_vector_isize_3eca(
    __location: *mut vector_isize,
    __args: *const vector_isize,
) -> *mut vector_isize {
    construct_at_vector_isize_4bbe(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_vector_isize_vector_isize_ptr(__location: *mut vector_isize) -> *mut vector_isize {
    construct_at_vector_isize_vector_isize_ptr(__location)
}

#[inline]
pub unsafe fn __construct_at_vector_isize_f93e(
    __location: *mut vector_isize,
    __args: *mut vector_isize,
) -> *mut vector_isize {
    construct_at_vector_isize_094c(__location, __args)
}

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
pub unsafe fn __destroy_at_b4a6(__loc: *mut pair_6126) { pair_6126::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_890e(__loc: *mut pair_const_i32_PerFamilyRunReports) {
    pair_const_i32_PerFamilyRunReports::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_pair_const_string_CounterStat(__loc: *mut pair_const_string_CounterStat) {
    pair_const_string_CounterStat::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_pair_const_string_Counter(__loc: *mut pair_const_string_Counter) {
    pair_const_string_Counter::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_Benchmark(__loc: *mut unique_ptr_Benchmark) { unique_ptr_Benchmark::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_vector_isize(__loc: *mut vector_isize) { vector_isize::dtor(__loc); }
