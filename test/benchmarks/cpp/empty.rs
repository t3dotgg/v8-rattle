// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/benchmarks/cpp/empty.cc

use crate::lib::memory::{default_delete, make_unique_with_args_fn_move, unique_ptr};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::benchmark_api::Benchmark;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::state::State;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_register::register_benchmark_internal;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn bm_empty_plain(p0: *mut State) { bm_empty(Ptr::new(p0)) }

pub unsafe fn bm_empty(state: Ptr<State>) {
    let begin = state.begin();
    let end = state.end();
    while begin.ne(end.p()) {
        begin.inc();
    }
}

/// Register the function as a benchmark. The empty benchmark ensures that the
/// framework compiles and links as expected.
pub static BENCHMARK_UNIQ_2_BENCHMARK: rt::Late<Ptr<Benchmark>> = rt::Late::zeroed();

pub unsafe fn start_benchmark_uniq_2_benchmark() {
    *BENCHMARK_UNIQ_2_BENCHMARK.start().m() = {
        register_benchmark_internal(unique_ptr::<Benchmark, default_delete<Benchmark>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_with_args_fn_move::<9>(
                Ptr::new(rt::literal(b"BM_Empty\0")),
                Ptr::to(&mut Some(bm_empty_plain as unsafe fn(*mut State))),
            ))
            .0,
        )))
    };
}
