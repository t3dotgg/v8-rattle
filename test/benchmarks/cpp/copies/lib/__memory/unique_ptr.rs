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

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::test_::benchmarks::cpp::bindings::{
    ManagedBindings_AccessorReturningSmi_Benchmark, ManagedBindings_AccessorReturningSmi_Benchmark_vtable,
    ManagedBindings_AccessorReturningWrapper_Benchmark, ManagedBindings_AccessorReturningWrapper_Benchmark_vtable,
    UnmanagedBindings_AccessorReturningSmi_Benchmark, UnmanagedBindings_AccessorReturningSmi_Benchmark_vtable,
    UnmanagedBindings_AccessorReturningWrapper_Benchmark, UnmanagedBindings_AccessorReturningWrapper_Benchmark_vtable,
};
use crate::test_::benchmarks::cpp::copies::lib::__tree::{
    __tree_b5b3___tree_deleter, __tree_node_1bea, __tree_node_3459, __tree_node_8d61, __tree_node_d867,
    __tree_node_destructor_30e2, __tree_node_destructor_34dd, __tree_node_destructor_39ed, __tree_node_destructor_f502,
};
use crate::test_::benchmarks::cpp::copies::lib::tuple::tuple_1a69;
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
use crate::third_party::google_benchmark_chrome::src::include::benchmark::state::State;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_runner::{
    ThreadRunnerDefault, ThreadRunnerDefault_vtable,
};
use crate::third_party::google_benchmark_chrome::src::src::thread_manager::ThreadManager;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_ac6d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_569d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_6537 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_5f6b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_ae2b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_4ffc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_f85a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_6ffe {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_479d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_Benchmark {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_BenchmarkReporter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_ThreadRunnerBase {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_ThreadRunnerDefault {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_FunctionBenchmark {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_ThreadManager {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_513b {
    pub _empty: u8,
}

impl default_delete_Benchmark {
    #[inline]
    pub unsafe fn new_0e08(p1: default_delete_ac6d) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_2cf9(p1: default_delete_569d) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_dc52(p1: default_delete_6537) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_97c3(p1: default_delete_5f6b) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_f92e(p1: default_delete_ae2b) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_1e2a(p1: default_delete_4ffc) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_0439(p1: default_delete_f85a) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_622b(p1: default_delete_6ffe) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_e705(p1: default_delete_479d) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_FunctionBenchmark_0(p1: default_delete_FunctionBenchmark) -> Self { Self { _empty: 0 } }
}

impl default_delete_ThreadRunnerBase {
    #[inline]
    pub unsafe fn new_ThreadRunnerDefault_0(p1: default_delete_ThreadRunnerDefault) -> Self { Self { _empty: 0 } }
}

impl default_delete_ac6d {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut FastApiBenchmark_FastCallToEmptyCallback_Benchmark) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const FastApiBenchmark_FastCallToEmptyCallback_Benchmark_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_569d {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut FastApiBenchmark_FastOneByteString_Benchmark) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const FastApiBenchmark_FastOneByteString_Benchmark_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_6537 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut FastApiBenchmark_FastStringValueView_Benchmark) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const FastApiBenchmark_FastStringValueView_Benchmark_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_5f6b {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut FastApiBenchmark_RegularCallToEmptyCallback_Benchmark) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const FastApiBenchmark_RegularCallToEmptyCallback_Benchmark_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_ae2b {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut FastApiBenchmark_RegularString_Benchmark) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const FastApiBenchmark_RegularString_Benchmark_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_4ffc {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut ManagedBindings_AccessorReturningSmi_Benchmark) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ManagedBindings_AccessorReturningSmi_Benchmark_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_f85a {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut ManagedBindings_AccessorReturningWrapper_Benchmark) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ManagedBindings_AccessorReturningWrapper_Benchmark_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_6ffe {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut UnmanagedBindings_AccessorReturningSmi_Benchmark) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const UnmanagedBindings_AccessorReturningSmi_Benchmark_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_479d {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut UnmanagedBindings_AccessorReturningWrapper_Benchmark) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const UnmanagedBindings_AccessorReturningWrapper_Benchmark_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_Benchmark {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut Benchmark) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Benchmark_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_BenchmarkReporter {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut BenchmarkReporter) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const BenchmarkReporter_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_ThreadRunnerBase {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut ThreadRunnerBase) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ThreadRunnerBase_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_ThreadRunnerDefault {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut ThreadRunnerDefault) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ThreadRunnerDefault_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_FunctionBenchmark {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut FunctionBenchmark) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const FunctionBenchmark_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_ThreadManager {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut ThreadManager) {
        if !__ptr.is_null() {
            ThreadManager::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl default_delete_513b {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut tuple_1a69) {
        if !__ptr.is_null() {
            tuple_1a69::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_449b {
    pub __ptr_: *mut FastApiBenchmark_FastCallToEmptyCallback_Benchmark,
}

impl rt::Destroy for unique_ptr_449b {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_449b) { unique_ptr_449b::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_6b7e {
    pub __ptr_: *mut FastApiBenchmark_FastOneByteString_Benchmark,
}

impl rt::Destroy for unique_ptr_6b7e {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_6b7e) { unique_ptr_6b7e::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_5e90 {
    pub __ptr_: *mut FastApiBenchmark_FastStringValueView_Benchmark,
}

impl rt::Destroy for unique_ptr_5e90 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_5e90) { unique_ptr_5e90::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_df48 {
    pub __ptr_: *mut FastApiBenchmark_RegularCallToEmptyCallback_Benchmark,
}

impl rt::Destroy for unique_ptr_df48 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_df48) { unique_ptr_df48::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_f472 {
    pub __ptr_: *mut FastApiBenchmark_RegularString_Benchmark,
}

impl rt::Destroy for unique_ptr_f472 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_f472) { unique_ptr_f472::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_ee5c {
    pub __ptr_: *mut ManagedBindings_AccessorReturningSmi_Benchmark,
}

impl rt::Destroy for unique_ptr_ee5c {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ee5c) { unique_ptr_ee5c::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_521a {
    pub __ptr_: *mut ManagedBindings_AccessorReturningWrapper_Benchmark,
}

impl rt::Destroy for unique_ptr_521a {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_521a) { unique_ptr_521a::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_f63a {
    pub __ptr_: *mut UnmanagedBindings_AccessorReturningSmi_Benchmark,
}

impl rt::Destroy for unique_ptr_f63a {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_f63a) { unique_ptr_f63a::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_c520 {
    pub __ptr_: *mut UnmanagedBindings_AccessorReturningWrapper_Benchmark,
}

impl rt::Destroy for unique_ptr_c520 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_c520) { unique_ptr_c520::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Benchmark {
    pub __ptr_: *mut Benchmark,
}

impl rt::Destroy for unique_ptr_Benchmark {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Benchmark) { unique_ptr_Benchmark::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_BenchmarkReporter {
    pub __ptr_: *mut BenchmarkReporter,
}

impl rt::Destroy for unique_ptr_BenchmarkReporter {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_BenchmarkReporter) { unique_ptr_BenchmarkReporter::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_ThreadRunnerBase {
    pub __ptr_: *mut ThreadRunnerBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_ThreadRunnerDefault {
    pub __ptr_: *mut ThreadRunnerDefault,
}

impl rt::Destroy for unique_ptr_ThreadRunnerDefault {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ThreadRunnerDefault) { unique_ptr_ThreadRunnerDefault::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_FunctionBenchmark {
    pub __ptr_: *mut FunctionBenchmark,
}

impl rt::Destroy for unique_ptr_FunctionBenchmark {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_FunctionBenchmark) { unique_ptr_FunctionBenchmark::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_ThreadManager {
    pub __ptr_: *mut ThreadManager,
}

impl rt::Destroy for unique_ptr_ThreadManager {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ThreadManager) { unique_ptr_ThreadManager::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_305c {
    pub __ptr_: *mut __tree_node_1bea,
    pub __deleter_: __tree_node_destructor_34dd,
}

impl rt::Destroy for unique_ptr_305c {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_305c) { unique_ptr_305c::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_fd72 {
    pub __ptr_: *mut __tree_node_d867,
    pub __deleter_: __tree_node_destructor_39ed,
}

impl rt::Destroy for unique_ptr_fd72 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_fd72) { unique_ptr_fd72::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_7dd3 {
    pub __ptr_: *mut __tree_node_3459,
    pub __deleter_: __tree_node_destructor_f502,
}

impl rt::Destroy for unique_ptr_7dd3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_7dd3) { unique_ptr_7dd3::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_3582 {
    pub __ptr_: *mut __tree_node_8d61,
    pub __deleter_: __tree_b5b3___tree_deleter,
}

impl rt::Destroy for unique_ptr_3582 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_3582) { unique_ptr_3582::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_4e76 {
    pub __ptr_: *mut __tree_node_8d61,
    pub __deleter_: __tree_node_destructor_30e2,
}

impl rt::Destroy for unique_ptr_4e76 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_4e76) { unique_ptr_4e76::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_41ae {
    pub __ptr_: *mut tuple_1a69,
}

impl rt::Destroy for unique_ptr_41ae {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_41ae) { unique_ptr_41ae::dtor(this) }
}

impl unique_ptr_BenchmarkReporter {
    #[inline]
    pub unsafe fn new_d112() -> Self { Self { __ptr_: std::ptr::null_mut::<BenchmarkReporter>() } }
}

impl unique_ptr_ThreadManager {
    #[inline]
    pub unsafe fn new_default_delete_ThreadManager_0() -> Self {
        Self { __ptr_: std::ptr::null_mut::<ThreadManager>() }
    }
}

impl unique_ptr_449b {
    #[inline]
    pub unsafe fn new_617d(__p: *mut FastApiBenchmark_FastCallToEmptyCallback_Benchmark) -> Self {
        Self { __ptr_: __p }
    }
}

impl unique_ptr_6b7e {
    #[inline]
    pub unsafe fn new_7b75(__p: *mut FastApiBenchmark_FastOneByteString_Benchmark) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_5e90 {
    #[inline]
    pub unsafe fn new_8a72(__p: *mut FastApiBenchmark_FastStringValueView_Benchmark) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_df48 {
    #[inline]
    pub unsafe fn new_a0fe(__p: *mut FastApiBenchmark_RegularCallToEmptyCallback_Benchmark) -> Self {
        Self { __ptr_: __p }
    }
}

impl unique_ptr_f472 {
    #[inline]
    pub unsafe fn new_223b(__p: *mut FastApiBenchmark_RegularString_Benchmark) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_ee5c {
    #[inline]
    pub unsafe fn new_21e2(__p: *mut ManagedBindings_AccessorReturningSmi_Benchmark) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_521a {
    #[inline]
    pub unsafe fn new_8740(__p: *mut ManagedBindings_AccessorReturningWrapper_Benchmark) -> Self {
        Self { __ptr_: __p }
    }
}

impl unique_ptr_f63a {
    #[inline]
    pub unsafe fn new_6aaa(__p: *mut UnmanagedBindings_AccessorReturningSmi_Benchmark) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_c520 {
    #[inline]
    pub unsafe fn new_4ba8(__p: *mut UnmanagedBindings_AccessorReturningWrapper_Benchmark) -> Self {
        Self { __ptr_: __p }
    }
}

impl unique_ptr_BenchmarkReporter {
    #[inline]
    pub unsafe fn new_7c08(__p: *mut BenchmarkReporter) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_ThreadRunnerDefault {
    #[inline]
    pub unsafe fn new_722c(__p: *mut ThreadRunnerDefault) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_FunctionBenchmark {
    #[inline]
    pub unsafe fn new_00cc(__p: *mut FunctionBenchmark) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_41ae {
    #[inline]
    pub unsafe fn new_6b05(__p: *mut tuple_1a69) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_305c {
    #[inline]
    pub unsafe fn new_ae05(__p: *mut __tree_node_1bea, __d: __tree_node_destructor_34dd) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_fd72 {
    #[inline]
    pub unsafe fn new_1366(__p: *mut __tree_node_d867, __d: __tree_node_destructor_39ed) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_7dd3 {
    #[inline]
    pub unsafe fn new_f083(__p: *mut __tree_node_3459, __d: __tree_node_destructor_f502) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_3582 {
    #[inline]
    pub unsafe fn new___tree_deleter_0(__p: *mut __tree_node_8d61, __d: __tree_b5b3___tree_deleter) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_4e76 {
    #[inline]
    pub unsafe fn new_15d1(__p: *mut __tree_node_8d61, __d: __tree_node_destructor_30e2) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_Benchmark {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_ThreadRunnerBase {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_Benchmark {
    #[inline]
    pub unsafe fn new_a635(__u: *mut unique_ptr_449b) -> Self {
        let this = Self { __ptr_: unique_ptr_449b::release(__u) as *mut Benchmark };
        _ = default_delete_Benchmark::new_0e08(*unique_ptr_449b::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_6fad(__u: *mut unique_ptr_6b7e) -> Self {
        let this = Self { __ptr_: unique_ptr_6b7e::release(__u) as *mut Benchmark };
        _ = default_delete_Benchmark::new_2cf9(*unique_ptr_6b7e::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_1516(__u: *mut unique_ptr_5e90) -> Self {
        let this = Self { __ptr_: unique_ptr_5e90::release(__u) as *mut Benchmark };
        _ = default_delete_Benchmark::new_dc52(*unique_ptr_5e90::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_c21b(__u: *mut unique_ptr_df48) -> Self {
        let this = Self { __ptr_: unique_ptr_df48::release(__u) as *mut Benchmark };
        _ = default_delete_Benchmark::new_97c3(*unique_ptr_df48::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_ea65(__u: *mut unique_ptr_f472) -> Self {
        let this = Self { __ptr_: unique_ptr_f472::release(__u) as *mut Benchmark };
        _ = default_delete_Benchmark::new_f92e(*unique_ptr_f472::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_b80c(__u: *mut unique_ptr_ee5c) -> Self {
        let this = Self { __ptr_: unique_ptr_ee5c::release(__u) as *mut Benchmark };
        _ = default_delete_Benchmark::new_1e2a(*unique_ptr_ee5c::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_f659(__u: *mut unique_ptr_521a) -> Self {
        let this = Self { __ptr_: unique_ptr_521a::release(__u) as *mut Benchmark };
        _ = default_delete_Benchmark::new_0439(*unique_ptr_521a::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_91ef(__u: *mut unique_ptr_f63a) -> Self {
        let this = Self { __ptr_: unique_ptr_f63a::release(__u) as *mut Benchmark };
        _ = default_delete_Benchmark::new_622b(*unique_ptr_f63a::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_b8d2(__u: *mut unique_ptr_c520) -> Self {
        let this = Self { __ptr_: unique_ptr_c520::release(__u) as *mut Benchmark };
        _ = default_delete_Benchmark::new_e705(*unique_ptr_c520::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_b470(__u: *mut unique_ptr_FunctionBenchmark) -> Self {
        let this = Self { __ptr_: unique_ptr_FunctionBenchmark::release(__u) as *mut Benchmark };
        _ = default_delete_Benchmark::new_FunctionBenchmark_0(*unique_ptr_FunctionBenchmark::get_deleter(__u));
        this
    }
}

impl unique_ptr_ThreadRunnerBase {
    #[inline]
    pub unsafe fn new_f588(__u: *mut unique_ptr_ThreadRunnerDefault) -> Self {
        let this = Self { __ptr_: unique_ptr_ThreadRunnerDefault::release(__u) as *mut ThreadRunnerBase };
        _ = default_delete_ThreadRunnerBase::new_ThreadRunnerDefault_0(*unique_ptr_ThreadRunnerDefault::get_deleter(
            __u,
        ));
        this
    }
}

impl unique_ptr_BenchmarkReporter {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset(this, Self::release(__u));
        this
    }
}

impl unique_ptr_449b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<FastApiBenchmark_FastCallToEmptyCallback_Benchmark>());
    }
}

impl unique_ptr_6b7e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<FastApiBenchmark_FastOneByteString_Benchmark>());
    }
}

impl unique_ptr_5e90 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<FastApiBenchmark_FastStringValueView_Benchmark>());
    }
}

impl unique_ptr_df48 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<FastApiBenchmark_RegularCallToEmptyCallback_Benchmark>());
    }
}

impl unique_ptr_f472 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<FastApiBenchmark_RegularString_Benchmark>());
    }
}

impl unique_ptr_ee5c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<ManagedBindings_AccessorReturningSmi_Benchmark>());
    }
}

impl unique_ptr_521a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<ManagedBindings_AccessorReturningWrapper_Benchmark>());
    }
}

impl unique_ptr_f63a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<UnmanagedBindings_AccessorReturningSmi_Benchmark>());
    }
}

impl unique_ptr_c520 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<UnmanagedBindings_AccessorReturningWrapper_Benchmark>());
    }
}

impl unique_ptr_Benchmark {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<Benchmark>()); }
}

impl unique_ptr_BenchmarkReporter {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<BenchmarkReporter>()); }
}

impl unique_ptr_ThreadRunnerBase {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<ThreadRunnerBase>()); }
}

impl unique_ptr_ThreadRunnerDefault {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<ThreadRunnerDefault>()); }
}

impl unique_ptr_FunctionBenchmark {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<FunctionBenchmark>()); }
}

impl unique_ptr_ThreadManager {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<ThreadManager>()); }
}

impl unique_ptr_305c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_1bea>()); }
}

impl unique_ptr_fd72 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_d867>()); }
}

impl unique_ptr_7dd3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_3459>()); }
}

impl unique_ptr_3582 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_8d61>()); }
}

impl unique_ptr_4e76 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_8d61>()); }
}

