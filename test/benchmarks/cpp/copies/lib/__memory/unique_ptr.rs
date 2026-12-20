// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/unique_ptr.h

use crate::lib::__memory::allocator::{allocator, allocator_c034, allocator_e322};
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, __Cr_unique_ptr_7dd3_27dd3, unique_ptr_305c, unique_ptr_3582, unique_ptr_41ae,
    unique_ptr_449b, unique_ptr_4e76, unique_ptr_521a, unique_ptr_5e90, unique_ptr_6b7e, unique_ptr_Benchmark,
    unique_ptr_BenchmarkReporter, unique_ptr_FunctionBenchmark, unique_ptr_ThreadManager, unique_ptr_ThreadRunnerBase,
    unique_ptr_ThreadRunnerDefault, unique_ptr_c520, unique_ptr_df48, unique_ptr_ee5c, unique_ptr_f472,
    unique_ptr_f63a, unique_ptr_fd72,
};
use crate::lib::__tree::{__Cr___tree_node_c55ed, __tree_b5b3___tree_deleter, __tree_node_d867, __tree_node_destructor};
use crate::lib::__utility::pair::{pair_6126, pair_const_string_Counter, pair_const_string_CounterStat};
use crate::lib::tuple::tuple_1a69;
use crate::opaque::{__value_type_d5ee, __value_type_string_Counter, __value_type_string_CounterStat};
use crate::test_::benchmarks::cpp::bindings::{
    ManagedBindings_AccessorReturningSmi_Benchmark, ManagedBindings_AccessorReturningSmi_Benchmark_vtable,
    ManagedBindings_AccessorReturningWrapper_Benchmark, ManagedBindings_AccessorReturningWrapper_Benchmark_vtable,
    UnmanagedBindings_AccessorReturningSmi_Benchmark, UnmanagedBindings_AccessorReturningSmi_Benchmark_vtable,
    UnmanagedBindings_AccessorReturningWrapper_Benchmark, UnmanagedBindings_AccessorReturningWrapper_Benchmark_vtable,
};
use crate::test_::benchmarks::cpp::fast_api::{
    FastApiBenchmark_FastCallToEmptyCallback_Benchmark, FastApiBenchmark_FastCallToEmptyCallback_Benchmark_vtable,
    FastApiBenchmark_FastOneByteString_Benchmark, FastApiBenchmark_FastOneByteString_Benchmark_vtable,
    FastApiBenchmark_FastStringValueView_Benchmark, FastApiBenchmark_FastStringValueView_Benchmark_vtable,
    FastApiBenchmark_RegularCallToEmptyCallback_Benchmark,
    FastApiBenchmark_RegularCallToEmptyCallback_Benchmark_vtable, FastApiBenchmark_RegularString_Benchmark,
    FastApiBenchmark_RegularString_Benchmark_vtable,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::benchmark_api::{
    Benchmark, Benchmark_vtable, FunctionBenchmark, FunctionBenchmark_vtable, ThreadRunnerBase, ThreadRunnerBase_vtable,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::{
    BenchmarkReporter, BenchmarkReporter_vtable,
};
use crate::third_party::google_benchmark_chrome::src::src::benchmark_runner::{
    ThreadRunnerDefault, ThreadRunnerDefault_vtable,
};
use crate::third_party::google_benchmark_chrome::src::src::thread_manager::ThreadManager;

impl __Cr_default_delete_b7b17<FastApiBenchmark_FastCallToEmptyCallback_Benchmark> {
    #[inline]
    pub unsafe fn call_FastApiBenchmark_FastCallToEmptyCallback_Benchmark_ptr(
        self,
        __ptr: *mut FastApiBenchmark_FastCallToEmptyCallback_Benchmark,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const FastApiBenchmark_FastCallToEmptyCallback_Benchmark_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<FastApiBenchmark_FastOneByteString_Benchmark> {
    #[inline]
    pub unsafe fn call_FastApiBenchmark_FastOneByteString_Benchmark_ptr(
        self,
        __ptr: *mut FastApiBenchmark_FastOneByteString_Benchmark,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const FastApiBenchmark_FastOneByteString_Benchmark_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<FastApiBenchmark_FastStringValueView_Benchmark> {
    #[inline]
    pub unsafe fn call_FastApiBenchmark_FastStringValueView_Benchmark_ptr(
        self,
        __ptr: *mut FastApiBenchmark_FastStringValueView_Benchmark,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const FastApiBenchmark_FastStringValueView_Benchmark_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<FastApiBenchmark_RegularCallToEmptyCallback_Benchmark> {
    #[inline]
    pub unsafe fn call_FastApiBenchmark_RegularCallToEmptyCallback_Benchmark_ptr(
        self,
        __ptr: *mut FastApiBenchmark_RegularCallToEmptyCallback_Benchmark,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const FastApiBenchmark_RegularCallToEmptyCallback_Benchmark_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<FastApiBenchmark_RegularString_Benchmark> {
    #[inline]
    pub unsafe fn call_FastApiBenchmark_RegularString_Benchmark_ptr(
        self,
        __ptr: *mut FastApiBenchmark_RegularString_Benchmark,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const FastApiBenchmark_RegularString_Benchmark_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ManagedBindings_AccessorReturningSmi_Benchmark> {
    #[inline]
    pub unsafe fn call_ManagedBindings_AccessorReturningSmi_Benchmark_ptr(
        self,
        __ptr: *mut ManagedBindings_AccessorReturningSmi_Benchmark,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ManagedBindings_AccessorReturningSmi_Benchmark_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ManagedBindings_AccessorReturningWrapper_Benchmark> {
    #[inline]
    pub unsafe fn call_ManagedBindings_AccessorReturningWrapper_Benchmark_ptr(
        self,
        __ptr: *mut ManagedBindings_AccessorReturningWrapper_Benchmark,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ManagedBindings_AccessorReturningWrapper_Benchmark_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<UnmanagedBindings_AccessorReturningSmi_Benchmark> {
    #[inline]
    pub unsafe fn call_UnmanagedBindings_AccessorReturningSmi_Benchmark_ptr(
        self,
        __ptr: *mut UnmanagedBindings_AccessorReturningSmi_Benchmark,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const UnmanagedBindings_AccessorReturningSmi_Benchmark_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<UnmanagedBindings_AccessorReturningWrapper_Benchmark> {
    #[inline]
    pub unsafe fn call_UnmanagedBindings_AccessorReturningWrapper_Benchmark_ptr(
        self,
        __ptr: *mut UnmanagedBindings_AccessorReturningWrapper_Benchmark,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const UnmanagedBindings_AccessorReturningWrapper_Benchmark_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<Benchmark> {
    #[inline]
    pub unsafe fn call_Benchmark_ptr(self, __ptr: *mut Benchmark) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Benchmark_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<BenchmarkReporter> {
    #[inline]
    pub unsafe fn call_BenchmarkReporter_ptr(self, __ptr: *mut BenchmarkReporter) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const BenchmarkReporter_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ThreadRunnerBase> {
    #[inline]
    pub unsafe fn call_ThreadRunnerBase_ptr(self, __ptr: *mut ThreadRunnerBase) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ThreadRunnerBase_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ThreadRunnerDefault> {
    #[inline]
    pub unsafe fn call_ThreadRunnerDefault_ptr(self, __ptr: *mut ThreadRunnerDefault) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ThreadRunnerDefault_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<FunctionBenchmark> {
    #[inline]
    pub unsafe fn call_FunctionBenchmark_ptr(self, __ptr: *mut FunctionBenchmark) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const FunctionBenchmark_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ThreadManager> {
    #[inline]
    pub unsafe fn call_ThreadManager_ptr(self, __ptr: *mut ThreadManager) {
        if !__ptr.is_null() {
            ThreadManager::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<tuple_1a69> {
    #[inline]
    pub unsafe fn call_tuple_1a69_ptr(self, __ptr: *mut tuple_1a69) {
        if !__ptr.is_null() {
            tuple_1a69::__Cr_dtor_60f67(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl rt::Destroy for unique_ptr_449b {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_449b) { unique_ptr_449b::__Cr_dtor_082ad(this) }
}

impl rt::Destroy for unique_ptr_6b7e {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_6b7e) { unique_ptr_6b7e::__Cr_dtor_fde24(this) }
}

impl rt::Destroy for unique_ptr_5e90 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_5e90) { unique_ptr_5e90::__Cr_dtor_feef1(this) }
}

impl rt::Destroy for unique_ptr_df48 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_df48) { unique_ptr_df48::__Cr_dtor_49667(this) }
}

impl rt::Destroy for unique_ptr_f472 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_f472) { unique_ptr_f472::__Cr_dtor_ff920(this) }
}

impl rt::Destroy for unique_ptr_ee5c {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ee5c) { unique_ptr_ee5c::__Cr_dtor_81546(this) }
}

impl rt::Destroy for unique_ptr_521a {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_521a) { unique_ptr_521a::__Cr_dtor_ef81d(this) }
}

impl rt::Destroy for unique_ptr_f63a {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_f63a) { unique_ptr_f63a::__Cr_dtor_09360(this) }
}

impl rt::Destroy for unique_ptr_c520 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_c520) { unique_ptr_c520::__Cr_dtor_b79b3(this) }
}

impl rt::Destroy for unique_ptr_Benchmark {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Benchmark) { unique_ptr_Benchmark::__Cr_dtor_ab6dd(this) }
}

impl rt::Destroy for unique_ptr_BenchmarkReporter {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_BenchmarkReporter) { unique_ptr_BenchmarkReporter::__Cr_dtor_73a0d(this) }
}

impl rt::Destroy for unique_ptr_ThreadRunnerDefault {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ThreadRunnerDefault) {
        unique_ptr_ThreadRunnerDefault::__Cr_dtor_84657(this)
    }
}

impl rt::Destroy for unique_ptr_FunctionBenchmark {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_FunctionBenchmark) { unique_ptr_FunctionBenchmark::__Cr_dtor_261e4(this) }
}

impl rt::Destroy for unique_ptr_ThreadManager {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ThreadManager) { unique_ptr_ThreadManager::__Cr_dtor_4f98f(this) }
}

impl rt::Destroy for unique_ptr_305c {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_305c) { unique_ptr_305c::__Cr_dtor_ea130(this) }
}

impl rt::Destroy for unique_ptr_fd72 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_fd72) { unique_ptr_fd72::__Cr_dtor_fdc1d(this) }
}

impl rt::Destroy for __Cr_unique_ptr_7dd3_27dd3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_7dd3_27dd3) { __Cr_unique_ptr_7dd3_27dd3::__Cr_dtor_9960a(this) }
}

impl rt::Destroy for unique_ptr_3582 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_3582) { unique_ptr_3582::__Cr_dtor_12767(this) }
}

impl rt::Destroy for unique_ptr_4e76 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_4e76) { unique_ptr_4e76::__Cr_dtor_c1fd1(this) }
}

impl rt::Destroy for unique_ptr_41ae {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_41ae) { unique_ptr_41ae::__Cr_dtor_b6614(this) }
}

impl unique_ptr_BenchmarkReporter {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_BenchmarkReporter_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_BenchmarkReporter_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_73a0d(this: *mut Self) {
        Self::reset_BenchmarkReporter_ptr(this, std::ptr::null_mut::<BenchmarkReporter>());
    }

    #[inline]
    pub unsafe fn reset_BenchmarkReporter_ptr(this: *mut Self, __p: *mut BenchmarkReporter) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<BenchmarkReporter> { _empty: 0, _of: std::marker::PhantomData }
                .call_BenchmarkReporter_ptr(tmp);
        }
    }
}

impl unique_ptr_449b {
    #[inline]
    pub unsafe fn __Cr_dtor_082ad(this: *mut Self) {
        Self::reset_FastApiBenchmark_FastCallToEmptyCallback_Benchmark_ptr(
            this,
            std::ptr::null_mut::<FastApiBenchmark_FastCallToEmptyCallback_Benchmark>(),
        );
    }

    #[inline]
    pub unsafe fn reset_FastApiBenchmark_FastCallToEmptyCallback_Benchmark_ptr(
        this: *mut Self,
        __p: *mut FastApiBenchmark_FastCallToEmptyCallback_Benchmark,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<FastApiBenchmark_FastCallToEmptyCallback_Benchmark> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_FastApiBenchmark_FastCallToEmptyCallback_Benchmark_ptr(tmp);
        }
    }
}

impl unique_ptr_6b7e {
    #[inline]
    pub unsafe fn __Cr_dtor_fde24(this: *mut Self) {
        Self::reset_FastApiBenchmark_FastOneByteString_Benchmark_ptr(
            this,
            std::ptr::null_mut::<FastApiBenchmark_FastOneByteString_Benchmark>(),
        );
    }

    #[inline]
    pub unsafe fn reset_FastApiBenchmark_FastOneByteString_Benchmark_ptr(
        this: *mut Self,
        __p: *mut FastApiBenchmark_FastOneByteString_Benchmark,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<FastApiBenchmark_FastOneByteString_Benchmark> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_FastApiBenchmark_FastOneByteString_Benchmark_ptr(tmp);
        }
    }
}

