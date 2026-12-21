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

use std::ptr;
use crate::imports::{__errno_location, join, strtod, strtol};
use crate::lib::functional::{__policy_storage, function, function_14};
use crate::lib::memory::{allocator, default_delete, make_unique, unique_ptr, unique_ptr_2};
use crate::lib::string::string;
use crate::lib::thread::thread;
use crate::lib::tree::{TreeNodeCounter, __tree_node_destructor};
use crate::lib::vector::vector;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::benchmark_api::{
    DEFAULT_MIN_TIME_STR, ThreadRunnerBase,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::managers::{
    MemoryManager, MemoryManagerResult, ProfilerManager,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::{
    BenchmarkReporterRun, PerFamilyRunReports,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::state::State;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::{AggregationReportMode, Skipped};
use crate::third_party::google_benchmark_chrome::src::src::benchmark::{
    FLAGS_BENCHMARK_DISPLAY_AGGREGATES_ONLY, FLAGS_BENCHMARK_DRY_RUN, FLAGS_BENCHMARK_MIN_TIME,
    FLAGS_BENCHMARK_MIN_WARMUP_TIME, FLAGS_BENCHMARK_REPETITIONS, FLAGS_BENCHMARK_REPORT_AGGREGATES_ONLY, is_zero,
};
use crate::third_party::google_benchmark_chrome::src::src::benchmark_api_internal::BenchmarkInstance;
use crate::third_party::google_benchmark_chrome::src::src::counter::{finish_user_counters, increment};
use crate::third_party::google_benchmark_chrome::src::src::log::{bm_vlog, get_null_log_instance, shl, shl_i8, shl_string};
use crate::third_party::google_benchmark_chrome::src::src::mutex::MutexLock;
use crate::third_party::google_benchmark_chrome::src::src::perf_counters::PerfCountersMeasurement;
use crate::third_party::google_benchmark_chrome::src::src::statistics::compute_stats;
use crate::third_party::google_benchmark_chrome::src::src::thread_manager::{ThreadManager, ThreadManagerResult};
use crate::third_party::google_benchmark_chrome::src::src::thread_timer::ThreadTimer;
use rt::{Place as _, Ptr, Text as _};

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
            non_aggregates: vector::new(),
            aggregates_only: vector::new(),
            display_report_aggregates_only: false,
            file_report_aggregates_only: false,
        }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            non_aggregates: vector::new_move(other.non_aggregates.p()),
            aggregates_only: vector::new_move(other.aggregates_only.p()),
            display_report_aggregates_only: other.display_report_aggregates_only,
            file_report_aggregates_only: other.file_report_aggregates_only,
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.aggregates_only.destroy_2();
        self.non_aggregates.destroy_2();
    }
}

