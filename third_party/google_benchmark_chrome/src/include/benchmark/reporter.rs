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

use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::lib::__vector::vector::{vector_BenchmarkInstance, vector_Run, vector_Statistics};
use crate::lib::map::UserCounters;
use crate::lib::set::set_string;
use crate::lib::string::basic_string;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::managers::MemoryManager_Result_;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::{
    BigO, NotSkipped, Skipped, StatisticUnit, kTime, oNone,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::sysinfo::{CPUInfo, SystemInfo};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::types::{
    TimeUnit, kMicrosecond, kMillisecond, kNanosecond, kSecond,
};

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

impl rt::Destroy for BenchmarkName {
    #[inline(always)]
    unsafe fn destroy(this: *mut BenchmarkName) { BenchmarkName::dtor(this) }
}

impl BenchmarkName {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        <basic_string<i8>>::ctor(&raw mut (*this).function_name);
        <basic_string<i8>>::ctor(&raw mut (*this).args);
        <basic_string<i8>>::ctor(&raw mut (*this).min_time);
        <basic_string<i8>>::ctor(&raw mut (*this).min_warmup_time);
        <basic_string<i8>>::ctor(&raw mut (*this).iterations);
        <basic_string<i8>>::ctor(&raw mut (*this).repetitions);
        <basic_string<i8>>::ctor(&raw mut (*this).time_type);
        <basic_string<i8>>::ctor(&raw mut (*this).threads);
    }

    #[inline]
    pub unsafe fn benchmark_ctor_BenchmarkName_ref_d5280(this: *mut Self, p1: *const Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).function_name, &raw const (*p1).function_name);
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).args, &raw const (*p1).args);
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).min_time, &raw const (*p1).min_time);
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
            &raw mut (*this).min_warmup_time,
            &raw const (*p1).min_warmup_time,
        );
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).iterations, &raw const (*p1).iterations);
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).repetitions, &raw const (*p1).repetitions);
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).time_type, &raw const (*p1).time_type);
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).threads, &raw const (*p1).threads);
    }

    #[inline]
    pub unsafe fn benchmark_ctor_BenchmarkName_ref_74ada(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).function_name, &raw mut (*p1).function_name);
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).args, &raw mut (*p1).args);
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).min_time, &raw mut (*p1).min_time);
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(
            &raw mut (*this).min_warmup_time,
            &raw mut (*p1).min_warmup_time,
        );
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).iterations, &raw mut (*p1).iterations);
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).repetitions, &raw mut (*p1).repetitions);
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).time_type, &raw mut (*p1).time_type);
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).threads, &raw mut (*p1).threads);
    }

    #[inline]
    pub unsafe fn benchmark_op_assign_BenchmarkName_ref_a7314(this: *mut Self, p1: *const Self) -> *mut Self {
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(
            &raw mut (*this).function_name,
            &raw const (*p1).function_name,
        );
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*this).args, &raw const (*p1).args);
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*this).min_time, &raw const (*p1).min_time);
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(
            &raw mut (*this).min_warmup_time,
            &raw const (*p1).min_warmup_time,
        );
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*this).iterations, &raw const (*p1).iterations);
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*this).repetitions, &raw const (*p1).repetitions);
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*this).time_type, &raw const (*p1).time_type);
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*this).threads, &raw const (*p1).threads);
        this
    }

    #[inline]
    pub unsafe fn benchmark_op_assign_BenchmarkName_ref_d0cda(this: *mut Self, p1: *mut Self) -> *mut Self {
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(
            &raw mut (*this).function_name,
            &raw mut (*p1).function_name,
        );
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).args, &raw mut (*p1).args);
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).min_time, &raw mut (*p1).min_time);
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(
            &raw mut (*this).min_warmup_time,
            &raw mut (*p1).min_warmup_time,
        );
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).iterations, &raw mut (*p1).iterations);
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).repetitions, &raw mut (*p1).repetitions);
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).time_type, &raw mut (*p1).time_type);
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).threads, &raw mut (*p1).threads);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).threads);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).time_type);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).repetitions);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).iterations);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).min_warmup_time);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).min_time);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).args);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).function_name);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BenchmarkReporter_vtable {
    pub ReportContext: unsafe fn(*mut BenchmarkReporter, *const BenchmarkReporter_Context) -> bool,
    pub ReportRunsConfig: unsafe fn(*mut BenchmarkReporter, f64, bool, isize),
    pub ReportRuns: unsafe fn(*mut BenchmarkReporter, *const vector_Run),
    pub Finalize: unsafe fn(*mut BenchmarkReporter),
    pub List: unsafe fn(*mut BenchmarkReporter, *const vector_BenchmarkInstance),
    pub destroy: unsafe fn(*mut BenchmarkReporter),
    pub delete: unsafe fn(*mut BenchmarkReporter),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BenchmarkReporter {
    pub vptr: *const rt::Table,
    pub output_stream_: *mut ostream,
    pub error_stream_: *mut ostream,
}

pub static BenchmarkReporter_VTABLE: rt::Const<(rt::VTable<BenchmarkReporter_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BenchmarkReporter_vtable {
            ReportContext: |p0, p1| rt::pure_virtual(),
            ReportRunsConfig: BenchmarkReporter::ReportRunsConfig,
            ReportRuns: |p0, p1| rt::pure_virtual(),
            Finalize: BenchmarkReporter::Finalize,
            List: BenchmarkReporter::List,
            destroy: BenchmarkReporter::dtor,
            delete: |p0| unsafe {
                BenchmarkReporter::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BenchmarkReporter_Context {
    pub cpu_info: *const CPUInfo,
    pub sys_info: *const SystemInfo,
    pub name_field_width: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BenchmarkReporter_Run {
    pub run_name: BenchmarkName,
    pub family_index: isize,
    pub per_family_instance_index: isize,
    pub run_type: BenchmarkReporter_Run_RunType,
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
    pub statistics: *const vector_Statistics,
    pub report_big_o: bool,
    pub report_rms: bool,
    pub counters: UserCounters,
    pub memory_result: MemoryManager_Result_,
    pub allocs_per_iter: f64,
}

impl rt::Destroy for BenchmarkReporter_Run {
    #[inline(always)]
    unsafe fn destroy(this: *mut BenchmarkReporter_Run) { BenchmarkReporter_Run::dtor(this) }
}

impl BenchmarkReporter_Run {
    #[inline]
    pub unsafe fn benchmark_ctor_Run_ref_c0a71(this: *mut Self, p1: *const Self) {
        BenchmarkName::benchmark_ctor_BenchmarkName_ref_d5280(&raw mut (*this).run_name, &raw const (*p1).run_name);
        (*this).family_index = (*p1).family_index;
        (*this).per_family_instance_index = (*p1).per_family_instance_index;
        (*this).run_type = (*p1).run_type;
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
            &raw mut (*this).aggregate_name,
            &raw const (*p1).aggregate_name,
        );
        (*this).aggregate_unit = (*p1).aggregate_unit;
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).report_label, &raw const (*p1).report_label);
        (*this).skipped = (*p1).skipped;
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).skip_message, &raw const (*p1).skip_message);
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
        UserCounters::ctor_UserCounters_ref(&raw mut (*this).counters, &raw const (*p1).counters);
        (*this).memory_result = (*p1).memory_result;
        (*this).allocs_per_iter = (*p1).allocs_per_iter;
    }

    #[inline]
    pub unsafe fn benchmark_ctor_Run_ref_1b9d3(this: *mut Self, p1: *mut Self) {
        BenchmarkName::benchmark_ctor_BenchmarkName_ref_74ada(&raw mut (*this).run_name, &raw mut (*p1).run_name);
        (*this).family_index = (*p1).family_index;
        (*this).per_family_instance_index = (*p1).per_family_instance_index;
        (*this).run_type = (*p1).run_type;
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).aggregate_name, &raw mut (*p1).aggregate_name);
        (*this).aggregate_unit = (*p1).aggregate_unit;
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).report_label, &raw mut (*p1).report_label);
        (*this).skipped = (*p1).skipped;
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).skip_message, &raw mut (*p1).skip_message);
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
        UserCounters::ctor_T(&raw mut (*this).counters, &raw mut (*p1).counters);
        (*this).memory_result = (*p1).memory_result;
        (*this).allocs_per_iter = (*p1).allocs_per_iter;
    }

    #[inline]
    pub unsafe fn benchmark_op_assign_Run_ref_a6317(this: *mut Self, p1: *const Self) -> *mut Self {
        BenchmarkName::benchmark_op_assign_BenchmarkName_ref_a7314(
            &raw mut (*this).run_name,
            &raw const (*p1).run_name,
        );
        (*this).family_index = (*p1).family_index;
        (*this).per_family_instance_index = (*p1).per_family_instance_index;
        (*this).run_type = (*p1).run_type;
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(
            &raw mut (*this).aggregate_name,
            &raw const (*p1).aggregate_name,
        );
        (*this).aggregate_unit = (*p1).aggregate_unit;
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(
            &raw mut (*this).report_label,
            &raw const (*p1).report_label,
        );
        (*this).skipped = (*p1).skipped;
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(
            &raw mut (*this).skip_message,
            &raw const (*p1).skip_message,
        );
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
        UserCounters::__Cr_op_assign_UserCounters_ref_52a0f(&raw mut (*this).counters, &raw const (*p1).counters);
        (*this).memory_result = (*p1).memory_result;
        (*this).allocs_per_iter = (*p1).allocs_per_iter;
        this
    }

    #[inline]
    pub unsafe fn benchmark_op_assign_Run_ref_d04dc(this: *mut Self, p1: *mut Self) -> *mut Self {
        BenchmarkName::benchmark_op_assign_BenchmarkName_ref_d0cda(&raw mut (*this).run_name, &raw mut (*p1).run_name);
        (*this).family_index = (*p1).family_index;
        (*this).per_family_instance_index = (*p1).per_family_instance_index;
        (*this).run_type = (*p1).run_type;
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(
            &raw mut (*this).aggregate_name,
            &raw mut (*p1).aggregate_name,
        );
        (*this).aggregate_unit = (*p1).aggregate_unit;
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).report_label, &raw mut (*p1).report_label);
        (*this).skipped = (*p1).skipped;
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).skip_message, &raw mut (*p1).skip_message);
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
        UserCounters::__Cr_op_assign_UserCounters_ref_bd135(&raw mut (*this).counters, &raw mut (*p1).counters);
        (*this).memory_result = (*p1).memory_result;
        (*this).allocs_per_iter = (*p1).allocs_per_iter;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        UserCounters::__Cr_dtor_10063(&raw mut (*this).counters);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).skip_message);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).report_label);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).aggregate_name);
        BenchmarkName::dtor(&raw mut (*this).run_name);
    }

    pub const no_repetition_index: isize = -1;
}

