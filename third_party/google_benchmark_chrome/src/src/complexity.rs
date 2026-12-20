// Copyright 2016 Ismael Jimenez Martinez. All rights reserved.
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
// From third_party/google_benchmark_chrome/src/src/complexity.cc, third_party/google_benchmark_chrome/src/src/complexity.h

use crate::imports::log2_with_x;
use crate::lib::initializer_list::initializer_list;
use crate::lib::math::fpclassify;
use crate::lib::memory::allocator;
use crate::lib::string::basic_string;
use crate::lib::vector::{VectorBenchmarkReporterRun, VectorBigO, VectorF64Allocator, VectorIsizeAllocator};
use crate::test_::benchmarks::cpp::copies::lib::math::pow;
use crate::test_::common::copies::lib::math;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::{
    BenchmarkName, BenchmarkReporterRun, RunType, get_time_unit_multiplier,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::{BigO, StatisticUnit};
use crate::third_party::google_benchmark_chrome::src::src::log::{get_null_log_instance, shl_i8_array};

// This data structure will contain the result returned by minimal_least_sq
//   - coef        : Estimated coefficient for the high-order term as
//                   interpolated from data.
//   - rms         : Normalized Root Mean Squared Error.
//   - complexity  : Scalability form (e.g. oN, oNLogN). In case a scalability
//                   form has been provided to minimal_least_sq this will return
//                   the same value. In case BigO::oAuto has been selected, this
//                   parameter will return the best fitting curve detected.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LeastSq {
    pub coef: f64,
    pub rms: f64,
    pub complexity: BigO,
}

impl LeastSq {
    #[inline]
    pub unsafe fn new() -> Self { Self { coef: 0.0, rms: 0.0, complexity: BigO::oNone } }
}

// Source project : https://github.com/ismaelJimenez/cpp.leastsq
// Adapted to be used with google benchmark

