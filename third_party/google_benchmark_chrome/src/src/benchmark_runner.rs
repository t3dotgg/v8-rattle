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
// From third_party/google_benchmark_chrome/src/src/benchmark_runner.cc, third_party/google_benchmark_chrome/src/src/benchmark_runner.h

use crate::imports::{__errno_location, join, strtod, strtol};
use crate::include::v8_maybe::Destroy;
use crate::lib::functional::{__policy_storage, function, function_14};
use crate::lib::map::UserCounters;
use crate::lib::memory::{Delete, allocator, default_delete, make_unique, unique_ptr};
use crate::lib::string::string;
use crate::lib::thread::thread;
use crate::lib::type_traits::CallWithArgs;
use crate::lib::vector::vector;
use crate::src::heap::memory_pool::ConstructMove;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::benchmark_api::{
    DEFAULT_MIN_TIME_STR, ThreadRunnerBase,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::managers::{
    MemoryManager, MemoryManagerResult, ProfilerManager,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::{
    BenchmarkName, BenchmarkReporterRun, PerFamilyRunReports,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::state::State;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::{AggregationReportMode, Skipped};
use crate::third_party::google_benchmark_chrome::src::src::benchmark::{
    FLAGS_BENCHMARK_DISPLAY_AGGREGATES_ONLY, FLAGS_BENCHMARK_DRY_RUN, FLAGS_BENCHMARK_MIN_TIME,
    FLAGS_BENCHMARK_MIN_WARMUP_TIME, FLAGS_BENCHMARK_REPETITIONS, FLAGS_BENCHMARK_REPORT_AGGREGATES_ONLY, is_zero,
};
use crate::third_party::google_benchmark_chrome::src::src::benchmark_api_internal::BenchmarkInstance;
use crate::third_party::google_benchmark_chrome::src::src::counter::{finish_user_counters, increment};
use crate::third_party::google_benchmark_chrome::src::src::log::{
    bm_vlog, get_null_log_instance, shl, shl_i8_array, shl_string,
};
use crate::third_party::google_benchmark_chrome::src::src::mutex::MutexLock;
use crate::third_party::google_benchmark_chrome::src::src::perf_counters::PerfCountersMeasurement;
use crate::third_party::google_benchmark_chrome::src::src::statistics::compute_stats;
use crate::third_party::google_benchmark_chrome::src::src::thread_manager::{ThreadManager, ThreadManagerResult};
use crate::third_party::google_benchmark_chrome::src::src::thread_timer::ThreadTimer;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunResults {
    pub non_aggregates: vector<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>,
    pub aggregates_only: vector<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>,
    pub display_report_aggregates_only: bool,
    pub file_report_aggregates_only: bool,
}

impl RunResults {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            non_aggregates: vector::<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>::new(),
            aggregates_only: vector::<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>::new(),
            display_report_aggregates_only: false,
            file_report_aggregates_only: false,
        }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            non_aggregates: vector::<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>::new_move(
                &raw mut (*other).non_aggregates,
            ),
            aggregates_only: vector::<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>::new_move(
                &raw mut (*other).aggregates_only,
            ),
            display_report_aggregates_only: (*other).display_report_aggregates_only,
            file_report_aggregates_only: (*other).file_report_aggregates_only,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>::destroy_2(&raw mut (*this).aggregates_only);
        vector::<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>::destroy_2(&raw mut (*this).non_aggregates);
    }
}

impl rt::Destroy for RunResults {
    #[inline(always)]
    unsafe fn destroy(this: *mut RunResults) { RunResults::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BenchTimeType {
    pub tag: BenchTimeTypeEnum,
    pub iters: isize,
}

impl BenchTimeType {
    #[inline(always)]
    pub unsafe fn time(&self) -> *mut f64 { &raw const self.iters as *mut f64 }
}

pub type BenchTimeTypeEnum = u32;
impl BenchTimeType {
    pub const UNSPECIFIED: BenchTimeTypeEnum = 0;
    pub const ITERS: BenchTimeTypeEnum = 1;
    pub const TIME: BenchTimeTypeEnum = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BenchmarkRunner {
    pub run_results: RunResults,
    pub b: *const BenchmarkInstance,
    pub reports_for_family: *mut PerFamilyRunReports,
    pub parsed_benchtime_flag: BenchTimeType,
    pub min_time: f64,
    pub min_warmup_time: f64,
    pub warmup_done: bool,
    pub repeats: i32,
    pub has_explicit_iteration_count: bool,
    pub num_repetitions_done: i32,
    pub thread_runner: unique_ptr<ThreadRunnerBase, default_delete<ThreadRunnerBase>>,
    /// preserved between repetitions!
    pub iters: isize,
    // So only the first repetition has to find/calculate it,
    // the other repetitions will just use that precomputed iteration count.
    pub perf_counters_measurement_ptr: *mut PerfCountersMeasurement,
}

impl BenchmarkRunner {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        (*this).run_results = RunResults::new_move(&raw mut (*other).run_results);
        (*this).b = (*other).b;
        (*this).reports_for_family = (*other).reports_for_family;
        (*this).parsed_benchtime_flag = (*other).parsed_benchtime_flag;
        (*this).min_time = (*other).min_time;
        (*this).min_warmup_time = (*other).min_warmup_time;
        (*this).warmup_done = (*other).warmup_done;
        (*this).repeats = (*other).repeats;
        (*this).has_explicit_iteration_count = (*other).has_explicit_iteration_count;
        (*this).num_repetitions_done = (*other).num_repetitions_done;
        (*this).thread_runner =
            unique_ptr::<ThreadRunnerBase, default_delete<ThreadRunnerBase>>::new_move(&raw mut (*other).thread_runner);
        (*this).iters = (*other).iters;
        (*this).perf_counters_measurement_ptr = (*other).perf_counters_measurement_ptr;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<ThreadRunnerBase, default_delete<ThreadRunnerBase>>::destroy::<(), (), ()>(
            &raw mut (*this).thread_runner,
        );
        RunResults::destroy(&raw mut (*this).run_results);
    }
}

rt::forward!(BenchmarkRunner as ConstructMove<*mut BenchmarkRunner, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = Self::construct_move);
rt::forward!(BenchmarkRunner as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IterationResults {
    pub results: ThreadManagerResult,
    pub iters: isize,
    pub seconds: f64,
}

impl rt::Destroy for IterationResults {
    #[inline(always)]
    unsafe fn destroy(this: *mut IterationResults) { IterationResults::destroy(this) }
}

impl BenchmarkRunner {
    #[inline]
    pub unsafe fn get_num_repeats(this: *const Self) -> i32 { (*this).repeats }

    #[inline]
    pub unsafe fn has_repeats_remaining(this: *const Self) -> bool {
        Self::get_num_repeats(this) != (*this).num_repetitions_done
    }

    #[inline]
    pub unsafe fn get_reports_for_family(this: *const Self) -> *mut PerFamilyRunReports { (*this).reports_for_family }

    #[inline]
    pub unsafe fn get_min_time(this: *const Self) -> f64 { (*this).min_time }

    #[inline]
    pub unsafe fn has_explicit_iters(this: *const Self) -> bool { (*this).has_explicit_iteration_count }

    #[inline]
    pub unsafe fn get_iters(this: *const Self) -> isize { (*this).iters }
}

impl IterationResults {
    #[inline]
    pub unsafe fn construct(this: *mut Self) { ThreadManagerResult::construct(&raw mut (*this).results); }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        ThreadManagerResult::assign_move(&raw mut (*this).results, &raw mut (*other).results);
        (*this).iters = (*other).iters;
        (*this).seconds = (*other).seconds;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ThreadManagerResult::destroy(&raw mut (*this).results); }
}

pub static MEMORY_MANAGER: rt::Global<*mut MemoryManager> = rt::Global::new(std::ptr::null_mut::<MemoryManager>());

pub static PROFILER_MANAGER: rt::Global<*mut ProfilerManager> =
    rt::Global::new(std::ptr::null_mut::<ProfilerManager>());

pub const MAX_ITERATIONS: isize = 1000000000000;

pub static DEFAULT_MIN_TIME: rt::Late<f64> = rt::Late::zeroed();

pub unsafe fn start_default_min_time() {
    *DEFAULT_MIN_TIME.start() =
        strtod(DEFAULT_MIN_TIME_STR.p() as *const i8, /* p_end */ std::ptr::null_mut::<*mut i8>());
}

pub unsafe fn create_run_report(
    ret: *mut BenchmarkReporterRun,
    b: *const BenchmarkInstance,
    results: *const ThreadManagerResult,
    memory_iterations: isize,
    memory_result: *const MemoryManagerResult,
    seconds: f64,
    repetition_index: isize,
    repeats: isize,
) {
    // Create report about this benchmark run.
    BenchmarkReporterRun::construct(ret);
    let _report = rt::guard(ret);
    BenchmarkName::assign(&raw mut (*ret).run_name, BenchmarkInstance::name(b));
    (*ret).family_index = BenchmarkInstance::family_index(b) as isize;
    (*ret).per_family_instance_index = BenchmarkInstance::per_family_instance_index(b) as isize;
    (*ret).skipped = (*results).skipped;
    string::assign_str_str_2(&raw mut (*ret).skip_message, &raw const (*results).skip_message);
    string::assign_str_str_2(&raw mut (*ret).report_label, &raw const (*results).report_label);
    // This is the total iterations across all threads.
    (*ret).iterations = (*results).iterations;
    (*ret).time_unit = BenchmarkInstance::time_unit(b);
    (*ret).threads = BenchmarkInstance::threads(b) as isize;
    (*ret).repetition_index = repetition_index;
    (*ret).repetitions = repeats;
    if matches!((*ret).skipped, Skipped::NotSkipped) {
        if BenchmarkInstance::use_manual_time(b) {
            (*ret).real_accumulated_time = (*results).manual_time_used;
        } else {
            (*ret).real_accumulated_time = (*results).real_time_used;
        }
        (*ret).use_real_time_for_initial_big_o = BenchmarkInstance::use_manual_time(b);
        (*ret).cpu_accumulated_time = (*results).cpu_time_used;
        (*ret).complexity_n = (*results).complexity_n;
        (*ret).complexity = BenchmarkInstance::complexity(b);
        (*ret).complexity_lambda = BenchmarkInstance::complexity_lambda(b);
        (*ret).statistics = BenchmarkInstance::statistics(b);
        UserCounters::assign(&raw mut (*ret).counters, &raw const (*results).counters);
        if memory_iterations > 0 {
            (*ret).memory_result = *memory_result;
            (*ret).allocs_per_iter = if memory_iterations != 0 {
                (*memory_result).num_allocs as f64 / memory_iterations as f64
            } else {
                0.0
            };
        }
        // The CPU time is the total time taken by all thread. If we used that as
        // the denominator, we'd be calculating the rate per thread here. This is
        // why we have to divide the total cpu_time by the number of threads for
        // global counters to get a global rate.
        let thread_seconds = seconds / BenchmarkInstance::threads(b) as f64;
        finish_user_counters(
            &raw mut (*ret).counters,
            (*results).iterations,
            thread_seconds,
            BenchmarkInstance::threads(b) as f64,
        );
    }
    core::mem::forget(_report);
}

/// Execute one thread of benchmark b for the specified number of iterations.
/// Adds the stats collected for the thread into manager->results.
pub unsafe fn run_in_thread(
    b: *const BenchmarkInstance,
    iters: isize,
    thread_id: i32,
    manager: *mut ThreadManager,
    perf_counters_measurement: *mut PerfCountersMeasurement,
    profiler_manager_: *mut ProfilerManager,
) {
    let mut timer: ThreadTimer = if BenchmarkInstance::measure_process_cpu_time(b) {
        ThreadTimer::create_process_cpu_time()
    } else {
        ThreadTimer::create()
    };
    rt::object!(
        State,
        st = BenchmarkInstance::run(
            b,
            iters,
            thread_id,
            &raw mut timer,
            manager,
            perf_counters_measurement,
            profiler_manager_
        )
    );
    if !(State::skipped(st) || State::iterations(st) >= (*st).max_iterations) {
        State::skip_with_error(st, &rt::scoped(string::with_s(c"The benchmark didn't run, nor was it explicitly skipped. Please call 'SkipWithXXX` in your benchmark as appropriate.".as_ptr(), rt::zeroed!(allocator<i8>))).0);
    }
    {
        let _l = rt::scoped(MutexLock::new(ThreadManager::get_benchmark_mutex(manager)));
        let results = &raw mut (*manager).results;
        (*results).iterations = (*results).iterations.wrapping_add(State::iterations(st));
        (*results).cpu_time_used += ThreadTimer::cpu_time_used(&raw const timer);
        (*results).real_time_used += ThreadTimer::real_time_used(&raw const timer);
        (*results).manual_time_used += ThreadTimer::manual_time_used(&raw const timer);
        (*results).complexity_n = (*results).complexity_n.wrapping_add(State::complexity_length_n(st));
        increment(&raw mut (*results).counters, &raw const (*st).counters);
    }
    ThreadManager::notify_thread_complete(manager);
}

pub unsafe fn compute_min_time(b: *const BenchmarkInstance, iters_or_time: *const BenchTimeType) -> f64 {
    if !is_zero(BenchmarkInstance::min_time(b)) {
        return BenchmarkInstance::min_time(b);
    }
    // If the flag was used to specify number of iters, then return the default
    // min_time.
    if (*iters_or_time).tag == BenchTimeType::ITERS {
        return *DEFAULT_MIN_TIME.p();
    }
    *(*iters_or_time).time()
}

pub unsafe fn compute_iters(b: *const BenchmarkInstance, iters_or_time: *const BenchTimeType) -> isize {
    if BenchmarkInstance::iterations(b) != 0 {
        return BenchmarkInstance::iterations(b);
    }
    // We've already concluded that this flag is currently used to pass
    // iters but do a check here again anyway.
    get_null_log_instance();
    (*iters_or_time).iters
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadRunnerDefault {
    pub base: ThreadRunnerBase,
    pub pool: vector<thread, allocator<thread>>,
}

impl ThreadRunnerDefault {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ThreadRunnerDefaultVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(THREAD_RUNNER_DEFAULT_VTABLE);
        vector::<thread, allocator<thread>>::destroy_thread(&raw mut (*this).pool);
        ThreadRunnerBase::destroy(this as *mut ThreadRunnerBase);
    }
}

rt::forward!(ThreadRunnerDefault as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl ThreadRunnerDefault {
    #[inline]
    pub unsafe fn new(num_threads: i32) -> Self {
        let mut this = Self {
            base: ThreadRunnerBase::new(),
            pool: vector::<thread, allocator<thread>>::with_n(num_threads.wrapping_sub(1) as usize),
        };
        this.base.vptr = rt::table!(THREAD_RUNNER_DEFAULT_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn run_threads(this: *mut Self, fn_: *const function<*const __policy_storage, i32>) {
        // Run all but one thread in separate threads
        let mut ti: usize = 0;
        while ti < vector::<thread, allocator<thread>>::size(&raw const (*this).pool) {
            {
                let mut t = rt::room!(i32);
                rt::temp!(t_2, thread);
                thread::construct_fn_function(t_2.p(), fn_, {
                    t = (ti + 1) as i32;
                    &raw mut t
                });
                let a = t_2.live();
                thread::assign_move(vector::<thread, allocator<thread>>::index_mut(&raw mut (*this).pool, ti), a);
            }
            ti += 1;
        }
        // And run one thread here directly.
        // (If we were asked to run just one thread, we don't create new threads.)
        // Yes, we need to do this here *after* we start the separate threads.
        function::<*const __policy_storage, i32>::call_2(fn_, 0);
        // The main thread has finished. Now let's wait for the other threads.
        for thread in rt::each(
            vector::<thread, allocator<thread>>::begin_mut(&raw mut (*this).pool).__i,
            vector::<thread, allocator<thread>>::end_mut(&raw mut (*this).pool).__i,
        ) {
            join(thread);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadRunnerDefaultVtable {
    pub destroy: unsafe fn(*mut ThreadRunnerDefault),
    pub delete: unsafe fn(*mut ThreadRunnerDefault),
    pub run_threads: unsafe fn(*mut ThreadRunnerDefault, *const function<*const __policy_storage, i32>),
}

pub static THREAD_RUNNER_DEFAULT_VTABLE: rt::Const<(rt::VTable<ThreadRunnerDefaultVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ThreadRunnerDefaultVtable {
            destroy: ThreadRunnerDefault::destroy,
            delete: |p0| unsafe {
                ThreadRunnerDefault::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run_threads: ThreadRunnerDefault::run_threads,
        },
    },));

pub unsafe fn get_thread_runner(
    user_thread_runner_factory: *const function_14,
    num_threads: i32,
) -> unique_ptr<ThreadRunnerBase, default_delete<ThreadRunnerBase>> {
    if function_14::to_bool(user_thread_runner_factory) {
        function_14::call(user_thread_runner_factory, num_threads)
    } else {
        unique_ptr::<ThreadRunnerBase, default_delete<ThreadRunnerBase>>::from_unique_ptr::<
            unique_ptr<ThreadRunnerDefault, default_delete<ThreadRunnerDefault>>,
            ThreadRunnerDefault,
        >(
            &mut rt::scoped(make_unique::<
                ThreadRunnerDefault,
                unique_ptr<ThreadRunnerDefault, default_delete<ThreadRunnerDefault>>,
            >(ThreadRunnerDefault::new(num_threads)))
            .0,
        )
    }
}

pub unsafe fn parse_bench_min_time(value: *const string) -> BenchTimeType {
    let mut ret_ = BenchTimeType { tag: 0, iters: 0 };
    if string::empty(value) {
        ret_.tag = BenchTimeType::TIME;
        *ret_.time() = 0.0;
        return ret_;
    }
    if *string::back(value) as u8 == b'x' {
        let mut p_end: *mut i8 = std::ptr::null_mut::<i8>();
        // Reset errno before it's changed by strtol.
        *__errno_location() = 0;
        let num_iters = strtol(string::c_str(value), &raw mut p_end, 10);
        // After a valid parse, p_end should have been set to
        // point to the 'x' suffix.
        shl_i8_array::<45>(
            shl_string(
                shl_i8_array::<56>(
                    get_null_log_instance(),
                    rt::literal(b"Malformed iters value passed to --benchmark_min_time: `\0"),
                ),
                value,
            ),
            rt::literal(b"`. Expected --benchmark_min_time=<integer>x.\0"),
        );
        ret_.tag = BenchTimeType::ITERS;
        ret_.iters = num_iters;
        return ret_;
    }
    let has_suffix = *string::back(value) as u8 == b's';
    if !has_suffix {
        shl_i8_array::<86>(
            bm_vlog!(0, &0),
            rt::literal(b"Value passed to --benchmark_min_time should have a suffix. Eg., `30s` for 30-seconds.\0"),
        );
    }
    let mut p_end: *mut i8 = std::ptr::null_mut::<i8>();
    // Reset errno before it's changed by strtod.
    *__errno_location() = 0;
    let min_time = strtod(string::c_str(value), &raw mut p_end);
    // After a successful parse, p_end should point to the suffix 's',
    // or the end of the string if the suffix was omitted.
    shl_i8_array::<43>(
        shl_string(
            shl_i8_array::<58>(
                get_null_log_instance(),
                rt::literal(b"Malformed seconds value passed to --benchmark_min_time: `\0"),
            ),
            value,
        ),
        rt::literal(b"`. Expected --benchmark_min_time=<float>x.\0"),
    );
    ret_.tag = BenchTimeType::TIME;
    *ret_.time() = min_time;
    ret_
}

impl BenchmarkRunner {
    pub unsafe fn construct(
        this: *mut Self,
        b_: *const BenchmarkInstance,
        pcm_: *mut PerfCountersMeasurement,
        reports_for_family_: *mut PerFamilyRunReports,
    ) {
        (*this).run_results = RunResults::new();
        (*this).b = b_;
        (*this).reports_for_family = reports_for_family_;
        (*this).parsed_benchtime_flag = parse_bench_min_time(FLAGS_BENCHMARK_MIN_TIME.p());
        (*this).min_time = if *FLAGS_BENCHMARK_DRY_RUN.p() {
            0.0
        } else {
            compute_min_time(b_, &raw const (*this).parsed_benchtime_flag)
        };
        (*this).min_warmup_time = if *FLAGS_BENCHMARK_DRY_RUN.p() {
            0.0
        } else if !is_zero(BenchmarkInstance::min_time((*this).b))
            && BenchmarkInstance::min_warmup_time((*this).b) > 0.0
        {
            BenchmarkInstance::min_warmup_time((*this).b)
        } else {
            *FLAGS_BENCHMARK_MIN_WARMUP_TIME.p()
        };
        (*this).warmup_done = if *FLAGS_BENCHMARK_DRY_RUN.p() { true } else { !((*this).min_warmup_time > 0.0) };
        (*this).repeats = if *FLAGS_BENCHMARK_DRY_RUN.p() {
            1
        } else if BenchmarkInstance::repetitions((*this).b) != 0 {
            BenchmarkInstance::repetitions((*this).b)
        } else {
            *FLAGS_BENCHMARK_REPETITIONS.p()
        };
        (*this).has_explicit_iteration_count =
            BenchmarkInstance::iterations((*this).b) != 0 || (*this).parsed_benchtime_flag.tag == BenchTimeType::ITERS;
        (*this).num_repetitions_done = 0;
        (*this).thread_runner = get_thread_runner(
            BenchmarkInstance::get_user_thread_runner_factory((*this).b),
            BenchmarkInstance::threads((*this).b),
        );
        (*this).iters = if *FLAGS_BENCHMARK_DRY_RUN.p() {
            1
        } else if (*this).has_explicit_iteration_count {
            compute_iters(b_, &raw const (*this).parsed_benchtime_flag)
        } else {
            1
        };
        (*this).perf_counters_measurement_ptr = pcm_;
        (*this).run_results.display_report_aggregates_only =
            *FLAGS_BENCHMARK_REPORT_AGGREGATES_ONLY.p() || *FLAGS_BENCHMARK_DISPLAY_AGGREGATES_ONLY.p();
        (*this).run_results.file_report_aggregates_only = *FLAGS_BENCHMARK_REPORT_AGGREGATES_ONLY.p();
        if !matches!(BenchmarkInstance::aggregation_report_mode((*this).b), AggregationReportMode::ARM_Unspecified) {
            (*this).run_results.display_report_aggregates_only = (BenchmarkInstance::aggregation_report_mode((*this).b)
                as u32
                & AggregationReportMode::ARM_DisplayReportAggregatesOnly as u32)
                != 0;
            (*this).run_results.file_report_aggregates_only = (BenchmarkInstance::aggregation_report_mode((*this).b)
                as u32
                & AggregationReportMode::ARM_FileReportAggregatesOnly as u32)
                != 0;
            shl_i8_array::<54>(
                get_null_log_instance(),
                rt::literal(b"Perf counters were requested but could not be set up.\0"),
            );
        }
    }

    pub unsafe fn do_n_iterations(ret: *mut IterationResults, this: *mut Self) {
        {
            rt::temp!(t, string);
            shl_i8_array::<2>(
                shl::<isize>(
                    shl_i8_array::<6>(
                        shl_string(shl_i8_array::<9>(bm_vlog!(2, &2), rt::literal(b"Running \0")), {
                            BenchmarkName::str(t.p(), BenchmarkInstance::name((*this).b));
                            t.live()
                        }),
                        rt::literal(b" for \0"),
                    ),
                    &raw const (*this).iters,
                ),
                rt::literal(b"\n\0"),
            );
        }
        rt::scoped!(unique_ptr<ThreadManager, default_delete<ThreadManager>>, manager = unique_ptr::<ThreadManager, default_delete<ThreadManager>>::new());
        let p = rt::operator_new(size_of::<ThreadManager>()) as *mut ThreadManager;
        ThreadManager::construct(p, BenchmarkInstance::threads((*this).b));
        unique_ptr::<ThreadManager, default_delete<ThreadManager>>::reset::<()>(&raw mut manager, p);
        {
            rt::temp!(t, function<*const __policy_storage, i32>);
            ThreadRunnerDefault::run_threads((*this).thread_runner.arrow() as *mut ThreadRunnerDefault, {
                function::<*const __policy_storage, i32>::construct::<DoNIterationsClosure>(
                    t.p(),
                    DoNIterationsClosure { this_: this, manager: &raw mut manager },
                );
                t.live()
            });
        }
        IterationResults::construct(ret);
        let _i = rt::guard(ret);
        // Acquire the measurements/counters from the manager, UNDER THE LOCK!
        {
            let _l = rt::scoped(MutexLock::new(ThreadManager::get_benchmark_mutex(manager.arrow())));
            ThreadManagerResult::assign(&raw mut (*ret).results, &raw const (*manager.arrow()).results);
        }
        // And get rid of the manager.
        unique_ptr::<ThreadManager, default_delete<ThreadManager>>::reset::<()>(
            &raw mut manager,
            std::ptr::null_mut::<ThreadManager>(),
        );
        shl_i8_array::<2>(
            shl::<f64>(
                shl_i8_array::<2>(
                    shl::<f64>(
                        shl_i8_array::<8>(bm_vlog!(2, &2), rt::literal(b"Ran in \0")),
                        &raw const (*ret).results.cpu_time_used,
                    ),
                    rt::literal(b"/\0"),
                ),
                &raw const (*ret).results.real_time_used,
            ),
            rt::literal(b"\n\0"),
        );
        // By using KeepRunningBatch a benchmark can iterate more times than
        // requested, so take the iteration count from i.results.
        (*ret).iters = rt::div((*ret).results.iterations, BenchmarkInstance::threads((*this).b) as isize);
        // Base decisions off of real time if requested by this benchmark.
        (*ret).seconds = (*ret).results.cpu_time_used;
        if BenchmarkInstance::use_manual_time((*this).b) {
            (*ret).seconds = (*ret).results.manual_time_used;
        } else if BenchmarkInstance::use_real_time((*this).b) {
            (*ret).seconds = (*ret).results.real_time_used;
        }
        core::mem::forget(_i);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoNIterationsClosure {
    pub this_: *mut BenchmarkRunner,
    pub manager: *mut unique_ptr<ThreadManager, default_delete<ThreadManager>>,
}

impl DoNIterationsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, thread_idx: i32) {
        run_in_thread(
            (*(*this).this_).b,
            (*(*this).this_).iters,
            thread_idx,
            (*(*this).manager).get(),
            (*(*this).this_).perf_counters_measurement_ptr,
            /* profiler_manager= */ std::ptr::null_mut::<ProfilerManager>(),
        );
    }
}

rt::forward!(DoNIterationsClosure as CallWithArgs<i32, ()>: call(this: *const Self, thread_idx: i32) = Self::call);

impl BenchmarkRunner {
    pub unsafe fn predict_num_iters_needed(this: *const Self, i: *const IterationResults) -> isize {
        // See how much iterations should be increased by.
        // Note: Avoid division by zero with max(seconds, 1ns).
        let mut multiplier = Self::get_min_time_to_apply(this) * 1.4 / rt::max((*i).seconds, 1e-9f64);
        // If our last run was at least 10% of FLAGS_benchmark_min_time then we
        // use the multiplier directly.
        // Otherwise we use at most 10 times expansion.
        // NOTE: When the last run was at least 10% of the min time the max
        // expansion should be 14x.
        let is_significant = (*i).seconds / Self::get_min_time_to_apply(this) > 0.1;
        multiplier = if is_significant { multiplier } else { 10.0 };
        // So what seems to be the sufficiently-large iteration count? Round up.
        let max_next_iters =
            rt::math::llround(rt::max(multiplier * (*i).iters as f64, (*i).iters as f64 + 1.0)) as isize;
        // But we do have *some* limits though..
        let next_iters = max_next_iters.min(MAX_ITERATIONS);
        shl_i8_array::<2>(
            shl::<f64>(
                shl_i8_array::<3>(
                    shl::<isize>(
                        shl_i8_array::<13>(bm_vlog!(3, &3), rt::literal(b"Next iters: \0")),
                        &raw const next_iters,
                    ),
                    rt::literal(b", \0"),
                ),
                &raw const multiplier,
            ),
            rt::literal(b"\n\0"),
        );
        // round up before conversion to integer.
        next_iters
    }

    pub unsafe fn should_report_iteration_results(this: *const Self, i: *const IterationResults) -> bool {
        // Determine if this run should be reported;
        // Either it has run for a sufficient amount of time
        // or because an error was reported.
        // Too many iterations already.
        // The elapsed time is large enough.
        // CPU time is specified but the elapsed real time greatly exceeds
        // the minimum time.
        // Note that user provided timers are except from this test.
        !matches!((*i).results.skipped, Skipped::NotSkipped)
            || *FLAGS_BENCHMARK_DRY_RUN.p()
            || (*i).iters >= MAX_ITERATIONS
            || (*i).seconds >= Self::get_min_time_to_apply(this)
            || ((*i).results.real_time_used >= 5.0 * Self::get_min_time_to_apply(this)
                && !BenchmarkInstance::use_manual_time((*this).b))
    }

    pub unsafe fn get_min_time_to_apply(this: *const Self) -> f64 {
        // In order to reuse functionality to run and measure benchmarks for running
        // a warmup phase of the benchmark, we need a way of telling whether to apply
        // min_time or min_warmup_time. This function will figure out if we are in the
        // warmup phase and therefore need to apply min_warmup_time or if we already
        // in the benchmarking phase and min_time needs to be applied.
        if (*this).warmup_done { (*this).min_time } else { (*this).min_warmup_time }
    }

    pub unsafe fn finish_warm_up(this: *mut Self, i: *const isize) {
        (*this).warmup_done = true;
        (*this).iters = *i;
    }

    pub unsafe fn run_warm_up(this: *mut Self) {
        // Use the same mechanisms for warming up the benchmark as used for actually
        // running and measuring the benchmark.
        rt::object!(i_warmup = IterationResults::construct());
        // Dont use the iterations determined in the warmup phase for the actual
        // measured benchmark phase. While this may be a good starting point for the
        // benchmark and it would therefore get rid of the need to figure out how many
        // iterations are needed if min_time is set again, this may also be a complete
        // wrong guess since the warmup loops might be considerably slower (e.g
        // because of caching effects).
        let i_backup = (*this).iters;
        loop {
            BenchmarkInstance::setup((*this).b);
            {
                rt::temp!(t, IterationResults);
                Self::do_n_iterations(t.p(), this);
                IterationResults::assign_move(i_warmup, t.live());
            }
            BenchmarkInstance::teardown((*this).b);
            let finish = Self::should_report_iteration_results(this, i_warmup);
            if finish {
                Self::finish_warm_up(this, &raw const i_backup);
                break;
            }
            // Although we are running "only" a warmup phase where running enough
            // iterations at once without measuring time isn't as important as it is for
            // the benchmarking phase, we still do it the same way as otherwise it is
            // very confusing for the user to know how to choose a proper value for
            // min_warmup_time if a different approach on running it is used.
            (*this).iters = Self::predict_num_iters_needed(this, i_warmup);
        }
    }

    pub unsafe fn run_memory_manager(this: *mut Self, memory_iterations: isize) -> MemoryManagerResult {
        rt::scoped!(unique_ptr<ThreadManager, default_delete<ThreadManager>>, manager = unique_ptr::<ThreadManager, default_delete<ThreadManager>>::new());
        let p = rt::operator_new(size_of::<ThreadManager>()) as *mut ThreadManager;
        ThreadManager::construct(p, 1);
        unique_ptr::<ThreadManager, default_delete<ThreadManager>>::reset::<()>(&raw mut manager, p);
        BenchmarkInstance::setup((*this).b);
        MemoryManager::start(*MEMORY_MANAGER.p());
        run_in_thread(
            (*this).b,
            memory_iterations,
            0,
            manager.get(),
            (*this).perf_counters_measurement_ptr,
            /* profiler_manager= */ std::ptr::null_mut::<ProfilerManager>(),
        );
        let mut memory_result = MemoryManagerResult::new();
        MemoryManager::stop(*MEMORY_MANAGER.p(), &raw mut memory_result);
        unique_ptr::<ThreadManager, default_delete<ThreadManager>>::reset::<()>(
            &raw mut manager,
            std::ptr::null_mut::<ThreadManager>(),
        );
        BenchmarkInstance::teardown((*this).b);
        memory_result.memory_iterations = memory_iterations;
        memory_result
    }

    pub unsafe fn run_profiler_manager(this: *mut Self, profile_iterations: isize) {
        rt::scoped!(unique_ptr<ThreadManager, default_delete<ThreadManager>>, manager = unique_ptr::<ThreadManager, default_delete<ThreadManager>>::new());
        let p = rt::operator_new(size_of::<ThreadManager>()) as *mut ThreadManager;
        ThreadManager::construct(p, 1);
        unique_ptr::<ThreadManager, default_delete<ThreadManager>>::reset::<()>(&raw mut manager, p);
        BenchmarkInstance::setup((*this).b);
        run_in_thread(
            (*this).b,
            profile_iterations,
            0,
            manager.get(),
            /* perf_counters_measurement_ptr= */ std::ptr::null_mut::<PerfCountersMeasurement>(),
            /* profiler_manager= */ *PROFILER_MANAGER.p(),
        );
        unique_ptr::<ThreadManager, default_delete<ThreadManager>>::reset::<()>(
            &raw mut manager,
            std::ptr::null_mut::<ThreadManager>(),
        );
        BenchmarkInstance::teardown((*this).b);
    }

    pub unsafe fn do_one_repetition(this: *mut Self) {
        let is_the_first_repetition = (*this).num_repetitions_done == 0;
        // In case a warmup phase is requested by the benchmark, run it now.
        // After running the warmup phase the BenchmarkRunner should be in a state as
        // this warmup never happened except the fact that warmup_done is set. Every
        // other manipulation of the BenchmarkRunner instance would be a bug! Please
        // fix it.
        if !(*this).warmup_done {
            Self::run_warm_up(this);
        }
        rt::object!(i = IterationResults::construct());
        // We *may* be gradually increasing the length (iteration count)
        // of the benchmark until we decide the results are significant.
        // And once we do, we report those last results and exit.
        // Please do note that the if there are repetitions, the iteration count
        // is *only* calculated for the *first* repetition, and other repetitions
        // simply use that precomputed iteration count.
        loop {
            BenchmarkInstance::setup((*this).b);
            {
                rt::temp!(t, IterationResults);
                Self::do_n_iterations(t.p(), this);
                IterationResults::assign_move(i, t.live());
            }
            BenchmarkInstance::teardown((*this).b);
            // Do we consider the results to be significant?
            // If we are doing repetitions, and the first repetition was already done,
            // it has calculated the correct iteration time, so we have run that very
            // iteration count just now. No need to calculate anything. Just report.
            // Else, the normal rules apply.
            let results_are_significant = !is_the_first_repetition
                || (*this).has_explicit_iteration_count
                || Self::should_report_iteration_results(this, i);
            // Good, let's report them!
            if results_are_significant {
                break;
            }
            // Nope, bad iteration. Let's re-estimate the hopefully-sufficient
            // iteration count, and run the benchmark again...

            (*this).iters = Self::predict_num_iters_needed(this, i);
        }
        // Produce memory measurements if requested.
        let mut memory_result = MemoryManagerResult::new();
        let mut memory_iterations: isize = 0;
        if !(*MEMORY_MANAGER.p()).is_null() {
            // Only run a few iterations to reduce the impact of one-time
            // allocations in benchmarks that are not properly managed.
            memory_iterations = (*this).iters.min(16);
            memory_result = Self::run_memory_manager(this, memory_iterations);
        }
        if !(*PROFILER_MANAGER.p()).is_null() {
            // We want to externally profile the benchmark for the same number of
            // iterations because, for example, if we're tracing the benchmark then we
            // want trace data to reasonably match PMU data.
            Self::run_profiler_manager(this, (*this).iters);
        }
        // Ok, now actually report.
        rt::object!(
            BenchmarkReporterRun,
            report = create_run_report(
                (*this).b,
                &raw const (*i).results,
                memory_iterations,
                &raw const memory_result,
                (*i).seconds,
                (*this).num_repetitions_done as isize,
                (*this).repeats as isize
            )
        );
        if !(*this).reports_for_family.is_null() {
            (*(*this).reports_for_family).num_runs_done = (*(*this).reports_for_family).num_runs_done.wrapping_add(1);
            if matches!((*report).skipped, Skipped::NotSkipped) {
                vector::<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>::push_back_copy_2(
                    &raw mut (*(*this).reports_for_family).runs,
                    report,
                );
            }
        }
        vector::<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>::push_back_copy_2(
            &raw mut (*this).run_results.non_aggregates,
            report,
        );
        (*this).num_repetitions_done = (*this).num_repetitions_done.wrapping_add(1);
    }

    pub unsafe fn get_results(this: *mut Self) -> *mut RunResults {
        // Calculate additional statistics over the repetitions of this instance.
        {
            rt::temp!(t, vector<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>);
            compute_stats(t.p(), &raw const (*this).run_results.non_aggregates);
            vector::<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>::assign_move_move(
                &raw mut (*this).run_results.aggregates_only,
                t.live(),
            );
        }
        &raw mut (*this).run_results
    }
}
