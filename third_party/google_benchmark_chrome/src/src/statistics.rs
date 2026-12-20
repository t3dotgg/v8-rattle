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

use crate::experimental::fuzztests::modules_fuzztest;
use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::commands::minimize_command::Call;
use crate::experimental::redline::fast::scope::New;
use crate::lib::string;
use crate::lib::algorithm::{count_if, find_if_ptr___wrap_iter, max_element};
use crate::lib::iterator::__wrap_iter;
use crate::lib::map::{MapCounter, MapCounterStat, __map_const_iterator, __map_iterator, eq, ne, ne_tree_const_iterator};
use crate::lib::math::fpclassify;
use crate::lib::memory::UniquePtrStringValueTypeTreeNodeCounterStat;
use crate::lib::split_buffer::__split_buffer;
use crate::lib::string::basic_string;
use crate::lib::tree::{TreeConstIteratorStringValueTypeCounter, TreeIteratorCounterStat, __tree_node};
use crate::lib::utility::{PairStringBasicStringConstCounter, PairStringBasicStringConstCounterStat};
use crate::lib::vector::{VectorBenchmarkReporterRun, VectorF64Allocator, VectorStatistics};
use crate::opaque::{ValueTypeCounter, ValueTypeCounterStat};
use crate::test_::benchmarks::cpp::copies::lib::algorithm::nth_element;
use crate::test_::benchmarks::cpp::copies::lib::numeric::{accumulate, inner_product};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::counter::{Counter, CounterFlags};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::{
    BenchmarkName, BenchmarkReporterRun, RunType,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::{Skipped, StatisticUnit};
use crate::third_party::google_benchmark_chrome::src::src::log::get_null_log_instance;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Closure_3 {
    pub _empty: u8,
}

impl Closure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, v: *const VectorF64Allocator) -> f64 {
        accumulate(VectorF64Allocator::begin_const(v), VectorF64Allocator::end_const(v), 0.0)
    }
}

pub const STATISTICS_SUM: Closure_3 = Closure_3 { _empty: 0 };

pub static STATISTICS_SUM_STATIC: rt::Const<Closure_3> = rt::Const::new(STATISTICS_SUM);

pub unsafe fn statistics_mean(v: *const VectorF64Allocator) -> f64 {
    if VectorF64Allocator::empty(v) {
        return 0.0;
    }
    Closure_3::call(STATISTICS_SUM_STATIC.p(), v) * (1.0 / VectorF64Allocator::size(v) as f64)
}

pub unsafe fn statistics_median(v: *const VectorF64Allocator) -> f64 {
    if VectorF64Allocator::size(v) < 3 {
        return statistics_mean(v);
    }
    rt::object!(copy = VectorF64Allocator::construct_copy(v));
    let center = VectorF64Allocator::begin(copy).add((VectorF64Allocator::size(v) / 2) as isize);
    nth_element(VectorF64Allocator::begin(copy), center, VectorF64Allocator::end(copy));
    // Did we have an odd number of samples?  If yes, then center is the median.
    // If not, then we are looking for the average between center and the value
    // before.  Instead of resorting, we just look for the max value before it,
    // which is not necessarily the element immediately preceding `center` Since
    // `copy` is only partially sorted by `nth_element`.
    if VectorF64Allocator::size(v) % 2 == 1 {
        return *center.deref();
    }
    let center2 = max_element::<__wrap_iter<*mut f64>>(VectorF64Allocator::begin(copy), center);
    (*center.deref() + *center2.deref()) / 2.0
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Closure_4 {
    pub _empty: u8,
}

impl Closure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self, v: *const VectorF64Allocator) -> f64 {
        inner_product(
            VectorF64Allocator::begin_const(v),
            VectorF64Allocator::end_const(v),
            VectorF64Allocator::begin_const(v),
            0.0,
        )
    }
}

/// Return the sum of the squares of this sample set
pub const SUM_SQUARES: Closure_4 = Closure_4 { _empty: 0 };

pub static SUM_SQUARES_STATIC: rt::Const<Closure_4> = rt::Const::new(SUM_SQUARES);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Closure {
    pub _empty: u8,
}

impl Closure {
    #[inline]
    pub unsafe fn call(this: *const Self, dat: f64) -> f64 { dat * dat }
}