pub type BenchmarkReporter_Run_RunType = u32;
impl BenchmarkReporter_Run {
    pub const RT_Iteration: BenchmarkReporter_Run_RunType = 0;
    pub const RT_Aggregate: BenchmarkReporter_Run_RunType = 1;

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BenchmarkName::ctor(&raw mut (*this).run_name);
        (*this).run_type = Self::RT_Iteration;
        <basic_string<i8>>::ctor(&raw mut (*this).aggregate_name);
        (*this).aggregate_unit = kTime;
        <basic_string<i8>>::ctor(&raw mut (*this).report_label);
        (*this).skipped = NotSkipped;
        <basic_string<i8>>::ctor(&raw mut (*this).skip_message);
        (*this).iterations = 1;
        (*this).threads = 1;
        (*this).time_unit = kNanosecond;
        (*this).real_accumulated_time = 0.0;
        (*this).cpu_accumulated_time = 0.0;
        (*this).max_heapbytes_used = 0.0;
        (*this).use_real_time_for_initial_big_o = false;
        (*this).complexity = oNone;
        (*this).complexity_lambda = None;
        (*this).complexity_n = 0;
        (*this).statistics = std::ptr::null::<vector_Statistics>();
        (*this).report_big_o = false;
        (*this).report_rms = false;
        UserCounters::ctor(&raw mut (*this).counters);
        (*this).memory_result = MemoryManager_Result_::new();
        (*this).allocs_per_iter = 0.0;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BenchmarkReporter_PerFamilyRunReports {
    pub num_runs_total: i32,
    pub num_runs_done: i32,
    pub Runs: vector_Run,
}

impl BenchmarkReporter_PerFamilyRunReports {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_Run::__Cr_dtor_8672e(&raw mut (*this).Runs); }

