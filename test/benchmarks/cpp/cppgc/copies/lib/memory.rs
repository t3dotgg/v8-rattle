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

use crate::lib::memory::{default_delete, unique_ptr};
use crate::test_::benchmarks::cpp::cppgc::allocation_perf::{AllocateLargeBenchmark, AllocateTinyBenchmark};
use crate::test_::benchmarks::cpp::cppgc::binary_trees_perf::BinaryTreesV1Benchmark;
use crate::test_::benchmarks::cpp::cppgc::trace_perf::{TraceDynamicBenchmark, TraceStaticBenchmark};

impl rt::Destroy for unique_ptr<BinaryTreesV1Benchmark, default_delete<BinaryTreesV1Benchmark>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<BinaryTreesV1Benchmark, default_delete<BinaryTreesV1Benchmark>>) {
        unique_ptr::<BinaryTreesV1Benchmark, default_delete<BinaryTreesV1Benchmark>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<AllocateLargeBenchmark, default_delete<AllocateLargeBenchmark>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<AllocateLargeBenchmark, default_delete<AllocateLargeBenchmark>>) {
        unique_ptr::<AllocateLargeBenchmark, default_delete<AllocateLargeBenchmark>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<AllocateTinyBenchmark, default_delete<AllocateTinyBenchmark>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<AllocateTinyBenchmark, default_delete<AllocateTinyBenchmark>>) {
        unique_ptr::<AllocateTinyBenchmark, default_delete<AllocateTinyBenchmark>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TraceDynamicBenchmark, default_delete<TraceDynamicBenchmark>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TraceDynamicBenchmark, default_delete<TraceDynamicBenchmark>>) {
        unique_ptr::<TraceDynamicBenchmark, default_delete<TraceDynamicBenchmark>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TraceStaticBenchmark, default_delete<TraceStaticBenchmark>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TraceStaticBenchmark, default_delete<TraceStaticBenchmark>>) {
        unique_ptr::<TraceStaticBenchmark, default_delete<TraceStaticBenchmark>>::destroy::<(), (), ()>(this)
    }
}
