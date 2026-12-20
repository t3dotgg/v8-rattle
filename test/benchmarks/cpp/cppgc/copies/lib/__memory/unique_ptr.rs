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

use crate::test_::benchmarks::cpp::copies::lib::__memory::unique_ptr::{default_delete_Benchmark, unique_ptr_Benchmark};
use crate::test_::benchmarks::cpp::cppgc::allocation_perf::{
    Allocate_Large_Benchmark, Allocate_Large_Benchmark_vtable, Allocate_Tiny_Benchmark, Allocate_Tiny_Benchmark_vtable,
};
use crate::test_::benchmarks::cpp::cppgc::binary_trees_perf::{BinaryTrees_V1_Benchmark, BinaryTrees_V1_Benchmark_vtable};
use crate::test_::benchmarks::cpp::cppgc::trace_perf::{
    Trace_Dynamic_Benchmark, Trace_Dynamic_Benchmark_vtable, Trace_Static_Benchmark, Trace_Static_Benchmark_vtable,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::benchmark_api::Benchmark;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_BinaryTrees_V1_Benchmark {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_Allocate_Large_Benchmark {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_Allocate_Tiny_Benchmark {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_Trace_Dynamic_Benchmark {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_Trace_Static_Benchmark {
    pub _empty: u8,
}

impl default_delete_Benchmark {
    #[inline]
    pub unsafe fn new_BinaryTrees_V1_Benchmark_0(p1: default_delete_BinaryTrees_V1_Benchmark) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_Allocate_Large_Benchmark_0(p1: default_delete_Allocate_Large_Benchmark) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_Allocate_Tiny_Benchmark_0(p1: default_delete_Allocate_Tiny_Benchmark) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_Trace_Dynamic_Benchmark_0(p1: default_delete_Trace_Dynamic_Benchmark) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_Trace_Static_Benchmark_0(p1: default_delete_Trace_Static_Benchmark) -> Self { Self { _empty: 0 } }
}

impl default_delete_BinaryTrees_V1_Benchmark {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut BinaryTrees_V1_Benchmark) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const BinaryTrees_V1_Benchmark_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_Allocate_Large_Benchmark {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut Allocate_Large_Benchmark) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Allocate_Large_Benchmark_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_Allocate_Tiny_Benchmark {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut Allocate_Tiny_Benchmark) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Allocate_Tiny_Benchmark_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_Trace_Dynamic_Benchmark {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut Trace_Dynamic_Benchmark) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Trace_Dynamic_Benchmark_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_Trace_Static_Benchmark {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut Trace_Static_Benchmark) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Trace_Static_Benchmark_vtable)).delete)(__ptr);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_BinaryTrees_V1_Benchmark {
    pub __ptr_: *mut BinaryTrees_V1_Benchmark,
}

impl rt::Destroy for unique_ptr_BinaryTrees_V1_Benchmark {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_BinaryTrees_V1_Benchmark) {
        unique_ptr_BinaryTrees_V1_Benchmark::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Allocate_Large_Benchmark {
    pub __ptr_: *mut Allocate_Large_Benchmark,
}

impl rt::Destroy for unique_ptr_Allocate_Large_Benchmark {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Allocate_Large_Benchmark) {
        unique_ptr_Allocate_Large_Benchmark::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Allocate_Tiny_Benchmark {
    pub __ptr_: *mut Allocate_Tiny_Benchmark,
}

impl rt::Destroy for unique_ptr_Allocate_Tiny_Benchmark {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Allocate_Tiny_Benchmark) { unique_ptr_Allocate_Tiny_Benchmark::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Trace_Dynamic_Benchmark {
    pub __ptr_: *mut Trace_Dynamic_Benchmark,
}

impl rt::Destroy for unique_ptr_Trace_Dynamic_Benchmark {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Trace_Dynamic_Benchmark) { unique_ptr_Trace_Dynamic_Benchmark::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Trace_Static_Benchmark {
    pub __ptr_: *mut Trace_Static_Benchmark,
}

impl rt::Destroy for unique_ptr_Trace_Static_Benchmark {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Trace_Static_Benchmark) { unique_ptr_Trace_Static_Benchmark::dtor(this) }
}

impl unique_ptr_BinaryTrees_V1_Benchmark {
    #[inline]
    pub unsafe fn new_20ae(__p: *mut BinaryTrees_V1_Benchmark) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_Allocate_Large_Benchmark {
    #[inline]
    pub unsafe fn new_7335(__p: *mut Allocate_Large_Benchmark) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_Allocate_Tiny_Benchmark {
    #[inline]
    pub unsafe fn new_4523(__p: *mut Allocate_Tiny_Benchmark) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_Trace_Dynamic_Benchmark {
    #[inline]
    pub unsafe fn new_3aea(__p: *mut Trace_Dynamic_Benchmark) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_Trace_Static_Benchmark {
    #[inline]
    pub unsafe fn new_d05d(__p: *mut Trace_Static_Benchmark) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_Benchmark {
    #[inline]
    pub unsafe fn new_1f64(__u: *mut unique_ptr_BinaryTrees_V1_Benchmark) -> Self {
        let this = Self { __ptr_: unique_ptr_BinaryTrees_V1_Benchmark::release(__u) as *mut Benchmark };
        _ = default_delete_Benchmark::new_BinaryTrees_V1_Benchmark_0(
            *unique_ptr_BinaryTrees_V1_Benchmark::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_ac25(__u: *mut unique_ptr_Allocate_Large_Benchmark) -> Self {
        let this = Self { __ptr_: unique_ptr_Allocate_Large_Benchmark::release(__u) as *mut Benchmark };
        _ = default_delete_Benchmark::new_Allocate_Large_Benchmark_0(
            *unique_ptr_Allocate_Large_Benchmark::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_099e(__u: *mut unique_ptr_Allocate_Tiny_Benchmark) -> Self {
        let this = Self { __ptr_: unique_ptr_Allocate_Tiny_Benchmark::release(__u) as *mut Benchmark };
        _ = default_delete_Benchmark::new_Allocate_Tiny_Benchmark_0(*unique_ptr_Allocate_Tiny_Benchmark::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_f26d(__u: *mut unique_ptr_Trace_Dynamic_Benchmark) -> Self {
        let this = Self { __ptr_: unique_ptr_Trace_Dynamic_Benchmark::release(__u) as *mut Benchmark };
        _ = default_delete_Benchmark::new_Trace_Dynamic_Benchmark_0(*unique_ptr_Trace_Dynamic_Benchmark::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_6f93(__u: *mut unique_ptr_Trace_Static_Benchmark) -> Self {
        let this = Self { __ptr_: unique_ptr_Trace_Static_Benchmark::release(__u) as *mut Benchmark };
        _ = default_delete_Benchmark::new_Trace_Static_Benchmark_0(*unique_ptr_Trace_Static_Benchmark::get_deleter(
            __u,
        ));
        this
    }
}

impl unique_ptr_BinaryTrees_V1_Benchmark {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<BinaryTrees_V1_Benchmark>()); }
}

impl unique_ptr_Allocate_Large_Benchmark {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<Allocate_Large_Benchmark>()); }
}

impl unique_ptr_Allocate_Tiny_Benchmark {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<Allocate_Tiny_Benchmark>()); }
}

impl unique_ptr_Trace_Dynamic_Benchmark {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<Trace_Dynamic_Benchmark>()); }
}

impl unique_ptr_Trace_Static_Benchmark {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<Trace_Static_Benchmark>()); }
}

impl unique_ptr_BinaryTrees_V1_Benchmark {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_BinaryTrees_V1_Benchmark {
        this as *mut default_delete_BinaryTrees_V1_Benchmark
    }
}

impl unique_ptr_Allocate_Large_Benchmark {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_Allocate_Large_Benchmark {
        this as *mut default_delete_Allocate_Large_Benchmark
    }
}

impl unique_ptr_Allocate_Tiny_Benchmark {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_Allocate_Tiny_Benchmark {
        this as *mut default_delete_Allocate_Tiny_Benchmark
    }
}

impl unique_ptr_Trace_Dynamic_Benchmark {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_Trace_Dynamic_Benchmark {
        this as *mut default_delete_Trace_Dynamic_Benchmark
    }
}

impl unique_ptr_Trace_Static_Benchmark {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_Trace_Static_Benchmark {
        this as *mut default_delete_Trace_Static_Benchmark
    }
}

impl unique_ptr_BinaryTrees_V1_Benchmark {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut BinaryTrees_V1_Benchmark {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<BinaryTrees_V1_Benchmark>();
        t
    }
}

impl unique_ptr_Allocate_Large_Benchmark {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut Allocate_Large_Benchmark {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<Allocate_Large_Benchmark>();
        t
    }
}

impl unique_ptr_Allocate_Tiny_Benchmark {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut Allocate_Tiny_Benchmark {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<Allocate_Tiny_Benchmark>();
        t
    }
}

impl unique_ptr_Trace_Dynamic_Benchmark {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut Trace_Dynamic_Benchmark {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<Trace_Dynamic_Benchmark>();
        t
    }
}

impl unique_ptr_Trace_Static_Benchmark {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut Trace_Static_Benchmark {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<Trace_Static_Benchmark>();
        t
    }
}

impl unique_ptr_BinaryTrees_V1_Benchmark {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut BinaryTrees_V1_Benchmark) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_BinaryTrees_V1_Benchmark)).call(tmp);
        }
    }
}

impl unique_ptr_Allocate_Large_Benchmark {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut Allocate_Large_Benchmark) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_Allocate_Large_Benchmark)).call(tmp);
        }
    }
}

