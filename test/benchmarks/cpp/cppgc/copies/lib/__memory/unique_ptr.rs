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

use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, unique_ptr_Allocate_Large_Benchmark, unique_ptr_Allocate_Tiny_Benchmark,
    unique_ptr_BinaryTrees_V1_Benchmark, unique_ptr_Trace_Dynamic_Benchmark, unique_ptr_Trace_Static_Benchmark,
};
use crate::test_::benchmarks::cpp::cppgc::allocation_perf::{
    Allocate_Large_Benchmark, Allocate_Large_Benchmark_vtable, Allocate_Tiny_Benchmark, Allocate_Tiny_Benchmark_vtable,
};
use crate::test_::benchmarks::cpp::cppgc::binary_trees_perf::{BinaryTrees_V1_Benchmark, BinaryTrees_V1_Benchmark_vtable};
use crate::test_::benchmarks::cpp::cppgc::trace_perf::{
    Trace_Dynamic_Benchmark, Trace_Dynamic_Benchmark_vtable, Trace_Static_Benchmark, Trace_Static_Benchmark_vtable,
};

impl __Cr_default_delete_b7b17<BinaryTrees_V1_Benchmark> {
    #[inline]
    pub unsafe fn call_BinaryTrees_V1_Benchmark_ptr(self, __ptr: *mut BinaryTrees_V1_Benchmark) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const BinaryTrees_V1_Benchmark_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<Allocate_Large_Benchmark> {
    #[inline]
    pub unsafe fn call_Allocate_Large_Benchmark_ptr(self, __ptr: *mut Allocate_Large_Benchmark) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Allocate_Large_Benchmark_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<Allocate_Tiny_Benchmark> {
    #[inline]
    pub unsafe fn call_Allocate_Tiny_Benchmark_ptr(self, __ptr: *mut Allocate_Tiny_Benchmark) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Allocate_Tiny_Benchmark_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<Trace_Dynamic_Benchmark> {
    #[inline]
    pub unsafe fn call_Trace_Dynamic_Benchmark_ptr(self, __ptr: *mut Trace_Dynamic_Benchmark) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Trace_Dynamic_Benchmark_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<Trace_Static_Benchmark> {
    #[inline]
    pub unsafe fn call_Trace_Static_Benchmark_ptr(self, __ptr: *mut Trace_Static_Benchmark) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Trace_Static_Benchmark_vtable)).delete)(__ptr);
        }
    }
}

impl rt::Destroy for unique_ptr_BinaryTrees_V1_Benchmark {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_BinaryTrees_V1_Benchmark) {
        unique_ptr_BinaryTrees_V1_Benchmark::__Cr_dtor_3c32d(this)
    }
}

impl rt::Destroy for unique_ptr_Allocate_Large_Benchmark {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Allocate_Large_Benchmark) {
        unique_ptr_Allocate_Large_Benchmark::__Cr_dtor_7a53f(this)
    }
}

impl rt::Destroy for unique_ptr_Allocate_Tiny_Benchmark {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Allocate_Tiny_Benchmark) {
        unique_ptr_Allocate_Tiny_Benchmark::__Cr_dtor_ef757(this)
    }
}

impl rt::Destroy for unique_ptr_Trace_Dynamic_Benchmark {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Trace_Dynamic_Benchmark) {
        unique_ptr_Trace_Dynamic_Benchmark::__Cr_dtor_46ddc(this)
    }
}

impl rt::Destroy for unique_ptr_Trace_Static_Benchmark {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Trace_Static_Benchmark) {
        unique_ptr_Trace_Static_Benchmark::__Cr_dtor_800dd(this)
    }
}

impl unique_ptr_BinaryTrees_V1_Benchmark {
    #[inline]
    pub unsafe fn __Cr_dtor_3c32d(this: *mut Self) {
        Self::reset_BinaryTrees_V1_Benchmark_ptr(this, std::ptr::null_mut::<BinaryTrees_V1_Benchmark>());
    }

    #[inline]
    pub unsafe fn reset_BinaryTrees_V1_Benchmark_ptr(this: *mut Self, __p: *mut BinaryTrees_V1_Benchmark) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<BinaryTrees_V1_Benchmark> { _empty: 0, _of: std::marker::PhantomData }
                .call_BinaryTrees_V1_Benchmark_ptr(tmp);
        }
    }
}

