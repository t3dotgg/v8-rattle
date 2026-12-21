// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/benchmarks/cpp/cppgc/benchmark_main.cc

use crate::test_::benchmarks::cpp::cppgc::benchmark_utils::BenchmarkWithHeap;
use crate::third_party::google_benchmark_chrome::src::src::benchmark::{
    initialize, print_default_help, report_unrecognized_arguments, run_specified_benchmarks, shutdown,
};
use rt::{Place as _, Ptr, Text as _};

/// Expanded macro BENCHMARK_MAIN() to allow per-process setup.
pub unsafe fn main_(mut argc: i32, argv: Ptr<Ptr<i8>>) -> i32 {
    BenchmarkWithHeap::initialize_process();
    // Contents of BENCHMARK_MAIN().
    initialize(argc.p(), argv, Some(print_default_help));
    if report_unrecognized_arguments(argc, argv) {
        return 1;
    }
    run_specified_benchmarks();
    shutdown();
    BenchmarkWithHeap::shutdown_process();
    0
}
