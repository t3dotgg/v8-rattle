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
// From third_party/google_benchmark_chrome/src/src/benchmark_register.cc, third_party/google_benchmark_chrome/src/src/benchmark_register.h

use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8, op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::lib::__algorithm::reverse::__Cr_reverse_T_T_54_97efd;
use crate::lib::__functional::function::{__Cr_function_703b7, __Cr_function_8eaa9, __policy_storage};
use crate::lib::__iterator::access::{__Cr_begin_T_42_ce755, __Cr_end_T_57_eb96f};
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{unique_ptr_Benchmark, unique_ptr_ThreadRunnerBase};
use crate::lib::__vector::vector::{
    vector_BenchmarkInstance, vector_ElementOfImplCorpusType, vector_Statistics, vector_f64, vector_i32, vector_isize,
    vector_pair_isize_isize, vector_string, vector_unique_ptr_Benchmark, vector_vector_isize,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::{basic_string, op_eq_i8_char_traits_i8_allocator_i8};
use crate::test_::benchmarks::cpp::copies::lib::__algorithm::for_each::{
    for_each___wrap_iter_i32_ptr_Lambda, for_each___wrap_iter_isize_ptr_Lambda,
};
use crate::test_::benchmarks::cpp::copies::lib::__numeric::accumulate::accumulate_ba3d;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::benchmark_api::{
    Benchmark, Benchmark_VTABLE, FunctionBenchmark,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::BenchmarkName;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::state::State;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::{
    ARM_Default, ARM_DisplayReportAggregatesOnly, ARM_ReportAggregatesOnly, ARM_Unspecified, BigO, StatisticUnit,
    kPercentage, kTime, oLambda, oNone,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::sysinfo::CPUInfo;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::types::TimeUnit;
use crate::third_party::google_benchmark_chrome::src::src::benchmark::GetDefaultTimeUnit;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_api_internal::BenchmarkInstance;
use crate::third_party::google_benchmark_chrome::src::src::log::{GetNullLogInstance, op_shl};
use crate::third_party::google_benchmark_chrome::src::src::mutex::{Mutex, MutexLock};
use crate::third_party::google_benchmark_chrome::src::src::re::Regex;
use crate::third_party::google_benchmark_chrome::src::src::statistics::{
    StatisticsCV, StatisticsMean, StatisticsMedian, StatisticsStdDev,
};

/// For non-dense Range, intermediate values are powers of kRangeMultiplier.
pub const kRangeMultiplier: i32 = 8;

/// The size of a benchmark family determines is the number of inputs to repeat
/// the benchmark on. If this is "large" then warn the user during configuration.
pub const kMaxFamilySize: usize = 100;

pub static kDisabledPrefix: rt::Const<[i8; 10]> = rt::Const::new(rt::chars(b"DISABLED_"));

// =============================================================================//
//                         BenchmarkFamilies
// =============================================================================//

/// Class for managing registered benchmarks.  Note that each registered
/// benchmark identifies a family of related benchmarks to run.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BenchmarkFamilies {
    pub families_: vector_unique_ptr_Benchmark,
    pub mutex_: Mutex,
}

impl rt::Destroy for BenchmarkFamilies {
    #[inline(always)]
    unsafe fn destroy(this: *mut BenchmarkFamilies) { BenchmarkFamilies::dtor(this) }
}

impl BenchmarkFamilies {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_unique_ptr_Benchmark::__Cr_dtor_e14ba(&raw mut (*this).families_); }

    #[inline]
    pub unsafe fn new() -> Self { Self { families_: vector_unique_ptr_Benchmark::new(), mutex_: Mutex::new() } }

    pub unsafe fn GetInstance() -> *mut Self {
        if BenchmarkFamilies_GetInstance_instance_guard.begin() {
            *BenchmarkFamilies_GetInstance_instance.p() = Self::new();
            rt::at_exit!(BenchmarkFamilies_GetInstance_instance.p());
            BenchmarkFamilies_GetInstance_instance_guard.end();
        }
        BenchmarkFamilies_GetInstance_instance.p()
    }
}

pub static BenchmarkFamilies_GetInstance_instance: rt::Global<BenchmarkFamilies> = rt::Global::zeroed();

pub static BenchmarkFamilies_GetInstance_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

impl BenchmarkFamilies {
    /// Registers a benchmark family and returns the index assigned to it.
    pub unsafe fn AddBenchmark(this: *mut Self, mut family: unique_ptr_Benchmark) -> usize {
        let _family = rt::guard(&raw mut family);
        let _l = rt::scoped(MutexLock::new(&raw mut (*this).mutex_));
        let index = vector_unique_ptr_Benchmark::size(&raw const (*this).families_);
        vector_unique_ptr_Benchmark::__Cr_push_back_T_73067(&raw mut (*this).families_, &raw mut family);
        index
    }

    /// Clear all registered benchmark families.
    pub unsafe fn ClearBenchmarks(this: *mut Self) {
        let _l = rt::scoped(MutexLock::new(&raw mut (*this).mutex_));
        vector_unique_ptr_Benchmark::__Cr_clear_8fa75(&raw mut (*this).families_);
        vector_unique_ptr_Benchmark::shrink_to_fit(&raw mut (*this).families_);
    }

    /// Extract the list of benchmark instances that match the specified
    /// regular expression.
    pub unsafe fn FindBenchmarks(
        this: *mut Self,
        spec_: *mut basic_string<i8>,
        benchmarks: *mut vector_BenchmarkInstance,
        ErrStream: *mut ostream,
    ) -> bool {
        GetNullLogInstance();
        let Err_ = ErrStream;
        // Make regular expression out of command-line flag
        rt::local!(error_msg, basic_string<i8>);
        <basic_string<i8>>::ctor(error_msg);
        let _error_msg = rt::guard(error_msg);
        rt::local!(re, Regex);
        Regex::ctor(re);
        let _re = rt::guard(re);
        let mut is_negative_filter = false;
        if *<basic_string<i8>>::__Cr_op_index_usize_7901d(spec_, 0) as u8 == b'-' {
            <basic_string<i8>>::replace(spec_, 0, 1, rt::EMPTY.as_ptr());
            is_negative_filter = true;
        }
        if !Regex::Init(re, spec_, error_msg) {
            op_shl_char_traits_i8(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(Err_, c"Could not compile benchmark re: ".as_ptr()),
                    error_msg,
                ),
                b'\n' as i8,
            );
            return false;
        }
        // Special list of thread counts to use when none are specified
        rt::local!(one_thread, vector_i32);
        vector_i32::__Cr_ctor_T_494ed(
            one_thread,
            initializer_list::<i32> { __begin_: &[1i32] as *const [i32; 1] as *const i32, __size_: 1 },
        );
        let _one_thread = rt::guard(one_thread);
        let mut next_family_index: i32 = 0;
        let _l = rt::scoped(MutexLock::new(&raw mut (*this).mutex_));
        for family in rt::each(
            vector_unique_ptr_Benchmark::begin(&raw mut (*this).families_).__i_,
            vector_unique_ptr_Benchmark::end(&raw mut (*this).families_).__i_,
        ) {
            let family_index = next_family_index;
            let mut per_family_instance_index: i32 = 0;
            // Family was deleted or benchmark doesn't match
            if !(*family).to_bool() {
                continue;
            }
            if Benchmark::ArgsCnt((*family).op_arrow()) == -1 {
                Benchmark::Args((*family).op_arrow(), &rt::scoped(vector_isize::new()).0);
            }
            let thread_counts: *const vector_i32 =
                if vector_i32::empty(&raw const (*(*family).op_arrow()).thread_counts_) {
                    one_thread
                } else {
                    &raw const (*(*family).op_arrow()).thread_counts_
                };
            let family_size = vector_vector_isize::size(&raw const (*(*family).op_arrow()).args_)
                .wrapping_mul(vector_i32::size(thread_counts));
            // The benchmark will be run at least 'family_size' different inputs.
            // If 'family_size' is very large warn the user.
            if family_size > kMaxFamilySize {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(Err_, c"The number of inputs is very large. ".as_ptr()),
                                &raw const (*(*family).op_arrow()).name_,
                            ),
                            c" will be repeated at least ".as_ptr(),
                        ),
                        family_size,
                    ),
                    c" times.\n".as_ptr(),
                );
            }
            // reserve in the special case the regex ".", since we know the final
            // family size.  this doesn't take into account any disabled benchmarks
            // so worst case we reserve more than we need.
            if op_eq_i8_char_traits_i8_allocator_i8(spec_, c".".as_ptr()) {
                vector_BenchmarkInstance::__Cr_reserve_usize_07c51(
                    benchmarks,
                    vector_BenchmarkInstance::size(benchmarks).wrapping_add(family_size),
                );
            }
            let range_2 = &raw mut (*(*family).op_arrow()).args_;
            for args in rt::each(vector_vector_isize::begin(range_2).__i_, vector_vector_isize::end(range_2).__i_) {
                for num_threads in
                    rt::values(vector_i32::begin_const(thread_counts).__i_, vector_i32::end_const(thread_counts).__i_)
                {
                    rt::local!(instance, BenchmarkInstance);
                    BenchmarkInstance::ctor_Benchmark_ptr(
                        instance,
                        (*family).get(),
                        family_index,
                        per_family_instance_index,
                        args,
                        num_threads,
                    );
                    let _instance = rt::guard(instance);
                    rt::local!(full_name, basic_string<i8>);
                    BenchmarkName::str_(full_name, BenchmarkInstance::name(instance));
                    let _full_name = rt::guard(full_name);
                    if <basic_string<i8>>::rfind_i8_ptr_usize_const(full_name, kDisabledPrefix.p() as *const i8, 0) != 0
                        && ((Regex::Match(re, full_name) && !is_negative_filter)
                            || (!Regex::Match(re, full_name) && is_negative_filter))
                    {
                        vector_BenchmarkInstance::push_back_BenchmarkInstance_ref(benchmarks, instance);
                        per_family_instance_index = per_family_instance_index.wrapping_add(1);
                        // Only bump the next family index once we've established that
                        // at least one instance of this family will be run.
                        if next_family_index == family_index {
                            next_family_index = next_family_index.wrapping_add(1);
                        }
                    }
                }
            }
        }
        true
    }
}