impl unique_ptr_41ae {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<tuple_1a69>()); }
}

impl unique_ptr_305c {
    #[inline]
    pub unsafe fn op_deref_3724(this: *const Self) -> *mut __tree_node_1bea { (*this).__ptr_ }
}

impl unique_ptr_fd72 {
    #[inline]
    pub unsafe fn op_deref_cc1a(this: *const Self) -> *mut __tree_node_d867 { (*this).__ptr_ }
}

impl unique_ptr_7dd3 {
    #[inline]
    pub unsafe fn op_deref_6825(this: *const Self) -> *mut __tree_node_3459 { (*this).__ptr_ }
}

impl unique_ptr_4e76 {
    #[inline]
    pub unsafe fn op_deref_23d1(this: *const Self) -> *mut __tree_node_8d61 { (*this).__ptr_ }
}

impl unique_ptr_Benchmark {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut Benchmark { self.__ptr_ }
}

impl unique_ptr_ThreadRunnerBase {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut ThreadRunnerBase { self.__ptr_ }
}

impl unique_ptr_ThreadManager {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut ThreadManager { self.__ptr_ }
}

impl unique_ptr_Benchmark {
    #[inline]
    pub unsafe fn get(self) -> *mut Benchmark { self.__ptr_ }
}

impl unique_ptr_BenchmarkReporter {
    #[inline]
    pub unsafe fn get(self) -> *mut BenchmarkReporter { self.__ptr_ }
}

