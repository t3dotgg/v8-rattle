// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/benchmarks/cpp/benchmark-main.cc

use crate::include::v8_initialization::V8;
use crate::src::base::logging::V8_Fatal;
use crate::test_::benchmarks::cpp::benchmark_utils::BenchmarkWithIsolate;
use crate::third_party::google_benchmark_chrome::src::src::benchmark::{
    Initialize, PrintDefaultHelp, ReportUnrecognizedArguments, RunSpecifiedBenchmarks, Shutdown,
};

/// Expanded macro BENCHMARK_MAIN() to allow per-process setup.
pub unsafe fn main_(mut argc: i32, argv: *mut *mut i8) -> i32 {
    rt::check!(
        V8::InitializeICUDefaultLocation(*argv.add(0), std::ptr::null::<i8>()),
        V8_Fatal,
        c"v8::V8::InitializeICUDefaultLocation(argv[0])"
    );
    V8::InitializeExternalStartupData(*argv.add(0));
    BenchmarkWithIsolate::InitializeProcess();
    // Contents of BENCHMARK_MAIN().
    Initialize(&raw mut argc, argv, Some(PrintDefaultHelp));
    if ReportUnrecognizedArguments(argc, argv) {
        return 1;
    }
    RunSpecifiedBenchmarks();
    Shutdown();
    BenchmarkWithIsolate::ShutdownProcess();
    0
}
