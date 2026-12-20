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
    _exit_2, call, cerr, close, construct_16, cout, execv, exit, fork, personality, pipe, stderr, stdout, strncmp,
    waitpid, write,
};
use crate::lib::algorithm::{fill_n, shuffle};
use crate::lib::fstream::basic_ofstream;
use crate::lib::initializer_list::initializer_list;
use crate::lib::ios::{IosBaseInit, ios_base};
use crate::lib::iterator::{__wrap_iter, back_insert_iterator, back_inserter};
use crate::lib::map::{MapCounter, MapPerFamilyRunReports, MapStringBasicStringString, __map_iterator, ne};
use crate::lib::math::abs_f64;
use crate::lib::memory::{UniquePtrBenchmarkReporter, UniquePtrStringValueTypeTreeNodeStringBasicString, allocator};
use crate::lib::ostream::{basic_ostream, flush, print_str, print_string};
use crate::lib::random::{MersenneTwisterEngine32, random_device};
use crate::lib::stdlib::atoi;
use crate::lib::string::{CharTraitsI8, basic_string, eq_str};
use crate::lib::string_view::basic_string_view;
use crate::lib::tree::{TreeIteratorStringBasicStringConst, __tree_node};
use crate::lib::utility::PairStringBasicStringConstStringBasicStringConst;
use crate::lib::vector::{
    VectorBenchmarkInstance, VectorBenchmarkReporterRun, VectorBenchmarkRunner, VectorElementOfImplCorpusTypeAllocator,
    VectorIsizeAllocator, VectorStatistics, VectorStringAllocator, VectorStringPairAllocatorF64,
};
use crate::lib::x86_64_linux_gnu::bits::unistd::read;
use crate::lib::x86_64_linux_gnu::sys::personality::{ADDR_NO_RANDOMIZE, Enum};
use crate::opaque::ValueTypeStringBasicStringConst;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::benchmark_api::DEFAULT_MIN_TIME_STR;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::counter::{Counter, CounterFlags};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::managers::{
    MemoryManager, ProfilerManager, ProfilerManagerVtable,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::{
    BenchmarkName, BenchmarkReporter, BenchmarkReporterContext, BenchmarkReporterRun, BenchmarkReporterVtable,
    CSVReporter, ConsoleReporter, JSONReporter, OutputOptions, PerFamilyRunReports,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::state::State;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::{BigO, Skipped};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::types::TimeUnit;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_api_internal::BenchmarkInstance;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_register::find_benchmarks_internal;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_runner::{
    BenchmarkRunner, MEMORY_MANAGER, PROFILER_MANAGER, RunResults,
};
use crate::third_party::google_benchmark_chrome::src::src::check::CheckHandler;
use crate::third_party::google_benchmark_chrome::src::src::colorprint::is_color_terminal;
use crate::third_party::google_benchmark_chrome::src::src::commandlineflags::{
    bool_from_env, double_from_env, int32_from_env, is_flag, is_truthy_flag_value, kv_pairs_from_env, parse_bool_flag,
    parse_double_flag, parse_int32_flag, parse_key_value_flag, parse_string_flag, string_from_env,
};
use crate::third_party::google_benchmark_chrome::src::src::complexity::compute_big_o;
use crate::third_party::google_benchmark_chrome::src::src::log::{
    get_error_log_instance, get_null_log_instance, log_level, shl, shl_i8_array,
};
use crate::third_party::google_benchmark_chrome::src::src::mutex::MutexLock;
use crate::third_party::google_benchmark_chrome::src::src::perf_counters::PerfCountersMeasurement;
use crate::third_party::google_benchmark_chrome::src::src::reporter::EXECUTABLE_NAME;
use crate::third_party::google_benchmark_chrome::src::src::string_util::str_split;
use crate::third_party::google_benchmark_chrome::src::src::thread_manager::ThreadManager;
use crate::third_party::google_benchmark_chrome::src::src::thread_timer::ThreadTimer;

/// Print a list of benchmarks. This option overrides all other options.
pub static FLAGS_BENCHMARK_LIST_TESTS: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_flags_benchmark_list_tests() {
    *FLAGS_BENCHMARK_LIST_TESTS.p() = bool_from_env(c"benchmark_list_tests".as_ptr(), false);
}

/// A regular expression that specifies the set of benchmarks to execute.  If
/// this flag is empty, or if this flag is the string \"all\", all benchmarks
/// linked into the binary are run.
pub static FLAGS_BENCHMARK_FILTER: rt::Global<basic_string<i8>> = rt::Global::zeroed();

pub unsafe fn start_flags_benchmark_filter() {
    <basic_string<i8>>::construct_with_s(
        FLAGS_BENCHMARK_FILTER.p(),
        string_from_env(c"benchmark_filter".as_ptr(), rt::EMPTY.as_ptr()),
        rt::zeroed!(allocator<i8>),
    );
    rt::at_exit!(FLAGS_BENCHMARK_FILTER.p());
}

/// Specification of how long to run the benchmark.
///
/// It can be either an exact number of iterations (specified as `<integer>x`),
/// or a minimum number of seconds (specified as `<float>s`). If the latter
/// format (ie., min seconds) is used, the system may run the benchmark longer
/// until the results are considered significant.
///
/// For backward compatibility, the `s` suffix may be omitted, in which case,
/// the specified number is interpreted as the number of seconds.
///
/// For cpu-time based tests, this is the lower bound
/// on the total cpu time used by all threads that make up the test.  For
/// real-time based tests, this is the lower bound on the elapsed time of the
/// benchmark execution, regardless of number of threads.
pub static FLAGS_BENCHMARK_MIN_TIME: rt::Global<basic_string<i8>> = rt::Global::zeroed();

pub unsafe fn start_flags_benchmark_min_time() {
    <basic_string<i8>>::construct_with_s(
        FLAGS_BENCHMARK_MIN_TIME.p(),
        string_from_env(c"benchmark_min_time".as_ptr(), DEFAULT_MIN_TIME_STR.p() as *const i8),
        rt::zeroed!(allocator<i8>),
    );
    rt::at_exit!(FLAGS_BENCHMARK_MIN_TIME.p());
}

/// Minimum number of seconds a benchmark should be run before results should be
/// taken into account. This e.g can be necessary for benchmarks of code which
/// needs to fill some form of cache before performance is of interest.
/// Note: results gathered within this period are discarded and not used for
/// reported result.
pub static FLAGS_BENCHMARK_MIN_WARMUP_TIME: rt::Global<f64> = rt::Global::zeroed();

pub unsafe fn start_flags_benchmark_min_warmup_time() {
    *FLAGS_BENCHMARK_MIN_WARMUP_TIME.p() = double_from_env(c"benchmark_min_warmup_time".as_ptr(), 0.0);
}

/// The number of runs of each benchmark. If greater than 1, the mean and
/// standard deviation of the runs will be reported.
pub static FLAGS_BENCHMARK_REPETITIONS: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_flags_benchmark_repetitions() {
    *FLAGS_BENCHMARK_REPETITIONS.p() = int32_from_env(c"benchmark_repetitions".as_ptr(), 1);
}

/// If enabled, forces each benchmark to execute exactly one iteration and one
/// repetition, bypassing any configured
/// min_time()/MinWarmUpTime()/Iterations()/Repetitions()
pub static FLAGS_BENCHMARK_DRY_RUN: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_flags_benchmark_dry_run() {
    *FLAGS_BENCHMARK_DRY_RUN.p() = bool_from_env(c"benchmark_dry_run".as_ptr(), false);
}

/// If set, enable random interleaving of repetitions of all benchmarks.
/// See http://github.com/google/benchmark/issues/1051 for details.
pub static FLAGS_BENCHMARK_ENABLE_RANDOM_INTERLEAVING: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_flags_benchmark_enable_random_interleaving() {
    *FLAGS_BENCHMARK_ENABLE_RANDOM_INTERLEAVING.p() =
        bool_from_env(c"benchmark_enable_random_interleaving".as_ptr(), false);
}

/// Report the result of each benchmark repetitions. When 'true' is specified
/// only the mean, standard deviation, and other statistics are reported for
/// repeated benchmarks. Affects all reporters.
pub static FLAGS_BENCHMARK_REPORT_AGGREGATES_ONLY: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_flags_benchmark_report_aggregates_only() {
    *FLAGS_BENCHMARK_REPORT_AGGREGATES_ONLY.p() = bool_from_env(c"benchmark_report_aggregates_only".as_ptr(), false);
}

/// Display the result of each benchmark repetitions. When 'true' is specified
/// only the mean, standard deviation, and other statistics are displayed for
/// repeated benchmarks. Unlike benchmark_report_aggregates_only, only affects
/// the display reporter, but  *NOT* file reporter, which will still contain
/// all the output.
pub static FLAGS_BENCHMARK_DISPLAY_AGGREGATES_ONLY: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_flags_benchmark_display_aggregates_only() {
    *FLAGS_BENCHMARK_DISPLAY_AGGREGATES_ONLY.p() = bool_from_env(c"benchmark_display_aggregates_only".as_ptr(), false);
}

/// The format to use for console output.
/// Valid values are 'console', 'json', or 'csv'.
pub static FLAGS_BENCHMARK_FORMAT: rt::Global<basic_string<i8>> = rt::Global::zeroed();

pub unsafe fn start_flags_benchmark_format() {
    <basic_string<i8>>::construct_with_s(
        FLAGS_BENCHMARK_FORMAT.p(),
        string_from_env(c"benchmark_format".as_ptr(), c"console".as_ptr()),
        rt::zeroed!(allocator<i8>),
    );
    rt::at_exit!(FLAGS_BENCHMARK_FORMAT.p());
}

/// The format to use for file output.
/// Valid values are 'console', 'json', or 'csv'.
pub static FLAGS_BENCHMARK_OUT_FORMAT: rt::Global<basic_string<i8>> = rt::Global::zeroed();

pub unsafe fn start_flags_benchmark_out_format() {
    <basic_string<i8>>::construct_with_s(
        FLAGS_BENCHMARK_OUT_FORMAT.p(),
        string_from_env(c"benchmark_out_format".as_ptr(), c"json".as_ptr()),
        rt::zeroed!(allocator<i8>),
    );
    rt::at_exit!(FLAGS_BENCHMARK_OUT_FORMAT.p());
}

/// The file to write additional output to.
pub static FLAGS_BENCHMARK_OUT: rt::Global<basic_string<i8>> = rt::Global::zeroed();

pub unsafe fn start_flags_benchmark_out() {
    <basic_string<i8>>::construct_with_s(
        FLAGS_BENCHMARK_OUT.p(),
        string_from_env(c"benchmark_out".as_ptr(), rt::EMPTY.as_ptr()),
        rt::zeroed!(allocator<i8>),
    );
    rt::at_exit!(FLAGS_BENCHMARK_OUT.p());
}

/// Whether to use colors in the output.  Valid values:
/// 'true'/'yes'/1, 'false'/'no'/0, and 'auto'. 'auto' means to use colors if
/// the output is being sent to a terminal and the TERM environment variable is
/// set to a terminal type that supports colors.
pub static FLAGS_BENCHMARK_COLOR: rt::Global<basic_string<i8>> = rt::Global::zeroed();

pub unsafe fn start_flags_benchmark_color() {
    <basic_string<i8>>::construct_with_s(
        FLAGS_BENCHMARK_COLOR.p(),
        string_from_env(c"benchmark_color".as_ptr(), c"auto".as_ptr()),
        rt::zeroed!(allocator<i8>),
    );
    rt::at_exit!(FLAGS_BENCHMARK_COLOR.p());
}

/// Whether to use tabular format when printing user counters to the console.
/// Valid values: 'true'/'yes'/1, 'false'/'no'/0.  Defaults to false.
pub static FLAGS_BENCHMARK_COUNTERS_TABULAR: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_flags_benchmark_counters_tabular() {
    *FLAGS_BENCHMARK_COUNTERS_TABULAR.p() = bool_from_env(c"benchmark_counters_tabular".as_ptr(), false);
}

/// List of additional perf counters to collect, in libpfm format. For more
/// information about libpfm: https://man7.org/linux/man-pages/man3/libpfm.3.html
pub static FLAGS_BENCHMARK_PERF_COUNTERS: rt::Global<basic_string<i8>> = rt::Global::zeroed();

pub unsafe fn start_flags_benchmark_perf_counters() {
    <basic_string<i8>>::construct_with_s(
        FLAGS_BENCHMARK_PERF_COUNTERS.p(),
        string_from_env(c"benchmark_perf_counters".as_ptr(), rt::EMPTY.as_ptr()),
        rt::zeroed!(allocator<i8>),
    );
    rt::at_exit!(FLAGS_BENCHMARK_PERF_COUNTERS.p());
}

/// Extra context to include in the output formatted as comma-separated key-value
/// pairs. Kept internal as it's only used for parsing from env/command line.
pub static FLAGS_BENCHMARK_CONTEXT: rt::Global<MapStringBasicStringString> = rt::Global::zeroed();

pub unsafe fn start_flags_benchmark_context() {
    {
        rt::temp!(t, MapStringBasicStringString);
        kv_pairs_from_env(FLAGS_BENCHMARK_CONTEXT.p(), c"benchmark_context".as_ptr(), {
            MapStringBasicStringString::construct(t.p());
            t.live()
        });
    }
    rt::at_exit!(FLAGS_BENCHMARK_CONTEXT.p());
}

/// Set the default time unit to use for reports
/// Valid values are 'ns', 'us', 'ms' or 's'
pub static FLAGS_BENCHMARK_TIME_UNIT: rt::Global<basic_string<i8>> = rt::Global::zeroed();

pub unsafe fn start_flags_benchmark_time_unit() {
    <basic_string<i8>>::construct_with_s(
        FLAGS_BENCHMARK_TIME_UNIT.p(),
        string_from_env(c"benchmark_time_unit".as_ptr(), rt::EMPTY.as_ptr()),
        rt::zeroed!(allocator<i8>),
    );
    rt::at_exit!(FLAGS_BENCHMARK_TIME_UNIT.p());
}

/// The level of verbose logging to output
pub static FLAGS_V: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_flags_v() { *FLAGS_V.p() = int32_from_env(c"v".as_ptr(), 0); }

/// NOLINTNEXTLINE(cppcoreguidelines-avoid-non-const-global-variables)
pub static GLOBAL_CONTEXT: rt::Global<*mut MapStringBasicStringString> =
    rt::Global::new(std::ptr::null_mut::<MapStringBasicStringString>());

pub unsafe fn get_global_context() -> *mut *mut MapStringBasicStringString { GLOBAL_CONTEXT.p() }

/// NOLINTNEXTLINE(cppcoreguidelines-avoid-non-const-global-variables)
pub static GLOBAL_FORCE_ESCAPE_POINTER: rt::Global<*const rt::c_void> = rt::Global::zeroed();

/// FIXME: Verify if LTO still messes this up?
pub unsafe fn use_char_pointer(v: *const i8) {
    // We want to escape the pointer `v` so that the compiler can not eliminate
    // computations that produced it. To do that, we escape the pointer by storing
    // it into a volatile variable, since generally, volatile store, is not
    // something the compiler is allowed to elide.
    rt::store_volatile(GLOBAL_FORCE_ESCAPE_POINTER.p(), v as *const rt::c_void);
}

impl State {
    pub unsafe fn construct(
        this: *mut Self,
        name: *mut basic_string<i8>,
        max_iters: isize,
        ranges: *const VectorIsizeAllocator,
        thread_i: i32,
        n_threads: i32,
        timer: *mut ThreadTimer,
        manager: *mut ThreadManager,
        perf_counters_measurement: *mut PerfCountersMeasurement,
        profiler_manager: *mut ProfilerManager,
    ) {
        (*this).total_iterations = 0;
        (*this).batch_leftover = 0;
        (*this).max_iterations = max_iters;
        (*this).started = false;
        (*this).finished = false;
        (*this).skipped = Skipped::NotSkipped;
        VectorIsizeAllocator::construct_copy(&raw mut (*this).range, ranges);
        (*this).complexity_n = 0;
        MapCounter::construct(&raw mut (*this).counters);
        <basic_string<i8>>::construct_move(&raw mut (*this).name, name);
        (*this).thread_index = thread_i;
        (*this).threads = n_threads;
        (*this).timer = timer;
        (*this).manager = manager;
        (*this).perf_counters_measurement = perf_counters_measurement;
        (*this).profiler_manager = profiler_manager;
        shl_i8_array::<35>(get_null_log_instance(), rt::literal(b"At least one iteration must be run\0"));
        shl_i8_array::<39>(get_null_log_instance(), rt::literal(b"thread_index must be less than threads\0"));
        // Add counters with correct flag now.  If added with `counters[name]` in
        // `pause_timing`, a new `Counter` will be inserted the first time, which
        // won't have the flag.  Inserting them now also reduces the allocations
        // during the benchmark.
        if !(*this).perf_counters_measurement.is_null() {
            let range = PerfCountersMeasurement::names((*this).perf_counters_measurement);
            for counter_name in
                rt::each(VectorStringAllocator::begin_const(range).__i, VectorStringAllocator::end_const(range).__i)
            {
                *MapCounter::index(&raw mut (*this).counters, counter_name) =
                    Counter::new(0.0, CounterFlags::AvgIterations, Counter::IS1000);
            }
        }
        // Ensure commonly accessed data is on the first cache line. State is not a
        // standard-layout type, so the offset is measured on the live object.
        //
        // The check is enabled under NDEBUG as well: a State is constructed once per
        // benchmark instance and thread, never inside the iteration loop.
        // cache_line_size=
        {
            rt::temp!(t, CheckHandler);
            shl_i8_array::<72>(
                if rt::ptr_diff(&raw mut (*this).skipped as *const i8, this as *const i8)
                    <= 64 - size_of::<Skipped>() as isize
                {
                    get_null_log_instance()
                } else {
                    CheckHandler::construct(t.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"reinterpret_cast<const char*>(&skipped_) - reinterpret_cast<const char*>(this) <= 64 - static_cast<std::ptrdiff_t>(sizeof(skipped_))".as_ptr(), __size: 132, _of: std::marker::PhantomData }, basic_string_view::<i8, CharTraitsI8> { __data: c"../../third_party/google_benchmark_chrome/src/src/benchmark.cc".as_ptr(), __size: 62, _of: std::marker::PhantomData }, basic_string_view::<i8, CharTraitsI8>::from_s(c"State".as_ptr()), 234);
                    CheckHandler::get_log(t.live())
                },
                rt::literal(b"the commonly accessed members of State must fit in the first cache line\0"),
            );
        }
    }

    /// The checked entry points above forward here; keeping the bodies out of
    /// line keeps the assertions with the caller, whose NDEBUG decides whether
    /// they are compiled in.
    pub unsafe fn pause_timing_impl(this: *mut Self) {
        // Add in time accumulated so far
        ThreadTimer::stop_timer((*this).timer);
        if !(*this).perf_counters_measurement.is_null() {
            rt::scoped!(VectorStringPairAllocatorF64, measurements = VectorStringPairAllocatorF64::new());
            if !PerfCountersMeasurement::stop((*this).perf_counters_measurement, &raw mut measurements) {
                shl_i8_array::<37>(get_null_log_instance(), rt::literal(b"Perf counters read the value failed.\0"));
            }
            for name_and_measurement in rt::each(
                VectorStringPairAllocatorF64::begin(&raw mut measurements).__i,
                VectorStringPairAllocatorF64::end(&raw mut measurements).__i,
            ) {
                let name = &raw const (*name_and_measurement).first;
                let measurement = (*name_and_measurement).second;
                // Counter was inserted with `AvgIterations` flag by the constructor.
                (*MapCounter::index(&raw mut (*this).counters, name)).value += measurement;
            }
        }
    }

    pub unsafe fn resume_timing_impl(this: *mut Self) {
        ThreadTimer::start_timer((*this).timer);
        if !(*this).perf_counters_measurement.is_null() {
            PerfCountersMeasurement::start((*this).perf_counters_measurement);
        }
    }

    pub unsafe fn skip_with_message(this: *mut Self, msg: *const basic_string<i8>) {
        (*this).skipped = Skipped::SkippedWithMessage;
        {
            let _l = rt::scoped(MutexLock::new(ThreadManager::get_benchmark_mutex((*this).manager)));
            if matches!((*(*this).manager).results.skipped, Skipped::NotSkipped) {
                <basic_string<i8>>::assign_str_str_2(&raw mut (*(*this).manager).results.skip_message, msg);
                (*(*this).manager).results.skipped = (*this).skipped;
            }
        }
        (*this).total_iterations = 0;
        if ThreadTimer::running((*this).timer) {
            ThreadTimer::stop_timer((*this).timer);
        }
    }

    pub unsafe fn skip_with_error(this: *mut Self, msg: *const basic_string<i8>) {
        (*this).skipped = Skipped::SkippedWithError;
        {
            let _l = rt::scoped(MutexLock::new(ThreadManager::get_benchmark_mutex((*this).manager)));
            if matches!((*(*this).manager).results.skipped, Skipped::NotSkipped) {
                <basic_string<i8>>::assign_str_str_2(&raw mut (*(*this).manager).results.skip_message, msg);
                (*(*this).manager).results.skipped = (*this).skipped;
            }
        }
        (*this).total_iterations = 0;
        if ThreadTimer::running((*this).timer) {
            ThreadTimer::stop_timer((*this).timer);
        }
    }

    pub unsafe fn set_iteration_time(this: *mut Self, seconds: f64) {
        ThreadTimer::set_iteration_time((*this).timer, seconds);
    }

    pub unsafe fn set_label(this: *mut Self, label: *const basic_string<i8>) {
        let _l = rt::scoped(MutexLock::new(ThreadManager::get_benchmark_mutex((*this).manager)));
        <basic_string<i8>>::assign_str_str_2(&raw mut (*(*this).manager).results.report_label, label);
    }

    pub unsafe fn start_keep_running(this: *mut Self) {
        get_null_log_instance();
        (*this).started = true;
        (*this).total_iterations = if Self::skipped(this) { 0 } else { (*this).max_iterations };
        if !(*this).profiler_manager.is_null() {
            ((**((*this).profiler_manager as *const *const ProfilerManagerVtable)).after_setup_start_with_state)(
                (*this).profiler_manager,
                this,
            );
        }
        ThreadManager::start_stop_barrier((*this).manager);
        if !Self::skipped(this) {
            Self::resume_timing(this);
        }
    }

    pub unsafe fn finish_keep_running(this: *mut Self) {
        get_null_log_instance();
        if !Self::skipped(this) {
            Self::pause_timing(this);
        }
        // Total iterations has now wrapped around past 0. Fix this.
        (*this).total_iterations = 0;
        (*this).finished = true;
        ThreadManager::start_stop_barrier((*this).manager);
        if !(*this).profiler_manager.is_null() {
            ((**((*this).profiler_manager as *const *const ProfilerManagerVtable)).before_teardown_stop_with_state)(
                (*this).profiler_manager,
                this,
            );
        }
    }
}

/// Flushes streams after invoking reporter methods that write to them. This
/// ensures users get timely updates even when streams are not line-buffered.
pub unsafe fn flush_streams(reporter: *mut BenchmarkReporter) {
    if reporter.is_null() {
        return;
    }
    flush(BenchmarkReporter::get_output_stream(reporter));
    flush(BenchmarkReporter::get_error_stream(reporter));
}

/// Reports in both display and file reporters.
pub unsafe fn report(
    display_reporter: *mut BenchmarkReporter,
    file_reporter: *mut BenchmarkReporter,
    run_results: *const RunResults,
) {
    let report_one = ReportClosure { _empty: 0 };
    ReportClosure::call(
        &raw const report_one,
        display_reporter,
        (*run_results).display_report_aggregates_only,
        run_results,
    );
    if !file_reporter.is_null() {
        ReportClosure::call(
            &raw const report_one,
            file_reporter,
            (*run_results).file_report_aggregates_only,
            run_results,
        );
    }
    flush_streams(display_reporter);
    flush_streams(file_reporter);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReportClosure {
    pub _empty: u8,
}

impl ReportClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        reporter: *mut BenchmarkReporter,
        mut aggregates_only: bool,
        results: *const RunResults,
    ) {
        // If there are no aggregates, do output non-aggregates.
        aggregates_only &= !VectorBenchmarkReporterRun::empty(&raw const (*results).aggregates_only);
        if !aggregates_only {
            ((**(reporter as *const *const BenchmarkReporterVtable)).report_runs)(
                reporter,
                &raw const (*results).non_aggregates,
            );
        }
        if !VectorBenchmarkReporterRun::empty(&raw const (*results).aggregates_only) {
            ((**(reporter as *const *const BenchmarkReporterVtable)).report_runs)(
                reporter,
                &raw const (*results).aggregates_only,
            );
        }
    }
}