impl unique_ptr_ThreadManager {
    #[inline]
    pub unsafe fn get(self) -> *mut ThreadManager { self.__ptr_ }
}

impl unique_ptr_305c {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node_1bea { (*this).__ptr_ }
}

impl unique_ptr_fd72 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node_d867 { (*this).__ptr_ }
}

impl unique_ptr_7dd3 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node_3459 { (*this).__ptr_ }
}

impl unique_ptr_4e76 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node_8d61 { (*this).__ptr_ }
}

impl unique_ptr_41ae {
    #[inline]
    pub unsafe fn get(self) -> *mut tuple_1a69 { self.__ptr_ }
}

impl unique_ptr_449b {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_ac6d { this as *mut default_delete_ac6d }
}

impl unique_ptr_6b7e {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_569d { this as *mut default_delete_569d }
}

impl unique_ptr_5e90 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_6537 { this as *mut default_delete_6537 }
}

impl unique_ptr_df48 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_5f6b { this as *mut default_delete_5f6b }
}

impl unique_ptr_f472 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_ae2b { this as *mut default_delete_ae2b }
}

impl unique_ptr_ee5c {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_4ffc { this as *mut default_delete_4ffc }
}

impl unique_ptr_521a {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_f85a { this as *mut default_delete_f85a }
}