impl unique_ptr_5e90 {
    #[inline]
    pub unsafe fn __Cr_dtor_feef1(this: *mut Self) {
        Self::reset_FastApiBenchmark_FastStringValueView_Benchmark_ptr(
            this,
            std::ptr::null_mut::<FastApiBenchmark_FastStringValueView_Benchmark>(),
        );
    }

    #[inline]
    pub unsafe fn reset_FastApiBenchmark_FastStringValueView_Benchmark_ptr(
        this: *mut Self,
        __p: *mut FastApiBenchmark_FastStringValueView_Benchmark,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<FastApiBenchmark_FastStringValueView_Benchmark> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_FastApiBenchmark_FastStringValueView_Benchmark_ptr(tmp);
        }
    }
}

impl unique_ptr_df48 {
    #[inline]
    pub unsafe fn __Cr_dtor_49667(this: *mut Self) {
        Self::reset_FastApiBenchmark_RegularCallToEmptyCallback_Benchmark_ptr(
            this,
            std::ptr::null_mut::<FastApiBenchmark_RegularCallToEmptyCallback_Benchmark>(),
        );
    }

    #[inline]
    pub unsafe fn reset_FastApiBenchmark_RegularCallToEmptyCallback_Benchmark_ptr(
        this: *mut Self,
        __p: *mut FastApiBenchmark_RegularCallToEmptyCallback_Benchmark,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<FastApiBenchmark_RegularCallToEmptyCallback_Benchmark> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_FastApiBenchmark_RegularCallToEmptyCallback_Benchmark_ptr(tmp);
        }
    }
}