pub unsafe fn run_benchmarks(
    benchmarks: *const VectorBenchmarkInstance,
    display_reporter: *mut BenchmarkReporter,
    file_reporter: *mut BenchmarkReporter,
) {
    // Note the file_reporter can be null.
    get_null_log_instance();
    // Determine the width of the name field using a minimum width of 10.
    let mut might_have_aggregates = *FLAGS_BENCHMARK_REPETITIONS.p() > 1;
    let mut name_field_width: usize = 10;
    let mut stat_field_width: usize = 0;
    for benchmark in rt::each(
        VectorBenchmarkInstance::begin_const(benchmarks).__i,
        VectorBenchmarkInstance::end_const(benchmarks).__i,
    ) {
        {
            rt::temp!(t, basic_string<i8>);
            name_field_width = name_field_width.max(<basic_string<i8>>::size({
                BenchmarkName::str(t.p(), BenchmarkInstance::name(benchmark));
                t.live()
            }));
        }
        might_have_aggregates |= BenchmarkInstance::repetitions(benchmark) > 1;
        let range = BenchmarkInstance::statistics(benchmark);
        for stat in rt::each(VectorStatistics::begin_const(range).__i, VectorStatistics::end_const(range).__i) {
            stat_field_width = stat_field_width.max(<basic_string<i8>>::size(&raw const (*stat).name));
        }
    }
    if might_have_aggregates {
        name_field_width = name_field_width.wrapping_add(1usize.wrapping_add(stat_field_width));
    }
    // Print header here
    rt::local!(context = BenchmarkReporterContext::construct());
    (*context).name_field_width = name_field_width;
    // Keep track of running times of all instances of each benchmark family.
    // family_index
    rt::object!(per_family_reports = MapPerFamilyRunReports::construct());
    if ((**(display_reporter as *const *const BenchmarkReporterVtable)).report_context)(display_reporter, context)
        && (file_reporter.is_null()
            || ((**(file_reporter as *const *const BenchmarkReporterVtable)).report_context)(file_reporter, context))
    {
        flush_streams(display_reporter);
        flush_streams(file_reporter);
        let mut num_repetitions_total: usize = 0;
        // This perfcounters object needs to be created before the runners vector
        // below so it outlasts their lifetime.
        rt::local!(perfcounters, PerfCountersMeasurement);
        {
            rt::temp!(t, VectorStringAllocator);
            str_split(t.p(), FLAGS_BENCHMARK_PERF_COUNTERS.p(), b',' as i8);
            PerfCountersMeasurement::construct(perfcounters, t.live());
        }
        let _perfcounters = rt::guard(perfcounters);
        // Vector of benchmarks to run
        rt::scoped!(VectorBenchmarkRunner, runners = VectorBenchmarkRunner::new());
        VectorBenchmarkRunner::reserve_2(&raw mut runners, VectorBenchmarkInstance::size(benchmarks));
        // Count the number of benchmarks with threads to warn the user in case
        // performance counters are used.
        let mut benchmarks_with_threads: i32 = 0;
        // Loop through all benchmarks
        for benchmark in rt::each(
            VectorBenchmarkInstance::begin_const(benchmarks).__i,
            VectorBenchmarkInstance::end_const(benchmarks).__i,
        ) {
            let mut reports_for_family: *mut PerFamilyRunReports = std::ptr::null_mut::<PerFamilyRunReports>();
            if !matches!(BenchmarkInstance::complexity(benchmark), BigO::oNone) {
                reports_for_family = MapPerFamilyRunReports::index_move_2(
                    per_family_reports,
                    &mut BenchmarkInstance::family_index(benchmark),
                );
            }
            benchmarks_with_threads =
                benchmarks_with_threads.wrapping_add((BenchmarkInstance::threads(benchmark) > 1) as i32);
            VectorBenchmarkRunner::emplace_back_ref_3::<
                BenchmarkInstance,
                *mut PerfCountersMeasurement,
                *mut PerFamilyRunReports,
                PerfCountersMeasurement,
            >(&raw mut runners, benchmark, &mut { perfcounters }, &raw mut reports_for_family);
            let num_repeats_of_this_instance =
                BenchmarkRunner::get_num_repeats(VectorBenchmarkRunner::back(&raw mut runners));
            num_repetitions_total = num_repetitions_total.wrapping_add(num_repeats_of_this_instance as usize);
            if !reports_for_family.is_null() {
                (*reports_for_family).num_runs_total =
                    (*reports_for_family).num_runs_total.wrapping_add(num_repeats_of_this_instance);
            }
        }
        // The use of performance counters with threads would be unintuitive for
        // the average user so we need to warn them about this case
        if benchmarks_with_threads > 0 && PerfCountersMeasurement::num_counters(perfcounters) > 0 {
            shl_i8_array::<107>(shl::<usize>(shl_i8_array::<30>(shl::<i32>(shl_i8_array::<25>(get_error_log_instance(), rt::literal(b"***WARNING*** There are \0")), &raw const benchmarks_with_threads), rt::literal(b" benchmarks with threads and \0")), &PerfCountersMeasurement::num_counters(perfcounters)), rt::literal(b" performance counters were requested. Beware counters will reflect the combined usage across all threads.\n\0"));
        }
        rt::scoped!(
            VectorElementOfImplCorpusTypeAllocator,
            repetition_indices = VectorElementOfImplCorpusTypeAllocator::new()
        );
        VectorElementOfImplCorpusTypeAllocator::reserve_usize(&raw mut repetition_indices, num_repetitions_total);
        let mut runner_index: usize = 0;
        let num_runners = VectorBenchmarkRunner::size(&raw const runners);
        while runner_index != num_runners {
            let runner = VectorBenchmarkRunner::index(&raw mut runners, runner_index) as *const BenchmarkRunner;
            fill_n::<back_insert_iterator<VectorElementOfImplCorpusTypeAllocator>, i32, usize>(
                back_inserter::<VectorElementOfImplCorpusTypeAllocator>(&raw mut repetition_indices),
                BenchmarkRunner::get_num_repeats(runner),
                &raw const runner_index,
            );
            runner_index = runner_index.wrapping_add(1);
        }
        if *FLAGS_BENCHMARK_ENABLE_RANDOM_INTERLEAVING.p() {
            rt::object!(rd = random_device::construct());
            rt::local!(g = MersenneTwisterEngine32::construct(call(rd) as usize));
            shuffle::<usize, MersenneTwisterEngine32, usize>(
                VectorElementOfImplCorpusTypeAllocator::begin(&raw mut repetition_indices),
                VectorElementOfImplCorpusTypeAllocator::end(&raw mut repetition_indices),
                g,
            );
        }
        for repetition_index in rt::values(
            VectorElementOfImplCorpusTypeAllocator::begin(&raw mut repetition_indices).__i,
            VectorElementOfImplCorpusTypeAllocator::end(&raw mut repetition_indices).__i,
        ) {
            let runner = VectorBenchmarkRunner::index(&raw mut runners, repetition_index);
            BenchmarkRunner::do_one_repetition(runner);
            if BenchmarkRunner::has_repeats_remaining(runner) {
                continue;
            }
            // FIXME: report each repetition separately, not all of them in bulk.

            BenchmarkReporter::report_runs_config(
                display_reporter,
                BenchmarkRunner::get_min_time(runner),
                BenchmarkRunner::has_explicit_iters(runner),
                BenchmarkRunner::get_iters(runner),
            );
            if !file_reporter.is_null() {
                BenchmarkReporter::report_runs_config(
                    file_reporter,
                    BenchmarkRunner::get_min_time(runner),
                    BenchmarkRunner::has_explicit_iters(runner),
                    BenchmarkRunner::get_iters(runner),
                );
            }
            rt::scoped!(RunResults, run_results = RunResults::new_move(BenchmarkRunner::get_results(runner)));
            // Maybe calculate complexity report
            let mut reports_for_family = BenchmarkRunner::get_reports_for_family(runner) as *const PerFamilyRunReports;
            if !reports_for_family.is_null() {
                if (*reports_for_family).num_runs_done == (*reports_for_family).num_runs_total {
                    rt::object!(
                        VectorBenchmarkReporterRun,
                        additional_run_stats = compute_big_o(&raw const (*reports_for_family).runs)
                    );
                    VectorBenchmarkReporterRun::insert_with_last_benchmark_reporter_run(
                        &raw mut run_results.aggregates_only,
                        __wrap_iter::<*const BenchmarkReporterRun>::from_ptr(VectorBenchmarkReporterRun::end(
                            &raw mut run_results.aggregates_only,
                        )),
                        VectorBenchmarkReporterRun::begin(additional_run_stats),
                        VectorBenchmarkReporterRun::end(additional_run_stats),
                    );
                    MapPerFamilyRunReports::erase_k_2(
                        per_family_reports,
                        &((*VectorBenchmarkReporterRun::front_const(&raw const (*reports_for_family).runs)).family_index
                            as i32),
                    );
                }
            }
            report(display_reporter, file_reporter, &raw const run_results);
        }
    }
    ((**(display_reporter as *const *const BenchmarkReporterVtable)).finalize)(display_reporter);
    if !file_reporter.is_null() {
        ((**(file_reporter as *const *const BenchmarkReporterVtable)).finalize)(file_reporter);
    }
    flush_streams(display_reporter);
    flush_streams(file_reporter);
}