impl rt::Destroy for RunResults {
    #[inline(always)]
    unsafe fn destroy(this: *mut RunResults) { RunResults::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BenchTimeType {
    pub tag: BenchTimeTypeEnum,
    pub iters: isize,
}

impl BenchTimeType {
    #[inline(always)]
    pub unsafe fn time(&self) -> Ptr<f64> { Ptr::new(&raw const self.iters as *mut f64) }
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
    pub b: Ptr<BenchmarkInstance>,
    pub reports_for_family: Ptr<PerFamilyRunReports>,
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
    pub perf_counters_measurement_ptr: Ptr<PerfCountersMeasurement>,
}

impl BenchmarkRunner {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().run_results = RunResults::new_move(other.run_results.p());
        self.m().b = other.b;
        self.m().reports_for_family = other.reports_for_family;
        self.m().parsed_benchtime_flag = other.parsed_benchtime_flag;
        self.m().min_time = other.min_time;
        self.m().min_warmup_time = other.min_warmup_time;
        self.m().warmup_done = other.warmup_done;
        self.m().repeats = other.repeats;
        self.m().has_explicit_iteration_count = other.has_explicit_iteration_count;
        self.m().num_repetitions_done = other.num_repetitions_done;
        self.m().thread_runner = unique_ptr::new_move(other.thread_runner.p());
        self.m().iters = other.iters;
        self.m().perf_counters_measurement_ptr = other.perf_counters_measurement_ptr;
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.thread_runner.destroy::<(), (), (), ()>();
        self.run_results.destroy();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IterationResults {
    pub results: ThreadManagerResult,
    pub iters: isize,
    pub seconds: f64,
}

impl rt::Destroy for IterationResults {
    #[inline(always)]
    unsafe fn destroy(this: *mut IterationResults) { IterationResults::destroy(&*this) }
}

impl BenchmarkRunner {
    #[inline]
    pub unsafe fn get_num_repeats(&self) -> i32 { self.repeats }

    #[inline]
    pub unsafe fn has_repeats_remaining(&self) -> bool { self.get_num_repeats() != self.num_repetitions_done }

    #[inline]
    pub unsafe fn get_reports_for_family(&self) -> Ptr<PerFamilyRunReports> { self.reports_for_family }

    #[inline]
    pub unsafe fn get_min_time(&self) -> f64 { self.min_time }

    #[inline]
    pub unsafe fn has_explicit_iters(&self) -> bool { self.has_explicit_iteration_count }

    #[inline]
    pub unsafe fn get_iters(&self) -> isize { self.iters }
}

impl IterationResults {
    #[inline]
    pub unsafe fn construct(&self) { self.results.construct(); }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.results.assign_move(other.results.p());
        self.m().iters = other.iters;
        self.m().seconds = other.seconds;
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.results.destroy(); }
}

pub static MEMORY_MANAGER: rt::Global<Ptr<MemoryManager>> = rt::Global::new(Ptr::null());

pub static PROFILER_MANAGER: rt::Global<Ptr<ProfilerManager>> = rt::Global::new(Ptr::null());

pub const MAX_ITERATIONS: isize = 1000000000000;

pub static DEFAULT_MIN_TIME: rt::Late<f64> = rt::Late::zeroed();

pub unsafe fn start_default_min_time() {
    *DEFAULT_MIN_TIME.start().m() =
        strtod(DEFAULT_MIN_TIME_STR.p().raw() as *const i8, /* p_end */ ptr::null_mut());
}

pub unsafe fn create_run_report(
    ret: Ptr<BenchmarkReporterRun>,
    b: Ptr<BenchmarkInstance>,
    results: Ptr<ThreadManagerResult>,
    memory_iterations: isize,
    memory_result: Ptr<MemoryManagerResult>,
    seconds: f64,
    repetition_index: isize,
    repeats: isize,
) {
    // Create report about this benchmark run.
    ret.construct();
    let _report = rt::guard(ret);
    ret.run_name.assign(b.name());
    ret.m().family_index = b.family_index() as isize;
    ret.m().per_family_instance_index = b.per_family_instance_index() as isize;
    ret.m().skipped = results.skipped;
    ret.skip_message.assign_str_str_2(results.skip_message.p());
    ret.report_label.assign_str_str_2(results.report_label.p());
    // This is the total iterations across all threads.
    ret.m().iterations = results.iterations;
    ret.m().time_unit = b.time_unit();
    ret.m().threads = b.threads() as isize;
    ret.m().repetition_index = repetition_index;
    ret.m().repetitions = repeats;
    if matches!(ret.skipped, Skipped::NotSkipped) {
        if b.use_manual_time() {
            ret.m().real_accumulated_time = results.manual_time_used;
        } else {
            ret.m().real_accumulated_time = results.real_time_used;
        }
        ret.m().use_real_time_for_initial_big_o = b.use_manual_time();
        ret.m().cpu_accumulated_time = results.cpu_time_used;
        ret.m().complexity_n = results.complexity_n;
        ret.m().complexity = b.complexity();
        ret.m().complexity_lambda = b.complexity_lambda();
        ret.m().statistics = b.statistics();
        ret.counters.assign::<unique_ptr_2<TreeNodeCounter, __tree_node_destructor<allocator<TreeNodeCounter>>>>(
            results.counters.p(),
        );
        if memory_iterations > 0 {
            ret.m().memory_result = *memory_result;
            ret.m().allocs_per_iter =
                if memory_iterations != 0 { memory_result.num_allocs as f64 / memory_iterations as f64 } else { 0.0 };
        }
        // The CPU time is the total time taken by all thread. If we used that as
        // the denominator, we'd be calculating the rate per thread here. This is
        // why we have to divide the total cpu_time by the number of threads for
        // global counters to get a global rate.
        let thread_seconds = seconds / b.threads() as f64;
        finish_user_counters(ret.counters.p(), results.iterations, thread_seconds, b.threads() as f64);
    }
    core::mem::forget(_report);
}

/// Execute one thread of benchmark b for the specified number of iterations.
/// Adds the stats collected for the thread into manager->results.
pub unsafe fn run_in_thread(
    b: Ptr<BenchmarkInstance>,
    iters: isize,
    thread_id: i32,
    manager: Ptr<ThreadManager>,
    perf_counters_measurement: Ptr<PerfCountersMeasurement>,
    profiler_manager_: Ptr<ProfilerManager>,
) {
    let mut timer: ThreadTimer =
        if b.measure_process_cpu_time() { ThreadTimer::create_process_cpu_time() } else { ThreadTimer::create() };
    rt::object!(State, st = b.run(iters, thread_id, timer.p(), manager, perf_counters_measurement, profiler_manager_));
    if !(st.skipped() || st.iterations() >= st.max_iterations) {
        st.skip_with_error(Ptr::to(&mut rt::scoped(string::with_value(c"The benchmark didn't run, nor was it explicitly skipped. Please call 'SkipWithXXX` in your benchmark as appropriate.".p(), rt::zeroed!(allocator<i8>))).0));
    }
    {
        let _l = rt::scoped(MutexLock::new(manager.get_benchmark_mutex()));
        let results = manager.results.p();
        results.m().iterations = results.iterations.wrapping_add(st.iterations());
        results.m().cpu_time_used += timer.cpu_time_used();
        results.m().real_time_used += timer.real_time_used();
        results.m().manual_time_used += timer.manual_time_used();
        results.m().complexity_n = results.complexity_n.wrapping_add(st.complexity_length_n());
        increment(results.counters.p(), st.counters.p());
    }
    manager.notify_thread_complete();
}

pub unsafe fn compute_min_time(b: Ptr<BenchmarkInstance>, iters_or_time: Ptr<BenchTimeType>) -> f64 {
    if !is_zero(b.min_time()) {
        return b.min_time();
    }
    // If the flag was used to specify number of iters, then return the default
    // min_time.
    if iters_or_time.tag == BenchTimeType::ITERS {
        return *DEFAULT_MIN_TIME.p();
    }
    *iters_or_time.time()
}

pub unsafe fn compute_iters(b: Ptr<BenchmarkInstance>, iters_or_time: Ptr<BenchTimeType>) -> isize {
    if b.iterations() != 0 {
        return b.iterations();
    }
    // We've already concluded that this flag is currently used to pass
    // iters but do a check here again anyway.
    get_null_log_instance();
    iters_or_time.iters
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadRunnerDefault {
    pub base: ThreadRunnerBase,
    pub pool: vector<thread, allocator<thread>>,
}

rt::derives!(ThreadRunnerDefault, base: ThreadRunnerBase);

impl ThreadRunnerDefault {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ThreadRunnerDefaultVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(THREAD_RUNNER_DEFAULT_VTABLE));
        self.pool.destroy_2();
        ThreadRunnerBase::destroy(self);
    }

    #[inline]
    pub unsafe fn new(num_threads: i32) -> Self {
        let mut this = Self {
            base: ThreadRunnerBase::new(),
            pool: vector::<thread, allocator<thread>>::with_n(num_threads.wrapping_sub(1) as usize),
        };
        this.vptr = Ptr::new(rt::table!(THREAD_RUNNER_DEFAULT_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn run_threads(&self, fn_: Ptr<function<*const __policy_storage, i32>>) {
        // Run all but one thread in separate threads
        let mut ti: usize = 0;
        while ti < self.pool.size() {
            {
                let mut t = rt::room!(i32);
                rt::object!(
                    t_2 = thread::construct_fn_function(fn_, {
                        t = (ti + 1) as i32;
                        t.p()
                    })
                );
                self.pool.index_mut(ti).assign_move(t_2);
            }
            ti += 1;
        }
        // And run one thread here directly.
        // (If we were asked to run just one thread, we don't create new threads.)
        // Yes, we need to do this here *after* we start the separate threads.
        fn_.call(0);
        // The main thread has finished. Now let's wait for the other threads.
        for thread in rt::each(self.pool.begin_mut().__i, self.pool.end_mut().__i) {
            join(thread.raw());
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
        type_info: ptr::null(),
        slots: ThreadRunnerDefaultVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run_threads: |p0, p1| unsafe { (*p0).run_threads(Ptr::new(p1)) },
        },
    },));

pub unsafe fn get_thread_runner(
    user_thread_runner_factory: Ptr<function_14>,
    num_threads: i32,
) -> unique_ptr<ThreadRunnerBase, default_delete<ThreadRunnerBase>> {
    if user_thread_runner_factory.to_bool() {
        user_thread_runner_factory.call_3(num_threads)
    } else {
        unique_ptr::<ThreadRunnerBase, default_delete<ThreadRunnerBase>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique::<_, unique_ptr<ThreadRunnerDefault, default_delete<ThreadRunnerDefault>>>(
                ThreadRunnerDefault::new(num_threads),
            ))
            .0,
        ))
    }
}

