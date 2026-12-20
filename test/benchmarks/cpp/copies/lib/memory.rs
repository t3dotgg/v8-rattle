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

use crate::lib::algorithm::{__rewrap_iter, __unwrap_iter, __unwrap_iter_impl, __unwrap_range_2};
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{
    AllocatorDestroyRangeReverseBenchmarkReporterRun, UniquePtrBenchmark, UniquePtrBenchmarkReporter,
    UniquePtrFastApiBenchmarkFastCallToEmptyCallbackBenchmark, UniquePtrFastApiBenchmarkFastOneByteStringBenchmark,
    UniquePtrFastApiBenchmarkFastStringValueViewBenchmark,
    UniquePtrFastApiBenchmarkRegularCallToEmptyCallbackBenchmark, UniquePtrFastApiBenchmarkRegularStringBenchmark,
    UniquePtrFunctionBenchmark, UniquePtrI32ValueTypeTreeNodePerFamilyRunReports,
    UniquePtrManagedBindingsAccessorReturningSmiBenchmark, UniquePtrManagedBindingsAccessorReturningWrapperBenchmark,
    UniquePtrStringValueTypeTreeNodeCounter, UniquePtrStringValueTypeTreeNodeCounterStat,
    UniquePtrStringValueTypeTreeNodeI8Counter, UniquePtrThreadManager, UniquePtrThreadRunnerBase,
    UniquePtrThreadRunnerDefault, UniquePtrThreadStructUniquePtrTupleFnFunction,
    UniquePtrUnmanagedBindingsAccessorReturningSmiBenchmark,
    UniquePtrUnmanagedBindingsAccessorReturningWrapperBenchmark, UniquePtrWrapperTypeInfo, allocator, allocator_traits,
    construct_at, default_delete,
};
use crate::lib::string::basic_string;
use crate::lib::tree::{TreeTreeDeleterCounter, __tree_node};
use crate::lib::tuple::TupleFnFunction;
use crate::lib::utility::{PairStringBasicStringConstCounter, __exception_guard_noexceptions, __make_exception_guard};
use crate::lib::vector::VectorF64Allocator;
use crate::opaque::ValueTypeCounter;
use crate::test_::benchmarks::cpp::bindings::{
    ManagedBindingsAccessorReturningSmiBenchmark, ManagedBindingsAccessorReturningSmiBenchmarkVtable,
    ManagedBindingsAccessorReturningWrapperBenchmark, ManagedBindingsAccessorReturningWrapperBenchmarkVtable,
    UnmanagedBindingsAccessorReturningSmiBenchmark, UnmanagedBindingsAccessorReturningSmiBenchmarkVtable,
    UnmanagedBindingsAccessorReturningWrapperBenchmark, UnmanagedBindingsAccessorReturningWrapperBenchmarkVtable,
};
use crate::test_::benchmarks::cpp::fast_api::{
    FastApiBenchmarkFastCallToEmptyCallbackBenchmark, FastApiBenchmarkFastCallToEmptyCallbackBenchmarkVtable,
    FastApiBenchmarkFastOneByteStringBenchmark, FastApiBenchmarkFastOneByteStringBenchmarkVtable,
    FastApiBenchmarkFastStringValueViewBenchmark, FastApiBenchmarkFastStringValueViewBenchmarkVtable,
    FastApiBenchmarkRegularCallToEmptyCallbackBenchmark, FastApiBenchmarkRegularCallToEmptyCallbackBenchmarkVtable,
    FastApiBenchmarkRegularStringBenchmark, FastApiBenchmarkRegularStringBenchmarkVtable,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::benchmark_api::{
    Benchmark, BenchmarkVtable, FunctionBenchmark, FunctionBenchmarkVtable, ThreadRunnerBase, ThreadRunnerBaseVtable,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::counter::Counter;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::{
    BenchmarkReporter, BenchmarkReporterRun, BenchmarkReporterVtable, PerFamilyRunReports,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::{StatisticUnit, Statistics};
use crate::third_party::google_benchmark_chrome::src::src::benchmark_api_internal::BenchmarkInstance;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_runner::{
    BenchmarkRunner, ThreadRunnerDefault, ThreadRunnerDefaultVtable,
};
use crate::third_party::google_benchmark_chrome::src::src::perf_counters::PerfCountersMeasurement;

impl allocator_traits<allocator<f64>> {
    #[inline]
    pub unsafe fn construct_f64(p1: allocator<f64>, __p: *mut f64, __args: *const Counter) {
        __construct_at_f64(__p, __args);
    }
}

// construct_at

#[inline]
pub unsafe fn construct_at_benchmark_runner(
    __location: *mut BenchmarkRunner,
    b_: *const BenchmarkInstance,
    pcm_: *mut PerfCountersMeasurement,
    reports_for_family: *mut PerFamilyRunReports,
) -> *mut BenchmarkRunner {
    BenchmarkRunner::construct(__location, b_, pcm_, reports_for_family);
    __location
}

#[inline]
pub unsafe fn construct_at_statistics(
    __location: *mut Statistics,
    name: *const basic_string<i8>,
    compute: Option<unsafe fn(*const VectorF64Allocator) -> f64>,
    unit: StatisticUnit,
) -> *mut Statistics {
    Statistics::construct(__location, name, compute, unit);
    __location
}

#[inline]
pub unsafe fn __construct_at_benchmark_runner(
    __location: *mut BenchmarkRunner,
    __args: *const BenchmarkInstance,
    __args_3: *mut PerfCountersMeasurement,
    __args_4: *mut PerFamilyRunReports,
) -> *mut BenchmarkRunner {
    construct_at_benchmark_runner(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_statistics(
    __location: *mut Statistics,
    __args: *const basic_string<i8>,
    __args_3: Option<unsafe fn(*const VectorF64Allocator) -> f64>,
    __args_4: StatisticUnit,
) -> *mut Statistics {
    construct_at_statistics(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_f64(__location: *mut f64, __args: *const Counter) -> *mut f64 {
    construct_at::<f64>(__location, *Counter::to_f64(__args))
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
    let mut guard = rt::room!(__exception_guard_noexceptions<AllocatorDestroyRangeReverseBenchmarkReporterRun>);
    __make_exception_guard::<
        __exception_guard_noexceptions<AllocatorDestroyRangeReverseBenchmarkReporterRun>,
        AllocatorDestroyRangeReverseBenchmarkReporterRun,
    >(
        &raw mut guard,
        AllocatorDestroyRangeReverseBenchmarkReporterRun::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<BenchmarkReporterRun>>::construct_allocator_ref_7(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<AllocatorDestroyRangeReverseBenchmarkReporterRun>::__complete(&raw mut guard);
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

impl default_delete<FastApiBenchmarkFastCallToEmptyCallbackBenchmark> {
    #[inline]
    pub unsafe fn call_fast_api_benchmark_fast_call_to_empty_callback_benchmark(
        self,
        __ptr: *mut FastApiBenchmarkFastCallToEmptyCallbackBenchmark,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const FastApiBenchmarkFastCallToEmptyCallbackBenchmarkVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<FastApiBenchmarkFastOneByteStringBenchmark> {
    #[inline]
    pub unsafe fn call_fast_api_benchmark_fast_one_byte_string_benchmark(
        self,
        __ptr: *mut FastApiBenchmarkFastOneByteStringBenchmark,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const FastApiBenchmarkFastOneByteStringBenchmarkVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<FastApiBenchmarkFastStringValueViewBenchmark> {
    #[inline]
    pub unsafe fn call_fast_api_benchmark_fast_string_value_view_benchmark(
        self,
        __ptr: *mut FastApiBenchmarkFastStringValueViewBenchmark,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const FastApiBenchmarkFastStringValueViewBenchmarkVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<FastApiBenchmarkRegularCallToEmptyCallbackBenchmark> {
    #[inline]
    pub unsafe fn call_fast_api_benchmark_regular_call_to_empty_callback_benchmark(
        self,
        __ptr: *mut FastApiBenchmarkRegularCallToEmptyCallbackBenchmark,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const FastApiBenchmarkRegularCallToEmptyCallbackBenchmarkVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<FastApiBenchmarkRegularStringBenchmark> {
    #[inline]
    pub unsafe fn call_fast_api_benchmark_regular_string_benchmark(
        self,
        __ptr: *mut FastApiBenchmarkRegularStringBenchmark,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const FastApiBenchmarkRegularStringBenchmarkVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ManagedBindingsAccessorReturningSmiBenchmark> {
    #[inline]
    pub unsafe fn call_managed_bindings_accessor_returning_smi_benchmark(
        self,
        __ptr: *mut ManagedBindingsAccessorReturningSmiBenchmark,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ManagedBindingsAccessorReturningSmiBenchmarkVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ManagedBindingsAccessorReturningWrapperBenchmark> {
    #[inline]
    pub unsafe fn call_managed_bindings_accessor_returning_wrapper_benchmark(
        self,
        __ptr: *mut ManagedBindingsAccessorReturningWrapperBenchmark,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ManagedBindingsAccessorReturningWrapperBenchmarkVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<UnmanagedBindingsAccessorReturningSmiBenchmark> {
    #[inline]
    pub unsafe fn call_unmanaged_bindings_accessor_returning_smi_benchmark(
        self,
        __ptr: *mut UnmanagedBindingsAccessorReturningSmiBenchmark,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const UnmanagedBindingsAccessorReturningSmiBenchmarkVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<UnmanagedBindingsAccessorReturningWrapperBenchmark> {
    #[inline]
    pub unsafe fn call_unmanaged_bindings_accessor_returning_wrapper_benchmark(
        self,
        __ptr: *mut UnmanagedBindingsAccessorReturningWrapperBenchmark,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const UnmanagedBindingsAccessorReturningWrapperBenchmarkVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<Benchmark> {
    #[inline]
    pub unsafe fn call_benchmark(self, __ptr: *mut Benchmark) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const BenchmarkVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<BenchmarkReporter> {
    #[inline]
    pub unsafe fn call_benchmark_reporter(self, __ptr: *mut BenchmarkReporter) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const BenchmarkReporterVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ThreadRunnerBase> {
    #[inline]
    pub unsafe fn call_thread_runner_base(self, __ptr: *mut ThreadRunnerBase) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ThreadRunnerBaseVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ThreadRunnerDefault> {
    #[inline]
    pub unsafe fn call_thread_runner_default(self, __ptr: *mut ThreadRunnerDefault) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ThreadRunnerDefaultVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<FunctionBenchmark> {
    #[inline]
    pub unsafe fn call_function_benchmark(self, __ptr: *mut FunctionBenchmark) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const FunctionBenchmarkVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TupleFnFunction> {
    #[inline]
    pub unsafe fn call_thread_struct_unique_ptr_tuple(self, __ptr: *mut TupleFnFunction) {
        if !__ptr.is_null() {
            TupleFnFunction::destroy_thread_struct(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl UniquePtrStringValueTypeTreeNodeI8Counter {
    #[inline]
    pub unsafe fn destroy_i8(this: *mut Self) {
        Self::reset_string___value_type___tree_node(
            this,
            std::ptr::null_mut::<__tree_node<ValueTypeCounter, PairStringBasicStringConstCounter>>(),
        );
    }

    #[inline]
    pub unsafe fn reset_string___value_type___tree_node(
        this: *mut Self,
        __p: *mut __tree_node<ValueTypeCounter, PairStringBasicStringConstCounter>,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            TreeTreeDeleterCounter::call_value_type___tree_node_ptr_5(&raw mut (*this).__deleter, tmp);
        }
    }
}

impl UniquePtrThreadStructUniquePtrTupleFnFunction {
    #[inline]
    pub unsafe fn destroy_fn(this: *mut Self) {
        Self::reset_thread_struct_unique_ptr_tuple(this, std::ptr::null_mut::<TupleFnFunction>());
    }

    #[inline]
    pub unsafe fn reset_thread_struct_unique_ptr_tuple(this: *mut Self, __p: *mut TupleFnFunction) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TupleFnFunction> { _empty: 0, _of: std::marker::PhantomData }
                .call_thread_struct_unique_ptr_tuple(tmp);
        }
    }
}

impl UniquePtrFastApiBenchmarkFastCallToEmptyCallbackBenchmark {
    #[inline]
    pub unsafe fn reset_fast_api_benchmark_fast_call_to_empty_callback_benchmark(
        this: *mut Self,
        __p: *mut FastApiBenchmarkFastCallToEmptyCallbackBenchmark,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<FastApiBenchmarkFastCallToEmptyCallbackBenchmark> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_fast_api_benchmark_fast_call_to_empty_callback_benchmark(tmp);
        }
    }
}

impl UniquePtrFastApiBenchmarkFastOneByteStringBenchmark {
    #[inline]
    pub unsafe fn reset_fast_api_benchmark_fast_one_byte_string_benchmark(
        this: *mut Self,
        __p: *mut FastApiBenchmarkFastOneByteStringBenchmark,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<FastApiBenchmarkFastOneByteStringBenchmark> { _empty: 0, _of: std::marker::PhantomData }
                .call_fast_api_benchmark_fast_one_byte_string_benchmark(tmp);
        }
    }
}

impl UniquePtrFastApiBenchmarkFastStringValueViewBenchmark {
    #[inline]
    pub unsafe fn reset_fast_api_benchmark_fast_string_value_view_benchmark(
        this: *mut Self,
        __p: *mut FastApiBenchmarkFastStringValueViewBenchmark,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<FastApiBenchmarkFastStringValueViewBenchmark> { _empty: 0, _of: std::marker::PhantomData }
                .call_fast_api_benchmark_fast_string_value_view_benchmark(tmp);
        }
    }
}

impl UniquePtrFastApiBenchmarkRegularCallToEmptyCallbackBenchmark {
    #[inline]
    pub unsafe fn reset_fast_api_benchmark_regular_call_to_empty_callback_benchmark(
        this: *mut Self,
        __p: *mut FastApiBenchmarkRegularCallToEmptyCallbackBenchmark,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<FastApiBenchmarkRegularCallToEmptyCallbackBenchmark> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_fast_api_benchmark_regular_call_to_empty_callback_benchmark(tmp);
        }
    }
}

impl UniquePtrFastApiBenchmarkRegularStringBenchmark {
    #[inline]
    pub unsafe fn reset_fast_api_benchmark_regular_string_benchmark(
        this: *mut Self,
        __p: *mut FastApiBenchmarkRegularStringBenchmark,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<FastApiBenchmarkRegularStringBenchmark> { _empty: 0, _of: std::marker::PhantomData }
                .call_fast_api_benchmark_regular_string_benchmark(tmp);
        }
    }
}

impl UniquePtrManagedBindingsAccessorReturningSmiBenchmark {
    #[inline]
    pub unsafe fn reset_managed_bindings_accessor_returning_smi_benchmark(
        this: *mut Self,
        __p: *mut ManagedBindingsAccessorReturningSmiBenchmark,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ManagedBindingsAccessorReturningSmiBenchmark> { _empty: 0, _of: std::marker::PhantomData }
                .call_managed_bindings_accessor_returning_smi_benchmark(tmp);
        }
    }
}

impl UniquePtrManagedBindingsAccessorReturningWrapperBenchmark {
    #[inline]
    pub unsafe fn reset_managed_bindings_accessor_returning_wrapper_benchmark(
        this: *mut Self,
        __p: *mut ManagedBindingsAccessorReturningWrapperBenchmark,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ManagedBindingsAccessorReturningWrapperBenchmark> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_managed_bindings_accessor_returning_wrapper_benchmark(tmp);
        }
    }
}

impl UniquePtrUnmanagedBindingsAccessorReturningSmiBenchmark {
    #[inline]
    pub unsafe fn reset_unmanaged_bindings_accessor_returning_smi_benchmark(
        this: *mut Self,
        __p: *mut UnmanagedBindingsAccessorReturningSmiBenchmark,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<UnmanagedBindingsAccessorReturningSmiBenchmark> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_unmanaged_bindings_accessor_returning_smi_benchmark(tmp);
        }
    }
}

impl UniquePtrUnmanagedBindingsAccessorReturningWrapperBenchmark {
    #[inline]
    pub unsafe fn reset_unmanaged_bindings_accessor_returning_wrapper_benchmark(
        this: *mut Self,
        __p: *mut UnmanagedBindingsAccessorReturningWrapperBenchmark,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<UnmanagedBindingsAccessorReturningWrapperBenchmark> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_unmanaged_bindings_accessor_returning_wrapper_benchmark(tmp);
        }
    }
}

impl UniquePtrBenchmark {
    #[inline]
    pub unsafe fn reset_benchmark(this: *mut Self, __p: *mut Benchmark) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<Benchmark> { _empty: 0, _of: std::marker::PhantomData }.call_benchmark(tmp);
        }
    }
}

impl UniquePtrBenchmarkReporter {
    #[inline]
    pub unsafe fn reset_benchmark_reporter(this: *mut Self, __p: *mut BenchmarkReporter) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<BenchmarkReporter> { _empty: 0, _of: std::marker::PhantomData }
                .call_benchmark_reporter(tmp);
        }
    }
}

impl UniquePtrThreadRunnerBase {
    #[inline]
    pub unsafe fn reset_thread_runner_base(this: *mut Self, __p: *mut ThreadRunnerBase) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ThreadRunnerBase> { _empty: 0, _of: std::marker::PhantomData }
                .call_thread_runner_base(tmp);
        }
    }
}

impl UniquePtrThreadRunnerDefault {
    #[inline]
    pub unsafe fn reset_thread_runner_default(this: *mut Self, __p: *mut ThreadRunnerDefault) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ThreadRunnerDefault> { _empty: 0, _of: std::marker::PhantomData }
                .call_thread_runner_default(tmp);
        }
    }
}

impl UniquePtrFunctionBenchmark {
    #[inline]
    pub unsafe fn reset_function_benchmark(this: *mut Self, __p: *mut FunctionBenchmark) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<FunctionBenchmark> { _empty: 0, _of: std::marker::PhantomData }
                .call_function_benchmark(tmp);
        }
    }
}

impl rt::Destroy for UniquePtrFastApiBenchmarkFastCallToEmptyCallbackBenchmark {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrFastApiBenchmarkFastCallToEmptyCallbackBenchmark) {
        UniquePtrFastApiBenchmarkFastCallToEmptyCallbackBenchmark::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrFastApiBenchmarkFastOneByteStringBenchmark {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrFastApiBenchmarkFastOneByteStringBenchmark) {
        UniquePtrFastApiBenchmarkFastOneByteStringBenchmark::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrFastApiBenchmarkFastStringValueViewBenchmark {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrFastApiBenchmarkFastStringValueViewBenchmark) {
        UniquePtrFastApiBenchmarkFastStringValueViewBenchmark::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrFastApiBenchmarkRegularCallToEmptyCallbackBenchmark {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrFastApiBenchmarkRegularCallToEmptyCallbackBenchmark) {
        UniquePtrFastApiBenchmarkRegularCallToEmptyCallbackBenchmark::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrFastApiBenchmarkRegularStringBenchmark {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrFastApiBenchmarkRegularStringBenchmark) {
        UniquePtrFastApiBenchmarkRegularStringBenchmark::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrManagedBindingsAccessorReturningSmiBenchmark {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrManagedBindingsAccessorReturningSmiBenchmark) {
        UniquePtrManagedBindingsAccessorReturningSmiBenchmark::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrManagedBindingsAccessorReturningWrapperBenchmark {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrManagedBindingsAccessorReturningWrapperBenchmark) {
        UniquePtrManagedBindingsAccessorReturningWrapperBenchmark::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrUnmanagedBindingsAccessorReturningSmiBenchmark {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUnmanagedBindingsAccessorReturningSmiBenchmark) {
        UniquePtrUnmanagedBindingsAccessorReturningSmiBenchmark::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrUnmanagedBindingsAccessorReturningWrapperBenchmark {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUnmanagedBindingsAccessorReturningWrapperBenchmark) {
        UniquePtrUnmanagedBindingsAccessorReturningWrapperBenchmark::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrBenchmark {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBenchmark) { UniquePtrBenchmark::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrBenchmarkReporter {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBenchmarkReporter) { UniquePtrBenchmarkReporter::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrThreadRunnerDefault {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrThreadRunnerDefault) {
        UniquePtrThreadRunnerDefault::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrFunctionBenchmark {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrFunctionBenchmark) { UniquePtrFunctionBenchmark::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrThreadManager {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrThreadManager) { UniquePtrThreadManager::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrWrapperTypeInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWrapperTypeInfo) { UniquePtrWrapperTypeInfo::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrI32ValueTypeTreeNodePerFamilyRunReports {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32ValueTypeTreeNodePerFamilyRunReports) {
        UniquePtrI32ValueTypeTreeNodePerFamilyRunReports::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrStringValueTypeTreeNodeCounterStat {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringValueTypeTreeNodeCounterStat) {
        UniquePtrStringValueTypeTreeNodeCounterStat::destroy_15(this)
    }
}

impl rt::Destroy for UniquePtrStringValueTypeTreeNodeI8Counter {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringValueTypeTreeNodeI8Counter) {
        UniquePtrStringValueTypeTreeNodeI8Counter::destroy_i8(this)
    }
}

impl rt::Destroy for UniquePtrStringValueTypeTreeNodeCounter {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringValueTypeTreeNodeCounter) {
        UniquePtrStringValueTypeTreeNodeCounter::destroy_20(this)
    }
}

impl rt::Destroy for UniquePtrThreadStructUniquePtrTupleFnFunction {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrThreadStructUniquePtrTupleFnFunction) {
        UniquePtrThreadStructUniquePtrTupleFnFunction::destroy_fn(this)
    }
}

#[inline]
pub unsafe fn make_unique(num_threads: i32) -> UniquePtrThreadRunnerDefault {
    let p = rt::operator_new(size_of::<ThreadRunnerDefault>()) as *mut ThreadRunnerDefault;
    ThreadRunnerDefault::construct(p, num_threads);
    UniquePtrThreadRunnerDefault::with_p(p)
}