pub unsafe fn create_reporter(name: *const basic_string<i8>, output_opts: OutputOptions) -> UniquePtrBenchmarkReporter {
    if eq_str(name, c"console".as_ptr()) {
        let p = rt::operator_new(size_of::<ConsoleReporter>()) as *mut ConsoleReporter;
        ConsoleReporter::construct(p, output_opts);
        return UniquePtrBenchmarkReporter::with_p(p as *mut BenchmarkReporter);
    }
    if eq_str(name, c"json".as_ptr()) {
        let p = rt::operator_new(size_of::<JSONReporter>()) as *mut JSONReporter;
        JSONReporter::construct(p);
        return UniquePtrBenchmarkReporter::with_p(p as *mut BenchmarkReporter);
    }
    if eq_str(name, c"csv".as_ptr()) {
        let p = rt::operator_new(size_of::<CSVReporter>()) as *mut CSVReporter;
        CSVReporter::construct(p);
        return UniquePtrBenchmarkReporter::with_p(p as *mut BenchmarkReporter);
    }
    print_str(print_string(print_str(cerr.p(), c"Unexpected format: '".as_ptr()), name), c"'\n".as_ptr());
    flush(cerr.p());
    exit(1)
}

pub unsafe fn is_zero(n: f64) -> bool { abs_f64(n) < 2.220446049250313e-16 }

