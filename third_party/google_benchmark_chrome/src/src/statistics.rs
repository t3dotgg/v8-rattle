// Copyright 2016 Ismael Jimenez Martinez. All rights reserved.
// Copyright 2017 Roman Lebedev. All rights reserved.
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
// From third_party/google_benchmark_chrome/src/src/statistics.cc

use crate::lib::__algorithm::nth_element::nth_element___wrap_iter_f64_ptr;
use crate::lib::__numeric::inner_product::inner_product_22e3;
use crate::lib::__tree::{__Cr___tree_node_c55ed, __tree_const_iterator_f38d, __tree_iterator_c21f};
use crate::lib::__utility::pair::{pair_const_string_Counter, pair_const_string_CounterStat};
use crate::lib::__vector::vector::{vector_Run, vector_Statistics, vector_f64};
use crate::lib::map::{
    UserCounters, __Cr_op_eq_T_T_414b9, __Cr_op_ne_T_T_02a41, __Cr_op_ne_T_T_c0603, __map_const_iterator,
    __map_iterator, map_string_CounterStat,
};
use crate::lib::math::fpclassify;
use crate::lib::string::{basic_string, op_eq_i8_char_traits_i8_allocator_i8_string_ref};
use crate::opaque::{__value_type_string_Counter, __value_type_string_CounterStat};
use crate::test_::benchmarks::cpp::copies::lib::__algorithm::count_if::count_if___wrap_iter_const_Run_ptr_Lambda;
use crate::test_::benchmarks::cpp::copies::lib::__algorithm::find_if::find_if___wrap_iter_const_Run_ptr_Lambda;
use crate::test_::benchmarks::cpp::copies::lib::__algorithm::max_element::max_element___wrap_iter_f64_ptr;
use crate::test_::benchmarks::cpp::copies::lib::__numeric::accumulate::accumulate___wrap_iter_const_f64_ptr_f64;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::counter::Counter;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::{BenchmarkName, BenchmarkReporter_Run};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::{NotSkipped, kTime};
use crate::third_party::google_benchmark_chrome::src::src::log::GetNullLogInstance;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Lambda_31 {
    pub _empty: u8,
}

impl Lambda_31 {
    #[inline]
    pub unsafe fn call(this: *const Self, v: *const vector_f64) -> f64 {
        accumulate___wrap_iter_const_f64_ptr_f64(vector_f64::begin_const(v), vector_f64::end_const(v), 0.0)
    }
}

pub const StatisticsSum: Lambda_31 = Lambda_31 { _empty: 0 };

pub static StatisticsSum_: rt::Const<Lambda_31> = rt::Const::new(StatisticsSum);

pub unsafe fn StatisticsMean(v: *const vector_f64) -> f64 {
    if vector_f64::empty(v) {
        return 0.0;
    }
    Lambda_31::call(StatisticsSum_.p(), v) * (1.0 / vector_f64::size(v) as f64)
}