impl unique_ptr_f63a {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_6ffe { this as *mut default_delete_6ffe }
}

impl unique_ptr_c520 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_479d { this as *mut default_delete_479d }
}

impl unique_ptr_Benchmark {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_Benchmark {
        this as *mut default_delete_Benchmark
    }
}

impl unique_ptr_ThreadRunnerBase {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_ThreadRunnerBase {
        this as *mut default_delete_ThreadRunnerBase
    }
}

impl unique_ptr_ThreadRunnerDefault {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_ThreadRunnerDefault {
        this as *mut default_delete_ThreadRunnerDefault
    }
}

impl unique_ptr_FunctionBenchmark {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_FunctionBenchmark {
        this as *mut default_delete_FunctionBenchmark
    }
}

impl unique_ptr_305c {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_34dd { &raw mut (*this).__deleter_ }
}

impl unique_ptr_fd72 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_39ed { &raw mut (*this).__deleter_ }
}

impl unique_ptr_7dd3 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_f502 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_4e76 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_30e2 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_Benchmark {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.__ptr_.is_null() }
}

impl unique_ptr_449b {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut FastApiBenchmark_FastCallToEmptyCallback_Benchmark {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<FastApiBenchmark_FastCallToEmptyCallback_Benchmark>();
        t
    }
}

