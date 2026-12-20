// From third_party/google_benchmark_chrome/src/src/benchmark_api_internal.cc, third_party/google_benchmark_chrome/src/src/benchmark_api_internal.h

use crate::include::v8_maybe::Destroy;
use crate::lib::functional::{__policy_storage, eq, function, function_14};
use crate::lib::map::UserCounters;
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::src::heap::memory_pool::ConstructMove;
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

/// Information kept per benchmark we may want to run
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BenchmarkInstance {
    pub name: BenchmarkName,
    pub benchmark: *mut Benchmark,
    pub family_index: i32,
    pub per_family_instance_index: i32,
    pub aggregation_report_mode: AggregationReportMode,
    pub args: *const vector<isize, allocator<isize>>,
    pub time_unit: TimeUnit,
    pub measure_process_cpu_time: bool,
    pub use_real_time: bool,
    pub use_manual_time: bool,
    pub complexity: BigO,
    pub complexity_lambda: Option<unsafe fn(isize) -> f64>,
    pub counters: UserCounters,
    pub statistics: *const vector<Statistics, allocator<Statistics>>,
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
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        BenchmarkName::construct_move(&raw mut (*this).name, &raw mut (*other).name);
        (*this).benchmark = (*other).benchmark;
        (*this).family_index = (*other).family_index;
        (*this).per_family_instance_index = (*other).per_family_instance_index;
        (*this).aggregation_report_mode = (*other).aggregation_report_mode;
        (*this).args = (*other).args;
        (*this).time_unit = (*other).time_unit;
        (*this).measure_process_cpu_time = (*other).measure_process_cpu_time;
        (*this).use_real_time = (*other).use_real_time;
        (*this).use_manual_time = (*other).use_manual_time;
        (*this).complexity = (*other).complexity;
        (*this).complexity_lambda = (*other).complexity_lambda;
        UserCounters::construct_move(&raw mut (*this).counters, &raw mut (*other).counters);
        (*this).statistics = (*other).statistics;
        (*this).repetitions = (*other).repetitions;
        (*this).min_time = (*other).min_time;
        (*this).min_warmup_time = (*other).min_warmup_time;
        (*this).iterations = (*other).iterations;
        (*this).threads = (*other).threads;
        (*this).setup = function::<*const __policy_storage, *const State>::new_move(&raw mut (*other).setup);
        (*this).teardown = function::<*const __policy_storage, *const State>::new_move(&raw mut (*other).teardown);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        function::<*const __policy_storage, *const State>::destroy(&raw mut (*this).teardown);
        function::<*const __policy_storage, *const State>::destroy(&raw mut (*this).setup);
        UserCounters::destroy_3(&raw mut (*this).counters);
        BenchmarkName::destroy(&raw mut (*this).name);
    }
}