impl unique_ptr_f472 {
    #[inline]
    pub unsafe fn __Cr_dtor_ff920(this: *mut Self) {
        Self::reset_FastApiBenchmark_RegularString_Benchmark_ptr(
            this,
            std::ptr::null_mut::<FastApiBenchmark_RegularString_Benchmark>(),
        );
    }

    #[inline]
    pub unsafe fn reset_FastApiBenchmark_RegularString_Benchmark_ptr(
        this: *mut Self,
        __p: *mut FastApiBenchmark_RegularString_Benchmark,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<FastApiBenchmark_RegularString_Benchmark> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_FastApiBenchmark_RegularString_Benchmark_ptr(tmp);
        }
    }
}

impl unique_ptr_ee5c {
    #[inline]
    pub unsafe fn __Cr_dtor_81546(this: *mut Self) {
        Self::reset_ManagedBindings_AccessorReturningSmi_Benchmark_ptr(
            this,
            std::ptr::null_mut::<ManagedBindings_AccessorReturningSmi_Benchmark>(),
        );
    }

    #[inline]
    pub unsafe fn reset_ManagedBindings_AccessorReturningSmi_Benchmark_ptr(
        this: *mut Self,
        __p: *mut ManagedBindings_AccessorReturningSmi_Benchmark,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ManagedBindings_AccessorReturningSmi_Benchmark> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_ManagedBindings_AccessorReturningSmi_Benchmark_ptr(tmp);
        }
    }
}