impl unique_ptr_Allocate_Tiny_Benchmark {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut Allocate_Tiny_Benchmark) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_Allocate_Tiny_Benchmark)).call(tmp);
        }
    }
}

impl unique_ptr_Trace_Dynamic_Benchmark {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut Trace_Dynamic_Benchmark) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_Trace_Dynamic_Benchmark)).call(tmp);
        }
    }
}

impl unique_ptr_Trace_Static_Benchmark {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut Trace_Static_Benchmark) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_Trace_Static_Benchmark)).call(tmp);
        }
    }
}

#[inline]
pub unsafe fn make_unique_BinaryTrees_V1_Benchmark_0() -> unique_ptr_BinaryTrees_V1_Benchmark {
    let p_1 = rt::operator_new(size_of::<BinaryTrees_V1_Benchmark>()) as *mut BinaryTrees_V1_Benchmark;
    BinaryTrees_V1_Benchmark::ctor(p_1);
    unique_ptr_BinaryTrees_V1_Benchmark::new_20ae(p_1)
}

#[inline]
pub unsafe fn make_unique_Allocate_Large_Benchmark_0() -> unique_ptr_Allocate_Large_Benchmark {
    let p_1 = rt::operator_new(size_of::<Allocate_Large_Benchmark>()) as *mut Allocate_Large_Benchmark;
    Allocate_Large_Benchmark::ctor(p_1);
    unique_ptr_Allocate_Large_Benchmark::new_7335(p_1)
}

