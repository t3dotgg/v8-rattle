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

use crate::include::v8_maybe::{Destroy, New, NewWithZone};
use crate::lib::algorithm::max_element;
use crate::lib::iterator::__wrap_iter;
use crate::lib::map::{
    MapConstIteratorCounter, MapCounterStat, MapIteratorCounterStat, UserCounters, eq, ne, ne_tree_const_iterator,
};
use crate::lib::math::fpclassify;
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::tree::{TreeNodeCounter, TreeNodeCounterStat};
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::test_::benchmarks::cpp::copies::lib::algorithm::{count_if, find_if, nth_element};
use crate::test_::benchmarks::cpp::copies::lib::numeric::{accumulate, inner_product};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::counter::{Counter, CounterFlags};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::{
    BenchmarkName, BenchmarkReporterRun, RunType,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::{Skipped, StatisticUnit, Statistics};
use crate::third_party::google_benchmark_chrome::src::src::log::get_null_log_instance;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Closure_3 {
    pub _empty: u8,
}

impl Closure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, v: *const vector<f64, allocator<f64>>) -> f64 {
        accumulate(vector::<f64, allocator<f64>>::begin(v), vector::<f64, allocator<f64>>::end(v), 0.0)
    }
}

pub const STATISTICS_SUM: Closure_3 = Closure_3 { _empty: 0 };

pub static STATISTICS_SUM_STATIC: rt::Const<Closure_3> = rt::Const::new(STATISTICS_SUM);

pub unsafe fn statistics_mean(v: *const vector<f64, allocator<f64>>) -> f64 {
    if vector::<f64, allocator<f64>>::empty(v) {
        return 0.0;
    }
    Closure_3::call(STATISTICS_SUM_STATIC.p(), v) * (1.0 / vector::<f64, allocator<f64>>::size(v) as f64)
}