impl unique_ptr_521a {
    #[inline]
    pub unsafe fn __Cr_dtor_ef81d(this: *mut Self) {
        Self::reset_ManagedBindings_AccessorReturningWrapper_Benchmark_ptr(
            this,
            std::ptr::null_mut::<ManagedBindings_AccessorReturningWrapper_Benchmark>(),
        );
    }

    #[inline]
    pub unsafe fn reset_ManagedBindings_AccessorReturningWrapper_Benchmark_ptr(
        this: *mut Self,
        __p: *mut ManagedBindings_AccessorReturningWrapper_Benchmark,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ManagedBindings_AccessorReturningWrapper_Benchmark> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_ManagedBindings_AccessorReturningWrapper_Benchmark_ptr(tmp);
        }
    }
}

impl unique_ptr_f63a {
    #[inline]
    pub unsafe fn __Cr_dtor_09360(this: *mut Self) {
        Self::reset_UnmanagedBindings_AccessorReturningSmi_Benchmark_ptr(
            this,
            std::ptr::null_mut::<UnmanagedBindings_AccessorReturningSmi_Benchmark>(),
        );
    }

    #[inline]
    pub unsafe fn reset_UnmanagedBindings_AccessorReturningSmi_Benchmark_ptr(
        this: *mut Self,
        __p: *mut UnmanagedBindings_AccessorReturningSmi_Benchmark,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<UnmanagedBindings_AccessorReturningSmi_Benchmark> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_UnmanagedBindings_AccessorReturningSmi_Benchmark_ptr(tmp);
        }
    }
}

