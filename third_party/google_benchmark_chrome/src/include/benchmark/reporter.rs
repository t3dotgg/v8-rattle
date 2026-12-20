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

use crate::experimental::fuzztests::modules_fuzztest::{AssignMove, Destroy};
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::experimental::redline::fast::scope::New;
use crate::lib::map::MapCounter;
use crate::lib::memory::UniquePtrStringValueTypeTreeNodeCounter;
use crate::lib::ostream::basic_ostream;
use crate::lib::set::SetStringString;
use crate::lib::string::basic_string;
use crate::lib::vector::{VectorBenchmarkInstance, VectorBenchmarkReporterRun, VectorStatistics};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::managers::MemoryManagerResult;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::{BigO, Skipped, StatisticUnit};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::sysinfo::{CPUInfo, SystemInfo};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::types::TimeUnit;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BenchmarkName {
    pub function_name: basic_string<i8>,
    pub args: basic_string<i8>,
    pub min_time: basic_string<i8>,
    pub min_warmup_time: basic_string<i8>,
    pub iterations: basic_string<i8>,
    pub repetitions: basic_string<i8>,
    pub time_type: basic_string<i8>,
    pub threads: basic_string<i8>,
}

impl BenchmarkName {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <basic_string<i8>>::construct(&raw mut (*this).function_name);
        <basic_string<i8>>::construct(&raw mut (*this).args);
        <basic_string<i8>>::construct(&raw mut (*this).min_time);
        <basic_string<i8>>::construct(&raw mut (*this).min_warmup_time);
        <basic_string<i8>>::construct(&raw mut (*this).iterations);
        <basic_string<i8>>::construct(&raw mut (*this).repetitions);
        <basic_string<i8>>::construct(&raw mut (*this).time_type);
        <basic_string<i8>>::construct(&raw mut (*this).threads);
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        <basic_string<i8>>::construct_copy(&raw mut (*this).function_name, &raw const (*p1).function_name);
        <basic_string<i8>>::construct_copy(&raw mut (*this).args, &raw const (*p1).args);
        <basic_string<i8>>::construct_copy(&raw mut (*this).min_time, &raw const (*p1).min_time);
        <basic_string<i8>>::construct_copy(&raw mut (*this).min_warmup_time, &raw const (*p1).min_warmup_time);
        <basic_string<i8>>::construct_copy(&raw mut (*this).iterations, &raw const (*p1).iterations);
        <basic_string<i8>>::construct_copy(&raw mut (*this).repetitions, &raw const (*p1).repetitions);
        <basic_string<i8>>::construct_copy(&raw mut (*this).time_type, &raw const (*p1).time_type);
        <basic_string<i8>>::construct_copy(&raw mut (*this).threads, &raw const (*p1).threads);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::construct_move(&raw mut (*this).function_name, &raw mut (*p1).function_name);
        <basic_string<i8>>::construct_move(&raw mut (*this).args, &raw mut (*p1).args);
        <basic_string<i8>>::construct_move(&raw mut (*this).min_time, &raw mut (*p1).min_time);
        <basic_string<i8>>::construct_move(&raw mut (*this).min_warmup_time, &raw mut (*p1).min_warmup_time);
        <basic_string<i8>>::construct_move(&raw mut (*this).iterations, &raw mut (*p1).iterations);
        <basic_string<i8>>::construct_move(&raw mut (*this).repetitions, &raw mut (*p1).repetitions);
        <basic_string<i8>>::construct_move(&raw mut (*this).time_type, &raw mut (*p1).time_type);
        <basic_string<i8>>::construct_move(&raw mut (*this).threads, &raw mut (*p1).threads);
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self {
        <basic_string<i8>>::assign_str_str_2(&raw mut (*this).function_name, &raw const (*p1).function_name);
        <basic_string<i8>>::assign_str_str_2(&raw mut (*this).args, &raw const (*p1).args);
        <basic_string<i8>>::assign_str_str_2(&raw mut (*this).min_time, &raw const (*p1).min_time);
        <basic_string<i8>>::assign_str_str_2(&raw mut (*this).min_warmup_time, &raw const (*p1).min_warmup_time);
        <basic_string<i8>>::assign_str_str_2(&raw mut (*this).iterations, &raw const (*p1).iterations);
        <basic_string<i8>>::assign_str_str_2(&raw mut (*this).repetitions, &raw const (*p1).repetitions);
        <basic_string<i8>>::assign_str_str_2(&raw mut (*this).time_type, &raw const (*p1).time_type);
        <basic_string<i8>>::assign_str_str_2(&raw mut (*this).threads, &raw const (*p1).threads);
        this
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        <basic_string<i8>>::assign_move(&raw mut (*this).function_name, &raw mut (*p1).function_name);
        <basic_string<i8>>::assign_move(&raw mut (*this).args, &raw mut (*p1).args);
        <basic_string<i8>>::assign_move(&raw mut (*this).min_time, &raw mut (*p1).min_time);
        <basic_string<i8>>::assign_move(&raw mut (*this).min_warmup_time, &raw mut (*p1).min_warmup_time);
        <basic_string<i8>>::assign_move(&raw mut (*this).iterations, &raw mut (*p1).iterations);
        <basic_string<i8>>::assign_move(&raw mut (*this).repetitions, &raw mut (*p1).repetitions);
        <basic_string<i8>>::assign_move(&raw mut (*this).time_type, &raw mut (*p1).time_type);
        <basic_string<i8>>::assign_move(&raw mut (*this).threads, &raw mut (*p1).threads);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <basic_string<i8>>::destroy(&raw mut (*this).threads);
        <basic_string<i8>>::destroy(&raw mut (*this).time_type);
        <basic_string<i8>>::destroy(&raw mut (*this).repetitions);
        <basic_string<i8>>::destroy(&raw mut (*this).iterations);
        <basic_string<i8>>::destroy(&raw mut (*this).min_warmup_time);
        <basic_string<i8>>::destroy(&raw mut (*this).min_time);
        <basic_string<i8>>::destroy(&raw mut (*this).args);
        <basic_string<i8>>::destroy(&raw mut (*this).function_name);
    }
}

