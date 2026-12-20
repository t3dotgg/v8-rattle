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
// From third_party/google_benchmark_chrome/src/src/benchmark.cc

use crate::imports::{
    __Cr_ctor_56029, _exit, call, cerr, close, cout, execv, exit, fork, personality, pipe, stderr, stdout, strncmp,
    waitpid, write,
};
use crate::lib::__math::abs::abs_f64;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__ostream::basic_ostream::{
    flush_i8_char_traits_i8, op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::lib::__random::random_device::random_device;
use crate::lib::__utility::pair::pair_const_string_string;
use crate::lib::__vector::vector::{vector_string, vector_usize};
use crate::lib::fstream::ofstream;
use crate::lib::ios::{ios_base, ios_base_Init};
use crate::lib::map::{__map_iterator_5ad6, map_string_string};
use crate::lib::stdlib::atoi;
use crate::lib::string::{op_eq_i8_char_traits_i8_allocator_i8, string};
use crate::lib::string_view::string_view;
use crate::lib::x86_64_linux_gnu::bits::unistd::read;
use crate::lib::x86_64_linux_gnu::sys::personality::{ADDR_NO_RANDOMIZE, Enum};
use crate::src::copies::lib::__vector::vector::{vector_isize, vector_pair_string_f64};
use crate::src::copies::lib::map::op_ne___map_iterator_5ad6_ref;
use crate::test_::benchmarks::cpp::copies::lib::__algorithm::fill_n::fill_n_3afc;
use crate::test_::benchmarks::cpp::copies::lib::__algorithm::shuffle::shuffle_e4f0;
use crate::test_::benchmarks::cpp::copies::lib::__iterator::wrap_iter::__wrap_iter_const_Run_ptr;
use crate::test_::benchmarks::cpp::copies::lib::__memory::unique_ptr::unique_ptr_BenchmarkReporter;
use crate::test_::benchmarks::cpp::copies::lib::__vector::vector::{
    vector_BenchmarkInstance, vector_BenchmarkRunner, vector_Run, vector_Statistics,
};
use crate::test_::benchmarks::cpp::copies::lib::initializer_list::initializer_list_string_ptr;
use crate::test_::benchmarks::cpp::copies::lib::map::{UserCounters, map_i32_PerFamilyRunReports};
use crate::test_::common::copies::lib::__iterator::back_insert_iterator::back_inserter_vector_usize;
use crate::test_::common::copies::lib::__random::mersenne_twister_engine::mt19937;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::benchmark_api::kDefaultMinTimeStr;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::counter::Counter;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::managers::{
    MemoryManager, ProfilerManager, ProfilerManager_vtable,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::{
    BenchmarkName, BenchmarkReporter, BenchmarkReporter_Context, BenchmarkReporter_PerFamilyRunReports,
    BenchmarkReporter_vtable, CSVReporter, ConsoleReporter, ConsoleReporter_OutputOptions, JSONReporter,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::state::State;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::{
    NotSkipped, Skipped, SkippedWithError, SkippedWithMessage, oNone,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::types::{
    TimeUnit, kMicrosecond, kMillisecond, kNanosecond, kSecond,
};
use crate::third_party::google_benchmark_chrome::src::src::benchmark_api_internal::BenchmarkInstance;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_register::FindBenchmarksInternal;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_runner::{BenchmarkRunner, RunResults, memory_manager};
use crate::third_party::google_benchmark_chrome::src::src::check::CheckHandler;
use crate::third_party::google_benchmark_chrome::src::src::colorprint::IsColorTerminal;
use crate::third_party::google_benchmark_chrome::src::src::commandlineflags::{
    BoolFromEnv, DoubleFromEnv, Int32FromEnv, IsFlag, IsTruthyFlagValue, KvPairsFromEnv, ParseBoolFlag,
    ParseDoubleFlag, ParseInt32Flag, ParseKeyValueFlag, ParseStringFlag, StringFromEnv,
};
use crate::third_party::google_benchmark_chrome::src::src::complexity::ComputeBigO;
use crate::third_party::google_benchmark_chrome::src::src::log::{
    GetErrorLogInstance, GetNullLogInstance, LogLevel, internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_2ad86,
    internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_343fc,
    internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_6ba68,
    internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_735df,
    internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_8f024,
    internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_95c61,
    internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_b8afa, op_shl_i32, op_shl_usize,
};
use crate::third_party::google_benchmark_chrome::src::src::mutex::MutexLock;
use crate::third_party::google_benchmark_chrome::src::src::perf_counters::PerfCountersMeasurement;
use crate::third_party::google_benchmark_chrome::src::src::reporter::BenchmarkReporter_Context_executable_name;
use crate::third_party::google_benchmark_chrome::src::src::string_util::StrSplit;
use crate::third_party::google_benchmark_chrome::src::src::thread_manager::ThreadManager;
use crate::third_party::google_benchmark_chrome::src::src::thread_timer::ThreadTimer;

pub static FLAGS_benchmark_list_tests: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_benchmark_list_tests() {
    *FLAGS_benchmark_list_tests.p() = BoolFromEnv(c"benchmark_list_tests".as_ptr(), false);
}

pub static FLAGS_benchmark_filter: rt::Global<string> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_benchmark_filter() {
    string::ctor_0(
        FLAGS_benchmark_filter.p(),
        StringFromEnv(c"benchmark_filter".as_ptr(), rt::EMPTY.as_ptr()),
        rt::zeroed!(allocator_i8),
    );
    rt::at_exit(FLAGS_benchmark_filter.p());
}

pub static FLAGS_benchmark_min_time: rt::Global<string> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_benchmark_min_time() {
    string::ctor_0(
        FLAGS_benchmark_min_time.p(),
        StringFromEnv(c"benchmark_min_time".as_ptr(), kDefaultMinTimeStr.p() as *const i8),
        rt::zeroed!(allocator_i8),
    );
    rt::at_exit(FLAGS_benchmark_min_time.p());
}

pub static FLAGS_benchmark_min_warmup_time: rt::Global<f64> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_benchmark_min_warmup_time() {
    *FLAGS_benchmark_min_warmup_time.p() = DoubleFromEnv(c"benchmark_min_warmup_time".as_ptr(), 0.0);
}

pub static FLAGS_benchmark_repetitions: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_benchmark_repetitions() {
    *FLAGS_benchmark_repetitions.p() = Int32FromEnv(c"benchmark_repetitions".as_ptr(), 1);
}

pub static FLAGS_benchmark_dry_run: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_benchmark_dry_run() {
    *FLAGS_benchmark_dry_run.p() = BoolFromEnv(c"benchmark_dry_run".as_ptr(), false);
}

pub static FLAGS_benchmark_enable_random_interleaving: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_benchmark_enable_random_interleaving() {
    *FLAGS_benchmark_enable_random_interleaving.p() =
        BoolFromEnv(c"benchmark_enable_random_interleaving".as_ptr(), false);
}

pub static FLAGS_benchmark_report_aggregates_only: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_benchmark_report_aggregates_only() {
    *FLAGS_benchmark_report_aggregates_only.p() = BoolFromEnv(c"benchmark_report_aggregates_only".as_ptr(), false);
}

pub static FLAGS_benchmark_display_aggregates_only: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_benchmark_display_aggregates_only() {
    *FLAGS_benchmark_display_aggregates_only.p() = BoolFromEnv(c"benchmark_display_aggregates_only".as_ptr(), false);
}

pub static FLAGS_benchmark_format: rt::Global<string> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_benchmark_format() {
    string::ctor_0(
        FLAGS_benchmark_format.p(),
        StringFromEnv(c"benchmark_format".as_ptr(), c"console".as_ptr()),
        rt::zeroed!(allocator_i8),
    );
    rt::at_exit(FLAGS_benchmark_format.p());
}

pub static FLAGS_benchmark_out_format: rt::Global<string> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_benchmark_out_format() {
    string::ctor_0(
        FLAGS_benchmark_out_format.p(),
        StringFromEnv(c"benchmark_out_format".as_ptr(), c"json".as_ptr()),
        rt::zeroed!(allocator_i8),
    );
    rt::at_exit(FLAGS_benchmark_out_format.p());
}

pub static FLAGS_benchmark_out: rt::Global<string> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_benchmark_out() {
    string::ctor_0(
        FLAGS_benchmark_out.p(),
        StringFromEnv(c"benchmark_out".as_ptr(), rt::EMPTY.as_ptr()),
        rt::zeroed!(allocator_i8),
    );
    rt::at_exit(FLAGS_benchmark_out.p());
}

pub static FLAGS_benchmark_color: rt::Global<string> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_benchmark_color() {
    string::ctor_0(
        FLAGS_benchmark_color.p(),
        StringFromEnv(c"benchmark_color".as_ptr(), c"auto".as_ptr()),
        rt::zeroed!(allocator_i8),
    );
    rt::at_exit(FLAGS_benchmark_color.p());
}

pub static FLAGS_benchmark_counters_tabular: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_benchmark_counters_tabular() {
    *FLAGS_benchmark_counters_tabular.p() = BoolFromEnv(c"benchmark_counters_tabular".as_ptr(), false);
}

pub static FLAGS_benchmark_perf_counters: rt::Global<string> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_benchmark_perf_counters() {
    string::ctor_0(
        FLAGS_benchmark_perf_counters.p(),
        StringFromEnv(c"benchmark_perf_counters".as_ptr(), rt::EMPTY.as_ptr()),
        rt::zeroed!(allocator_i8),
    );
    rt::at_exit(FLAGS_benchmark_perf_counters.p());
}

pub static FLAGS_benchmark_context: rt::Global<map_string_string> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_benchmark_context() {
    {
        rt::temp!(t_1, map_string_string);
        KvPairsFromEnv(FLAGS_benchmark_context.p(), c"benchmark_context".as_ptr(), {
            map_string_string::__Cr_ctor_fa1d5(t_1.p());
            t_1.live()
        });
    }
    rt::at_exit(FLAGS_benchmark_context.p());
}

pub static FLAGS_benchmark_time_unit: rt::Global<string> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_benchmark_time_unit() {
    string::ctor_0(
        FLAGS_benchmark_time_unit.p(),
        StringFromEnv(c"benchmark_time_unit".as_ptr(), rt::EMPTY.as_ptr()),
        rt::zeroed!(allocator_i8),
    );
    rt::at_exit(FLAGS_benchmark_time_unit.p());
}

pub static FLAGS_v: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_v() { *FLAGS_v.p() = Int32FromEnv(c"v".as_ptr(), 0); }

// NOLINTNEXTLINE(cppcoreguidelines-avoid-non-const-global-variables)
pub static global_context: rt::Global<*mut map_string_string> =
    rt::Global::new(std::ptr::null_mut::<map_string_string>());

pub unsafe fn GetGlobalContext() -> *mut *mut map_string_string { global_context.p() }

// NOLINTNEXTLINE(cppcoreguidelines-avoid-non-const-global-variables)
pub static global_force_escape_pointer: rt::Global<*const rt::c_void> = rt::Global::zeroed();

// FIXME: Verify if LTO still messes this up?
pub unsafe fn UseCharPointer(v: *const i8) {
    // We want to escape the pointer `v` so that the compiler can not eliminate
    // computations that produced it. To do that, we escape the pointer by storing
    // it into a volatile variable, since generally, volatile store, is not
    // something the compiler is allowed to elide.
    rt::store_volatile(global_force_escape_pointer.p(), v as *const rt::c_void);
}

impl State {
    pub unsafe fn ctor(
        this: *mut Self,
        name: *mut string,
        max_iters: isize,
        ranges: *const vector_isize,
        thread_i: i32,
        n_threads: i32,
        timer: *mut ThreadTimer,
        manager: *mut ThreadManager,
        perf_counters_measurement: *mut PerfCountersMeasurement,
        profiler_manager: *mut ProfilerManager,
    ) {
        (*this).total_iterations_ = 0;
        (*this).batch_leftover_ = 0;
        (*this).max_iterations = max_iters;
        (*this).started_ = false;
        (*this).finished_ = false;
        (*this).skipped_ = NotSkipped;
        vector_isize::ctor_vector_isize_ref(&raw mut (*this).range_, ranges);
        (*this).complexity_n_ = 0;
        UserCounters::ctor(&raw mut (*this).counters);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).name_, name);
        (*this).thread_index_ = thread_i;
        (*this).threads_ = n_threads;
        (*this).timer_ = timer;
        (*this).manager_ = manager;
        (*this).perf_counters_measurement_ = perf_counters_measurement;
        (*this).profiler_manager_ = profiler_manager;
        internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_343fc(
            GetNullLogInstance(),
            c"At least one iteration must be run".as_ptr() as *const [i8; 35],
        );
        internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_2ad86(
            GetNullLogInstance(),
            c"thread_index must be less than threads".as_ptr() as *const [i8; 39],
        );
        // Add counters with correct flag now.  If added with `counters[name]` in
        // `PauseTiming`, a new `Counter` will be inserted the first time, which
        // won't have the flag.  Inserting them now also reduces the allocations
        // during the benchmark.
        if !(*this).perf_counters_measurement_.is_null() {
            let range_1: *const vector_string = PerfCountersMeasurement::names((*this).perf_counters_measurement_);
            for counter_name in rt::each(
                vector_string::__Cr_begin_const_912fb(range_1).__i_,
                vector_string::__Cr_end_const_a4519(range_1).__i_,
            ) {
                *UserCounters::__Cr_op_index_string_ref_d70c5(&raw mut (*this).counters, counter_name) =
                    Counter::new(0.0, Counter::kAvgIterations, Counter::kIs1000);
            }
        }
        {
            rt::temp!(t_1, CheckHandler);
            internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_8f024(
                if rt::ptr_diff(&raw mut (*this).skipped_ as *const i8, this as *const i8)
                    <= 64 - size_of::<Skipped>() as isize
                {
                    GetNullLogInstance()
                } else {
                    CheckHandler::ctor(t_1.p(), string_view { __data_: c"reinterpret_cast<const char*>(&skipped_) - reinterpret_cast<const char*>(this) <= 64 - static_cast<std::ptrdiff_t>(sizeof(skipped_))".as_ptr(), __size_: 132 }, string_view { __data_: c"../../third_party/google_benchmark_chrome/src/src/benchmark.cc".as_ptr(), __size_: 62 }, string_view::__Cr_new_i8_ptr_1bb49(c"State".as_ptr()), 234);
                    CheckHandler::GetLog(t_1.live())
                },
                c"the commonly accessed members of State must fit in the first cache line".as_ptr() as *const [i8; 72],
            )
        };
    }

    pub unsafe fn PauseTimingImpl(this: *mut Self) {
        // Add in time accumulated so far
        ThreadTimer::StopTimer((*this).timer_);
        if !(*this).perf_counters_measurement_.is_null() {
            let mut measurements = vector_pair_string_f64::new();
            let _measurements = rt::guard(&raw mut measurements);
            if !PerfCountersMeasurement::Stop((*this).perf_counters_measurement_, &raw mut measurements) {
                internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_6ba68(
                    GetNullLogInstance(),
                    c"Perf counters read the value failed.".as_ptr() as *const [i8; 37],
                );
            }
            for name_and_measurement in rt::each(
                vector_pair_string_f64::begin(&raw mut measurements).__i_,
                vector_pair_string_f64::end(&raw mut measurements).__i_,
            ) {
                let name: *const string = &raw const (*name_and_measurement).first;
                let measurement = (*name_and_measurement).second;
                (*UserCounters::__Cr_op_index_string_ref_d70c5(&raw mut (*this).counters, name)).value += measurement;
            }
        }
    }

    pub unsafe fn ResumeTimingImpl(this: *mut Self) {
        ThreadTimer::StartTimer((*this).timer_);
        if !(*this).perf_counters_measurement_.is_null() {
            PerfCountersMeasurement::Start((*this).perf_counters_measurement_);
        }
    }

    pub unsafe fn SkipWithMessage(this: *mut Self, msg: *const string) {
        (*this).skipped_ = SkippedWithMessage;
        {
            let _l = rt::scoped(MutexLock::new(ThreadManager::GetBenchmarkMutex((*this).manager_)));
            if NotSkipped == (*(*this).manager_).results.skipped_ {
                string::__Cr_op_assign_string_ref_d0e05(&raw mut (*(*this).manager_).results.skip_message_, msg);
                (*(*this).manager_).results.skipped_ = (*this).skipped_;
            }
        }
        (*this).total_iterations_ = 0;
        if ThreadTimer::running((*this).timer_) {
            ThreadTimer::StopTimer((*this).timer_);
        }
    }

    pub unsafe fn SkipWithError(this: *mut Self, msg: *const string) {
        (*this).skipped_ = SkippedWithError;
        {
            let _l = rt::scoped(MutexLock::new(ThreadManager::GetBenchmarkMutex((*this).manager_)));
            if NotSkipped == (*(*this).manager_).results.skipped_ {
                string::__Cr_op_assign_string_ref_d0e05(&raw mut (*(*this).manager_).results.skip_message_, msg);
                (*(*this).manager_).results.skipped_ = (*this).skipped_;
            }
        }
        (*this).total_iterations_ = 0;
        if ThreadTimer::running((*this).timer_) {
            ThreadTimer::StopTimer((*this).timer_);
        }
    }

    pub unsafe fn SetIterationTime(this: *mut Self, seconds: f64) {
        ThreadTimer::SetIterationTime((*this).timer_, seconds);
    }

    pub unsafe fn SetLabel(this: *mut Self, label: *const string) {
        let _l = rt::scoped(MutexLock::new(ThreadManager::GetBenchmarkMutex((*this).manager_)));
        string::__Cr_op_assign_string_ref_d0e05(&raw mut (*(*this).manager_).results.report_label_, label);
    }

    pub unsafe fn StartKeepRunning(this: *mut Self) {
        GetNullLogInstance();
        (*this).started_ = true;
        (*this).total_iterations_ = if Self::skipped(this) { 0 } else { (*this).max_iterations };
        if !(*this).profiler_manager_.is_null() {
            ((**((*this).profiler_manager_ as *const *const ProfilerManager_vtable)).AfterSetupStartWithState)(
                (*this).profiler_manager_,
                this,
            );
        }
        ThreadManager::StartStopBarrier((*this).manager_);
        if !Self::skipped(this) {
            Self::ResumeTiming(this);
        }
    }

    pub unsafe fn FinishKeepRunning(this: *mut Self) {
        GetNullLogInstance();
        if !Self::skipped(this) {
            Self::PauseTiming(this);
        }
        // Total iterations has now wrapped around past 0. Fix this.
        (*this).total_iterations_ = 0;
        (*this).finished_ = true;
        ThreadManager::StartStopBarrier((*this).manager_);
        if !(*this).profiler_manager_.is_null() {
            ((**((*this).profiler_manager_ as *const *const ProfilerManager_vtable)).BeforeTeardownStopWithState)(
                (*this).profiler_manager_,
                this,
            );
        }
    }
}

// Flushes streams after invoking reporter methods that write to them. This
// ensures users get timely updates even when streams are not line-buffered.
pub unsafe fn FlushStreams(reporter: *mut BenchmarkReporter) {
    if reporter.is_null() {
        return;
    }
    flush_i8_char_traits_i8(BenchmarkReporter::GetOutputStream(reporter));
    flush_i8_char_traits_i8(BenchmarkReporter::GetErrorStream(reporter));
}

// Reports in both display and file reporters.
pub unsafe fn Report(
    display_reporter: *mut BenchmarkReporter,
    file_reporter: *mut BenchmarkReporter,
    run_results: *const RunResults,
) {
    let report_one = Report_Lambda { _empty: 0 };
    Report_Lambda::call(
        &raw const report_one,
        display_reporter,
        (*run_results).display_report_aggregates_only,
        run_results,
    );
    if !file_reporter.is_null() {
        Report_Lambda::call(
            &raw const report_one,
            file_reporter,
            (*run_results).file_report_aggregates_only,
            run_results,
        );
    }
    FlushStreams(display_reporter);
    FlushStreams(file_reporter);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Report_Lambda {
    pub _empty: u8,
}

impl Report_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        reporter: *mut BenchmarkReporter,
        mut aggregates_only: bool,
        results: *const RunResults,
    ) {
        // If there are no aggregates, do output non-aggregates.
        aggregates_only &= !vector_Run::empty(&raw const (*results).aggregates_only);
        if !aggregates_only {
            ((**(reporter as *const *const BenchmarkReporter_vtable)).ReportRuns)(
                reporter,
                &raw const (*results).non_aggregates,
            );
        }
        if !vector_Run::empty(&raw const (*results).aggregates_only) {
            ((**(reporter as *const *const BenchmarkReporter_vtable)).ReportRuns)(
                reporter,
                &raw const (*results).aggregates_only,
            );
        }
    }
}

pub unsafe fn RunBenchmarks(
    benchmarks: *const vector_BenchmarkInstance,
    display_reporter: *mut BenchmarkReporter,
    file_reporter: *mut BenchmarkReporter,
) {
    GetNullLogInstance();
    // Determine the width of the name field using a minimum width of 10.
    let mut might_have_aggregates: bool = *FLAGS_benchmark_repetitions.p() > 1;
    let mut name_field_width: usize = 10;
    let mut stat_field_width: usize = 0;
    for benchmark in
        rt::each(vector_BenchmarkInstance::begin(benchmarks).__i_, vector_BenchmarkInstance::end_const(benchmarks).__i_)
    {
        {
            rt::temp!(t_1, string);
            name_field_width = name_field_width.max(string::size({
                BenchmarkName::str_(t_1.p(), BenchmarkInstance::name(benchmark));
                t_1.live()
            }));
        }
        might_have_aggregates |= BenchmarkInstance::repetitions(benchmark) > 1;
        let range_2: *const vector_Statistics = BenchmarkInstance::statistics(benchmark);
        for Stat in rt::each(vector_Statistics::begin(range_2).__i_, vector_Statistics::end_const(range_2).__i_) {
            stat_field_width = stat_field_width.max(string::size(&raw const (*Stat).name_));
        }
    }
    if might_have_aggregates {
        name_field_width = name_field_width.wrapping_add(1usize.wrapping_add(stat_field_width));
    }
    // Print header here
    let mut context = rt::room!(BenchmarkReporter_Context);
    BenchmarkReporter_Context::ctor(&raw mut context);
    context.name_field_width = name_field_width;
    // Keep track of running times of all instances of each benchmark family.
    let mut per_family_reports = rt::room!(map_i32_PerFamilyRunReports);
    map_i32_PerFamilyRunReports::ctor(&raw mut per_family_reports);
    let _per_family_reports = rt::guard(&raw mut per_family_reports);
    if ((**(display_reporter as *const *const BenchmarkReporter_vtable)).ReportContext)(
        display_reporter,
        &raw const context,
    ) && (file_reporter.is_null()
        || ((**(file_reporter as *const *const BenchmarkReporter_vtable)).ReportContext)(
            file_reporter,
            &raw const context,
        ))
    {
        FlushStreams(display_reporter);
        FlushStreams(file_reporter);
        let mut num_repetitions_total: usize = 0;
        // This perfcounters object needs to be created before the runners vector
        // below so it outlasts their lifetime.
        rt::large!(perfcounters, PerfCountersMeasurement);
        {
            rt::temp!(t_2, vector_string);
            StrSplit(t_2.p(), FLAGS_benchmark_perf_counters.p(), b',' as i8);
            PerfCountersMeasurement::ctor(perfcounters, t_2.live());
        }
        let _perfcounters = rt::guard(perfcounters);
        // Vector of benchmarks to run
        let mut runners = vector_BenchmarkRunner::new();
        let _runners = rt::guard(&raw mut runners);
        vector_BenchmarkRunner::reserve(&raw mut runners, vector_BenchmarkInstance::size(benchmarks));
        // Count the number of benchmarks with threads to warn the user in case
        // performance counters are used.
        let mut benchmarks_with_threads: i32 = 0;
        // Loop through all benchmarks
        for benchmark in rt::each(
            vector_BenchmarkInstance::begin(benchmarks).__i_,
            vector_BenchmarkInstance::end_const(benchmarks).__i_,
        ) {
            let mut reports_for_family: *mut BenchmarkReporter_PerFamilyRunReports =
                std::ptr::null_mut::<BenchmarkReporter_PerFamilyRunReports>();
            if BenchmarkInstance::complexity(benchmark) as i32 != oNone as i32 {
                reports_for_family = map_i32_PerFamilyRunReports::op_index(
                    &raw mut per_family_reports,
                    &mut BenchmarkInstance::family_index(benchmark),
                );
            }
            benchmarks_with_threads =
                benchmarks_with_threads.wrapping_add((BenchmarkInstance::threads(benchmark) > 1) as i32);
            vector_BenchmarkRunner::emplace_back_cbae(
                &raw mut runners,
                benchmark,
                &mut { perfcounters },
                &raw mut reports_for_family,
            );
            let num_repeats_of_this_instance =
                BenchmarkRunner::GetNumRepeats(vector_BenchmarkRunner::back(&raw mut runners));
            num_repetitions_total = num_repetitions_total.wrapping_add(num_repeats_of_this_instance as usize);
            if !reports_for_family.is_null() {
                (*reports_for_family).num_runs_total =
                    (*reports_for_family).num_runs_total.wrapping_add(num_repeats_of_this_instance);
            }
        }
        // The use of performance counters with threads would be unintuitive for
        // the average user so we need to warn them about this case
        if benchmarks_with_threads > 0 && PerfCountersMeasurement::num_counters(perfcounters) > 0 {
            internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_95c61(op_shl_usize(internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_735df(op_shl_i32(internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_b8afa(GetErrorLogInstance(), c"***WARNING*** There are ".as_ptr() as *const [i8; 25]), &raw const benchmarks_with_threads), c" benchmarks with threads and ".as_ptr() as *const [i8; 30]), &PerfCountersMeasurement::num_counters(perfcounters)), c" performance counters were requested. Beware counters will reflect the combined usage across all threads.\n".as_ptr() as *const [i8; 107]);
        }
        let mut repetition_indices = vector_usize::__Cr_new_ed013();
        let _repetition_indices = rt::guard(&raw mut repetition_indices);
        vector_usize::reserve(&raw mut repetition_indices, num_repetitions_total);
        let mut runner_index: usize = 0;
        let num_runners = vector_BenchmarkRunner::size(&raw const runners);
        while runner_index != num_runners {
            let runner: *const BenchmarkRunner = vector_BenchmarkRunner::op_index(&raw mut runners, runner_index);
            fill_n_3afc(
                back_inserter_vector_usize(&raw mut repetition_indices),
                BenchmarkRunner::GetNumRepeats(runner),
                &raw const runner_index,
            );
            runner_index = runner_index.wrapping_add(1);
        }
        if *FLAGS_benchmark_enable_random_interleaving.p() {
            let mut rd = rt::room!(random_device);
            random_device::ctor(&raw mut rd);
            let _rd = rt::guard(&raw mut rd);
            rt::large!(g, mt19937);
            mt19937::ctor(g, call(&raw mut rd) as usize);
            shuffle_e4f0(
                vector_usize::__Cr_begin_0d1a4(&raw mut repetition_indices),
                vector_usize::__Cr_end_cc3a1(&raw mut repetition_indices),
                g,
            );
        }
        for repetition_index in rt::values(
            vector_usize::__Cr_begin_0d1a4(&raw mut repetition_indices).__i_,
            vector_usize::__Cr_end_cc3a1(&raw mut repetition_indices).__i_,
        ) {
            let runner: *mut BenchmarkRunner = vector_BenchmarkRunner::op_index(&raw mut runners, repetition_index);
            BenchmarkRunner::DoOneRepetition(runner);
            if BenchmarkRunner::HasRepeatsRemaining(runner) {
                continue;
            }
            BenchmarkReporter::ReportRunsConfig(
                display_reporter,
                BenchmarkRunner::GetMinTime(runner),
                BenchmarkRunner::HasExplicitIters(runner),
                BenchmarkRunner::GetIters(runner),
            );
            if !file_reporter.is_null() {
                BenchmarkReporter::ReportRunsConfig(
                    file_reporter,
                    BenchmarkRunner::GetMinTime(runner),
                    BenchmarkRunner::HasExplicitIters(runner),
                    BenchmarkRunner::GetIters(runner),
                );
            }
            let mut run_results = RunResults::new_RunResults_ref(BenchmarkRunner::GetResults(runner));
            let _run_results = rt::guard(&raw mut run_results);
            // Maybe calculate complexity report
            let mut reports_for_family =
                BenchmarkRunner::GetReportsForFamily(runner) as *const BenchmarkReporter_PerFamilyRunReports;
            if !reports_for_family.is_null() {
                if (*reports_for_family).num_runs_done == (*reports_for_family).num_runs_total {
                    let mut additional_run_stats = rt::room!(vector_Run);
                    ComputeBigO(&raw mut additional_run_stats, &raw const (*reports_for_family).Runs);
                    let _additional_run_stats = rt::guard(&raw mut additional_run_stats);
                    vector_Run::insert___wrap_iter_Run_ptr_0(
                        &raw mut run_results.aggregates_only,
                        __wrap_iter_const_Run_ptr::new_Run_ptr_0(vector_Run::end(&raw mut run_results.aggregates_only)),
                        vector_Run::begin(&raw mut additional_run_stats),
                        vector_Run::end(&raw mut additional_run_stats),
                    );
                    map_i32_PerFamilyRunReports::erase(
                        &raw mut per_family_reports,
                        &((*vector_Run::front(&raw const (*reports_for_family).Runs)).family_index as i32),
                    );
                }
            }
            Report(display_reporter, file_reporter, &raw const run_results);
        }
    }
    ((**(display_reporter as *const *const BenchmarkReporter_vtable)).Finalize)(display_reporter);
    if !file_reporter.is_null() {
        ((**(file_reporter as *const *const BenchmarkReporter_vtable)).Finalize)(file_reporter);
    }
    FlushStreams(display_reporter);
    FlushStreams(file_reporter);
}

pub unsafe fn CreateReporter(
    name: *const string,
    output_opts: ConsoleReporter_OutputOptions,
) -> unique_ptr_BenchmarkReporter {
    if op_eq_i8_char_traits_i8_allocator_i8(name, c"console".as_ptr()) {
        let p_1 = rt::operator_new(size_of::<ConsoleReporter>()) as *mut ConsoleReporter;
        ConsoleReporter::ctor(p_1, output_opts);
        return unique_ptr_BenchmarkReporter::new_7c08(p_1 as *mut BenchmarkReporter);
    }
    if op_eq_i8_char_traits_i8_allocator_i8(name, c"json".as_ptr()) {
        let p_2 = rt::operator_new(size_of::<JSONReporter>()) as *mut JSONReporter;
        JSONReporter::ctor(p_2);
        return unique_ptr_BenchmarkReporter::new_7c08(p_2 as *mut BenchmarkReporter);
    }
    if op_eq_i8_char_traits_i8_allocator_i8(name, c"csv".as_ptr()) {
        let p_3 = rt::operator_new(size_of::<CSVReporter>()) as *mut CSVReporter;
        CSVReporter::ctor(p_3);
        return unique_ptr_BenchmarkReporter::new_7c08(p_3 as *mut BenchmarkReporter);
    }
    op_shl_char_traits_i8_i8_ptr(
        op_shl_i8_char_traits_i8_allocator_i8(
            op_shl_char_traits_i8_i8_ptr(cerr.p(), c"Unexpected format: '".as_ptr()),
            name,
        ),
        c"'\n".as_ptr(),
    );
    flush_i8_char_traits_i8(cerr.p());
    exit(1)
}

pub unsafe fn IsZero(n: f64) -> bool { abs_f64(n) < 2.220446049250313e-16 }

pub unsafe fn GetOutputOptions(force_no_color: bool) -> ConsoleReporter_OutputOptions {
    let mut output_opts = ConsoleReporter::OO_Defaults as i32;
    let is_benchmark_color = GetOutputOptions_Lambda { force_no_color };
    if GetOutputOptions_Lambda::call(&raw const is_benchmark_color) {
        output_opts |= ConsoleReporter::OO_Color as i32;
    } else {
        output_opts &= !(ConsoleReporter::OO_Color as i32);
    }
    if *FLAGS_benchmark_counters_tabular.p() {
        output_opts |= ConsoleReporter::OO_Tabular as i32;
    } else {
        output_opts &= !(ConsoleReporter::OO_Tabular as i32);
    }
    output_opts as ConsoleReporter_OutputOptions
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetOutputOptions_Lambda {
    pub force_no_color: bool,
}

impl GetOutputOptions_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> bool {
        if (*this).force_no_color {
            return false;
        }
        if op_eq_i8_char_traits_i8_allocator_i8(FLAGS_benchmark_color.p(), c"auto".as_ptr()) {
            return IsColorTerminal();
        }
        IsTruthyFlagValue(FLAGS_benchmark_color.p())
    }
}

pub unsafe fn CreateDefaultDisplayReporter() -> unique_ptr_BenchmarkReporter {
    CreateReporter(FLAGS_benchmark_format.p(), GetOutputOptions(false))
}

pub unsafe fn RunSpecifiedBenchmarks() -> usize {
    rt::temp!(t_1, string);
    string::__Cr_ctor_string_ref_366d5(t_1.p(), FLAGS_benchmark_filter.p());
    RunSpecifiedBenchmarks_BenchmarkReporter_ptr_BenchmarkReporter_ptr_str(
        std::ptr::null_mut::<BenchmarkReporter>(),
        std::ptr::null_mut::<BenchmarkReporter>(),
        t_1.live(),
    )
}

pub unsafe fn RunSpecifiedBenchmarks_string(spec_: *mut string) -> usize {
    rt::temp!(t_1, string);
    string::__Cr_ctor_string_ref_c350e(t_1.p(), spec_);
    RunSpecifiedBenchmarks_BenchmarkReporter_ptr_BenchmarkReporter_ptr_str(
        std::ptr::null_mut::<BenchmarkReporter>(),
        std::ptr::null_mut::<BenchmarkReporter>(),
        t_1.live(),
    )
}

pub unsafe fn RunSpecifiedBenchmarks_BenchmarkReporter_ptr(display_reporter: *mut BenchmarkReporter) -> usize {
    rt::temp!(t_1, string);
    string::__Cr_ctor_string_ref_366d5(t_1.p(), FLAGS_benchmark_filter.p());
    RunSpecifiedBenchmarks_BenchmarkReporter_ptr_BenchmarkReporter_ptr_str(
        display_reporter,
        std::ptr::null_mut::<BenchmarkReporter>(),
        t_1.live(),
    )
}

pub unsafe fn RunSpecifiedBenchmarks_BenchmarkReporter_ptr_string(
    display_reporter: *mut BenchmarkReporter,
    spec_: *mut string,
) -> usize {
    rt::temp!(t_1, string);
    string::__Cr_ctor_string_ref_c350e(t_1.p(), spec_);
    RunSpecifiedBenchmarks_BenchmarkReporter_ptr_BenchmarkReporter_ptr_str(
        display_reporter,
        std::ptr::null_mut::<BenchmarkReporter>(),
        t_1.live(),
    )
}

pub unsafe fn RunSpecifiedBenchmarks_BenchmarkReporter_ptr_BenchmarkReporter_ptr(
    display_reporter: *mut BenchmarkReporter,
    file_reporter: *mut BenchmarkReporter,
) -> usize {
    rt::temp!(t_1, string);
    string::__Cr_ctor_string_ref_366d5(t_1.p(), FLAGS_benchmark_filter.p());
    RunSpecifiedBenchmarks_BenchmarkReporter_ptr_BenchmarkReporter_ptr_str(display_reporter, file_reporter, t_1.live())
}

pub unsafe fn RunSpecifiedBenchmarks_BenchmarkReporter_ptr_BenchmarkReporter_ptr_str(
    mut display_reporter: *mut BenchmarkReporter,
    mut file_reporter: *mut BenchmarkReporter,
    spec_: *mut string,
) -> usize {
    if string::empty(spec_) || op_eq_i8_char_traits_i8_allocator_i8(spec_, c"all".as_ptr()) {
        string::op_assign_i8_ptr(spec_, c".".as_ptr());
    }
    // Setup the reporters
    rt::large!(output_file, ofstream);
    ofstream::ctor(output_file);
    let _output_file = rt::guard(output_file);
    let mut default_display_reporter = unique_ptr_BenchmarkReporter::new_d112();
    let _default_display_reporter = rt::guard(&raw mut default_display_reporter);
    let mut default_file_reporter = unique_ptr_BenchmarkReporter::new_d112();
    let _default_file_reporter = rt::guard(&raw mut default_file_reporter);
    if display_reporter.is_null() {
        unique_ptr_BenchmarkReporter::op_assign(
            &raw mut default_display_reporter,
            &mut rt::scoped(CreateDefaultDisplayReporter()).0,
        );
        display_reporter = default_display_reporter.get();
    }
    let Out: *mut ostream = BenchmarkReporter::GetOutputStream(display_reporter);
    let Err_: *mut ostream = BenchmarkReporter::GetErrorStream(display_reporter);
    let fname: *const string = FLAGS_benchmark_out.p();
    if string::empty(fname) && !file_reporter.is_null() {
        op_shl_char_traits_i8_i8_ptr(
            Err_,
            c"A custom file reporter was provided but --benchmark_out=<file> was not specified.\n".as_ptr(),
        );
        ostream::flush(Out);
        ostream::flush(Err_);
        exit(1);
    }
    if !string::empty(fname) {
        ofstream::open_string_ref(output_file, fname, ios_base::out);
        if !ofstream::is_open(output_file) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(Err_, c"invalid file name: '".as_ptr()),
                    fname,
                ),
                c"'\n".as_ptr(),
            );
            ostream::flush(Out);
            ostream::flush(Err_);
            exit(1);
        }
        if file_reporter.is_null() {
            unique_ptr_BenchmarkReporter::op_assign(
                &raw mut default_file_reporter,
                &mut rt::scoped(CreateReporter(
                    FLAGS_benchmark_out_format.p(),
                    if *FLAGS_benchmark_counters_tabular.p() {
                        ConsoleReporter::OO_Tabular
                    } else {
                        ConsoleReporter::OO_None
                    },
                ))
                .0,
            );
            file_reporter = default_file_reporter.get();
        }
        BenchmarkReporter::SetOutputStream(file_reporter, output_file as *mut ostream);
        BenchmarkReporter::SetErrorStream(file_reporter, output_file as *mut ostream);
    }
    let mut benchmarks = vector_BenchmarkInstance::new();
    let _benchmarks = rt::guard(&raw mut benchmarks);
    if !FindBenchmarksInternal(spec_, &raw mut benchmarks, Err_) {
        ostream::flush(Out);
        ostream::flush(Err_);
        return 0;
    }
    if vector_BenchmarkInstance::empty(&raw const benchmarks) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(Err_, c"Failed to match any benchmarks against regex: ".as_ptr()),
                spec_,
            ),
            c"\n".as_ptr(),
        );
        ostream::flush(Out);
        ostream::flush(Err_);
        return 0;
    }
    if *FLAGS_benchmark_list_tests.p() {
        ((**(display_reporter as *const *const BenchmarkReporter_vtable)).List)(
            display_reporter,
            &raw const benchmarks,
        );
    } else {
        RunBenchmarks(&raw const benchmarks, display_reporter, file_reporter);
    }
    ostream::flush(Out);
    ostream::flush(Err_);
    vector_BenchmarkInstance::size(&raw const benchmarks)
}

