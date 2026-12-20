// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/map

use crate::include::v8_persistent_handle::Global_ObjectTemplate;
use crate::lib::__functional::operations::{less, less_i32, less_string};
use crate::lib::__tree::{__tree_2d39, __tree_end_node___tree_node_base_void_ptr_ptr, __tree_node_base_void_ptr};
use crate::lib::__utility::lazy_synth_three_way_comparator::{
    __eager_compare_result, __lazy_synth_three_way_comparator_less_string_string,
};
use crate::lib::__utility::pair::{get_0_8344, get_1_a892, pair_36a0};
use crate::lib::__utility::piecewise_construct::piecewise_construct_;
use crate::lib::map::map_string_string;
use crate::lib::stdexcept::__Cr___throw_out_of_range_i8_ptr_e8486;
use crate::lib::string::string;
use crate::lib::tuple::forward_as_tuple;
use crate::src::copies::lib::__utility::lazy_synth_three_way_comparator::__lazy_synth_three_way_comparator_less_i32_i32;
use crate::src::copies::lib::tuple::{forward_as_tuple_i32, forward_as_tuple_string_ref};
use crate::test_::benchmarks::cpp::bindings::WrapperTypeInfo;
use crate::test_::benchmarks::cpp::copies::lib::__functional::operations::less_WrapperTypeInfo_ptr;
use crate::test_::benchmarks::cpp::copies::lib::__memory::pointer_traits::{
    __static_fancy_pointer_cast_adbf, pointer_traits_55b4, pointer_traits_bea7, pointer_traits_bee3,
};
use crate::test_::benchmarks::cpp::copies::lib::__tree::{
    __tree_28bb, __tree_4626, __tree_b5b3, __tree_const_iterator_f38d, __tree_e2ee, __tree_iterator_5fba,
    __tree_iterator_a382, __tree_iterator_c21f, __tree_iterator_d769, __tree_node_8d61,
    op_eq___tree_const_iterator_f38d_ref, op_eq___tree_iterator_c21f_ref, op_eq___tree_iterator_d769_ref,
    op_ne___tree_const_iterator_f38d_ref, op_ne___tree_iterator_d769_ref,
};
use crate::test_::benchmarks::cpp::copies::lib::__utility::lazy_synth_three_way_comparator::{
    __lazy_compare_result_less_1654, __lazy_synth_three_way_comparator_less_c1cf,
    __lazy_synth_three_way_comparator_less_i8_array_string,
};
use crate::test_::benchmarks::cpp::copies::lib::__utility::pair::{
    pair_52eb, pair_6126, pair_ad47, pair_const_i32_PerFamilyRunReports, pair_const_string_Counter,
    pair_const_string_CounterStat,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::counter::Counter;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::BenchmarkReporter_PerFamilyRunReports;
use crate::third_party::google_benchmark_chrome::src::src::statistics::ComputeStats_CounterStat;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_c509 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_2a9f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_i32_a547 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_i32_845e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_cf6a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_8b5f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_7a42 {
    pub _empty: u8,
}

impl __map_value_compare_string_7a42 {
    #[inline]
    pub unsafe fn __Cr_op_assign___map_value_compare_string_7a42_ref_59c1b(this: *mut Self, mut p1: Self) -> *mut Self {
        less_string::__Cr_op_assign_less_string_ref_d7e1e(this as *mut less_string, *(&raw mut p1 as *mut less_string));
        this
    }

    #[inline]
    pub unsafe fn __Cr_op_assign___map_value_compare_string_7a42_ref_e0686(this: *mut Self, mut p1: Self) -> *mut Self {
        less_string::__Cr_op_assign_less_string_ref_42fd2(this as *mut less_string, *(&raw mut p1 as *mut less_string));
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_f50e {
    pub _empty: u8,
}

impl __map_value_compare_2a9f {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_i32_845e {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_8b5f {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_f50e {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_c509 {
    #[inline]
    pub unsafe fn new(__c: less_WrapperTypeInfo_ptr) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_i32_a547 {
    #[inline]
    pub unsafe fn new(__c: less_i32) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_cf6a {
    #[inline]
    pub unsafe fn new(__c: less_string) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_7a42 {
    #[inline]
    pub unsafe fn new(__c: less_string) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_2a9f {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_i32_845e {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_string_8b5f {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_string_f50e {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_6e63 {
    pub __comp_: __lazy_synth_three_way_comparator_less_c1cf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_dd4c {
    pub __comp_: __lazy_synth_three_way_comparator_less_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_70d7 {
    pub __comp_: __lazy_synth_three_way_comparator_less_string_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_cbef {
    pub __comp_: __lazy_synth_three_way_comparator_less_i8_array_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_9861 {
    pub __comp_: __lazy_synth_three_way_comparator_less_string_string,
}

impl __lazy_synth_three_way_comparator_6e63 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_2a9f) -> Self {
        Self { __comp_: __lazy_synth_three_way_comparator_less_c1cf::new(__map_value_compare_2a9f::key_comp(__comp)) }
    }
}

impl __lazy_synth_three_way_comparator_dd4c {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_i32_845e) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_i32_i32::new(*__map_value_compare_i32_845e::key_comp(
                __comp,
            )),
        }
    }
}

impl __lazy_synth_three_way_comparator_70d7 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_string_8b5f) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_string_string::__Cr_new_less_ref_a7066(
                *__map_value_compare_string_8b5f::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_cbef {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_string_f50e) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_i8_array_string::new(
                *__map_value_compare_string_f50e::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_9861 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_string_f50e) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_string_string::__Cr_new_less_ref_a7066(
                *__map_value_compare_string_f50e::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_6e63 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut WrapperTypeInfo,
        __rhs: *const pair_6126,
    ) -> __lazy_compare_result_less_1654 {
        __lazy_synth_three_way_comparator_less_c1cf::call(&raw const (*this).__comp_, __lhs, &raw const (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_dd4c {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: i32,
        __rhs: *const pair_const_i32_PerFamilyRunReports,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_i32_i32::call(__lhs, (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_70d7 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const string,
        __rhs: *const pair_const_string_CounterStat,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_string_string::__Cr_call_string_ref_string_ref_ee82f(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_cbef {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const [i8; 17],
        __rhs: *const pair_const_string_Counter,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_i8_array_string::call(__lhs, &raw const (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_9861 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const string,
        __rhs: *const pair_const_string_Counter,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_string_string::__Cr_call_string_ref_string_ref_ee82f(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_d88b {
    pub __i_: __tree_iterator_5fba,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_279f {
    pub __i_: __tree_iterator_c21f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_0535 {
    pub __i_: __tree_iterator_d769,
}

impl __map_iterator_d88b {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_5fba) -> Self { Self { __i_: __i } }
}

impl __map_iterator_279f {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_c21f) -> Self { Self { __i_: __i } }
}

impl __map_iterator_0535 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_d769) -> Self { Self { __i_: __i } }
}

impl __map_iterator_279f {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_string_CounterStat {
        __tree_iterator_c21f::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_0535 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_string_Counter {
        __tree_iterator_d769::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_d88b {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_6126 {
        pointer_traits_55b4::pointer_to(__tree_iterator_5fba::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_279f {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_string_CounterStat {
        pointer_traits_bea7::pointer_to(__tree_iterator_c21f::op_deref(&raw const (*this).__i_))
    }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_c21f::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_0535 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_d769::op_inc(&raw mut (*this).__i_);
        this
    }
}

#[inline]
pub unsafe fn op_eq(__x: __map_iterator_0535, __y: __map_iterator_0535) -> bool {
    op_eq___tree_iterator_d769_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_279f_ref(__x: __map_iterator_279f, __y: __map_iterator_279f) -> bool {
    op_eq___tree_iterator_c21f_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_d88b_ref(__x: __map_iterator_d88b, __y: __map_iterator_d88b) -> bool {
    crate::test_::benchmarks::cpp::copies::lib::__tree::op_eq(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne(__x: __map_iterator_0535, __y: __map_iterator_0535) -> bool {
    op_ne___tree_iterator_d769_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_279f_ref(__x: __map_iterator_279f, __y: __map_iterator_279f) -> bool {
    crate::test_::benchmarks::cpp::copies::lib::__tree::op_ne(__x.__i_, __y.__i_)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_8fea {
    pub __i_: __tree_const_iterator_f38d,
}

impl __map_const_iterator_8fea {
    #[inline]
    pub unsafe fn new(__i: __tree_const_iterator_f38d) -> Self { Self { __i_: __i } }

    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_string_Counter {
        __tree_const_iterator_f38d::op_deref(&raw const (*this).__i_)
    }

    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_const_string_Counter {
        pointer_traits_bee3::pointer_to(__tree_const_iterator_f38d::op_deref(&raw const (*this).__i_))
    }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_const_iterator_f38d::op_inc(&raw mut (*this).__i_);
        this
    }
}

#[inline]
pub unsafe fn op_eq___map_const_iterator_8fea_ref(
    __x: __map_const_iterator_8fea,
    __y: __map_const_iterator_8fea,
) -> bool {
    op_eq___tree_const_iterator_f38d_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_const_iterator_8fea_ref(
    __x: __map_const_iterator_8fea,
    __y: __map_const_iterator_8fea,
) -> bool {
    op_ne___tree_const_iterator_f38d_ref(__x.__i_, __y.__i_)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_c042 {
    pub __tree_: __tree_28bb,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_i32_PerFamilyRunReports {
    pub __tree_: __tree_e2ee,
}

impl rt::Destroy for map_i32_PerFamilyRunReports {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_i32_PerFamilyRunReports) { map_i32_PerFamilyRunReports::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_string_CounterStat {
    pub __tree_: __tree_4626,
}

impl rt::Destroy for map_string_CounterStat {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_string_CounterStat) { map_string_CounterStat::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UserCounters {
    pub __tree_: __tree_b5b3,
}

impl map_c042 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_28bb::ctor(
            &raw mut (*this).__tree_,
            __map_value_compare_c509::new(rt::zeroed!(less_WrapperTypeInfo_ptr)),
        );
    }
}

impl map_i32_PerFamilyRunReports {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_e2ee::ctor(&raw mut (*this).__tree_, __map_value_compare_i32_a547::new(rt::zeroed!(less_i32)));
    }
}

impl map_string_CounterStat {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_4626::ctor(&raw mut (*this).__tree_, __map_value_compare_string_cf6a::new(rt::zeroed!(less_string)));
    }
}

impl UserCounters {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_b5b3::ctor___map_value_compare_string_7a42_ref(
            &raw mut (*this).__tree_,
            __map_value_compare_string_7a42::new(rt::zeroed!(less_string)),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_UserCounters_ref_bd846(this: *mut Self, __m: *const Self) {
        __tree_b5b3::__Cr_ctor___tree_b5b3_ref_c34af(&raw mut (*this).__tree_, &raw const (*__m).__tree_);
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_UserCounters_ref_52a0f(this: *mut Self, __m: *const Self) -> *mut Self {
        __tree_b5b3::__Cr_op_assign___tree_b5b3_ref_d0129(&raw mut (*this).__tree_, &raw const (*__m).__tree_);
        this
    }

    #[inline]
    pub unsafe fn __Cr_ctor_UserCounters_ref_eb1eb(this: *mut Self, __m: *mut Self) {
        __tree_b5b3::__Cr_ctor___tree_b5b3_ref_6e92f(&raw mut (*this).__tree_, &raw mut (*__m).__tree_);
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_UserCounters_ref_bd135(this: *mut Self, __m: *mut Self) -> *mut Self {
        __tree_b5b3::__Cr_op_assign___tree_b5b3_ref_b050a(&raw mut (*this).__tree_, &raw mut (*__m).__tree_);
        this
    }
}

impl map_c042 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_28bb::dtor(&raw mut (*this).__tree_); }
}

impl map_i32_PerFamilyRunReports {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_e2ee::dtor(&raw mut (*this).__tree_); }
}

impl map_string_CounterStat {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_4626::dtor(&raw mut (*this).__tree_); }
}

impl UserCounters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_b5b3::dtor(&raw mut (*this).__tree_); }
}

impl map_string_CounterStat {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_279f {
        __map_iterator_279f::new(__tree_4626::begin(&raw mut (*this).__tree_))
    }
}

impl UserCounters {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_0535 {
        __map_iterator_0535::new(__tree_b5b3::begin(&raw mut (*this).__tree_))
    }

    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __map_const_iterator_8fea {
        __map_const_iterator_8fea::new(__tree_b5b3::begin_const(&raw const (*this).__tree_))
    }
}

impl map_c042 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_d88b {
        __map_iterator_d88b::new(__tree_28bb::end(&raw mut (*this).__tree_))
    }
}

impl map_string_CounterStat {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_279f {
        __map_iterator_279f::new(__tree_4626::end(&raw mut (*this).__tree_))
    }
}

impl UserCounters {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_0535 {
        __map_iterator_0535::new(__tree_b5b3::end(&raw mut (*this).__tree_))
    }

    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __map_const_iterator_8fea {
        __map_const_iterator_8fea::new(__tree_b5b3::end_const(&raw const (*this).__tree_))
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __tree_b5b3::size(&raw const (*this).__tree_) == 0 }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_b5b3::size(&raw const (*this).__tree_) }

    #[inline]
    pub unsafe fn at_i8_array_ref_0(this: *const Self, __arg: *const [i8; 17]) -> *const Counter {
        let mut parts = __tree_b5b3::__find_equal_i8_array_const(&raw const (*this).__tree_, __arg);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*child).is_null() {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"map::at:  key not found".as_ptr());
        }
        &raw const (*__tree_node_8d61::__get_value(__static_fancy_pointer_cast_adbf(*child))).second
    }
}

impl map_c042 {
    #[inline]
    pub unsafe fn emplace_02f1(
        this: *mut Self,
        __args: *mut *mut WrapperTypeInfo,
        __args_2: *mut Global_ObjectTemplate,
    ) -> pair_52eb {
        pair_52eb::new_17c5(__tree_28bb::__emplace_unique_495c(&raw mut (*this).__tree_, __args, __args_2))
    }
}

impl map_string_CounterStat {
    #[inline]
    pub unsafe fn emplace_string_ref_CounterStat(
        this: *mut Self,
        __args: *const string,
        __args_2: *mut ComputeStats_CounterStat,
    ) -> pair_ad47 {
        pair_ad47::new_c736(__tree_4626::__emplace_unique_string_ref_CounterStat(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }
}

impl map_string_string {
    #[inline]
    pub unsafe fn __Cr_emplace_string_ref_string_ref_string_ref_string_ref_1185_0cf50(
        this: *mut Self,
        __args: *const string,
        __args_2: *const string,
    ) -> pair_36a0 {
        pair_36a0::new_a34e(__tree_2d39::__Cr___emplace_unique_string_ref_string_ref_string_ref_string_ref_1076_14c6f(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn emplace_string_string(this: *mut Self, __args: *mut string, __args_2: *mut string) -> pair_36a0 {
        pair_36a0::new_a34e(__tree_2d39::__emplace_unique_string_string(&raw mut (*this).__tree_, __args, __args_2))
    }
}

impl map_i32_PerFamilyRunReports {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const i32) -> usize {
        __tree_e2ee::__erase_unique_i32(&raw mut (*this).__tree_, __k)
    }
}

impl UserCounters {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { __tree_b5b3::clear(&raw mut (*this).__tree_); }
}

impl map_c042 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *mut WrapperTypeInfo) -> __map_iterator_d88b {
        __map_iterator_d88b::new(__tree_28bb::find_WrapperTypeInfo_ptr(&raw mut (*this).__tree_, __k))
    }
}

impl map_string_CounterStat {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const string) -> __map_iterator_279f {
        __map_iterator_279f::new(__tree_4626::find_string(&raw mut (*this).__tree_, __k))
    }
}

impl UserCounters {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const string) -> __map_iterator_0535 {
        __map_iterator_0535::new(__tree_b5b3::find_string(&raw mut (*this).__tree_, __k))
    }

    #[inline]
    pub unsafe fn find_const(this: *const Self, __k: *const string) -> __map_const_iterator_8fea {
        __map_const_iterator_8fea::new(__tree_b5b3::find_string_const(&raw const (*this).__tree_, __k))
    }

    #[inline]
    pub unsafe fn find_i8_array_less_string_0(this: *const Self, __k: *const [i8; 17]) -> __map_const_iterator_8fea {
        __map_const_iterator_8fea::new(__tree_b5b3::find_i8_array(&raw const (*this).__tree_, __k))
    }
}

impl map_string_CounterStat {
    pub unsafe fn op_index(this: *mut Self, __k: *const string) -> *mut ComputeStats_CounterStat {
        &raw mut (*__tree_iterator_c21f::op_arrow(
            &__tree_4626::__emplace_unique_149b(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_string_ref(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl UserCounters {
    pub unsafe fn __Cr_op_index_string_ref_d70c5(this: *mut Self, __k: *const string) -> *mut Counter {
        &raw mut (*__tree_iterator_d769::op_arrow(
            &__tree_b5b3::__emplace_unique_d396(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_string_ref(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_i32_PerFamilyRunReports {
    pub unsafe fn op_index(this: *mut Self, __k: *mut i32) -> *mut BenchmarkReporter_PerFamilyRunReports {
        &raw mut (*__tree_iterator_a382::op_arrow(
            &__tree_e2ee::__emplace_unique_4e4b(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_i32(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}
