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
// From third_party/google_benchmark_chrome/src/src/statistics.cc, third_party/google_benchmark_chrome/src/src/statistics.h

use crate::include::v8_maybe::{New, NewWithZone};
use crate::lib::algorithm::{count_if, find_if_wrap_iter_wrap_iter_closure, max_element};
use crate::lib::map::{MapCounterStat, eq, ne, ne_tree_const_iterator};
use crate::lib::math::fpclassify;
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::tree::TreeNodeCounterStat;
use crate::lib::vector::vector;
use crate::test_::benchmarks::cpp::copies::lib::algorithm::nth_element;
use crate::test_::benchmarks::cpp::copies::lib::numeric::{accumulate, inner_product};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::counter::{Counter, CounterFlags};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::{BenchmarkReporterRun, RunType};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::{Skipped, StatisticUnit};
use crate::third_party::google_benchmark_chrome::src::src::log::get_null_log_instance;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn statistics_mean_plain(p0: *const vector<f64, allocator<f64>>) -> f64 { statistics_mean(Ptr::new(p0)) }

pub unsafe fn statistics_median_plain(p0: *const vector<f64, allocator<f64>>) -> f64 { statistics_median(Ptr::new(p0)) }

pub unsafe fn statistics_std_dev_plain(p0: *const vector<f64, allocator<f64>>) -> f64 {
    statistics_std_dev(Ptr::new(p0))
}

