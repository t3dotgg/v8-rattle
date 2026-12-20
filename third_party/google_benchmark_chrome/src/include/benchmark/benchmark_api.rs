// Copyright 2015 Google Inc. All rights reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/google_benchmark_chrome/src/include/benchmark/benchmark_api.h

use crate::lib::functional::{__policy_storage, function, function_14};
use crate::lib::memory::{Delete, allocator};
use crate::lib::string::string;
use crate::lib::vector::{VectorIsizeVector, vector};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::state::State;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::{
    AggregationReportMode, BigO, Statistics,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::types::TimeUnit;
use crate::third_party::google_benchmark_chrome::src::src::benchmark::initialize_streams;

pub static DEFAULT_MIN_TIME_STR: rt::Const<[i8; 5]> = rt::Const::new(rt::chars(b"0.5s"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadRunnerBase {
    pub vptr: *const rt::Table,
}

impl ThreadRunnerBase {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(THREAD_RUNNER_BASE_VTABLE) } }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ThreadRunnerBaseVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadRunnerBaseVtable {
    pub destroy: unsafe fn(*mut ThreadRunnerBase),
    pub delete: unsafe fn(*mut ThreadRunnerBase),
    pub run_threads: unsafe fn(*mut ThreadRunnerBase, *const function<*const __policy_storage, i32>),
}

pub static THREAD_RUNNER_BASE_VTABLE: rt::Const<(rt::VTable<ThreadRunnerBaseVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadRunnerBaseVtable {
        destroy: ThreadRunnerBase::destroy,
        delete: |p0| unsafe {
            ThreadRunnerBase::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_threads: |p0, p1| rt::pure_virtual(),
    },
},));

rt::forward!(ThreadRunnerBase as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Benchmark {
    pub vptr: *const rt::Table,
    pub name: string,
    pub aggregation_report_mode: AggregationReportMode,
    pub arg_names: vector<string, allocator<string>>,
    pub args: VectorIsizeVector,
    pub time_unit: TimeUnit,
    pub use_default_time_unit: bool,
    pub range_multiplier: i32,
    pub min_time: f64,
    pub min_warmup_time: f64,
    pub iterations: isize,
    pub repetitions: i32,
    pub measure_process_cpu_time: bool,
    pub use_real_time: bool,
    pub use_manual_time: bool,
    pub complexity: BigO,
    pub complexity_lambda: Option<unsafe fn(isize) -> f64>,
    pub statistics: vector<Statistics, allocator<Statistics>>,
    pub thread_counts: vector<i32, allocator<i32>>,
    pub setup: function<*const __policy_storage, *const State>,
    pub teardown: function<*const __policy_storage, *const State>,
    pub threadrunner: function_14,
}

impl Benchmark {
    #[inline(always)]
    pub unsafe fn run(this: *mut Self, state: *mut State) {
        ((**(this as *const *const BenchmarkVtable)).run)(this, state)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BenchmarkVtable {
    pub destroy: unsafe fn(*mut Benchmark),
    pub delete: unsafe fn(*mut Benchmark),
    pub run: unsafe fn(*mut Benchmark, *mut State),
}

pub static BENCHMARK_VTABLE: rt::Const<(rt::VTable<BenchmarkVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BenchmarkVtable {
        destroy: Benchmark::destroy,
        delete: |p0| unsafe {
            Benchmark::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: |p0, p1| rt::pure_virtual(),
    },
},));

pub static STREAM_INIT_ANCHOR: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_stream_init_anchor() { *STREAM_INIT_ANCHOR.p() = initialize_streams(); }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionBenchmark {
    pub base: Benchmark,
    pub func: Option<unsafe fn(*mut State)>,
}

impl FunctionBenchmark {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const FunctionBenchmarkVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Benchmark::destroy(this as *mut Benchmark); }
}

rt::forward!(FunctionBenchmark as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl FunctionBenchmark {
    #[inline]
    pub unsafe fn construct(this: *mut Self, name: *const string, func: Option<unsafe fn(*mut State)>) {
        Benchmark::construct(this as *mut Benchmark, name);
        (*this).base.vptr = rt::table!(FUNCTION_BENCHMARK_VTABLE);
        (*this).func = func;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionBenchmarkVtable {
    pub destroy: unsafe fn(*mut FunctionBenchmark),
    pub delete: unsafe fn(*mut FunctionBenchmark),
    pub run: unsafe fn(*mut FunctionBenchmark, *mut State),
}

pub static FUNCTION_BENCHMARK_VTABLE: rt::Const<(rt::VTable<FunctionBenchmarkVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FunctionBenchmarkVtable {
            destroy: FunctionBenchmark::destroy,
            delete: |p0| unsafe {
                FunctionBenchmark::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: FunctionBenchmark::run,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Fixture {
    pub base: Benchmark,
}

impl Fixture {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Benchmark::destroy(this as *mut Benchmark); }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Benchmark::construct(
            this as *mut Benchmark,
            &rt::scoped(string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
        (*this).base.vptr = rt::table!(FIXTURE_VTABLE);
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, st: *mut State) {
        Self::dyn_set_up(this, st);
        Self::benchmark_case(this, st);
        Self::dyn_tear_down(this, st);
    }

    #[inline]
    pub unsafe fn set_up(this: *mut Self, p1: *const State) {}

    #[inline]
    pub unsafe fn tear_down(this: *mut Self, p1: *const State) {}

    #[inline(always)]
    pub unsafe fn dyn_set_up(this: *mut Self, st: *mut State) {
        ((**(this as *const *const FixtureVtable)).set_up_2)(this, st)
    }

    #[inline]
    pub unsafe fn set_up_mut(this: *mut Self, st: *mut State) { Self::set_up(this, st); }

    #[inline(always)]
    pub unsafe fn dyn_tear_down(this: *mut Self, st: *mut State) {
        ((**(this as *const *const FixtureVtable)).tear_down_2)(this, st)
    }

    #[inline]
    pub unsafe fn tear_down_mut(this: *mut Self, st: *mut State) { Self::tear_down(this, st); }

    #[inline(always)]
    pub unsafe fn benchmark_case(this: *mut Self, p1: *mut State) {
        ((**(this as *const *const FixtureVtable)).benchmark_case)(this, p1)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureVtable {
    pub destroy: unsafe fn(*mut Fixture),
    pub delete: unsafe fn(*mut Fixture),
    pub run: unsafe fn(*mut Fixture, *mut State),
    pub set_up: unsafe fn(*mut Fixture, *const State),
    pub tear_down: unsafe fn(*mut Fixture, *const State),
    pub set_up_2: unsafe fn(*mut Fixture, *mut State),
    pub tear_down_2: unsafe fn(*mut Fixture, *mut State),
    pub benchmark_case: unsafe fn(*mut Fixture, *mut State),
}

pub static FIXTURE_VTABLE: rt::Const<(rt::VTable<FixtureVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FixtureVtable {
        destroy: Fixture::destroy,
        delete: |p0| unsafe {
            Fixture::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: Fixture::run,
        set_up: Fixture::set_up,
        tear_down: Fixture::tear_down,
        set_up_2: Fixture::set_up_mut,
        tear_down_2: Fixture::tear_down_mut,
        benchmark_case: |p0, p1| rt::pure_virtual(),
    },
},));