pub unsafe fn RegisterBenchmarkInternal(mut bench: unique_ptr_Benchmark) -> *mut Benchmark {
    let _bench = rt::guard(&raw mut bench);
    let bench_ptr = bench.get();
    let families = BenchmarkFamilies::GetInstance();
    BenchmarkFamilies::AddBenchmark(families, unique_ptr_Benchmark::new(&raw mut bench));
    bench_ptr
}

/// FIXME: This function is a hack so that benchmark.cc can access
/// `BenchmarkFamilies`
pub unsafe fn FindBenchmarksInternal(
    re: *const basic_string<i8>,
    benchmarks: *mut vector_BenchmarkInstance,
    Err_: *mut ostream,
) -> bool {
    rt::temp!(t_1, basic_string<i8>);
    BenchmarkFamilies::FindBenchmarks(
        BenchmarkFamilies::GetInstance(),
        {
            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_1.p(), re);
            t_1.live()
        },
        benchmarks,
        Err_,
    )
}

impl Benchmark {
    // =============================================================================//
    //                               Benchmark
    // =============================================================================//

    pub unsafe fn ctor(this: *mut Self, name: *const basic_string<i8>) {
        (*this).vptr = &raw const Benchmark_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).name_, name);
        (*this).aggregation_report_mode_ = ARM_Unspecified;
        (*this).arg_names_ = vector_string::new();
        (*this).args_ = vector_vector_isize::new();
        (*this).time_unit_ = GetDefaultTimeUnit();
        (*this).use_default_time_unit_ = true;
        (*this).range_multiplier_ = kRangeMultiplier;
        (*this).min_time_ = 0.0;
        (*this).min_warmup_time_ = 0.0;
        (*this).iterations_ = 0;
        (*this).repetitions_ = 0;
        (*this).measure_process_cpu_time_ = false;
        (*this).use_real_time_ = false;
        (*this).use_manual_time_ = false;
        (*this).complexity_ = oNone;
        (*this).complexity_lambda_ = None;
        (*this).statistics_ = vector_Statistics::new();
        (*this).thread_counts_ = vector_i32::new();
        (*this).setup_ = __Cr_function_703b7::<*const __policy_storage, *const State>::__Cr_new_134fe();
        (*this).teardown_ = __Cr_function_703b7::<*const __policy_storage, *const State>::__Cr_new_134fe();
        (*this).threadrunner_ = __Cr_function_8eaa9::<i32, unique_ptr_ThreadRunnerBase>::__Cr_new_30b60();
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"mean".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::ComputeStatistics(this, t_1.live(), Some(StatisticsMean), kTime);
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_2.p(), c"median".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::ComputeStatistics(this, t_2.live(), Some(StatisticsMedian), kTime);
        }
        {
            rt::temp!(t_3, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_3.p(), c"stddev".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::ComputeStatistics(this, t_3.live(), Some(StatisticsStdDev), kTime);
        }
        {
            rt::temp!(t_4, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_4.p(), c"cv".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::ComputeStatistics(this, t_4.live(), Some(StatisticsCV), kPercentage);
        }
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const Benchmark_VTABLE.0.0.slots as *const rt::Table;
        __Cr_function_8eaa9::<i32, unique_ptr_ThreadRunnerBase>::__Cr_dtor_0792a(&raw mut (*this).threadrunner_);
        __Cr_function_703b7::<*const __policy_storage, *const State>::__Cr_dtor_2baba(&raw mut (*this).teardown_);
        __Cr_function_703b7::<*const __policy_storage, *const State>::__Cr_dtor_2baba(&raw mut (*this).setup_);
        vector_i32::__Cr_dtor_6810b(&raw mut (*this).thread_counts_);
        vector_Statistics::__Cr_dtor_9f6f9(&raw mut (*this).statistics_);
        vector_vector_isize::__Cr_dtor_ac359(&raw mut (*this).args_);
        vector_string::__Cr_dtor_617c0(&raw mut (*this).arg_names_);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).name_);
    }

    pub unsafe fn Name(this: *mut Self, name: *const basic_string<i8>) -> *mut Self {
        Self::SetName(this, name);
        this
    }

    pub unsafe fn Arg(this: *mut Self, x: isize) -> *mut Self {
        GetNullLogInstance();
        {
            let mut t_2 = rt::room!([isize; 1]);
            rt::temp!(t_1, vector_isize);
            vector_isize::__Cr_ctor_T_494ed(
                t_1.p(),
                initializer_list::<isize> {
                    __begin_: {
                        t_2 = [x];
                        &raw const t_2
                    } as *const isize,
                    __size_: 1,
                },
            );
            vector_vector_isize::__Cr_push_back_T_5c91b(&raw mut (*this).args_, t_1.live());
        }
        this
    }

    pub unsafe fn Unit(this: *mut Self, unit: TimeUnit) -> *mut Self {
        (*this).time_unit_ = unit;
        (*this).use_default_time_unit_ = false;
        this
    }

    pub unsafe fn Range(this: *mut Self, start: isize, limit: isize) -> *mut Self {
        GetNullLogInstance();
        let mut arglist = vector_isize::new();
        let _arglist = rt::guard(&raw mut arglist);
        AddRange_isize(&raw mut arglist, start, limit, (*this).range_multiplier_);
        for i in rt::values(vector_isize::begin(&raw mut arglist).__i_, vector_isize::end(&raw mut arglist).__i_) {
            {
                let mut t_2 = rt::room!([isize; 1]);
                rt::temp!(t_1, vector_isize);
                vector_isize::__Cr_ctor_T_494ed(
                    t_1.p(),
                    initializer_list::<isize> {
                        __begin_: {
                            t_2 = [i];
                            &raw const t_2
                        } as *const isize,
                        __size_: 1,
                    },
                );
                vector_vector_isize::__Cr_push_back_T_5c91b(&raw mut (*this).args_, t_1.live());
            }
        }
        this
    }

    pub unsafe fn Ranges(this: *mut Self, ranges: *const vector_pair_isize_isize) -> *mut Self {
        GetNullLogInstance();
        rt::local!(arglists, vector_vector_isize);
        vector_vector_isize::__Cr_ctor_usize_7f8b1(arglists, vector_pair_isize_isize::size(ranges));
        let _arglists = rt::guard(arglists);
        let mut i: usize = 0;
        while i < vector_pair_isize_isize::size(ranges) {
            AddRange_isize(
                vector_vector_isize::op_index(arglists, i),
                (*vector_pair_isize_isize::op_index_const(ranges, i)).first,
                (*vector_pair_isize_isize::op_index_const(ranges, i)).second,
                (*this).range_multiplier_,
            );
            i = i.wrapping_add(1);
        }
        Self::ArgsProduct(this, arglists);
        this
    }

    pub unsafe fn ArgsProduct(this: *mut Self, arglists: *const vector_vector_isize) -> *mut Self {
        GetNullLogInstance();
        rt::local!(indices, vector_ElementOfImplCorpusType);
        vector_ElementOfImplCorpusType::__Cr_ctor_usize_62ca4(indices, vector_vector_isize::size(arglists));
        let _indices = rt::guard(indices);
        let total = accumulate_ba3d(
            __Cr_begin_T_42_ce755::<vector_isize>(arglists),
            __Cr_end_T_57_eb96f::<vector_isize>(arglists),
            1,
            Benchmark_ArgsProduct_Lambda { _empty: 0 },
        );
        let mut args = vector_isize::new();
        let _args = rt::guard(&raw mut args);
        vector_isize::__Cr_reserve_usize_4df19(&raw mut args, vector_vector_isize::size(arglists));
        for _ in 0..total {
            let mut arg: usize = 0;
            while arg < vector_vector_isize::size(arglists) {
                vector_isize::__Cr_push_back_T_7444b(
                    &raw mut args,
                    *vector_isize::op_index_const(
                        vector_vector_isize::op_index_const(arglists, arg),
                        *vector_ElementOfImplCorpusType::op_index(indices, arg),
                    ),
                );
                arg = arg.wrapping_add(1);
            }
            vector_vector_isize::__Cr_push_back_T_eda07(&raw mut (*this).args_, &raw const args);
            vector_isize::__Cr_clear_b473f(&raw mut args);
            let mut arg: usize = 0;
            loop {
                *vector_ElementOfImplCorpusType::op_index(indices, arg) = rt::rem(
                    (*vector_ElementOfImplCorpusType::op_index(indices, arg)).wrapping_add(1),
                    vector_isize::size(vector_vector_isize::op_index_const(arglists, arg)),
                );
                let v_1 = arg;
                arg = v_1.wrapping_add(1);
                if !(*vector_ElementOfImplCorpusType::op_index(indices, v_1) == 0
                    && arg < vector_vector_isize::size(arglists))
                {
                    break;
                }
            }
        }
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Benchmark_ArgsProduct_Lambda {
    pub _empty: u8,
}

impl Benchmark_ArgsProduct_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, res: usize, arglist: *const vector_isize) -> usize {
        res.wrapping_mul(vector_isize::size(arglist))
    }
}

