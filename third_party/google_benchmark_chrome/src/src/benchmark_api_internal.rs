// From third_party/google_benchmark_chrome/src/src/benchmark_api_internal.cc, third_party/google_benchmark_chrome/src/src/benchmark_api_internal.h

use crate::lib::__functional::function::{
    __Cr_function_703b7, __Cr_function_8eaa9, __Cr_op_eq_function_fn_ref_mutrtcvoid_734_063f9, __policy_storage,
};
use crate::lib::__memory::unique_ptr::unique_ptr_ThreadRunnerBase;
use crate::lib::__vector::vector::{vector_Statistics, vector_i32, vector_isize, vector_string};
use crate::lib::map::UserCounters;
use crate::lib::string::basic_string;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::benchmark_api::{Benchmark, Benchmark_vtable};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::managers::ProfilerManager;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::BenchmarkName;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::state::State;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::{AggregationReportMode, BigO};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::types::TimeUnit;
use crate::third_party::google_benchmark_chrome::src::src::benchmark::IsZero;
use crate::third_party::google_benchmark_chrome::src::src::perf_counters::PerfCountersMeasurement;
use crate::third_party::google_benchmark_chrome::src::src::string_util::StrFormat;
use crate::third_party::google_benchmark_chrome::src::src::thread_manager::ThreadManager;
use crate::third_party::google_benchmark_chrome::src::src::thread_timer::ThreadTimer;