pub unsafe fn parse_bench_min_time(value: Ptr<string>) -> BenchTimeType {
    let mut ret_ = BenchTimeType { tag: 0, iters: 0 };
    if value.empty() {
        ret_.tag = BenchTimeType::TIME;
        *ret_.time().m() = 0.0;
        return ret_;
    }
    if *value.back() as u8 == b'x' {
        let mut p_end: Ptr<i8> = Ptr::null();
        // Reset errno before it's changed by strtol.
        *__errno_location() = 0;
        let num_iters = strtol(value.c_str().raw(), p_end.p().raw(), 10);
        // After a valid parse, p_end should have been set to
        // point to the 'x' suffix.
        shl_i8::<45>(
            shl_string(
                shl_i8::<56>(
                    get_null_log_instance(),
                    Ptr::new(rt::literal(b"Malformed iters value passed to --benchmark_min_time: `\0")),
                ),
                value,
            ),
            Ptr::new(rt::literal(b"`. Expected --benchmark_min_time=<integer>x.\0")),
        );
        ret_.tag = BenchTimeType::ITERS;
        ret_.iters = num_iters;
        return ret_;
    }
    let has_suffix = *value.back() as u8 == b's';
    if !has_suffix {
        shl_i8::<86>(
            bm_vlog!(0, Ptr::to(&mut 0)),
            Ptr::new(rt::literal(
                b"Value passed to --benchmark_min_time should have a suffix. Eg., `30s` for 30-seconds.\0",
            )),
        );
    }
    let mut p_end: Ptr<i8> = Ptr::null();
    // Reset errno before it's changed by strtod.
    *__errno_location() = 0;
    let min_time = strtod(value.c_str().raw(), p_end.p().raw());
    // After a successful parse, p_end should point to the suffix 's',
    // or the end of the string if the suffix was omitted.
    shl_i8::<43>(
        shl_string(
            shl_i8::<58>(
                get_null_log_instance(),
                Ptr::new(rt::literal(b"Malformed seconds value passed to --benchmark_min_time: `\0")),
            ),
            value,
        ),
        Ptr::new(rt::literal(b"`. Expected --benchmark_min_time=<float>x.\0")),
    );
    ret_.tag = BenchTimeType::TIME;
    *ret_.time().m() = min_time;
    ret_
}

