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

use std::ptr;
use crate::lib::functional::{__policy_storage, function, function_14};
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::vector::{VectorIsizeVector, vector};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::state::State;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::{
    AggregationReportMode, BigO, Statistics,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::types::TimeUnit;
use crate::third_party::google_benchmark_chrome::src::src::benchmark::initialize_streams;
use rt::{Place as _, Ptr, Text as _};

pub static DEFAULT_MIN_TIME_STR: rt::Const<[i8; 5]> = rt::Const::new(rt::chars(b"0.5s"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadRunnerBase {
    pub vptr: Ptr<rt::Table>,
}

impl ThreadRunnerBase {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(THREAD_RUNNER_BASE_VTABLE)) } }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ThreadRunnerBaseVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}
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
    type_info: ptr::null(),
    slots: ThreadRunnerBaseVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run_threads: |p0, p1| rt::pure_virtual(),
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Benchmark {
    pub vptr: Ptr<rt::Table>,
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
    pub unsafe fn run(&self, state: Ptr<State>) {
        ((*self.p().cast::<Ptr<BenchmarkVtable>>()).run)(self.p().raw(), state.raw())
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
    type_info: ptr::null(),
    slots: BenchmarkVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0, p1| rt::pure_virtual(),
    },
},));

pub static STREAM_INIT_ANCHOR: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_stream_init_anchor() { *STREAM_INIT_ANCHOR.p().m() = initialize_streams(); }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionBenchmark {
    pub base: Benchmark,
    pub func: Option<unsafe fn(*mut State)>,
}

rt::derives!(FunctionBenchmark, base: Benchmark);

impl FunctionBenchmark {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<FunctionBenchmarkVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Benchmark::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, name: Ptr<string>, func: Option<unsafe fn(*mut State)>) {
        Benchmark::construct(self, name);
        self.m().vptr = Ptr::new(rt::table!(FUNCTION_BENCHMARK_VTABLE));
        self.m().func = func;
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
        type_info: ptr::null(),
        slots: FunctionBenchmarkVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0, p1| unsafe { (*p0).run(Ptr::new(p1)) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Fixture {
    pub base: Benchmark,
}

rt::derives!(Fixture, base: Benchmark);

impl Fixture {
    #[inline]
    pub unsafe fn destroy(&self) { Benchmark::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self) {
        Benchmark::construct(
            self,
            Ptr::to(&mut rt::scoped(string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>))).0),
        );
        self.m().vptr = Ptr::new(rt::table!(FIXTURE_VTABLE));
    }

    #[inline]
    pub unsafe fn run(&self, st: Ptr<State>) {
        self.dyn_set_up(st);
        self.benchmark_case(st);
        self.dyn_tear_down(st);
    }

    #[inline]
    pub unsafe fn set_up(&self, p1: Ptr<State>) {}

    #[inline]
    pub unsafe fn tear_down(&self, p1: Ptr<State>) {}

    #[inline(always)]
    pub unsafe fn dyn_set_up(&self, st: Ptr<State>) {
        ((*self.p().cast::<Ptr<FixtureVtable>>()).set_up_2)(self.p().raw(), st.raw())
    }

    #[inline]
    pub unsafe fn set_up_mut(&self, st: Ptr<State>) { self.set_up(st); }

    #[inline(always)]
    pub unsafe fn dyn_tear_down(&self, st: Ptr<State>) {
        ((*self.p().cast::<Ptr<FixtureVtable>>()).tear_down_2)(self.p().raw(), st.raw())
    }

    #[inline]
    pub unsafe fn tear_down_mut(&self, st: Ptr<State>) { self.tear_down(st); }

    #[inline(always)]
    pub unsafe fn benchmark_case(&self, p1: Ptr<State>) {
        ((*self.p().cast::<Ptr<FixtureVtable>>()).benchmark_case)(self.p().raw(), p1.raw())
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
    type_info: ptr::null(),
    slots: FixtureVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0, p1| unsafe { (*p0).run(Ptr::new(p1)) },
        set_up: |p0, p1| unsafe { (*p0).set_up(Ptr::new(p1)) },
        tear_down: |p0, p1| unsafe { (*p0).tear_down(Ptr::new(p1)) },
        set_up_2: |p0, p1| unsafe { (*p0).set_up_mut(Ptr::new(p1)) },
        tear_down_2: |p0, p1| unsafe { (*p0).tear_down_mut(Ptr::new(p1)) },
        benchmark_case: |p0, p1| rt::pure_virtual(),
    },
},));
