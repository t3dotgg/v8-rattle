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

use crate::imports::log2_f64;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__vector::vector::{vector_BigO, vector_Run, vector_f64, vector_isize};
use crate::lib::initializer_list::initializer_list;
use crate::lib::math::fpclassify;
use crate::lib::string::basic_string;
use crate::test_::benchmarks::cpp::copies::lib::__math::exponential_functions::pow_isize_i32_0;
use crate::test_::common::copies::lib::__math::exponential_functions::pow_f64_i32_0;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::{
    BenchmarkName, BenchmarkReporter_Run, GetTimeUnitMultiplier,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::{
    BigO, kPercentage, kTime, o1, oAuto, oLambda, oLogN, oN, oNCubed, oNLogN, oNSquared, oNone,
};
use crate::third_party::google_benchmark_chrome::src::src::log::{GetNullLogInstance, op_shl};

// Source project : https://github.com/ismaelJimenez/cpp.leastsq
// Adapted to be used with google benchmark

/// Internal function to calculate the different scalability forms
pub unsafe fn FittingCurve(complexity: BigO) -> Option<unsafe fn(isize) -> f64> {
    match complexity {
        oN => FittingCurve_Lambda_35::to_fn(&FittingCurve_Lambda_35 { _empty: 0 }),
        oNSquared => FittingCurve_Lambda_37::to_fn(&FittingCurve_Lambda_37 { _empty: 0 }),
        oNCubed => FittingCurve_Lambda_39::to_fn(&FittingCurve_Lambda_39 { _empty: 0 }),
        oLogN => FittingCurve_Lambda_41::to_fn(&FittingCurve_Lambda_41 { _empty: 0 }),
        oNLogN => FittingCurve_Lambda_45::to_fn(&FittingCurve_Lambda_45 { _empty: 0 }),
        _ => FittingCurve_Lambda_50::to_fn(&FittingCurve_Lambda_50 { _empty: 0 }),
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FittingCurve_Lambda_35 {
    pub _empty: u8,
}

impl FittingCurve_Lambda_35 {
    #[inline]
    pub unsafe fn __invoke(n: isize) -> f64 { Self::call(std::ptr::null::<Self>(), n) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(isize) -> f64> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, n: isize) -> f64 { n as f64 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FittingCurve_Lambda_37 {
    pub _empty: u8,
}

impl FittingCurve_Lambda_37 {
    #[inline]
    pub unsafe fn __invoke(n: isize) -> f64 { Self::call(std::ptr::null::<Self>(), n) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(isize) -> f64> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, n: isize) -> f64 { pow_isize_i32_0(n, 2) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FittingCurve_Lambda_39 {
    pub _empty: u8,
}

impl FittingCurve_Lambda_39 {
    #[inline]
    pub unsafe fn __invoke(n: isize) -> f64 { Self::call(std::ptr::null::<Self>(), n) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(isize) -> f64> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, n: isize) -> f64 { pow_isize_i32_0(n, 3) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FittingCurve_Lambda_41 {
    pub _empty: u8,
}

impl FittingCurve_Lambda_41 {
    #[inline]
    pub unsafe fn __invoke(n: isize) -> f64 { Self::call(std::ptr::null::<Self>(), n) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(isize) -> f64> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, n: isize) -> f64 { log2_f64(n as f64) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FittingCurve_Lambda_45 {
    pub _empty: u8,
}

impl FittingCurve_Lambda_45 {
    #[inline]
    pub unsafe fn __invoke(n: isize) -> f64 { Self::call(std::ptr::null::<Self>(), n) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(isize) -> f64> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, n: isize) -> f64 { n as f64 * log2_f64(n as f64) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FittingCurve_Lambda_50 {
    pub _empty: u8,
}

impl FittingCurve_Lambda_50 {
    #[inline]
    pub unsafe fn __invoke(p1: isize) -> f64 { Self::call(std::ptr::null::<Self>(), p1) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(isize) -> f64> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, p1: isize) -> f64 { 1.0 }
}

/// Function to return an string for the calculated complexity
pub unsafe fn GetBigOString(ret: *mut basic_string<i8>, complexity: BigO) {
    match complexity {
        oN => {
            <basic_string<i8>>::ctor_0(ret, c"N".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        oNSquared => {
            <basic_string<i8>>::ctor_0(ret, c"N^2".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        oNCubed => {
            <basic_string<i8>>::ctor_0(ret, c"N^3".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        oLogN => {
            <basic_string<i8>>::ctor_0(ret, c"lgN".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        oNLogN => {
            <basic_string<i8>>::ctor_0(ret, c"NlgN".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        o1 => {
            <basic_string<i8>>::ctor_0(ret, c"(1)".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        _ => {
            <basic_string<i8>>::ctor_0(ret, c"f(N)".as_ptr(), rt::zeroed!(allocator<i8>));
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

pub unsafe fn MinimalLeastSq(
    n: *const vector_isize,
    time: *const vector_f64,
    fitting_curve: Option<unsafe fn(isize) -> f64>,
) -> LeastSq {
    let mut sigma_gn_squared: f64 = 0.0;
    let mut sigma_time: f64 = 0.0;
    let mut sigma_time_gn: f64 = 0.0;
    // Calculate least square fitting parameter
    let mut i: usize = 0;
    while i < vector_isize::size(n) {
        let gn_i: f64 = rt::known(fitting_curve)(*vector_isize::op_index_const(n, i));
        sigma_gn_squared += gn_i * gn_i;
        sigma_time += *vector_f64::op_index_const(time, i);
        sigma_time_gn += *vector_f64::op_index_const(time, i) * gn_i;
        i = i.wrapping_add(1);
    }
    let mut result = LeastSq::new();
    result.complexity = oLambda;
    // Calculate complexity.
    result.coef = sigma_time_gn / sigma_gn_squared;
    // Calculate RMS
    let mut rms: f64 = 0.0;
    let mut i: usize = 0;
    while i < vector_isize::size(n) {
        let fit = result.coef * rt::known(fitting_curve)(*vector_isize::op_index_const(n, i));
        rms += pow_f64_i32_0(*vector_f64::op_index_const(time, i) - fit, 2);
        i = i.wrapping_add(1);
    }
    // Normalized RMS by the mean of the observed values
    let mean = sigma_time / vector_isize::size(n) as f64;
    result.rms = if fpclassify(mean) == 2 { 0.0 } else { rt::math::sqrt(rms / vector_isize::size(n) as f64) / mean };
    result
}

/// Find the coefficient for the high-order term in the running time, by
/// minimizing the sum of squares of relative error.
///   - n          : Vector containing the size of the benchmark tests.
///   - time       : Vector containing the times for the benchmark tests.
///   - complexity : If different than oAuto, the fitting curve will stick to
///                  this one. If it is oAuto, it will be calculated the best
///                  fitting curve.
pub unsafe fn MinimalLeastSq_BigO(n: *const vector_isize, time: *const vector_f64, complexity: BigO) -> LeastSq {
    GetNullLogInstance();
    // Do not compute fitting curve is less than two
    // benchmark runs are given
    GetNullLogInstance();
    GetNullLogInstance();
    let mut best_fit: LeastSq;
    if complexity == oAuto {
        rt::local!(fit_curves, vector_BigO);
        vector_BigO::__Cr_ctor_T_494ed(
            fit_curves,
            initializer_list::<u32> {
                __begin_: &[oLogN, oN, oNLogN, oNSquared, oNCubed] as *const [BigO; 5] as *const BigO,
                __size_: 5,
            },
        );
        let _fit_curves = rt::guard(fit_curves);
        // Take o1 as default best fitting curve
        best_fit = MinimalLeastSq(n, time, FittingCurve(o1));
        best_fit.complexity = o1;
        // Compute all possible fitting curves and stick to the best one
        for fit in rt::each(vector_BigO::begin(fit_curves).__i_, vector_BigO::end(fit_curves).__i_) {
            let current_fit = MinimalLeastSq(n, time, FittingCurve(*fit));
            if current_fit.rms < best_fit.rms {
                best_fit = current_fit;
                best_fit.complexity = *fit;
            }
        }
    } else {
        best_fit = MinimalLeastSq(n, time, FittingCurve(complexity));
        best_fit.complexity = complexity;
    }
    best_fit
}

// Source project : https://github.com/ismaelJimenez/cpp.leastsq
// Adapted to be used with google benchmark

/// Return a vector containing the bigO and RMS information for the specified
/// list of reports. If 'reports.size() < 2' an empty vector is returned.
pub unsafe fn ComputeBigO(ret: *mut vector_Run, reports: *const vector_Run) {
    *ret = vector_Run::new();
    let _results = rt::guard(ret);
    if vector_Run::size(reports) < 2 {
        core::mem::forget(_results);
        return;
    }
    // Accumulators.
    let mut n = vector_isize::new();
    let _n = rt::guard(&raw mut n);
    let mut real_time = vector_f64::new();
    let _real_time = rt::guard(&raw mut real_time);
    let mut cpu_time = vector_f64::new();
    let _cpu_time = rt::guard(&raw mut cpu_time);
    // Populate the accumulators.
    for run in rt::each(vector_Run::begin_const(reports).__i_, vector_Run::end_const(reports).__i_) {
        op_shl::<39>(GetNullLogInstance(), c"Did you forget to call SetComplexityN?".as_ptr() as *const [i8; 39]);
        vector_isize::__Cr_push_back_T_7444b(&raw mut n, (*run).complexity_n);
        vector_f64::__Cr_push_back_T_780bf(&raw mut real_time, (*run).real_accumulated_time / (*run).iterations as f64);
        vector_f64::__Cr_push_back_T_780bf(&raw mut cpu_time, (*run).cpu_accumulated_time / (*run).iterations as f64);
    }
    let mut result_real = LeastSq::new();
    let result_cpu: LeastSq;
    if (*vector_Run::op_index_const(reports, 0)).complexity == oLambda {
        result_cpu = MinimalLeastSq(
            &raw const n,
            &raw const cpu_time,
            (*vector_Run::op_index_const(reports, 0)).complexity_lambda,
        );
        result_real = MinimalLeastSq(
            &raw const n,
            &raw const real_time,
            (*vector_Run::op_index_const(reports, 0)).complexity_lambda,
        );
    } else {
        let mut InitialBigO = &raw const (*vector_Run::op_index_const(reports, 0)).complexity;
        let use_real_time_for_initial_big_o = (*vector_Run::op_index_const(reports, 0)).use_real_time_for_initial_big_o;
        if use_real_time_for_initial_big_o {
            result_real = MinimalLeastSq_BigO(&raw const n, &raw const real_time, *InitialBigO);
            InitialBigO = &raw const result_real.complexity;
            // The Big-O complexity for CPU time must have the same Big-O function!
        }
        result_cpu = MinimalLeastSq_BigO(&raw const n, &raw const cpu_time, *InitialBigO);
        InitialBigO = &raw const result_cpu.complexity;
        if !use_real_time_for_initial_big_o {
            result_real = MinimalLeastSq_BigO(&raw const n, &raw const real_time, *InitialBigO);
        }
    }
    // Drop the 'args' when reporting complexity.
    rt::local!(run_name, BenchmarkName);
    BenchmarkName::benchmark_ctor_BenchmarkName_ref_d5280(
        run_name,
        &raw const (*vector_Run::op_index_const(reports, 0)).run_name,
    );
    let _run_name = rt::guard(run_name);
    <basic_string<i8>>::clear(&raw mut (*run_name).args);
    // Get the data from the accumulator to BenchmarkReporter::Run's.
    rt::local!(big_o, BenchmarkReporter_Run);
    BenchmarkReporter_Run::ctor(big_o);
    let _big_o = rt::guard(big_o);
    BenchmarkName::benchmark_op_assign_BenchmarkName_ref_a7314(&raw mut (*big_o).run_name, run_name);
    (*big_o).family_index = (*vector_Run::op_index_const(reports, 0)).family_index;
    (*big_o).per_family_instance_index = (*vector_Run::op_index_const(reports, 0)).per_family_instance_index;
    (*big_o).run_type = BenchmarkReporter_Run::RT_Aggregate;
    (*big_o).repetitions = (*vector_Run::op_index_const(reports, 0)).repetitions;
    (*big_o).repetition_index = BenchmarkReporter_Run::no_repetition_index;
    (*big_o).threads = (*vector_Run::op_index_const(reports, 0)).threads;
    <basic_string<i8>>::op_assign_i8_ptr(&raw mut (*big_o).aggregate_name, c"BigO".as_ptr());
    (*big_o).aggregate_unit = kTime;
    <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(
        &raw mut (*big_o).report_label,
        &raw const (*vector_Run::op_index_const(reports, 0)).report_label,
    );
    (*big_o).iterations = 0;
    (*big_o).real_accumulated_time = result_real.coef;
    (*big_o).cpu_accumulated_time = result_cpu.coef;
    (*big_o).report_big_o = true;
    (*big_o).complexity = result_cpu.complexity;
    (*big_o).time_unit = (*vector_Run::op_index_const(reports, 0)).time_unit;
    // All the time results are reported after being multiplied by the
    // time unit multiplier. But since RMS is a relative quantity it
    // should not be multiplied at all. So, here, we _divide_ it by the
    // multiplier so that when it is multiplied later the result is the
    // correct one.
    let multiplier = GetTimeUnitMultiplier((*vector_Run::op_index_const(reports, 0)).time_unit);
    // Only add label to mean/stddev if it is same for all runs
    rt::local!(rms, BenchmarkReporter_Run);
    BenchmarkReporter_Run::ctor(rms);
    let _rms = rt::guard(rms);
    BenchmarkName::benchmark_op_assign_BenchmarkName_ref_a7314(&raw mut (*rms).run_name, run_name);
    (*rms).family_index = (*vector_Run::op_index_const(reports, 0)).family_index;
    (*rms).per_family_instance_index = (*vector_Run::op_index_const(reports, 0)).per_family_instance_index;
    (*rms).run_type = BenchmarkReporter_Run::RT_Aggregate;
    <basic_string<i8>>::op_assign_i8_ptr(&raw mut (*rms).aggregate_name, c"RMS".as_ptr());
    (*rms).aggregate_unit = kPercentage;
    <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*rms).report_label, &raw const (*big_o).report_label);
    (*rms).iterations = 0;
    (*rms).repetition_index = BenchmarkReporter_Run::no_repetition_index;
    (*rms).repetitions = (*vector_Run::op_index_const(reports, 0)).repetitions;
    (*rms).threads = (*vector_Run::op_index_const(reports, 0)).threads;
    (*rms).real_accumulated_time = result_real.rms / multiplier;
    (*rms).cpu_accumulated_time = result_cpu.rms / multiplier;
    (*rms).report_rms = true;
    (*rms).complexity = result_cpu.complexity;
    // don't forget to keep the time unit, or we won't be able to
    // recover the correct value.
    (*rms).time_unit = (*vector_Run::op_index_const(reports, 0)).time_unit;
    vector_Run::push_back_Run_ref(ret, big_o);
    vector_Run::push_back_Run_ref(ret, rms);
    core::mem::forget(_results);
}

// This data structure will contain the result returned by MinimalLeastSq
//   - coef        : Estimated coefficient for the high-order term as
//                   interpolated from data.
//   - rms         : Normalized Root Mean Squared Error.
//   - complexity  : Scalability form (e.g. oN, oNLogN). In case a scalability
//                   form has been provided to MinimalLeastSq this will return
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
    pub unsafe fn new() -> Self { Self { coef: 0.0, rms: 0.0, complexity: oNone } }
}