impl BenchmarkRunner {
    pub unsafe fn construct(
        &self,
        b_: Ptr<BenchmarkInstance>,
        pcm_: Ptr<PerfCountersMeasurement>,
        reports_for_family_: Ptr<PerFamilyRunReports>,
    ) {
        self.m().run_results = RunResults::new();
        self.m().b = b_;
        self.m().reports_for_family = reports_for_family_;
        self.m().parsed_benchtime_flag = parse_bench_min_time(FLAGS_BENCHMARK_MIN_TIME.p());
        self.m().min_time =
            if *FLAGS_BENCHMARK_DRY_RUN.p() { 0.0 } else { compute_min_time(b_, self.parsed_benchtime_flag.p()) };
        self.m().min_warmup_time = if *FLAGS_BENCHMARK_DRY_RUN.p() {
            0.0
        } else if !is_zero(self.b.min_time()) && self.b.min_warmup_time() > 0.0 {
            self.b.min_warmup_time()
        } else {
            *FLAGS_BENCHMARK_MIN_WARMUP_TIME.p()
        };
        self.m().warmup_done = if *FLAGS_BENCHMARK_DRY_RUN.p() { true } else { !(self.min_warmup_time > 0.0) };
        self.m().repeats = if *FLAGS_BENCHMARK_DRY_RUN.p() {
            1
        } else if self.b.repetitions() != 0 {
            self.b.repetitions()
        } else {
            *FLAGS_BENCHMARK_REPETITIONS.p()
        };
        self.m().has_explicit_iteration_count =
            self.b.iterations() != 0 || self.parsed_benchtime_flag.tag == BenchTimeType::ITERS;
        self.m().num_repetitions_done = 0;
        self.m().thread_runner = get_thread_runner(self.b.get_user_thread_runner_factory(), self.b.threads());
        self.m().iters = if *FLAGS_BENCHMARK_DRY_RUN.p() {
            1
        } else if self.has_explicit_iteration_count {
            compute_iters(b_, self.parsed_benchtime_flag.p())
        } else {
            1
        };
        self.m().perf_counters_measurement_ptr = pcm_;
        self.m().run_results.display_report_aggregates_only =
            *FLAGS_BENCHMARK_REPORT_AGGREGATES_ONLY.p() || *FLAGS_BENCHMARK_DISPLAY_AGGREGATES_ONLY.p();
        self.m().run_results.file_report_aggregates_only = *FLAGS_BENCHMARK_REPORT_AGGREGATES_ONLY.p();
        if !matches!(self.b.aggregation_report_mode(), AggregationReportMode::ARM_Unspecified) {
            self.m().run_results.display_report_aggregates_only = (self.b.aggregation_report_mode() as u32
                & AggregationReportMode::ARM_DisplayReportAggregatesOnly as u32)
                != 0;
            self.m().run_results.file_report_aggregates_only = (self.b.aggregation_report_mode() as u32
                & AggregationReportMode::ARM_FileReportAggregatesOnly as u32)
                != 0;
            shl_i8::<54>(
                get_null_log_instance(),
                Ptr::new(rt::literal(b"Perf counters were requested but could not be set up.\0")),
            );
        }
    }

