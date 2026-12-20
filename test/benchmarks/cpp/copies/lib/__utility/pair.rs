//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/pair.h

use crate::include::v8_persistent_handle::Global;
use crate::include::v8_template::ObjectTemplate;
use crate::lib::__utility::integer_sequence::{__integer_sequence_usize, __integer_sequence_usize_0};
use crate::lib::__utility::pair::{
    pair, pair_6126, pair_const_string_Counter, pair_const_string_CounterStat, pair_const_string_f64, pair_string_isize,
};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::string::basic_string;
use crate::lib::tuple::{__Cr_get_T_1086_dd313, __Cr_tuple_39ed7, __Cr_tuple_ae173};
use crate::test_::benchmarks::cpp::bindings::WrapperTypeInfo;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::counter::Counter;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::BenchmarkReporter_PerFamilyRunReports;
use crate::third_party::google_benchmark_chrome::src::src::statistics::ComputeStats_CounterStat;

impl pair<i32, BenchmarkReporter_PerFamilyRunReports> {
    #[inline]
    pub unsafe fn __Cr_dtor_92022(this: *mut Self) {
        BenchmarkReporter_PerFamilyRunReports::dtor(&raw mut (*this).second);
    }

    #[inline]
    pub unsafe fn __Cr_new_i32_ref_piecewise_construct_t_tuple_i32_ref_tuple_213_5dace(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*mut i32>,
        __second_args: __Cr_tuple_ae173,
    ) -> Self {
        Self::__Cr_new_i32_ref_0_piecewise_construct_t_tuple_i32_ref_ref_tuple_r_ec3a0(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn __Cr_new_i32_ref_0_piecewise_construct_t_tuple_i32_ref_ref_tuple_r_ec3a0(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*mut i32>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self {
            first: *__Cr_get_T_1086_dd313::<*mut i32>(__first_args),
            second: BenchmarkReporter_PerFamilyRunReports::new(),
        }
    }
}

impl pair_const_string_CounterStat {
    #[inline]
    pub unsafe fn __Cr_dtor_89e24(this: *mut Self) {
        ComputeStats_CounterStat::dtor(&raw mut (*this).second);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn ctor_string_ref_CounterStat_0(
        this: *mut Self,
        __u1: *const basic_string<i8>,
        __u2: *mut ComputeStats_CounterStat,
    ) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, __u1);
        (*this).second = ComputeStats_CounterStat::new_CounterStat_ref(__u2);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_83c18(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::__Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_acd56(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_acd56(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
            &raw mut (*this).first,
            __Cr_get_T_1086_dd313::<*const basic_string<i8>>(__first_args),
        );
        (*this).second = ComputeStats_CounterStat::new();
    }
}

impl rt::Destroy for pair_const_string_f64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_const_string_f64) { pair_const_string_f64::__Cr_dtor_aa801(this) }
}

impl rt::Destroy for pair_string_isize {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_string_isize) { pair_string_isize::__Cr_dtor_aa801(this) }
}

impl pair_6126 {
    #[inline]
    pub unsafe fn ctor_200f(this: *mut Self, __u1: *mut WrapperTypeInfo, __u2: *mut Global<ObjectTemplate>) {
        (*this).first = __u1;
        Global::<ObjectTemplate>::ctor(&raw mut (*this).second, __u2);
    }
}

impl pair_const_string_Counter {
    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_b1e66(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::__Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_c937a(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_c937a(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
            &raw mut (*this).first,
            __Cr_get_T_1086_dd313::<*const basic_string<i8>>(__first_args),
        );
        (*this).second = Counter::new(0.0, Counter::kDefaults, Counter::kIs1000);
    }
}