pub const SQR: Closure = Closure { _empty: 0 };

pub static SQR_STATIC: rt::Const<Closure> = rt::Const::new(SQR);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Closure_2 {
    pub _empty: u8,
}

impl Closure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, dat: f64) -> f64 {
        // Avoid NaN due to imprecision in the calculations
        if dat < 0.0 {
            return 0.0;
        }
        rt::math::sqrt(dat)
    }
}

pub const SQRT: Closure_2 = Closure_2 { _empty: 0 };

pub static SQRT_STATIC: rt::Const<Closure_2> = rt::Const::new(SQRT);

pub unsafe fn statistics_std_dev(v: *const VectorF64Allocator) -> f64 {
    let mean = statistics_mean(v);
    if VectorF64Allocator::empty(v) {
        return mean;
    }
    // Sample standard deviation is undefined for n = 1
    if VectorF64Allocator::size(v) == 1 {
        return 0.0;
    }
    let avg_squares = Closure_4::call(SUM_SQUARES_STATIC.p(), v) * (1.0 / VectorF64Allocator::size(v) as f64);
    Closure_2::call(
        SQRT_STATIC.p(),
        VectorF64Allocator::size(v) as f64 / (VectorF64Allocator::size(v) as f64 - 1.0)
            * (avg_squares - Closure::call(SQR_STATIC.p(), mean)),
    )
}

pub unsafe fn statistics_cv(v: *const VectorF64Allocator) -> f64 {
    if VectorF64Allocator::size(v) < 2 {
        return 0.0;
    }
    let stddev = statistics_std_dev(v);
    let mean = statistics_mean(v);
    if fpclassify(mean) == 2 {
        return 0.0;
    }
    stddev / mean
}