    pub unsafe fn do_n_iterations(&self, ret: Ptr<IterationResults>) {
        {
            rt::temp!(t, string);
            shl_i8::<2>(
                shl(
                    shl_i8::<6>(
                        shl_string(shl_i8::<9>(bm_vlog!(2, Ptr::to(&mut 2)), Ptr::new(rt::literal(b"Running \0"))), {
                            self.b.name().str(t.p());
                            t.live()
                        }),
                        Ptr::new(rt::literal(b" for \0")),
                    ),
                    self.iters.p(),
                ),
                Ptr::new(rt::literal(b"\n\0")),
            );
        }
        rt::scoped!(unique_ptr<ThreadManager, default_delete<ThreadManager>>, manager = unique_ptr::<ThreadManager, default_delete<ThreadManager>>::new());
        manager.reset::<(), (), (), ()>({
            let p = rt::operator_new(size_of::<ThreadManager>()).cast::<ThreadManager>();
            p.construct(self.b.threads());
            p
        });
        self.thread_runner.arrow().cast::<ThreadRunnerDefault>().run_threads(Ptr::to(
            &mut rt::scoped::<function<*const __policy_storage, i32>>(rt::function!({
                let manager = manager.p();
                move |thread_idx: i32| {
                    run_in_thread(
                        self.b,
                        self.iters,
                        thread_idx,
                        manager.get(),
                        self.perf_counters_measurement_ptr,
                        /* profiler_manager= */ Ptr::null(),
                    );
                }
            }))
            .0,
        ));
        ret.construct();
        let _i = rt::guard(ret);
        // Acquire the measurements/counters from the manager, UNDER THE LOCK!
        {
            let _l = rt::scoped(MutexLock::new(manager.get_benchmark_mutex()));
            ret.results.assign(manager.results.p());
        }
        // And get rid of the manager.
        manager.reset::<(), (), (), ()>(Ptr::null());
        shl_i8::<2>(
            shl(
                shl_i8::<2>(
                    shl(
                        shl_i8::<8>(bm_vlog!(2, Ptr::to(&mut 2)), Ptr::new(rt::literal(b"Ran in \0"))),
                        ret.results.cpu_time_used.p(),
                    ),
                    Ptr::new(rt::literal(b"/\0")),
                ),
                ret.results.real_time_used.p(),
            ),
            Ptr::new(rt::literal(b"\n\0")),
        );
        // By using KeepRunningBatch a benchmark can iterate more times than
        // requested, so take the iteration count from i.results.
        ret.m().iters = rt::div(ret.results.iterations, self.b.threads() as isize);
        // Base decisions off of real time if requested by this benchmark.
        ret.m().seconds = ret.results.cpu_time_used;
        if self.b.use_manual_time() {
            ret.m().seconds = ret.results.manual_time_used;
        } else if self.b.use_real_time() {
            ret.m().seconds = ret.results.real_time_used;
        }
        core::mem::forget(_i);
    }

