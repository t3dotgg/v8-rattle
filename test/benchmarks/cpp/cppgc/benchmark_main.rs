// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/benchmarks/cpp/cppgc/benchmark_main.cc

use crate::test_::benchmarks::cpp::cppgc::benchmark_utils::BenchmarkWithHeap;
use crate::third_party::google_benchmark_chrome::src::src::benchmark::{
    Initialize, PrintDefaultHelp, ReportUnrecognizedArguments, RunSpecifiedBenchmarks, Shutdown,
};

/// Expanded macro BENCHMARK_MAIN() to allow per-process setup.
pub unsafe fn main_(mut argc: i32, argv: *mut *mut i8) -> i32 {
    BenchmarkWithHeap::InitializeProcess();
    // Contents of BENCHMARK_MAIN().
    Initialize(&raw mut argc, argv, Some(PrintDefaultHelp));
    if ReportUnrecognizedArguments(argc, argv) {
        return 1;
    }
    RunSpecifiedBenchmarks();
    Shutdown();
    BenchmarkWithHeap::ShutdownProcess();
    0
}