rt::forward!(BenchmarkInstance as ConstructMove<*mut BenchmarkInstance, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = Self::construct_move);
rt::forward!(BenchmarkInstance as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl BenchmarkInstance {
    #[inline]
    pub unsafe fn name(this: *const Self) -> *const BenchmarkName { &raw const (*this).name }

    #[inline]
    pub unsafe fn family_index(this: *const Self) -> i32 { (*this).family_index }

    #[inline]
    pub unsafe fn per_family_instance_index(this: *const Self) -> i32 { (*this).per_family_instance_index }

    #[inline]
    pub unsafe fn aggregation_report_mode(this: *const Self) -> AggregationReportMode {
        (*this).aggregation_report_mode
    }

    #[inline]
    pub unsafe fn time_unit(this: *const Self) -> TimeUnit { (*this).time_unit }

    #[inline]
    pub unsafe fn measure_process_cpu_time(this: *const Self) -> bool { (*this).measure_process_cpu_time }

    #[inline]
    pub unsafe fn use_real_time(this: *const Self) -> bool { (*this).use_real_time }

    #[inline]
    pub unsafe fn use_manual_time(this: *const Self) -> bool { (*this).use_manual_time }

    #[inline]
    pub unsafe fn complexity(this: *const Self) -> BigO { (*this).complexity }

    #[inline]
    pub unsafe fn complexity_lambda(this: *const Self) -> Option<unsafe fn(isize) -> f64> { (*this).complexity_lambda }

    #[inline]
    pub unsafe fn statistics(this: *const Self) -> *const vector<Statistics, allocator<Statistics>> {
        (*this).statistics
    }

    #[inline]
    pub unsafe fn repetitions(this: *const Self) -> i32 { (*this).repetitions }

    #[inline]
    pub unsafe fn min_time(this: *const Self) -> f64 { (*this).min_time }

    #[inline]
    pub unsafe fn min_warmup_time(this: *const Self) -> f64 { (*this).min_warmup_time }

    #[inline]
    pub unsafe fn iterations(this: *const Self) -> isize { (*this).iterations }

    #[inline]
    pub unsafe fn threads(this: *const Self) -> i32 { (*this).threads }

    #[inline]
    pub unsafe fn get_user_thread_runner_factory(this: *const Self) -> *const function_14 {
        &raw const (*(*this).benchmark).threadrunner
    }
}

impl rt::Destroy for BenchmarkInstance {
    #[inline(always)]
    unsafe fn destroy(this: *mut BenchmarkInstance) { BenchmarkInstance::destroy(this) }
}

impl BenchmarkInstance {
    pub unsafe fn construct(
        this: *mut Self,
        benchmark: *mut Benchmark,
        family_idx: i32,
        per_family_instance_idx: i32,
        args: *const vector<isize, allocator<isize>>,
        thread_count: i32,
    ) {
        BenchmarkName::construct(&raw mut (*this).name);
        (*this).benchmark = benchmark;
        (*this).family_index = family_idx;
        (*this).per_family_instance_index = per_family_instance_idx;
        (*this).aggregation_report_mode = (*(*this).benchmark).aggregation_report_mode;
        (*this).args = args;
        (*this).time_unit = Benchmark::get_time_unit((*this).benchmark);
        (*this).measure_process_cpu_time = (*(*this).benchmark).measure_process_cpu_time;
        (*this).use_real_time = (*(*this).benchmark).use_real_time;
        (*this).use_manual_time = (*(*this).benchmark).use_manual_time;
        (*this).complexity = (*(*this).benchmark).complexity;
        (*this).complexity_lambda = (*(*this).benchmark).complexity_lambda;
        UserCounters::construct(&raw mut (*this).counters);
        (*this).statistics = &raw const (*(*this).benchmark).statistics;
        (*this).repetitions = (*(*this).benchmark).repetitions;
        (*this).min_time = (*(*this).benchmark).min_time;
        (*this).min_warmup_time = (*(*this).benchmark).min_warmup_time;
        (*this).iterations = (*(*this).benchmark).iterations;
        (*this).threads = thread_count;
        (*this).setup =
            function::<*const __policy_storage, *const State>::new_copy(&raw const (*(*this).benchmark).setup);
        (*this).teardown =
            function::<*const __policy_storage, *const State>::new_copy(&raw const (*(*this).benchmark).teardown);
        string::assign_str_str_2(&raw mut (*this).name.function_name, &raw const (*(*this).benchmark).name);
        let mut arg_i: usize = 0;
        for arg in rt::each(
            vector::<isize, allocator<isize>>::begin(args).__i,
            vector::<isize, allocator<isize>>::end(args).__i,
        ) {
            if !string::empty(&raw const (*this).name.args) {
                string::add_assign_i8(&raw mut (*this).name.args, b'/' as i8);
            }
            if arg_i < vector::<string, allocator<string>>::size(&raw const (*benchmark).arg_names) {
                let arg_name =
                    vector::<string, allocator<string>>::index_mut(&raw mut (*(*this).benchmark).arg_names, arg_i)
                        as *const string;
                if !string::empty(arg_name) {
                    {
                        rt::temp!(t, string);
                        str_format(t.p(), c"%s:".as_ptr(), rt::va!(string::c_str(arg_name)));
                        string::add_assign(&raw mut (*this).name.args, t.live());
                    }
                }
            }
            {
                rt::temp!(t, string);
                str_format(t.p(), c"%ld".as_ptr(), rt::va!(*arg));
                string::add_assign(&raw mut (*this).name.args, t.live());
            }
            arg_i = arg_i.wrapping_add(1);
        }
        if !is_zero((*benchmark).min_time) {
            {
                rt::temp!(t, string);
                str_format(t.p(), c"min_time:%0.3f".as_ptr(), rt::va!((*(*this).benchmark).min_time));
                string::assign_move(&raw mut (*this).name.min_time, t.live());
            }
        }
        if !is_zero((*benchmark).min_warmup_time) {
            {
                rt::temp!(t, string);
                str_format(t.p(), c"min_warmup_time:%0.3f".as_ptr(), rt::va!((*(*this).benchmark).min_warmup_time));
                string::assign_move(&raw mut (*this).name.min_warmup_time, t.live());
            }
        }
        if (*(*this).benchmark).iterations != 0 {
            {
                rt::temp!(t, string);
                str_format(t.p(), c"iterations:%lu".as_ptr(), rt::va!((*(*this).benchmark).iterations as usize));
                string::assign_move(&raw mut (*this).name.iterations, t.live());
            }
        }
        if (*(*this).benchmark).repetitions != 0 {
            {
                rt::temp!(t, string);
                str_format(t.p(), c"repeats:%d".as_ptr(), rt::va!((*(*this).benchmark).repetitions));
                string::assign_move(&raw mut (*this).name.repetitions, t.live());
            }
        }
        if (*(*this).benchmark).measure_process_cpu_time {
            string::assign_str_2(&raw mut (*this).name.time_type, c"process_time".as_ptr());
        }
        if (*(*this).benchmark).use_manual_time {
            if !string::empty(&raw const (*this).name.time_type) {
                string::add_assign_i8(&raw mut (*this).name.time_type, b'/' as i8);
            }
            string::add_assign_2(&raw mut (*this).name.time_type, c"manual_time".as_ptr());
        } else if (*(*this).benchmark).use_real_time {
            if !string::empty(&raw const (*this).name.time_type) {
                string::add_assign_i8(&raw mut (*this).name.time_type, b'/' as i8);
            }
            string::add_assign_2(&raw mut (*this).name.time_type, c"real_time".as_ptr());
        }
        if !vector::<i32, allocator<i32>>::empty(&raw const (*(*this).benchmark).thread_counts) {
            {
                rt::temp!(t, string);
                str_format(t.p(), c"threads:%d".as_ptr(), rt::va!((*this).threads));
                string::assign_move(&raw mut (*this).name.threads, t.live());
            }
        }
    }

    pub unsafe fn run(
        ret: *mut State,
        this: *const Self,
        iters: isize,
        thread_id: i32,
        timer: *mut ThreadTimer,
        manager: *mut ThreadManager,
        perf_counters_measurement: *mut PerfCountersMeasurement,
        profiler_manager: *mut ProfilerManager,
    ) {
        State::construct(
            ret,
            &mut rt::scoped(string::new_copy(&raw const (*this).name.function_name)).0,
            iters,
            (*this).args,
            thread_id,
            (*this).threads,
            timer,
            manager,
            perf_counters_measurement,
            profiler_manager,
        );
        let _st = rt::guard(ret);
        Benchmark::run((*this).benchmark, ret);
        core::mem::forget(_st);
    }

    pub unsafe fn setup(this: *const Self) {
        if !eq::<function<*const __policy_storage, *const State>>(
            &raw const (*this).setup,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            rt::object!(
                st = State::construct(
                    &mut rt::scoped(string::new_copy(&raw const (*this).name.function_name)).0,
                    /* iters */ 1,
                    (*this).args,
                    /* thread_id */ 0,
                    (*this).threads,
                    std::ptr::null_mut::<ThreadTimer>(),
                    std::ptr::null_mut::<ThreadManager>(),
                    std::ptr::null_mut::<PerfCountersMeasurement>(),
                    std::ptr::null_mut::<ProfilerManager>()
                )
            );
            function::<*const __policy_storage, *const State>::call_2(&raw const (*this).setup, st);
        }
    }

    pub unsafe fn teardown(this: *const Self) {
        if !eq::<function<*const __policy_storage, *const State>>(
            &raw const (*this).teardown,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            rt::object!(
                st = State::construct(
                    &mut rt::scoped(string::new_copy(&raw const (*this).name.function_name)).0,
                    /* iters */ 1,
                    (*this).args,
                    /* thread_id */ 0,
                    (*this).threads,
                    std::ptr::null_mut::<ThreadTimer>(),
                    std::ptr::null_mut::<ThreadManager>(),
                    std::ptr::null_mut::<PerfCountersMeasurement>(),
                    std::ptr::null_mut::<ProfilerManager>()
                )
            );
            function::<*const __policy_storage, *const State>::call_2(&raw const (*this).teardown, st);
        }
    }
}