pub unsafe fn StatisticsMedian(v: *const vector_f64) -> f64 {
    if vector_f64::size(v) < 3 {
        return StatisticsMean(v);
    }
    rt::local!(copy, vector_f64);
    vector_f64::__Cr_ctor_T_b7b0f(copy, v);
    let _copy = rt::guard(copy);
    let center = vector_f64::begin(copy).__Cr_op_add_isize_const_972f5((vector_f64::size(v) / 2) as isize);
    nth_element___wrap_iter_f64_ptr(vector_f64::begin(copy), center, vector_f64::end(copy));
    // Did we have an odd number of samples?  If yes, then center is the median.
    // If not, then we are looking for the average between center and the value
    // before.  Instead of resorting, we just look for the max value before it,
    // which is not necessarily the element immediately preceding `center` Since
    // `copy` is only partially sorted by `nth_element`.
    if vector_f64::size(v) % 2 == 1 {
        return *center.op_deref();
    }
    let center2 = max_element___wrap_iter_f64_ptr(vector_f64::begin(copy), center);
    (*center.op_deref() + *center2.op_deref()) / 2.0
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Lambda_64 {
    pub _empty: u8,
}

impl Lambda_64 {
    #[inline]
    pub unsafe fn call(this: *const Self, v: *const vector_f64) -> f64 {
        inner_product_22e3(vector_f64::begin_const(v), vector_f64::end_const(v), vector_f64::begin_const(v), 0.0)
    }
}

/// Return the sum of the squares of this sample set
pub const SumSquares: Lambda_64 = Lambda_64 { _empty: 0 };

pub static SumSquares_: rt::Const<Lambda_64> = rt::Const::new(SumSquares);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Lambda_68 {
    pub _empty: u8,
}

impl Lambda_68 {
    #[inline]
    pub unsafe fn call(this: *const Self, dat: f64) -> f64 { dat * dat }
}

pub const Sqr: Lambda_68 = Lambda_68 { _empty: 0 };

pub static Sqr_: rt::Const<Lambda_68> = rt::Const::new(Sqr);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Lambda_69 {
    pub _empty: u8,
}

impl Lambda_69 {
    #[inline]
    pub unsafe fn call(this: *const Self, dat: f64) -> f64 {
        // Avoid NaN due to imprecision in the calculations
        if dat < 0.0 {
            return 0.0;
        }
        rt::math::sqrt(dat)
    }
}

pub const Sqrt: Lambda_69 = Lambda_69 { _empty: 0 };

pub static Sqrt_: rt::Const<Lambda_69> = rt::Const::new(Sqrt);

pub unsafe fn StatisticsStdDev(v: *const vector_f64) -> f64 {
    let mean = StatisticsMean(v);
    if vector_f64::empty(v) {
        return mean;
    }
    // Sample standard deviation is undefined for n = 1
    if vector_f64::size(v) == 1 {
        return 0.0;
    }
    let avg_squares = Lambda_64::call(SumSquares_.p(), v) * (1.0 / vector_f64::size(v) as f64);
    Lambda_69::call(
        Sqrt_.p(),
        vector_f64::size(v) as f64 / (vector_f64::size(v) as f64 - 1.0)
            * (avg_squares - Lambda_68::call(Sqr_.p(), mean)),
    )
}

pub unsafe fn StatisticsCV(v: *const vector_f64) -> f64 {
    if vector_f64::size(v) < 2 {
        return 0.0;
    }
    let stddev = StatisticsStdDev(v);
    let mean = StatisticsMean(v);
    if fpclassify(mean) == 2 {
        return 0.0;
    }
    stddev / mean
}

pub unsafe fn ComputeStats(ret: *mut vector_Run, reports: *const vector_Run) {
    *ret = vector_Run::new();
    let _results = rt::guard(ret);
    let is_successful = ComputeStats_Lambda { _empty: 0 };
    let successful_run = find_if___wrap_iter_const_Run_ptr_Lambda(
        vector_Run::begin_const(reports),
        vector_Run::end_const(reports),
        is_successful,
    );
    let successful_count = count_if___wrap_iter_const_Run_ptr_Lambda(
        vector_Run::begin_const(reports),
        vector_Run::end_const(reports),
        is_successful,
    ) as usize;
    if successful_count < 2 {
        // We don't report aggregated data if there was a single run.
        core::mem::forget(_results);
        return;
    }
    // Accumulators.
    let mut real_accumulated_time_stat = vector_f64::new();
    let _real_accumulated_time_stat = rt::guard(&raw mut real_accumulated_time_stat);
    let mut cpu_accumulated_time_stat = vector_f64::new();
    let _cpu_accumulated_time_stat = rt::guard(&raw mut cpu_accumulated_time_stat);
    vector_f64::__Cr_reserve_usize_4df19(&raw mut real_accumulated_time_stat, successful_count);
    vector_f64::__Cr_reserve_usize_4df19(&raw mut cpu_accumulated_time_stat, successful_count);
    // All repetitions should be run with the same number of iterations so we
    // can take this information from the first benchmark.
    let run_iterations = (*successful_run.op_arrow()).iterations;
    // create stats for user counters
    rt::local!(counter_stats, map_string_CounterStat);
    map_string_CounterStat::ctor(counter_stats);
    let _counter_stats = rt::guard(counter_stats);
    for r in rt::each(vector_Run::begin_const(reports).__i_, vector_Run::end_const(reports).__i_) {
        if !ComputeStats_Lambda::call(&raw const is_successful, r) {
            continue;
        }
        let mut begin_2 = UserCounters::begin_const::<
            __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
        >(&raw const (*r).counters);
        let end_2 = UserCounters::end_const::<
            __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
        >(&raw const (*r).counters);
        while __Cr_op_ne_T_T_02a41::<
            basic_string<i8>,
            Counter,
            __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
        >(begin_2, end_2)
        {
            let cnt = __map_const_iterator::<__tree_const_iterator_f38d>::__Cr_op_deref_const_ff0ab(&raw const begin_2);
            let mut it = map_string_CounterStat::__Cr_find_string_ref_ad113(counter_stats, &raw const (*cnt).first);
            if __Cr_op_eq_T_T_414b9::<
                basic_string<i8>,
                ComputeStats_CounterStat,
                __Cr___tree_node_c55ed<__value_type_string_CounterStat, pair_const_string_CounterStat>,
            >(
                it,
                map_string_CounterStat::end::<
                    __Cr___tree_node_c55ed<__value_type_string_CounterStat, pair_const_string_CounterStat>,
                >(counter_stats),
            ) {
                it = map_string_CounterStat::emplace_string_ref_CounterStat(
                    counter_stats,
                    &raw const (*cnt).first,
                    &mut rt::scoped(ComputeStats_CounterStat { c: (*cnt).second, s: vector_f64::new() }).0,
                )
                .first;
                vector_f64::__Cr_reserve_usize_4df19(
                    &raw mut (*__map_iterator::<__tree_iterator_c21f>::__Cr_op_arrow_const_f7497(&raw const it))
                        .second
                        .s,
                    successful_count,
                );
            } else {
                GetNullLogInstance();
            }
            __map_const_iterator::<__tree_const_iterator_f38d>::op_inc(&raw mut begin_2);
        }
    }
    // Populate the accumulators.
    for run in rt::each(vector_Run::begin_const(reports).__i_, vector_Run::end_const(reports).__i_) {
        GetNullLogInstance();
        if !ComputeStats_Lambda::call(&raw const is_successful, run) {
            continue;
        }
        GetNullLogInstance();
        vector_f64::__Cr_emplace_back_T_1091_2584d(&raw mut real_accumulated_time_stat, (*run).real_accumulated_time);
        vector_f64::__Cr_emplace_back_T_1091_2584d(&raw mut cpu_accumulated_time_stat, (*run).cpu_accumulated_time);
        // user counters
        let mut begin_4 = UserCounters::begin_const::<
            __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
        >(&raw const (*run).counters);
        let end_4 = UserCounters::end_const::<
            __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
        >(&raw const (*run).counters);
        while __Cr_op_ne_T_T_02a41::<
            basic_string<i8>,
            Counter,
            __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
        >(begin_4, end_4)
        {
            let cnt = __map_const_iterator::<__tree_const_iterator_f38d>::__Cr_op_deref_const_ff0ab(&raw const begin_4);
            let mut it = map_string_CounterStat::__Cr_find_string_ref_ad113(counter_stats, &raw const (*cnt).first);
            GetNullLogInstance();
            vector_f64::emplace_back_Counter_ref(
                &raw mut (*__map_iterator::<__tree_iterator_c21f>::__Cr_op_arrow_const_f7497(&raw const it)).second.s,
                &raw const (*cnt).second,
            );
            __map_const_iterator::<__tree_const_iterator_f38d>::op_inc(&raw mut begin_4);
        }
    }
    // Only add label if it is same for all runs
    rt::local!(report_label, basic_string<i8>);
    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(report_label, &raw const (*successful_run.op_arrow()).report_label);
    let _report_label = rt::guard(report_label);
    for run in rt::each(vector_Run::begin_const(reports).__i_, vector_Run::end_const(reports).__i_) {
        if !ComputeStats_Lambda::call(&raw const is_successful, run) {
            continue;
        }
        if !op_eq_i8_char_traits_i8_allocator_i8_string_ref(&raw const (*run).report_label, report_label) {
            <basic_string<i8>>::op_assign_i8_ptr(report_label, rt::EMPTY.as_ptr());
            break;
        }
    }
    let iteration_rescale_factor = successful_count as f64 / run_iterations as f64;
    let range_6 = (*successful_run.op_arrow()).statistics;
    for Stat in rt::each(vector_Statistics::begin_const(range_6).__i_, vector_Statistics::end_const(range_6).__i_) {
        // Get the data from the accumulator to BenchmarkReporter::Run's.
        rt::local!(data, BenchmarkReporter_Run);
        BenchmarkReporter_Run::ctor(data);
        let _data = rt::guard(data);
        BenchmarkName::benchmark_op_assign_BenchmarkName_ref_a7314(
            &raw mut (*data).run_name,
            &raw const (*successful_run.op_arrow()).run_name,
        );
        (*data).family_index = (*successful_run.op_arrow()).family_index;
        (*data).per_family_instance_index = (*successful_run.op_arrow()).per_family_instance_index;
        (*data).run_type = BenchmarkReporter_Run::RT_Aggregate;
        (*data).threads = (*successful_run.op_arrow()).threads;
        (*data).repetitions = (*successful_run.op_arrow()).repetitions;
        (*data).repetition_index = BenchmarkReporter_Run::no_repetition_index;
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*data).aggregate_name, &raw const (*Stat).name_);
        (*data).aggregate_unit = (*Stat).unit_;
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*data).report_label, report_label);
        // It is incorrect to say that an aggregate is computed over
        // run's iterations, because those iterations already got averaged.
        // Similarly, if there are N repetitions with 1 iterations each,
        // an aggregate will be computed over N measurements, not 1.
        // Thus it is best to simply use the count of separate reports.
        (*data).iterations = successful_count as isize;
        (*data).real_accumulated_time = rt::known((*Stat).compute_)(&raw const real_accumulated_time_stat);
        (*data).cpu_accumulated_time = rt::known((*Stat).compute_)(&raw const cpu_accumulated_time_stat);
        if (*data).aggregate_unit == kTime {
            // We will divide these times by data.iterations when reporting, but the
            // data.iterations is not necessarily the scale of these measurements,
            // because in each repetition, these timers are sum over all the iters.
            // And if we want to say that the stats are over N repetitions and not
            // M iterations, we need to multiply these by (N/M).
            (*data).real_accumulated_time *= iteration_rescale_factor;
            (*data).cpu_accumulated_time *= iteration_rescale_factor;
        }
        (*data).time_unit = (*successful_run.op_arrow()).time_unit;
        // user counters
        let mut begin_7 = map_string_CounterStat::begin::<
            __Cr___tree_node_c55ed<__value_type_string_CounterStat, pair_const_string_CounterStat>,
        >(counter_stats);
        let end_7 = map_string_CounterStat::end::<
            __Cr___tree_node_c55ed<__value_type_string_CounterStat, pair_const_string_CounterStat>,
        >(counter_stats);
        while __Cr_op_ne_T_T_c0603::<
            basic_string<i8>,
            ComputeStats_CounterStat,
            __Cr___tree_node_c55ed<__value_type_string_CounterStat, pair_const_string_CounterStat>,
        >(begin_7, end_7)
        {
            let kv = __map_iterator::<__tree_iterator_c21f>::__Cr_op_deref_const_c8ca7(&raw const begin_7)
                as *const pair_const_string_CounterStat;
            // Do *NOT* rescale the custom counters. They are already properly scaled.
            let uc_stat: f64 = rt::known((*Stat).compute_)(&raw const (*kv).second.s);
            let c = Counter::new(
                uc_stat,
                (*map_string_CounterStat::__Cr_op_index_string_ref_2fe07(counter_stats, &raw const (*kv).first))
                    .c
                    .flags,
                (*map_string_CounterStat::__Cr_op_index_string_ref_2fe07(counter_stats, &raw const (*kv).first)).c.oneK,
            );
            *UserCounters::__Cr_op_index_string_ref_d70c5(&raw mut (*data).counters, &raw const (*kv).first) = c;
            __map_iterator::<__tree_iterator_c21f>::op_inc(&raw mut begin_7);
        }
        vector_Run::push_back_Run_ref(ret, data);
    }
    core::mem::forget(_results);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ComputeStats_Lambda {
    pub _empty: u8,
}

impl ComputeStats_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, run: *const BenchmarkReporter_Run) -> bool { (*run).skipped == NotSkipped }
}

/// create stats for user counters
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ComputeStats_CounterStat {
    pub c: Counter,
    pub s: vector_f64,
}

impl rt::Destroy for ComputeStats_CounterStat {
    #[inline(always)]
    unsafe fn destroy(this: *mut ComputeStats_CounterStat) { ComputeStats_CounterStat::dtor(this) }
}

impl ComputeStats_CounterStat {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { c: Counter::new(0.0, Counter::kDefaults, Counter::kIs1000), s: vector_f64::new() }
    }

    #[inline]
    pub unsafe fn new_CounterStat_ref(p1: *mut Self) -> Self {
        Self { c: (*p1).c, s: vector_f64::__Cr_new_T_8c437(&raw mut (*p1).s) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_f64::__Cr_dtor_6810b(&raw mut (*this).s); }
}
