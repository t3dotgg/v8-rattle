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
use crate::lib::fstream::ofstream;
use crate::lib::initializer_list::initializer_list;
use crate::lib::ios::{IosBaseInit, ios_base};
use crate::lib::iterator::{__wrap_iter, back_inserter};
use crate::lib::map::{MapPerFamilyRunReports, MapStringBasicStringString, ne};
use crate::lib::math::abs_f64;
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::ostream::{flush, print_str, print_string};
use crate::lib::random::{Mt19937, random_device};
use crate::lib::stdlib::atoi;
use crate::lib::string::{eq_str, string};
use crate::lib::string_view::string_view;
use crate::lib::vector::{VectorStringPairF64, vector};
use crate::lib::x86_64_linux_gnu::bits::unistd::read;
use crate::lib::x86_64_linux_gnu::sys::personality::{ADDR_NO_RANDOMIZE, Enum};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::benchmark_api::DEFAULT_MIN_TIME_STR;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::counter::{Counter, CounterFlags};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::managers::{MemoryManager, ProfilerManager};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::{
    BenchmarkReporter, BenchmarkReporterContext, BenchmarkReporterRun, CSVReporter, ConsoleReporter, JSONReporter,
    OutputOptions, PerFamilyRunReports,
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
    get_error_log_instance, get_null_log_instance, log_level, shl, shl_i8,
};
use crate::third_party::google_benchmark_chrome::src::src::mutex::MutexLock;
use crate::third_party::google_benchmark_chrome::src::src::perf_counters::PerfCountersMeasurement;
use crate::third_party::google_benchmark_chrome::src::src::reporter::EXECUTABLE_NAME;
use crate::third_party::google_benchmark_chrome::src::src::string_util::str_split;
use crate::third_party::google_benchmark_chrome::src::src::thread_manager::ThreadManager;
use crate::third_party::google_benchmark_chrome::src::src::thread_timer::ThreadTimer;
use rt::{Place as _, Ptr, Text as _};

/// Print a list of benchmarks. This option overrides all other options.
pub static FLAGS_BENCHMARK_LIST_TESTS: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_flags_benchmark_list_tests() {
    *FLAGS_BENCHMARK_LIST_TESTS.p().m() = bool_from_env(c"benchmark_list_tests".p(), false);
}

/// A regular expression that specifies the set of benchmarks to execute.  If
/// this flag is empty, or if this flag is the string \"all\", all benchmarks
/// linked into the binary are run.
pub static FLAGS_BENCHMARK_FILTER: rt::Global<string> = rt::Global::zeroed();

