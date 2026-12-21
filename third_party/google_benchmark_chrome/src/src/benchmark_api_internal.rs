// From third_party/google_benchmark_chrome/src/src/benchmark_api_internal.cc, third_party/google_benchmark_chrome/src/src/benchmark_api_internal.h

use crate::lib::functional::{__policy_storage, eq, function, function_14};
use crate::lib::map::UserCounters;
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::benchmark_api::Benchmark;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::managers::ProfilerManager;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::BenchmarkName;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::state::State;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::{
    AggregationReportMode, BigO, Statistics,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::types::TimeUnit;
use crate::third_party::google_benchmark_chrome::src::src::benchmark::is_zero;
use crate::third_party::google_benchmark_chrome::src::src::perf_counters::PerfCountersMeasurement;
use crate::third_party::google_benchmark_chrome::src::src::string_util::str_format;
use crate::third_party::google_benchmark_chrome::src::src::thread_manager::ThreadManager;
use crate::third_party::google_benchmark_chrome::src::src::thread_timer::ThreadTimer;
use rt::{Place as _, Ptr, Text as _};

/// Information kept per benchmark we may want to run
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BenchmarkInstance {
    pub name: BenchmarkName,
    pub benchmark: Ptr<Benchmark>,
    pub family_index: i32,
    pub per_family_instance_index: i32,
    pub aggregation_report_mode: AggregationReportMode,
    pub args: Ptr<vector<isize, allocator<isize>>>,
    pub time_unit: TimeUnit,
    pub measure_process_cpu_time: bool,
    pub use_real_time: bool,
    pub use_manual_time: bool,
    pub complexity: BigO,
    pub complexity_lambda: Option<unsafe fn(isize) -> f64>,
    pub counters: UserCounters,
    pub statistics: Ptr<vector<Statistics, allocator<Statistics>>>,
    pub repetitions: i32,
    pub min_time: f64,
    pub min_warmup_time: f64,
    pub iterations: isize,
    /// Number of concurrent threads to us
    pub threads: i32,
    pub setup: function<*const __policy_storage, *const State>,
    pub teardown: function<*const __policy_storage, *const State>,
}

impl BenchmarkInstance {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.name.construct_move(other.name.p());
        self.m().benchmark = other.benchmark;
        self.m().family_index = other.family_index;
        self.m().per_family_instance_index = other.per_family_instance_index;
        self.m().aggregation_report_mode = other.aggregation_report_mode;
        self.m().args = other.args;
        self.m().time_unit = other.time_unit;
        self.m().measure_process_cpu_time = other.measure_process_cpu_time;
        self.m().use_real_time = other.use_real_time;
        self.m().use_manual_time = other.use_manual_time;
        self.m().complexity = other.complexity;
        self.m().complexity_lambda = other.complexity_lambda;
        self.counters.construct_move(other.counters.p());
        self.m().statistics = other.statistics;
        self.m().repetitions = other.repetitions;
        self.m().min_time = other.min_time;
        self.m().min_warmup_time = other.min_warmup_time;
        self.m().iterations = other.iterations;
        self.m().threads = other.threads;
        self.m().setup = function::new_move(other.setup.p());
        self.m().teardown = function::new_move(other.teardown.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.teardown.destroy();
        self.setup.destroy();
        self.counters.destroy();
        self.name.destroy();
    }

    #[inline]
    pub unsafe fn name(&self) -> Ptr<BenchmarkName> { self.name.p() }

    #[inline]
    pub unsafe fn family_index(&self) -> i32 { self.family_index }

    #[inline]
    pub unsafe fn per_family_instance_index(&self) -> i32 { self.per_family_instance_index }

    #[inline]
    pub unsafe fn aggregation_report_mode(&self) -> AggregationReportMode { self.aggregation_report_mode }

    #[inline]
    pub unsafe fn time_unit(&self) -> TimeUnit { self.time_unit }

    #[inline]
    pub unsafe fn measure_process_cpu_time(&self) -> bool { self.measure_process_cpu_time }

    #[inline]
    pub unsafe fn use_real_time(&self) -> bool { self.use_real_time }

    #[inline]
    pub unsafe fn use_manual_time(&self) -> bool { self.use_manual_time }

    #[inline]
    pub unsafe fn complexity(&self) -> BigO { self.complexity }

    #[inline]
    pub unsafe fn complexity_lambda(&self) -> Option<unsafe fn(isize) -> f64> { self.complexity_lambda }

    #[inline]
    pub unsafe fn statistics(&self) -> Ptr<vector<Statistics, allocator<Statistics>>> { self.statistics }

    #[inline]
    pub unsafe fn repetitions(&self) -> i32 { self.repetitions }

    #[inline]
    pub unsafe fn min_time(&self) -> f64 { self.min_time }

    #[inline]
    pub unsafe fn min_warmup_time(&self) -> f64 { self.min_warmup_time }

    #[inline]
    pub unsafe fn iterations(&self) -> isize { self.iterations }

    #[inline]
    pub unsafe fn threads(&self) -> i32 { self.threads }

    #[inline]
    pub unsafe fn get_user_thread_runner_factory(&self) -> Ptr<function_14> { self.benchmark.threadrunner.p() }
}

impl rt::Destroy for BenchmarkInstance {
    #[inline(always)]
    unsafe fn destroy(this: *mut BenchmarkInstance) { BenchmarkInstance::destroy(&*this) }
}

impl BenchmarkInstance {
    pub unsafe fn construct(
        &self,
        benchmark: Ptr<Benchmark>,
        family_idx: i32,
        per_family_instance_idx: i32,
        args: Ptr<vector<isize, allocator<isize>>>,
        thread_count: i32,
    ) {
        self.name.construct();
        self.m().benchmark = benchmark;
        self.m().family_index = family_idx;
        self.m().per_family_instance_index = per_family_instance_idx;
        self.m().aggregation_report_mode = self.benchmark.aggregation_report_mode;
        self.m().args = args;
        self.m().time_unit = self.benchmark.get_time_unit();
        self.m().measure_process_cpu_time = self.benchmark.measure_process_cpu_time;
        self.m().use_real_time = self.benchmark.use_real_time;
        self.m().use_manual_time = self.benchmark.use_manual_time;
        self.m().complexity = self.benchmark.complexity;
        self.m().complexity_lambda = self.benchmark.complexity_lambda;
        self.counters.construct();
        self.m().statistics = self.benchmark.statistics.p();
        self.m().repetitions = self.benchmark.repetitions;
        self.m().min_time = self.benchmark.min_time;
        self.m().min_warmup_time = self.benchmark.min_warmup_time;
        self.m().iterations = self.benchmark.iterations;
        self.m().threads = thread_count;
        self.m().setup = function::new_copy(self.benchmark.setup.p());
        self.m().teardown = function::new_copy(self.benchmark.teardown.p());
        self.name.function_name.assign_str_str_2(self.benchmark.name.p());
        let mut arg_i: usize = 0;
        for arg in rt::each(args.begin().__i, args.end().__i) {
            if !self.name.args.empty() {
                self.name.args.add_assign_i8(b'/' as i8);
            }
            if arg_i < benchmark.arg_names.size() {
                let arg_name = self.benchmark.arg_names.index_mut(arg_i);
                if !arg_name.empty() {
                    rt::object!(string, t = str_format(c"%s:".p(), rt::va!(arg_name.c_str())));
                    self.name.args.add_assign(t);
                }
            }
            {
                rt::object!(string, t = str_format(c"%ld".p(), rt::va!(*arg)));
                self.name.args.add_assign(t);
            }
            arg_i = arg_i.wrapping_add(1);
        }
        if !is_zero(benchmark.min_time) {
            rt::object!(string, t = str_format(c"min_time:%0.3f".p(), rt::va!(self.benchmark.min_time)));
            self.name.min_time.assign_move(t);
        }
        if !is_zero(benchmark.min_warmup_time) {
            rt::object!(string, t = str_format(c"min_warmup_time:%0.3f".p(), rt::va!(self.benchmark.min_warmup_time)));
            self.name.min_warmup_time.assign_move(t);
        }
        if self.benchmark.iterations != 0 {
            rt::object!(string, t = str_format(c"iterations:%lu".p(), rt::va!(self.benchmark.iterations as usize)));
            self.name.iterations.assign_move(t);
        }
        if self.benchmark.repetitions != 0 {
            rt::object!(string, t = str_format(c"repeats:%d".p(), rt::va!(self.benchmark.repetitions)));
            self.name.repetitions.assign_move(t);
        }
        if self.benchmark.measure_process_cpu_time {
            self.name.time_type.assign_str_2(c"process_time".p());
        }
        if self.benchmark.use_manual_time {
            if !self.name.time_type.empty() {
                self.name.time_type.add_assign_i8(b'/' as i8);
            }
            self.name.time_type.add_assign_2(c"manual_time".p());
        } else if self.benchmark.use_real_time {
            if !self.name.time_type.empty() {
                self.name.time_type.add_assign_i8(b'/' as i8);
            }
            self.name.time_type.add_assign_2(c"real_time".p());
        }
        if !self.benchmark.thread_counts.empty() {
            rt::object!(string, t = str_format(c"threads:%d".p(), rt::va!(self.threads)));
            self.name.threads.assign_move(t);
        }
    }

    pub unsafe fn run(
        &self,
        ret: Ptr<State>,
        iters: isize,
        thread_id: i32,
        timer: Ptr<ThreadTimer>,
        manager: Ptr<ThreadManager>,
        perf_counters_measurement: Ptr<PerfCountersMeasurement>,
        profiler_manager: Ptr<ProfilerManager>,
    ) {
        ret.construct(
            Ptr::to(&mut rt::scoped(string::new_copy(self.name.function_name.p())).0),
            iters,
            self.args,
            thread_id,
            self.threads,
            timer,
            manager,
            perf_counters_measurement,
            profiler_manager,
        );
        let _st = rt::guard(ret);
        self.benchmark.run(ret);
        core::mem::forget(_st);
    }

    pub unsafe fn setup(&self) {
        if !eq(self.setup.p(), Ptr::null()) {
            rt::object!(
                st = State::construct(
                    Ptr::to(&mut rt::scoped(string::new_copy(self.name.function_name.p())).0),
                    /* iters */ 1,
                    self.args,
                    /* thread_id */ 0,
                    self.threads,
                    Ptr::null(),
                    Ptr::null(),
                    Ptr::null(),
                    Ptr::null()
                )
            );
            self.setup.call(st);
        }
    }

    pub unsafe fn teardown(&self) {
        if !eq(self.teardown.p(), Ptr::null()) {
            rt::object!(
                st = State::construct(
                    Ptr::to(&mut rt::scoped(string::new_copy(self.name.function_name.p())).0),
                    /* iters */ 1,
                    self.args,
                    /* thread_id */ 0,
                    self.threads,
                    Ptr::null(),
                    Ptr::null(),
                    Ptr::null(),
                    Ptr::null()
                )
            );
            self.teardown.call(st);
        }
    }
}