    pub unsafe fn predict_num_iters_needed(&self, i: Ptr<IterationResults>) -> isize {
        // See how much iterations should be increased by.
        // Note: Avoid division by zero with max(seconds, 1ns).
        let mut multiplier = self.get_min_time_to_apply() * 1.4 / rt::max(i.seconds, 1e-9f64);
        // If our last run was at least 10% of FLAGS_benchmark_min_time then we
        // use the multiplier directly.
        // Otherwise we use at most 10 times expansion.
        // NOTE: When the last run was at least 10% of the min time the max
        // expansion should be 14x.
        let is_significant = i.seconds / self.get_min_time_to_apply() > 0.1;
        multiplier = if is_significant { multiplier } else { 10.0 };
        // So what seems to be the sufficiently-large iteration count? Round up.
        let max_next_iters = rt::math::llround(rt::max(multiplier * i.iters as f64, i.iters as f64 + 1.0)) as isize;
        // But we do have *some* limits though..
        let next_iters = max_next_iters.min(MAX_ITERATIONS);
        shl_i8::<2>(
            shl(
                shl_i8::<3>(
                    shl(
                        shl_i8::<13>(bm_vlog!(3, Ptr::to(&mut 3)), Ptr::new(rt::literal(b"Next iters: \0"))),
                        next_iters.p(),
                    ),
                    Ptr::new(rt::literal(b", \0")),
                ),
                multiplier.p(),
            ),
            Ptr::new(rt::literal(b"\n\0")),
        );
        // round up before conversion to integer.
        next_iters
    }