impl unique_ptr_6b7e {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut FastApiBenchmark_FastOneByteString_Benchmark {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<FastApiBenchmark_FastOneByteString_Benchmark>();
        t
    }
}

impl unique_ptr_5e90 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut FastApiBenchmark_FastStringValueView_Benchmark {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<FastApiBenchmark_FastStringValueView_Benchmark>();
        t
    }
}

impl unique_ptr_df48 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut FastApiBenchmark_RegularCallToEmptyCallback_Benchmark {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<FastApiBenchmark_RegularCallToEmptyCallback_Benchmark>();
        t
    }
}

impl unique_ptr_f472 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut FastApiBenchmark_RegularString_Benchmark {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<FastApiBenchmark_RegularString_Benchmark>();
        t
    }
}

impl unique_ptr_ee5c {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut ManagedBindings_AccessorReturningSmi_Benchmark {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<ManagedBindings_AccessorReturningSmi_Benchmark>();
        t
    }
}

impl unique_ptr_521a {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut ManagedBindings_AccessorReturningWrapper_Benchmark {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<ManagedBindings_AccessorReturningWrapper_Benchmark>();
        t
    }
}

impl unique_ptr_f63a {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut UnmanagedBindings_AccessorReturningSmi_Benchmark {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<UnmanagedBindings_AccessorReturningSmi_Benchmark>();
        t
    }
}