    #[inline]
    pub unsafe fn new() -> Self { Self { num_runs_total: 0, num_runs_done: 0, Runs: vector_Run::new() } }
}

impl BenchmarkReporter {
    #[inline]
    pub unsafe fn ReportRunsConfig(this: *mut Self, p1: f64, p2: bool, p3: isize) {}

    #[inline]
    pub unsafe fn Finalize(this: *mut Self) {}

    #[inline]
    pub unsafe fn SetOutputStream(this: *mut Self, out: *mut ostream) { (*this).output_stream_ = out; }

    #[inline]
    pub unsafe fn SetErrorStream(this: *mut Self, err: *mut ostream) { (*this).error_stream_ = err; }

    #[inline]
    pub unsafe fn GetOutputStream(this: *const Self) -> *mut ostream { (*this).output_stream_ }

    #[inline]
    pub unsafe fn GetErrorStream(this: *const Self) -> *mut ostream { (*this).error_stream_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsoleReporter_vtable {
    pub ReportContext: unsafe fn(*mut ConsoleReporter, *const BenchmarkReporter_Context) -> bool,
    pub ReportRunsConfig: unsafe fn(*mut ConsoleReporter, f64, bool, isize),
    pub ReportRuns: unsafe fn(*mut ConsoleReporter, *const vector_Run),
    pub Finalize: unsafe fn(*mut ConsoleReporter),
    pub List: unsafe fn(*mut ConsoleReporter, *const vector_BenchmarkInstance),
    pub destroy: unsafe fn(*mut ConsoleReporter),
    pub delete: unsafe fn(*mut ConsoleReporter),
    pub PrintRunData: unsafe fn(*mut ConsoleReporter, *const BenchmarkReporter_Run),
    pub PrintHeader: unsafe fn(*mut ConsoleReporter, *const BenchmarkReporter_Run),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsoleReporter {
    pub base: BenchmarkReporter,
    pub output_options_: ConsoleReporter_OutputOptions,
    pub name_field_width_: usize,
    pub prev_counters_: UserCounters,
    pub printed_header_: bool,
}

pub static ConsoleReporter_VTABLE: rt::Const<(rt::VTable<ConsoleReporter_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConsoleReporter_vtable {
        ReportContext: ConsoleReporter::ReportContext,
        ReportRunsConfig: |p0, p1, p2, p3| unsafe {
            BenchmarkReporter::ReportRunsConfig(p0 as *mut BenchmarkReporter, p1, p2, p3)
        },
        ReportRuns: ConsoleReporter::ReportRuns,
        Finalize: |p0| unsafe { BenchmarkReporter::Finalize(p0 as *mut BenchmarkReporter) },
        List: |p0, p1| unsafe { BenchmarkReporter::List(p0 as *mut BenchmarkReporter, p1) },
        destroy: ConsoleReporter::dtor,
        delete: |p0| unsafe {
            ConsoleReporter::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        PrintRunData: ConsoleReporter::PrintRunData,
        PrintHeader: ConsoleReporter::PrintHeader,
    },
},));

impl ConsoleReporter {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const ConsoleReporter_VTABLE.0.0.slots as *const rt::Table;
        UserCounters::__Cr_dtor_10063(&raw mut (*this).prev_counters_);
        BenchmarkReporter::dtor(this as *mut BenchmarkReporter);
    }
}

pub type ConsoleReporter_OutputOptions = u32;
impl ConsoleReporter {
    pub const OO_None: ConsoleReporter_OutputOptions = 0;
    pub const OO_Color: ConsoleReporter_OutputOptions = 1;
    pub const OO_Tabular: ConsoleReporter_OutputOptions = 2;
    pub const OO_ColorTabular: ConsoleReporter_OutputOptions = Self::OO_Color | Self::OO_Tabular;
    pub const OO_Defaults: ConsoleReporter_OutputOptions = Self::OO_ColorTabular;