    pub unsafe fn should_report_iteration_results(&self, i: Ptr<IterationResults>) -> bool {
        // Determine if this run should be reported;
        // Either it has run for a sufficient amount of time
        // or because an error was reported.
        // Too many iterations already.
        // The elapsed time is large enough.
        // CPU time is specified but the elapsed real time greatly exceeds
        // the minimum time.
        // Note that user provided timers are except from this test.
        !matches!(i.results.skipped, Skipped::NotSkipped)
            || *FLAGS_BENCHMARK_DRY_RUN.p()
            || i.iters >= MAX_ITERATIONS
            || i.seconds >= self.get_min_time_to_apply()
            || (i.results.real_time_used >= 5.0 * self.get_min_time_to_apply() && !self.b.use_manual_time())
    }

    pub unsafe fn get_min_time_to_apply(&self) -> f64 {
        // In order to reuse functionality to run and measure benchmarks for running
        // a warmup phase of the benchmark, we need a way of telling whether to apply
        // min_time or min_warmup_time. This function will figure out if we are in the
        // warmup phase and therefore need to apply min_warmup_time or if we already
        // in the benchmarking phase and min_time needs to be applied.
        if self.warmup_done { self.min_time } else { self.min_warmup_time }
    }

    pub unsafe fn finish_warm_up(&self, i: Ptr<isize>) {
        self.m().warmup_done = true;
        self.m().iters = *i;
    }

    pub unsafe fn run_warm_up(&self) {
        // Use the same mechanisms for warming up the benchmark as used for actually
        // running and measuring the benchmark.
        rt::object!(i_warmup = IterationResults::construct());
        // Dont use the iterations determined in the warmup phase for the actual
        // measured benchmark phase. While this may be a good starting point for the
        // benchmark and it would therefore get rid of the need to figure out how many
        // iterations are needed if min_time is set again, this may also be a complete
        // wrong guess since the warmup loops might be considerably slower (e.g
        // because of caching effects).
        let i_backup = self.iters;
        loop {
            self.b.setup();
            {
                rt::object!(IterationResults, t = self.do_n_iterations());
                i_warmup.assign_move(t);
            }
            self.b.teardown();
            let finish = self.should_report_iteration_results(i_warmup);
            if finish {
                self.finish_warm_up(i_backup.p());
                break;
            }
            // Although we are running "only" a warmup phase where running enough
            // iterations at once without measuring time isn't as important as it is for
            // the benchmarking phase, we still do it the same way as otherwise it is
            // very confusing for the user to know how to choose a proper value for
            // min_warmup_time if a different approach on running it is used.
            self.m().iters = self.predict_num_iters_needed(i_warmup);
        }
    }

    pub unsafe fn run_memory_manager(&self, memory_iterations: isize) -> MemoryManagerResult {
        rt::scoped!(unique_ptr<ThreadManager, default_delete<ThreadManager>>, manager = unique_ptr::<ThreadManager, default_delete<ThreadManager>>::new());
        manager.reset::<(), (), (), ()>({
            let p = rt::operator_new(size_of::<ThreadManager>()).cast::<ThreadManager>();
            p.construct(1);
            p
        });
        self.b.setup();
        (*MEMORY_MANAGER.p()).start();
        run_in_thread(
            self.b,
            memory_iterations,
            0,
            manager.get(),
            self.perf_counters_measurement_ptr,
            /* profiler_manager= */ Ptr::null(),
        );
        let mut memory_result = MemoryManagerResult::new();
        (*MEMORY_MANAGER.p()).stop(memory_result.p());
        manager.reset::<(), (), (), ()>(Ptr::null());
        self.b.teardown();
        memory_result.memory_iterations = memory_iterations;
        memory_result
    }

