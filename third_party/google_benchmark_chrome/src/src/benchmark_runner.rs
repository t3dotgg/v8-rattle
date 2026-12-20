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
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__thread::thread::thread;
use crate::lib::string::string;
use crate::src::copies::lib::__vector::vector::vector_thread;
use crate::test_::benchmarks::cpp::copies::lib::__functional::function::{__Cr_function_fn_25211, __Cr_function_fn_2f4cc};
use crate::test_::benchmarks::cpp::copies::lib::__memory::unique_ptr::{
    make_unique_ThreadRunnerDefault_i32_ref_0, unique_ptr_ThreadManager, unique_ptr_ThreadRunnerBase,
};
use crate::test_::benchmarks::cpp::copies::lib::__vector::vector::vector_Run;
use crate::test_::benchmarks::cpp::copies::lib::map::UserCounters;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::benchmark_api::{
    ThreadRunnerBase, kDefaultMinTimeStr,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::managers::{
    MemoryManager, MemoryManager_Result_, MemoryManager_vtable, ProfilerManager,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::{
    BenchmarkName, BenchmarkReporter_PerFamilyRunReports, BenchmarkReporter_Run,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::state::State;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::{
    ARM_DisplayReportAggregatesOnly, ARM_FileReportAggregatesOnly, ARM_Unspecified,
};
use crate::third_party::google_benchmark_chrome::src::src::benchmark::{
    FLAGS_benchmark_display_aggregates_only, FLAGS_benchmark_dry_run, FLAGS_benchmark_min_time,
    FLAGS_benchmark_min_warmup_time, FLAGS_benchmark_repetitions, FLAGS_benchmark_report_aggregates_only, IsZero,
};
use crate::third_party::google_benchmark_chrome::src::src::benchmark_api_internal::BenchmarkInstance;
use crate::third_party::google_benchmark_chrome::src::src::counter::{Finish_UserCounters_ptr, Increment};
use crate::third_party::google_benchmark_chrome::src::src::log::{
    GetLogInstanceForLevel, GetNullLogInstance, internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_2288c,
    internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_31e6a,
    internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_3fb90,
    internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_45719,
    internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_47801,
    internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_4ebe2,
    internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_7df6b,
    internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_80695,
    internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_847c1,
    internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_b3a96,
    internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_b9289,
    internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_dd041,
    internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_ef8e4, op_shl_f64, op_shl_i32, op_shl_isize, op_shl_string,
};
use crate::third_party::google_benchmark_chrome::src::src::mutex::MutexLock;
use crate::third_party::google_benchmark_chrome::src::src::perf_counters::PerfCountersMeasurement;
use crate::third_party::google_benchmark_chrome::src::src::statistics::ComputeStats;
use crate::third_party::google_benchmark_chrome::src::src::thread_manager::{ThreadManager, ThreadManager_Result_};
use crate::third_party::google_benchmark_chrome::src::src::thread_timer::ThreadTimer;

pub static memory_manager: rt::Global<*mut MemoryManager> = rt::Global::new(std::ptr::null_mut::<MemoryManager>());

pub static profiler_manager: rt::Global<*mut ProfilerManager> =
    rt::Global::new(std::ptr::null_mut::<ProfilerManager>());

pub const kMaxIterations: isize = 1000000000000;

pub static kDefaultMinTime: rt::Late<f64> = rt::Late::zeroed();

pub unsafe fn start_kDefaultMinTime() {
    *kDefaultMinTime.start() = strtod(kDefaultMinTimeStr.p() as *const i8, std::ptr::null_mut::<*mut i8>());
}

pub unsafe fn CreateRunReport(
    ret: *mut BenchmarkReporter_Run,
    b: *const BenchmarkInstance,
    results: *const ThreadManager_Result_,
    memory_iterations: isize,
    memory_result: *const MemoryManager_Result_,
    seconds: f64,
    repetition_index: isize,
    repeats: isize,
) {
    // Create report about this benchmark run.
    BenchmarkReporter_Run::ctor(ret);
    let _report = rt::guard(ret);
    BenchmarkName::benchmark_op_assign_BenchmarkName_ref_a7314(&raw mut (*ret).run_name, BenchmarkInstance::name(b));
    (*ret).family_index = BenchmarkInstance::family_index(b) as isize;
    (*ret).per_family_instance_index = BenchmarkInstance::per_family_instance_index(b) as isize;
    (*ret).skipped = (*results).skipped_;
    string::__Cr_op_assign_string_ref_d0e05(&raw mut (*ret).skip_message, &raw const (*results).skip_message_);
    string::__Cr_op_assign_string_ref_d0e05(&raw mut (*ret).report_label, &raw const (*results).report_label_);
    // This is the total iterations across all threads.
    (*ret).iterations = (*results).iterations;
    (*ret).time_unit = BenchmarkInstance::time_unit(b);
    (*ret).threads = BenchmarkInstance::threads(b) as isize;
    (*ret).repetition_index = repetition_index;
    (*ret).repetitions = repeats;
    if (*ret).skipped == 0 {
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
        UserCounters::__Cr_op_assign_UserCounters_ref_52a0f(&raw mut (*ret).counters, &raw const (*results).counters);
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
        let thread_seconds: f64 = seconds / BenchmarkInstance::threads(b) as f64;
        Finish_UserCounters_ptr(
            &raw mut (*ret).counters,
            (*results).iterations,
            thread_seconds,
            BenchmarkInstance::threads(b) as f64,
        );
    }
    _report.forget();
}

// Execute one thread of benchmark b for the specified number of iterations.
// Adds the stats collected for the thread into manager->results.
pub unsafe fn RunInThread(
    b: *const BenchmarkInstance,
    iters: isize,
    thread_id: i32,
    manager: *mut ThreadManager,
    perf_counters_measurement: *mut PerfCountersMeasurement,
    profiler_manager_: *mut ProfilerManager,
) {
    let mut timer: ThreadTimer = if BenchmarkInstance::measure_process_cpu_time(b) {
        ThreadTimer::CreateProcessCpuTime()
    } else {
        ThreadTimer::Create()
    };
    rt::large!(st, State);
    BenchmarkInstance::Run(
        st,
        b,
        iters,
        thread_id,
        &raw mut timer,
        manager,
        perf_counters_measurement,
        profiler_manager_,
    );
    let _st = rt::guard(st);
    if !(State::skipped(st) || State::iterations(st) >= (*st).max_iterations) {
        {
            rt::temp!(t_1, string);
            string::ctor_0(t_1.p(), c"The benchmark didn't run, nor was it explicitly skipped. Please call 'SkipWithXXX` in your benchmark as appropriate.".as_ptr(), rt::zeroed!(allocator_i8));
            State::SkipWithError(st, t_1.live());
        }
    }
    {
        let _l = rt::scoped(MutexLock::new(ThreadManager::GetBenchmarkMutex(manager)));
        let results: *mut ThreadManager_Result_ = &raw mut (*manager).results;
        (*results).iterations = (*results).iterations.wrapping_add(State::iterations(st));
        (*results).cpu_time_used += ThreadTimer::cpu_time_used(&raw const timer);
        (*results).real_time_used += ThreadTimer::real_time_used(&raw const timer);
        (*results).manual_time_used += ThreadTimer::manual_time_used(&raw const timer);
        (*results).complexity_n = (*results).complexity_n.wrapping_add(State::complexity_length_n(st));
        Increment(&raw mut (*results).counters, &raw const (*st).counters);
    }
    ThreadManager::NotifyThreadComplete(manager);
}

pub unsafe fn ComputeMinTime(b: *const BenchmarkInstance, iters_or_time: *const BenchTimeType) -> f64 {
    if !IsZero(BenchmarkInstance::min_time(b)) {
        return BenchmarkInstance::min_time(b);
    }
    // If the flag was used to specify number of iters, then return the default
    // min_time.
    if (*iters_or_time).tag as i32 == BenchTimeType::ITERS as i32 {
        return *kDefaultMinTime.p();
    }
    *(*iters_or_time).time()
}

pub unsafe fn ComputeIters(b: *const BenchmarkInstance, iters_or_time: *const BenchTimeType) -> isize {
    if BenchmarkInstance::iterations(b) != 0 {
        return BenchmarkInstance::iterations(b);
    }
    GetNullLogInstance();
    (*iters_or_time).iters
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadRunnerDefault {
    pub base: ThreadRunnerBase,
    pub pool: vector_thread,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadRunnerDefault_vtable {
    pub destroy: unsafe fn(*mut ThreadRunnerDefault),
    pub delete: unsafe fn(*mut ThreadRunnerDefault),
    pub RunThreads: unsafe fn(*mut ThreadRunnerDefault, *const __Cr_function_fn_25211),
}

pub static ThreadRunnerDefault_VTABLE: rt::Const<(rt::VTable<ThreadRunnerDefault_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ThreadRunnerDefault_vtable {
            destroy: ThreadRunnerDefault::dtor,
            delete: |p0| unsafe {
                ThreadRunnerDefault::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunThreads: ThreadRunnerDefault::RunThreads,
        },
    },));

impl ThreadRunnerDefault {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const ThreadRunnerDefault_VTABLE.0.0.slots as *const rt::Table;
        vector_thread::dtor(&raw mut (*this).pool);
        ThreadRunnerBase::dtor(this as *mut ThreadRunnerBase);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, num_threads: i32) {
        *(this as *mut ThreadRunnerBase) = ThreadRunnerBase::new();
        (*this).base.vptr = &raw const ThreadRunnerDefault_VTABLE.0.0.slots as *const rt::Table;
        vector_thread::ctor(&raw mut (*this).pool, num_threads.wrapping_sub(1) as usize);
    }

    #[inline]
    pub unsafe fn RunThreads(this: *mut Self, fn_: *const __Cr_function_fn_25211) {
        // Run all but one thread in separate threads
        let mut ti: usize = 0;
        while ti < vector_thread::size(&raw const (*this).pool) {
            {
                let mut t_3 = rt::room!(i32);
                rt::temp!(t_1, thread);
                thread::ctor_function_fn_ref_i32_0(t_1.p(), fn_, {
                    t_3 = ti.wrapping_add(1) as i32;
                    &raw mut t_3
                });
                let a_2 = t_1.live();
                thread::op_assign(vector_thread::op_index(&raw mut (*this).pool, ti), a_2)
            };
            ti = ti.wrapping_add(1);
        }
        // And run one thread here directly.
        // (If we were asked to run just one thread, we don't create new threads.)
        // Yes, we need to do this here *after* we start the separate threads.
        __Cr_function_fn_25211::call(fn_, 0);
        // The main thread has finished. Now let's wait for the other threads.
        for thread in
            rt::each(vector_thread::begin(&raw mut (*this).pool).__i_, vector_thread::end(&raw mut (*this).pool).__i_)
        {
            join(thread);
        }
    }
}

pub unsafe fn GetThreadRunner(
    userThreadRunnerFactory: *const __Cr_function_fn_2f4cc,
    num_threads: i32,
) -> unique_ptr_ThreadRunnerBase {
    if __Cr_function_fn_2f4cc::to_bool(userThreadRunnerFactory) {
        __Cr_function_fn_2f4cc::call(userThreadRunnerFactory, num_threads)
    } else {
        unique_ptr_ThreadRunnerBase::new_f588(&mut rt::scoped(make_unique_ThreadRunnerDefault_i32_ref_0(num_threads)).0)
    }
}

pub unsafe fn ParseBenchMinTime(value: *const string) -> BenchTimeType {
    let mut ret_ = BenchTimeType { tag: 0, iters: 0 };
    if string::empty(value) {
        ret_.tag = BenchTimeType::TIME;
        *ret_.time() = 0.0;
        return ret_;
    }
    if *string::back_const(value) as u8 == b'x' {
        let mut p_end: *mut i8 = std::ptr::null_mut::<i8>();
        *__errno_location() = 0;
        let num_iters = strtol(string::c_str(value), &raw mut p_end, 10);
        internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_80695(
            op_shl_string(
                internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_b3a96(
                    GetNullLogInstance(),
                    c"Malformed iters value passed to --benchmark_min_time: `".as_ptr() as *const [i8; 56],
                ),
                value,
            ),
            c"`. Expected --benchmark_min_time=<integer>x.".as_ptr() as *const [i8; 45],
        );
        ret_.tag = BenchTimeType::ITERS;
        ret_.iters = num_iters;
        return ret_;
    }
    let has_suffix: bool = *string::back_const(value) as u8 == b's';
    if !has_suffix {
        internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_b9289(
            internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_ef8e4(
                op_shl_i32(
                    internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_4ebe2(
                        GetLogInstanceForLevel(0),
                        c"-- LOG(".as_ptr() as *const [i8; 8],
                    ),
                    &0,
                ),
                c"): ".as_ptr() as *const [i8; 4],
            ),
            c"Value passed to --benchmark_min_time should have a suffix. Eg., `30s` for 30-seconds.".as_ptr()
                as *const [i8; 86],
        );
    }
    let mut p_end: *mut i8 = std::ptr::null_mut::<i8>();
    *__errno_location() = 0;
    let min_time = strtod(string::c_str(value), &raw mut p_end);
    internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_2288c(
        op_shl_string(
            internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_3fb90(
                GetNullLogInstance(),
                c"Malformed seconds value passed to --benchmark_min_time: `".as_ptr() as *const [i8; 58],
            ),
            value,
        ),
        c"`. Expected --benchmark_min_time=<float>x.".as_ptr() as *const [i8; 43],
    );
    ret_.tag = BenchTimeType::TIME;
    *ret_.time() = min_time;
    ret_
}

impl BenchmarkRunner {
    pub unsafe fn ctor_BenchmarkInstance_ref(
        this: *mut Self,
        b_: *const BenchmarkInstance,
        pcm_: *mut PerfCountersMeasurement,
        reports_for_family_: *mut BenchmarkReporter_PerFamilyRunReports,
    ) {
        (*this).run_results = RunResults::new();
        (*this).b = b_;
        (*this).reports_for_family = reports_for_family_;
        (*this).parsed_benchtime_flag = ParseBenchMinTime(FLAGS_benchmark_min_time.p());
        (*this).min_time = if *FLAGS_benchmark_dry_run.p() {
            0.0
        } else {
            ComputeMinTime(b_, &raw const (*this).parsed_benchtime_flag)
        };
        (*this).min_warmup_time = if *FLAGS_benchmark_dry_run.p() {
            0.0
        } else if !IsZero(BenchmarkInstance::min_time((*this).b)) && BenchmarkInstance::min_warmup_time((*this).b) > 0.0
        {
            BenchmarkInstance::min_warmup_time((*this).b)
        } else {
            *FLAGS_benchmark_min_warmup_time.p()
        };
        (*this).warmup_done = if *FLAGS_benchmark_dry_run.p() { true } else { !((*this).min_warmup_time > 0.0) };
        (*this).repeats = if *FLAGS_benchmark_dry_run.p() {
            1
        } else if BenchmarkInstance::repetitions((*this).b) != 0 {
            BenchmarkInstance::repetitions((*this).b)
        } else {
            *FLAGS_benchmark_repetitions.p()
        };
        (*this).has_explicit_iteration_count = BenchmarkInstance::iterations((*this).b) != 0
            || (*this).parsed_benchtime_flag.tag as i32 == BenchTimeType::ITERS as i32;
        (*this).num_repetitions_done = 0;
        (*this).thread_runner = GetThreadRunner(
            BenchmarkInstance::GetUserThreadRunnerFactory((*this).b),
            BenchmarkInstance::threads((*this).b),
        );
        (*this).iters = if *FLAGS_benchmark_dry_run.p() {
            1
        } else if (*this).has_explicit_iteration_count {
            ComputeIters(b_, &raw const (*this).parsed_benchtime_flag)
        } else {
            1
        };
        (*this).perf_counters_measurement_ptr = pcm_;
        (*this).run_results.display_report_aggregates_only =
            *FLAGS_benchmark_report_aggregates_only.p() || *FLAGS_benchmark_display_aggregates_only.p();
        (*this).run_results.file_report_aggregates_only = *FLAGS_benchmark_report_aggregates_only.p();
        if BenchmarkInstance::aggregation_report_mode((*this).b) != ARM_Unspecified {
            (*this).run_results.display_report_aggregates_only =
                (BenchmarkInstance::aggregation_report_mode((*this).b) & ARM_DisplayReportAggregatesOnly) != 0;
            (*this).run_results.file_report_aggregates_only =
                (BenchmarkInstance::aggregation_report_mode((*this).b) & ARM_FileReportAggregatesOnly) != 0;
            internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_47801(
                GetNullLogInstance(),
                c"Perf counters were requested but could not be set up.".as_ptr() as *const [i8; 54],
            );
        }
    }

    pub unsafe fn DoNIterations(ret: *mut BenchmarkRunner_IterationResults, this: *mut Self) {
        {
            rt::temp!(t_1, string);
            internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_31e6a(
                op_shl_isize(
                    internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_847c1(
                        op_shl_string(
                            internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_dd041(
                                internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_ef8e4(
                                    op_shl_i32(
                                        internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_4ebe2(
                                            GetLogInstanceForLevel(2),
                                            c"-- LOG(".as_ptr() as *const [i8; 8],
                                        ),
                                        &2,
                                    ),
                                    c"): ".as_ptr() as *const [i8; 4],
                                ),
                                c"Running ".as_ptr() as *const [i8; 9],
                            ),
                            {
                                BenchmarkName::str_(t_1.p(), BenchmarkInstance::name((*this).b));
                                t_1.live()
                            },
                        ),
                        c" for ".as_ptr() as *const [i8; 6],
                    ),
                    &raw const (*this).iters,
                ),
                c"\n".as_ptr() as *const [i8; 2],
            )
        };
        let mut manager = unique_ptr_ThreadManager::new_default_delete_ThreadManager_0();
        let _manager = rt::guard(&raw mut manager);
        let p_2 = rt::operator_new(size_of::<ThreadManager>()) as *mut ThreadManager;
        ThreadManager::ctor(p_2, BenchmarkInstance::threads((*this).b));
        unique_ptr_ThreadManager::reset(&raw mut manager, p_2);
        {
            rt::large_temp!(t_4, __Cr_function_fn_25211);
            let this_3 = (*this).thread_runner.op_arrow();
            ThreadRunnerDefault::RunThreads(this_3 as *mut ThreadRunnerDefault, {
                __Cr_function_fn_25211::ctor_Lambda_void(
                    t_4.p(),
                    BenchmarkRunner_DoNIterations_Lambda { this_: this, manager: &raw mut manager },
                );
                t_4.live()
            });
        }
        BenchmarkRunner_IterationResults::ctor(ret);
        let _i = rt::guard(ret);
        // Acquire the measurements/counters from the manager, UNDER THE LOCK!
        {
            let _l = rt::scoped(MutexLock::new(ThreadManager::GetBenchmarkMutex(manager.op_arrow())));
            ThreadManager_Result_::internal_op_assign_Result__ref_2160d(
                &raw mut (*ret).results,
                &raw const (*manager.op_arrow()).results,
            );
        }
        // And get rid of the manager.
        unique_ptr_ThreadManager::reset(&raw mut manager, std::ptr::null_mut::<ThreadManager>());
        internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_31e6a(
            op_shl_f64(
                internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_31e6a(
                    op_shl_f64(
                        internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_4ebe2(
                            internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_ef8e4(
                                op_shl_i32(
                                    internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_4ebe2(
                                        GetLogInstanceForLevel(2),
                                        c"-- LOG(".as_ptr() as *const [i8; 8],
                                    ),
                                    &2,
                                ),
                                c"): ".as_ptr() as *const [i8; 4],
                            ),
                            c"Ran in ".as_ptr() as *const [i8; 8],
                        ),
                        &raw const (*ret).results.cpu_time_used,
                    ),
                    c"/".as_ptr() as *const [i8; 2],
                ),
                &raw const (*ret).results.real_time_used,
            ),
            c"\n".as_ptr() as *const [i8; 2],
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
        _i.forget();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BenchmarkRunner_DoNIterations_Lambda {
    pub this_: *mut BenchmarkRunner,
    pub manager: *mut unique_ptr_ThreadManager,
}

impl BenchmarkRunner_DoNIterations_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, thread_idx: i32) {
        RunInThread(
            (*(*this).this_).b,
            (*(*this).this_).iters,
            thread_idx,
            (*(*this).manager).get(),
            (*(*this).this_).perf_counters_measurement_ptr,
            std::ptr::null_mut::<ProfilerManager>(),
        );
    }
}

impl BenchmarkRunner {
    pub unsafe fn PredictNumItersNeeded(this: *const Self, i: *const BenchmarkRunner_IterationResults) -> isize {
        // See how much iterations should be increased by.
        // Note: Avoid division by zero with max(seconds, 1ns).
        let mut multiplier: f64 = Self::GetMinTimeToApply(this) * 1.4 / rt::max((*i).seconds, 1e-9f64);
        // If our last run was at least 10% of FLAGS_benchmark_min_time then we
        // use the multiplier directly.
        // Otherwise we use at most 10 times expansion.
        // NOTE: When the last run was at least 10% of the min time the max
        // expansion should be 14x.
        let is_significant: bool = (*i).seconds / Self::GetMinTimeToApply(this) > 0.1;
        multiplier = if is_significant { multiplier } else { 10.0 };
        // So what seems to be the sufficiently-large iteration count? Round up.
        let max_next_iters =
            rt::math::llround(rt::max(multiplier * (*i).iters as f64, (*i).iters as f64 + 1.0)) as isize;
        // But we do have *some* limits though..
        let next_iters: isize = max_next_iters.min(kMaxIterations);
        internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_31e6a(
            op_shl_f64(
                internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_7df6b(
                    op_shl_isize(
                        internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_45719(
                            internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_ef8e4(
                                op_shl_i32(
                                    internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_4ebe2(
                                        GetLogInstanceForLevel(3),
                                        c"-- LOG(".as_ptr() as *const [i8; 8],
                                    ),
                                    &3,
                                ),
                                c"): ".as_ptr() as *const [i8; 4],
                            ),
                            c"Next iters: ".as_ptr() as *const [i8; 13],
                        ),
                        &raw const next_iters,
                    ),
                    c", ".as_ptr() as *const [i8; 3],
                ),
                &raw const multiplier,
            ),
            c"\n".as_ptr() as *const [i8; 2],
        );
        next_iters
    }

    pub unsafe fn ShouldReportIterationResults(this: *const Self, i: *const BenchmarkRunner_IterationResults) -> bool {
        // Determine if this run should be reported;
        // Either it has run for a sufficient amount of time
        // or because an error was reported.
        (*i).results.skipped_ != 0
            || *FLAGS_benchmark_dry_run.p()
            || (*i).iters >= kMaxIterations
            || (*i).seconds >= Self::GetMinTimeToApply(this)
            || ((*i).results.real_time_used >= 5.0 * Self::GetMinTimeToApply(this)
                && !BenchmarkInstance::use_manual_time((*this).b))
    }

    pub unsafe fn GetMinTimeToApply(this: *const Self) -> f64 {
        // In order to reuse functionality to run and measure benchmarks for running
        // a warmup phase of the benchmark, we need a way of telling whether to apply
        // min_time or min_warmup_time. This function will figure out if we are in the
        // warmup phase and therefore need to apply min_warmup_time or if we already
        // in the benchmarking phase and min_time needs to be applied.
        if (*this).warmup_done { (*this).min_time } else { (*this).min_warmup_time }
    }

    pub unsafe fn FinishWarmUp(this: *mut Self, i: *const isize) {
        (*this).warmup_done = true;
        (*this).iters = *i;
    }

    pub unsafe fn RunWarmUp(this: *mut Self) {
        // Use the same mechanisms for warming up the benchmark as used for actually
        // running and measuring the benchmark.
        rt::large!(i_warmup, BenchmarkRunner_IterationResults);
        BenchmarkRunner_IterationResults::ctor(i_warmup);
        let _i_warmup = rt::guard(i_warmup);
        // Dont use the iterations determined in the warmup phase for the actual
        // measured benchmark phase. While this may be a good starting point for the
        // benchmark and it would therefore get rid of the need to figure out how many
        // iterations are needed if min_time is set again, this may also be a complete
        // wrong guess since the warmup loops might be considerably slower (e.g
        // because of caching effects).
        let i_backup = (*this).iters;
        loop {
            BenchmarkInstance::Setup((*this).b);
            {
                rt::large_temp!(t_1, BenchmarkRunner_IterationResults);
                Self::DoNIterations(t_1.p(), this);
                BenchmarkRunner_IterationResults::op_assign(i_warmup, t_1.live())
            };
            BenchmarkInstance::Teardown((*this).b);
            let finish = Self::ShouldReportIterationResults(this, i_warmup);
            if finish {
                Self::FinishWarmUp(this, &raw const i_backup);
                break;
            }
            // Although we are running "only" a warmup phase where running enough
            // iterations at once without measuring time isn't as important as it is for
            // the benchmarking phase, we still do it the same way as otherwise it is
            // very confusing for the user to know how to choose a proper value for
            // min_warmup_time if a different approach on running it is used.
            (*this).iters = Self::PredictNumItersNeeded(this, i_warmup);
        }
    }

    pub unsafe fn RunMemoryManager(this: *mut Self, memory_iterations: isize) -> MemoryManager_Result_ {
        let mut manager = unique_ptr_ThreadManager::new_default_delete_ThreadManager_0();
        let _manager = rt::guard(&raw mut manager);
        let p_1 = rt::operator_new(size_of::<ThreadManager>()) as *mut ThreadManager;
        ThreadManager::ctor(p_1, 1);
        unique_ptr_ThreadManager::reset(&raw mut manager, p_1);
        BenchmarkInstance::Setup((*this).b);
        let this_2 = *memory_manager.p();
        ((**(this_2 as *const *const MemoryManager_vtable)).Start)(this_2);
        RunInThread(
            (*this).b,
            memory_iterations,
            0,
            manager.get(),
            (*this).perf_counters_measurement_ptr,
            std::ptr::null_mut::<ProfilerManager>(),
        );
        let mut memory_result = MemoryManager_Result_::new();
        let this_3 = *memory_manager.p();
        ((**(this_3 as *const *const MemoryManager_vtable)).Stop)(this_3, &raw mut memory_result);
        unique_ptr_ThreadManager::reset(&raw mut manager, std::ptr::null_mut::<ThreadManager>());
        BenchmarkInstance::Teardown((*this).b);
        memory_result.memory_iterations = memory_iterations;
        memory_result
    }

    pub unsafe fn RunProfilerManager(this: *mut Self, profile_iterations: isize) {
        let mut manager = unique_ptr_ThreadManager::new_default_delete_ThreadManager_0();
        let _manager = rt::guard(&raw mut manager);
        let p_1 = rt::operator_new(size_of::<ThreadManager>()) as *mut ThreadManager;
        ThreadManager::ctor(p_1, 1);
        unique_ptr_ThreadManager::reset(&raw mut manager, p_1);
        BenchmarkInstance::Setup((*this).b);
        RunInThread(
            (*this).b,
            profile_iterations,
            0,
            manager.get(),
            std::ptr::null_mut::<PerfCountersMeasurement>(),
            *profiler_manager.p(),
        );
        unique_ptr_ThreadManager::reset(&raw mut manager, std::ptr::null_mut::<ThreadManager>());
        BenchmarkInstance::Teardown((*this).b);
    }

    pub unsafe fn DoOneRepetition(this: *mut Self) {
        let is_the_first_repetition: bool = (*this).num_repetitions_done == 0;
        // In case a warmup phase is requested by the benchmark, run it now.
        // After running the warmup phase the BenchmarkRunner should be in a state as
        // this warmup never happened except the fact that warmup_done is set. Every
        // other manipulation of the BenchmarkRunner instance would be a bug! Please
        // fix it.
        if !(*this).warmup_done {
            Self::RunWarmUp(this);
        }
        rt::large!(i, BenchmarkRunner_IterationResults);
        BenchmarkRunner_IterationResults::ctor(i);
        let _i = rt::guard(i);
        // We *may* be gradually increasing the length (iteration count)
        // of the benchmark until we decide the results are significant.
        // And once we do, we report those last results and exit.
        // Please do note that the if there are repetitions, the iteration count
        // is *only* calculated for the *first* repetition, and other repetitions
        // simply use that precomputed iteration count.
        loop {
            BenchmarkInstance::Setup((*this).b);
            {
                rt::large_temp!(t_1, BenchmarkRunner_IterationResults);
                Self::DoNIterations(t_1.p(), this);
                BenchmarkRunner_IterationResults::op_assign(i, t_1.live())
            };
            BenchmarkInstance::Teardown((*this).b);
            // Do we consider the results to be significant?
            // If we are doing repetitions, and the first repetition was already done,
            // it has calculated the correct iteration time, so we have run that very
            // iteration count just now. No need to calculate anything. Just report.
            // Else, the normal rules apply.
            let results_are_significant: bool = !is_the_first_repetition
                || (*this).has_explicit_iteration_count
                || Self::ShouldReportIterationResults(this, i);
            // Good, let's report them!
            if results_are_significant {
                break;
            }
            (*this).iters = Self::PredictNumItersNeeded(this, i);
        }
        // Produce memory measurements if requested.
        let mut memory_result = MemoryManager_Result_::new();
        let mut memory_iterations: isize = 0;
        if !(*memory_manager.p()).is_null() {
            // Only run a few iterations to reduce the impact of one-time
            // allocations in benchmarks that are not properly managed.
            memory_iterations = (*this).iters.min(16);
            memory_result = Self::RunMemoryManager(this, memory_iterations);
        }
        if !(*profiler_manager.p()).is_null() {
            // We want to externally profile the benchmark for the same number of
            // iterations because, for example, if we're tracing the benchmark then we
            // want trace data to reasonably match PMU data.
            Self::RunProfilerManager(this, (*this).iters);
        }
        // Ok, now actually report.
        rt::large!(report, BenchmarkReporter_Run);
        CreateRunReport(
            report,
            (*this).b,
            &raw const (*i).results,
            memory_iterations,
            &raw const memory_result,
            (*i).seconds,
            (*this).num_repetitions_done as isize,
            (*this).repeats as isize,
        );
        let _report = rt::guard(report);
        if !(*this).reports_for_family.is_null() {
            (*(*this).reports_for_family).num_runs_done = (*(*this).reports_for_family).num_runs_done.wrapping_add(1);
            if (*report).skipped == 0 {
                vector_Run::push_back(&raw mut (*(*this).reports_for_family).Runs, report);
            }
        }
        vector_Run::push_back(&raw mut (*this).run_results.non_aggregates, report);
        (*this).num_repetitions_done = (*this).num_repetitions_done.wrapping_add(1);
    }

    pub unsafe fn GetResults(this: *mut Self) -> *mut RunResults {
        // Calculate additional statistics over the repetitions of this instance.
        {
            rt::temp!(t_1, vector_Run);
            ComputeStats(t_1.p(), &raw const (*this).run_results.non_aggregates);
            vector_Run::op_assign(&raw mut (*this).run_results.aggregates_only, t_1.live())
        };
        &raw mut (*this).run_results
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunResults {
    pub non_aggregates: vector_Run,
    pub aggregates_only: vector_Run,
    pub display_report_aggregates_only: bool,
    pub file_report_aggregates_only: bool,
}

impl rt::Destroy for RunResults {
    #[inline(always)]
    unsafe fn destroy(this: *mut RunResults) { RunResults::dtor(this) }
}

impl RunResults {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            non_aggregates: vector_Run::new(),
            aggregates_only: vector_Run::new(),
            display_report_aggregates_only: false,
            file_report_aggregates_only: false,
        }
    }

    #[inline]
    pub unsafe fn new_RunResults_ref(p1: *mut Self) -> Self {
        Self {
            non_aggregates: vector_Run::new_vector_Run_ref(&raw mut (*p1).non_aggregates),
            aggregates_only: vector_Run::new_vector_Run_ref(&raw mut (*p1).aggregates_only),
            display_report_aggregates_only: (*p1).display_report_aggregates_only,
            file_report_aggregates_only: (*p1).file_report_aggregates_only,
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_Run::dtor(&raw mut (*this).aggregates_only);
        vector_Run::dtor(&raw mut (*this).non_aggregates);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BenchTimeType {
    pub tag: BenchTimeType_Enum,
    pub iters: isize,
}

impl BenchTimeType {
    #[inline(always)]
    pub unsafe fn time(&self) -> *mut f64 { (&raw const *self as *mut u8).add(8) as *mut f64 }
}

pub type BenchTimeType_Enum = u32;
impl BenchTimeType {
    pub const UNSPECIFIED: BenchTimeType_Enum = 0;
    pub const ITERS: BenchTimeType_Enum = 1;
    pub const TIME: BenchTimeType_Enum = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BenchmarkRunner {
    pub run_results: RunResults,
    pub b: *const BenchmarkInstance,
    pub reports_for_family: *mut BenchmarkReporter_PerFamilyRunReports,
    pub parsed_benchtime_flag: BenchTimeType,
    pub min_time: f64,
    pub min_warmup_time: f64,
    pub warmup_done: bool,
    pub repeats: i32,
    pub has_explicit_iteration_count: bool,
    pub num_repetitions_done: i32,
    pub thread_runner: unique_ptr_ThreadRunnerBase,
    pub iters: isize,
    pub perf_counters_measurement_ptr: *mut PerfCountersMeasurement,
}

impl BenchmarkRunner {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        (*this).run_results = RunResults::new_RunResults_ref(&raw mut (*p1).run_results);
        (*this).b = (*p1).b;
        (*this).reports_for_family = (*p1).reports_for_family;
        (*this).parsed_benchtime_flag = (*p1).parsed_benchtime_flag;
        (*this).min_time = (*p1).min_time;
        (*this).min_warmup_time = (*p1).min_warmup_time;
        (*this).warmup_done = (*p1).warmup_done;
        (*this).repeats = (*p1).repeats;
        (*this).has_explicit_iteration_count = (*p1).has_explicit_iteration_count;
        (*this).num_repetitions_done = (*p1).num_repetitions_done;
        (*this).thread_runner = unique_ptr_ThreadRunnerBase::new(&raw mut (*p1).thread_runner);
        (*this).iters = (*p1).iters;
        (*this).perf_counters_measurement_ptr = (*p1).perf_counters_measurement_ptr;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_ThreadRunnerBase::dtor(&raw mut (*this).thread_runner);
        RunResults::dtor(&raw mut (*this).run_results);
    }

    #[inline]
    pub unsafe fn GetNumRepeats(this: *const Self) -> i32 { (*this).repeats }

    #[inline]
    pub unsafe fn HasRepeatsRemaining(this: *const Self) -> bool {
        Self::GetNumRepeats(this) != (*this).num_repetitions_done
    }

    #[inline]
    pub unsafe fn GetReportsForFamily(this: *const Self) -> *mut BenchmarkReporter_PerFamilyRunReports {
        (*this).reports_for_family
    }

    #[inline]
    pub unsafe fn GetMinTime(this: *const Self) -> f64 { (*this).min_time }

    #[inline]
    pub unsafe fn HasExplicitIters(this: *const Self) -> bool { (*this).has_explicit_iteration_count }

    #[inline]
    pub unsafe fn GetIters(this: *const Self) -> isize { (*this).iters }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BenchmarkRunner_IterationResults {
    pub results: ThreadManager_Result_,
    pub iters: isize,
    pub seconds: f64,
}

impl rt::Destroy for BenchmarkRunner_IterationResults {
    #[inline(always)]
    unsafe fn destroy(this: *mut BenchmarkRunner_IterationResults) { BenchmarkRunner_IterationResults::dtor(this) }
}

impl BenchmarkRunner_IterationResults {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { ThreadManager_Result_::ctor(&raw mut (*this).results); }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        ThreadManager_Result_::internal_op_assign_Result__ref_1c6ff(&raw mut (*this).results, &raw mut (*p1).results);
        (*this).iters = (*p1).iters;
        (*this).seconds = (*p1).seconds;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ThreadManager_Result_::dtor(&raw mut (*this).results); }
}