// stores the time unit benchmarks use by default
pub static default_time_unit: rt::Global<TimeUnit> = rt::Global::new(kNanosecond);

pub unsafe fn GetDefaultTimeUnit() -> TimeUnit { *default_time_unit.p() }

pub unsafe fn SetDefaultTimeUnit(unit: TimeUnit) { *default_time_unit.p() = unit; }

pub unsafe fn GetBenchmarkFilter(ret: *mut string) {
    string::__Cr_ctor_string_ref_366d5(ret, FLAGS_benchmark_filter.p());
}

pub unsafe fn SetBenchmarkFilter(value: *mut string) {
    string::__Cr_op_assign_string_ref_7549b(FLAGS_benchmark_filter.p(), value);
}

pub unsafe fn GetBenchmarkVerbosity() -> i32 { *FLAGS_v.p() }

pub unsafe fn RegisterMemoryManager(manager: *mut MemoryManager) { *memory_manager.p() = manager; }

pub unsafe fn RegisterProfilerManager(manager: *mut ProfilerManager) {
    // Don't allow overwriting an existing manager.
    if !manager.is_null() {
        GetNullLogInstance();
    }
    *crate::third_party::google_benchmark_chrome::src::src::benchmark_runner::profiler_manager.p() = manager;
}

pub unsafe fn AddCustomContext(key: *mut string, value: *mut string) {
    if (*global_context.p()).is_null() {
        let p_1 = rt::operator_new(size_of::<map_string_string>()) as *mut map_string_string;
        map_string_string::__Cr_ctor_fa1d5(p_1);
        *global_context.p() = p_1;
    }
    if !map_string_string::emplace_string_string(*global_context.p(), key, value).second {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(cerr.p(), c"Failed to add custom context \"".as_ptr()),
                            key,
                        ),
                        c"\" as it already ".as_ptr(),
                    ),
                    c"exists with value \"".as_ptr(),
                ),
                value,
            ),
            c"\"\n".as_ptr(),
        );
    }
}