impl BenchmarkInstance {
    pub unsafe fn ctor_Benchmark_ptr(
        this: *mut Self,
        benchmark: *mut Benchmark,
        family_idx: i32,
        per_family_instance_idx: i32,
        args: *const vector_isize,
        thread_count: i32,
    ) {
        BenchmarkName::ctor(&raw mut (*this).name_);
        (*this).benchmark_ = benchmark;
        (*this).family_index_ = family_idx;
        (*this).per_family_instance_index_ = per_family_instance_idx;
        (*this).aggregation_report_mode_ = (*(*this).benchmark_).aggregation_report_mode_;
        (*this).args_ = args;
        (*this).time_unit_ = Benchmark::GetTimeUnit((*this).benchmark_);
        (*this).measure_process_cpu_time_ = (*(*this).benchmark_).measure_process_cpu_time_;
        (*this).use_real_time_ = (*(*this).benchmark_).use_real_time_;
        (*this).use_manual_time_ = (*(*this).benchmark_).use_manual_time_;
        (*this).complexity_ = (*(*this).benchmark_).complexity_;
        (*this).complexity_lambda_ = (*(*this).benchmark_).complexity_lambda_;
        UserCounters::ctor(&raw mut (*this).counters_);
        (*this).statistics_ = &raw const (*(*this).benchmark_).statistics_;
        (*this).repetitions_ = (*(*this).benchmark_).repetitions_;
        (*this).min_time_ = (*(*this).benchmark_).min_time_;
        (*this).min_warmup_time_ = (*(*this).benchmark_).min_warmup_time_;
        (*this).iterations_ = (*(*this).benchmark_).iterations_;
        (*this).threads_ = thread_count;
        (*this).setup_ = __Cr_function_703b7::<*const __policy_storage, *const State>::__Cr_new_function_fn_ref_bb931(
            &raw const (*(*this).benchmark_).setup_,
        );
        (*this).teardown_ =
            __Cr_function_703b7::<*const __policy_storage, *const State>::__Cr_new_function_fn_ref_bb931(
                &raw const (*(*this).benchmark_).teardown_,
            );
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(
            &raw mut (*this).name_.function_name,
            &raw const (*(*this).benchmark_).name_,
        );
        let mut arg_i: usize = 0;
        for arg in rt::each(vector_isize::begin_const(args).__i_, vector_isize::end_const(args).__i_) {
            if !<basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*this).name_.args) {
                <basic_string<i8>>::op_add_assign(&raw mut (*this).name_.args, b'/' as i8);
            }
            if arg_i < vector_string::size(&raw const (*benchmark).arg_names_) {
                let arg_name = vector_string::op_index(&raw mut (*(*this).benchmark_).arg_names_, arg_i)
                    as *const basic_string<i8>;
                if !<basic_string<i8>>::__Cr_empty_const_672c8(arg_name) {
                    {
                        rt::temp!(t_1, basic_string<i8>);
                        StrFormat(
                            t_1.p(),
                            c"%s:".as_ptr(),
                            rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(arg_name)),
                        );
                        <basic_string<i8>>::op_add_assign_string_ref(&raw mut (*this).name_.args, t_1.live());
                    }
                }
            }
            {
                rt::temp!(t_2, basic_string<i8>);
                StrFormat(t_2.p(), c"%ld".as_ptr(), rt::va!(*arg));
                <basic_string<i8>>::op_add_assign_string_ref(&raw mut (*this).name_.args, t_2.live());
            }
            arg_i = arg_i.wrapping_add(1);
        }
        if !IsZero((*benchmark).min_time_) {
            {
                rt::temp!(t_3, basic_string<i8>);
                StrFormat(t_3.p(), c"min_time:%0.3f".as_ptr(), rt::va!((*(*this).benchmark_).min_time_));
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).name_.min_time, t_3.live());
            }
        }
        if !IsZero((*benchmark).min_warmup_time_) {
            {
                rt::temp!(t_4, basic_string<i8>);
                StrFormat(t_4.p(), c"min_warmup_time:%0.3f".as_ptr(), rt::va!((*(*this).benchmark_).min_warmup_time_));
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).name_.min_warmup_time, t_4.live());
            }
        }
        if (*(*this).benchmark_).iterations_ != 0 {
            {
                rt::temp!(t_5, basic_string<i8>);
                StrFormat(t_5.p(), c"iterations:%lu".as_ptr(), rt::va!((*(*this).benchmark_).iterations_ as usize));
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).name_.iterations, t_5.live());
            }
        }
        if (*(*this).benchmark_).repetitions_ != 0 {
            {
                rt::temp!(t_6, basic_string<i8>);
                StrFormat(t_6.p(), c"repeats:%d".as_ptr(), rt::va!((*(*this).benchmark_).repetitions_));
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).name_.repetitions, t_6.live());
            }
        }
        if (*(*this).benchmark_).measure_process_cpu_time_ {
            <basic_string<i8>>::op_assign_i8_ptr(&raw mut (*this).name_.time_type, c"process_time".as_ptr());
        }
        if (*(*this).benchmark_).use_manual_time_ {
            if !<basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*this).name_.time_type) {
                <basic_string<i8>>::op_add_assign(&raw mut (*this).name_.time_type, b'/' as i8);
            }
            <basic_string<i8>>::op_add_assign_i8_ptr(&raw mut (*this).name_.time_type, c"manual_time".as_ptr());
        } else if (*(*this).benchmark_).use_real_time_ {
            if !<basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*this).name_.time_type) {
                <basic_string<i8>>::op_add_assign(&raw mut (*this).name_.time_type, b'/' as i8);
            }
            <basic_string<i8>>::op_add_assign_i8_ptr(&raw mut (*this).name_.time_type, c"real_time".as_ptr());
        }
        if !vector_i32::empty(&raw const (*(*this).benchmark_).thread_counts_) {
            {
                rt::temp!(t_7, basic_string<i8>);
                StrFormat(t_7.p(), c"threads:%d".as_ptr(), rt::va!((*this).threads_));
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).name_.threads, t_7.live());
            }
        }
    }

    pub unsafe fn Run(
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
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_1.p(), &raw const (*this).name_.function_name);
            State::ctor(
                ret,
                t_1.live(),
                iters,
                (*this).args_,
                thread_id,
                (*this).threads_,
                timer,
                manager,
                perf_counters_measurement,
                profiler_manager,
            );
        }
        let _st = rt::guard(ret);
        ((**((*this).benchmark_ as *const *const Benchmark_vtable)).Run)((*this).benchmark_, ret);
        core::mem::forget(_st);
    }

    pub unsafe fn Setup(this: *const Self) {
        if !__Cr_op_eq_function_fn_ref_mutrtcvoid_734_063f9::<*const __policy_storage, *const State>(
            &raw const (*this).setup_,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            rt::local!(st, State);
            {
                rt::temp!(t_1, basic_string<i8>);
                <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_1.p(), &raw const (*this).name_.function_name);
                State::ctor(
                    st,
                    t_1.live(),
                    /* iters */ 1,
                    (*this).args_,
                    /* thread_id */ 0,
                    (*this).threads_,
                    std::ptr::null_mut::<ThreadTimer>(),
                    std::ptr::null_mut::<ThreadManager>(),
                    std::ptr::null_mut::<PerfCountersMeasurement>(),
                    std::ptr::null_mut::<ProfilerManager>(),
                );
            }
            let _st = rt::guard(st);
            __Cr_function_703b7::<*const __policy_storage, *const State>::__Cr_call_T_const_fdabb(
                &raw const (*this).setup_,
                st,
            );
        }
    }

    pub unsafe fn Teardown(this: *const Self) {
        if !__Cr_op_eq_function_fn_ref_mutrtcvoid_734_063f9::<*const __policy_storage, *const State>(
            &raw const (*this).teardown_,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            rt::local!(st, State);
            {
                rt::temp!(t_1, basic_string<i8>);
                <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_1.p(), &raw const (*this).name_.function_name);
                State::ctor(
                    st,
                    t_1.live(),
                    /* iters */ 1,
                    (*this).args_,
                    /* thread_id */ 0,
                    (*this).threads_,
                    std::ptr::null_mut::<ThreadTimer>(),
                    std::ptr::null_mut::<ThreadManager>(),
                    std::ptr::null_mut::<PerfCountersMeasurement>(),
                    std::ptr::null_mut::<ProfilerManager>(),
                );
            }
            let _st = rt::guard(st);
            __Cr_function_703b7::<*const __policy_storage, *const State>::__Cr_call_T_const_fdabb(
                &raw const (*this).teardown_,
                st,
            );
        }
    }
}