    #[inline]
    pub unsafe fn ctor(this: *mut Self, opts_: ConsoleReporter_OutputOptions) {
        BenchmarkReporter::ctor(this as *mut BenchmarkReporter);
        (*this).base.vptr = &raw const ConsoleReporter_VTABLE.0.0.slots as *const rt::Table;
        (*this).output_options_ = opts_;
        (*this).name_field_width_ = 0;
        UserCounters::ctor(&raw mut (*this).prev_counters_);
        (*this).printed_header_ = false;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONReporter_vtable {
    pub ReportContext: unsafe fn(*mut JSONReporter, *const BenchmarkReporter_Context) -> bool,
    pub ReportRunsConfig: unsafe fn(*mut JSONReporter, f64, bool, isize),
    pub ReportRuns: unsafe fn(*mut JSONReporter, *const vector_Run),
    pub Finalize: unsafe fn(*mut JSONReporter),
    pub List: unsafe fn(*mut JSONReporter, *const vector_BenchmarkInstance),
    pub destroy: unsafe fn(*mut JSONReporter),
    pub delete: unsafe fn(*mut JSONReporter),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONReporter {
    pub base: BenchmarkReporter,
    pub first_report_: bool,
}

pub static JSONReporter_VTABLE: rt::Const<(rt::VTable<JSONReporter_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSONReporter_vtable {
        ReportContext: JSONReporter::ReportContext,
        ReportRunsConfig: |p0, p1, p2, p3| unsafe {
            BenchmarkReporter::ReportRunsConfig(p0 as *mut BenchmarkReporter, p1, p2, p3)
        },
        ReportRuns: JSONReporter::ReportRuns,
        Finalize: JSONReporter::Finalize,
        List: JSONReporter::List,
        destroy: JSONReporter::dtor,
        delete: |p0| unsafe {
            JSONReporter::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl JSONReporter {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BenchmarkReporter::dtor(this as *mut BenchmarkReporter); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BenchmarkReporter::ctor(this as *mut BenchmarkReporter);
        (*this).base.vptr = &raw const JSONReporter_VTABLE.0.0.slots as *const rt::Table;
        (*this).first_report_ = true;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CSVReporter_vtable {
    pub ReportContext: unsafe fn(*mut CSVReporter, *const BenchmarkReporter_Context) -> bool,
    pub ReportRunsConfig: unsafe fn(*mut CSVReporter, f64, bool, isize),
    pub ReportRuns: unsafe fn(*mut CSVReporter, *const vector_Run),
    pub Finalize: unsafe fn(*mut CSVReporter),
    pub List: unsafe fn(*mut CSVReporter, *const vector_BenchmarkInstance),
    pub destroy: unsafe fn(*mut CSVReporter),
    pub delete: unsafe fn(*mut CSVReporter),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CSVReporter {
    pub base: BenchmarkReporter,
    pub printed_header_: bool,
    pub user_counter_names_: set_string,
}

pub static CSVReporter_VTABLE: rt::Const<(rt::VTable<CSVReporter_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CSVReporter_vtable {
        ReportContext: CSVReporter::ReportContext,
        ReportRunsConfig: |p0, p1, p2, p3| unsafe {
            BenchmarkReporter::ReportRunsConfig(p0 as *mut BenchmarkReporter, p1, p2, p3)
        },
        ReportRuns: CSVReporter::ReportRuns,
        Finalize: |p0| unsafe { BenchmarkReporter::Finalize(p0 as *mut BenchmarkReporter) },
        List: CSVReporter::List,
        destroy: CSVReporter::dtor,
        delete: |p0| unsafe {
            CSVReporter::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl CSVReporter {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const CSVReporter_VTABLE.0.0.slots as *const rt::Table;
        set_string::__Cr_dtor_f64a5(&raw mut (*this).user_counter_names_);
        BenchmarkReporter::dtor(this as *mut BenchmarkReporter);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BenchmarkReporter::ctor(this as *mut BenchmarkReporter);
        (*this).base.vptr = &raw const CSVReporter_VTABLE.0.0.slots as *const rt::Table;
        (*this).printed_header_ = false;
        set_string::ctor(&raw mut (*this).user_counter_names_);
    }
}

#[inline]
pub unsafe fn GetTimeUnitString(unit: TimeUnit) -> *const i8 {
    match unit {
        kSecond => return c"s".as_ptr(),
        kMillisecond => return c"ms".as_ptr(),
        kMicrosecond => return c"us".as_ptr(),
        kNanosecond => return c"ns".as_ptr(),
        _ => {}
    }
    rt::unreachable()
}

#[inline]
pub unsafe fn GetTimeUnitMultiplier(unit: TimeUnit) -> f64 {
    match unit {
        kSecond => return 1.0,
        kMillisecond => return 1e3,
        kMicrosecond => return 1e6,
        kNanosecond => return 1e9,
        _ => {}
    }
    rt::unreachable()
}
