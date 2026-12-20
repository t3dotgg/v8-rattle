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
use crate::include::v8_maybe::{Dtor, New, OpAssign};
use crate::lib::map::UserCounters;
use crate::lib::memory::{Delete, allocator, unique_ptr_2};
use crate::lib::ostream::ostream;
use crate::lib::set::SetStringString;
use crate::lib::string::string;
use crate::lib::tree::{TreeNodeCounter, __tree_node_destructor};
use crate::lib::vector::vector;
use crate::src::heap::memory_pool::Ctor;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::managers::MemoryManagerResult;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::{
    BigO, Skipped, StatisticUnit, Statistics,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::sysinfo::{CPUInfo, SystemInfo};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::types::TimeUnit;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_api_internal::BenchmarkInstance;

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
    pub unsafe fn construct(this: *mut Self) {
        (*this).function_name = string::new();
        (*this).args = string::new();
        (*this).min_time = string::new();
        (*this).min_warmup_time = string::new();
        (*this).iterations = string::new();
        (*this).repetitions = string::new();
        (*this).time_type = string::new();
        (*this).threads = string::new();
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        (*this).function_name = string::new_copy(&raw const (*other).function_name);
        (*this).args = string::new_copy(&raw const (*other).args);
        (*this).min_time = string::new_copy(&raw const (*other).min_time);
        (*this).min_warmup_time = string::new_copy(&raw const (*other).min_warmup_time);
        (*this).iterations = string::new_copy(&raw const (*other).iterations);
        (*this).repetitions = string::new_copy(&raw const (*other).repetitions);
        (*this).time_type = string::new_copy(&raw const (*other).time_type);
        (*this).threads = string::new_copy(&raw const (*other).threads);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        (*this).function_name = string::new_move(&raw mut (*other).function_name);
        (*this).args = string::new_move(&raw mut (*other).args);
        (*this).min_time = string::new_move(&raw mut (*other).min_time);
        (*this).min_warmup_time = string::new_move(&raw mut (*other).min_warmup_time);
        (*this).iterations = string::new_move(&raw mut (*other).iterations);
        (*this).repetitions = string::new_move(&raw mut (*other).repetitions);
        (*this).time_type = string::new_move(&raw mut (*other).time_type);
        (*this).threads = string::new_move(&raw mut (*other).threads);
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        string::assign_str_str_2(&raw mut (*this).function_name, &raw const (*other).function_name);
        string::assign_str_str_2(&raw mut (*this).args, &raw const (*other).args);
        string::assign_str_str_2(&raw mut (*this).min_time, &raw const (*other).min_time);
        string::assign_str_str_2(&raw mut (*this).min_warmup_time, &raw const (*other).min_warmup_time);
        string::assign_str_str_2(&raw mut (*this).iterations, &raw const (*other).iterations);
        string::assign_str_str_2(&raw mut (*this).repetitions, &raw const (*other).repetitions);
        string::assign_str_str_2(&raw mut (*this).time_type, &raw const (*other).time_type);
        string::assign_str_str_2(&raw mut (*this).threads, &raw const (*other).threads);
        this
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        string::assign_move(&raw mut (*this).function_name, &raw mut (*other).function_name);
        string::assign_move(&raw mut (*this).args, &raw mut (*other).args);
        string::assign_move(&raw mut (*this).min_time, &raw mut (*other).min_time);
        string::assign_move(&raw mut (*this).min_warmup_time, &raw mut (*other).min_warmup_time);
        string::assign_move(&raw mut (*this).iterations, &raw mut (*other).iterations);
        string::assign_move(&raw mut (*this).repetitions, &raw mut (*other).repetitions);
        string::assign_move(&raw mut (*this).time_type, &raw mut (*other).time_type);
        string::assign_move(&raw mut (*this).threads, &raw mut (*other).threads);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        string::destroy(&raw mut (*this).threads);
        string::destroy(&raw mut (*this).time_type);
        string::destroy(&raw mut (*this).repetitions);
        string::destroy(&raw mut (*this).iterations);
        string::destroy(&raw mut (*this).min_warmup_time);
        string::destroy(&raw mut (*this).min_time);
        string::destroy(&raw mut (*this).args);
        string::destroy(&raw mut (*this).function_name);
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
    pub output_stream: *mut ostream,
    pub error_stream: *mut ostream,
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
    pub statistics: *const vector<Statistics, allocator<Statistics>>,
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
    pub unsafe fn construct(this: *mut Self) {
        BenchmarkName::construct(&raw mut (*this).run_name);
        (*this).run_type = RunType::RT_Iteration;
        (*this).aggregate_name = string::new();
        (*this).aggregate_unit = StatisticUnit::Time;
        (*this).report_label = string::new();
        (*this).skipped = Skipped::NotSkipped;
        (*this).skip_message = string::new();
        (*this).iterations = 1;
        (*this).threads = 1;
        (*this).time_unit = TimeUnit::Nanosecond;
        (*this).real_accumulated_time = 0.0;
        (*this).cpu_accumulated_time = 0.0;
        (*this).max_heapbytes_used = 0.0;
        (*this).use_real_time_for_initial_big_o = false;
        (*this).complexity = BigO::ONone;
        (*this).complexity_lambda = None;
        (*this).complexity_n = 0;
        (*this).statistics = ptr::null();
        (*this).report_big_o = false;
        (*this).report_rms = false;
        UserCounters::construct(&raw mut (*this).counters);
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
    pub runs: vector<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>,
}

impl PerFamilyRunReports {
    #[inline]
    pub unsafe fn new() -> Self { Self { num_runs_total: 0, num_runs_done: 0, runs: vector::new() } }
}

impl BenchmarkReporterRun {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        BenchmarkName::construct_copy(&raw mut (*this).run_name, &raw const (*other).run_name);
        (*this).family_index = (*other).family_index;
        (*this).per_family_instance_index = (*other).per_family_instance_index;
        (*this).run_type = (*other).run_type;
        (*this).aggregate_name = string::new_copy(&raw const (*other).aggregate_name);
        (*this).aggregate_unit = (*other).aggregate_unit;
        (*this).report_label = string::new_copy(&raw const (*other).report_label);
        (*this).skipped = (*other).skipped;
        (*this).skip_message = string::new_copy(&raw const (*other).skip_message);
        (*this).iterations = (*other).iterations;
        (*this).threads = (*other).threads;
        (*this).repetition_index = (*other).repetition_index;
        (*this).repetitions = (*other).repetitions;
        (*this).time_unit = (*other).time_unit;
        (*this).real_accumulated_time = (*other).real_accumulated_time;
        (*this).cpu_accumulated_time = (*other).cpu_accumulated_time;
        (*this).max_heapbytes_used = (*other).max_heapbytes_used;
        (*this).use_real_time_for_initial_big_o = (*other).use_real_time_for_initial_big_o;
        (*this).complexity = (*other).complexity;
        (*this).complexity_lambda = (*other).complexity_lambda;
        (*this).complexity_n = (*other).complexity_n;
        (*this).statistics = (*other).statistics;
        (*this).report_big_o = (*other).report_big_o;
        (*this).report_rms = (*other).report_rms;
        UserCounters::construct_copy::<unique_ptr_2<TreeNodeCounter, __tree_node_destructor<allocator<TreeNodeCounter>>>>(
            &raw mut (*this).counters,
            &raw const (*other).counters,
        );
        (*this).memory_result = (*other).memory_result;
        (*this).allocs_per_iter = (*other).allocs_per_iter;
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        BenchmarkName::construct_move(&raw mut (*this).run_name, &raw mut (*other).run_name);
        (*this).family_index = (*other).family_index;
        (*this).per_family_instance_index = (*other).per_family_instance_index;
        (*this).run_type = (*other).run_type;
        (*this).aggregate_name = string::new_move(&raw mut (*other).aggregate_name);
        (*this).aggregate_unit = (*other).aggregate_unit;
        (*this).report_label = string::new_move(&raw mut (*other).report_label);
        (*this).skipped = (*other).skipped;
        (*this).skip_message = string::new_move(&raw mut (*other).skip_message);
        (*this).iterations = (*other).iterations;
        (*this).threads = (*other).threads;
        (*this).repetition_index = (*other).repetition_index;
        (*this).repetitions = (*other).repetitions;
        (*this).time_unit = (*other).time_unit;
        (*this).real_accumulated_time = (*other).real_accumulated_time;
        (*this).cpu_accumulated_time = (*other).cpu_accumulated_time;
        (*this).max_heapbytes_used = (*other).max_heapbytes_used;
        (*this).use_real_time_for_initial_big_o = (*other).use_real_time_for_initial_big_o;
        (*this).complexity = (*other).complexity;
        (*this).complexity_lambda = (*other).complexity_lambda;
        (*this).complexity_n = (*other).complexity_n;
        (*this).statistics = (*other).statistics;
        (*this).report_big_o = (*other).report_big_o;
        (*this).report_rms = (*other).report_rms;
        UserCounters::construct_move(&raw mut (*this).counters, &raw mut (*other).counters);
        (*this).memory_result = (*other).memory_result;
        (*this).allocs_per_iter = (*other).allocs_per_iter;
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        BenchmarkName::assign(&raw mut (*this).run_name, &raw const (*other).run_name);
        (*this).family_index = (*other).family_index;
        (*this).per_family_instance_index = (*other).per_family_instance_index;
        (*this).run_type = (*other).run_type;
        string::assign_str_str_2(&raw mut (*this).aggregate_name, &raw const (*other).aggregate_name);
        (*this).aggregate_unit = (*other).aggregate_unit;
        string::assign_str_str_2(&raw mut (*this).report_label, &raw const (*other).report_label);
        (*this).skipped = (*other).skipped;
        string::assign_str_str_2(&raw mut (*this).skip_message, &raw const (*other).skip_message);
        (*this).iterations = (*other).iterations;
        (*this).threads = (*other).threads;
        (*this).repetition_index = (*other).repetition_index;
        (*this).repetitions = (*other).repetitions;
        (*this).time_unit = (*other).time_unit;
        (*this).real_accumulated_time = (*other).real_accumulated_time;
        (*this).cpu_accumulated_time = (*other).cpu_accumulated_time;
        (*this).max_heapbytes_used = (*other).max_heapbytes_used;
        (*this).use_real_time_for_initial_big_o = (*other).use_real_time_for_initial_big_o;
        (*this).complexity = (*other).complexity;
        (*this).complexity_lambda = (*other).complexity_lambda;
        (*this).complexity_n = (*other).complexity_n;
        (*this).statistics = (*other).statistics;
        (*this).report_big_o = (*other).report_big_o;
        (*this).report_rms = (*other).report_rms;
        UserCounters::assign::<unique_ptr_2<TreeNodeCounter, __tree_node_destructor<allocator<TreeNodeCounter>>>>(
            &raw mut (*this).counters,
            &raw const (*other).counters,
        );
        (*this).memory_result = (*other).memory_result;
        (*this).allocs_per_iter = (*other).allocs_per_iter;
        this
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        BenchmarkName::assign_move(&raw mut (*this).run_name, &raw mut (*other).run_name);
        (*this).family_index = (*other).family_index;
        (*this).per_family_instance_index = (*other).per_family_instance_index;
        (*this).run_type = (*other).run_type;
        string::assign_move(&raw mut (*this).aggregate_name, &raw mut (*other).aggregate_name);
        (*this).aggregate_unit = (*other).aggregate_unit;
        string::assign_move(&raw mut (*this).report_label, &raw mut (*other).report_label);
        (*this).skipped = (*other).skipped;
        string::assign_move(&raw mut (*this).skip_message, &raw mut (*other).skip_message);
        (*this).iterations = (*other).iterations;
        (*this).threads = (*other).threads;
        (*this).repetition_index = (*other).repetition_index;
        (*this).repetitions = (*other).repetitions;
        (*this).time_unit = (*other).time_unit;
        (*this).real_accumulated_time = (*other).real_accumulated_time;
        (*this).cpu_accumulated_time = (*other).cpu_accumulated_time;
        (*this).max_heapbytes_used = (*other).max_heapbytes_used;
        (*this).use_real_time_for_initial_big_o = (*other).use_real_time_for_initial_big_o;
        (*this).complexity = (*other).complexity;
        (*this).complexity_lambda = (*other).complexity_lambda;
        (*this).complexity_n = (*other).complexity_n;
        (*this).statistics = (*other).statistics;
        (*this).report_big_o = (*other).report_big_o;
        (*this).report_rms = (*other).report_rms;
        UserCounters::assign_move(&raw mut (*this).counters, &raw mut (*other).counters);
        (*this).memory_result = (*other).memory_result;
        (*this).allocs_per_iter = (*other).allocs_per_iter;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UserCounters::destroy_3(&raw mut (*this).counters);
        string::destroy(&raw mut (*this).skip_message);
        string::destroy(&raw mut (*this).report_label);
        string::destroy(&raw mut (*this).aggregate_name);
        BenchmarkName::destroy(&raw mut (*this).run_name);
    }
}

impl PerFamilyRunReports {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { vector::destroy_2(&raw mut (*this).runs); }
}

impl BenchmarkReporter {
    #[inline(always)]
    pub unsafe fn report_context(this: *mut Self, context: *const BenchmarkReporterContext) -> bool {
        ((**(this as *const *const BenchmarkReporterVtable)).report_context)(this, context)
    }

    #[inline]
    pub unsafe fn report_runs_config(this: *mut Self, p1: f64, p2: bool, p3: isize) {}

    #[inline(always)]
    pub unsafe fn report_runs(
        this: *mut Self,
        report: *const vector<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>,
    ) {
        ((**(this as *const *const BenchmarkReporterVtable)).report_runs)(this, report)
    }

    #[inline(always)]
    pub unsafe fn dyn_finalize(this: *mut Self) { ((**(this as *const *const BenchmarkReporterVtable)).finalize)(this) }

    #[inline]
    pub unsafe fn finalize(this: *mut Self) {}

    #[inline(always)]
    pub unsafe fn dyn_list(
        this: *mut Self,
        benchmarks: *const vector<BenchmarkInstance, allocator<BenchmarkInstance>>,
    ) {
        ((**(this as *const *const BenchmarkReporterVtable)).list)(this, benchmarks)
    }

    #[inline]
    pub unsafe fn set_output_stream(this: *mut Self, out: *mut ostream) { (*this).output_stream = out; }

    #[inline]
    pub unsafe fn set_error_stream(this: *mut Self, err: *mut ostream) { (*this).error_stream = err; }

    #[inline]
    pub unsafe fn get_output_stream(this: *const Self) -> *mut ostream { (*this).output_stream }

    #[inline]
    pub unsafe fn get_error_stream(this: *const Self) -> *mut ostream { (*this).error_stream }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const BenchmarkReporterVtable)).delete)(this) }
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