impl Benchmark {
    pub unsafe fn ArgName(this: *mut Self, name: *const basic_string<i8>) -> *mut Self {
        GetNullLogInstance();
        {
            rt::temp!(t_1, [basic_string<i8>; 1]);
            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_1.p() as *mut basic_string<i8>, name);
            vector_string::op_assign_initializer_list_string(
                &raw mut (*this).arg_names_,
                initializer_list::<basic_string<i8>> { __begin_: t_1.live() as *const basic_string<i8>, __size_: 1 },
            );
        }
        this
    }

    pub unsafe fn ArgNames(this: *mut Self, names: *const vector_string) -> *mut Self {
        GetNullLogInstance();
        vector_string::__Cr_op_assign_vector_string_ref_aa8bf(&raw mut (*this).arg_names_, names);
        this
    }

    pub unsafe fn DenseRange(this: *mut Self, start: isize, limit: isize, step: i32) -> *mut Self {
        GetNullLogInstance();
        GetNullLogInstance();
        let mut arg = start;
        while arg <= limit {
            {
                let mut t_2 = rt::room!([isize; 1]);
                rt::temp!(t_1, vector_isize);
                vector_isize::__Cr_ctor_T_494ed(
                    t_1.p(),
                    initializer_list::<isize> {
                        __begin_: {
                            t_2 = [arg];
                            &raw const t_2
                        } as *const isize,
                        __size_: 1,
                    },
                );
                vector_vector_isize::__Cr_push_back_T_5c91b(&raw mut (*this).args_, t_1.live());
            }
            arg = arg.wrapping_add(step as isize);
        }
        this
    }

    pub unsafe fn Args(this: *mut Self, args: *const vector_isize) -> *mut Self {
        GetNullLogInstance();
        vector_vector_isize::__Cr_push_back_T_eda07(&raw mut (*this).args_, args);
        this
    }

    pub unsafe fn Apply(
        this: *mut Self,
        custom_arguments: *const __Cr_function_703b7<*const __policy_storage, *mut Self>,
    ) -> *mut Self {
        __Cr_function_703b7::<*const __policy_storage, *mut Self>::__Cr_call_T_const_fdabb(custom_arguments, this);
        this
    }

    pub unsafe fn benchmark_Setup_function_fn_ref_fe9bf(
        this: *mut Self,
        setup: *mut __Cr_function_703b7<*const __policy_storage, *const State>,
    ) -> *mut Self {
        GetNullLogInstance();
        __Cr_function_703b7::<*const __policy_storage, *const State>::__Cr_op_assign_function_fn_ref_9676b(
            &raw mut (*this).setup_,
            setup,
        );
        this
    }

    pub unsafe fn benchmark_Setup_function_fn_ref_36eaf(
        this: *mut Self,
        setup: *const __Cr_function_703b7<*const __policy_storage, *const State>,
    ) -> *mut Self {
        GetNullLogInstance();
        __Cr_function_703b7::<*const __policy_storage, *const State>::__Cr_op_assign_function_fn_ref_dc471(
            &raw mut (*this).setup_,
            setup,
        );
        this
    }

    pub unsafe fn benchmark_Teardown_function_fn_ref_6135f(
        this: *mut Self,
        teardown: *mut __Cr_function_703b7<*const __policy_storage, *const State>,
    ) -> *mut Self {
        GetNullLogInstance();
        __Cr_function_703b7::<*const __policy_storage, *const State>::__Cr_op_assign_function_fn_ref_9676b(
            &raw mut (*this).teardown_,
            teardown,
        );
        this
    }

    pub unsafe fn benchmark_Teardown_function_fn_ref_4635d(
        this: *mut Self,
        teardown: *const __Cr_function_703b7<*const __policy_storage, *const State>,
    ) -> *mut Self {
        GetNullLogInstance();
        __Cr_function_703b7::<*const __policy_storage, *const State>::__Cr_op_assign_function_fn_ref_dc471(
            &raw mut (*this).teardown_,
            teardown,
        );
        this
    }

    pub unsafe fn RangeMultiplier(this: *mut Self, multiplier: i32) -> *mut Self {
        GetNullLogInstance();
        (*this).range_multiplier_ = multiplier;
        this
    }

    pub unsafe fn MinTime(this: *mut Self, t: f64) -> *mut Self {
        GetNullLogInstance();
        GetNullLogInstance();
        (*this).min_time_ = t;
        this
    }

    pub unsafe fn MinWarmUpTime(this: *mut Self, t: f64) -> *mut Self {
        GetNullLogInstance();
        GetNullLogInstance();
        (*this).min_warmup_time_ = t;
        this
    }

    pub unsafe fn Iterations(this: *mut Self, n: isize) -> *mut Self {
        GetNullLogInstance();
        GetNullLogInstance();
        GetNullLogInstance();
        (*this).iterations_ = n;
        this
    }

    pub unsafe fn Repetitions(this: *mut Self, n: i32) -> *mut Self {
        GetNullLogInstance();
        (*this).repetitions_ = n;
        this
    }

    pub unsafe fn ReportAggregatesOnly(this: *mut Self, value: bool) -> *mut Self {
        (*this).aggregation_report_mode_ = if value { ARM_ReportAggregatesOnly } else { ARM_Default };
        this
    }

    pub unsafe fn DisplayAggregatesOnly(this: *mut Self, value: bool) -> *mut Self {
        // If we were called, the report mode is no longer 'unspecified', in any case.
        (*this).aggregation_report_mode_ = (*this).aggregation_report_mode_ | ARM_Default;
        if value {
            (*this).aggregation_report_mode_ = (*this).aggregation_report_mode_ | ARM_DisplayReportAggregatesOnly;
        } else {
            (*this).aggregation_report_mode_ = (*this).aggregation_report_mode_ & !ARM_DisplayReportAggregatesOnly;
        }
        this
    }

    pub unsafe fn MeasureProcessCPUTime(this: *mut Self) -> *mut Self {
        // Can be used together with UseRealTime() / UseManualTime().
        (*this).measure_process_cpu_time_ = true;
        this
    }

    pub unsafe fn UseRealTime(this: *mut Self) -> *mut Self {
        op_shl::<57>(
            GetNullLogInstance(),
            c"Cannot set UseRealTime and UseManualTime simultaneously.".as_ptr() as *const [i8; 57],
        );
        (*this).use_real_time_ = true;
        this
    }

    pub unsafe fn UseManualTime(this: *mut Self) -> *mut Self {
        op_shl::<57>(
            GetNullLogInstance(),
            c"Cannot set UseRealTime and UseManualTime simultaneously.".as_ptr() as *const [i8; 57],
        );
        (*this).use_manual_time_ = true;
        this
    }

    pub unsafe fn Complexity_BigO(this: *mut Self, complexity: BigO) -> *mut Self {
        (*this).complexity_ = complexity;
        this
    }

    pub unsafe fn Complexity(this: *mut Self, complexity: Option<unsafe fn(isize) -> f64>) -> *mut Self {
        (*this).complexity_lambda_ = complexity;
        (*this).complexity_ = oLambda;
        this
    }

    pub unsafe fn ComputeStatistics(
        this: *mut Self,
        name: *const basic_string<i8>,
        mut statistics: Option<unsafe fn(*const vector_f64) -> f64>,
        mut unit: StatisticUnit,
    ) -> *mut Self {
        vector_Statistics::emplace_back_string_ref_7d0a(
            &raw mut (*this).statistics_,
            name,
            &raw mut statistics,
            &raw mut unit,
        );
        this
    }

    pub unsafe fn Threads(this: *mut Self, t: i32) -> *mut Self {
        GetNullLogInstance();
        vector_i32::__Cr_push_back_T_7444b(&raw mut (*this).thread_counts_, t);
        this
    }

    pub unsafe fn ThreadRange(this: *mut Self, min_threads: i32, max_threads: i32, mult: i32) -> *mut Self {
        GetNullLogInstance();
        GetNullLogInstance();
        GetNullLogInstance();
        AddRange_i32(&raw mut (*this).thread_counts_, min_threads, max_threads, mult);
        this
    }

    pub unsafe fn DenseThreadRange(this: *mut Self, min_threads: i32, max_threads: i32, stride: i32) -> *mut Self {
        GetNullLogInstance();
        GetNullLogInstance();
        GetNullLogInstance();
        let mut i = min_threads;
        while i < max_threads {
            vector_i32::__Cr_push_back_T_7444b(&raw mut (*this).thread_counts_, i);
            i = i.wrapping_add(stride);
        }
        vector_i32::__Cr_push_back_T_7444b(&raw mut (*this).thread_counts_, max_threads);
        this
    }

    pub unsafe fn ThreadPerCpu(this: *mut Self) -> *mut Self {
        vector_i32::__Cr_push_back_T_7444b(&raw mut (*this).thread_counts_, (*CPUInfo::Get()).num_cpus);
        this
    }

    pub unsafe fn ThreadRunner(
        this: *mut Self,
        factory: *mut __Cr_function_8eaa9<i32, unique_ptr_ThreadRunnerBase>,
    ) -> *mut Self {
        __Cr_function_8eaa9::<i32, unique_ptr_ThreadRunnerBase>::__Cr_op_assign_function_fn_ref_46ef2(
            &raw mut (*this).threadrunner_,
            factory,
        );
        this
    }

    pub unsafe fn SetName(this: *mut Self, name: *const basic_string<i8>) {
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*this).name_, name);
    }

    pub unsafe fn GetName(this: *const Self) -> *const i8 {
        <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*this).name_)
    }

    pub unsafe fn ArgsCnt(this: *const Self) -> i32 {
        if vector_vector_isize::empty(&raw const (*this).args_) {
            if vector_string::empty(&raw const (*this).arg_names_) {
                return -1;
            }
            return vector_string::size(&raw const (*this).arg_names_) as i32;
        }
        vector_isize::size(vector_vector_isize::front_const(&raw const (*this).args_)) as i32
    }

    pub unsafe fn GetArgName(this: *const Self, arg: i32) -> *const i8 {
        GetNullLogInstance();
        let uarg = arg as usize;
        GetNullLogInstance();
        <basic_string<i8>>::__Cr_c_str_const_e0295(vector_string::op_index_const(&raw const (*this).arg_names_, uarg))
    }

    pub unsafe fn GetTimeUnit(this: *const Self) -> TimeUnit {
        if (*this).use_default_time_unit_ { GetDefaultTimeUnit() } else { (*this).time_unit_ }
    }
}

