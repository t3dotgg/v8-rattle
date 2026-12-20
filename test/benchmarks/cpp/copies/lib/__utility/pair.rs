//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/pair.h

use crate::include::v8_persistent_handle::Global_ObjectTemplate;
use crate::lib::__utility::integer_sequence::{__integer_sequence_usize, __integer_sequence_usize_0};
use crate::lib::__utility::pair::{__get_pair_0, __get_pair_1, pair_const_string_string};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::string::string;
use crate::lib::tuple::{__Cr_tuple_string_ref_3e9f0, tuple};
use crate::src::copies::lib::__utility::pair::pair_string_f64;
use crate::src::copies::lib::tuple::{
    __Cr_get_0_i32_ref_tuple_i32_ref_ref_1086_cb7d2, __Cr_get_0_string_ref_tuple_string_ref_ref_1086_3be51,
    __Cr_tuple_i32_ref_7cb02,
};
use crate::test_::benchmarks::cpp::bindings::WrapperTypeInfo;
use crate::test_::benchmarks::cpp::copies::lib::__tree::{
    __tree_iterator_5fba, __tree_iterator_a382, __tree_iterator_c21f, __tree_iterator_d769,
};
use crate::test_::benchmarks::cpp::copies::lib::map::{__map_iterator_279f, __map_iterator_d88b};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::counter::Counter;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::{
    BenchmarkReporter_PerFamilyRunReports, BenchmarkReporter_Run,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::BigO;
use crate::third_party::google_benchmark_chrome::src::src::statistics::ComputeStats_CounterStat;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_6126 {
    pub first: *mut WrapperTypeInfo,
    pub second: Global_ObjectTemplate,
}

impl pair_6126 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Global_ObjectTemplate::dtor(&raw mut (*this).second); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_Run_ptr_Run_ptr {
    pub first: *mut BenchmarkReporter_Run,
    pub second: *mut BenchmarkReporter_Run,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_BigO_ptr_const_BigO_ptr {
    pub first: *const BigO,
    pub second: *const BigO,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_i32_PerFamilyRunReports {
    pub first: i32,
    pub second: BenchmarkReporter_PerFamilyRunReports,
}

impl pair_const_i32_PerFamilyRunReports {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BenchmarkReporter_PerFamilyRunReports::dtor(&raw mut (*this).second); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_isize_ptr_const_isize_ptr {
    pub first: *const isize,
    pub second: *const isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_string_CounterStat {
    pub first: string,
    pub second: ComputeStats_CounterStat,
}

impl pair_const_string_CounterStat {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ComputeStats_CounterStat::dtor(&raw mut (*this).second);
        string::dtor(&raw mut (*this).first);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_string_Counter {
    pub first: string,
    pub second: Counter,
}

impl pair_const_string_Counter {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).first); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_52eb {
    pub first: __map_iterator_d88b,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_ad47 {
    pub first: __map_iterator_279f,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_bfea {
    pub first: __tree_iterator_5fba,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_fc44 {
    pub first: __tree_iterator_a382,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_4edf {
    pub first: __tree_iterator_c21f,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_f7b1 {
    pub first: __tree_iterator_d769,
    pub second: bool,
}

impl rt::Destroy for pair_string_f64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_string_f64) { pair_string_f64::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_string_isize {
    pub first: string,
    pub second: isize,
}

impl rt::Destroy for pair_string_isize {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_string_isize) { pair_string_isize::dtor(this) }
}

impl pair_string_isize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).first); }
}

impl pair_const_string_Counter {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, &raw const (*p1).first);
        (*this).second = (*p1).second;
    }
}

impl pair_string_f64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).first, &raw mut (*p1).first);
        (*this).second = (*p1).second;
    }
}

impl pair_6126 {
    #[inline]
    pub unsafe fn ctor_200f(this: *mut Self, __u1: *mut WrapperTypeInfo, __u2: *mut Global_ObjectTemplate) {
        (*this).first = __u1;
        Global_ObjectTemplate::ctor(&raw mut (*this).second, __u2);
    }
}

impl pair_Run_ptr_Run_ptr {
    #[inline]
    pub unsafe fn new_Run_ptr_Run_ptr_0(__u1: *mut BenchmarkReporter_Run, __u2: *mut BenchmarkReporter_Run) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_const_BigO_ptr_const_BigO_ptr {
    #[inline]
    pub unsafe fn new_const_BigO_ptr_const_BigO_ptr_0(__u1: *const BigO, __u2: *const BigO) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_const_isize_ptr_const_isize_ptr {
    #[inline]
    pub unsafe fn new_const_isize_ptr_b268(__u1: *const isize, __u2: *const isize) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_const_string_CounterStat {
    #[inline]
    pub unsafe fn ctor_string_ref_CounterStat_0(
        this: *mut Self,
        __u1: *const string,
        __u2: *mut ComputeStats_CounterStat,
    ) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, __u1);
        (*this).second = ComputeStats_CounterStat::new_CounterStat_ref(__u2);
    }
}

impl pair_const_string_string {
    #[inline]
    pub unsafe fn ctor_string_string_0_string_ref(this: *mut Self, __u1: *mut string, __u2: *mut string) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).first, __u1);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).second, __u2);
    }
}

