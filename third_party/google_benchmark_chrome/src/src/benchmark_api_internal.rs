// From third_party/google_benchmark_chrome/src/src/benchmark_api_internal.cc, third_party/google_benchmark_chrome/src/src/benchmark_api_internal.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::lib::functional::{__policy_storage, eq, function, function_3};
use crate::lib::map::MapCounter;
use crate::lib::memory::UniquePtrThreadRunnerBase;
use crate::lib::string::basic_string;
use crate::lib::vector::{VectorI32Allocator, VectorIsizeAllocator, VectorStatistics, VectorStringAllocator};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::benchmark_api::{Benchmark, BenchmarkVtable};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::managers::ProfilerManager;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::BenchmarkName;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::state::State;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::{AggregationReportMode, BigO};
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
    pub args: *const VectorIsizeAllocator,
    pub time_unit: TimeUnit,
    pub measure_process_cpu_time: bool,
    pub use_real_time: bool,
    pub use_manual_time: bool,
    pub complexity: BigO,
    pub complexity_lambda: Option<unsafe fn(isize) -> f64>,
    pub counters: MapCounter,
    pub statistics: *const VectorStatistics,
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
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        BenchmarkName::construct_move(&raw mut (*this).name, &raw mut (*p1).name);
        (*this).benchmark = (*p1).benchmark;
        (*this).family_index = (*p1).family_index;
        (*this).per_family_instance_index = (*p1).per_family_instance_index;
        (*this).aggregation_report_mode = (*p1).aggregation_report_mode;
        (*this).args = (*p1).args;
        (*this).time_unit = (*p1).time_unit;
        (*this).measure_process_cpu_time = (*p1).measure_process_cpu_time;
        (*this).use_real_time = (*p1).use_real_time;
        (*this).use_manual_time = (*p1).use_manual_time;
        (*this).complexity = (*p1).complexity;
        (*this).complexity_lambda = (*p1).complexity_lambda;
        MapCounter::construct_move(&raw mut (*this).counters, &raw mut (*p1).counters);
        (*this).statistics = (*p1).statistics;
        (*this).repetitions = (*p1).repetitions;
        (*this).min_time = (*p1).min_time;
        (*this).min_warmup_time = (*p1).min_warmup_time;
        (*this).iterations = (*p1).iterations;
        (*this).threads = (*p1).threads;
        (*this).setup = function::<*const __policy_storage, *const State>::new_move(&raw mut (*p1).setup);
        (*this).teardown = function::<*const __policy_storage, *const State>::new_move(&raw mut (*p1).teardown);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        function::<*const __policy_storage, *const State>::destroy(&raw mut (*this).teardown);
        function::<*const __policy_storage, *const State>::destroy(&raw mut (*this).setup);
        MapCounter::destroy_7(&raw mut (*this).counters);
        BenchmarkName::destroy(&raw mut (*this).name);
    }
}