impl unique_ptr_Allocate_Large_Benchmark {
    #[inline]
    pub unsafe fn __Cr_dtor_7a53f(this: *mut Self) {
        Self::reset_Allocate_Large_Benchmark_ptr(this, std::ptr::null_mut::<Allocate_Large_Benchmark>());
    }

    #[inline]
    pub unsafe fn reset_Allocate_Large_Benchmark_ptr(this: *mut Self, __p: *mut Allocate_Large_Benchmark) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Allocate_Large_Benchmark> { _empty: 0, _of: std::marker::PhantomData }
                .call_Allocate_Large_Benchmark_ptr(tmp);
        }
    }
}

impl unique_ptr_Allocate_Tiny_Benchmark {
    #[inline]
    pub unsafe fn __Cr_dtor_ef757(this: *mut Self) {
        Self::reset_Allocate_Tiny_Benchmark_ptr(this, std::ptr::null_mut::<Allocate_Tiny_Benchmark>());
    }

    #[inline]
    pub unsafe fn reset_Allocate_Tiny_Benchmark_ptr(this: *mut Self, __p: *mut Allocate_Tiny_Benchmark) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Allocate_Tiny_Benchmark> { _empty: 0, _of: std::marker::PhantomData }
                .call_Allocate_Tiny_Benchmark_ptr(tmp);
        }
    }
}

impl unique_ptr_Trace_Dynamic_Benchmark {
    #[inline]
    pub unsafe fn __Cr_dtor_46ddc(this: *mut Self) {
        Self::reset_Trace_Dynamic_Benchmark_ptr(this, std::ptr::null_mut::<Trace_Dynamic_Benchmark>());
    }

    #[inline]
    pub unsafe fn reset_Trace_Dynamic_Benchmark_ptr(this: *mut Self, __p: *mut Trace_Dynamic_Benchmark) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Trace_Dynamic_Benchmark> { _empty: 0, _of: std::marker::PhantomData }
                .call_Trace_Dynamic_Benchmark_ptr(tmp);
        }
    }
}

impl unique_ptr_Trace_Static_Benchmark {
    #[inline]
    pub unsafe fn __Cr_dtor_800dd(this: *mut Self) {
        Self::reset_Trace_Static_Benchmark_ptr(this, std::ptr::null_mut::<Trace_Static_Benchmark>());
    }

    #[inline]
    pub unsafe fn reset_Trace_Static_Benchmark_ptr(this: *mut Self, __p: *mut Trace_Static_Benchmark) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Trace_Static_Benchmark> { _empty: 0, _of: std::marker::PhantomData }
                .call_Trace_Static_Benchmark_ptr(tmp);
        }
    }
}

#[inline]
pub unsafe fn make_unique_BinaryTrees_V1_Benchmark_0() -> unique_ptr_BinaryTrees_V1_Benchmark {
    let p_1 = rt::operator_new(size_of::<BinaryTrees_V1_Benchmark>()) as *mut BinaryTrees_V1_Benchmark;
    BinaryTrees_V1_Benchmark::ctor(p_1);
    unique_ptr_BinaryTrees_V1_Benchmark::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_Allocate_Large_Benchmark_0() -> unique_ptr_Allocate_Large_Benchmark {
    let p_1 = rt::operator_new(size_of::<Allocate_Large_Benchmark>()) as *mut Allocate_Large_Benchmark;
    Allocate_Large_Benchmark::ctor(p_1);
    unique_ptr_Allocate_Large_Benchmark::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_Allocate_Tiny_Benchmark_0() -> unique_ptr_Allocate_Tiny_Benchmark {
    let p_1 = rt::operator_new(size_of::<Allocate_Tiny_Benchmark>()) as *mut Allocate_Tiny_Benchmark;
    Allocate_Tiny_Benchmark::ctor(p_1);
    unique_ptr_Allocate_Tiny_Benchmark::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_Trace_Dynamic_Benchmark_0() -> unique_ptr_Trace_Dynamic_Benchmark {
    let p_1 = rt::operator_new(size_of::<Trace_Dynamic_Benchmark>()) as *mut Trace_Dynamic_Benchmark;
    Trace_Dynamic_Benchmark::ctor(p_1);
    unique_ptr_Trace_Dynamic_Benchmark::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_Trace_Static_Benchmark_0() -> unique_ptr_Trace_Static_Benchmark {
    let p_1 = rt::operator_new(size_of::<Trace_Static_Benchmark>()) as *mut Trace_Static_Benchmark;
    Trace_Static_Benchmark::ctor(p_1);
    unique_ptr_Trace_Static_Benchmark::new_165(p_1)
}