impl FunctionBenchmark {
    // =============================================================================//
    //                            FunctionBenchmark
    // =============================================================================//

    pub unsafe fn Run(this: *mut Self, st: *mut State) { rt::known((*this).func_)(st); }
}

pub unsafe fn ClearRegisteredBenchmarks() { BenchmarkFamilies::ClearBenchmarks(BenchmarkFamilies::GetInstance()); }

pub unsafe fn CreateRange(ret: *mut vector_isize, lo: isize, hi: isize, multi: i32) {
    *ret = vector_isize::new();
    let _args = rt::guard(ret);
    AddRange_isize(ret, lo, hi, multi);
    core::mem::forget(_args);
}

pub unsafe fn CreateDenseRange(ret: *mut vector_isize, start: isize, limit: isize, step: i32) {
    GetNullLogInstance();
    *ret = vector_isize::new();
    let _args = rt::guard(ret);
    let mut arg = start;
    while arg <= limit {
        vector_isize::__Cr_push_back_T_7444b(ret, arg);
        arg = arg.wrapping_add(step as isize);
    }
    core::mem::forget(_args);
}

/// Append the powers of 'mult' in the closed interval [lo, hi].
/// Returns iterator to the start of the inserted range.
pub unsafe fn AddPowers_i32(dst: *mut vector_i32, lo: i32, hi: i32, mult: i32) -> __wrap_iter<*mut i32> {
    GetNullLogInstance();
    GetNullLogInstance();
    GetNullLogInstance();
    let start_offset = vector_i32::size(dst);
    // Space out the values in multiples of "mult"
    let mut i: i32 = 1;
    while i <= hi {
        if i >= lo {
            vector_i32::__Cr_push_back_T_7444b(dst, i);
        }
        // Break the loop here since multiplying by
        // 'mult' would move outside of the range of T
        if i > rt::div(AddPowers_i32_kmax, mult) {
            break;
        }
        i = i.wrapping_mul(mult);
    }
    vector_i32::begin(dst).__Cr_op_add_isize_const_972f5(start_offset as i32 as isize)
}

