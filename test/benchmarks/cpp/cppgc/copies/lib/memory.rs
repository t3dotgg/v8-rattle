// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocator_traits.h, third_party/libc++/src/include/__memory/construct_at.h, third_party/libc++/src/include/__memory/unique_ptr.h

use crate::lib::memory::{allocator, allocator_traits, construct_at_with_value, default_delete, unique_ptr};
use crate::lib::string::string;
use crate::lib::tree::TreeNodeCounter;
use crate::lib::tuple::{tuple_0, tuple_1};
use crate::lib::utility::{pair, piecewise_construct_t};
use crate::test_::benchmarks::cpp::cppgc::allocation_perf::{AllocateLargeBenchmark, AllocateTinyBenchmark};
use crate::test_::benchmarks::cpp::cppgc::binary_trees_perf::BinaryTreesV1Benchmark;
use crate::test_::benchmarks::cpp::cppgc::trace_perf::{TraceDynamicBenchmark, TraceStaticBenchmark};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::counter::Counter;
use rt::{Place as _, Ptr, Text as _};

impl allocator_traits<allocator<TreeNodeCounter>> {
    #[inline]
    pub unsafe fn construct_string_allocator(
        p1: allocator<TreeNodeCounter>,
        __p: Ptr<pair<string, Counter>>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<Ptr<string>>,
        __args_3: tuple_0,
    ) {
        __construct_at_pair(__p, __args, __args_2, __args_3);
    }
}

// construct_at

#[inline]
pub unsafe fn construct_at(
    __location: Ptr<TreeNodeCounter>,
    __na: allocator<TreeNodeCounter>,
    __args: piecewise_construct_t,
    __args_2: tuple_1<Ptr<string>>,
    __args_3: tuple_0,
) -> Ptr<TreeNodeCounter> {
    __location.construct_string_move(__na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn __construct_at_value_type(
    __location: Ptr<TreeNodeCounter>,
    __args: allocator<TreeNodeCounter>,
    __args_2: piecewise_construct_t,
    __args_3: tuple_1<Ptr<string>>,
    __args_4: tuple_0,
) -> Ptr<TreeNodeCounter> {
    construct_at(__location, __args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_pair(
    __location: Ptr<pair<string, Counter>>,
    __args: piecewise_construct_t,
    __args_2: tuple_1<Ptr<string>>,
    __args_3: tuple_0,
) -> Ptr<pair<string, Counter>> {
    construct_at_with_value(__location, pair::<string, Counter>::with_pc_counter_move(__args, __args_2, __args_3))
}

impl default_delete<BinaryTreesV1Benchmark> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<BinaryTreesV1Benchmark>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<AllocateLargeBenchmark> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<AllocateLargeBenchmark>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<AllocateTinyBenchmark> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<AllocateTinyBenchmark>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TraceDynamicBenchmark> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TraceDynamicBenchmark>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TraceStaticBenchmark> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TraceStaticBenchmark>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl rt::Destroy for unique_ptr<BinaryTreesV1Benchmark, default_delete<BinaryTreesV1Benchmark>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<BinaryTreesV1Benchmark, default_delete<BinaryTreesV1Benchmark>>) {
        unique_ptr::<BinaryTreesV1Benchmark, default_delete<BinaryTreesV1Benchmark>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<AllocateLargeBenchmark, default_delete<AllocateLargeBenchmark>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<AllocateLargeBenchmark, default_delete<AllocateLargeBenchmark>>) {
        unique_ptr::<AllocateLargeBenchmark, default_delete<AllocateLargeBenchmark>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<AllocateTinyBenchmark, default_delete<AllocateTinyBenchmark>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<AllocateTinyBenchmark, default_delete<AllocateTinyBenchmark>>) {
        unique_ptr::<AllocateTinyBenchmark, default_delete<AllocateTinyBenchmark>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TraceDynamicBenchmark, default_delete<TraceDynamicBenchmark>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TraceDynamicBenchmark, default_delete<TraceDynamicBenchmark>>) {
        unique_ptr::<TraceDynamicBenchmark, default_delete<TraceDynamicBenchmark>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TraceStaticBenchmark, default_delete<TraceStaticBenchmark>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TraceStaticBenchmark, default_delete<TraceStaticBenchmark>>) {
        unique_ptr::<TraceStaticBenchmark, default_delete<TraceStaticBenchmark>>::destroy::<(), (), (), ()>(&*this)
    }
}

#[inline]
pub unsafe fn make_unique_binary_trees_v1_benchmark()
-> unique_ptr<BinaryTreesV1Benchmark, default_delete<BinaryTreesV1Benchmark>> {
    let p = rt::operator_new(size_of::<BinaryTreesV1Benchmark>()).cast::<BinaryTreesV1Benchmark>();
    p.construct();
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_allocate_large_benchmark()
-> unique_ptr<AllocateLargeBenchmark, default_delete<AllocateLargeBenchmark>> {
    let p = rt::operator_new(size_of::<AllocateLargeBenchmark>()).cast::<AllocateLargeBenchmark>();
    p.construct();
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_allocate_tiny_benchmark()
-> unique_ptr<AllocateTinyBenchmark, default_delete<AllocateTinyBenchmark>> {
    let p = rt::operator_new(size_of::<AllocateTinyBenchmark>()).cast::<AllocateTinyBenchmark>();
    p.construct();
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_trace_dynamic_benchmark()
-> unique_ptr<TraceDynamicBenchmark, default_delete<TraceDynamicBenchmark>> {
    let p = rt::operator_new(size_of::<TraceDynamicBenchmark>()).cast::<TraceDynamicBenchmark>();
    p.construct();
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_trace_static_benchmark()
-> unique_ptr<TraceStaticBenchmark, default_delete<TraceStaticBenchmark>> {
    let p = rt::operator_new(size_of::<TraceStaticBenchmark>()).cast::<TraceStaticBenchmark>();
    p.construct();
    unique_ptr::with_ptr(p)
}