impl unique_ptr_c520 {
    #[inline]
    pub unsafe fn __Cr_dtor_b79b3(this: *mut Self) {
        Self::reset_UnmanagedBindings_AccessorReturningWrapper_Benchmark_ptr(
            this,
            std::ptr::null_mut::<UnmanagedBindings_AccessorReturningWrapper_Benchmark>(),
        );
    }

    #[inline]
    pub unsafe fn reset_UnmanagedBindings_AccessorReturningWrapper_Benchmark_ptr(
        this: *mut Self,
        __p: *mut UnmanagedBindings_AccessorReturningWrapper_Benchmark,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<UnmanagedBindings_AccessorReturningWrapper_Benchmark> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_UnmanagedBindings_AccessorReturningWrapper_Benchmark_ptr(tmp);
        }
    }
}

impl unique_ptr_Benchmark {
    #[inline]
    pub unsafe fn __Cr_dtor_ab6dd(this: *mut Self) {
        Self::reset_Benchmark_ptr(this, std::ptr::null_mut::<Benchmark>());
    }

    #[inline]
    pub unsafe fn reset_Benchmark_ptr(this: *mut Self, __p: *mut Benchmark) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Benchmark> { _empty: 0, _of: std::marker::PhantomData }.call_Benchmark_ptr(tmp);
        }
    }
}

impl unique_ptr_ThreadRunnerBase {
    #[inline]
    pub unsafe fn __Cr_dtor_5928d(this: *mut Self) {
        Self::reset_ThreadRunnerBase_ptr(this, std::ptr::null_mut::<ThreadRunnerBase>());
    }

    #[inline]
    pub unsafe fn reset_ThreadRunnerBase_ptr(this: *mut Self, __p: *mut ThreadRunnerBase) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ThreadRunnerBase> { _empty: 0, _of: std::marker::PhantomData }
                .call_ThreadRunnerBase_ptr(tmp);
        }
    }
}