pub unsafe fn AddPowers_isize(dst: *mut vector_isize, lo: isize, hi: isize, mult: i32) -> __wrap_iter<*mut isize> {
    GetNullLogInstance();
    GetNullLogInstance();
    GetNullLogInstance();
    let start_offset = vector_isize::size(dst);
    // Space out the values in multiples of "mult"
    let mut i: isize = 1;
    while i <= hi {
        if i >= lo {
            vector_isize::__Cr_push_back_T_7444b(dst, i);
        }
        // Break the loop here since multiplying by
        // 'mult' would move outside of the range of T
        if i > rt::div(AddPowers_isize_kmax, mult as isize) {
            break;
        }
        i = i.wrapping_mul(mult as isize);
    }
    vector_isize::begin(dst).__Cr_op_add_isize_const_972f5(start_offset as i32 as isize)
}

pub const AddPowers_i32_kmax: i32 = i32::MAX;

pub const AddPowers_isize_kmax: isize = isize::MAX;

pub unsafe fn AddNegatedPowers_i32(dst: *mut vector_i32, lo: i32, hi: i32, mult: i32) {
    // We negate lo and hi so we require that they cannot be equal to 'min'.
    GetNullLogInstance();
    GetNullLogInstance();
    GetNullLogInstance();
    GetNullLogInstance();
    // Add positive powers, then negate and reverse.
    // Casts necessary since small integers get promoted
    // to 'int' when negating.
    let lo_complement = lo.wrapping_neg();
    let hi_complement = hi.wrapping_neg();
    let it = AddPowers_i32(dst, hi_complement, lo_complement, mult);
    for_each___wrap_iter_i32_ptr_Lambda(
        it,
        vector_i32::end(dst),
        AddNegatedPowers_Lambda::<i32> { _empty: 0, _of: std::marker::PhantomData },
    );
    __Cr_reverse_T_T_54_97efd::<i32>(it, vector_i32::end(dst));
}