#[inline]
pub unsafe fn make_unique_Allocate_Tiny_Benchmark_0() -> unique_ptr_Allocate_Tiny_Benchmark {
    let p_1 = rt::operator_new(size_of::<Allocate_Tiny_Benchmark>()) as *mut Allocate_Tiny_Benchmark;
    Allocate_Tiny_Benchmark::ctor(p_1);
    unique_ptr_Allocate_Tiny_Benchmark::new_4523(p_1)
}

#[inline]
pub unsafe fn make_unique_Trace_Dynamic_Benchmark_0() -> unique_ptr_Trace_Dynamic_Benchmark {
    let p_1 = rt::operator_new(size_of::<Trace_Dynamic_Benchmark>()) as *mut Trace_Dynamic_Benchmark;
    Trace_Dynamic_Benchmark::ctor(p_1);
    unique_ptr_Trace_Dynamic_Benchmark::new_3aea(p_1)
}

#[inline]
pub unsafe fn make_unique_Trace_Static_Benchmark_0() -> unique_ptr_Trace_Static_Benchmark {
    let p_1 = rt::operator_new(size_of::<Trace_Static_Benchmark>()) as *mut Trace_Static_Benchmark;
    Trace_Static_Benchmark::ctor(p_1);
    unique_ptr_Trace_Static_Benchmark::new_d05d(p_1)
}