impl unique_ptr_ThreadRunnerDefault {
    #[inline]
    pub unsafe fn __Cr_dtor_84657(this: *mut Self) {
        Self::reset_ThreadRunnerDefault_ptr(this, std::ptr::null_mut::<ThreadRunnerDefault>());
    }

    #[inline]
    pub unsafe fn reset_ThreadRunnerDefault_ptr(this: *mut Self, __p: *mut ThreadRunnerDefault) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ThreadRunnerDefault> { _empty: 0, _of: std::marker::PhantomData }
                .call_ThreadRunnerDefault_ptr(tmp);
        }
    }
}

impl unique_ptr_FunctionBenchmark {
    #[inline]
    pub unsafe fn __Cr_dtor_261e4(this: *mut Self) {
        Self::reset_FunctionBenchmark_ptr(this, std::ptr::null_mut::<FunctionBenchmark>());
    }

    #[inline]
    pub unsafe fn reset_FunctionBenchmark_ptr(this: *mut Self, __p: *mut FunctionBenchmark) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<FunctionBenchmark> { _empty: 0, _of: std::marker::PhantomData }
                .call_FunctionBenchmark_ptr(tmp);
        }
    }
}

impl unique_ptr_ThreadManager {
    #[inline]
    pub unsafe fn __Cr_dtor_4f98f(this: *mut Self) {
        Self::reset_ThreadManager_ptr(this, std::ptr::null_mut::<ThreadManager>());
    }

    #[inline]
    pub unsafe fn reset_ThreadManager_ptr(this: *mut Self, __p: *mut ThreadManager) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ThreadManager> { _empty: 0, _of: std::marker::PhantomData }
                .call_ThreadManager_ptr(tmp);
        }
    }
}

impl unique_ptr_305c {
    #[inline]
    pub unsafe fn __Cr_dtor_ea130(this: *mut Self) {
        Self::reset___tree_node_1bea_ptr(
            this,
            std::ptr::null_mut::<__Cr___tree_node_c55ed<__value_type_d5ee, pair_6126>>(),
        );
    }