pub unsafe fn compute_stats(ret: *mut VectorBenchmarkReporterRun, reports: *const VectorBenchmarkReporterRun) {
    *ret = VectorBenchmarkReporterRun::new();
    let _results = rt::guard(ret);
    let is_successful = ComputeStatsClosure { _empty: 0 };
    let successful_run = find_if_ptr___wrap_iter::<*const BenchmarkReporterRun, ComputeStatsClosure>(
        VectorBenchmarkReporterRun::begin_const(reports),
        VectorBenchmarkReporterRun::end_const(reports),
        is_successful,
    );
    let successful_count = count_if::<__wrap_iter<*const BenchmarkReporterRun>, ComputeStatsClosure>(
        VectorBenchmarkReporterRun::begin_const(reports),
        VectorBenchmarkReporterRun::end_const(reports),
        is_successful,
    ) as usize;
    if successful_count < 2 {
        // We don't report aggregated data if there was a single run.
        core::mem::forget(_results);
        return;
    }
    // Accumulators.
    rt::scoped!(VectorF64Allocator, real_accumulated_time_stat = VectorF64Allocator::new());
    rt::scoped!(VectorF64Allocator, cpu_accumulated_time_stat = VectorF64Allocator::new());
    VectorF64Allocator::reserve(&raw mut real_accumulated_time_stat, successful_count);
    VectorF64Allocator::reserve(&raw mut cpu_accumulated_time_stat, successful_count);
    // All repetitions should be run with the same number of iterations so we
    // can take this information from the first benchmark.
    let run_iterations = (*successful_run.arrow()).iterations;
    // create stats for user counters
    rt::object!(counter_stats = MapCounterStat::construct());
    for r in rt::each(
        VectorBenchmarkReporterRun::begin_const(reports).__i,
        VectorBenchmarkReporterRun::end_const(reports).__i,
    ) {
        if !ComputeStatsClosure::call(&raw const is_successful, r) {
            continue;
        }
        let mut begin = MapCounter::begin_const(&raw const (*r).counters);
        let end = MapCounter::end_const(&raw const (*r).counters);
        while ne_tree_const_iterator::<
            basic_string<i8>,
            Counter,
            __tree_node<ValueTypeCounter, PairStringBasicStringConstCounter>,
        >(begin, end)
        {
            let cnt = __map_const_iterator::<TreeConstIteratorStringValueTypeCounter>::deref(&raw const begin);
            let mut it = MapCounterStat::find(counter_stats, &raw const (*cnt).first);
            if eq::<
                basic_string<i8>,
                CounterStat,
                __tree_node<ValueTypeCounterStat, PairStringBasicStringConstCounterStat>,
            >(it, MapCounterStat::end(counter_stats))
            {
                it = MapCounterStat::emplace::<
                    *const basic_string<i8>,
                    *mut CounterStat,
                    __tree_node<ValueTypeCounterStat, PairStringBasicStringConstCounterStat>,
                    *const basic_string<i8>,
                    CounterStat,
                    (),
                    (),
                    UniquePtrStringValueTypeTreeNodeCounterStat,
                >(
                    counter_stats,
                    &raw const (*cnt).first,
                    &mut rt::scoped(CounterStat { c: (*cnt).second, s: VectorF64Allocator::new() }).0,
                )
                .first;
                VectorF64Allocator::reserve(
                    &raw mut (*__map_iterator::<TreeIteratorCounterStat>::arrow(&raw const it)).second.s,
                    successful_count,
                );
            } else {
                get_null_log_instance();
            }
            __map_const_iterator::<TreeConstIteratorStringValueTypeCounter>::inc(&raw mut begin);
        }
    }
    // Populate the accumulators.
    for run in rt::each(
        VectorBenchmarkReporterRun::begin_const(reports).__i,
        VectorBenchmarkReporterRun::end_const(reports).__i,
    ) {
        get_null_log_instance();
        if !ComputeStatsClosure::call(&raw const is_successful, run) {
            continue;
        }
        get_null_log_instance();
        VectorF64Allocator::emplace_back_4::<__split_buffer<f64>>(
            &raw mut real_accumulated_time_stat,
            (*run).real_accumulated_time,
        );
        VectorF64Allocator::emplace_back_4::<__split_buffer<f64>>(
            &raw mut cpu_accumulated_time_stat,
            (*run).cpu_accumulated_time,
        );
        // user counters
        let mut begin = MapCounter::begin_const(&raw const (*run).counters);
        let end = MapCounter::end_const(&raw const (*run).counters);
        while ne_tree_const_iterator::<
            basic_string<i8>,
            Counter,
            __tree_node<ValueTypeCounter, PairStringBasicStringConstCounter>,
        >(begin, end)
        {
            let cnt = __map_const_iterator::<TreeConstIteratorStringValueTypeCounter>::deref(&raw const begin);
            let mut it = MapCounterStat::find(counter_stats, &raw const (*cnt).first);
            get_null_log_instance();
            VectorF64Allocator::emplace_back_counter(
                &raw mut (*__map_iterator::<TreeIteratorCounterStat>::arrow(&raw const it)).second.s,
                &raw const (*cnt).second,
            );
            __map_const_iterator::<TreeConstIteratorStringValueTypeCounter>::inc(&raw mut begin);
        }
    }
    // Only add label if it is same for all runs
    rt::object!(
        basic_string<i8>,
        report_label = <basic_string<i8>>::construct_copy(&raw const (*successful_run.arrow()).report_label)
    );
    for run in rt::each(
        VectorBenchmarkReporterRun::begin_const(reports).__i,
        VectorBenchmarkReporterRun::end_const(reports).__i,
    ) {
        if !ComputeStatsClosure::call(&raw const is_successful, run) {
            continue;
        }
        if !string::eq(&raw const (*run).report_label, report_label) {
            <basic_string<i8>>::assign_str_2(report_label, rt::EMPTY.as_ptr());
            break;
        }
    }
    let iteration_rescale_factor = successful_count as f64 / run_iterations as f64;
    let range = (*successful_run.arrow()).statistics;
    for stat in rt::each(VectorStatistics::begin_const(range).__i, VectorStatistics::end_const(range).__i) {
        // Get the data from the accumulator to BenchmarkReporter::Run's.
        rt::object!(data = BenchmarkReporterRun::construct());
        BenchmarkName::assign(&raw mut (*data).run_name, &raw const (*successful_run.arrow()).run_name);
        (*data).family_index = (*successful_run.arrow()).family_index;
        (*data).per_family_instance_index = (*successful_run.arrow()).per_family_instance_index;
        (*data).run_type = RunType::RT_Aggregate;
        (*data).threads = (*successful_run.arrow()).threads;
        (*data).repetitions = (*successful_run.arrow()).repetitions;
        (*data).repetition_index = BenchmarkReporterRun::NO_REPETITION_INDEX;
        <basic_string<i8>>::assign_str_str_2(&raw mut (*data).aggregate_name, &raw const (*stat).name);
        (*data).aggregate_unit = (*stat).unit;
        <basic_string<i8>>::assign_str_str_2(&raw mut (*data).report_label, report_label);
        // It is incorrect to say that an aggregate is computed over
        // run's iterations, because those iterations already got averaged.
        // Similarly, if there are N repetitions with 1 iterations each,
        // an aggregate will be computed over N measurements, not 1.
        // Thus it is best to simply use the count of separate reports.
        (*data).iterations = successful_count as isize;
        (*data).real_accumulated_time = rt::known((*stat).compute)(&raw const real_accumulated_time_stat);
        (*data).cpu_accumulated_time = rt::known((*stat).compute)(&raw const cpu_accumulated_time_stat);
        if matches!((*data).aggregate_unit, StatisticUnit::Time) {
            // We will divide these times by data.iterations when reporting, but the
            // data.iterations is not necessarily the scale of these measurements,
            // because in each repetition, these timers are sum over all the iters.
            // And if we want to say that the stats are over N repetitions and not
            // M iterations, we need to multiply these by (N/M).
            (*data).real_accumulated_time *= iteration_rescale_factor;
            (*data).cpu_accumulated_time *= iteration_rescale_factor;
        }
        (*data).time_unit = (*successful_run.arrow()).time_unit;
        // user counters
        let mut begin = MapCounterStat::begin(counter_stats);
        let end = MapCounterStat::end(counter_stats);
        while ne::<
            basic_string<i8>,
            CounterStat,
            __tree_node<ValueTypeCounterStat, PairStringBasicStringConstCounterStat>,
        >(begin, end)
        {
            let kv = __map_iterator::<TreeIteratorCounterStat>::deref(&raw const begin)
                as *const PairStringBasicStringConstCounterStat;
            // Do *NOT* rescale the custom counters. They are already properly scaled.
            let uc_stat: f64 = rt::known((*stat).compute)(&raw const (*kv).second.s);
            let c = Counter::new(
                uc_stat,
                (*MapCounterStat::index(counter_stats, &raw const (*kv).first)).c.flags,
                (*MapCounterStat::index(counter_stats, &raw const (*kv).first)).c.one_k,
            );
            *MapCounter::index(&raw mut (*data).counters, &raw const (*kv).first) = c;
            __map_iterator::<TreeIteratorCounterStat>::inc(&raw mut begin);
        }
        VectorBenchmarkReporterRun::push_back_2(ret, data);
    }
    core::mem::forget(_results);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ComputeStatsClosure {
    pub _empty: u8,
}

impl ComputeStatsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, run: *const BenchmarkReporterRun) -> bool {
        matches!((*run).skipped, Skipped::NotSkipped)
    }
}

/// create stats for user counters
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CounterStat {
    pub c: Counter,
    pub s: VectorF64Allocator,
}

impl CounterStat {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { c: Counter::new(0.0, CounterFlags::Defaults, Counter::IS1000), s: VectorF64Allocator::new() }
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self { c: (*p1).c, s: VectorF64Allocator::new_move(&raw mut (*p1).s) }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorF64Allocator::destroy(&raw mut (*this).s); }
}

impl rt::Destroy for CounterStat {
    #[inline(always)]
    unsafe fn destroy(this: *mut CounterStat) { CounterStat::destroy(this) }
}

impl Call<*const BenchmarkReporterRun, bool, 0, (), 0> for ComputeStatsClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, run: *const BenchmarkReporterRun) -> bool { ComputeStatsClosure::call(this, run) }
}

impl New for CounterStat {
    #[inline(always)]
    unsafe fn new() -> Self { CounterStat::new() }
}

impl modules_fuzztest::New<*mut CounterStat, false, (), (), (), false> for CounterStat {
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { CounterStat::new_move(p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for CounterStat {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { CounterStat::destroy(this) }
}