pub unsafe fn get_output_options(force_no_color: bool) -> OutputOptions {
    let mut output_opts = OutputOptions::OO_Defaults as i32;
    let is_benchmark_color = GetOutputOptionsClosure { force_no_color };
    if GetOutputOptionsClosure::call(&raw const is_benchmark_color) {
        output_opts |= OutputOptions::OO_Color as i32;
    } else {
        output_opts &= !(OutputOptions::OO_Color as i32);
    }
    if *FLAGS_BENCHMARK_COUNTERS_TABULAR.p() {
        output_opts |= OutputOptions::OO_Tabular as i32;
    } else {
        output_opts &= !(OutputOptions::OO_Tabular as i32);
    }
    OutputOptions::output_options(output_opts as u32)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetOutputOptionsClosure {
    pub force_no_color: bool,
}

impl GetOutputOptionsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> bool {
        if (*this).force_no_color {
            return false;
        }
        if eq_str(FLAGS_BENCHMARK_COLOR.p(), c"auto".as_ptr()) {
            return is_color_terminal();
        }
        is_truthy_flag_value(FLAGS_BENCHMARK_COLOR.p())
    }
}

pub unsafe fn create_default_display_reporter() -> UniquePtrBenchmarkReporter {
    create_reporter(FLAGS_BENCHMARK_FORMAT.p(), get_output_options(false))
}