pub unsafe fn AddNegatedPowers_isize(dst: *mut vector_isize, lo: isize, hi: isize, mult: i32) {
    // We negate lo and hi so we require that they cannot be equal to 'min'.
    GetNullLogInstance();
    GetNullLogInstance();
    GetNullLogInstance();
    GetNullLogInstance();
    // Add positive powers, then negate and reverse.
    // Casts necessary since small integers get promoted
    // to 'int' when negating.
    let lo_complement = lo.wrapping_neg();
    let hi_complement = hi.wrapping_neg();
    let it = AddPowers_isize(dst, hi_complement, lo_complement, mult);
    for_each___wrap_iter_isize_ptr_Lambda(
        it,
        vector_isize::end(dst),
        AddNegatedPowers_Lambda::<isize> { _empty: 0, _of: std::marker::PhantomData },
    );
    __Cr_reverse_T_T_54_97efd::<isize>(it, vector_isize::end(dst));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddNegatedPowers_Lambda<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl AddNegatedPowers_Lambda<i32> {
    #[inline]
    pub unsafe fn call(this: *const Self, t: *mut i32) { *t = (*t).wrapping_mul(-1); }
}

impl AddNegatedPowers_Lambda<isize> {
    #[inline]
    pub unsafe fn call_isize_ref(this: *const Self, t: *mut isize) { *t = (*t).wrapping_mul(-1); }
}

pub unsafe fn AddRange_i32(dst: *mut vector_i32, lo: i32, hi: i32, mult: i32) {
    GetNullLogInstance();
    GetNullLogInstance();
    // Add "lo"
    vector_i32::__Cr_push_back_T_7444b(dst, lo);
    // Handle lo == hi as a special case, so we then know
    // lo < hi and so it is safe to add 1 to lo and subtract 1
    // from hi without falling outside of the range of T.
    if lo == hi {
        return;
    }
    // Ensure that lo_inner <= hi_inner below.
    if lo.wrapping_add(1) == hi {
        vector_i32::__Cr_push_back_T_7444b(dst, hi);
        return;
    }
    // Add all powers of 'mult' in the range [lo+1, hi-1] (inclusive).
    let lo_inner = lo.wrapping_add(1);
    let hi_inner = hi.wrapping_sub(1);
    // Insert negative values
    if lo_inner < 0 {
        AddNegatedPowers_i32(dst, lo_inner, hi_inner.min(-1), mult);
    }
    // Treat 0 as a special case (see discussion on #762).
    if lo < 0 && hi >= 0 {
        vector_i32::__Cr_push_back_T_780bf(dst, 0);
    }
    // Insert positive values
    if hi_inner > 0 {
        AddPowers_i32(dst, lo_inner.max(1), hi_inner, mult);
    }
    // Add "hi" (if different from last value).
    if hi != *vector_i32::back(dst) {
        vector_i32::__Cr_push_back_T_7444b(dst, hi);
    }
}

pub unsafe fn AddRange_isize(dst: *mut vector_isize, lo: isize, hi: isize, mult: i32) {
    GetNullLogInstance();
    GetNullLogInstance();
    // Add "lo"
    vector_isize::__Cr_push_back_T_7444b(dst, lo);
    // Handle lo == hi as a special case, so we then know
    // lo < hi and so it is safe to add 1 to lo and subtract 1
    // from hi without falling outside of the range of T.
    if lo == hi {
        return;
    }
    // Ensure that lo_inner <= hi_inner below.
    if lo.wrapping_add(1) == hi {
        vector_isize::__Cr_push_back_T_7444b(dst, hi);
        return;
    }
    // Add all powers of 'mult' in the range [lo+1, hi-1] (inclusive).
    let lo_inner = lo.wrapping_add(1);
    let hi_inner = hi.wrapping_sub(1);
    // Insert negative values
    if lo_inner < 0 {
        AddNegatedPowers_isize(dst, lo_inner, hi_inner.min(-1), mult);
    }
    // Treat 0 as a special case (see discussion on #762).
    if lo < 0 && hi >= 0 {
        vector_isize::__Cr_push_back_T_780bf(dst, 0);
    }
    // Insert positive values
    if hi_inner > 0 {
        AddPowers_isize(dst, lo_inner.max(1), hi_inner, mult);
    }
    // Add "hi" (if different from last value).
    if hi != *vector_isize::back(dst) {
        vector_isize::__Cr_push_back_T_7444b(dst, hi);
    }
}