impl pair_bfea {
    #[inline]
    pub unsafe fn new_f1a1(__u1: __tree_iterator_5fba, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_fc44 {
    #[inline]
    pub unsafe fn new_eb77(__u1: __tree_iterator_a382, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_4edf {
    #[inline]
    pub unsafe fn new_09c3(__u1: __tree_iterator_c21f, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_f7b1 {
    #[inline]
    pub unsafe fn new_a614(__u1: __tree_iterator_d769, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_string_f64 {
    #[inline]
    pub unsafe fn ctor_string_ref_f64_ref_0(this: *mut Self, __u1: *const string, __u2: *mut f64) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, __u1);
        (*this).second = *__u2;
    }
}

impl pair_string_isize {
    #[inline]
    pub unsafe fn ctor_string_ref_isize_ref_0(this: *mut Self, __u1: *mut string, __u2: *mut isize) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, __u1);
        (*this).second = *__u2;
    }
}

impl pair_52eb {
    #[inline]
    pub unsafe fn new_17c5(__p: pair_bfea) -> Self {
        Self { first: __map_iterator_d88b::new(__p.first), second: __p.second }
    }
}

impl pair_ad47 {
    #[inline]
    pub unsafe fn new_c736(__p: pair_4edf) -> Self {
        Self { first: __map_iterator_279f::new(__p.first), second: __p.second }
    }
}

impl pair_const_i32_PerFamilyRunReports {
    #[inline]
    pub unsafe fn new_i32_ref(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_i32_ref_7cb02,
        __second_args: tuple,
    ) -> Self {
        Self::new_i32_ref_0(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }
}

impl pair_const_string_CounterStat {
    #[inline]
    pub unsafe fn ctor_string_ref(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_string_ref_3e9f0,
        __second_args: tuple,
    ) {
        Self::ctor_string_ref_0(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }
}

impl pair_const_string_Counter {
    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_b1e66(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_string_ref_3e9f0,
        __second_args: tuple,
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
}

impl pair_const_i32_PerFamilyRunReports {
    #[inline]
    pub unsafe fn new_i32_ref_0(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_i32_ref_7cb02,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self {
            first: *__Cr_get_0_i32_ref_tuple_i32_ref_ref_1086_cb7d2(__first_args),
            second: BenchmarkReporter_PerFamilyRunReports::new(),
        }
    }
}

impl pair_const_string_CounterStat {
    #[inline]
    pub unsafe fn ctor_string_ref_0(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_string_ref_3e9f0,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        string::__Cr_ctor_string_ref_366d5(
            &raw mut (*this).first,
            __Cr_get_0_string_ref_tuple_string_ref_ref_1086_3be51(__first_args),
        );
        (*this).second = ComputeStats_CounterStat::new();
    }
}

impl pair_const_string_Counter {
    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_c937a(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_string_ref_3e9f0,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        string::__Cr_ctor_string_ref_366d5(
            &raw mut (*this).first,
            __Cr_get_0_string_ref_tuple_string_ref_ref_1086_3be51(__first_args),
        );
        (*this).second = Counter::new(0.0, Counter::kDefaults, Counter::kIs1000);
    }
}

#[inline]
pub unsafe fn make_pair_string_ref_isize_ref(ret: *mut pair_string_isize, __t1: *mut string, __t2: *mut isize) {
    pair_string_isize::ctor_string_ref_isize_ref_0(ret, __t1, __t2);
}

impl __get_pair_0 {
    #[inline]
    pub unsafe fn get_string_isize(__p: *mut pair_string_isize) -> *mut string { &raw mut (*__p).first }
}

impl __get_pair_1 {
    #[inline]
    pub unsafe fn get_string_isize(__p: *mut pair_string_isize) -> *mut isize { &raw mut (*__p).second }
}

#[inline]
pub unsafe fn get_0_string_isize(__p: *mut pair_string_isize) -> *mut string { __get_pair_0::get_string_isize(__p) }

#[inline]
pub unsafe fn get_1_string_isize(__p: *mut pair_string_isize) -> *mut isize { __get_pair_1::get_string_isize(__p) }
