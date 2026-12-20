// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/benchmarks/cpp/empty.cc

use crate::test_::benchmarks::cpp::copies::lib::__memory::unique_ptr::{make_unique_b106, unique_ptr_Benchmark};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::benchmark_api::Benchmark;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::state::{
    State, State_StateIterator, State_StateIterator_Value,
};
use crate::third_party::google_benchmark_chrome::src::src::benchmark_register::RegisterBenchmarkInternal;

pub unsafe fn BM_Empty(state: *mut State) {
    let mut begin_1 = State::begin(state);
    let end_1 = State::end(state);
    while begin_1.op_ne(&raw const end_1) {
        let unused_: State_StateIterator_Value = begin_1.op_deref();
        State_StateIterator::op_inc(&raw mut begin_1);
    }
}

pub static benchmark_uniq_2_benchmark_: rt::Late<*const Benchmark> = rt::Late::zeroed();

pub unsafe fn start_benchmark_uniq_2_benchmark_() {
    *benchmark_uniq_2_benchmark_.start() = {
        RegisterBenchmarkInternal(unique_ptr_Benchmark::new_b470(
            &mut rt::scoped(make_unique_b106(
                c"BM_Empty".as_ptr() as *const [i8; 9],
                &mut Some(BM_Empty as unsafe fn(*mut State)),
            ))
            .0,
        ))
    };
}