impl rt::Destroy for BenchmarkName {
    #[inline(always)]
    unsafe fn destroy(this: *mut BenchmarkName) { BenchmarkName::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BenchmarkReporter {
    pub vptr: *const rt::Table,
    pub output_stream: *mut basic_ostream,
    pub error_stream: *mut basic_ostream,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BenchmarkReporterContext {
    pub cpu_info: *const CPUInfo,
    pub sys_info: *const SystemInfo,
    pub name_field_width: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BenchmarkReporterRun {
    pub run_name: BenchmarkName,
    pub family_index: isize,
    pub per_family_instance_index: isize,
    pub run_type: RunType,
    pub aggregate_name: basic_string<i8>,
    pub aggregate_unit: StatisticUnit,
    pub report_label: basic_string<i8>,
    pub skipped: Skipped,
    pub skip_message: basic_string<i8>,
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
    pub statistics: *const VectorStatistics,
    pub report_big_o: bool,
    pub report_rms: bool,
    pub counters: MapCounter,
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
    pub unsafe fn construct(this: *mut Self) {
        BenchmarkName::construct(&raw mut (*this).run_name);
        (*this).run_type = RunType::RT_Iteration;
        <basic_string<i8>>::construct(&raw mut (*this).aggregate_name);
        (*this).aggregate_unit = StatisticUnit::Time;
        <basic_string<i8>>::construct(&raw mut (*this).report_label);
        (*this).skipped = Skipped::NotSkipped;
        <basic_string<i8>>::construct(&raw mut (*this).skip_message);
        (*this).iterations = 1;
        (*this).threads = 1;
        (*this).time_unit = TimeUnit::Nanosecond;
        (*this).real_accumulated_time = 0.0;
        (*this).cpu_accumulated_time = 0.0;
        (*this).max_heapbytes_used = 0.0;
        (*this).use_real_time_for_initial_big_o = false;
        (*this).complexity = BigO::oNone;
        (*this).complexity_lambda = None;
        (*this).complexity_n = 0;
        (*this).statistics = std::ptr::null::<VectorStatistics>();
        (*this).report_big_o = false;
        (*this).report_rms = false;
        MapCounter::construct(&raw mut (*this).counters);
        (*this).memory_result = MemoryManagerResult::new();
        (*this).allocs_per_iter = 0.0;
    }
}

impl rt::Destroy for BenchmarkReporterRun {
    #[inline(always)]
    unsafe fn destroy(this: *mut BenchmarkReporterRun) { BenchmarkReporterRun::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerFamilyRunReports {
    pub num_runs_total: i32,
    pub num_runs_done: i32,
    pub runs: VectorBenchmarkReporterRun,
}

impl PerFamilyRunReports {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { num_runs_total: 0, num_runs_done: 0, runs: VectorBenchmarkReporterRun::new() }
    }
}

impl BenchmarkReporterRun {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        BenchmarkName::construct_copy(&raw mut (*this).run_name, &raw const (*p1).run_name);
        (*this).family_index = (*p1).family_index;
        (*this).per_family_instance_index = (*p1).per_family_instance_index;
        (*this).run_type = (*p1).run_type;
        <basic_string<i8>>::construct_copy(&raw mut (*this).aggregate_name, &raw const (*p1).aggregate_name);
        (*this).aggregate_unit = (*p1).aggregate_unit;
        <basic_string<i8>>::construct_copy(&raw mut (*this).report_label, &raw const (*p1).report_label);
        (*this).skipped = (*p1).skipped;
        <basic_string<i8>>::construct_copy(&raw mut (*this).skip_message, &raw const (*p1).skip_message);
        (*this).iterations = (*p1).iterations;
        (*this).threads = (*p1).threads;
        (*this).repetition_index = (*p1).repetition_index;
        (*this).repetitions = (*p1).repetitions;
        (*this).time_unit = (*p1).time_unit;
        (*this).real_accumulated_time = (*p1).real_accumulated_time;
        (*this).cpu_accumulated_time = (*p1).cpu_accumulated_time;
        (*this).max_heapbytes_used = (*p1).max_heapbytes_used;
        (*this).use_real_time_for_initial_big_o = (*p1).use_real_time_for_initial_big_o;
        (*this).complexity = (*p1).complexity;
        (*this).complexity_lambda = (*p1).complexity_lambda;
        (*this).complexity_n = (*p1).complexity_n;
        (*this).statistics = (*p1).statistics;
        (*this).report_big_o = (*p1).report_big_o;
        (*this).report_rms = (*p1).report_rms;
        MapCounter::construct_copy::<UniquePtrStringValueTypeTreeNodeCounter>(
            &raw mut (*this).counters,
            &raw const (*p1).counters,
        );
        (*this).memory_result = (*p1).memory_result;
        (*this).allocs_per_iter = (*p1).allocs_per_iter;
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        BenchmarkName::construct_move(&raw mut (*this).run_name, &raw mut (*p1).run_name);
        (*this).family_index = (*p1).family_index;
        (*this).per_family_instance_index = (*p1).per_family_instance_index;
        (*this).run_type = (*p1).run_type;
        <basic_string<i8>>::construct_move(&raw mut (*this).aggregate_name, &raw mut (*p1).aggregate_name);
        (*this).aggregate_unit = (*p1).aggregate_unit;
        <basic_string<i8>>::construct_move(&raw mut (*this).report_label, &raw mut (*p1).report_label);
        (*this).skipped = (*p1).skipped;
        <basic_string<i8>>::construct_move(&raw mut (*this).skip_message, &raw mut (*p1).skip_message);
        (*this).iterations = (*p1).iterations;
        (*this).threads = (*p1).threads;
        (*this).repetition_index = (*p1).repetition_index;
        (*this).repetitions = (*p1).repetitions;
        (*this).time_unit = (*p1).time_unit;
        (*this).real_accumulated_time = (*p1).real_accumulated_time;
        (*this).cpu_accumulated_time = (*p1).cpu_accumulated_time;
        (*this).max_heapbytes_used = (*p1).max_heapbytes_used;
        (*this).use_real_time_for_initial_big_o = (*p1).use_real_time_for_initial_big_o;
        (*this).complexity = (*p1).complexity;
        (*this).complexity_lambda = (*p1).complexity_lambda;
        (*this).complexity_n = (*p1).complexity_n;
        (*this).statistics = (*p1).statistics;
        (*this).report_big_o = (*p1).report_big_o;
        (*this).report_rms = (*p1).report_rms;
        MapCounter::construct_move(&raw mut (*this).counters, &raw mut (*p1).counters);
        (*this).memory_result = (*p1).memory_result;
        (*this).allocs_per_iter = (*p1).allocs_per_iter;
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self {
        BenchmarkName::assign(&raw mut (*this).run_name, &raw const (*p1).run_name);
        (*this).family_index = (*p1).family_index;
        (*this).per_family_instance_index = (*p1).per_family_instance_index;
        (*this).run_type = (*p1).run_type;
        <basic_string<i8>>::assign_str_str_2(&raw mut (*this).aggregate_name, &raw const (*p1).aggregate_name);
        (*this).aggregate_unit = (*p1).aggregate_unit;
        <basic_string<i8>>::assign_str_str_2(&raw mut (*this).report_label, &raw const (*p1).report_label);
        (*this).skipped = (*p1).skipped;
        <basic_string<i8>>::assign_str_str_2(&raw mut (*this).skip_message, &raw const (*p1).skip_message);
        (*this).iterations = (*p1).iterations;
        (*this).threads = (*p1).threads;
        (*this).repetition_index = (*p1).repetition_index;
        (*this).repetitions = (*p1).repetitions;
        (*this).time_unit = (*p1).time_unit;
        (*this).real_accumulated_time = (*p1).real_accumulated_time;
        (*this).cpu_accumulated_time = (*p1).cpu_accumulated_time;
        (*this).max_heapbytes_used = (*p1).max_heapbytes_used;
        (*this).use_real_time_for_initial_big_o = (*p1).use_real_time_for_initial_big_o;
        (*this).complexity = (*p1).complexity;
        (*this).complexity_lambda = (*p1).complexity_lambda;
        (*this).complexity_n = (*p1).complexity_n;
        (*this).statistics = (*p1).statistics;
        (*this).report_big_o = (*p1).report_big_o;
        (*this).report_rms = (*p1).report_rms;
        MapCounter::assign::<UniquePtrStringValueTypeTreeNodeCounter>(
            &raw mut (*this).counters,
            &raw const (*p1).counters,
        );
        (*this).memory_result = (*p1).memory_result;
        (*this).allocs_per_iter = (*p1).allocs_per_iter;
        this
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        BenchmarkName::assign_move(&raw mut (*this).run_name, &raw mut (*p1).run_name);
        (*this).family_index = (*p1).family_index;
        (*this).per_family_instance_index = (*p1).per_family_instance_index;
        (*this).run_type = (*p1).run_type;
        <basic_string<i8>>::assign_move(&raw mut (*this).aggregate_name, &raw mut (*p1).aggregate_name);
        (*this).aggregate_unit = (*p1).aggregate_unit;
        <basic_string<i8>>::assign_move(&raw mut (*this).report_label, &raw mut (*p1).report_label);
        (*this).skipped = (*p1).skipped;
        <basic_string<i8>>::assign_move(&raw mut (*this).skip_message, &raw mut (*p1).skip_message);
        (*this).iterations = (*p1).iterations;
        (*this).threads = (*p1).threads;
        (*this).repetition_index = (*p1).repetition_index;
        (*this).repetitions = (*p1).repetitions;
        (*this).time_unit = (*p1).time_unit;
        (*this).real_accumulated_time = (*p1).real_accumulated_time;
        (*this).cpu_accumulated_time = (*p1).cpu_accumulated_time;
        (*this).max_heapbytes_used = (*p1).max_heapbytes_used;
        (*this).use_real_time_for_initial_big_o = (*p1).use_real_time_for_initial_big_o;
        (*this).complexity = (*p1).complexity;
        (*this).complexity_lambda = (*p1).complexity_lambda;
        (*this).complexity_n = (*p1).complexity_n;
        (*this).statistics = (*p1).statistics;
        (*this).report_big_o = (*p1).report_big_o;
        (*this).report_rms = (*p1).report_rms;
        MapCounter::assign_move(&raw mut (*this).counters, &raw mut (*p1).counters);
        (*this).memory_result = (*p1).memory_result;
        (*this).allocs_per_iter = (*p1).allocs_per_iter;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MapCounter::destroy_7(&raw mut (*this).counters);
        <basic_string<i8>>::destroy(&raw mut (*this).skip_message);
        <basic_string<i8>>::destroy(&raw mut (*this).report_label);
        <basic_string<i8>>::destroy(&raw mut (*this).aggregate_name);
        BenchmarkName::destroy(&raw mut (*this).run_name);
    }
}

impl PerFamilyRunReports {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorBenchmarkReporterRun::destroy_2(&raw mut (*this).runs); }
}

impl BenchmarkReporter {
    #[inline]
    pub unsafe fn report_runs_config(this: *mut Self, p1: f64, p2: bool, p3: isize) {}

    #[inline]
    pub unsafe fn finalize(this: *mut Self) {}

    #[inline]
    pub unsafe fn set_output_stream(this: *mut Self, out: *mut basic_ostream) { (*this).output_stream = out; }

    #[inline]
    pub unsafe fn set_error_stream(this: *mut Self, err: *mut basic_ostream) { (*this).error_stream = err; }

    #[inline]
    pub unsafe fn get_output_stream(this: *const Self) -> *mut basic_ostream { (*this).output_stream }

    #[inline]
    pub unsafe fn get_error_stream(this: *const Self) -> *mut basic_ostream { (*this).error_stream }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BenchmarkReporterVtable {
    pub report_context: unsafe fn(*mut BenchmarkReporter, *const BenchmarkReporterContext) -> bool,
    pub report_runs_config: unsafe fn(*mut BenchmarkReporter, f64, bool, isize),
    pub report_runs: unsafe fn(*mut BenchmarkReporter, *const VectorBenchmarkReporterRun),
    pub finalize: unsafe fn(*mut BenchmarkReporter),
    pub list: unsafe fn(*mut BenchmarkReporter, *const VectorBenchmarkInstance),
    pub destroy: unsafe fn(*mut BenchmarkReporter),
    pub delete: unsafe fn(*mut BenchmarkReporter),
}

pub static BENCHMARK_REPORTER_VTABLE: rt::Const<(rt::VTable<BenchmarkReporterVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BenchmarkReporterVtable {
            report_context: |p0, p1| rt::pure_virtual(),
            report_runs_config: BenchmarkReporter::report_runs_config,
            report_runs: |p0, p1| rt::pure_virtual(),
            finalize: BenchmarkReporter::finalize,
            list: BenchmarkReporter::list,
            destroy: BenchmarkReporter::destroy,
            delete: |p0| unsafe {
                BenchmarkReporter::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl ConstructCopy<*const BenchmarkReporterRun, 0, (), (), (), (), (), (), (), (), (), (), 0> for BenchmarkReporterRun {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { BenchmarkReporterRun::construct_copy(this, p1) }
}

impl ConstructCopy<*mut BenchmarkReporterRun, 0, (), (), (), (), (), (), (), (), (), (), 0> for BenchmarkReporterRun {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { BenchmarkReporterRun::construct_move(this, p1) }
}

impl AssignMove<*const BenchmarkReporterRun, (), ()> for BenchmarkReporterRun {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, p1: *const Self) -> *mut Self { BenchmarkReporterRun::assign(this, p1) }
}

impl AssignMove<*mut BenchmarkReporterRun, (), ()> for BenchmarkReporterRun {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self { BenchmarkReporterRun::assign_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for BenchmarkReporterRun {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { BenchmarkReporterRun::destroy(this) }
}

impl Destroy<(), (), (), 0, 0, 0> for PerFamilyRunReports {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { PerFamilyRunReports::destroy(this) }
}

impl New for PerFamilyRunReports {
    #[inline(always)]
    unsafe fn new() -> Self { PerFamilyRunReports::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsoleReporter {
    pub base: BenchmarkReporter,
    pub output_options: OutputOptions,
    pub name_field_width: usize,
    pub prev_counters: MapCounter,
    pub printed_header: bool,
}

impl ConsoleReporter {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const CONSOLE_REPORTER_VTABLE.0.0.slots as *const rt::Table;
        MapCounter::destroy_7(&raw mut (*this).prev_counters);
        BenchmarkReporter::destroy(this as *mut BenchmarkReporter);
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
    pub const OO_Defaults: Self = Self::OO_ColorTabular;
}

impl OutputOptions {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn output_options(number: u32) -> Self {
        if !matches!(number, 0..=3) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl ConsoleReporter {
    #[inline]
    pub unsafe fn construct(this: *mut Self, opts_: OutputOptions) {
        BenchmarkReporter::construct(this as *mut BenchmarkReporter);
        (*this).base.vptr = &raw const CONSOLE_REPORTER_VTABLE.0.0.slots as *const rt::Table;
        (*this).output_options = opts_;
        (*this).name_field_width = 0;
        MapCounter::construct(&raw mut (*this).prev_counters);
        (*this).printed_header = false;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsoleReporterVtable {
    pub report_context: unsafe fn(*mut ConsoleReporter, *const BenchmarkReporterContext) -> bool,
    pub report_runs_config: unsafe fn(*mut ConsoleReporter, f64, bool, isize),
    pub report_runs: unsafe fn(*mut ConsoleReporter, *const VectorBenchmarkReporterRun),
    pub finalize: unsafe fn(*mut ConsoleReporter),
    pub list: unsafe fn(*mut ConsoleReporter, *const VectorBenchmarkInstance),
    pub destroy: unsafe fn(*mut ConsoleReporter),
    pub delete: unsafe fn(*mut ConsoleReporter),
    pub print_run_data: unsafe fn(*mut ConsoleReporter, *const BenchmarkReporterRun),
    pub print_header: unsafe fn(*mut ConsoleReporter, *const BenchmarkReporterRun),
}

pub static CONSOLE_REPORTER_VTABLE: rt::Const<(rt::VTable<ConsoleReporterVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConsoleReporterVtable {
        report_context: ConsoleReporter::report_context,
        report_runs_config: |p0, p1, p2, p3| unsafe {
            BenchmarkReporter::report_runs_config(p0 as *mut BenchmarkReporter, p1, p2, p3)
        },
        report_runs: ConsoleReporter::report_runs,
        finalize: |p0| unsafe { BenchmarkReporter::finalize(p0 as *mut BenchmarkReporter) },
        list: |p0, p1| unsafe { BenchmarkReporter::list(p0 as *mut BenchmarkReporter, p1) },
        destroy: ConsoleReporter::destroy,
        delete: |p0| unsafe {
            ConsoleReporter::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        print_run_data: ConsoleReporter::print_run_data,
        print_header: ConsoleReporter::print_header,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONReporter {
    pub base: BenchmarkReporter,
    pub first_report: bool,
}

impl JSONReporter {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BenchmarkReporter::destroy(this as *mut BenchmarkReporter); }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BenchmarkReporter::construct(this as *mut BenchmarkReporter);
        (*this).base.vptr = &raw const JSON_REPORTER_VTABLE.0.0.slots as *const rt::Table;
        (*this).first_report = true;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONReporterVtable {
    pub report_context: unsafe fn(*mut JSONReporter, *const BenchmarkReporterContext) -> bool,
    pub report_runs_config: unsafe fn(*mut JSONReporter, f64, bool, isize),
    pub report_runs: unsafe fn(*mut JSONReporter, *const VectorBenchmarkReporterRun),
    pub finalize: unsafe fn(*mut JSONReporter),
    pub list: unsafe fn(*mut JSONReporter, *const VectorBenchmarkInstance),
    pub destroy: unsafe fn(*mut JSONReporter),
    pub delete: unsafe fn(*mut JSONReporter),
}

pub static JSON_REPORTER_VTABLE: rt::Const<(rt::VTable<JSONReporterVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSONReporterVtable {
        report_context: JSONReporter::report_context,
        report_runs_config: |p0, p1, p2, p3| unsafe {
            BenchmarkReporter::report_runs_config(p0 as *mut BenchmarkReporter, p1, p2, p3)
        },
        report_runs: JSONReporter::report_runs,
        finalize: JSONReporter::finalize,
        list: JSONReporter::list,
        destroy: JSONReporter::destroy,
        delete: |p0| unsafe {
            JSONReporter::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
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

impl CSVReporter {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const CSV_REPORTER_VTABLE.0.0.slots as *const rt::Table;
        SetStringString::destroy_3(&raw mut (*this).user_counter_names);
        BenchmarkReporter::destroy(this as *mut BenchmarkReporter);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BenchmarkReporter::construct(this as *mut BenchmarkReporter);
        (*this).base.vptr = &raw const CSV_REPORTER_VTABLE.0.0.slots as *const rt::Table;
        (*this).printed_header = false;
        SetStringString::construct(&raw mut (*this).user_counter_names);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CSVReporterVtable {
    pub report_context: unsafe fn(*mut CSVReporter, *const BenchmarkReporterContext) -> bool,
    pub report_runs_config: unsafe fn(*mut CSVReporter, f64, bool, isize),
    pub report_runs: unsafe fn(*mut CSVReporter, *const VectorBenchmarkReporterRun),
    pub finalize: unsafe fn(*mut CSVReporter),
    pub list: unsafe fn(*mut CSVReporter, *const VectorBenchmarkInstance),
    pub destroy: unsafe fn(*mut CSVReporter),
    pub delete: unsafe fn(*mut CSVReporter),
}

pub static CSV_REPORTER_VTABLE: rt::Const<(rt::VTable<CSVReporterVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CSVReporterVtable {
        report_context: CSVReporter::report_context,
        report_runs_config: |p0, p1, p2, p3| unsafe {
            BenchmarkReporter::report_runs_config(p0 as *mut BenchmarkReporter, p1, p2, p3)
        },
        report_runs: CSVReporter::report_runs,
        finalize: |p0| unsafe { BenchmarkReporter::finalize(p0 as *mut BenchmarkReporter) },
        list: CSVReporter::list,
        destroy: CSVReporter::destroy,
        delete: |p0| unsafe {
            CSVReporter::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[inline]
pub unsafe fn get_time_unit_string(unit: TimeUnit) -> *const i8 {
    match unit {
        TimeUnit::Second => c"s".as_ptr(),
        TimeUnit::Millisecond => c"ms".as_ptr(),
        TimeUnit::Microsecond => c"us".as_ptr(),
        TimeUnit::Nanosecond => c"ns".as_ptr(),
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