impl unique_ptr_c520 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut UnmanagedBindings_AccessorReturningWrapper_Benchmark {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<UnmanagedBindings_AccessorReturningWrapper_Benchmark>();
        t
    }
}

impl unique_ptr_Benchmark {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut Benchmark {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<Benchmark>();
        t
    }
}

impl unique_ptr_BenchmarkReporter {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut BenchmarkReporter {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<BenchmarkReporter>();
        t
    }
}

impl unique_ptr_ThreadRunnerBase {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut ThreadRunnerBase {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<ThreadRunnerBase>();
        t
    }
}

impl unique_ptr_ThreadRunnerDefault {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut ThreadRunnerDefault {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<ThreadRunnerDefault>();
        t
    }
}

impl unique_ptr_FunctionBenchmark {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut FunctionBenchmark {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<FunctionBenchmark>();
        t
    }
}

impl unique_ptr_305c {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_1bea {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_1bea>();
        t
    }
}

impl unique_ptr_fd72 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_d867 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_d867>();
        t
    }
}

impl unique_ptr_7dd3 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_3459 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_3459>();
        t
    }
}

impl unique_ptr_3582 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_8d61 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_8d61>();
        t
    }
}

impl unique_ptr_4e76 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_8d61 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_8d61>();
        t
    }
}

impl unique_ptr_41ae {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut tuple_1a69 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<tuple_1a69>();
        t
    }
}

impl unique_ptr_449b {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut FastApiBenchmark_FastCallToEmptyCallback_Benchmark) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_ac6d)).call(tmp);
        }
    }
}

impl unique_ptr_6b7e {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut FastApiBenchmark_FastOneByteString_Benchmark) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_569d)).call(tmp);
        }
    }
}

