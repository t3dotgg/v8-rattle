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

use crate::lib::__functional::function::{__Cr_function_703b7, __Cr_function_8eaa9, __policy_storage};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::unique_ptr_ThreadRunnerBase;
use crate::lib::__vector::vector::{vector_Statistics, vector_i32, vector_string, vector_vector_isize};
use crate::lib::string::basic_string;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::state::State;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::{AggregationReportMode, BigO};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::types::TimeUnit;
use crate::third_party::google_benchmark_chrome::src::src::benchmark::InitializeStreams;

pub static kDefaultMinTimeStr: rt::Const<[i8; 5]> = rt::Const::new(rt::chars(b"0.5s"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadRunnerBase_vtable {
    pub destroy: unsafe fn(*mut ThreadRunnerBase),
    pub delete: unsafe fn(*mut ThreadRunnerBase),
    pub RunThreads: unsafe fn(*mut ThreadRunnerBase, *const __Cr_function_703b7<*const __policy_storage, i32>),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadRunnerBase {
    pub vptr: *const rt::Table,
}

pub static ThreadRunnerBase_VTABLE: rt::Const<(rt::VTable<ThreadRunnerBase_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadRunnerBase_vtable {
        destroy: ThreadRunnerBase::dtor,
        delete: |p0| unsafe {
            ThreadRunnerBase::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        RunThreads: |p0, p1| rt::pure_virtual(),
    },
},));

impl ThreadRunnerBase {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const ThreadRunnerBase_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Benchmark_vtable {
    pub destroy: unsafe fn(*mut Benchmark),
    pub delete: unsafe fn(*mut Benchmark),
    pub Run: unsafe fn(*mut Benchmark, *mut State),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Benchmark {
    pub vptr: *const rt::Table,
    pub name_: basic_string<i8>,
    pub aggregation_report_mode_: AggregationReportMode,
    pub arg_names_: vector_string,
    pub args_: vector_vector_isize,
    pub time_unit_: TimeUnit,
    pub use_default_time_unit_: bool,
    pub range_multiplier_: i32,
    pub min_time_: f64,
    pub min_warmup_time_: f64,
    pub iterations_: isize,
    pub repetitions_: i32,
    pub measure_process_cpu_time_: bool,
    pub use_real_time_: bool,
    pub use_manual_time_: bool,
    pub complexity_: BigO,
    pub complexity_lambda_: Option<unsafe fn(isize) -> f64>,
    pub statistics_: vector_Statistics,
    pub thread_counts_: vector_i32,
    pub setup_: __Cr_function_703b7<*const __policy_storage, *const State>,
    pub teardown_: __Cr_function_703b7<*const __policy_storage, *const State>,
    pub threadrunner_: __Cr_function_8eaa9<i32, unique_ptr_ThreadRunnerBase>,
}

pub static Benchmark_VTABLE: rt::Const<(rt::VTable<Benchmark_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Benchmark_vtable {
        destroy: Benchmark::dtor,
        delete: |p0| unsafe {
            Benchmark::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: |p0, p1| rt::pure_virtual(),
    },
},));

pub static stream_init_anchor: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_stream_init_anchor() { *stream_init_anchor.p() = InitializeStreams(); }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionBenchmark {
    pub base: Benchmark,
    pub func_: Option<unsafe fn(*mut State)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionBenchmark_vtable {
    pub destroy: unsafe fn(*mut FunctionBenchmark),
    pub delete: unsafe fn(*mut FunctionBenchmark),
    pub Run: unsafe fn(*mut FunctionBenchmark, *mut State),
}

pub static FunctionBenchmark_VTABLE: rt::Const<(rt::VTable<FunctionBenchmark_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FunctionBenchmark_vtable {
            destroy: FunctionBenchmark::dtor,
            delete: |p0| unsafe {
                FunctionBenchmark::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: FunctionBenchmark::Run,
        },
    },));

impl FunctionBenchmark {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Benchmark::dtor(this as *mut Benchmark); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, name: *const basic_string<i8>, func: Option<unsafe fn(*mut State)>) {
        Benchmark::ctor(this as *mut Benchmark, name);
        (*this).base.vptr = &raw const FunctionBenchmark_VTABLE.0.0.slots as *const rt::Table;
        (*this).func_ = func;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Fixture {
    pub base: Benchmark,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Fixture_vtable {
    pub destroy: unsafe fn(*mut Fixture),
    pub delete: unsafe fn(*mut Fixture),
    pub Run: unsafe fn(*mut Fixture, *mut State),
    pub SetUp: unsafe fn(*mut Fixture, *const State),
    pub TearDown: unsafe fn(*mut Fixture, *const State),
    pub SetUp_2: unsafe fn(*mut Fixture, *mut State),
    pub TearDown_2: unsafe fn(*mut Fixture, *mut State),
    pub BenchmarkCase: unsafe fn(*mut Fixture, *mut State),
}

pub static Fixture_VTABLE: rt::Const<(rt::VTable<Fixture_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Fixture_vtable {
        destroy: Fixture::dtor,
        delete: |p0| unsafe {
            Fixture::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: Fixture::Run,
        SetUp: Fixture::benchmark_SetUp_State_ref_f0140,
        TearDown: Fixture::benchmark_TearDown_State_ref_170b5,
        SetUp_2: Fixture::benchmark_SetUp_State_ref_c10b1,
        TearDown_2: Fixture::benchmark_TearDown_State_ref_1a620,
        BenchmarkCase: |p0, p1| rt::pure_virtual(),
    },
},));

impl Fixture {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Benchmark::dtor(this as *mut Benchmark); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
            Benchmark::ctor(this as *mut Benchmark, t_1.live());
        }
        (*this).base.vptr = &raw const Fixture_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, st: *mut State) {
        ((**(this as *const *const Fixture_vtable)).SetUp_2)(this, st);
        ((**(this as *const *const Fixture_vtable)).BenchmarkCase)(this, st);
        ((**(this as *const *const Fixture_vtable)).TearDown_2)(this, st);
    }

    #[inline]
    pub unsafe fn benchmark_SetUp_State_ref_f0140(this: *mut Self, p1: *const State) {}

    #[inline]
    pub unsafe fn benchmark_TearDown_State_ref_170b5(this: *mut Self, p1: *const State) {}

    #[inline]
    pub unsafe fn benchmark_SetUp_State_ref_c10b1(this: *mut Self, st: *mut State) {
        Self::benchmark_SetUp_State_ref_f0140(this, st);
    }

    #[inline]
    pub unsafe fn benchmark_TearDown_State_ref_1a620(this: *mut Self, st: *mut State) {
        Self::benchmark_TearDown_State_ref_170b5(this, st);
    }
}