pub unsafe fn statistics_median(v: *const vector<f64, allocator<f64>>) -> f64 {
    if vector::<f64, allocator<f64>>::size(v) < 3 {
        return statistics_mean(v);
    }
    rt::scoped!(vector<f64, allocator<f64>>, copy = vector::<f64, allocator<f64>>::new_copy(v));
    let center = vector::<f64, allocator<f64>>::begin_mut(&raw mut copy)
        .add((vector::<f64, allocator<f64>>::size(v) / 2) as isize);
    nth_element(
        vector::<f64, allocator<f64>>::begin_mut(&raw mut copy),
        center,
        vector::<f64, allocator<f64>>::end_mut(&raw mut copy),
    );
    // Did we have an odd number of samples?  If yes, then center is the median.
    // If not, then we are looking for the average between center and the value
    // before.  Instead of resorting, we just look for the max value before it,
    // which is not necessarily the element immediately preceding `center` Since
    // `copy` is only partially sorted by `nth_element`.
    if vector::<f64, allocator<f64>>::size(v) % 2 == 1 {
        return *center.deref();
    }
    let center2 = max_element::<__wrap_iter<*mut f64>>(vector::<f64, allocator<f64>>::begin_mut(&raw mut copy), center);
    (*center.deref() + *center2.deref()) / 2.0
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Closure_4 {
    pub _empty: u8,
}

impl Closure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self, v: *const vector<f64, allocator<f64>>) -> f64 {
        inner_product(
            vector::<f64, allocator<f64>>::begin(v),
            vector::<f64, allocator<f64>>::end(v),
            vector::<f64, allocator<f64>>::begin(v),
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

pub unsafe fn statistics_std_dev(v: *const vector<f64, allocator<f64>>) -> f64 {
    let mean = statistics_mean(v);
    if vector::<f64, allocator<f64>>::empty(v) {
        return mean;
    }
    // Sample standard deviation is undefined for n = 1
    if vector::<f64, allocator<f64>>::size(v) == 1 {
        return 0.0;
    }
    let avg_squares =
        Closure_4::call(SUM_SQUARES_STATIC.p(), v) * (1.0 / vector::<f64, allocator<f64>>::size(v) as f64);
    Closure_2::call(
        SQRT_STATIC.p(),
        vector::<f64, allocator<f64>>::size(v) as f64 / (vector::<f64, allocator<f64>>::size(v) as f64 - 1.0)
            * (avg_squares - Closure::call(SQR_STATIC.p(), mean)),
    )
}

pub unsafe fn statistics_cv(v: *const vector<f64, allocator<f64>>) -> f64 {
    if vector::<f64, allocator<f64>>::size(v) < 2 {
        return 0.0;
    }
    let stddev = statistics_std_dev(v);
    let mean = statistics_mean(v);
    if fpclassify(mean) == 2 {
        return 0.0;
    }
    stddev / mean
}

pub unsafe fn compute_stats(
    ret: *mut vector<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>,
    reports: *const vector<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>,
) {
    *ret = vector::<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>::new();
    let _results = rt::guard(ret);
    let is_successful = |run: *const BenchmarkReporterRun| matches!((*run).skipped, Skipped::NotSkipped);
    let successful_run = find_if(
        vector::<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>::begin(reports),
        vector::<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>::end(reports),
        is_successful,
    );
    let successful_count = count_if(
        vector::<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>::begin(reports),
        vector::<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>::end(reports),
        is_successful,
    ) as usize;
    if successful_count < 2 {
        // We don't report aggregated data if there was a single run.
        core::mem::forget(_results);
        return;
    }
    // Accumulators.
    rt::scoped!(vector<f64, allocator<f64>>, real_accumulated_time_stat = vector::<f64, allocator<f64>>::new());
    rt::scoped!(vector<f64, allocator<f64>>, cpu_accumulated_time_stat = vector::<f64, allocator<f64>>::new());
    vector::<f64, allocator<f64>>::reserve(&raw mut real_accumulated_time_stat, successful_count);
    vector::<f64, allocator<f64>>::reserve(&raw mut cpu_accumulated_time_stat, successful_count);
    // All repetitions should be run with the same number of iterations so we
    // can take this information from the first benchmark.
    let run_iterations = (*successful_run.arrow()).iterations;
    // create stats for user counters
    rt::object!(counter_stats = MapCounterStat::construct());
    for r in rt::each(
        vector::<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>::begin(reports).__i,
        vector::<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>::end(reports).__i,
    ) {
        if !is_successful(r) {
            continue;
        }
        let mut begin = UserCounters::begin(&raw const (*r).counters);
        let end = UserCounters::end(&raw const (*r).counters);
        while ne_tree_const_iterator::<string, Counter, TreeNodeCounter>(begin, end) {
            let cnt = MapConstIteratorCounter::deref(&raw const begin);
            let mut it = MapCounterStat::find_mut_string(counter_stats, &raw const (*cnt).first);
            if eq::<string, CounterStat, TreeNodeCounterStat>(it, MapCounterStat::end_mut(counter_stats)) {
                it = MapCounterStat::emplace_counter_stat(
                    counter_stats,
                    &raw const (*cnt).first,
                    &mut rt::scoped(CounterStat { c: (*cnt).second, s: vector::<f64, allocator<f64>>::new() }).0,
                )
                .first;
                vector::<f64, allocator<f64>>::reserve(
                    &raw mut (*MapIteratorCounterStat::arrow(&raw const it)).second.s,
                    successful_count,
                );
            } else {
                get_null_log_instance();
            }
            MapConstIteratorCounter::inc(&raw mut begin);
        }
    }
    // Populate the accumulators.
    for run in rt::each(
        vector::<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>::begin(reports).__i,
        vector::<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>::end(reports).__i,
    ) {
        get_null_log_instance();
        if !is_successful(run) {
            continue;
        }
        get_null_log_instance();
        vector::<f64, allocator<f64>>::emplace_back_13(
            &raw mut real_accumulated_time_stat,
            (*run).real_accumulated_time,
        );
        vector::<f64, allocator<f64>>::emplace_back_13(&raw mut cpu_accumulated_time_stat, (*run).cpu_accumulated_time);
        // user counters
        let mut begin = UserCounters::begin(&raw const (*run).counters);
        let end = UserCounters::end(&raw const (*run).counters);
        while ne_tree_const_iterator::<string, Counter, TreeNodeCounter>(begin, end) {
            let cnt = MapConstIteratorCounter::deref(&raw const begin);
            let mut it = MapCounterStat::find_mut_string(counter_stats, &raw const (*cnt).first);
            get_null_log_instance();
            vector::<f64, allocator<f64>>::emplace_back_counter(
                &raw mut (*MapIteratorCounterStat::arrow(&raw const it)).second.s,
                &raw const (*cnt).second,
            );
            MapConstIteratorCounter::inc(&raw mut begin);
        }
    }
    // Only add label if it is same for all runs
    rt::scoped!(string, report_label = string::new_copy(&raw const (*successful_run.arrow()).report_label));
    for run in rt::each(
        vector::<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>::begin(reports).__i,
        vector::<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>::end(reports).__i,
    ) {
        if !is_successful(run) {
            continue;
        }
        if !crate::lib::string::eq(&raw const (*run).report_label, &raw const report_label) {
            string::assign_str_2(&raw mut report_label, rt::EMPTY.as_ptr());
            break;
        }
    }
    let iteration_rescale_factor = successful_count as f64 / run_iterations as f64;
    let range = (*successful_run.arrow()).statistics;
    for stat in rt::each(
        vector::<Statistics, allocator<Statistics>>::begin(range).__i,
        vector::<Statistics, allocator<Statistics>>::end(range).__i,
    ) {
        // Get the data from the accumulator to BenchmarkReporter::Run's.
        rt::object!(data = BenchmarkReporterRun::construct());
        BenchmarkName::assign(&raw mut (*data).run_name, &raw const (*successful_run.arrow()).run_name);
        (*data).family_index = (*successful_run.arrow()).family_index;
        (*data).per_family_instance_index = (*successful_run.arrow()).per_family_instance_index;
        (*data).run_type = RunType::RT_Aggregate;
        (*data).threads = (*successful_run.arrow()).threads;
        (*data).repetitions = (*successful_run.arrow()).repetitions;
        (*data).repetition_index = BenchmarkReporterRun::NO_REPETITION_INDEX;
        string::assign_str_str_2(&raw mut (*data).aggregate_name, &raw const (*stat).name);
        (*data).aggregate_unit = (*stat).unit;
        string::assign_str_str_2(&raw mut (*data).report_label, &raw const report_label);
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
        let mut begin = MapCounterStat::begin_mut(counter_stats);
        let end = MapCounterStat::end_mut(counter_stats);
        while ne::<string, CounterStat, TreeNodeCounterStat>(begin, end) {
            let kv = MapIteratorCounterStat::deref(&raw const begin) as *const pair<string, CounterStat>;
            // Do *NOT* rescale the custom counters. They are already properly scaled.
            let uc_stat: f64 = rt::known((*stat).compute)(&raw const (*kv).second.s);
            let c = Counter::new(
                uc_stat,
                (*MapCounterStat::index_copy_counter_stat(counter_stats, &raw const (*kv).first)).c.flags,
                (*MapCounterStat::index_copy_counter_stat(counter_stats, &raw const (*kv).first)).c.one_k,
            );
            *UserCounters::index_copy_counter(&raw mut (*data).counters, &raw const (*kv).first) = c;
            MapIteratorCounterStat::inc(&raw mut begin);
        }
        vector::<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>::push_back_copy_2(ret, data);
    }
    core::mem::forget(_results);
}

/// create stats for user counters
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CounterStat {
    pub c: Counter,
    pub s: vector<f64, allocator<f64>>,
}

impl CounterStat {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { c: Counter::new(0.0, CounterFlags::Defaults, Counter::IS1000), s: vector::<f64, allocator<f64>>::new() }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self { c: (*other).c, s: vector::<f64, allocator<f64>>::new_move(&raw mut (*other).s) }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { vector::<f64, allocator<f64>>::destroy(&raw mut (*this).s); }
}

impl rt::Destroy for CounterStat {
    #[inline(always)]
    unsafe fn destroy(this: *mut CounterStat) { CounterStat::destroy(this) }
}

rt::forward!(CounterStat as New: new() -> Self = Self::new);
rt::forward!(CounterStat as NewWithZone<*mut CounterStat, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(CounterStat as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);