impl ConstructCopy<*mut BenchmarkInstance, 0, (), (), (), (), (), (), (), (), (), (), 0> for BenchmarkInstance {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { BenchmarkInstance::construct_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for BenchmarkInstance {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { BenchmarkInstance::destroy(this) }
}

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
    pub unsafe fn statistics(this: *const Self) -> *const VectorStatistics { (*this).statistics }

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
    pub unsafe fn get_user_thread_runner_factory(
        this: *const Self,
    ) -> *const function_3<i32, UniquePtrThreadRunnerBase> {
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
        args: *const VectorIsizeAllocator,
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
        MapCounter::construct(&raw mut (*this).counters);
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
        <basic_string<i8>>::assign_str_str_2(&raw mut (*this).name.function_name, &raw const (*(*this).benchmark).name);
        let mut arg_i: usize = 0;
        for arg in rt::each(VectorIsizeAllocator::begin_const(args).__i, VectorIsizeAllocator::end_const(args).__i) {
            if !<basic_string<i8>>::empty(&raw const (*this).name.args) {
                <basic_string<i8>>::add_assign_i8(&raw mut (*this).name.args, b'/' as i8);
            }
            if arg_i < VectorStringAllocator::size(&raw const (*benchmark).arg_names) {
                let arg_name = VectorStringAllocator::index(&raw mut (*(*this).benchmark).arg_names, arg_i)
                    as *const basic_string<i8>;
                if !<basic_string<i8>>::empty(arg_name) {
                    {
                        rt::temp!(t, basic_string<i8>);
                        str_format(t.p(), c"%s:".as_ptr(), rt::va!(<basic_string<i8>>::c_str(arg_name)));
                        <basic_string<i8>>::add_assign(&raw mut (*this).name.args, t.live());
                    }
                }
            }
            {
                rt::temp!(t, basic_string<i8>);
                str_format(t.p(), c"%ld".as_ptr(), rt::va!(*arg));
                <basic_string<i8>>::add_assign(&raw mut (*this).name.args, t.live());
            }
            arg_i = arg_i.wrapping_add(1);
        }
        if !is_zero((*benchmark).min_time) {
            {
                rt::temp!(t, basic_string<i8>);
                str_format(t.p(), c"min_time:%0.3f".as_ptr(), rt::va!((*(*this).benchmark).min_time));
                <basic_string<i8>>::assign_move(&raw mut (*this).name.min_time, t.live());
            }
        }
        if !is_zero((*benchmark).min_warmup_time) {
            {
                rt::temp!(t, basic_string<i8>);
                str_format(t.p(), c"min_warmup_time:%0.3f".as_ptr(), rt::va!((*(*this).benchmark).min_warmup_time));
                <basic_string<i8>>::assign_move(&raw mut (*this).name.min_warmup_time, t.live());
            }
        }
        if (*(*this).benchmark).iterations != 0 {
            {
                rt::temp!(t, basic_string<i8>);
                str_format(t.p(), c"iterations:%lu".as_ptr(), rt::va!((*(*this).benchmark).iterations as usize));
                <basic_string<i8>>::assign_move(&raw mut (*this).name.iterations, t.live());
            }
        }
        if (*(*this).benchmark).repetitions != 0 {
            {
                rt::temp!(t, basic_string<i8>);
                str_format(t.p(), c"repeats:%d".as_ptr(), rt::va!((*(*this).benchmark).repetitions));
                <basic_string<i8>>::assign_move(&raw mut (*this).name.repetitions, t.live());
            }
        }
        if (*(*this).benchmark).measure_process_cpu_time {
            <basic_string<i8>>::assign_str_2(&raw mut (*this).name.time_type, c"process_time".as_ptr());
        }
        if (*(*this).benchmark).use_manual_time {
            if !<basic_string<i8>>::empty(&raw const (*this).name.time_type) {
                <basic_string<i8>>::add_assign_i8(&raw mut (*this).name.time_type, b'/' as i8);
            }
            <basic_string<i8>>::add_assign_2(&raw mut (*this).name.time_type, c"manual_time".as_ptr());
        } else if (*(*this).benchmark).use_real_time {
            if !<basic_string<i8>>::empty(&raw const (*this).name.time_type) {
                <basic_string<i8>>::add_assign_i8(&raw mut (*this).name.time_type, b'/' as i8);
            }
            <basic_string<i8>>::add_assign_2(&raw mut (*this).name.time_type, c"real_time".as_ptr());
        }
        if !VectorI32Allocator::empty(&raw const (*(*this).benchmark).thread_counts) {
            {
                rt::temp!(t, basic_string<i8>);
                str_format(t.p(), c"threads:%d".as_ptr(), rt::va!((*this).threads));
                <basic_string<i8>>::assign_move(&raw mut (*this).name.threads, t.live());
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
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_copy(t.p(), &raw const (*this).name.function_name);
            State::construct(
                ret,
                t.live(),
                iters,
                (*this).args,
                thread_id,
                (*this).threads,
                timer,
                manager,
                perf_counters_measurement,
                profiler_manager,
            );
        }
        let _st = rt::guard(ret);
        ((**((*this).benchmark as *const *const BenchmarkVtable)).run)((*this).benchmark, ret);
        core::mem::forget(_st);
    }

    pub unsafe fn setup(this: *const Self) {
        if !eq::<function<*const __policy_storage, *const State>>(
            &raw const (*this).setup,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            rt::local!(st, State);
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_copy(t.p(), &raw const (*this).name.function_name);
                State::construct(
                    st,
                    t.live(),
                    /* iters */ 1,
                    (*this).args,
                    /* thread_id */ 0,
                    (*this).threads,
                    std::ptr::null_mut::<ThreadTimer>(),
                    std::ptr::null_mut::<ThreadManager>(),
                    std::ptr::null_mut::<PerfCountersMeasurement>(),
                    std::ptr::null_mut::<ProfilerManager>(),
                );
            }
            let _st = rt::guard(st);
            function::<*const __policy_storage, *const State>::call_3(&raw const (*this).setup, st);
        }
    }

    pub unsafe fn teardown(this: *const Self) {
        if !eq::<function<*const __policy_storage, *const State>>(
            &raw const (*this).teardown,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            rt::local!(st, State);
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_copy(t.p(), &raw const (*this).name.function_name);
                State::construct(
                    st,
                    t.live(),
                    /* iters */ 1,
                    (*this).args,
                    /* thread_id */ 0,
                    (*this).threads,
                    std::ptr::null_mut::<ThreadTimer>(),
                    std::ptr::null_mut::<ThreadManager>(),
                    std::ptr::null_mut::<PerfCountersMeasurement>(),
                    std::ptr::null_mut::<ProfilerManager>(),
                );
            }
            let _st = rt::guard(st);
            function::<*const __policy_storage, *const State>::call_3(&raw const (*this).teardown, st);
        }
    }
}