    pub unsafe fn run_profiler_manager(&self, profile_iterations: isize) {
        rt::scoped!(unique_ptr<ThreadManager, default_delete<ThreadManager>>, manager = unique_ptr::<ThreadManager, default_delete<ThreadManager>>::new());
        manager.reset::<(), (), (), ()>({
            let p = rt::operator_new(size_of::<ThreadManager>()).cast::<ThreadManager>();
            p.construct(1);
            p
        });
        self.b.setup();
        run_in_thread(
            self.b,
            profile_iterations,
            0,
            manager.get(),
            /* perf_counters_measurement_ptr= */ Ptr::null(),
            /* profiler_manager= */ *PROFILER_MANAGER.p(),
        );
        manager.reset::<(), (), (), ()>(Ptr::null());
        self.b.teardown();
    }

    pub unsafe fn do_one_repetition(&self) {
        let is_the_first_repetition = self.num_repetitions_done == 0;
        // In case a warmup phase is requested by the benchmark, run it now.
        // After running the warmup phase the BenchmarkRunner should be in a state as
        // this warmup never happened except the fact that warmup_done is set. Every
        // other manipulation of the BenchmarkRunner instance would be a bug! Please
        // fix it.
        if !self.warmup_done {
            self.run_warm_up();
        }
        rt::object!(i = IterationResults::construct());
        // We *may* be gradually increasing the length (iteration count)
        // of the benchmark until we decide the results are significant.
        // And once we do, we report those last results and exit.
        // Please do note that the if there are repetitions, the iteration count
        // is *only* calculated for the *first* repetition, and other repetitions
        // simply use that precomputed iteration count.
        loop {
            self.b.setup();
            {
                rt::object!(IterationResults, t = self.do_n_iterations());
                i.assign_move(t);
            }
            self.b.teardown();
            // Do we consider the results to be significant?
            // If we are doing repetitions, and the first repetition was already done,
            // it has calculated the correct iteration time, so we have run that very
            // iteration count just now. No need to calculate anything. Just report.
            // Else, the normal rules apply.
            let results_are_significant = !is_the_first_repetition
                || self.has_explicit_iteration_count
                || self.should_report_iteration_results(i);
            // Good, let's report them!
            if results_are_significant {
                break;
            }
            // Nope, bad iteration. Let's re-estimate the hopefully-sufficient
            // iteration count, and run the benchmark again...

            self.m().iters = self.predict_num_iters_needed(i);
        }
        // Produce memory measurements if requested.
        let mut memory_result = MemoryManagerResult::new();
        let mut memory_iterations: isize = 0;
        if !(*MEMORY_MANAGER.p()).is_null() {
            // Only run a few iterations to reduce the impact of one-time
            // allocations in benchmarks that are not properly managed.
            memory_iterations = self.iters.min(16);
            memory_result = self.run_memory_manager(memory_iterations);
        }
        if !(*PROFILER_MANAGER.p()).is_null() {
            // We want to externally profile the benchmark for the same number of
            // iterations because, for example, if we're tracing the benchmark then we
            // want trace data to reasonably match PMU data.
            self.run_profiler_manager(self.iters);
        }
        // Ok, now actually report.
        rt::object!(
            BenchmarkReporterRun,
            report = create_run_report(
                self.b,
                i.results.p(),
                memory_iterations,
                memory_result.p(),
                i.seconds,
                self.num_repetitions_done as isize,
                self.repeats as isize
            )
        );
        if !self.reports_for_family.is_null() {
            self.reports_for_family.m().num_runs_done = self.reports_for_family.num_runs_done.wrapping_add(1);
            if matches!(report.skipped, Skipped::NotSkipped) {
                self.reports_for_family.runs.push_back_copy_2(report);
            }
        }
        self.run_results.non_aggregates.push_back_copy_2(report);
        self.m().num_repetitions_done = self.num_repetitions_done.wrapping_add(1);
    }

    pub unsafe fn get_results(&self) -> Ptr<RunResults> {
        // Calculate additional statistics over the repetitions of this instance.
        {
            rt::object!(vector<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>, t = compute_stats(self.run_results.non_aggregates.p()));
            self.run_results.aggregates_only.assign_move_move(t);
        }
        self.run_results.p()
    }
}
