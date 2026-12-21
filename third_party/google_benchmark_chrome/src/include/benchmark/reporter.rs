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
// From third_party/google_benchmark_chrome/src/include/benchmark/reporter.h

use std::ptr;
use crate::include::v8_maybe::New;
use crate::lib::map::UserCounters;
use crate::lib::memory::{allocator, unique_ptr_2};
use crate::lib::ostream::ostream;
use crate::lib::set::SetStringString;
use crate::lib::string::string;
use crate::lib::tree::{TreeNodeCounter, __tree_node_destructor};
use crate::lib::vector::vector;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::managers::MemoryManagerResult;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::{
    BigO, Skipped, StatisticUnit, Statistics,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::sysinfo::{CPUInfo, SystemInfo};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::types::TimeUnit;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_api_internal::BenchmarkInstance;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BenchmarkName {
    pub function_name: string,
    pub args: string,
    pub min_time: string,
    pub min_warmup_time: string,
    pub iterations: string,
    pub repetitions: string,
    pub time_type: string,
    pub threads: string,
}

impl BenchmarkName {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().function_name = string::new();
        self.m().args = string::new();
        self.m().min_time = string::new();
        self.m().min_warmup_time = string::new();
        self.m().iterations = string::new();
        self.m().repetitions = string::new();
        self.m().time_type = string::new();
        self.m().threads = string::new();
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        self.m().function_name = string::new_copy(other.function_name.p());
        self.m().args = string::new_copy(other.args.p());
        self.m().min_time = string::new_copy(other.min_time.p());
        self.m().min_warmup_time = string::new_copy(other.min_warmup_time.p());
        self.m().iterations = string::new_copy(other.iterations.p());
        self.m().repetitions = string::new_copy(other.repetitions.p());
        self.m().time_type = string::new_copy(other.time_type.p());
        self.m().threads = string::new_copy(other.threads.p());
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().function_name = string::new_move(other.function_name.p());
        self.m().args = string::new_move(other.args.p());
        self.m().min_time = string::new_move(other.min_time.p());
        self.m().min_warmup_time = string::new_move(other.min_warmup_time.p());
        self.m().iterations = string::new_move(other.iterations.p());
        self.m().repetitions = string::new_move(other.repetitions.p());
        self.m().time_type = string::new_move(other.time_type.p());
        self.m().threads = string::new_move(other.threads.p());
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.function_name.assign_move(other.function_name.p());
        self.args.assign_move(other.args.p());
        self.min_time.assign_move(other.min_time.p());
        self.min_warmup_time.assign_move(other.min_warmup_time.p());
        self.iterations.assign_move(other.iterations.p());
        self.repetitions.assign_move(other.repetitions.p());
        self.time_type.assign_move(other.time_type.p());
        self.threads.assign_move(other.threads.p());
        self.p()
    }

    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.function_name.assign_str_str_2(other.function_name.p());
        self.args.assign_str_str_2(other.args.p());
        self.min_time.assign_str_str_2(other.min_time.p());
        self.min_warmup_time.assign_str_str_2(other.min_warmup_time.p());
        self.iterations.assign_str_str_2(other.iterations.p());
        self.repetitions.assign_str_str_2(other.repetitions.p());
        self.time_type.assign_str_str_2(other.time_type.p());
        self.threads.assign_str_str_2(other.threads.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.threads.destroy();
        self.time_type.destroy();
        self.repetitions.destroy();
        self.iterations.destroy();
        self.min_warmup_time.destroy();
        self.min_time.destroy();
        self.args.destroy();
        self.function_name.destroy();
    }
}