impl unique_ptr_5e90 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut FastApiBenchmark_FastStringValueView_Benchmark) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_6537)).call(tmp);
        }
    }
}

impl unique_ptr_df48 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut FastApiBenchmark_RegularCallToEmptyCallback_Benchmark) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_5f6b)).call(tmp);
        }
    }
}

impl unique_ptr_f472 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut FastApiBenchmark_RegularString_Benchmark) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_ae2b)).call(tmp);
        }
    }
}

impl unique_ptr_ee5c {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut ManagedBindings_AccessorReturningSmi_Benchmark) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_4ffc)).call(tmp);
        }
    }
}

impl unique_ptr_521a {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut ManagedBindings_AccessorReturningWrapper_Benchmark) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_f85a)).call(tmp);
        }
    }
}

impl unique_ptr_f63a {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut UnmanagedBindings_AccessorReturningSmi_Benchmark) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_6ffe)).call(tmp);
        }
    }
}

impl unique_ptr_c520 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut UnmanagedBindings_AccessorReturningWrapper_Benchmark) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_479d)).call(tmp);
        }
    }
}

impl unique_ptr_Benchmark {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut Benchmark) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_Benchmark)).call(tmp);
        }
    }
}

impl unique_ptr_BenchmarkReporter {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut BenchmarkReporter) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_BenchmarkReporter)).call(tmp);
        }
    }
}

impl unique_ptr_ThreadRunnerBase {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut ThreadRunnerBase) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_ThreadRunnerBase)).call(tmp);
        }
    }
}

impl unique_ptr_ThreadRunnerDefault {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut ThreadRunnerDefault) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_ThreadRunnerDefault)).call(tmp);
        }
    }
}

impl unique_ptr_FunctionBenchmark {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut FunctionBenchmark) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_FunctionBenchmark)).call(tmp);
        }
    }
}

impl unique_ptr_ThreadManager {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut ThreadManager) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_ThreadManager)).call(tmp);
        }
    }
}

impl unique_ptr_305c {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_1bea) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_34dd::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_fd72 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_d867) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_39ed::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_7dd3 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_3459) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_f502::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_3582 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_8d61) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_b5b3___tree_deleter::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_4e76 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_8d61) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_30e2::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_41ae {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut tuple_1a69) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_513b)).call(tmp);
        }
    }
}

#[inline]
pub unsafe fn make_unique_f633() -> unique_ptr_449b {
    let p_1 = rt::operator_new(size_of::<FastApiBenchmark_FastCallToEmptyCallback_Benchmark>())
        as *mut FastApiBenchmark_FastCallToEmptyCallback_Benchmark;
    FastApiBenchmark_FastCallToEmptyCallback_Benchmark::ctor(p_1);
    unique_ptr_449b::new_617d(p_1)
}

#[inline]
pub unsafe fn make_unique_ab09() -> unique_ptr_6b7e {
    let p_1 = rt::operator_new(size_of::<FastApiBenchmark_FastOneByteString_Benchmark>())
        as *mut FastApiBenchmark_FastOneByteString_Benchmark;
    FastApiBenchmark_FastOneByteString_Benchmark::ctor(p_1);
    unique_ptr_6b7e::new_7b75(p_1)
}

#[inline]
pub unsafe fn make_unique_bad9() -> unique_ptr_5e90 {
    let p_1 = rt::operator_new(size_of::<FastApiBenchmark_FastStringValueView_Benchmark>())
        as *mut FastApiBenchmark_FastStringValueView_Benchmark;
    FastApiBenchmark_FastStringValueView_Benchmark::ctor(p_1);
    unique_ptr_5e90::new_8a72(p_1)
}

#[inline]
pub unsafe fn make_unique_27a3() -> unique_ptr_df48 {
    let p_1 = rt::operator_new(size_of::<FastApiBenchmark_RegularCallToEmptyCallback_Benchmark>())
        as *mut FastApiBenchmark_RegularCallToEmptyCallback_Benchmark;
    FastApiBenchmark_RegularCallToEmptyCallback_Benchmark::ctor(p_1);
    unique_ptr_df48::new_a0fe(p_1)
}