pub unsafe fn run_specified_benchmarks() -> usize {
    rt::temp!(t, basic_string<i8>);
    <basic_string<i8>>::construct_copy(t.p(), FLAGS_BENCHMARK_FILTER.p());
    run_specified_benchmarks_with_display_reporter_and_file_reporter_and_spec(
        std::ptr::null_mut::<BenchmarkReporter>(),
        std::ptr::null_mut::<BenchmarkReporter>(),
        t.live(),
    )
}

pub unsafe fn run_specified_benchmarks_with_spec(spec_: *mut basic_string<i8>) -> usize {
    rt::temp!(t, basic_string<i8>);
    <basic_string<i8>>::construct_move(t.p(), spec_);
    run_specified_benchmarks_with_display_reporter_and_file_reporter_and_spec(
        std::ptr::null_mut::<BenchmarkReporter>(),
        std::ptr::null_mut::<BenchmarkReporter>(),
        t.live(),
    )
}

pub unsafe fn run_specified_benchmarks_with_display_reporter(display_reporter: *mut BenchmarkReporter) -> usize {
    rt::temp!(t, basic_string<i8>);
    <basic_string<i8>>::construct_copy(t.p(), FLAGS_BENCHMARK_FILTER.p());
    run_specified_benchmarks_with_display_reporter_and_file_reporter_and_spec(
        display_reporter,
        std::ptr::null_mut::<BenchmarkReporter>(),
        t.live(),
    )
}