pub unsafe fn statistics_cv_plain(p0: *const vector<f64, allocator<f64>>) -> f64 { statistics_cv(Ptr::new(p0)) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Closure {
    pub _empty: u8,
}

impl Closure {
    #[inline]
    pub unsafe fn call(&self, v: Ptr<vector<f64, allocator<f64>>>) -> f64 { accumulate(v.begin(), v.end(), 0.0) }
}

pub const STATISTICS_SUM: Closure = Closure { _empty: 0 };

pub static STATISTICS_SUM_STATIC: rt::Const<Closure> = rt::Const::new(STATISTICS_SUM);

pub unsafe fn statistics_mean(v: Ptr<vector<f64, allocator<f64>>>) -> f64 {
    if v.empty() {
        return 0.0;
    }
    STATISTICS_SUM_STATIC.p().call(v) * (1.0 / v.size() as f64)
}

pub unsafe fn statistics_median(v: Ptr<vector<f64, allocator<f64>>>) -> f64 {
    if v.size() < 3 {
        return statistics_mean(v);
    }
    rt::scoped!(vector<f64, allocator<f64>>, copy = vector::new_copy(v));
    let center = copy.begin_mut().add((v.size() / 2) as isize);
    nth_element(copy.begin_mut(), center, copy.end_mut());
    // Did we have an odd number of samples?  If yes, then center is the median.
    // If not, then we are looking for the average between center and the value
    // before.  Instead of resorting, we just look for the max value before it,
    // which is not necessarily the element immediately preceding `center` Since
    // `copy` is only partially sorted by `nth_element`.
    if v.size() % 2 == 1 {
        return *center.deref();
    }
    let center2 = max_element(copy.begin_mut(), center);
    (*center.deref() + *center2.deref()) / 2.0
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Closure_2 {
    pub _empty: u8,
}

impl Closure_2 {
    #[inline]
    pub unsafe fn call(&self, v: Ptr<vector<f64, allocator<f64>>>) -> f64 {
        inner_product(v.begin(), v.end(), v.begin(), 0.0)
    }
}

/// Return the sum of the squares of this sample set
pub const SUM_SQUARES: Closure_2 = Closure_2 { _empty: 0 };

pub static SUM_SQUARES_STATIC: rt::Const<Closure_2> = rt::Const::new(SUM_SQUARES);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Closure_3 {
    pub _empty: u8,
}

impl Closure_3 {
    #[inline]
    pub unsafe fn call(&self, dat: f64) -> f64 { dat * dat }
}

pub const SQR: Closure_3 = Closure_3 { _empty: 0 };

pub static SQR_STATIC: rt::Const<Closure_3> = rt::Const::new(SQR);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Closure_4 {
    pub _empty: u8,
}

impl Closure_4 {
    #[inline]
    pub unsafe fn call(&self, dat: f64) -> f64 {
        // Avoid NaN due to imprecision in the calculations
        if dat < 0.0 {
            return 0.0;
        }
        rt::math::sqrt(dat)
    }
}

pub const SQRT: Closure_4 = Closure_4 { _empty: 0 };

pub static SQRT_STATIC: rt::Const<Closure_4> = rt::Const::new(SQRT);

pub unsafe fn statistics_std_dev(v: Ptr<vector<f64, allocator<f64>>>) -> f64 {
    let mean = statistics_mean(v);
    if v.empty() {
        return mean;
    }
    // Sample standard deviation is undefined for n = 1
    if v.size() == 1 {
        return 0.0;
    }
    let avg_squares = SUM_SQUARES_STATIC.p().call(v) * (1.0 / v.size() as f64);
    SQRT_STATIC.p().call(v.size() as f64 / (v.size() as f64 - 1.0) * (avg_squares - SQR_STATIC.p().call(mean)))
}

pub unsafe fn statistics_cv(v: Ptr<vector<f64, allocator<f64>>>) -> f64 {
    if v.size() < 2 {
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
    ret: Ptr<vector<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>>,
    reports: Ptr<vector<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>>,
) {
    *ret.m() = vector::new();
    let _results = rt::guard(ret);
    let is_successful = |run: Ptr<BenchmarkReporterRun>| matches!(run.skipped, Skipped::NotSkipped);
    let successful_run = find_if_wrap_iter_wrap_iter_closure(reports.begin(), reports.end(), is_successful);
    let successful_count = count_if(reports.begin(), reports.end(), is_successful) as usize;
    if successful_count < 2 {
        // We don't report aggregated data if there was a single run.
        core::mem::forget(_results);
        return;
    }
    // Accumulators.
    rt::scoped!(vector<f64, allocator<f64>>, real_accumulated_time_stat = vector::<f64, allocator<f64>>::new());
    rt::scoped!(vector<f64, allocator<f64>>, cpu_accumulated_time_stat = vector::<f64, allocator<f64>>::new());
    real_accumulated_time_stat.reserve(successful_count);
    cpu_accumulated_time_stat.reserve(successful_count);
    // All repetitions should be run with the same number of iterations so we
    // can take this information from the first benchmark.
    let run_iterations = successful_run.iterations;
    // create stats for user counters
    rt::object!(counter_stats = MapCounterStat::construct());
    for r in rt::each(reports.begin().__i, reports.end().__i) {
        if !is_successful(r) {
            continue;
        }
        let begin = r.counters.begin();
        let end = r.counters.end();
        while ne_tree_const_iterator(begin, end) {
            let cnt = begin.deref();
            let mut it = counter_stats.find_mut(cnt.first.p());
            if eq(it, counter_stats.end_mut()) {
                it = counter_stats
                    .emplace::<Ptr<string>, CounterStat, _, TreeNodeCounterStat, allocator<TreeNodeCounterStat>>(
                        cnt.first.p(),
                        Ptr::to(&mut rt::scoped(CounterStat { c: cnt.second, s: vector::new() }).0),
                    )
                    .first;
                it.arrow().second.s.reserve(successful_count);
            } else {
                get_null_log_instance();
            }
            begin.inc();
        }
    }
    // Populate the accumulators.
    for run in rt::each(reports.begin().__i, reports.end().__i) {
        get_null_log_instance();
        if !is_successful(run) {
            continue;
        }
        get_null_log_instance();
        real_accumulated_time_stat.emplace_back_with_arg::<Ptr<f64>, _>(run.real_accumulated_time);
        cpu_accumulated_time_stat.emplace_back_with_arg::<Ptr<f64>, _>(run.cpu_accumulated_time);
        // user counters
        let begin = run.counters.begin();
        let end = run.counters.end();
        while ne_tree_const_iterator(begin, end) {
            let cnt = begin.deref();
            let mut it = counter_stats.find_mut(cnt.first.p());
            get_null_log_instance();
            it.arrow().second.s.emplace_back_with_arg::<Ptr<Counter>, _>(cnt.second.p());
            begin.inc();
        }
    }
    // Only add label if it is same for all runs
    rt::scoped!(string, report_label = string::new_copy(successful_run.report_label.p()));
    for run in rt::each(reports.begin().__i, reports.end().__i) {
        if !is_successful(run) {
            continue;
        }
        if !crate::lib::string::eq(run.report_label.p(), report_label.p()) {
            report_label.assign_str_2(Ptr::new(rt::EMPTY.as_ptr()));
            break;
        }
    }
    let iteration_rescale_factor = successful_count as f64 / run_iterations as f64;
    let range = successful_run.statistics;
    for stat in rt::each(range.begin().__i, range.end().__i) {
        // Get the data from the accumulator to BenchmarkReporter::Run's.
        rt::object!(data = BenchmarkReporterRun::construct());
        data.run_name.assign(successful_run.run_name.p());
        data.m().family_index = successful_run.family_index;
        data.m().per_family_instance_index = successful_run.per_family_instance_index;
        data.m().run_type = RunType::RT_Aggregate;
        data.m().threads = successful_run.threads;
        data.m().repetitions = successful_run.repetitions;
        data.m().repetition_index = BenchmarkReporterRun::NO_REPETITION_INDEX;
        data.aggregate_name.assign_str_str_2(stat.name.p());
        data.m().aggregate_unit = stat.unit;
        data.report_label.assign_str_str_2(report_label.p());
        // It is incorrect to say that an aggregate is computed over
        // run's iterations, because those iterations already got averaged.
        // Similarly, if there are N repetitions with 1 iterations each,
        // an aggregate will be computed over N measurements, not 1.
        // Thus it is best to simply use the count of separate reports.
        data.m().iterations = successful_count as isize;
        data.m().real_accumulated_time = rt::known(stat.compute)(real_accumulated_time_stat.p().raw());
        data.m().cpu_accumulated_time = rt::known(stat.compute)(cpu_accumulated_time_stat.p().raw());
        if matches!(data.aggregate_unit, StatisticUnit::Time) {
            // We will divide these times by data.iterations when reporting, but the
            // data.iterations is not necessarily the scale of these measurements,
            // because in each repetition, these timers are sum over all the iters.
            // And if we want to say that the stats are over N repetitions and not
            // M iterations, we need to multiply these by (N/M).
            data.m().real_accumulated_time *= iteration_rescale_factor;
            data.m().cpu_accumulated_time *= iteration_rescale_factor;
        }
        data.m().time_unit = successful_run.time_unit;
        // user counters
        let begin = counter_stats.begin_mut();
        let end = counter_stats.end_mut();
        while ne(begin, end) {
            let kv = begin.deref();
            // Do *NOT* rescale the custom counters. They are already properly scaled.
            let uc_stat: f64 = rt::known(stat.compute)(kv.second.s.p().raw());
            let c = Counter::new(
                uc_stat,
                counter_stats.index_copy_string_2(kv.first.p()).c.flags,
                counter_stats.index_copy_string_2(kv.first.p()).c.one_k,
            );
            *data.counters.index_copy(kv.first.p()).m() = c;
            begin.inc();
        }
        ret.push_back_copy_2(data);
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
        Self { c: Counter::new(0.0, CounterFlags::Defaults, Counter::IS1000), s: vector::new() }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self { Self { c: other.c, s: vector::new_move(other.s.p()) } }

    #[inline]
    pub unsafe fn destroy(&self) { self.s.destroy(); }
}

impl rt::Destroy for CounterStat {
    #[inline(always)]
    unsafe fn destroy(this: *mut CounterStat) { CounterStat::destroy(&*this) }
}

rt::forward!(CounterStat as New: new() -> Self = Self::new);
rt::forward!(CounterStat as NewWithZone<Ptr<CounterStat>, false, (), (), (), false>: new(other: Ptr<CounterStat>) -> Self = Self::new_move);