impl rt::Destroy for BenchmarkName {
    #[inline(always)]
    unsafe fn destroy(this: *mut BenchmarkName) { BenchmarkName::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BenchmarkReporter {
    pub vptr: Ptr<rt::Table>,
    pub output_stream: Ptr<ostream>,
    pub error_stream: Ptr<ostream>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BenchmarkReporterContext {
    pub cpu_info: Ptr<CPUInfo>,
    pub sys_info: Ptr<SystemInfo>,
    pub name_field_width: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BenchmarkReporterRun {
    pub run_name: BenchmarkName,
    pub family_index: isize,
    pub per_family_instance_index: isize,
    pub run_type: RunType,
    pub aggregate_name: string,
    pub aggregate_unit: StatisticUnit,
    pub report_label: string,
    pub skipped: Skipped,
    pub skip_message: string,
    pub iterations: isize,
    pub threads: isize,
    pub repetition_index: isize,
    pub repetitions: isize,
    pub time_unit: TimeUnit,
    pub real_accumulated_time: f64,
    pub cpu_accumulated_time: f64,
    pub max_heapbytes_used: f64,
    pub use_real_time_for_initial_big_o: bool,
    pub complexity: BigO,
    pub complexity_lambda: Option<unsafe fn(isize) -> f64>,
    pub complexity_n: isize,
    pub statistics: Ptr<vector<Statistics, allocator<Statistics>>>,
    pub report_big_o: bool,
    pub report_rms: bool,
    pub counters: UserCounters,
    pub memory_result: MemoryManagerResult,
    pub allocs_per_iter: f64,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RunType {
    RT_Iteration,
    RT_Aggregate,
}

impl BenchmarkReporterRun {
    pub const NO_REPETITION_INDEX: isize = -1;

    #[inline]
    pub unsafe fn construct(&self) {
        self.run_name.construct();
        self.m().run_type = RunType::RT_Iteration;
        self.m().aggregate_name = string::new();
        self.m().aggregate_unit = StatisticUnit::Time;
        self.m().report_label = string::new();
        self.m().skipped = Skipped::NotSkipped;
        self.m().skip_message = string::new();
        self.m().iterations = 1;
        self.m().threads = 1;
        self.m().time_unit = TimeUnit::Nanosecond;
        self.m().real_accumulated_time = 0.0;
        self.m().cpu_accumulated_time = 0.0;
        self.m().max_heapbytes_used = 0.0;
        self.m().use_real_time_for_initial_big_o = false;
        self.m().complexity = BigO::ONone;
        self.m().complexity_lambda = None;
        self.m().complexity_n = 0;
        self.m().statistics = Ptr::null();
        self.m().report_big_o = false;
        self.m().report_rms = false;
        self.counters.construct();
        self.m().memory_result = MemoryManagerResult::new();
        self.m().allocs_per_iter = 0.0;
    }
}

impl rt::Destroy for BenchmarkReporterRun {
    #[inline(always)]
    unsafe fn destroy(this: *mut BenchmarkReporterRun) { BenchmarkReporterRun::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerFamilyRunReports {
    pub num_runs_total: i32,
    pub num_runs_done: i32,
    pub runs: vector<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>,
}

impl PerFamilyRunReports {
    #[inline]
    pub unsafe fn new() -> Self { Self { num_runs_total: 0, num_runs_done: 0, runs: vector::new() } }
}

impl BenchmarkReporterRun {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.run_name.construct_move(other.run_name.p());
        self.m().family_index = other.family_index;
        self.m().per_family_instance_index = other.per_family_instance_index;
        self.m().run_type = other.run_type;
        self.m().aggregate_name = string::new_move(other.aggregate_name.p());
        self.m().aggregate_unit = other.aggregate_unit;
        self.m().report_label = string::new_move(other.report_label.p());
        self.m().skipped = other.skipped;
        self.m().skip_message = string::new_move(other.skip_message.p());
        self.m().iterations = other.iterations;
        self.m().threads = other.threads;
        self.m().repetition_index = other.repetition_index;
        self.m().repetitions = other.repetitions;
        self.m().time_unit = other.time_unit;
        self.m().real_accumulated_time = other.real_accumulated_time;
        self.m().cpu_accumulated_time = other.cpu_accumulated_time;
        self.m().max_heapbytes_used = other.max_heapbytes_used;
        self.m().use_real_time_for_initial_big_o = other.use_real_time_for_initial_big_o;
        self.m().complexity = other.complexity;
        self.m().complexity_lambda = other.complexity_lambda;
        self.m().complexity_n = other.complexity_n;
        self.m().statistics = other.statistics;
        self.m().report_big_o = other.report_big_o;
        self.m().report_rms = other.report_rms;
        self.counters.construct_move(other.counters.p());
        self.m().memory_result = other.memory_result;
        self.m().allocs_per_iter = other.allocs_per_iter;
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        self.run_name.construct_copy(other.run_name.p());
        self.m().family_index = other.family_index;
        self.m().per_family_instance_index = other.per_family_instance_index;
        self.m().run_type = other.run_type;
        self.m().aggregate_name = string::new_copy(other.aggregate_name.p());
        self.m().aggregate_unit = other.aggregate_unit;
        self.m().report_label = string::new_copy(other.report_label.p());
        self.m().skipped = other.skipped;
        self.m().skip_message = string::new_copy(other.skip_message.p());
        self.m().iterations = other.iterations;
        self.m().threads = other.threads;
        self.m().repetition_index = other.repetition_index;
        self.m().repetitions = other.repetitions;
        self.m().time_unit = other.time_unit;
        self.m().real_accumulated_time = other.real_accumulated_time;
        self.m().cpu_accumulated_time = other.cpu_accumulated_time;
        self.m().max_heapbytes_used = other.max_heapbytes_used;
        self.m().use_real_time_for_initial_big_o = other.use_real_time_for_initial_big_o;
        self.m().complexity = other.complexity;
        self.m().complexity_lambda = other.complexity_lambda;
        self.m().complexity_n = other.complexity_n;
        self.m().statistics = other.statistics;
        self.m().report_big_o = other.report_big_o;
        self.m().report_rms = other.report_rms;
        self.counters
            .construct_copy::<unique_ptr_2<TreeNodeCounter, __tree_node_destructor<allocator<TreeNodeCounter>>>>(
                other.counters.p(),
            );
        self.m().memory_result = other.memory_result;
        self.m().allocs_per_iter = other.allocs_per_iter;
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.run_name.assign_move(other.run_name.p());
        self.m().family_index = other.family_index;
        self.m().per_family_instance_index = other.per_family_instance_index;
        self.m().run_type = other.run_type;
        self.aggregate_name.assign_move(other.aggregate_name.p());
        self.m().aggregate_unit = other.aggregate_unit;
        self.report_label.assign_move(other.report_label.p());
        self.m().skipped = other.skipped;
        self.skip_message.assign_move(other.skip_message.p());
        self.m().iterations = other.iterations;
        self.m().threads = other.threads;
        self.m().repetition_index = other.repetition_index;
        self.m().repetitions = other.repetitions;
        self.m().time_unit = other.time_unit;
        self.m().real_accumulated_time = other.real_accumulated_time;
        self.m().cpu_accumulated_time = other.cpu_accumulated_time;
        self.m().max_heapbytes_used = other.max_heapbytes_used;
        self.m().use_real_time_for_initial_big_o = other.use_real_time_for_initial_big_o;
        self.m().complexity = other.complexity;
        self.m().complexity_lambda = other.complexity_lambda;
        self.m().complexity_n = other.complexity_n;
        self.m().statistics = other.statistics;
        self.m().report_big_o = other.report_big_o;
        self.m().report_rms = other.report_rms;
        self.counters.assign_move::<()>(other.counters.p());
        self.m().memory_result = other.memory_result;
        self.m().allocs_per_iter = other.allocs_per_iter;
        self.p()
    }

    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.run_name.assign(other.run_name.p());
        self.m().family_index = other.family_index;
        self.m().per_family_instance_index = other.per_family_instance_index;
        self.m().run_type = other.run_type;
        self.aggregate_name.assign_str_str_2(other.aggregate_name.p());
        self.m().aggregate_unit = other.aggregate_unit;
        self.report_label.assign_str_str_2(other.report_label.p());
        self.m().skipped = other.skipped;
        self.skip_message.assign_str_str_2(other.skip_message.p());
        self.m().iterations = other.iterations;
        self.m().threads = other.threads;
        self.m().repetition_index = other.repetition_index;
        self.m().repetitions = other.repetitions;
        self.m().time_unit = other.time_unit;
        self.m().real_accumulated_time = other.real_accumulated_time;
        self.m().cpu_accumulated_time = other.cpu_accumulated_time;
        self.m().max_heapbytes_used = other.max_heapbytes_used;
        self.m().use_real_time_for_initial_big_o = other.use_real_time_for_initial_big_o;
        self.m().complexity = other.complexity;
        self.m().complexity_lambda = other.complexity_lambda;
        self.m().complexity_n = other.complexity_n;
        self.m().statistics = other.statistics;
        self.m().report_big_o = other.report_big_o;
        self.m().report_rms = other.report_rms;
        self.counters.assign::<unique_ptr_2<TreeNodeCounter, __tree_node_destructor<allocator<TreeNodeCounter>>>>(
            other.counters.p(),
        );
        self.m().memory_result = other.memory_result;
        self.m().allocs_per_iter = other.allocs_per_iter;
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.counters.destroy();
        self.skip_message.destroy();
        self.report_label.destroy();
        self.aggregate_name.destroy();
        self.run_name.destroy();
    }
}

impl PerFamilyRunReports {
    #[inline]
    pub unsafe fn destroy(&self) { self.runs.destroy_2(); }
}

impl BenchmarkReporter {
    #[inline(always)]
    pub unsafe fn report_context(&self, context: Ptr<BenchmarkReporterContext>) -> bool {
        ((*self.p().cast::<Ptr<BenchmarkReporterVtable>>()).report_context)(self.p().raw(), context.raw())
    }

    #[inline]
    pub unsafe fn report_runs_config(&self, p1: f64, p2: bool, p3: isize) {}

    #[inline(always)]
    pub unsafe fn report_runs(&self, report: Ptr<vector<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>>) {
        ((*self.p().cast::<Ptr<BenchmarkReporterVtable>>()).report_runs)(self.p().raw(), report.raw())
    }

    #[inline(always)]
    pub unsafe fn dyn_finalize(&self) { ((*self.p().cast::<Ptr<BenchmarkReporterVtable>>()).finalize)(self.p().raw()) }

    #[inline]
    pub unsafe fn finalize(&self) {}

    #[inline(always)]
    pub unsafe fn dyn_list(&self, benchmarks: Ptr<vector<BenchmarkInstance, allocator<BenchmarkInstance>>>) {
        ((*self.p().cast::<Ptr<BenchmarkReporterVtable>>()).list)(self.p().raw(), benchmarks.raw())
    }

    #[inline]
    pub unsafe fn set_output_stream(&self, out: Ptr<ostream>) { self.m().output_stream = out; }

    #[inline]
    pub unsafe fn set_error_stream(&self, err: Ptr<ostream>) { self.m().error_stream = err; }

    #[inline]
    pub unsafe fn get_output_stream(&self) -> Ptr<ostream> { self.output_stream }

    #[inline]
    pub unsafe fn get_error_stream(&self) -> Ptr<ostream> { self.error_stream }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<BenchmarkReporterVtable>>()).delete)(self.p().raw()) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BenchmarkReporterVtable {
    pub report_context: unsafe fn(*mut BenchmarkReporter, *const BenchmarkReporterContext) -> bool,
    pub report_runs_config: unsafe fn(*mut BenchmarkReporter, f64, bool, isize),
    pub report_runs:
        unsafe fn(*mut BenchmarkReporter, *const vector<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>),
    pub finalize: unsafe fn(*mut BenchmarkReporter),
    pub list: unsafe fn(*mut BenchmarkReporter, *const vector<BenchmarkInstance, allocator<BenchmarkInstance>>),
    pub destroy: unsafe fn(*mut BenchmarkReporter),
    pub delete: unsafe fn(*mut BenchmarkReporter),
}

pub static BENCHMARK_REPORTER_VTABLE: rt::Const<(rt::VTable<BenchmarkReporterVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BenchmarkReporterVtable {
            report_context: |p0, p1| rt::pure_virtual(),
            report_runs_config: |p0, p1, p2, p3| unsafe { (*p0).report_runs_config(p1, p2, p3) },
            report_runs: |p0, p1| rt::pure_virtual(),
            finalize: |p0| unsafe { (*p0).finalize() },
            list: |p0, p1| unsafe { (*p0).list(Ptr::new(p1)) },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

rt::forward!(PerFamilyRunReports as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsoleReporter {
    pub base: BenchmarkReporter,
    pub output_options: OutputOptions,
    pub name_field_width: usize,
    pub prev_counters: UserCounters,
    pub printed_header: bool,
}

rt::derives!(ConsoleReporter, base: BenchmarkReporter);

impl ConsoleReporter {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CONSOLE_REPORTER_VTABLE));
        self.prev_counters.destroy();
        BenchmarkReporter::destroy(self);
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OutputOptions {
    OO_None = 0,
    OO_Color = 1,
    OO_Tabular = 2,
    OO_ColorTabular,
}

impl OutputOptions {
    pub const OO_DEFAULTS: Self = Self::OO_ColorTabular;
}

impl OutputOptions {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::OO_ColorTabular as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl ConsoleReporter {
    #[inline]
    pub unsafe fn construct(&self, opts_: OutputOptions) {
        BenchmarkReporter::construct(self);
        self.m().vptr = Ptr::new(rt::table!(CONSOLE_REPORTER_VTABLE));
        self.m().output_options = opts_;
        self.m().name_field_width = 0;
        self.prev_counters.construct();
        self.m().printed_header = false;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsoleReporterVtable {
    pub report_context: unsafe fn(*mut ConsoleReporter, *const BenchmarkReporterContext) -> bool,
    pub report_runs_config: unsafe fn(*mut ConsoleReporter, f64, bool, isize),
    pub report_runs:
        unsafe fn(*mut ConsoleReporter, *const vector<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>),
    pub finalize: unsafe fn(*mut ConsoleReporter),
    pub list: unsafe fn(*mut ConsoleReporter, *const vector<BenchmarkInstance, allocator<BenchmarkInstance>>),
    pub destroy: unsafe fn(*mut ConsoleReporter),
    pub delete: unsafe fn(*mut ConsoleReporter),
    pub print_run_data: unsafe fn(*mut ConsoleReporter, *const BenchmarkReporterRun),
    pub print_header: unsafe fn(*mut ConsoleReporter, *const BenchmarkReporterRun),
}

pub static CONSOLE_REPORTER_VTABLE: rt::Const<(rt::VTable<ConsoleReporterVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ConsoleReporterVtable {
        report_context: |p0, p1| unsafe { (*p0).report_context(Ptr::new(p1)) },
        report_runs_config: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut BenchmarkReporter).report_runs_config(p1, p2, p3)
        },
        report_runs: |p0, p1| unsafe { (*p0).report_runs(Ptr::new(p1)) },
        finalize: |p0| unsafe { Ptr::new(p0 as *mut BenchmarkReporter).finalize() },
        list: |p0, p1| unsafe { Ptr::new(p0 as *mut BenchmarkReporter).list(Ptr::new(p1)) },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        print_run_data: |p0, p1| unsafe { (*p0).print_run_data(Ptr::new(p1)) },
        print_header: |p0, p1| unsafe { (*p0).print_header(Ptr::new(p1)) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONReporter {
    pub base: BenchmarkReporter,
    pub first_report: bool,
}

rt::derives!(JSONReporter, base: BenchmarkReporter);

impl JSONReporter {
    #[inline]
    pub unsafe fn destroy(&self) { BenchmarkReporter::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self) {
        BenchmarkReporter::construct(self);
        self.m().vptr = Ptr::new(rt::table!(JSON_REPORTER_VTABLE));
        self.m().first_report = true;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONReporterVtable {
    pub report_context: unsafe fn(*mut JSONReporter, *const BenchmarkReporterContext) -> bool,
    pub report_runs_config: unsafe fn(*mut JSONReporter, f64, bool, isize),
    pub report_runs: unsafe fn(*mut JSONReporter, *const vector<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>),
    pub finalize: unsafe fn(*mut JSONReporter),
    pub list: unsafe fn(*mut JSONReporter, *const vector<BenchmarkInstance, allocator<BenchmarkInstance>>),
    pub destroy: unsafe fn(*mut JSONReporter),
    pub delete: unsafe fn(*mut JSONReporter),
}

pub static JSON_REPORTER_VTABLE: rt::Const<(rt::VTable<JSONReporterVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSONReporterVtable {
        report_context: |p0, p1| unsafe { (*p0).report_context(Ptr::new(p1)) },
        report_runs_config: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut BenchmarkReporter).report_runs_config(p1, p2, p3)
        },
        report_runs: |p0, p1| unsafe { (*p0).report_runs(Ptr::new(p1)) },
        finalize: |p0| unsafe { (*p0).finalize() },
        list: |p0, p1| unsafe { (*p0).list(Ptr::new(p1)) },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CSVReporter {
    pub base: BenchmarkReporter,
    pub printed_header: bool,
    pub user_counter_names: SetStringString,
}

rt::derives!(CSVReporter, base: BenchmarkReporter);

impl CSVReporter {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CSV_REPORTER_VTABLE));
        self.user_counter_names.destroy_3();
        BenchmarkReporter::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self) {
        BenchmarkReporter::construct(self);
        self.m().vptr = Ptr::new(rt::table!(CSV_REPORTER_VTABLE));
        self.m().printed_header = false;
        self.user_counter_names.construct();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CSVReporterVtable {
    pub report_context: unsafe fn(*mut CSVReporter, *const BenchmarkReporterContext) -> bool,
    pub report_runs_config: unsafe fn(*mut CSVReporter, f64, bool, isize),
    pub report_runs: unsafe fn(*mut CSVReporter, *const vector<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>),
    pub finalize: unsafe fn(*mut CSVReporter),
    pub list: unsafe fn(*mut CSVReporter, *const vector<BenchmarkInstance, allocator<BenchmarkInstance>>),
    pub destroy: unsafe fn(*mut CSVReporter),
    pub delete: unsafe fn(*mut CSVReporter),
}

pub static CSV_REPORTER_VTABLE: rt::Const<(rt::VTable<CSVReporterVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CSVReporterVtable {
        report_context: |p0, p1| unsafe { (*p0).report_context(Ptr::new(p1)) },
        report_runs_config: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut BenchmarkReporter).report_runs_config(p1, p2, p3)
        },
        report_runs: |p0, p1| unsafe { (*p0).report_runs(Ptr::new(p1)) },
        finalize: |p0| unsafe { Ptr::new(p0 as *mut BenchmarkReporter).finalize() },
        list: |p0, p1| unsafe { (*p0).list(Ptr::new(p1)) },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

#[inline]
pub unsafe fn get_time_unit_string(unit: TimeUnit) -> Ptr<i8> {
    match unit {
        TimeUnit::Second => c"s".p(),
        TimeUnit::Millisecond => c"ms".p(),
        TimeUnit::Microsecond => c"us".p(),
        TimeUnit::Nanosecond => c"ns".p(),
    }
}

#[inline]
pub unsafe fn get_time_unit_multiplier(unit: TimeUnit) -> f64 {
    match unit {
        TimeUnit::Second => 1.0,
        TimeUnit::Millisecond => 1e3,
        TimeUnit::Microsecond => 1e6,
        TimeUnit::Nanosecond => 1e9,
    }
}