pub unsafe fn run_specified_benchmarks_with_display_reporter_and_spec(
    display_reporter: *mut BenchmarkReporter,
    spec_: *mut basic_string<i8>,
) -> usize {
    rt::temp!(t, basic_string<i8>);
    <basic_string<i8>>::construct_move(t.p(), spec_);
    run_specified_benchmarks_with_display_reporter_and_file_reporter_and_spec(
        display_reporter,
        std::ptr::null_mut::<BenchmarkReporter>(),
        t.live(),
    )
}

pub unsafe fn run_specified_benchmarks_with_display_reporter_and_file_reporter(
    display_reporter: *mut BenchmarkReporter,
    file_reporter: *mut BenchmarkReporter,
) -> usize {
    rt::temp!(t, basic_string<i8>);
    <basic_string<i8>>::construct_copy(t.p(), FLAGS_BENCHMARK_FILTER.p());
    run_specified_benchmarks_with_display_reporter_and_file_reporter_and_spec(display_reporter, file_reporter, t.live())
}

pub unsafe fn run_specified_benchmarks_with_display_reporter_and_file_reporter_and_spec(
    mut display_reporter: *mut BenchmarkReporter,
    mut file_reporter: *mut BenchmarkReporter,
    spec_: *mut basic_string<i8>,
) -> usize {
    if <basic_string<i8>>::empty(spec_) || eq_str(spec_, c"all".as_ptr()) {
        <basic_string<i8>>::assign_str_2(spec_, c".".as_ptr()); // Regexp that matches all benchmarks
    }
    // Setup the reporters
    rt::object!(output_file = basic_ofstream::construct());
    rt::scoped!(UniquePtrBenchmarkReporter, default_display_reporter = UniquePtrBenchmarkReporter::new());
    rt::scoped!(UniquePtrBenchmarkReporter, default_file_reporter = UniquePtrBenchmarkReporter::new());
    if display_reporter.is_null() {
        UniquePtrBenchmarkReporter::assign_move::<(), ()>(
            &raw mut default_display_reporter,
            &mut rt::scoped(create_default_display_reporter()).0,
        );
        display_reporter = default_display_reporter.get();
    }
    let out = BenchmarkReporter::get_output_stream(display_reporter);
    let err = BenchmarkReporter::get_error_stream(display_reporter);
    let fname = FLAGS_BENCHMARK_OUT.p() as *const basic_string<i8>;
    if <basic_string<i8>>::empty(fname) && !file_reporter.is_null() {
        print_str(err, c"A custom file reporter was provided but --benchmark_out=<file> was not specified.\n".as_ptr());
        basic_ostream::flush(out);
        basic_ostream::flush(err);
        exit(1);
    }
    if !<basic_string<i8>>::empty(fname) {
        basic_ofstream::open_string(output_file, fname, ios_base::OUT);
        if !basic_ofstream::is_open(output_file) {
            print_str(print_string(print_str(err, c"invalid file name: '".as_ptr()), fname), c"'\n".as_ptr());
            basic_ostream::flush(out);
            basic_ostream::flush(err);
            exit(1);
        }
        if file_reporter.is_null() {
            UniquePtrBenchmarkReporter::assign_move::<(), ()>(
                &raw mut default_file_reporter,
                &mut rt::scoped(create_reporter(
                    FLAGS_BENCHMARK_OUT_FORMAT.p(),
                    if *FLAGS_BENCHMARK_COUNTERS_TABULAR.p() {
                        OutputOptions::OO_Tabular
                    } else {
                        OutputOptions::OO_None
                    },
                ))
                .0,
            );
            file_reporter = default_file_reporter.get();
        }
        BenchmarkReporter::set_output_stream(file_reporter, output_file as *mut basic_ostream);
        BenchmarkReporter::set_error_stream(file_reporter, output_file as *mut basic_ostream);
    }
    rt::scoped!(VectorBenchmarkInstance, benchmarks = VectorBenchmarkInstance::new());
    if !find_benchmarks_internal(spec_, &raw mut benchmarks, err) {
        basic_ostream::flush(out);
        basic_ostream::flush(err);
        return 0;
    }
    if VectorBenchmarkInstance::empty(&raw const benchmarks) {
        print_str(
            print_string(print_str(err, c"Failed to match any benchmarks against regex: ".as_ptr()), spec_),
            c"\n".as_ptr(),
        );
        basic_ostream::flush(out);
        basic_ostream::flush(err);
        return 0;
    }
    if *FLAGS_BENCHMARK_LIST_TESTS.p() {
        ((**(display_reporter as *const *const BenchmarkReporterVtable)).list)(display_reporter, &raw const benchmarks);
    } else {
        run_benchmarks(&raw const benchmarks, display_reporter, file_reporter);
    }
    basic_ostream::flush(out);
    basic_ostream::flush(err);
    VectorBenchmarkInstance::size(&raw const benchmarks)
}

/// stores the time unit benchmarks use by default
pub static DEFAULT_TIME_UNIT: rt::Global<TimeUnit> = rt::Global::new(TimeUnit::Nanosecond);