pub unsafe fn start_flags_benchmark_filter() {
    *FLAGS_BENCHMARK_FILTER.p().m() = string::with_value(
        string_from_env(c"benchmark_filter".p(), Ptr::new(rt::EMPTY.as_ptr())),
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
pub static FLAGS_BENCHMARK_MIN_TIME: rt::Global<string> = rt::Global::zeroed();

pub unsafe fn start_flags_benchmark_min_time() {
    *FLAGS_BENCHMARK_MIN_TIME.p().m() = string::with_value(
        string_from_env(c"benchmark_min_time".p(), DEFAULT_MIN_TIME_STR.p().cast()),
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
    *FLAGS_BENCHMARK_MIN_WARMUP_TIME.p().m() = double_from_env(c"benchmark_min_warmup_time".p(), 0.0);
}

/// The number of runs of each benchmark. If greater than 1, the mean and
/// standard deviation of the runs will be reported.
pub static FLAGS_BENCHMARK_REPETITIONS: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_flags_benchmark_repetitions() {
    *FLAGS_BENCHMARK_REPETITIONS.p().m() = int32_from_env(c"benchmark_repetitions".p(), 1);
}

/// If enabled, forces each benchmark to execute exactly one iteration and one
/// repetition, bypassing any configured
/// min_time()/MinWarmUpTime()/Iterations()/Repetitions()
pub static FLAGS_BENCHMARK_DRY_RUN: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_flags_benchmark_dry_run() {
    *FLAGS_BENCHMARK_DRY_RUN.p().m() = bool_from_env(c"benchmark_dry_run".p(), false);
}

/// If set, enable random interleaving of repetitions of all benchmarks.
/// See http://github.com/google/benchmark/issues/1051 for details.
pub static FLAGS_BENCHMARK_ENABLE_RANDOM_INTERLEAVING: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_flags_benchmark_enable_random_interleaving() {
    *FLAGS_BENCHMARK_ENABLE_RANDOM_INTERLEAVING.p().m() =
        bool_from_env(c"benchmark_enable_random_interleaving".p(), false);
}

/// Report the result of each benchmark repetitions. When 'true' is specified
/// only the mean, standard deviation, and other statistics are reported for
/// repeated benchmarks. Affects all reporters.
pub static FLAGS_BENCHMARK_REPORT_AGGREGATES_ONLY: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_flags_benchmark_report_aggregates_only() {
    *FLAGS_BENCHMARK_REPORT_AGGREGATES_ONLY.p().m() = bool_from_env(c"benchmark_report_aggregates_only".p(), false);
}

/// Display the result of each benchmark repetitions. When 'true' is specified
/// only the mean, standard deviation, and other statistics are displayed for
/// repeated benchmarks. Unlike benchmark_report_aggregates_only, only affects
/// the display reporter, but  *NOT* file reporter, which will still contain
/// all the output.
pub static FLAGS_BENCHMARK_DISPLAY_AGGREGATES_ONLY: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_flags_benchmark_display_aggregates_only() {
    *FLAGS_BENCHMARK_DISPLAY_AGGREGATES_ONLY.p().m() = bool_from_env(c"benchmark_display_aggregates_only".p(), false);
}

/// The format to use for console output.
/// Valid values are 'console', 'json', or 'csv'.
pub static FLAGS_BENCHMARK_FORMAT: rt::Global<string> = rt::Global::zeroed();

pub unsafe fn start_flags_benchmark_format() {
    *FLAGS_BENCHMARK_FORMAT.p().m() =
        string::with_value(string_from_env(c"benchmark_format".p(), c"console".p()), rt::zeroed!(allocator<i8>));
    rt::at_exit!(FLAGS_BENCHMARK_FORMAT.p());
}

/// The format to use for file output.
/// Valid values are 'console', 'json', or 'csv'.
pub static FLAGS_BENCHMARK_OUT_FORMAT: rt::Global<string> = rt::Global::zeroed();

pub unsafe fn start_flags_benchmark_out_format() {
    *FLAGS_BENCHMARK_OUT_FORMAT.p().m() =
        string::with_value(string_from_env(c"benchmark_out_format".p(), c"json".p()), rt::zeroed!(allocator<i8>));
    rt::at_exit!(FLAGS_BENCHMARK_OUT_FORMAT.p());
}

/// The file to write additional output to.
pub static FLAGS_BENCHMARK_OUT: rt::Global<string> = rt::Global::zeroed();

pub unsafe fn start_flags_benchmark_out() {
    *FLAGS_BENCHMARK_OUT.p().m() = string::with_value(
        string_from_env(c"benchmark_out".p(), Ptr::new(rt::EMPTY.as_ptr())),
        rt::zeroed!(allocator<i8>),
    );
    rt::at_exit!(FLAGS_BENCHMARK_OUT.p());
}

/// Whether to use colors in the output.  Valid values:
/// 'true'/'yes'/1, 'false'/'no'/0, and 'auto'. 'auto' means to use colors if
/// the output is being sent to a terminal and the TERM environment variable is
/// set to a terminal type that supports colors.
pub static FLAGS_BENCHMARK_COLOR: rt::Global<string> = rt::Global::zeroed();

pub unsafe fn start_flags_benchmark_color() {
    *FLAGS_BENCHMARK_COLOR.p().m() =
        string::with_value(string_from_env(c"benchmark_color".p(), c"auto".p()), rt::zeroed!(allocator<i8>));
    rt::at_exit!(FLAGS_BENCHMARK_COLOR.p());
}

/// Whether to use tabular format when printing user counters to the console.
/// Valid values: 'true'/'yes'/1, 'false'/'no'/0.  Defaults to false.
pub static FLAGS_BENCHMARK_COUNTERS_TABULAR: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_flags_benchmark_counters_tabular() {
    *FLAGS_BENCHMARK_COUNTERS_TABULAR.p().m() = bool_from_env(c"benchmark_counters_tabular".p(), false);
}

/// List of additional perf counters to collect, in libpfm format. For more
/// information about libpfm: https://man7.org/linux/man-pages/man3/libpfm.3.html
pub static FLAGS_BENCHMARK_PERF_COUNTERS: rt::Global<string> = rt::Global::zeroed();

pub unsafe fn start_flags_benchmark_perf_counters() {
    *FLAGS_BENCHMARK_PERF_COUNTERS.p().m() = string::with_value(
        string_from_env(c"benchmark_perf_counters".p(), Ptr::new(rt::EMPTY.as_ptr())),
        rt::zeroed!(allocator<i8>),
    );
    rt::at_exit!(FLAGS_BENCHMARK_PERF_COUNTERS.p());
}

/// Extra context to include in the output formatted as comma-separated key-value
/// pairs. Kept internal as it's only used for parsing from env/command line.
pub static FLAGS_BENCHMARK_CONTEXT: rt::Global<MapStringBasicStringString> = rt::Global::zeroed();

pub unsafe fn start_flags_benchmark_context() {
    {
        rt::object!(MapStringBasicStringString, t = MapStringBasicStringString::construct());
        kv_pairs_from_env(FLAGS_BENCHMARK_CONTEXT.p(), c"benchmark_context".p(), t);
    }
    rt::at_exit!(FLAGS_BENCHMARK_CONTEXT.p());
}

/// Set the default time unit to use for reports
/// Valid values are 'ns', 'us', 'ms' or 's'
pub static FLAGS_BENCHMARK_TIME_UNIT: rt::Global<string> = rt::Global::zeroed();

pub unsafe fn start_flags_benchmark_time_unit() {
    *FLAGS_BENCHMARK_TIME_UNIT.p().m() = string::with_value(
        string_from_env(c"benchmark_time_unit".p(), Ptr::new(rt::EMPTY.as_ptr())),
        rt::zeroed!(allocator<i8>),
    );
    rt::at_exit!(FLAGS_BENCHMARK_TIME_UNIT.p());
}

/// The level of verbose logging to output
pub static FLAGS_V: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_flags_v() { *FLAGS_V.p().m() = int32_from_env(c"v".p(), 0); }

/// NOLINTNEXTLINE(cppcoreguidelines-avoid-non-const-global-variables)
pub static GLOBAL_CONTEXT: rt::Global<Ptr<MapStringBasicStringString>> = rt::Global::new(Ptr::null());

pub unsafe fn get_global_context() -> Ptr<Ptr<MapStringBasicStringString>> { GLOBAL_CONTEXT.p() }

/// NOLINTNEXTLINE(cppcoreguidelines-avoid-non-const-global-variables)
pub static GLOBAL_FORCE_ESCAPE_POINTER: rt::Global<Ptr<rt::c_void>> = rt::Global::zeroed();

/// FIXME: Verify if LTO still messes this up?
pub unsafe fn use_char_pointer(v: Ptr<i8>) {
    // We want to escape the pointer `v` so that the compiler can not eliminate
    // computations that produced it. To do that, we escape the pointer by storing
    // it into a volatile variable, since generally, volatile store, is not
    // something the compiler is allowed to elide.
    rt::store_volatile(GLOBAL_FORCE_ESCAPE_POINTER.p(), v.cast::<rt::c_void>());
}

impl State {
    pub unsafe fn construct(
        &self,
        name: Ptr<string>,
        max_iters: isize,
        ranges: Ptr<vector<isize, allocator<isize>>>,
        thread_i: i32,
        n_threads: i32,
        timer: Ptr<ThreadTimer>,
        manager: Ptr<ThreadManager>,
        perf_counters_measurement: Ptr<PerfCountersMeasurement>,
        profiler_manager: Ptr<ProfilerManager>,
    ) {
        self.m().total_iterations = 0;
        self.m().batch_leftover = 0;
        self.m().max_iterations = max_iters;
        self.m().started = false;
        self.m().finished = false;
        self.m().skipped = Skipped::NotSkipped;
        self.m().range = vector::new_copy(ranges);
        self.m().complexity_n = 0;
        self.counters.construct();
        self.m().name = string::new_move(name);
        self.m().thread_index = thread_i;
        self.m().threads = n_threads;
        self.m().timer = timer;
        self.m().manager = manager;
        self.m().perf_counters_measurement = perf_counters_measurement;
        self.m().profiler_manager = profiler_manager;
        shl_i8::<35>(get_null_log_instance(), Ptr::new(rt::literal(b"At least one iteration must be run\0")));
        shl_i8::<39>(get_null_log_instance(), Ptr::new(rt::literal(b"thread_index must be less than threads\0")));
        // Add counters with correct flag now.  If added with `counters[name]` in
        // `pause_timing`, a new `Counter` will be inserted the first time, which
        // won't have the flag.  Inserting them now also reduces the allocations
        // during the benchmark.
        if !self.perf_counters_measurement.is_null() {
            let range = self.perf_counters_measurement.names();
            for counter_name in rt::each(range.begin().__i, range.end().__i) {
                *self.counters.index_copy(counter_name).m() =
                    Counter::new(0.0, CounterFlags::AvgIterations, Counter::IS1000);
            }
        }
        // Ensure commonly accessed data is on the first cache line. State is not a
        // standard-layout type, so the offset is measured on the live object.
        //
        // The check is enabled under NDEBUG as well: a State is constructed once per
        // benchmark instance and thread, never inside the iteration loop.
        // cache_line_size=
        rt::temp!(t, CheckHandler);
        shl_i8::<72>(
            if rt::ptr_diff(self.skipped.p().cast::<i8>(), self.p().cast::<i8>()) <= 64 - size_of::<Skipped>() as isize
            {
                get_null_log_instance()
            } else {
                t.p().construct(string_view::of(c"reinterpret_cast<const char*>(&skipped_) - reinterpret_cast<const char*>(this) <= 64 - static_cast<std::ptrdiff_t>(sizeof(skipped_))"), string_view::of(c"../../third_party/google_benchmark_chrome/src/src/benchmark.cc"), string_view::from_value(c"State".p()), 234);
                t.live().get_log()
            },
            Ptr::new(rt::literal(b"the commonly accessed members of State must fit in the first cache line\0")),
        );
    }

    /// The checked entry points above forward here; keeping the bodies out of
    /// line keeps the assertions with the caller, whose NDEBUG decides whether
    /// they are compiled in.
    pub unsafe fn pause_timing_impl(&self) {
        // Add in time accumulated so far
        self.timer.stop_timer();
        if !self.perf_counters_measurement.is_null() {
            rt::scoped!(VectorStringPairF64, measurements = VectorStringPairF64::new());
            if !self.perf_counters_measurement.stop(measurements.p()) {
                shl_i8::<37>(get_null_log_instance(), Ptr::new(rt::literal(b"Perf counters read the value failed.\0")));
            }
            for name_and_measurement in rt::each(measurements.begin_mut().__i, measurements.end_mut().__i) {
                let name = name_and_measurement.first.p();
                let measurement = name_and_measurement.second;
                // Counter was inserted with `AvgIterations` flag by the constructor.
                self.counters.index_copy(name).m().value += measurement;
            }
        }
    }

    pub unsafe fn resume_timing_impl(&self) {
        self.timer.start_timer();
        if !self.perf_counters_measurement.is_null() {
            self.perf_counters_measurement.start();
        }
    }

    pub unsafe fn skip_with_message(&self, msg: Ptr<string>) {
        self.m().skipped = Skipped::SkippedWithMessage;
        {
            let _l = rt::scoped(MutexLock::new(self.manager.get_benchmark_mutex()));
            if matches!(self.manager.results.skipped, Skipped::NotSkipped) {
                self.manager.results.skip_message.assign_str_str_2(msg);
                self.manager.m().results.skipped = self.skipped;
            }
        }
        self.m().total_iterations = 0;
        if self.timer.running() {
            self.timer.stop_timer();
        }
    }

    pub unsafe fn skip_with_error(&self, msg: Ptr<string>) {
        self.m().skipped = Skipped::SkippedWithError;
        {
            let _l = rt::scoped(MutexLock::new(self.manager.get_benchmark_mutex()));
            if matches!(self.manager.results.skipped, Skipped::NotSkipped) {
                self.manager.results.skip_message.assign_str_str_2(msg);
                self.manager.m().results.skipped = self.skipped;
            }
        }
        self.m().total_iterations = 0;
        if self.timer.running() {
            self.timer.stop_timer();
        }
    }

    pub unsafe fn set_iteration_time(&self, seconds: f64) { self.timer.set_iteration_time(seconds); }

    pub unsafe fn set_label(&self, label: Ptr<string>) {
        let _l = rt::scoped(MutexLock::new(self.manager.get_benchmark_mutex()));
        self.manager.results.report_label.assign_str_str_2(label);
    }

    pub unsafe fn start_keep_running(&self) {
        get_null_log_instance();
        self.m().started = true;
        self.m().total_iterations = if self.skipped() { 0 } else { self.max_iterations };
        if !self.profiler_manager.is_null() {
            self.profiler_manager.dyn_after_setup_start_with_state(self.p());
        }
        self.manager.start_stop_barrier();
        if !self.skipped() {
            self.resume_timing();
        }
    }

    pub unsafe fn finish_keep_running(&self) {
        get_null_log_instance();
        if !self.skipped() {
            self.pause_timing();
        }
        // Total iterations has now wrapped around past 0. Fix this.
        self.m().total_iterations = 0;
        self.m().finished = true;
        self.manager.start_stop_barrier();
        if !self.profiler_manager.is_null() {
            self.profiler_manager.dyn_before_teardown_stop_with_state(self.p());
        }
    }
}

/// Flushes streams after invoking reporter methods that write to them. This
/// ensures users get timely updates even when streams are not line-buffered.
pub unsafe fn flush_streams(reporter: Ptr<BenchmarkReporter>) {
    if reporter.is_null() {
        return;
    }
    flush(reporter.get_output_stream());
    flush(reporter.get_error_stream());
}

/// Reports in both display and file reporters.
pub unsafe fn report(
    display_reporter: Ptr<BenchmarkReporter>,
    file_reporter: Ptr<BenchmarkReporter>,
    run_results: Ptr<RunResults>,
) {
    let report_one = |reporter: Ptr<BenchmarkReporter>, mut aggregates_only: bool, results: Ptr<RunResults>| {
        // If there are no aggregates, do output non-aggregates.
        aggregates_only &= !results.aggregates_only.empty();
        if !aggregates_only {
            reporter.report_runs(results.non_aggregates.p());
        }
        if !results.aggregates_only.empty() {
            reporter.report_runs(results.aggregates_only.p());
        }
    };
    report_one(display_reporter, run_results.display_report_aggregates_only, run_results);
    if !file_reporter.is_null() {
        report_one(file_reporter, run_results.file_report_aggregates_only, run_results);
    }
    flush_streams(display_reporter);
    flush_streams(file_reporter);
}

pub unsafe fn run_benchmarks(
    benchmarks: Ptr<vector<BenchmarkInstance, allocator<BenchmarkInstance>>>,
    display_reporter: Ptr<BenchmarkReporter>,
    file_reporter: Ptr<BenchmarkReporter>,
) {
    // Note the file_reporter can be null.
    get_null_log_instance();
    // Determine the width of the name field using a minimum width of 10.
    let mut might_have_aggregates = *FLAGS_BENCHMARK_REPETITIONS.p() > 1;
    let mut name_field_width: usize = 10;
    let mut stat_field_width: usize = 0;
    for benchmark in rt::each(benchmarks.begin().__i, benchmarks.end().__i) {
        {
            rt::object!(string, t = benchmark.name().str());
            name_field_width = name_field_width.max(t.size());
        }
        might_have_aggregates |= benchmark.repetitions() > 1;
        let range = benchmark.statistics();
        for stat in rt::each(range.begin().__i, range.end().__i) {
            stat_field_width = stat_field_width.max(stat.name.size());
        }
    }
    if might_have_aggregates {
        name_field_width = name_field_width.wrapping_add(1usize.wrapping_add(stat_field_width));
    }
    // Print header here
    rt::local!(context = BenchmarkReporterContext::construct());
    context.m().name_field_width = name_field_width;
    // Keep track of running times of all instances of each benchmark family.
    // family_index
    rt::object!(per_family_reports = MapPerFamilyRunReports::construct());
    if display_reporter.report_context(context) && (file_reporter.is_null() || file_reporter.report_context(context)) {
        flush_streams(display_reporter);
        flush_streams(file_reporter);
        let mut num_repetitions_total: usize = 0;
        // This perfcounters object needs to be created before the runners vector
        // below so it outlasts their lifetime.
        rt::local!(perfcounters, PerfCountersMeasurement);
        {
            rt::object!(vector<string, allocator<string>>, t = str_split(FLAGS_BENCHMARK_PERF_COUNTERS.p(), b',' as i8));
            perfcounters.construct(t);
        }
        let _perfcounters = rt::guard(perfcounters);
        // Vector of benchmarks to run
        rt::scoped!(vector<BenchmarkRunner, allocator<BenchmarkRunner>>, runners = vector::<BenchmarkRunner, allocator<BenchmarkRunner>>::new());
        runners.reserve_2(benchmarks.size());
        // Count the number of benchmarks with threads to warn the user in case
        // performance counters are used.
        let mut benchmarks_with_threads: i32 = 0;
        // Loop through all benchmarks
        for benchmark in rt::each(benchmarks.begin().__i, benchmarks.end().__i) {
            let mut reports_for_family: Ptr<PerFamilyRunReports> = Ptr::null();
            if !matches!(benchmark.complexity(), BigO::ONone) {
                reports_for_family = per_family_reports.index_2(Ptr::to(&mut benchmark.family_index()));
            }
            benchmarks_with_threads = benchmarks_with_threads.wrapping_add((benchmark.threads() > 1) as i32);
            runners.emplace_back_per_family_run_reports(
                benchmark,
                Ptr::to(&mut { perfcounters }),
                reports_for_family.p(),
            );
            let num_repeats_of_this_instance = runners.back_mut().get_num_repeats();
            num_repetitions_total = num_repetitions_total.wrapping_add(num_repeats_of_this_instance as usize);
            if !reports_for_family.is_null() {
                reports_for_family.m().num_runs_total =
                    reports_for_family.num_runs_total.wrapping_add(num_repeats_of_this_instance);
            }
        }
        // The use of performance counters with threads would be unintuitive for
        // the average user so we need to warn them about this case
        if benchmarks_with_threads > 0 && perfcounters.num_counters() > 0 {
            shl_i8::<107>(shl(shl_i8::<30>(shl(shl_i8::<25>(get_error_log_instance(), Ptr::new(rt::literal(b"***WARNING*** There are \0"))), benchmarks_with_threads.p()), Ptr::new(rt::literal(b" benchmarks with threads and \0"))), Ptr::to(&mut perfcounters.num_counters())), Ptr::new(rt::literal(b" performance counters were requested. Beware counters will reflect the combined usage across all threads.\n\0")));
        }
        rt::scoped!(vector<usize, allocator<usize>>, repetition_indices = vector::<usize, allocator<usize>>::new());
        repetition_indices.reserve_usize(num_repetitions_total);
        let mut runner_index: usize = 0;
        let num_runners = runners.size();
        while runner_index != num_runners {
            let runner = runners.index_mut(runner_index);
            fill_n(back_inserter(repetition_indices.p()), runner.get_num_repeats(), runner_index.p());
            runner_index = runner_index.wrapping_add(1);
        }
        if *FLAGS_BENCHMARK_ENABLE_RANDOM_INTERLEAVING.p() {
            rt::object!(rd = random_device::construct());
            rt::local!(g = Mt19937::construct(call(rd.raw()) as usize));
            shuffle::<_, _, usize>(repetition_indices.begin_mut(), repetition_indices.end_mut(), g);
        }
        for repetition_index in rt::values(repetition_indices.begin_mut().__i, repetition_indices.end_mut().__i) {
            let runner = runners.index_mut(repetition_index);
            runner.do_one_repetition();
            if runner.has_repeats_remaining() {
                continue;
            }
            // FIXME: report each repetition separately, not all of them in bulk.

            display_reporter.report_runs_config(runner.get_min_time(), runner.has_explicit_iters(), runner.get_iters());
            if !file_reporter.is_null() {
                file_reporter.report_runs_config(
                    runner.get_min_time(),
                    runner.has_explicit_iters(),
                    runner.get_iters(),
                );
            }
            rt::scoped!(RunResults, run_results = RunResults::new_move(runner.get_results()));
            // Maybe calculate complexity report
            let mut reports_for_family = runner.get_reports_for_family();
            if !reports_for_family.is_null() {
                if reports_for_family.num_runs_done == reports_for_family.num_runs_total {
                    rt::object!(vector<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>, additional_run_stats = compute_big_o(reports_for_family.runs.p()));
                    run_results.aggregates_only.insert_copy_with_last_wrap_iter_ptr(
                        __wrap_iter::from_ptr(run_results.aggregates_only.end_mut()),
                        additional_run_stats.begin_mut(),
                        additional_run_stats.end_mut(),
                    );
                    per_family_reports
                        .erase_value_2(Ptr::to(&mut (reports_for_family.runs.front().family_index as i32)));
                }
            }
            report(display_reporter, file_reporter, run_results.p());
        }
    }
    display_reporter.dyn_finalize();
    if !file_reporter.is_null() {
        file_reporter.dyn_finalize();
    }
    flush_streams(display_reporter);
    flush_streams(file_reporter);
}

pub unsafe fn create_reporter(
    name: Ptr<string>,
    output_opts: OutputOptions,
) -> unique_ptr<BenchmarkReporter, default_delete<BenchmarkReporter>> {
    if eq_str(name, c"console".p()) {
        let p = rt::operator_new(size_of::<ConsoleReporter>()).cast::<ConsoleReporter>();
        p.construct(output_opts);
        return unique_ptr::with_ptr(p.cast());
    }
    if eq_str(name, c"json".p()) {
        let p = rt::operator_new(size_of::<JSONReporter>()).cast::<JSONReporter>();
        p.construct();
        return unique_ptr::with_ptr(p.cast());
    }
    if eq_str(name, c"csv".p()) {
        let p = rt::operator_new(size_of::<CSVReporter>()).cast::<CSVReporter>();
        p.construct();
        return unique_ptr::with_ptr(p.cast());
    }
    print_str(print_string(print_str(cerr.p(), c"Unexpected format: '".p()), name), c"'\n".p());
    flush(cerr.p());
    exit(1)
}

pub unsafe fn is_zero(n: f64) -> bool { abs_f64(n) < 2.220446049250313e-16 }

pub unsafe fn get_output_options(force_no_color: bool) -> OutputOptions {
    let mut output_opts = OutputOptions::OO_DEFAULTS as i32;
    let is_benchmark_color = move || -> bool {
        if force_no_color {
            return false;
        }
        if eq_str(FLAGS_BENCHMARK_COLOR.p(), c"auto".p()) {
            return is_color_terminal();
        }
        is_truthy_flag_value(FLAGS_BENCHMARK_COLOR.p())
    };
    if is_benchmark_color() {
        output_opts |= OutputOptions::OO_Color as i32;
    } else {
        output_opts &= !(OutputOptions::OO_Color as i32);
    }
    if *FLAGS_BENCHMARK_COUNTERS_TABULAR.p() {
        output_opts |= OutputOptions::OO_Tabular as i32;
    } else {
        output_opts &= !(OutputOptions::OO_Tabular as i32);
    }
    OutputOptions::from_raw(output_opts as u32)
}

pub unsafe fn create_default_display_reporter() -> unique_ptr<BenchmarkReporter, default_delete<BenchmarkReporter>> {
    create_reporter(FLAGS_BENCHMARK_FORMAT.p(), get_output_options(false))
}

pub unsafe fn run_specified_benchmarks() -> usize {
    run_specified_benchmarks_with_display_reporter_and_file_reporter_and_spec(
        Ptr::null(),
        Ptr::null(),
        Ptr::to(&mut rt::scoped(string::new_copy(FLAGS_BENCHMARK_FILTER.p())).0),
    )
}

pub unsafe fn run_specified_benchmarks_with_spec(spec_: Ptr<string>) -> usize {
    run_specified_benchmarks_with_display_reporter_and_file_reporter_and_spec(
        Ptr::null(),
        Ptr::null(),
        Ptr::to(&mut rt::scoped(string::new_move(spec_)).0),
    )
}

pub unsafe fn run_specified_benchmarks_with_display_reporter(display_reporter: Ptr<BenchmarkReporter>) -> usize {
    run_specified_benchmarks_with_display_reporter_and_file_reporter_and_spec(
        display_reporter,
        Ptr::null(),
        Ptr::to(&mut rt::scoped(string::new_copy(FLAGS_BENCHMARK_FILTER.p())).0),
    )
}

pub unsafe fn run_specified_benchmarks_with_display_reporter_and_spec(
    display_reporter: Ptr<BenchmarkReporter>,
    spec_: Ptr<string>,
) -> usize {
    run_specified_benchmarks_with_display_reporter_and_file_reporter_and_spec(
        display_reporter,
        Ptr::null(),
        Ptr::to(&mut rt::scoped(string::new_move(spec_)).0),
    )
}

pub unsafe fn run_specified_benchmarks_with_display_reporter_and_file_reporter(
    display_reporter: Ptr<BenchmarkReporter>,
    file_reporter: Ptr<BenchmarkReporter>,
) -> usize {
    run_specified_benchmarks_with_display_reporter_and_file_reporter_and_spec(
        display_reporter,
        file_reporter,
        Ptr::to(&mut rt::scoped(string::new_copy(FLAGS_BENCHMARK_FILTER.p())).0),
    )
}

pub unsafe fn run_specified_benchmarks_with_display_reporter_and_file_reporter_and_spec(
    mut display_reporter: Ptr<BenchmarkReporter>,
    mut file_reporter: Ptr<BenchmarkReporter>,
    spec_: Ptr<string>,
) -> usize {
    if spec_.empty() || eq_str(spec_, c"all".p()) {
        spec_.assign_str_2(c".".p()); // Regexp that matches all benchmarks
    }
    // Setup the reporters
    rt::object!(output_file = ofstream::construct());
    rt::scoped!(unique_ptr<BenchmarkReporter, default_delete<BenchmarkReporter>>, default_display_reporter = unique_ptr::<BenchmarkReporter, default_delete<BenchmarkReporter>>::new());
    rt::scoped!(unique_ptr<BenchmarkReporter, default_delete<BenchmarkReporter>>, default_file_reporter = unique_ptr::<BenchmarkReporter, default_delete<BenchmarkReporter>>::new());
    if display_reporter.is_null() {
        default_display_reporter
            .assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(create_default_display_reporter()).0));
        display_reporter = default_display_reporter.get();
    }
    let out = display_reporter.get_output_stream();
    let err = display_reporter.get_error_stream();
    let fname: Ptr<string> = FLAGS_BENCHMARK_OUT.p();
    if fname.empty() && !file_reporter.is_null() {
        print_str(err, c"A custom file reporter was provided but --benchmark_out=<file> was not specified.\n".p());
        out.flush();
        err.flush();
        exit(1);
    }
    if !fname.empty() {
        output_file.open_string(fname, ios_base::OUT);
        if !output_file.is_open() {
            print_str(print_string(print_str(err, c"invalid file name: '".p()), fname), c"'\n".p());
            out.flush();
            err.flush();
            exit(1);
        }
        if file_reporter.is_null() {
            default_file_reporter.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(create_reporter(
                    FLAGS_BENCHMARK_OUT_FORMAT.p(),
                    if *FLAGS_BENCHMARK_COUNTERS_TABULAR.p() {
                        OutputOptions::OO_Tabular
                    } else {
                        OutputOptions::OO_None
                    },
                ))
                .0,
            ));
            file_reporter = default_file_reporter.get();
        }
        file_reporter.set_output_stream(output_file.cast());
        file_reporter.set_error_stream(output_file.cast());
    }
    rt::scoped!(vector<BenchmarkInstance, allocator<BenchmarkInstance>>, benchmarks = vector::<BenchmarkInstance, allocator<BenchmarkInstance>>::new());
    if !find_benchmarks_internal(spec_, benchmarks.p(), err) {
        out.flush();
        err.flush();
        return 0;
    }
    if benchmarks.empty() {
        print_str(
            print_string(print_str(err, c"Failed to match any benchmarks against regex: ".p()), spec_),
            c"\n".p(),
        );
        out.flush();
        err.flush();
        return 0;
    }
    if *FLAGS_BENCHMARK_LIST_TESTS.p() {
        display_reporter.dyn_list(benchmarks.p());
    } else {
        run_benchmarks(benchmarks.p(), display_reporter, file_reporter);
    }
    out.flush();
    err.flush();
    benchmarks.size()
}