    #[inline]
    pub unsafe fn reset___tree_node_1bea_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<__value_type_d5ee, pair_6126>,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator_e322>::call___tree_node_1bea_ptr(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_fd72 {
    #[inline]
    pub unsafe fn __Cr_dtor_fdc1d(this: *mut Self) {
        Self::reset___tree_node_d867_ptr(this, std::ptr::null_mut::<__tree_node_d867>());
    }

    #[inline]
    pub unsafe fn reset___tree_node_d867_ptr(this: *mut Self, __p: *mut __tree_node_d867) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator<__tree_node_d867>>::call___tree_node_d867_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl __Cr_unique_ptr_7dd3_27dd3 {
    #[inline]
    pub unsafe fn __Cr_dtor_9960a(this: *mut Self) {
        Self::reset___tree_node_3459_ptr(
            this,
            std::ptr::null_mut::<__Cr___tree_node_c55ed<__value_type_string_CounterStat, pair_const_string_CounterStat>>(
            ),
        );
    }

    #[inline]
    pub unsafe fn reset___tree_node_3459_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<__value_type_string_CounterStat, pair_const_string_CounterStat>,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator_c034>::call___tree_node_3459_ptr(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_3582 {
    #[inline]
    pub unsafe fn __Cr_dtor_12767(this: *mut Self) {
        Self::reset___tree_node_8d61_ptr(
            this,
            std::ptr::null_mut::<__Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>>(),
        );
    }

    #[inline]
    pub unsafe fn reset___tree_node_8d61_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_b5b3___tree_deleter::__Cr_call_T_d465b(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_41ae {
    #[inline]
    pub unsafe fn __Cr_dtor_b6614(this: *mut Self) {
        Self::reset_tuple_1a69_ptr(this, std::ptr::null_mut::<tuple_1a69>());
    }

    #[inline]
    pub unsafe fn reset_tuple_1a69_ptr(this: *mut Self, __p: *mut tuple_1a69) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<tuple_1a69> { _empty: 0, _of: std::marker::PhantomData }
                .call_tuple_1a69_ptr(tmp);
        }
    }
}

#[inline]
pub unsafe fn make_unique_4f48() -> unique_ptr_449b {
    let p_1 = rt::operator_new(size_of::<FastApiBenchmark_FastCallToEmptyCallback_Benchmark>())
        as *mut FastApiBenchmark_FastCallToEmptyCallback_Benchmark;
    FastApiBenchmark_FastCallToEmptyCallback_Benchmark::ctor(p_1);
    unique_ptr_449b::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_49cc() -> unique_ptr_6b7e {
    let p_1 = rt::operator_new(size_of::<FastApiBenchmark_FastOneByteString_Benchmark>())
        as *mut FastApiBenchmark_FastOneByteString_Benchmark;
    FastApiBenchmark_FastOneByteString_Benchmark::ctor(p_1);
    unique_ptr_6b7e::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_001e() -> unique_ptr_5e90 {
    let p_1 = rt::operator_new(size_of::<FastApiBenchmark_FastStringValueView_Benchmark>())
        as *mut FastApiBenchmark_FastStringValueView_Benchmark;
    FastApiBenchmark_FastStringValueView_Benchmark::ctor(p_1);
    unique_ptr_5e90::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_5121() -> unique_ptr_df48 {
    let p_1 = rt::operator_new(size_of::<FastApiBenchmark_RegularCallToEmptyCallback_Benchmark>())
        as *mut FastApiBenchmark_RegularCallToEmptyCallback_Benchmark;
    FastApiBenchmark_RegularCallToEmptyCallback_Benchmark::ctor(p_1);
    unique_ptr_df48::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_276c() -> unique_ptr_f472 {
    let p_1 = rt::operator_new(size_of::<FastApiBenchmark_RegularString_Benchmark>())
        as *mut FastApiBenchmark_RegularString_Benchmark;
    FastApiBenchmark_RegularString_Benchmark::ctor(p_1);
    unique_ptr_f472::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_931a() -> unique_ptr_ee5c {
    let p_1 = rt::operator_new(size_of::<ManagedBindings_AccessorReturningSmi_Benchmark>())
        as *mut ManagedBindings_AccessorReturningSmi_Benchmark;
    ManagedBindings_AccessorReturningSmi_Benchmark::ctor(p_1);
    unique_ptr_ee5c::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_06cc() -> unique_ptr_521a {
    let p_1 = rt::operator_new(size_of::<ManagedBindings_AccessorReturningWrapper_Benchmark>())
        as *mut ManagedBindings_AccessorReturningWrapper_Benchmark;
    ManagedBindings_AccessorReturningWrapper_Benchmark::ctor(p_1);
    unique_ptr_521a::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_99f2() -> unique_ptr_f63a {
    let p_1 = rt::operator_new(size_of::<UnmanagedBindings_AccessorReturningSmi_Benchmark>())
        as *mut UnmanagedBindings_AccessorReturningSmi_Benchmark;
    UnmanagedBindings_AccessorReturningSmi_Benchmark::ctor(p_1);
    unique_ptr_f63a::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_54c8() -> unique_ptr_c520 {
    let p_1 = rt::operator_new(size_of::<UnmanagedBindings_AccessorReturningWrapper_Benchmark>())
        as *mut UnmanagedBindings_AccessorReturningWrapper_Benchmark;
    UnmanagedBindings_AccessorReturningWrapper_Benchmark::ctor(p_1);
    unique_ptr_c520::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_ThreadRunnerDefault_0(num_threads: i32) -> unique_ptr_ThreadRunnerDefault {
    let p_1 = rt::operator_new(size_of::<ThreadRunnerDefault>()) as *mut ThreadRunnerDefault;
    ThreadRunnerDefault::ctor(p_1, num_threads);
    unique_ptr_ThreadRunnerDefault::new_165(p_1)
}