/// Internal function to calculate the different scalability forms
pub unsafe fn fitting_curve(complexity: BigO) -> Option<unsafe fn(isize) -> f64> {
    match complexity {
        BigO::oN => FittingCurveClosure::to_fn(&FittingCurveClosure { _empty: 0 }),
        BigO::oNSquared => FittingCurveClosure_5::to_fn(&FittingCurveClosure_5 { _empty: 0 }),
        BigO::oNCubed => FittingCurveClosure_6::to_fn(&FittingCurveClosure_6 { _empty: 0 }),
        BigO::oLogN => FittingCurveClosure_2::to_fn(&FittingCurveClosure_2 { _empty: 0 }),
        BigO::oNLogN => FittingCurveClosure_3::to_fn(&FittingCurveClosure_3 { _empty: 0 }),
        _ => FittingCurveClosure_4::to_fn(&FittingCurveClosure_4 { _empty: 0 }),
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FittingCurveClosure {
    pub _empty: u8,
}

impl FittingCurveClosure {
    #[inline]
    pub unsafe fn __invoke(n: isize) -> f64 { Self::call(std::ptr::null::<Self>(), n) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(isize) -> f64> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, n: isize) -> f64 { n as f64 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FittingCurveClosure_5 {
    pub _empty: u8,
}

impl FittingCurveClosure_5 {
    #[inline]
    pub unsafe fn __invoke(n: isize) -> f64 { Self::call(std::ptr::null::<Self>(), n) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(isize) -> f64> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, n: isize) -> f64 { pow(n, 2) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FittingCurveClosure_6 {
    pub _empty: u8,
}

impl FittingCurveClosure_6 {
    #[inline]
    pub unsafe fn __invoke(n: isize) -> f64 { Self::call(std::ptr::null::<Self>(), n) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(isize) -> f64> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, n: isize) -> f64 { pow(n, 3) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FittingCurveClosure_2 {
    pub _empty: u8,
}

impl FittingCurveClosure_2 {
    #[inline]
    pub unsafe fn __invoke(n: isize) -> f64 { Self::call(std::ptr::null::<Self>(), n) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(isize) -> f64> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, n: isize) -> f64 { log2_with_x(n as f64) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FittingCurveClosure_3 {
    pub _empty: u8,
}

impl FittingCurveClosure_3 {
    #[inline]
    pub unsafe fn __invoke(n: isize) -> f64 { Self::call(std::ptr::null::<Self>(), n) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(isize) -> f64> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, n: isize) -> f64 { n as f64 * log2_with_x(n as f64) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FittingCurveClosure_4 {
    pub _empty: u8,
}

impl FittingCurveClosure_4 {
    #[inline]
    pub unsafe fn __invoke(p1: isize) -> f64 { Self::call(std::ptr::null::<Self>(), p1) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(isize) -> f64> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, p1: isize) -> f64 { 1.0 }
}

/// Function to return an string for the calculated complexity
pub unsafe fn get_big_o_string(ret: *mut basic_string<i8>, complexity: BigO) {
    match complexity {
        BigO::oN => {
            <basic_string<i8>>::construct_with_s(ret, c"N".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        BigO::oNSquared => {
            <basic_string<i8>>::construct_with_s(ret, c"N^2".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        BigO::oNCubed => {
            <basic_string<i8>>::construct_with_s(ret, c"N^3".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        BigO::oLogN => {
            <basic_string<i8>>::construct_with_s(ret, c"lgN".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        BigO::oNLogN => {
            <basic_string<i8>>::construct_with_s(ret, c"NlgN".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        BigO::o1 => {
            <basic_string<i8>>::construct_with_s(ret, c"(1)".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        _ => {
            <basic_string<i8>>::construct_with_s(ret, c"f(N)".as_ptr(), rt::zeroed!(allocator<i8>));
        }
    }
}

// Find the coefficient for the high-order term in the running time, by
// minimizing the sum of squares of relative error, for the fitting curve
// given by the lambda expression.
//   - n             : Vector containing the size of the benchmark tests.
//   - time          : Vector containing the times for the benchmark tests.
//   - fitting_curve : lambda expression (e.g. [](ComplexityN n) {return n; };).

// For a deeper explanation on the algorithm logic, please refer to
// https://en.wikipedia.org/wiki/Least_squares#Least_squares,_regression_analysis_and_statistics

pub unsafe fn minimal_least_sq(
    n: *const VectorIsizeAllocator,
    time: *const VectorF64Allocator,
    fitting_curve: Option<unsafe fn(isize) -> f64>,
) -> LeastSq {
    let mut sigma_gn_squared: f64 = 0.0;
    let mut sigma_time: f64 = 0.0;
    let mut sigma_time_gn: f64 = 0.0;
    // Calculate least square fitting parameter
    let mut i: usize = 0;
    while i < VectorIsizeAllocator::size(n) {
        let gn_i: f64 = rt::known(fitting_curve)(*VectorIsizeAllocator::index_const(n, i));
        sigma_gn_squared += gn_i * gn_i;
        sigma_time += *VectorF64Allocator::index_const(time, i);
        sigma_time_gn += *VectorF64Allocator::index_const(time, i) * gn_i;
        i += 1;
    }
    let mut result = LeastSq::new();
    result.complexity = BigO::oLambda;
    // Calculate complexity.
    result.coef = sigma_time_gn / sigma_gn_squared;
    // Calculate RMS
    let mut rms: f64 = 0.0;
    let mut i: usize = 0;
    while i < VectorIsizeAllocator::size(n) {
        let fit = result.coef * rt::known(fitting_curve)(*VectorIsizeAllocator::index_const(n, i));
        rms += math::pow(*VectorF64Allocator::index_const(time, i) - fit, 2);
        i += 1;
    }
    // Normalized RMS by the mean of the observed values
    let mean = sigma_time / VectorIsizeAllocator::size(n) as f64;
    result.rms =
        if fpclassify(mean) == 2 { 0.0 } else { rt::math::sqrt(rms / VectorIsizeAllocator::size(n) as f64) / mean };
    result
}

/// Find the coefficient for the high-order term in the running time, by
/// minimizing the sum of squares of relative error.
///   - n          : Vector containing the size of the benchmark tests.
///   - time       : Vector containing the times for the benchmark tests.
///   - complexity : If different than oAuto, the fitting curve will stick to
///                  this one. If it is oAuto, it will be calculated the best
///                  fitting curve.
pub unsafe fn minimal_least_sq_big_o(
    n: *const VectorIsizeAllocator,
    time: *const VectorF64Allocator,
    complexity: BigO,
) -> LeastSq {
    get_null_log_instance();
    // Do not compute fitting curve is less than two
    // benchmark runs are given
    get_null_log_instance();
    get_null_log_instance();
    let mut best_fit: LeastSq;
    if matches!(complexity, BigO::oAuto) {
        rt::object!(
            fit_curves = VectorBigO::construct_from_initializer_list(initializer_list::<BigO> {
                __begin: &[BigO::oLogN, BigO::oN, BigO::oNLogN, BigO::oNSquared, BigO::oNCubed] as *const [BigO; 5]
                    as *const BigO,
                __size: 5
            })
        );
        // Take o1 as default best fitting curve
        best_fit = minimal_least_sq(n, time, fitting_curve(BigO::o1));
        best_fit.complexity = BigO::o1;
        // Compute all possible fitting curves and stick to the best one
        for fit in rt::each(VectorBigO::begin(fit_curves).__i, VectorBigO::end(fit_curves).__i) {
            let current_fit = minimal_least_sq(n, time, fitting_curve(*fit));
            if current_fit.rms < best_fit.rms {
                best_fit = current_fit;
                best_fit.complexity = *fit;
            }
        }
    } else {
        best_fit = minimal_least_sq(n, time, fitting_curve(complexity));
        best_fit.complexity = complexity;
    }
    best_fit
}

// Source project : https://github.com/ismaelJimenez/cpp.leastsq
// Adapted to be used with google benchmark

/// Return a vector containing the bigO and RMS information for the specified
/// list of reports. If 'reports.size() < 2' an empty vector is returned.
pub unsafe fn compute_big_o(ret: *mut VectorBenchmarkReporterRun, reports: *const VectorBenchmarkReporterRun) {
    *ret = VectorBenchmarkReporterRun::new();
    let _results = rt::guard(ret);
    if VectorBenchmarkReporterRun::size(reports) < 2 {
        core::mem::forget(_results);
        return;
    }
    // Accumulators.
    rt::scoped!(VectorIsizeAllocator, n = VectorIsizeAllocator::new());
    rt::scoped!(VectorF64Allocator, real_time = VectorF64Allocator::new());
    rt::scoped!(VectorF64Allocator, cpu_time = VectorF64Allocator::new());
    // Populate the accumulators.
    for run in rt::each(
        VectorBenchmarkReporterRun::begin_const(reports).__i,
        VectorBenchmarkReporterRun::end_const(reports).__i,
    ) {
        shl_i8_array::<39>(get_null_log_instance(), rt::literal(b"Did you forget to call SetComplexityN?\0"));
        VectorIsizeAllocator::push_back(&raw mut n, (*run).complexity_n);
        VectorF64Allocator::push_back_move_move(
            &raw mut real_time,
            (*run).real_accumulated_time / (*run).iterations as f64,
        );
        VectorF64Allocator::push_back_move_move(
            &raw mut cpu_time,
            (*run).cpu_accumulated_time / (*run).iterations as f64,
        );
    }
    let mut result_real = LeastSq::new();
    let result_cpu: LeastSq;
    if matches!((*VectorBenchmarkReporterRun::index_const(reports, 0)).complexity, BigO::oLambda) {
        result_cpu = minimal_least_sq(
            &raw const n,
            &raw const cpu_time,
            (*VectorBenchmarkReporterRun::index_const(reports, 0)).complexity_lambda,
        );
        result_real = minimal_least_sq(
            &raw const n,
            &raw const real_time,
            (*VectorBenchmarkReporterRun::index_const(reports, 0)).complexity_lambda,
        );
    } else {
        let mut initial_big_o = &raw const (*VectorBenchmarkReporterRun::index_const(reports, 0)).complexity;
        let use_real_time_for_initial_big_o =
            (*VectorBenchmarkReporterRun::index_const(reports, 0)).use_real_time_for_initial_big_o;
        if use_real_time_for_initial_big_o {
            result_real = minimal_least_sq_big_o(&raw const n, &raw const real_time, *initial_big_o);
            initial_big_o = &raw const result_real.complexity;
            // The Big-O complexity for CPU time must have the same Big-O function!
        }
        result_cpu = minimal_least_sq_big_o(&raw const n, &raw const cpu_time, *initial_big_o);
        initial_big_o = &raw const result_cpu.complexity;
        if !use_real_time_for_initial_big_o {
            result_real = minimal_least_sq_big_o(&raw const n, &raw const real_time, *initial_big_o);
        }
    }
    // Drop the 'args' when reporting complexity.
    rt::object!(
        run_name =
            BenchmarkName::construct_copy(&raw const (*VectorBenchmarkReporterRun::index_const(reports, 0)).run_name)
    );
    <basic_string<i8>>::clear(&raw mut (*run_name).args);
    // Get the data from the accumulator to BenchmarkReporter::Run's.
    rt::object!(big_o = BenchmarkReporterRun::construct());
    BenchmarkName::assign(&raw mut (*big_o).run_name, run_name);
    (*big_o).family_index = (*VectorBenchmarkReporterRun::index_const(reports, 0)).family_index;
    (*big_o).per_family_instance_index =
        (*VectorBenchmarkReporterRun::index_const(reports, 0)).per_family_instance_index;
    (*big_o).run_type = RunType::RT_Aggregate;
    (*big_o).repetitions = (*VectorBenchmarkReporterRun::index_const(reports, 0)).repetitions;
    (*big_o).repetition_index = BenchmarkReporterRun::NO_REPETITION_INDEX;
    (*big_o).threads = (*VectorBenchmarkReporterRun::index_const(reports, 0)).threads;
    <basic_string<i8>>::assign_str_2(&raw mut (*big_o).aggregate_name, c"BigO".as_ptr());
    (*big_o).aggregate_unit = StatisticUnit::Time;
    <basic_string<i8>>::assign_str_str_2(
        &raw mut (*big_o).report_label,
        &raw const (*VectorBenchmarkReporterRun::index_const(reports, 0)).report_label,
    );
    (*big_o).iterations = 0;
    (*big_o).real_accumulated_time = result_real.coef;
    (*big_o).cpu_accumulated_time = result_cpu.coef;
    (*big_o).report_big_o = true;
    (*big_o).complexity = result_cpu.complexity;
    (*big_o).time_unit = (*VectorBenchmarkReporterRun::index_const(reports, 0)).time_unit;
    // All the time results are reported after being multiplied by the
    // time unit multiplier. But since RMS is a relative quantity it
    // should not be multiplied at all. So, here, we _divide_ it by the
    // multiplier so that when it is multiplied later the result is the
    // correct one.
    let multiplier = get_time_unit_multiplier((*VectorBenchmarkReporterRun::index_const(reports, 0)).time_unit);
    // Only add label to mean/stddev if it is same for all runs
    rt::object!(rms = BenchmarkReporterRun::construct());
    BenchmarkName::assign(&raw mut (*rms).run_name, run_name);
    (*rms).family_index = (*VectorBenchmarkReporterRun::index_const(reports, 0)).family_index;
    (*rms).per_family_instance_index = (*VectorBenchmarkReporterRun::index_const(reports, 0)).per_family_instance_index;
    (*rms).run_type = RunType::RT_Aggregate;
    <basic_string<i8>>::assign_str_2(&raw mut (*rms).aggregate_name, c"RMS".as_ptr());
    (*rms).aggregate_unit = StatisticUnit::Percentage;
    <basic_string<i8>>::assign_str_str_2(&raw mut (*rms).report_label, &raw const (*big_o).report_label);
    (*rms).iterations = 0;
    (*rms).repetition_index = BenchmarkReporterRun::NO_REPETITION_INDEX;
    (*rms).repetitions = (*VectorBenchmarkReporterRun::index_const(reports, 0)).repetitions;
    (*rms).threads = (*VectorBenchmarkReporterRun::index_const(reports, 0)).threads;
    (*rms).real_accumulated_time = result_real.rms / multiplier;
    (*rms).cpu_accumulated_time = result_cpu.rms / multiplier;
    (*rms).report_rms = true;
    (*rms).complexity = result_cpu.complexity;
    // don't forget to keep the time unit, or we won't be able to
    // recover the correct value.
    (*rms).time_unit = (*VectorBenchmarkReporterRun::index_const(reports, 0)).time_unit;
    VectorBenchmarkReporterRun::push_back_2(ret, big_o);
    VectorBenchmarkReporterRun::push_back_2(ret, rms);
    core::mem::forget(_results);
}