/// stores the time unit benchmarks use by default
pub static DEFAULT_TIME_UNIT: rt::Global<TimeUnit> = rt::Global::new(TimeUnit::Nanosecond);

pub unsafe fn get_default_time_unit() -> TimeUnit { *DEFAULT_TIME_UNIT.p() }

pub unsafe fn set_default_time_unit(unit: TimeUnit) { *DEFAULT_TIME_UNIT.p().m() = unit; }

pub unsafe fn get_benchmark_filter(ret: Ptr<string>) { *ret.m() = string::new_copy(FLAGS_BENCHMARK_FILTER.p()); }

pub unsafe fn set_benchmark_filter(value: Ptr<string>) { FLAGS_BENCHMARK_FILTER.p().assign_move(value); }

pub unsafe fn get_benchmark_verbosity() -> i32 { *FLAGS_V.p() }

pub unsafe fn register_memory_manager(manager: Ptr<MemoryManager>) { *MEMORY_MANAGER.p().m() = manager; }

pub unsafe fn register_profiler_manager(manager: Ptr<ProfilerManager>) {
    // Don't allow overwriting an existing manager.
    if !manager.is_null() {
        get_null_log_instance();
    }
    *PROFILER_MANAGER.p().m() = manager;
}

pub unsafe fn add_custom_context(key: Ptr<string>, value: Ptr<string>) {
    if (*GLOBAL_CONTEXT.p()).is_null() {
        let p = rt::operator_new(size_of::<MapStringBasicStringString>()).cast::<MapStringBasicStringString>();
        p.construct();
        *GLOBAL_CONTEXT.p().m() = p;
    }
    if !(*GLOBAL_CONTEXT.p()).emplace_string::<string>(key, value).second {
        print_str(
            print_string(
                print_str(
                    print_str(
                        print_string(print_str(cerr.p(), c"Failed to add custom context \"".p()), key),
                        c"\" as it already ".p(),
                    ),
                    c"exists with value \"".p(),
                ),
                value,
            ),
            c"\"\n".p(),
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

pub unsafe fn set_default_time_unit_from_flag(time_unit_flag: Ptr<string>) {
    if eq_str(time_unit_flag, c"s".p()) {
        set_default_time_unit(TimeUnit::Second);
        return;
    }
    if eq_str(time_unit_flag, c"ms".p()) {
        set_default_time_unit(TimeUnit::Millisecond);
        return;
    }
    if eq_str(time_unit_flag, c"us".p()) {
        set_default_time_unit(TimeUnit::Microsecond);
        return;
    }
    if eq_str(time_unit_flag, c"ns".p()) {
        set_default_time_unit(TimeUnit::Nanosecond);
        return;
    }
    if !time_unit_flag.empty() {
        print_usage_and_exit();
    }
}

pub unsafe fn parse_command_line_flags(argc: Ptr<i32>, argv: Ptr<Ptr<i8>>) {
    *EXECUTABLE_NAME.p().m() = if !argc.is_null() && *argc > 0 { *argv.add(0) } else { c"unknown".p() };
    let mut i: i32 = 1;
    while !argc.is_null() && i < *argc {
        if parse_bool_flag(*argv.offset(i as isize), c"benchmark_list_tests".p(), FLAGS_BENCHMARK_LIST_TESTS.p())
            || parse_string_flag(*argv.offset(i as isize), c"benchmark_filter".p(), FLAGS_BENCHMARK_FILTER.p())
            || parse_string_flag(*argv.offset(i as isize), c"benchmark_min_time".p(), FLAGS_BENCHMARK_MIN_TIME.p())
            || parse_double_flag(
                *argv.offset(i as isize),
                c"benchmark_min_warmup_time".p(),
                FLAGS_BENCHMARK_MIN_WARMUP_TIME.p(),
            )
            || parse_int32_flag(*argv.offset(i as isize), c"benchmark_repetitions".p(), FLAGS_BENCHMARK_REPETITIONS.p())
            || parse_bool_flag(*argv.offset(i as isize), c"benchmark_dry_run".p(), FLAGS_BENCHMARK_DRY_RUN.p())
            || parse_bool_flag(
                *argv.offset(i as isize),
                c"benchmark_enable_random_interleaving".p(),
                FLAGS_BENCHMARK_ENABLE_RANDOM_INTERLEAVING.p(),
            )
            || parse_bool_flag(
                *argv.offset(i as isize),
                c"benchmark_report_aggregates_only".p(),
                FLAGS_BENCHMARK_REPORT_AGGREGATES_ONLY.p(),
            )
            || parse_bool_flag(
                *argv.offset(i as isize),
                c"benchmark_display_aggregates_only".p(),
                FLAGS_BENCHMARK_DISPLAY_AGGREGATES_ONLY.p(),
            )
            || parse_string_flag(*argv.offset(i as isize), c"benchmark_format".p(), FLAGS_BENCHMARK_FORMAT.p())
            || parse_string_flag(*argv.offset(i as isize), c"benchmark_out".p(), FLAGS_BENCHMARK_OUT.p())
            || parse_string_flag(*argv.offset(i as isize), c"benchmark_out_format".p(), FLAGS_BENCHMARK_OUT_FORMAT.p())
            || parse_string_flag(*argv.offset(i as isize), c"benchmark_color".p(), FLAGS_BENCHMARK_COLOR.p())
            || parse_bool_flag(
                *argv.offset(i as isize),
                c"benchmark_counters_tabular".p(),
                FLAGS_BENCHMARK_COUNTERS_TABULAR.p(),
            )
            || parse_string_flag(
                *argv.offset(i as isize),
                c"benchmark_perf_counters".p(),
                FLAGS_BENCHMARK_PERF_COUNTERS.p(),
            )
            || parse_key_value_flag(*argv.offset(i as isize), c"benchmark_context".p(), FLAGS_BENCHMARK_CONTEXT.p())
            || parse_string_flag(*argv.offset(i as isize), c"benchmark_time_unit".p(), FLAGS_BENCHMARK_TIME_UNIT.p())
            || parse_int32_flag(*argv.offset(i as isize), c"v".p(), FLAGS_V.p())
        {
            let mut j = i;
            while j != (*argc).wrapping_sub(1) {
                *argv.offset(j as isize).m() = *argv.offset(j.wrapping_add(1) as isize);
                j = j.wrapping_add(1);
            }
            *argc.m() = (*argc).wrapping_sub(1);
            i = i.wrapping_sub(1);
        } else if is_flag(*argv.offset(i as isize), c"help".p()) {
            print_usage_and_exit();
        }
        i = i.wrapping_add(1);
    }
    {
        let mut t = rt::room!([Ptr<string>; 2]);
        *t.p().cast::<Ptr<string>>().m() = FLAGS_BENCHMARK_FORMAT.p();
        *t.p().cast::<Ptr<string>>().add(1).m() = FLAGS_BENCHMARK_OUT_FORMAT.p();
        let range = initializer_list::<Ptr<string>>::of(t.p().raw());
        for at_1 in rt::each(range.begin(), range.end()) {
            let flag = *at_1;
            if !eq_str(flag, c"console".p()) && !eq_str(flag, c"json".p()) && !eq_str(flag, c"csv".p()) {
                print_usage_and_exit();
            }
        }
    }
    set_default_time_unit_from_flag(FLAGS_BENCHMARK_TIME_UNIT.p());
    if FLAGS_BENCHMARK_COLOR.p().empty() {
        print_usage_and_exit();
    }
    if *FLAGS_BENCHMARK_DRY_RUN.p() {
        add_custom_context(
            Ptr::to(&mut rt::scoped(string::with_value(c"dry_run".p(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(&mut rt::scoped(string::with_value(c"true".p(), rt::zeroed!(allocator<i8>))).0),
        );
    }
    let begin = FLAGS_BENCHMARK_CONTEXT.p().begin_mut_3();
    let end = FLAGS_BENCHMARK_CONTEXT.p().end_mut_2();
    while ne(begin, end) {
        let kv = begin.deref();
        add_custom_context(
            Ptr::to(&mut rt::scoped(string::new_copy(kv.first.p())).0),
            Ptr::to(&mut rt::scoped(string::new_copy(kv.second.p())).0),
        );
        begin.inc();
    }
}

pub unsafe fn initialize_streams() -> i32 {
    if INITIALIZE_STREAMS_INIT_GUARD.begin() {
        construct_16(INITIALIZE_STREAMS_INIT.p().raw());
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

pub unsafe fn validate_no_aslr_personality_sticks(argv0: Ptr<i8>) -> bool {
    // Verify that the personality change survives exec() by testing in a child.
    // Some LSMs (e.g., AppArmor) may reset personality flags during execve(),
    // even though they were successfully set in the parent process.
    // This prevents infinite re-exec loops when the kernel silently resets
    // the personality after each exec.
    let mut pipefd = rt::room!([i32; 2]);
    if pipe(pipefd.p().raw() as *mut i32) != 0 {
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
            test_arg.cast::<i8>(),
            rt::len(test_arg),
            c"%s%d".p(),
            rt::va!(TEST_CHILD_ARG.p().cast::<i8>(), pipefd[1]),
        );
        get_null_log_instance();
        // Simple argv with just the executable and test argument
        let mut child_argv: [Ptr<i8>; 3] = [argv0, test_arg.cast(), Ptr::null()];
        execv(argv0.raw(), child_argv.p().raw() as *const Ptr<i8>);
        // If exec fails, exit
        _exit_2(1);
    }
    // Parent: wait for child to report back
    close(pipefd[1]);
    let mut result: i8 = 0;
    let nread = read(pipefd[0], result.p().raw() as *mut rt::c_void, 1);
    close(pipefd[0]);
    let mut status: i32 = 0;
    waitpid(pid, status.p().raw(), 0);
    // Did we successfully read the result and it indicates ADDR_NO_RANDOMIZE?
    status == 0 && nread == 1 && result == 1
}

pub unsafe fn maybe_reenter_without_aslr(argc: i32, argv: Ptr<Ptr<i8>>) {
    // On e.g. Hexagon simulator, argv may be NULL.
    if argv.is_null() {
        return;
    }
    // Check if we are a test child process that should report personality and
    // exit
    if argc == 2 && strncmp((*argv.add(1)).raw(), TEST_CHILD_ARG.p().raw() as *const i8, TEST_CHILD_ARG_LEN) == 0 {
        let write_fd = atoi((*argv.add(1)).add(TEST_CHILD_ARG_LEN).raw());
        let test_personality = personality(0xffffffff);
        // Write 1 if ADDR_NO_RANDOMIZE is set, 0 otherwise
        let mut result = if test_personality != -1 && (get_as_unsigned_i32(test_personality) & ADDR_NO_RANDOMIZE) != 0 {
            1i32
        } else {
            0i32
        } as i8;
        let nbytes = write(write_fd, result.p().raw() as *const rt::c_void, 1);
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
        execv((*argv.add(0)).raw(), argv.raw());
    }
    // Personality doesn't survive exec() boundary, or execv() failed.
    // We need to try to un-change the personality to "re-enable" ASLR,
    // at least so that there is a warning in the output,
    // and continue as-is.
    let restored_personality = get_as_unsigned_i32(new_personality) & !get_as_unsigned_enum(ADDR_NO_RANDOMIZE);
    personality(restored_personality as usize);
}

pub const TEST_CHILD_ARG_LEN: usize = rt::len(TEST_CHILD_ARG.p()) - 1;

pub unsafe fn get_benchmark_version(ret: Ptr<string>) {
    *ret.m() = string::with_value(c"1.9.0".p(), rt::zeroed!(allocator<i8>));
}

pub unsafe fn print_default_help() {
    rt::fprintf(*stdout.p(), c"benchmark [--benchmark_list_tests={true|false}]\n          [--benchmark_filter=<regex>]\n          [--benchmark_min_time=`<integer>x` OR `<float>s` ]\n          [--benchmark_min_warmup_time=<min_warmup_time>]\n          [--benchmark_repetitions=<num_repetitions>]\n          [--benchmark_dry_run={true|false}]\n          [--benchmark_enable_random_interleaving={true|false}]\n          [--benchmark_report_aggregates_only={true|false}]\n          [--benchmark_display_aggregates_only={true|false}]\n          [--benchmark_format=<console|json|csv>]\n          [--benchmark_out=<filename>]\n          [--benchmark_out_format=<json|console|csv>]\n          [--benchmark_color={auto|true|false}]\n          [--benchmark_counters_tabular={true|false}]\n          [--benchmark_perf_counters=<counter>,...]\n          [--benchmark_context=<key>=<value>,...]\n          [--benchmark_time_unit={ns|us|ms|s}]\n          [--v=<verbosity>]\n".p(), rt::va!());
}

pub unsafe fn initialize(argc: Ptr<i32>, argv: Ptr<Ptr<i8>>, helper_printf: Option<unsafe fn()>) {
    *HELPER_PRINTF.p().m() = helper_printf;
    parse_command_line_flags(argc, argv);
    *log_level().m() = *FLAGS_V.p();
}

pub unsafe fn shutdown() {
    let p = *GLOBAL_CONTEXT.p();
    if !p.is_null() {
        p.destroy_6();
        rt::operator_delete(p.cast::<rt::c_void>());
    }
}

pub unsafe fn report_unrecognized_arguments(argc: i32, argv: Ptr<Ptr<i8>>) -> bool {
    for i in 1..argc {
        rt::fprintf(
            *stderr.p(),
            c"%s: error: unrecognized command-line flag: %s\n".p(),
            rt::va!(*argv.add(0), *argv.offset(i as isize)),
        );
    }
    argc > 1
}
