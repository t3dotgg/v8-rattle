// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__type_traits/invoke.h

use crate::lib::__algorithm::comp::__Cr___less_9257e;
use crate::lib::__functional::function::{__Cr_function_703b7, __policy_storage};
use crate::lib::__type_traits::invoke::__invoke_void_return_wrapper_void_1;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::BenchmarkReporter_Run;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_register::AddNegatedPowers_Lambda;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_runner::BenchmarkRunner_DoNIterations_Lambda;
use crate::third_party::google_benchmark_chrome::src::src::statistics::ComputeStats_Lambda;
use crate::third_party::google_benchmark_chrome::src::src::sysinfo::GetCPUCyclesPerSecond_Lambda_call_Lambda;

#[inline]
pub unsafe fn __invoke_Lambda_ref_i32_ref(__args: *mut AddNegatedPowers_Lambda<i32>, __args_2: *mut i32) {
    AddNegatedPowers_Lambda::<i32>::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_isize_ref(__args: *mut AddNegatedPowers_Lambda<isize>, __args_2: *mut isize) {
    AddNegatedPowers_Lambda::<isize>::call_isize_ref(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_i32(__args: *mut BenchmarkRunner_DoNIterations_Lambda, __args_2: i32) {
    BenchmarkRunner_DoNIterations_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_Run_ref(
    __args: *mut ComputeStats_Lambda,
    __args_2: *const BenchmarkReporter_Run,
) -> bool {
    ComputeStats_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_i8_ref_i8_ref(
    __args: *mut GetCPUCyclesPerSecond_Lambda_call_Lambda,
    __args_2: i8,
    __args_3: i8,
) -> bool {
    GetCPUCyclesPerSecond_Lambda_call_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke___less_ref_f64_ref_f64_ref(__args: __Cr___less_9257e, __args_2: f64, __args_3: f64) -> bool {
    __args.call_f64_f64(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_function_fn_i32(__args: *mut __Cr_function_703b7<*const __policy_storage, i32>, __args_2: i32) {
    __Cr_function_703b7::<*const __policy_storage, i32>::__Cr_call_T_const_fdabb(__args, __args_2);
}

impl __invoke_void_return_wrapper_void_1 {
    #[inline]
    pub unsafe fn __call_Lambda_ref_i32(__args: *mut BenchmarkRunner_DoNIterations_Lambda, __args_2: i32) {
        __invoke_Lambda_ref_i32(__args, __args_2);
    }
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_i32(__args: *mut BenchmarkRunner_DoNIterations_Lambda, __args_2: i32) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_i32(__args, __args_2);
}