pub static HelperPrintf_: rt::Global<Option<unsafe fn()>> = rt::Global::zeroed();

pub unsafe fn PrintUsageAndExit() {
    rt::known(*HelperPrintf_.p())();
    flush_i8_char_traits_i8(cout.p());
    flush_i8_char_traits_i8(cerr.p());
    exit(0)
}

pub unsafe fn SetDefaultTimeUnitFromFlag(time_unit_flag: *const string) {
    if op_eq_i8_char_traits_i8_allocator_i8(time_unit_flag, c"s".as_ptr()) {
        SetDefaultTimeUnit(kSecond);
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(time_unit_flag, c"ms".as_ptr()) {
        SetDefaultTimeUnit(kMillisecond);
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(time_unit_flag, c"us".as_ptr()) {
        SetDefaultTimeUnit(kMicrosecond);
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(time_unit_flag, c"ns".as_ptr()) {
        SetDefaultTimeUnit(kNanosecond);
        return;
    }
    if !string::empty(time_unit_flag) {
        PrintUsageAndExit();
    }
}

pub unsafe fn ParseCommandLineFlags(argc: *mut i32, argv: *mut *mut i8) {
    *BenchmarkReporter_Context_executable_name.p() =
        if !argc.is_null() && *argc > 0 { *argv.add(0) } else { c"unknown".as_ptr() };
    let mut i: i32 = 1;
    while !argc.is_null() && i < *argc {
        if ParseBoolFlag(*argv.offset(i as isize), c"benchmark_list_tests".as_ptr(), FLAGS_benchmark_list_tests.p())
            || ParseStringFlag(*argv.offset(i as isize), c"benchmark_filter".as_ptr(), FLAGS_benchmark_filter.p())
            || ParseStringFlag(*argv.offset(i as isize), c"benchmark_min_time".as_ptr(), FLAGS_benchmark_min_time.p())
            || ParseDoubleFlag(
                *argv.offset(i as isize),
                c"benchmark_min_warmup_time".as_ptr(),
                FLAGS_benchmark_min_warmup_time.p(),
            )
            || ParseInt32Flag(
                *argv.offset(i as isize),
                c"benchmark_repetitions".as_ptr(),
                FLAGS_benchmark_repetitions.p(),
            )
            || ParseBoolFlag(*argv.offset(i as isize), c"benchmark_dry_run".as_ptr(), FLAGS_benchmark_dry_run.p())
            || ParseBoolFlag(
                *argv.offset(i as isize),
                c"benchmark_enable_random_interleaving".as_ptr(),
                FLAGS_benchmark_enable_random_interleaving.p(),
            )
            || ParseBoolFlag(
                *argv.offset(i as isize),
                c"benchmark_report_aggregates_only".as_ptr(),
                FLAGS_benchmark_report_aggregates_only.p(),
            )
            || ParseBoolFlag(
                *argv.offset(i as isize),
                c"benchmark_display_aggregates_only".as_ptr(),
                FLAGS_benchmark_display_aggregates_only.p(),
            )
            || ParseStringFlag(*argv.offset(i as isize), c"benchmark_format".as_ptr(), FLAGS_benchmark_format.p())
            || ParseStringFlag(*argv.offset(i as isize), c"benchmark_out".as_ptr(), FLAGS_benchmark_out.p())
            || ParseStringFlag(
                *argv.offset(i as isize),
                c"benchmark_out_format".as_ptr(),
                FLAGS_benchmark_out_format.p(),
            )
            || ParseStringFlag(*argv.offset(i as isize), c"benchmark_color".as_ptr(), FLAGS_benchmark_color.p())
            || ParseBoolFlag(
                *argv.offset(i as isize),
                c"benchmark_counters_tabular".as_ptr(),
                FLAGS_benchmark_counters_tabular.p(),
            )
            || ParseStringFlag(
                *argv.offset(i as isize),
                c"benchmark_perf_counters".as_ptr(),
                FLAGS_benchmark_perf_counters.p(),
            )
            || ParseKeyValueFlag(*argv.offset(i as isize), c"benchmark_context".as_ptr(), FLAGS_benchmark_context.p())
            || ParseStringFlag(*argv.offset(i as isize), c"benchmark_time_unit".as_ptr(), FLAGS_benchmark_time_unit.p())
            || ParseInt32Flag(*argv.offset(i as isize), c"v".as_ptr(), FLAGS_v.p())
        {
            let mut j = i;
            while j != (*argc).wrapping_sub(1) {
                *argv.offset(j as isize) = *argv.offset(j.wrapping_add(1) as isize);
                j = j.wrapping_add(1);
            }
            *argc = (*argc).wrapping_sub(1);
            i = i.wrapping_sub(1);
        } else if IsFlag(*argv.offset(i as isize), c"help".as_ptr()) {
            PrintUsageAndExit();
        }
        i = i.wrapping_add(1);
    }
    {
        let mut t_1 = rt::room!([*mut string; 2]);
        *(&raw mut t_1 as *mut *mut string) = FLAGS_benchmark_format.p();
        *(&raw mut t_1 as *mut *mut string).add(1) = FLAGS_benchmark_out_format.p();
        let range_1 = initializer_list_string_ptr { __begin_: &raw mut t_1 as *const *mut string, __size_: 2 };
        for at_1 in rt::each(range_1.begin(), range_1.end()) {
            let flag = *at_1 as *const string;
            if !op_eq_i8_char_traits_i8_allocator_i8(flag, c"console".as_ptr())
                && !op_eq_i8_char_traits_i8_allocator_i8(flag, c"json".as_ptr())
                && !op_eq_i8_char_traits_i8_allocator_i8(flag, c"csv".as_ptr())
            {
                PrintUsageAndExit();
            }
        }
    }
    SetDefaultTimeUnitFromFlag(FLAGS_benchmark_time_unit.p());
    if string::empty(FLAGS_benchmark_color.p()) {
        PrintUsageAndExit();
    }
    if *FLAGS_benchmark_dry_run.p() {
        {
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            string::ctor_0(t_2.p(), c"dry_run".as_ptr(), rt::zeroed!(allocator_i8));
            AddCustomContext(t_2.live(), {
                string::ctor_0(t_3.p(), c"true".as_ptr(), rt::zeroed!(allocator_i8));
                t_3.live()
            });
        }
    }
    let mut begin_2 = map_string_string::__Cr_begin_8cb0b(FLAGS_benchmark_context.p());
    let end_2 = map_string_string::__Cr_end_b1892(FLAGS_benchmark_context.p());
    while op_ne___map_iterator_5ad6_ref(begin_2, end_2) {
        let kv: *const pair_const_string_string = __map_iterator_5ad6::__Cr_op_deref_const_81bc3(&raw const begin_2);
        {
            rt::temp!(t_4, string);
            rt::temp!(t_5, string);
            string::__Cr_ctor_string_ref_366d5(t_4.p(), &raw const (*kv).first);
            AddCustomContext(t_4.live(), {
                string::__Cr_ctor_string_ref_366d5(t_5.p(), &raw const (*kv).second);
                t_5.live()
            });
        }
        __map_iterator_5ad6::__Cr_op_inc_cbe74(&raw mut begin_2);
    }
}

pub unsafe fn InitializeStreams() -> i32 {
    if InitializeStreams_init_guard.begin() {
        __Cr_ctor_56029(InitializeStreams_init.p());
        rt::at_exit(InitializeStreams_init.p());
        InitializeStreams_init_guard.end();
    }
    0
}

pub static InitializeStreams_init: rt::Global<ios_base_Init> = rt::Global::zeroed();

pub static InitializeStreams_init_guard: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn get_as_unsigned_Enum(v: Enum) -> u32 { v }

pub unsafe fn get_as_unsigned_i32(v: i32) -> u32 { v as u32 }

pub static kTestChildArg: rt::Const<[i8; 29]> = rt::Const::new(rt::chars(b"--benchmark_aslr_test_child="));

pub unsafe fn ValidateNoASLRPersonalitySticks(argv0: *mut i8) -> bool {
    // Verify that the personality change survives exec() by testing in a child.
    // Some LSMs (e.g., AppArmor) may reset personality flags during execve(),
    // even though they were successfully set in the parent process.
    // This prevents infinite re-exec loops when the kernel silently resets
    // the personality after each exec.
    let mut pipefd = rt::room!([i32; 2]);
    if pipe(&raw mut pipefd as *mut i32) != 0 {
        return false;
    }
    let pid = fork();
    if pid == -1 {
        close(pipefd[0]);
        close(pipefd[1]);
        return false;
    }
    if pid == 0 {
        // Child: prepare to exec with test argument
        close(pipefd[0]);
        // Build test argument on stack (safe before exec)
        rt::large!(test_arg, [i8; 64]);
        let test_arg_len: i32 = rt::snprintf(
            test_arg as *mut i8,
            size_of::<[i8; 64]>(),
            c"%s%d".as_ptr(),
            rt::va!(kTestChildArg.p() as *const i8, pipefd[1]),
        );
        GetNullLogInstance();
        // Simple argv with just the executable and test argument
        let mut child_argv: [*mut i8; 3] = [argv0, test_arg as *mut i8, std::ptr::null_mut::<i8>()];
        execv(argv0, &raw mut child_argv as *const *mut i8);
        // If exec fails, exit
        _exit(1);
    }
    // Parent: wait for child to report back
    close(pipefd[1]);
    let mut result: i8 = 0;
    let nread = read(pipefd[0], &raw mut result as *mut rt::c_void, 1);
    close(pipefd[0]);
    let mut status: i32 = 0;
    waitpid(pid, &raw mut status, 0);
    // Did we successfully read the result and it indicates ADDR_NO_RANDOMIZE?
    status == 0 && nread == 1 && result == 1
}

pub unsafe fn MaybeReenterWithoutASLR(argc: i32, argv: *mut *mut i8) {
    // On e.g. Hexagon simulator, argv may be NULL.
    if argv.is_null() {
        return;
    }
    // Check if we are a test child process that should report personality and
    // exit
    if argc == 2 && strncmp(*argv.add(1), kTestChildArg.p() as *const i8, MaybeReenterWithoutASLR_kTestChildArgLen) == 0
    {
        let write_fd = atoi((*argv.add(1)).add(MaybeReenterWithoutASLR_kTestChildArgLen));
        let test_personality = personality(0xffffffff);
        // Write 1 if ADDR_NO_RANDOMIZE is set, 0 otherwise
        let mut result = if test_personality != -1 && (get_as_unsigned_i32(test_personality) & ADDR_NO_RANDOMIZE) != 0 {
            1i32
        } else {
            0i32
        } as i8;
        let nbytes = write(write_fd, &raw mut result as *const rt::c_void, 1);
        close(write_fd);
        if test_personality == -1 || nbytes != 1 {
            exit(1);
        }
        exit(0);
    }
    let curr_personality = personality(0xffffffff);
    // We should never fail to read-only query the current personality,
    // but let's be cautious.
    if curr_personality == -1 {
        return;
    }
    // If ASLR is already disabled, we have nothing more to do.
    if (get_as_unsigned_i32(curr_personality) & ADDR_NO_RANDOMIZE) != 0 {
        return;
    }
    // Try to change the personality to disable ASLR.
    let proposed_personality: u32 = get_as_unsigned_i32(curr_personality) | ADDR_NO_RANDOMIZE;
    let prev_personality = personality(proposed_personality as usize);
    // Have we failed to change the personality? That may happen.
    if prev_personality == -1 {
        return;
    }
    // Make sure the parsona has been updated with the no-ASLR flag,
    // otherwise we will try to reenter infinitely.
    // This seems impossible, but can happen in some docker configurations.
    let new_personality = personality(0xffffffff);
    if new_personality == -1 {
        return;
    }
    if (get_as_unsigned_i32(new_personality) & ADDR_NO_RANDOMIZE) == 0 {
        return;
    }
    // Additionally, ensure that the personality change would survive exec().
    if ValidateNoASLRPersonalitySticks(*argv.add(0)) {
        execv(*argv.add(0), argv);
    }
    // Personality doesn't survive exec() boundary, or execv() failed.
    // We need to try to un-change the personality to "re-enable" ASLR,
    // at least so that there is a warning in the output,
    // and continue as-is.
    let restored_personality: u32 = get_as_unsigned_i32(new_personality) & !get_as_unsigned_Enum(ADDR_NO_RANDOMIZE);
    personality(restored_personality as usize);
}

pub const MaybeReenterWithoutASLR_kTestChildArgLen: usize = size_of::<[i8; 29]>() - 1;

pub unsafe fn GetBenchmarkVersion(ret: *mut string) {
    string::ctor_0(ret, c"1.9.0".as_ptr(), rt::zeroed!(allocator_i8));
}

pub unsafe fn PrintDefaultHelp() {
    rt::fprintf(*stdout.p(), c"benchmark [--benchmark_list_tests={true|false}]\n          [--benchmark_filter=<regex>]\n          [--benchmark_min_time=`<integer>x` OR `<float>s` ]\n          [--benchmark_min_warmup_time=<min_warmup_time>]\n          [--benchmark_repetitions=<num_repetitions>]\n          [--benchmark_dry_run={true|false}]\n          [--benchmark_enable_random_interleaving={true|false}]\n          [--benchmark_report_aggregates_only={true|false}]\n          [--benchmark_display_aggregates_only={true|false}]\n          [--benchmark_format=<console|json|csv>]\n          [--benchmark_out=<filename>]\n          [--benchmark_out_format=<json|console|csv>]\n          [--benchmark_color={auto|true|false}]\n          [--benchmark_counters_tabular={true|false}]\n          [--benchmark_perf_counters=<counter>,...]\n          [--benchmark_context=<key>=<value>,...]\n          [--benchmark_time_unit={ns|us|ms|s}]\n          [--v=<verbosity>]\n".as_ptr(), rt::va!());
}

pub unsafe fn Initialize(argc: *mut i32, argv: *mut *mut i8, HelperPrintf: Option<unsafe fn()>) {
    *HelperPrintf_.p() = HelperPrintf;
    ParseCommandLineFlags(argc, argv);
    *LogLevel() = *FLAGS_v.p();
}

pub unsafe fn Shutdown() {
    let p_1 = *global_context.p();
    if !p_1.is_null() {
        map_string_string::__Cr_dtor_5d044(p_1);
        rt::operator_delete(p_1 as *mut rt::c_void);
    }
}

pub unsafe fn ReportUnrecognizedArguments(argc: i32, argv: *mut *mut i8) -> bool {
    for i in 1..argc {
        rt::fprintf(
            *stderr.p(),
            c"%s: error: unrecognized command-line flag: %s\n".as_ptr(),
            rt::va!(*argv.add(0), *argv.offset(i as isize)),
        );
    }
    argc > 1
}
