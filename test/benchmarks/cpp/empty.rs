// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/benchmarks/cpp/empty.cc

use crate::lib::memory::{default_delete, make_unique_with_args_fn, unique_ptr};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::benchmark_api::{Benchmark, FunctionBenchmark};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::state::{State, StateIterator};
use crate::third_party::google_benchmark_chrome::src::src::benchmark_register::register_benchmark_internal;

pub unsafe fn bm_empty(state: *mut State) {
    let mut begin = State::begin(state);
    let end = State::end(state);
    while begin.ne(&raw const end) {
        StateIterator::inc(&raw mut begin);
    }
}

/// Register the function as a benchmark. The empty benchmark ensures that the
/// framework compiles and links as expected.
pub static BENCHMARK_UNIQ_2_BENCHMARK: rt::Late<*const Benchmark> = rt::Late::zeroed();

pub unsafe fn start_benchmark_uniq_2_benchmark() {
    *BENCHMARK_UNIQ_2_BENCHMARK.start() = {
        register_benchmark_internal(unique_ptr::<Benchmark, default_delete<Benchmark>>::from_unique_ptr::<
            unique_ptr<FunctionBenchmark, default_delete<FunctionBenchmark>>,
            FunctionBenchmark,
        >(
            &mut rt::scoped(make_unique_with_args_fn::<9>(
                rt::literal(b"BM_Empty\0"),
                &mut Some(bm_empty as unsafe fn(*mut State)),
            ))
            .0,
        ))
    };
}
