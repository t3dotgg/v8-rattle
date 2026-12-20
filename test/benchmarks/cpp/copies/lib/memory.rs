// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocator_traits.h, third_party/libc++/src/include/__memory/assume_aligned.h, third_party/libc++/src/include/__memory/construct_at.h, third_party/libc++/src/include/__memory/uninitialized_algorithms.h, third_party/libc++/src/include/__memory/unique_ptr.h

use crate::lib::memory;
use crate::lib::algorithm::{__rewrap_iter, __unwrap_iter, __unwrap_iter_impl, __unwrap_range_2};
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{
    AllocatorDestroyRangeReverse, allocator, allocator_traits, default_delete, unique_ptr, unique_ptr_2,
};
use crate::lib::tree::{
    TreeDeleterCounter, TreeNodeCounter, TreeNodeCounterStat, TreeNodeObjectTemplate, TreeNodePerFamilyRunReports,
    __tree_node_destructor,
};
use crate::lib::tuple::TupleThreadStructFnFunction;
use crate::lib::utility::{__exception_guard_noexceptions, __make_exception_guard};
use crate::test_::benchmarks::cpp::bindings::{
    ManagedBindingsAccessorReturningSmiBenchmark, ManagedBindingsAccessorReturningWrapperBenchmark,
    UnmanagedBindingsAccessorReturningSmiBenchmark, UnmanagedBindingsAccessorReturningWrapperBenchmark,
};
use crate::test_::benchmarks::cpp::fast_api::{
    FastApiBenchmarkFastCallToEmptyCallbackBenchmark, FastApiBenchmarkFastOneByteStringBenchmark,
    FastApiBenchmarkFastStringValueViewBenchmark, FastApiBenchmarkRegularCallToEmptyCallbackBenchmark,
    FastApiBenchmarkRegularStringBenchmark,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::benchmark_api::{Benchmark, FunctionBenchmark};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::counter::Counter;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::{
    BenchmarkReporter, BenchmarkReporterRun, PerFamilyRunReports,
};
use crate::third_party::google_benchmark_chrome::src::src::benchmark_api_internal::BenchmarkInstance;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_runner::{BenchmarkRunner, ThreadRunnerDefault};
use crate::third_party::google_benchmark_chrome::src::src::perf_counters::PerfCountersMeasurement;
use crate::third_party::google_benchmark_chrome::src::src::thread_manager::ThreadManager;

impl allocator_traits<allocator<f64>> {
    #[inline]
    pub unsafe fn construct_f64_allocator(p1: allocator<f64>, __p: *mut f64, __args: *const Counter) {
        __construct_at_f64(__p, __args);
    }
}

// construct_at

#[inline]
pub unsafe fn construct_at(
    __location: *mut BenchmarkRunner,
    b_: *const BenchmarkInstance,
    pcm_: *mut PerfCountersMeasurement,
    reports_for_family: *mut PerFamilyRunReports,
) -> *mut BenchmarkRunner {
    BenchmarkRunner::construct(__location, b_, pcm_, reports_for_family);
    __location
}

#[inline]
pub unsafe fn __construct_at_benchmark_runner(
    __location: *mut BenchmarkRunner,
    __args: *const BenchmarkInstance,
    __args_2: *mut PerfCountersMeasurement,
    __args_3: *mut PerFamilyRunReports,
) -> *mut BenchmarkRunner {
    construct_at(__location, __args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __construct_at_f64(__location: *mut f64, __args: *const Counter) -> *mut f64 {
    memory::construct_at::<f64>(__location, *Counter::to_f64(__args))
}

/// Copy-construct [__first1, __last1) in [__first2, __first2 + N), where N is distance(__first1, __last1).
///
/// The caller has to ensure that __first2 can hold at least N uninitialized elements. If an exception is thrown the
/// already copied elements are destroyed in reverse order of their construction.
#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl(
    __alloc: *mut allocator<BenchmarkReporterRun>,
    mut __first1: *mut BenchmarkReporterRun,
    __last1: *mut BenchmarkReporterRun,
    mut __first2: *mut BenchmarkReporterRun,
) -> *mut BenchmarkReporterRun {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(
        __exception_guard_noexceptions<
            AllocatorDestroyRangeReverse<allocator<BenchmarkReporterRun>, *mut BenchmarkReporterRun>,
        >
    );
    __make_exception_guard::<
        __exception_guard_noexceptions<
            AllocatorDestroyRangeReverse<allocator<BenchmarkReporterRun>, *mut BenchmarkReporterRun>,
        >,
        AllocatorDestroyRangeReverse<allocator<BenchmarkReporterRun>, *mut BenchmarkReporterRun>,
    >(
        &raw mut guard,
        AllocatorDestroyRangeReverse::<allocator<BenchmarkReporterRun>, *mut BenchmarkReporterRun>::new(
            __alloc,
            &raw mut destruct_first,
            &raw mut __first2,
        ),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<BenchmarkReporterRun>>::construct_allocator_11(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<
        AllocatorDestroyRangeReverse<allocator<BenchmarkReporterRun>, *mut BenchmarkReporterRun>,
    >::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy(
    __alloc: *mut allocator<BenchmarkReporterRun>,
    __first1: __wrap_iter<*mut BenchmarkReporterRun>,
    __last1: __wrap_iter<*mut BenchmarkReporterRun>,
    __first2: *mut BenchmarkReporterRun,
) -> *mut BenchmarkReporterRun {
    let unwrapped_range = __unwrap_range_2::<
        __wrap_iter<*mut BenchmarkReporterRun>,
        *mut BenchmarkReporterRun,
        __unwrap_iter_impl<__wrap_iter<*mut BenchmarkReporterRun>>,
    >(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter::<*mut BenchmarkReporterRun>(__first2),
    );
    __rewrap_iter::<*mut BenchmarkReporterRun, *mut BenchmarkReporterRun, __unwrap_iter_impl<*mut BenchmarkReporterRun>>(
        __first2, result,
    )
}

impl default_delete<TupleThreadStructFnFunction> {
    #[inline]
    pub unsafe fn call_thread_struct_unique_ptr(self, __ptr: *mut TupleThreadStructFnFunction) {
        if !__ptr.is_null() {
            TupleThreadStructFnFunction::destroy_fn_function(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl unique_ptr_2<TreeNodeCounter, TreeDeleterCounter> {
    #[inline]
    pub unsafe fn destroy_i8(this: *mut Self) {
        Self::reset_string_value_type_value_type(this, std::ptr::null_mut::<TreeNodeCounter>());
    }

    #[inline]
    pub unsafe fn reset_string_value_type_value_type(this: *mut Self, __p: *mut TreeNodeCounter) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            TreeDeleterCounter::call_value_type_2(&raw mut (*this).__deleter, tmp);
        }
    }
}

impl unique_ptr<TupleThreadStructFnFunction, default_delete<TupleThreadStructFnFunction>> {
    #[inline]
    pub unsafe fn destroy_thread_struct_unique_ptr(this: *mut Self) {
        Self::reset_thread_struct_unique_ptr(this, std::ptr::null_mut::<TupleThreadStructFnFunction>());
    }

    #[inline]
    pub unsafe fn reset_thread_struct_unique_ptr(this: *mut Self, __p: *mut TupleThreadStructFnFunction) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TupleThreadStructFnFunction> { _empty: 0, _of: std::marker::PhantomData }
                .call_thread_struct_unique_ptr(tmp);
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
        >::destroy::<(), (), ()>(this)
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
        >::destroy::<(), (), ()>(this)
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
        >::destroy::<(), (), ()>(this)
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
        >::destroy::<(), (), ()>(this)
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
        unique_ptr::<FastApiBenchmarkRegularStringBenchmark, default_delete<FastApiBenchmarkRegularStringBenchmark>>::destroy::<(), (), ()>(this)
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
        >::destroy::<(), (), ()>(this)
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
        >::destroy::<(), (), ()>(this)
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
        >::destroy::<(), (), ()>(this)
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
        >::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<Benchmark, default_delete<Benchmark>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Benchmark, default_delete<Benchmark>>) {
        unique_ptr::<Benchmark, default_delete<Benchmark>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<BenchmarkReporter, default_delete<BenchmarkReporter>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<BenchmarkReporter, default_delete<BenchmarkReporter>>) {
        unique_ptr::<BenchmarkReporter, default_delete<BenchmarkReporter>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<ThreadRunnerDefault, default_delete<ThreadRunnerDefault>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ThreadRunnerDefault, default_delete<ThreadRunnerDefault>>) {
        unique_ptr::<ThreadRunnerDefault, default_delete<ThreadRunnerDefault>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<FunctionBenchmark, default_delete<FunctionBenchmark>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<FunctionBenchmark, default_delete<FunctionBenchmark>>) {
        unique_ptr::<FunctionBenchmark, default_delete<FunctionBenchmark>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<ThreadManager, default_delete<ThreadManager>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ThreadManager, default_delete<ThreadManager>>) {
        unique_ptr::<ThreadManager, default_delete<ThreadManager>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeObjectTemplate, __tree_node_destructor<allocator<TreeNodeObjectTemplate>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeObjectTemplate, __tree_node_destructor<allocator<TreeNodeObjectTemplate>>>,
    ) {
        <unique_ptr_2<TreeNodeObjectTemplate, __tree_node_destructor<allocator<TreeNodeObjectTemplate>>>>::destroy::<()>(
            this,
        )
    }
}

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
        <unique_ptr_2<TreeNodePerFamilyRunReports, __tree_node_destructor<allocator<TreeNodePerFamilyRunReports>>>>::destroy::<()>(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeCounterStat, __tree_node_destructor<allocator<TreeNodeCounterStat>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeCounterStat, __tree_node_destructor<allocator<TreeNodeCounterStat>>>,
    ) {
        <unique_ptr_2<TreeNodeCounterStat, __tree_node_destructor<allocator<TreeNodeCounterStat>>>>::destroy_4(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeCounter, TreeDeleterCounter> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeCounter, TreeDeleterCounter>) {
        <unique_ptr_2<TreeNodeCounter, TreeDeleterCounter>>::destroy_i8(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeCounter, __tree_node_destructor<allocator<TreeNodeCounter>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeCounter, __tree_node_destructor<allocator<TreeNodeCounter>>>) {
        <unique_ptr_2<TreeNodeCounter, __tree_node_destructor<allocator<TreeNodeCounter>>>>::destroy_5(this)
    }
}

impl rt::Destroy for unique_ptr<TupleThreadStructFnFunction, default_delete<TupleThreadStructFnFunction>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TupleThreadStructFnFunction, default_delete<TupleThreadStructFnFunction>>) {
        unique_ptr::<TupleThreadStructFnFunction, default_delete<TupleThreadStructFnFunction>>::destroy_thread_struct_unique_ptr(this)
    }
}
