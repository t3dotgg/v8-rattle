// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/assume_aligned.h, third_party/libc++/src/include/__memory/construct_at.h, third_party/libc++/src/include/__memory/unique_ptr.h

use crate::lib::memory::{allocator, construct_at_with_value, default_delete, unique_ptr, unique_ptr_2};
use crate::lib::string::string;
use crate::lib::tree::{
    TreeDeleterCounter, TreeNodeCounter, TreeNodeCounterStat, TreeNodeObjectTemplate, TreeNodePerFamilyRunReports,
    TreeNodeStringConst, __tree_node_destructor,
};
use crate::lib::tuple::TupleThreadStructFnFunction;
use crate::test_::benchmarks::cpp::bindings::{
    ManagedBindingsAccessorReturningSmiBenchmark, ManagedBindingsAccessorReturningWrapperBenchmark,
    UnmanagedBindingsAccessorReturningSmiBenchmark, UnmanagedBindingsAccessorReturningWrapperBenchmark,
};
use crate::test_::benchmarks::cpp::fast_api::{
    FastApiBenchmarkFastCallToEmptyCallbackBenchmark, FastApiBenchmarkFastOneByteStringBenchmark,
    FastApiBenchmarkFastStringValueViewBenchmark, FastApiBenchmarkRegularCallToEmptyCallbackBenchmark,
    FastApiBenchmarkRegularStringBenchmark,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::benchmark_api::{
    Benchmark, FunctionBenchmark, ThreadRunnerBase,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::counter::Counter;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::{
    BenchmarkReporter, BenchmarkReporterRun, PerFamilyRunReports,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::Statistics;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::sysinfo::CacheInfo;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_api_internal::BenchmarkInstance;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_runner::{BenchmarkRunner, ThreadRunnerDefault};
use crate::third_party::google_benchmark_chrome::src::src::perf_counters::PerfCountersMeasurement;
use crate::third_party::google_benchmark_chrome::src::src::thread_manager::ThreadManager;
use rt::{Place as _, Ptr, Text as _};

// construct_at

#[inline]
pub unsafe fn construct_at_benchmark_reporter_run(
    __location: Ptr<BenchmarkReporterRun>,
    p1: Ptr<BenchmarkReporterRun>,
) -> Ptr<BenchmarkReporterRun> {
    __location.construct_copy(p1);
    __location
}

#[inline]
pub unsafe fn construct_at_benchmark_reporter_run_move(
    __location: Ptr<BenchmarkReporterRun>,
    p1: Ptr<BenchmarkReporterRun>,
) -> Ptr<BenchmarkReporterRun> {
    __location.construct_move(p1);
    __location
}

#[inline]
pub unsafe fn construct_at_benchmark_instance_move(
    __location: Ptr<BenchmarkInstance>,
    p1: Ptr<BenchmarkInstance>,
) -> Ptr<BenchmarkInstance> {
    __location.construct_move(p1);
    __location
}

#[inline]
pub unsafe fn construct_at_benchmark_instance(
    __location: Ptr<BenchmarkRunner>,
    b_: Ptr<BenchmarkInstance>,
    pcm_: Ptr<PerfCountersMeasurement>,
    reports_for_family: Ptr<PerFamilyRunReports>,
) -> Ptr<BenchmarkRunner> {
    __location.construct(b_, pcm_, reports_for_family);
    __location
}

#[inline]
pub unsafe fn construct_at_benchmark_runner(
    __location: Ptr<BenchmarkRunner>,
    p1: Ptr<BenchmarkRunner>,
) -> Ptr<BenchmarkRunner> {
    __location.construct_move(p1);
    __location
}

#[inline]
pub unsafe fn construct_at_string(
    __location: Ptr<TreeNodeStringConst>,
    __na: allocator<TreeNodeStringConst>,
    __args: Ptr<string>,
    __args_2: Ptr<string>,
) -> Ptr<TreeNodeStringConst> {
    __location.construct_string_2(__na, __args, __args_2);
    __location
}

#[inline]
pub unsafe fn __construct_at_benchmark_reporter_run(
    __location: Ptr<BenchmarkReporterRun>,
    __args: Ptr<BenchmarkReporterRun>,
) -> Ptr<BenchmarkReporterRun> {
    construct_at_benchmark_reporter_run_move(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_cache_info(__location: Ptr<CacheInfo>, __args: Ptr<CacheInfo>) -> Ptr<CacheInfo> {
    construct_at_with_value(__location, CacheInfo::new_move(__args))
}

#[inline]
pub unsafe fn __construct_at_benchmark_instance(
    __location: Ptr<BenchmarkInstance>,
    __args: Ptr<BenchmarkInstance>,
) -> Ptr<BenchmarkInstance> {
    construct_at_benchmark_instance_move(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_benchmark_runner(
    __location: Ptr<BenchmarkRunner>,
    __args: Ptr<BenchmarkRunner>,
) -> Ptr<BenchmarkRunner> {
    construct_at_benchmark_runner(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_f64(__location: Ptr<f64>, __args: Ptr<Counter>) -> Ptr<f64> {
    construct_at_with_value(__location, *__args.to_f64())
}

#[inline]
pub unsafe fn __construct_at_string(
    __location: Ptr<TreeNodeStringConst>,
    __args: allocator<TreeNodeStringConst>,
    __args_2: Ptr<string>,
    __args_3: Ptr<string>,
) -> Ptr<TreeNodeStringConst> {
    construct_at_string(__location, __args, __args_2, __args_3)
}

// destroy_at

// The internal functions are available regardless of the language version (with the exception of the `__destroy_at`
// taking an array).

#[inline]
pub unsafe fn __destroy_at_benchmark_reporter_run(__loc: Ptr<BenchmarkReporterRun>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_cache_info(__loc: Ptr<CacheInfo>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_benchmark_instance(__loc: Ptr<BenchmarkInstance>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_benchmark_runner(__loc: Ptr<BenchmarkRunner>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_statistics(__loc: Ptr<Statistics>) { __loc.destroy(); }

impl default_delete<FastApiBenchmarkFastCallToEmptyCallbackBenchmark> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<FastApiBenchmarkFastCallToEmptyCallbackBenchmark>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<FastApiBenchmarkFastOneByteStringBenchmark> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<FastApiBenchmarkFastOneByteStringBenchmark>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<FastApiBenchmarkFastStringValueViewBenchmark> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<FastApiBenchmarkFastStringValueViewBenchmark>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<FastApiBenchmarkRegularCallToEmptyCallbackBenchmark> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<FastApiBenchmarkRegularCallToEmptyCallbackBenchmark>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<FastApiBenchmarkRegularStringBenchmark> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<FastApiBenchmarkRegularStringBenchmark>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ManagedBindingsAccessorReturningSmiBenchmark> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ManagedBindingsAccessorReturningSmiBenchmark>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ManagedBindingsAccessorReturningWrapperBenchmark> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ManagedBindingsAccessorReturningWrapperBenchmark>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<UnmanagedBindingsAccessorReturningSmiBenchmark> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<UnmanagedBindingsAccessorReturningSmiBenchmark>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<UnmanagedBindingsAccessorReturningWrapperBenchmark> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<UnmanagedBindingsAccessorReturningWrapperBenchmark>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<Benchmark> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<Benchmark>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<BenchmarkReporter> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<BenchmarkReporter>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ThreadRunnerBase> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ThreadRunnerBase>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ThreadRunnerDefault> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ThreadRunnerDefault>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<FunctionBenchmark> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<FunctionBenchmark>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ThreadManager> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ThreadManager>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl rt::Destroy
    for unique_ptr<
        FastApiBenchmarkFastCallToEmptyCallbackBenchmark,
        default_delete<FastApiBenchmarkFastCallToEmptyCallbackBenchmark>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<
            FastApiBenchmarkFastCallToEmptyCallbackBenchmark,
            default_delete<FastApiBenchmarkFastCallToEmptyCallbackBenchmark>,
        >,
    ) {
        unique_ptr::<
            FastApiBenchmarkFastCallToEmptyCallbackBenchmark,
            default_delete<FastApiBenchmarkFastCallToEmptyCallbackBenchmark>,
        >::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy
    for unique_ptr<
        FastApiBenchmarkFastOneByteStringBenchmark,
        default_delete<FastApiBenchmarkFastOneByteStringBenchmark>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<
            FastApiBenchmarkFastOneByteStringBenchmark,
            default_delete<FastApiBenchmarkFastOneByteStringBenchmark>,
        >,
    ) {
        unique_ptr::<
            FastApiBenchmarkFastOneByteStringBenchmark,
            default_delete<FastApiBenchmarkFastOneByteStringBenchmark>,
        >::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy
    for unique_ptr<
        FastApiBenchmarkFastStringValueViewBenchmark,
        default_delete<FastApiBenchmarkFastStringValueViewBenchmark>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<
            FastApiBenchmarkFastStringValueViewBenchmark,
            default_delete<FastApiBenchmarkFastStringValueViewBenchmark>,
        >,
    ) {
        unique_ptr::<
            FastApiBenchmarkFastStringValueViewBenchmark,
            default_delete<FastApiBenchmarkFastStringValueViewBenchmark>,
        >::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy
    for unique_ptr<
        FastApiBenchmarkRegularCallToEmptyCallbackBenchmark,
        default_delete<FastApiBenchmarkRegularCallToEmptyCallbackBenchmark>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<
            FastApiBenchmarkRegularCallToEmptyCallbackBenchmark,
            default_delete<FastApiBenchmarkRegularCallToEmptyCallbackBenchmark>,
        >,
    ) {
        unique_ptr::<
            FastApiBenchmarkRegularCallToEmptyCallbackBenchmark,
            default_delete<FastApiBenchmarkRegularCallToEmptyCallbackBenchmark>,
        >::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy
    for unique_ptr<FastApiBenchmarkRegularStringBenchmark, default_delete<FastApiBenchmarkRegularStringBenchmark>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<
            FastApiBenchmarkRegularStringBenchmark,
            default_delete<FastApiBenchmarkRegularStringBenchmark>,
        >,
    ) {
        unique_ptr::<FastApiBenchmarkRegularStringBenchmark, default_delete<FastApiBenchmarkRegularStringBenchmark>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy
    for unique_ptr<
        ManagedBindingsAccessorReturningSmiBenchmark,
        default_delete<ManagedBindingsAccessorReturningSmiBenchmark>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<
            ManagedBindingsAccessorReturningSmiBenchmark,
            default_delete<ManagedBindingsAccessorReturningSmiBenchmark>,
        >,
    ) {
        unique_ptr::<
            ManagedBindingsAccessorReturningSmiBenchmark,
            default_delete<ManagedBindingsAccessorReturningSmiBenchmark>,
        >::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy
    for unique_ptr<
        ManagedBindingsAccessorReturningWrapperBenchmark,
        default_delete<ManagedBindingsAccessorReturningWrapperBenchmark>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<
            ManagedBindingsAccessorReturningWrapperBenchmark,
            default_delete<ManagedBindingsAccessorReturningWrapperBenchmark>,
        >,
    ) {
        unique_ptr::<
            ManagedBindingsAccessorReturningWrapperBenchmark,
            default_delete<ManagedBindingsAccessorReturningWrapperBenchmark>,
        >::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy
    for unique_ptr<
        UnmanagedBindingsAccessorReturningSmiBenchmark,
        default_delete<UnmanagedBindingsAccessorReturningSmiBenchmark>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<
            UnmanagedBindingsAccessorReturningSmiBenchmark,
            default_delete<UnmanagedBindingsAccessorReturningSmiBenchmark>,
        >,
    ) {
        unique_ptr::<
            UnmanagedBindingsAccessorReturningSmiBenchmark,
            default_delete<UnmanagedBindingsAccessorReturningSmiBenchmark>,
        >::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy
    for unique_ptr<
        UnmanagedBindingsAccessorReturningWrapperBenchmark,
        default_delete<UnmanagedBindingsAccessorReturningWrapperBenchmark>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<
            UnmanagedBindingsAccessorReturningWrapperBenchmark,
            default_delete<UnmanagedBindingsAccessorReturningWrapperBenchmark>,
        >,
    ) {
        unique_ptr::<
            UnmanagedBindingsAccessorReturningWrapperBenchmark,
            default_delete<UnmanagedBindingsAccessorReturningWrapperBenchmark>,
        >::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Benchmark, default_delete<Benchmark>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Benchmark, default_delete<Benchmark>>) {
        unique_ptr::<Benchmark, default_delete<Benchmark>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<BenchmarkReporter, default_delete<BenchmarkReporter>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<BenchmarkReporter, default_delete<BenchmarkReporter>>) {
        unique_ptr::<BenchmarkReporter, default_delete<BenchmarkReporter>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ThreadRunnerDefault, default_delete<ThreadRunnerDefault>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ThreadRunnerDefault, default_delete<ThreadRunnerDefault>>) {
        unique_ptr::<ThreadRunnerDefault, default_delete<ThreadRunnerDefault>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<FunctionBenchmark, default_delete<FunctionBenchmark>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<FunctionBenchmark, default_delete<FunctionBenchmark>>) {
        unique_ptr::<FunctionBenchmark, default_delete<FunctionBenchmark>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ThreadManager, default_delete<ThreadManager>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ThreadManager, default_delete<ThreadManager>>) {
        unique_ptr::<ThreadManager, default_delete<ThreadManager>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeObjectTemplate, __tree_node_destructor<allocator<TreeNodeObjectTemplate>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeObjectTemplate, __tree_node_destructor<allocator<TreeNodeObjectTemplate>>>,
    ) {
        <unique_ptr_2<TreeNodeObjectTemplate, __tree_node_destructor<allocator<TreeNodeObjectTemplate>>>>::destroy(
            &*this,
        )
    }
}

rt::leads!(unique_ptr_2<TreeNodeObjectTemplate, __tree_node_destructor<allocator<TreeNodeObjectTemplate>>> => TreeNodeObjectTemplate, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<TreeNodePerFamilyRunReports, __tree_node_destructor<allocator<TreeNodePerFamilyRunReports>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodePerFamilyRunReports,
            __tree_node_destructor<allocator<TreeNodePerFamilyRunReports>>,
        >,
    ) {
        <unique_ptr_2<TreeNodePerFamilyRunReports, __tree_node_destructor<allocator<TreeNodePerFamilyRunReports>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodePerFamilyRunReports, __tree_node_destructor<allocator<TreeNodePerFamilyRunReports>>> => TreeNodePerFamilyRunReports, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeCounterStat, __tree_node_destructor<allocator<TreeNodeCounterStat>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeCounterStat, __tree_node_destructor<allocator<TreeNodeCounterStat>>>,
    ) {
        <unique_ptr_2<TreeNodeCounterStat, __tree_node_destructor<allocator<TreeNodeCounterStat>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeCounterStat, __tree_node_destructor<allocator<TreeNodeCounterStat>>> => TreeNodeCounterStat, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeCounter, TreeDeleterCounter> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeCounter, TreeDeleterCounter>) {
        <unique_ptr_2<TreeNodeCounter, TreeDeleterCounter>>::destroy(&*this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeCounter, __tree_node_destructor<allocator<TreeNodeCounter>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeCounter, __tree_node_destructor<allocator<TreeNodeCounter>>>) {
        <unique_ptr_2<TreeNodeCounter, __tree_node_destructor<allocator<TreeNodeCounter>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeCounter, __tree_node_destructor<allocator<TreeNodeCounter>>> => TreeNodeCounter, |this| this.arrow());

impl rt::Destroy for unique_ptr<TupleThreadStructFnFunction, default_delete<TupleThreadStructFnFunction>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TupleThreadStructFnFunction, default_delete<TupleThreadStructFnFunction>>) {
        unique_ptr::<TupleThreadStructFnFunction, default_delete<TupleThreadStructFnFunction>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

#[inline]
pub unsafe fn make_unique_fast_api_benchmark_fast_call_to_empty_callback_benchmark() -> unique_ptr<
    FastApiBenchmarkFastCallToEmptyCallbackBenchmark,
    default_delete<FastApiBenchmarkFastCallToEmptyCallbackBenchmark>,
> {
    let p = rt::operator_new(size_of::<FastApiBenchmarkFastCallToEmptyCallbackBenchmark>())
        .cast::<FastApiBenchmarkFastCallToEmptyCallbackBenchmark>();
    p.construct();
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_fast_api_benchmark_fast_one_byte_string_benchmark()
-> unique_ptr<FastApiBenchmarkFastOneByteStringBenchmark, default_delete<FastApiBenchmarkFastOneByteStringBenchmark>> {
    let p = rt::operator_new(size_of::<FastApiBenchmarkFastOneByteStringBenchmark>())
        .cast::<FastApiBenchmarkFastOneByteStringBenchmark>();
    p.construct();
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_fast_api_benchmark_fast_string_value_view_benchmark() -> unique_ptr<
    FastApiBenchmarkFastStringValueViewBenchmark,
    default_delete<FastApiBenchmarkFastStringValueViewBenchmark>,
> {
    let p = rt::operator_new(size_of::<FastApiBenchmarkFastStringValueViewBenchmark>())
        .cast::<FastApiBenchmarkFastStringValueViewBenchmark>();
    p.construct();
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_fast_api_benchmark_regular_call_to_empty_callback_benchmark() -> unique_ptr<
    FastApiBenchmarkRegularCallToEmptyCallbackBenchmark,
    default_delete<FastApiBenchmarkRegularCallToEmptyCallbackBenchmark>,
> {
    let p = rt::operator_new(size_of::<FastApiBenchmarkRegularCallToEmptyCallbackBenchmark>())
        .cast::<FastApiBenchmarkRegularCallToEmptyCallbackBenchmark>();
    p.construct();
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_fast_api_benchmark_regular_string_benchmark()
-> unique_ptr<FastApiBenchmarkRegularStringBenchmark, default_delete<FastApiBenchmarkRegularStringBenchmark>> {
    let p = rt::operator_new(size_of::<FastApiBenchmarkRegularStringBenchmark>())
        .cast::<FastApiBenchmarkRegularStringBenchmark>();
    p.construct();
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_managed_bindings_accessor_returning_smi_benchmark() -> unique_ptr<
    ManagedBindingsAccessorReturningSmiBenchmark,
    default_delete<ManagedBindingsAccessorReturningSmiBenchmark>,
> {
    let p = rt::operator_new(size_of::<ManagedBindingsAccessorReturningSmiBenchmark>())
        .cast::<ManagedBindingsAccessorReturningSmiBenchmark>();
    p.construct();
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_managed_bindings_accessor_returning_wrapper_benchmark() -> unique_ptr<
    ManagedBindingsAccessorReturningWrapperBenchmark,
    default_delete<ManagedBindingsAccessorReturningWrapperBenchmark>,
> {
    let p = rt::operator_new(size_of::<ManagedBindingsAccessorReturningWrapperBenchmark>())
        .cast::<ManagedBindingsAccessorReturningWrapperBenchmark>();
    p.construct();
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_unmanaged_bindings_accessor_returning_smi_benchmark() -> unique_ptr<
    UnmanagedBindingsAccessorReturningSmiBenchmark,
    default_delete<UnmanagedBindingsAccessorReturningSmiBenchmark>,
> {
    let p = rt::operator_new(size_of::<UnmanagedBindingsAccessorReturningSmiBenchmark>())
        .cast::<UnmanagedBindingsAccessorReturningSmiBenchmark>();
    p.construct();
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_unmanaged_bindings_accessor_returning_wrapper_benchmark() -> unique_ptr<
    UnmanagedBindingsAccessorReturningWrapperBenchmark,
    default_delete<UnmanagedBindingsAccessorReturningWrapperBenchmark>,
> {
    let p = rt::operator_new(size_of::<UnmanagedBindingsAccessorReturningWrapperBenchmark>())
        .cast::<UnmanagedBindingsAccessorReturningWrapperBenchmark>();
    p.construct();
    unique_ptr::with_ptr(p)
}