/// Information kept per benchmark we may want to run
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BenchmarkInstance {
    pub name_: BenchmarkName,
    pub benchmark_: *mut Benchmark,
    pub family_index_: i32,
    pub per_family_instance_index_: i32,
    pub aggregation_report_mode_: AggregationReportMode,
    pub args_: *const vector_isize,
    pub time_unit_: TimeUnit,
    pub measure_process_cpu_time_: bool,
    pub use_real_time_: bool,
    pub use_manual_time_: bool,
    pub complexity_: BigO,
    pub complexity_lambda_: Option<unsafe fn(isize) -> f64>,
    pub counters_: UserCounters,
    pub statistics_: *const vector_Statistics,
    pub repetitions_: i32,
    pub min_time_: f64,
    pub min_warmup_time_: f64,
    pub iterations_: isize,
    /// Number of concurrent threads to us
    pub threads_: i32,
    pub setup_: __Cr_function_703b7<*const __policy_storage, *const State>,
    pub teardown_: __Cr_function_703b7<*const __policy_storage, *const State>,
}

impl rt::Destroy for BenchmarkInstance {
    #[inline(always)]
    unsafe fn destroy(this: *mut BenchmarkInstance) { BenchmarkInstance::dtor(this) }
}

impl BenchmarkInstance {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        BenchmarkName::benchmark_ctor_BenchmarkName_ref_74ada(&raw mut (*this).name_, &raw mut (*p1).name_);
        (*this).benchmark_ = (*p1).benchmark_;
        (*this).family_index_ = (*p1).family_index_;
        (*this).per_family_instance_index_ = (*p1).per_family_instance_index_;
        (*this).aggregation_report_mode_ = (*p1).aggregation_report_mode_;
        (*this).args_ = (*p1).args_;
        (*this).time_unit_ = (*p1).time_unit_;
        (*this).measure_process_cpu_time_ = (*p1).measure_process_cpu_time_;
        (*this).use_real_time_ = (*p1).use_real_time_;
        (*this).use_manual_time_ = (*p1).use_manual_time_;
        (*this).complexity_ = (*p1).complexity_;
        (*this).complexity_lambda_ = (*p1).complexity_lambda_;
        UserCounters::ctor_T(&raw mut (*this).counters_, &raw mut (*p1).counters_);
        (*this).statistics_ = (*p1).statistics_;
        (*this).repetitions_ = (*p1).repetitions_;
        (*this).min_time_ = (*p1).min_time_;
        (*this).min_warmup_time_ = (*p1).min_warmup_time_;
        (*this).iterations_ = (*p1).iterations_;
        (*this).threads_ = (*p1).threads_;
        (*this).setup_ = __Cr_function_703b7::<*const __policy_storage, *const State>::__Cr_new_function_fn_ref_c3ba3(
            &raw mut (*p1).setup_,
        );
        (*this).teardown_ =
            __Cr_function_703b7::<*const __policy_storage, *const State>::__Cr_new_function_fn_ref_c3ba3(
                &raw mut (*p1).teardown_,
            );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_function_703b7::<*const __policy_storage, *const State>::__Cr_dtor_2baba(&raw mut (*this).teardown_);
        __Cr_function_703b7::<*const __policy_storage, *const State>::__Cr_dtor_2baba(&raw mut (*this).setup_);
        UserCounters::__Cr_dtor_10063(&raw mut (*this).counters_);
        BenchmarkName::dtor(&raw mut (*this).name_);
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> *const BenchmarkName { &raw const (*this).name_ }