pub unsafe fn get_default_time_unit() -> TimeUnit { *DEFAULT_TIME_UNIT.p() }

pub unsafe fn set_default_time_unit(unit: TimeUnit) { *DEFAULT_TIME_UNIT.p() = unit; }

pub unsafe fn get_benchmark_filter(ret: *mut basic_string<i8>) {
    <basic_string<i8>>::construct_copy(ret, FLAGS_BENCHMARK_FILTER.p());
}

pub unsafe fn set_benchmark_filter(value: *mut basic_string<i8>) {
    <basic_string<i8>>::assign_move(FLAGS_BENCHMARK_FILTER.p(), value);
}

pub unsafe fn get_benchmark_verbosity() -> i32 { *FLAGS_V.p() }

pub unsafe fn register_memory_manager(manager: *mut MemoryManager) { *MEMORY_MANAGER.p() = manager; }

pub unsafe fn register_profiler_manager(manager: *mut ProfilerManager) {
    // Don't allow overwriting an existing manager.
    if !manager.is_null() {
        get_null_log_instance();
    }
    *PROFILER_MANAGER.p() = manager;
}

pub unsafe fn add_custom_context(key: *mut basic_string<i8>, value: *mut basic_string<i8>) {
    if (*GLOBAL_CONTEXT.p()).is_null() {
        let p = rt::operator_new(size_of::<MapStringBasicStringString>()) as *mut MapStringBasicStringString;
        MapStringBasicStringString::construct(p);
        *GLOBAL_CONTEXT.p() = p;
    }
    if !MapStringBasicStringString::emplace::<
        *mut basic_string<i8>,
        *mut basic_string<i8>,
        __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
        basic_string<i8>,
        basic_string<i8>,
        (),
        (),
        UniquePtrStringValueTypeTreeNodeStringBasicString,
    >(*GLOBAL_CONTEXT.p(), key, value)
    .second
    {
        print_str(
            print_string(
                print_str(
                    print_str(
                        print_string(print_str(cerr.p(), c"Failed to add custom context \"".as_ptr()), key),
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

pub static HELPER_PRINTF: rt::Global<Option<unsafe fn()>> = rt::Global::zeroed();

pub unsafe fn print_usage_and_exit() {
    rt::known(*HELPER_PRINTF.p())();
    flush(cout.p());
    flush(cerr.p());
    exit(0)
}

pub unsafe fn set_default_time_unit_from_flag(time_unit_flag: *const basic_string<i8>) {
    if eq_str(time_unit_flag, c"s".as_ptr()) {
        set_default_time_unit(TimeUnit::Second);
        return;
    }
    if eq_str(time_unit_flag, c"ms".as_ptr()) {
        set_default_time_unit(TimeUnit::Millisecond);
        return;
    }
    if eq_str(time_unit_flag, c"us".as_ptr()) {
        set_default_time_unit(TimeUnit::Microsecond);
        return;
    }
    if eq_str(time_unit_flag, c"ns".as_ptr()) {
        set_default_time_unit(TimeUnit::Nanosecond);
        return;
    }
    if !<basic_string<i8>>::empty(time_unit_flag) {
        print_usage_and_exit();
    }
}

pub unsafe fn parse_command_line_flags(argc: *mut i32, argv: *mut *mut i8) {
    *EXECUTABLE_NAME.p() = if !argc.is_null() && *argc > 0 { *argv.add(0) } else { c"unknown".as_ptr() };
    let mut i: i32 = 1;
    while !argc.is_null() && i < *argc {
        if parse_bool_flag(*argv.offset(i as isize), c"benchmark_list_tests".as_ptr(), FLAGS_BENCHMARK_LIST_TESTS.p())
            || parse_string_flag(*argv.offset(i as isize), c"benchmark_filter".as_ptr(), FLAGS_BENCHMARK_FILTER.p())
            || parse_string_flag(*argv.offset(i as isize), c"benchmark_min_time".as_ptr(), FLAGS_BENCHMARK_MIN_TIME.p())
            || parse_double_flag(
                *argv.offset(i as isize),
                c"benchmark_min_warmup_time".as_ptr(),
                FLAGS_BENCHMARK_MIN_WARMUP_TIME.p(),
            )
            || parse_int32_flag(
                *argv.offset(i as isize),
                c"benchmark_repetitions".as_ptr(),
                FLAGS_BENCHMARK_REPETITIONS.p(),
            )
            || parse_bool_flag(*argv.offset(i as isize), c"benchmark_dry_run".as_ptr(), FLAGS_BENCHMARK_DRY_RUN.p())
            || parse_bool_flag(
                *argv.offset(i as isize),
                c"benchmark_enable_random_interleaving".as_ptr(),
                FLAGS_BENCHMARK_ENABLE_RANDOM_INTERLEAVING.p(),
            )
            || parse_bool_flag(
                *argv.offset(i as isize),
                c"benchmark_report_aggregates_only".as_ptr(),
                FLAGS_BENCHMARK_REPORT_AGGREGATES_ONLY.p(),
            )
            || parse_bool_flag(
                *argv.offset(i as isize),
                c"benchmark_display_aggregates_only".as_ptr(),
                FLAGS_BENCHMARK_DISPLAY_AGGREGATES_ONLY.p(),
            )
            || parse_string_flag(*argv.offset(i as isize), c"benchmark_format".as_ptr(), FLAGS_BENCHMARK_FORMAT.p())
            || parse_string_flag(*argv.offset(i as isize), c"benchmark_out".as_ptr(), FLAGS_BENCHMARK_OUT.p())
            || parse_string_flag(
                *argv.offset(i as isize),
                c"benchmark_out_format".as_ptr(),
                FLAGS_BENCHMARK_OUT_FORMAT.p(),
            )
            || parse_string_flag(*argv.offset(i as isize), c"benchmark_color".as_ptr(), FLAGS_BENCHMARK_COLOR.p())
            || parse_bool_flag(
                *argv.offset(i as isize),
                c"benchmark_counters_tabular".as_ptr(),
                FLAGS_BENCHMARK_COUNTERS_TABULAR.p(),
            )
            || parse_string_flag(
                *argv.offset(i as isize),
                c"benchmark_perf_counters".as_ptr(),
                FLAGS_BENCHMARK_PERF_COUNTERS.p(),
            )
            || parse_key_value_flag(
                *argv.offset(i as isize),
                c"benchmark_context".as_ptr(),
                FLAGS_BENCHMARK_CONTEXT.p(),
            )
            || parse_string_flag(
                *argv.offset(i as isize),
                c"benchmark_time_unit".as_ptr(),
                FLAGS_BENCHMARK_TIME_UNIT.p(),
            )
            || parse_int32_flag(*argv.offset(i as isize), c"v".as_ptr(), FLAGS_V.p())
        {
            let mut j = i;
            while j != (*argc).wrapping_sub(1) {
                *argv.offset(j as isize) = *argv.offset(j.wrapping_add(1) as isize);
                j = j.wrapping_add(1);
            }
            *argc = (*argc).wrapping_sub(1);
            i = i.wrapping_sub(1);
        } else if is_flag(*argv.offset(i as isize), c"help".as_ptr()) {
            print_usage_and_exit();
        }
        i = i.wrapping_add(1);
    }
    {
        let mut t = rt::room!([*mut basic_string<i8>; 2]);
        *(&raw mut t as *mut *mut basic_string<i8>) = FLAGS_BENCHMARK_FORMAT.p();
        *(&raw mut t as *mut *mut basic_string<i8>).add(1) = FLAGS_BENCHMARK_OUT_FORMAT.p();
        let range = initializer_list::<*mut basic_string<i8>> {
            __begin: &raw mut t as *const *mut basic_string<i8>,
            __size: 2,
        };
        for at_1 in rt::each(range.begin(), range.end()) {
            let flag = *at_1 as *const basic_string<i8>;
            if !eq_str(flag, c"console".as_ptr()) && !eq_str(flag, c"json".as_ptr()) && !eq_str(flag, c"csv".as_ptr()) {
                print_usage_and_exit();
            }
        }
    }
    set_default_time_unit_from_flag(FLAGS_BENCHMARK_TIME_UNIT.p());
    if <basic_string<i8>>::empty(FLAGS_BENCHMARK_COLOR.p()) {
        print_usage_and_exit();
    }
    if *FLAGS_BENCHMARK_DRY_RUN.p() {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"dry_run".as_ptr(), rt::zeroed!(allocator<i8>));
            add_custom_context(t.live(), {
                <basic_string<i8>>::construct_with_s(t_2.p(), c"true".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            });
        }
    }
    let mut begin = MapStringBasicStringString::begin_4(FLAGS_BENCHMARK_CONTEXT.p());
    let end = MapStringBasicStringString::end_4(FLAGS_BENCHMARK_CONTEXT.p());
    while ne::<
        basic_string<i8>,
        basic_string<i8>,
        __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
    >(begin, end)
    {
        let kv = __map_iterator::<TreeIteratorStringBasicStringConst>::deref(&raw const begin)
            as *const PairStringBasicStringConstStringBasicStringConst;
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_copy(t.p(), &raw const (*kv).first);
            add_custom_context(t.live(), {
                <basic_string<i8>>::construct_copy(t_2.p(), &raw const (*kv).second);
                t_2.live()
            });
        }
        __map_iterator::<TreeIteratorStringBasicStringConst>::inc(&raw mut begin);
    }
}

pub unsafe fn initialize_streams() -> i32 {
    if INITIALIZE_STREAMS_INIT_GUARD.begin() {
        construct_16(INITIALIZE_STREAMS_INIT.p());
        rt::at_exit!(INITIALIZE_STREAMS_INIT.p());
        INITIALIZE_STREAMS_INIT_GUARD.end();
    }
    0
}

pub static INITIALIZE_STREAMS_INIT: rt::Global<IosBaseInit> = rt::Global::zeroed();

pub static INITIALIZE_STREAMS_INIT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn get_as_unsigned_enum(v: Enum) -> u32 { v }

pub unsafe fn get_as_unsigned_i32(v: i32) -> u32 { v as u32 }

pub static TEST_CHILD_ARG: rt::Const<[i8; 29]> = rt::Const::new(rt::chars(b"--benchmark_aslr_test_child="));

pub unsafe fn validate_no_aslr_personality_sticks(argv0: *mut i8) -> bool {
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
        rt::local!(test_arg, [i8; 64]);
        rt::snprintf(
            test_arg as *mut i8,
            size_of::<[i8; 64]>(),
            c"%s%d".as_ptr(),
            rt::va!(TEST_CHILD_ARG.p() as *const i8, pipefd[1]),
        );
        get_null_log_instance();
        // Simple argv with just the executable and test argument
        let mut child_argv: [*mut i8; 3] = [argv0, test_arg as *mut i8, std::ptr::null_mut::<i8>()];
        execv(argv0, &raw mut child_argv as *const *mut i8);
        // If exec fails, exit
        _exit_2(1);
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

pub unsafe fn maybe_reenter_without_aslr(argc: i32, argv: *mut *mut i8) {
    // On e.g. Hexagon simulator, argv may be NULL.
    if argv.is_null() {
        return;
    }
    // Check if we are a test child process that should report personality and
    // exit
    if argc == 2 && strncmp(*argv.add(1), TEST_CHILD_ARG.p() as *const i8, TEST_CHILD_ARG_LEN) == 0 {
        let write_fd = atoi((*argv.add(1)).add(TEST_CHILD_ARG_LEN));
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
    let proposed_personality = get_as_unsigned_i32(curr_personality) | ADDR_NO_RANDOMIZE;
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
    if validate_no_aslr_personality_sticks(*argv.add(0)) {
        execv(*argv.add(0), argv);
    }
    // Personality doesn't survive exec() boundary, or execv() failed.
    // We need to try to un-change the personality to "re-enable" ASLR,
    // at least so that there is a warning in the output,
    // and continue as-is.
    let restored_personality = get_as_unsigned_i32(new_personality) & !get_as_unsigned_enum(ADDR_NO_RANDOMIZE);
    personality(restored_personality as usize);
}

pub const TEST_CHILD_ARG_LEN: usize = size_of::<[i8; 29]>() - 1;

pub unsafe fn get_benchmark_version(ret: *mut basic_string<i8>) {
    <basic_string<i8>>::construct_with_s(ret, c"1.9.0".as_ptr(), rt::zeroed!(allocator<i8>));
}

pub unsafe fn print_default_help() {
    rt::fprintf(*stdout.p(), c"benchmark [--benchmark_list_tests={true|false}]\n          [--benchmark_filter=<regex>]\n          [--benchmark_min_time=`<integer>x` OR `<float>s` ]\n          [--benchmark_min_warmup_time=<min_warmup_time>]\n          [--benchmark_repetitions=<num_repetitions>]\n          [--benchmark_dry_run={true|false}]\n          [--benchmark_enable_random_interleaving={true|false}]\n          [--benchmark_report_aggregates_only={true|false}]\n          [--benchmark_display_aggregates_only={true|false}]\n          [--benchmark_format=<console|json|csv>]\n          [--benchmark_out=<filename>]\n          [--benchmark_out_format=<json|console|csv>]\n          [--benchmark_color={auto|true|false}]\n          [--benchmark_counters_tabular={true|false}]\n          [--benchmark_perf_counters=<counter>,...]\n          [--benchmark_context=<key>=<value>,...]\n          [--benchmark_time_unit={ns|us|ms|s}]\n          [--v=<verbosity>]\n".as_ptr(), rt::va!());
}

pub unsafe fn initialize(argc: *mut i32, argv: *mut *mut i8, helper_printf: Option<unsafe fn()>) {
    *HELPER_PRINTF.p() = helper_printf;
    parse_command_line_flags(argc, argv);
    *log_level() = *FLAGS_V.p();
}

pub unsafe fn shutdown() {
    let p = *GLOBAL_CONTEXT.p();
    if !p.is_null() {
        MapStringBasicStringString::destroy_3(p);
        rt::operator_delete(p as *mut rt::c_void);
    }
}

pub unsafe fn report_unrecognized_arguments(argc: i32, argv: *mut *mut i8) -> bool {
    for i in 1..argc {
        rt::fprintf(
            *stderr.p(),
            c"%s: error: unrecognized command-line flag: %s\n".as_ptr(),
            rt::va!(*argv.add(0), *argv.offset(i as isize)),
        );
    }
    argc > 1
}