rt::forward!(BenchmarkReporterRun as Ctor<*const BenchmarkReporterRun, 0, (), (), (), (), (), (), (), (), (), ()>: ctor(this: *mut Self, other: *const Self) = Self::construct_copy);
rt::forward!(BenchmarkReporterRun as Ctor<*mut BenchmarkReporterRun, 0, (), (), (), (), (), (), (), (), (), ()>: ctor(this: *mut Self, other: *mut Self) = Self::construct_move);
rt::forward!(BenchmarkReporterRun as OpAssign<*const BenchmarkReporterRun, (), (), ()>: op_assign(this: *mut Self, other: *const Self) -> *mut Self = Self::assign);
rt::forward!(BenchmarkReporterRun as OpAssign<*mut BenchmarkReporterRun, (), (), ()>: op_assign(this: *mut Self, other: *mut Self) -> *mut Self = Self::assign_move);
rt::forward!(BenchmarkReporterRun as Dtor<(), (), (), 0, 0, 0>: dtor(this: *mut Self) = Self::destroy);
rt::forward!(PerFamilyRunReports as Dtor<(), (), (), 0, 0, 0>: dtor(this: *mut Self) = Self::destroy);
rt::forward!(PerFamilyRunReports as New: new() -> Self = Self::new);
rt::forward!(BenchmarkReporter as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsoleReporter {
    pub base: BenchmarkReporter,
    pub output_options: OutputOptions,
    pub name_field_width: usize,
    pub prev_counters: UserCounters,
    pub printed_header: bool,
}

impl ConsoleReporter {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(CONSOLE_REPORTER_VTABLE);
        UserCounters::destroy_3(&raw mut (*this).prev_counters);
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
    pub unsafe fn construct(this: *mut Self, opts_: OutputOptions) {
        BenchmarkReporter::construct(this as *mut BenchmarkReporter);
        (*this).base.vptr = rt::table!(CONSOLE_REPORTER_VTABLE);
        (*this).output_options = opts_;
        (*this).name_field_width = 0;
        UserCounters::construct(&raw mut (*this).prev_counters);
        (*this).printed_header = false;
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
        (*this).base.vptr = rt::table!(JSON_REPORTER_VTABLE);
        (*this).first_report = true;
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
        (*this).base.vptr = rt::table!(CSV_REPORTER_VTABLE);
        SetStringString::destroy_3(&raw mut (*this).user_counter_names);
        BenchmarkReporter::destroy(this as *mut BenchmarkReporter);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BenchmarkReporter::construct(this as *mut BenchmarkReporter);
        (*this).base.vptr = rt::table!(CSV_REPORTER_VTABLE);
        (*this).printed_header = false;
        SetStringString::construct(&raw mut (*this).user_counter_names);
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