#[inline]
pub unsafe fn make_unique_2d85() -> unique_ptr_f472 {
    let p_1 = rt::operator_new(size_of::<FastApiBenchmark_RegularString_Benchmark>())
        as *mut FastApiBenchmark_RegularString_Benchmark;
    FastApiBenchmark_RegularString_Benchmark::ctor(p_1);
    unique_ptr_f472::new_223b(p_1)
}

#[inline]
pub unsafe fn make_unique_6254() -> unique_ptr_ee5c {
    let p_1 = rt::operator_new(size_of::<ManagedBindings_AccessorReturningSmi_Benchmark>())
        as *mut ManagedBindings_AccessorReturningSmi_Benchmark;
    ManagedBindings_AccessorReturningSmi_Benchmark::ctor(p_1);
    unique_ptr_ee5c::new_21e2(p_1)
}

#[inline]
pub unsafe fn make_unique_0b76() -> unique_ptr_521a {
    let p_1 = rt::operator_new(size_of::<ManagedBindings_AccessorReturningWrapper_Benchmark>())
        as *mut ManagedBindings_AccessorReturningWrapper_Benchmark;
    ManagedBindings_AccessorReturningWrapper_Benchmark::ctor(p_1);
    unique_ptr_521a::new_8740(p_1)
}

#[inline]
pub unsafe fn make_unique_e656() -> unique_ptr_f63a {
    let p_1 = rt::operator_new(size_of::<UnmanagedBindings_AccessorReturningSmi_Benchmark>())
        as *mut UnmanagedBindings_AccessorReturningSmi_Benchmark;
    UnmanagedBindings_AccessorReturningSmi_Benchmark::ctor(p_1);
    unique_ptr_f63a::new_6aaa(p_1)
}

#[inline]
pub unsafe fn make_unique_b820() -> unique_ptr_c520 {
    let p_1 = rt::operator_new(size_of::<UnmanagedBindings_AccessorReturningWrapper_Benchmark>())
        as *mut UnmanagedBindings_AccessorReturningWrapper_Benchmark;
    UnmanagedBindings_AccessorReturningWrapper_Benchmark::ctor(p_1);
    unique_ptr_c520::new_4ba8(p_1)
}

#[inline]
pub unsafe fn make_unique_ThreadRunnerDefault_i32_ref_0(__args: i32) -> unique_ptr_ThreadRunnerDefault {
    let p_1 = rt::operator_new(size_of::<ThreadRunnerDefault>()) as *mut ThreadRunnerDefault;
    ThreadRunnerDefault::ctor(p_1, __args);
    unique_ptr_ThreadRunnerDefault::new_722c(p_1)
}

#[inline]
pub unsafe fn make_unique_2282(
    __args: *const [i8; 16],
    __args_2: *mut Option<unsafe fn(*mut State)>,
) -> unique_ptr_FunctionBenchmark {
    rt::temp!(t_2, string);
    let p_1 = rt::operator_new(size_of::<FunctionBenchmark>()) as *mut FunctionBenchmark;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    FunctionBenchmark::ctor(p_1, t_2.live(), *__args_2);
    unique_ptr_FunctionBenchmark::new_00cc(p_1)
}

#[inline]
pub unsafe fn make_unique_c428(
    __args: *const [i8; 17],
    __args_2: *mut Option<unsafe fn(*mut State)>,
) -> unique_ptr_FunctionBenchmark {
    rt::temp!(t_2, string);
    let p_1 = rt::operator_new(size_of::<FunctionBenchmark>()) as *mut FunctionBenchmark;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    FunctionBenchmark::ctor(p_1, t_2.live(), *__args_2);
    unique_ptr_FunctionBenchmark::new_00cc(p_1)
}

#[inline]
pub unsafe fn make_unique_b106(
    __args: *const [i8; 9],
    __args_2: *mut Option<unsafe fn(*mut State)>,
) -> unique_ptr_FunctionBenchmark {
    rt::temp!(t_2, string);
    let p_1 = rt::operator_new(size_of::<FunctionBenchmark>()) as *mut FunctionBenchmark;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    FunctionBenchmark::ctor(p_1, t_2.live(), *__args_2);
    unique_ptr_FunctionBenchmark::new_00cc(p_1)
}
