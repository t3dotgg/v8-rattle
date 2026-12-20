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

use crate::lib::memory::{
    UniquePtrAllocateLargeBenchmark, UniquePtrAllocateTinyBenchmark, UniquePtrBinaryTreesV1Benchmark,
    UniquePtrTraceDynamicBenchmark, UniquePtrTraceStaticBenchmark, default_delete,
};
use crate::test_::benchmarks::cpp::cppgc::allocation_perf::{
    AllocateLargeBenchmark, AllocateLargeBenchmarkVtable, AllocateTinyBenchmark, AllocateTinyBenchmarkVtable,
};
use crate::test_::benchmarks::cpp::cppgc::binary_trees_perf::{BinaryTreesV1Benchmark, BinaryTreesV1BenchmarkVtable};
use crate::test_::benchmarks::cpp::cppgc::trace_perf::{
    TraceDynamicBenchmark, TraceDynamicBenchmarkVtable, TraceStaticBenchmark, TraceStaticBenchmarkVtable,
};

impl default_delete<BinaryTreesV1Benchmark> {
    #[inline]
    pub unsafe fn call_binary_trees_v1_benchmark(self, __ptr: *mut BinaryTreesV1Benchmark) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const BinaryTreesV1BenchmarkVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<AllocateLargeBenchmark> {
    #[inline]
    pub unsafe fn call_allocate_large_benchmark(self, __ptr: *mut AllocateLargeBenchmark) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const AllocateLargeBenchmarkVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<AllocateTinyBenchmark> {
    #[inline]
    pub unsafe fn call_allocate_tiny_benchmark(self, __ptr: *mut AllocateTinyBenchmark) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const AllocateTinyBenchmarkVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TraceDynamicBenchmark> {
    #[inline]
    pub unsafe fn call_trace_dynamic_benchmark(self, __ptr: *mut TraceDynamicBenchmark) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TraceDynamicBenchmarkVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TraceStaticBenchmark> {
    #[inline]
    pub unsafe fn call_trace_static_benchmark(self, __ptr: *mut TraceStaticBenchmark) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TraceStaticBenchmarkVtable)).delete)(__ptr);
        }
    }
}

impl UniquePtrBinaryTreesV1Benchmark {
    #[inline]
    pub unsafe fn reset_binary_trees_v1_benchmark(this: *mut Self, __p: *mut BinaryTreesV1Benchmark) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<BinaryTreesV1Benchmark> { _empty: 0, _of: std::marker::PhantomData }
                .call_binary_trees_v1_benchmark(tmp);
        }
    }
}

impl UniquePtrAllocateLargeBenchmark {
    #[inline]
    pub unsafe fn reset_allocate_large_benchmark(this: *mut Self, __p: *mut AllocateLargeBenchmark) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<AllocateLargeBenchmark> { _empty: 0, _of: std::marker::PhantomData }
                .call_allocate_large_benchmark(tmp);
        }
    }
}

impl UniquePtrAllocateTinyBenchmark {
    #[inline]
    pub unsafe fn reset_allocate_tiny_benchmark(this: *mut Self, __p: *mut AllocateTinyBenchmark) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<AllocateTinyBenchmark> { _empty: 0, _of: std::marker::PhantomData }
                .call_allocate_tiny_benchmark(tmp);
        }
    }
}

impl UniquePtrTraceDynamicBenchmark {
    #[inline]
    pub unsafe fn reset_trace_dynamic_benchmark(this: *mut Self, __p: *mut TraceDynamicBenchmark) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TraceDynamicBenchmark> { _empty: 0, _of: std::marker::PhantomData }
                .call_trace_dynamic_benchmark(tmp);
        }
    }
}

impl UniquePtrTraceStaticBenchmark {
    #[inline]
    pub unsafe fn reset_trace_static_benchmark(this: *mut Self, __p: *mut TraceStaticBenchmark) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TraceStaticBenchmark> { _empty: 0, _of: std::marker::PhantomData }
                .call_trace_static_benchmark(tmp);
        }
    }
}

impl rt::Destroy for UniquePtrBinaryTreesV1Benchmark {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBinaryTreesV1Benchmark) {
        UniquePtrBinaryTreesV1Benchmark::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrAllocateLargeBenchmark {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrAllocateLargeBenchmark) {
        UniquePtrAllocateLargeBenchmark::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrAllocateTinyBenchmark {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrAllocateTinyBenchmark) {
        UniquePtrAllocateTinyBenchmark::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTraceDynamicBenchmark {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTraceDynamicBenchmark) {
        UniquePtrTraceDynamicBenchmark::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTraceStaticBenchmark {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTraceStaticBenchmark) {
        UniquePtrTraceStaticBenchmark::destroy::<(), (), ()>(this)
    }
}