    #[inline]
    pub unsafe fn family_index(this: *const Self) -> i32 { (*this).family_index_ }

    #[inline]
    pub unsafe fn per_family_instance_index(this: *const Self) -> i32 { (*this).per_family_instance_index_ }

    #[inline]
    pub unsafe fn aggregation_report_mode(this: *const Self) -> AggregationReportMode {
        (*this).aggregation_report_mode_
    }

    #[inline]
    pub unsafe fn time_unit(this: *const Self) -> TimeUnit { (*this).time_unit_ }

    #[inline]
    pub unsafe fn measure_process_cpu_time(this: *const Self) -> bool { (*this).measure_process_cpu_time_ }

    #[inline]
    pub unsafe fn use_real_time(this: *const Self) -> bool { (*this).use_real_time_ }

    #[inline]
    pub unsafe fn use_manual_time(this: *const Self) -> bool { (*this).use_manual_time_ }

    #[inline]
    pub unsafe fn complexity(this: *const Self) -> BigO { (*this).complexity_ }

    #[inline]
    pub unsafe fn complexity_lambda(this: *const Self) -> Option<unsafe fn(isize) -> f64> { (*this).complexity_lambda_ }

    #[inline]
    pub unsafe fn statistics(this: *const Self) -> *const vector_Statistics { (*this).statistics_ }

    #[inline]
    pub unsafe fn repetitions(this: *const Self) -> i32 { (*this).repetitions_ }

    #[inline]
    pub unsafe fn min_time(this: *const Self) -> f64 { (*this).min_time_ }

    #[inline]
    pub unsafe fn min_warmup_time(this: *const Self) -> f64 { (*this).min_warmup_time_ }

    #[inline]
    pub unsafe fn iterations(this: *const Self) -> isize { (*this).iterations_ }

    #[inline]
    pub unsafe fn threads(this: *const Self) -> i32 { (*this).threads_ }

    #[inline]
    pub unsafe fn GetUserThreadRunnerFactory(
        this: *const Self,
    ) -> *const __Cr_function_8eaa9<i32, unique_ptr_ThreadRunnerBase> {
        &raw const (*(*this).benchmark_).threadrunner_
    }
}
