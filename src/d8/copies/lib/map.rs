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

use crate::include::v8_isolate::Isolate;
use crate::lib::__functional::operations::{less, less_string};
use crate::lib::__utility::lazy_synth_three_way_comparator::{
    __eager_compare_result, __lazy_synth_three_way_comparator_less_string_string,
};
use crate::lib::__utility::piecewise_construct::{piecewise_construct, piecewise_construct_};
use crate::lib::string::string;
use crate::lib::tuple::forward_as_tuple;
use crate::src::base::platform::time::TimeTicks;
use crate::src::copies::lib::__functional::operations::__Cr_less_Isolate_ptr_e452a;
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_CachedData;
use crate::src::copies::lib::__tree::{__tree_32b9, __tree_iterator_ce59};
use crate::src::copies::lib::__utility::lazy_synth_three_way_comparator::{
    __Cr___lazy_compare_result_less_Isolate_ptr_Isolate_ptr_8a243,
    __Cr___lazy_synth_three_way_comparator_less_Isolate_ptr_Isolate_ptr_9dab8,
};
use crate::src::copies::lib::map::{__map_iterator_51cf, map_u32_u32};
use crate::src::copies::lib::tuple::{
    __Cr_forward_as_tuple_Isolate_ptr_ref_Isolate_ptr_ref_1154_59bd3, forward_as_tuple_string_ref, forward_as_tuple_u32,
};
use crate::src::d8::copies::lib::__functional::operations::{
    less_pair_string_ModuleType, less_pair_string_ScriptType, less_shared_ptr_Worker,
};
use crate::src::d8::copies::lib::__memory::pointer_traits::{
    pointer_traits_06aa, pointer_traits_59cf, pointer_traits_72bb, pointer_traits_ef25,
    pointer_traits_pair_const_string_TimeTicks_ptr,
};
use crate::src::d8::copies::lib::__memory::shared_ptr::shared_ptr_Worker;
use crate::src::d8::copies::lib::__tree::{
    __tree_2746, __tree_4bc3, __tree_bcbe, __tree_const_iterator_05fa, __tree_const_iterator_2ee8,
    __tree_const_iterator_a0aa, __tree_d522, __tree_daff, __tree_f33f, __tree_iterator_3784, __tree_iterator_538c,
    __tree_iterator_9024, __tree_iterator_a414, __tree_iterator_a665, __tree_iterator_c53f,
    op_eq___tree_const_iterator_05fa_ref, op_eq___tree_iterator_a414_ref, op_ne___tree_iterator_538c_ref,
    op_ne___tree_iterator_9024_ref, op_ne___tree_iterator_c53f_ref,
};
use crate::src::d8::copies::lib::__utility::lazy_synth_three_way_comparator::{
    __lazy_synth_three_way_comparator_c1d4, __lazy_synth_three_way_comparator_less_9a70,
    __lazy_synth_three_way_comparator_less_bf62, __lazy_synth_three_way_comparator_less_e1a3,
};
use crate::src::d8::copies::lib::__utility::pair::{
    pair_0f4c, pair_1397, pair_4c43, pair_54d3, pair_9589, pair_Global_Context_Global_Function,
    pair_Global_Function_Global_Context, pair_b632, pair_c261, pair_cfc1, pair_const_string_TimeTicks, pair_ef31,
    pair_f087, pair_f574, pair_string_ModuleType, pair_string_ScriptType,
};
use crate::src::d8::copies::lib::tuple::{forward_as_tuple_TimeTicks, forward_as_tuple_pair_string_ScriptType_ref};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_9f9d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_af3b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_b414 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_ed91 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_f7b6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_7fdd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_dab2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_ce66 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_b7af {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_f743 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_Isolate_ptr_55e8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_Isolate_ptr_771d {
    pub _empty: u8,
}

impl __map_value_compare_af3b {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_ed91 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_7fdd {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_ce66 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_f743 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_Isolate_ptr_771d {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_9f9d {
    #[inline]
    pub unsafe fn new(__c: less_pair_string_ModuleType) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_b414 {
    #[inline]
    pub unsafe fn new(__c: less_pair_string_ModuleType) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_f7b6 {
    #[inline]
    pub unsafe fn new(__c: less_pair_string_ScriptType) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_dab2 {
    #[inline]
    pub unsafe fn new(__c: less_shared_ptr_Worker) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_b7af {
    #[inline]
    pub unsafe fn new(__c: less_string) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_Isolate_ptr_55e8 {
    #[inline]
    pub unsafe fn new(__c: __Cr_less_Isolate_ptr_e452a) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_9f9d {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less_pair_string_ModuleType {
        this as *const less_pair_string_ModuleType
    }
}

impl __map_value_compare_af3b {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_b414 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less_pair_string_ModuleType {
        this as *const less_pair_string_ModuleType
    }
}

impl __map_value_compare_ed91 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_7fdd {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_ce66 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_string_f743 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_Isolate_ptr_771d {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_f2ac {
    pub __comp_: __lazy_synth_three_way_comparator_c1d4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_9534 {
    pub __comp_: __lazy_synth_three_way_comparator_less_bf62,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_1a85 {
    pub __comp_: __lazy_synth_three_way_comparator_c1d4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_ac30 {
    pub __comp_: __lazy_synth_three_way_comparator_less_bf62,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_3f1d {
    pub __comp_: __lazy_synth_three_way_comparator_less_e1a3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_a463 {
    pub __comp_: __lazy_synth_three_way_comparator_less_9a70,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_71c2 {
    pub __comp_: __lazy_synth_three_way_comparator_less_string_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_2e26 {
    pub __comp_: __Cr___lazy_synth_three_way_comparator_less_Isolate_ptr_Isolate_ptr_9dab8,
}

impl __lazy_synth_three_way_comparator_f2ac {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_9f9d) -> Self {
        Self { __comp_: __lazy_synth_three_way_comparator_c1d4::new(*__map_value_compare_9f9d::key_comp(__comp)) }
    }
}

impl __lazy_synth_three_way_comparator_9534 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_af3b) -> Self {
        Self { __comp_: __lazy_synth_three_way_comparator_less_bf62::new(*__map_value_compare_af3b::key_comp(__comp)) }
    }
}

impl __lazy_synth_three_way_comparator_1a85 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_b414) -> Self {
        Self { __comp_: __lazy_synth_three_way_comparator_c1d4::new(*__map_value_compare_b414::key_comp(__comp)) }
    }
}

impl __lazy_synth_three_way_comparator_ac30 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_ed91) -> Self {
        Self { __comp_: __lazy_synth_three_way_comparator_less_bf62::new(*__map_value_compare_ed91::key_comp(__comp)) }
    }
}

impl __lazy_synth_three_way_comparator_3f1d {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_7fdd) -> Self {
        Self { __comp_: __lazy_synth_three_way_comparator_less_e1a3::new(*__map_value_compare_7fdd::key_comp(__comp)) }
    }
}

impl __lazy_synth_three_way_comparator_a463 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_ce66) -> Self {
        Self { __comp_: __lazy_synth_three_way_comparator_less_9a70::new(*__map_value_compare_ce66::key_comp(__comp)) }
    }
}

impl __lazy_synth_three_way_comparator_71c2 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_string_f743) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_string_string::__Cr_new_less_ref_a7066(
                *__map_value_compare_string_f743::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_2e26 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_Isolate_ptr_771d) -> Self {
        Self {
            __comp_: __Cr___lazy_synth_three_way_comparator_less_Isolate_ptr_Isolate_ptr_9dab8::new(
                __map_value_compare_Isolate_ptr_771d::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_f2ac {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const pair_string_ModuleType,
        __rhs: *const pair_9589,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_c1d4::call(__lhs, &raw const (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_9534 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const pair_string_ModuleType,
        __rhs: *const pair_9589,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_bf62::call(__lhs, &raw const (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_1a85 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const pair_string_ModuleType,
        __rhs: *const pair_4c43,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_c1d4::call(__lhs, &raw const (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_ac30 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const pair_string_ModuleType,
        __rhs: *const pair_4c43,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_bf62::call(__lhs, &raw const (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_3f1d {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const pair_string_ScriptType,
        __rhs: *const pair_f574,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_e1a3::call(__lhs, &raw const (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_a463 {
    #[inline]
    pub unsafe fn call(this: *const Self, __lhs: shared_ptr_Worker, __rhs: *const pair_ef31) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_9a70::call(__lhs, (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_71c2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const string,
        __rhs: *const pair_const_string_TimeTicks,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_string_string::__Cr_call_string_ref_string_ref_ee82f(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_2e26 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut Isolate,
        __rhs: *const pair_54d3,
    ) -> __Cr___lazy_compare_result_less_Isolate_ptr_Isolate_ptr_8a243 {
        __Cr___lazy_synth_three_way_comparator_less_Isolate_ptr_Isolate_ptr_9dab8::call(
            &raw const (*this).__comp_,
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_fbf0 {
    pub __i_: __tree_iterator_c53f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_db7e {
    pub __i_: __tree_iterator_3784,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_f2ec {
    pub __i_: __tree_iterator_9024,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_6360 {
    pub __i_: __tree_iterator_a665,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_2950 {
    pub __i_: __tree_iterator_a414,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_283e {
    pub __i_: __tree_iterator_538c,
}

impl __map_iterator_fbf0 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_c53f) -> Self { Self { __i_: __i } }
}

impl __map_iterator_db7e {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_3784) -> Self { Self { __i_: __i } }
}

impl __map_iterator_f2ec {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_9024) -> Self { Self { __i_: __i } }
}

impl __map_iterator_6360 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_a665) -> Self { Self { __i_: __i } }
}

impl __map_iterator_2950 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_a414) -> Self { Self { __i_: __i } }
}

impl __map_iterator_283e {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_538c) -> Self { Self { __i_: __i } }
}

impl __map_iterator_fbf0 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_9589 {
        pointer_traits_59cf::pointer_to(__tree_iterator_c53f::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_db7e {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_4c43 {
        pointer_traits_72bb::pointer_to(__tree_iterator_3784::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_f2ec {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_f574 {
        pointer_traits_ef25::pointer_to(__tree_iterator_9024::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_2950 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_string_TimeTicks {
        pointer_traits_pair_const_string_TimeTicks_ptr::pointer_to(__tree_iterator_a414::op_deref(
            &raw const (*this).__i_,
        ))
    }
}

impl __map_iterator_51cf {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        __tree_iterator_ce59::op_dec(&raw mut (*this).__i_);
        this
    }
}

#[inline]
pub unsafe fn op_eq(__x: __map_iterator_2950, __y: __map_iterator_2950) -> bool {
    op_eq___tree_iterator_a414_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_fbf0_ref(__x: __map_iterator_fbf0, __y: __map_iterator_fbf0) -> bool {
    op_ne___tree_iterator_c53f_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne(__x: __map_iterator_283e, __y: __map_iterator_283e) -> bool {
    op_ne___tree_iterator_538c_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_db7e_ref(__x: __map_iterator_db7e, __y: __map_iterator_db7e) -> bool {
    crate::src::d8::copies::lib::__tree::op_ne(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_f2ec_ref(__x: __map_iterator_f2ec, __y: __map_iterator_f2ec) -> bool {
    op_ne___tree_iterator_9024_ref(__x.__i_, __y.__i_)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_df52 {
    pub __i_: __tree_const_iterator_05fa,
}

impl __map_const_iterator_df52 {
    #[inline]
    pub unsafe fn new(__i: __tree_const_iterator_05fa) -> Self { Self { __i_: __i } }

    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_ef31 {
        pointer_traits_06aa::pointer_to(__tree_const_iterator_05fa::op_deref(&raw const (*this).__i_))
    }
}

#[inline]
pub unsafe fn op_eq___map_const_iterator_df52_ref(
    __x: __map_const_iterator_df52,
    __y: __map_const_iterator_df52,
) -> bool {
    op_eq___tree_const_iterator_05fa_ref(__x.__i_, __y.__i_)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_16a7 {
    pub __tree_: __tree_d522,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_c187 {
    pub __tree_: __tree_4bc3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_6c33 {
    pub __tree_: __tree_2746,
}

impl rt::Destroy for map_6c33 {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_6c33) { map_6c33::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_fd8b {
    pub __tree_: __tree_f33f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_string_TimeTicks {
    pub __tree_: __tree_bcbe,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_Isolate_ptr_32c4 {
    pub __tree_: __tree_daff,
}

impl rt::Destroy for map_Isolate_ptr_32c4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_Isolate_ptr_32c4) { map_Isolate_ptr_32c4::dtor(this) }
}

impl map_16a7 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_d522::ctor(
            &raw mut (*this).__tree_,
            __map_value_compare_9f9d::new(rt::zeroed!(less_pair_string_ModuleType)),
        );
    }
}

impl map_c187 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_4bc3::ctor(
            &raw mut (*this).__tree_,
            __map_value_compare_b414::new(rt::zeroed!(less_pair_string_ModuleType)),
        );
    }
}

impl map_6c33 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_2746::ctor(
            &raw mut (*this).__tree_,
            __map_value_compare_f7b6::new(rt::zeroed!(less_pair_string_ScriptType)),
        );
    }
}

impl map_fd8b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_f33f::ctor(&raw mut (*this).__tree_, __map_value_compare_dab2::new(rt::zeroed!(less_shared_ptr_Worker)));
    }
}

impl map_string_TimeTicks {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_bcbe::ctor(&raw mut (*this).__tree_, __map_value_compare_string_b7af::new(rt::zeroed!(less_string)));
    }
}

impl map_Isolate_ptr_32c4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_daff::ctor(
            &raw mut (*this).__tree_,
            __map_value_compare_Isolate_ptr_55e8::new(rt::zeroed!(__Cr_less_Isolate_ptr_e452a)),
        );
    }
}

impl map_16a7 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_d522::dtor(&raw mut (*this).__tree_); }
}

impl map_c187 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_4bc3::dtor(&raw mut (*this).__tree_); }
}

impl map_6c33 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_2746::dtor(&raw mut (*this).__tree_); }
}

impl map_fd8b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_f33f::dtor(&raw mut (*this).__tree_); }
}

impl map_string_TimeTicks {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_bcbe::dtor(&raw mut (*this).__tree_); }
}

impl map_Isolate_ptr_32c4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_daff::dtor(&raw mut (*this).__tree_); }
}

impl map_16a7 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_fbf0 {
        __map_iterator_fbf0::new(__tree_d522::end(&raw mut (*this).__tree_))
    }
}

impl map_c187 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_db7e {
        __map_iterator_db7e::new(__tree_4bc3::end(&raw mut (*this).__tree_))
    }
}

impl map_6c33 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_f2ec {
        __map_iterator_f2ec::new(__tree_2746::end(&raw mut (*this).__tree_))
    }
}

impl map_string_TimeTicks {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_2950 {
        __map_iterator_2950::new(__tree_bcbe::end(&raw mut (*this).__tree_))
    }
}

impl map_Isolate_ptr_32c4 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_283e {
        __map_iterator_283e::new(__tree_daff::end(&raw mut (*this).__tree_))
    }
}

impl map_fd8b {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __map_const_iterator_df52 {
        __map_const_iterator_df52::new(__tree_f33f::end_const(&raw const (*this).__tree_))
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __tree_f33f::size(&raw const (*this).__tree_) == 0 }

    #[inline]
    pub unsafe fn emplace_713c(
        this: *mut Self,
        __args: *const shared_ptr_Worker,
        __args_2: *mut pair_Global_Context_Global_Function,
    ) -> pair_c261 {
        pair_c261::new_98b9(__tree_f33f::__emplace_unique_5f97(&raw mut (*this).__tree_, __args, __args_2))
    }
}

impl map_16a7 {
    #[inline]
    pub unsafe fn insert_17a6(this: *mut Self, __p: *mut pair_cfc1) -> pair_1397 {
        pair_1397::new_da7b(__tree_d522::__emplace_unique_f770(&raw mut (*this).__tree_, __p))
    }
}

impl map_c187 {
    #[inline]
    pub unsafe fn insert_7ced(this: *mut Self, __p: *mut pair_b632) -> pair_0f4c {
        pair_0f4c::new_89e3(__tree_4bc3::__emplace_unique_489e(&raw mut (*this).__tree_, __p))
    }
}

impl map_string_TimeTicks {
    #[inline]
    pub unsafe fn try_emplace_TimeTicks(this: *mut Self, __k: *const string, __args: *mut TimeTicks) -> pair_f087 {
        pair_f087::new_ceb3(__tree_bcbe::__emplace_unique_3025(
            &raw mut (*this).__tree_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_string_ref(__k),
            &mut forward_as_tuple_TimeTicks(__args),
        ))
    }
}

impl map_16a7 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __map_iterator_fbf0) -> __map_iterator_fbf0 {
        __map_iterator_fbf0::new(__tree_d522::erase(
            &raw mut (*this).__tree_,
            __tree_const_iterator_2ee8::new(__p.__i_),
        ))
    }
}

impl map_string_TimeTicks {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __map_iterator_2950) -> __map_iterator_2950 {
        __map_iterator_2950::new(__tree_bcbe::erase(
            &raw mut (*this).__tree_,
            __tree_const_iterator_a0aa::new(__p.__i_),
        ))
    }
}

impl map_fd8b {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const shared_ptr_Worker) -> usize {
        __tree_f33f::__erase_unique_shared_ptr_Worker(&raw mut (*this).__tree_, __k)
    }
}

impl map_Isolate_ptr_32c4 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const *mut Isolate) -> usize {
        __tree_daff::__erase_unique_Isolate_ptr(&raw mut (*this).__tree_, __k)
    }
}

impl map_6c33 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { __tree_2746::clear(&raw mut (*this).__tree_); }
}

impl map_16a7 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const pair_string_ModuleType) -> __map_iterator_fbf0 {
        __map_iterator_fbf0::new(__tree_d522::find_pair_string_ModuleType(&raw mut (*this).__tree_, __k))
    }
}

impl map_c187 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const pair_string_ModuleType) -> __map_iterator_db7e {
        __map_iterator_db7e::new(__tree_4bc3::find_pair_string_ModuleType(&raw mut (*this).__tree_, __k))
    }
}

impl map_6c33 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const pair_string_ScriptType) -> __map_iterator_f2ec {
        __map_iterator_f2ec::new(__tree_2746::find_pair_string_ScriptType(&raw mut (*this).__tree_, __k))
    }
}

impl map_string_TimeTicks {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const string) -> __map_iterator_2950 {
        __map_iterator_2950::new(__tree_bcbe::find_string(&raw mut (*this).__tree_, __k))
    }
}

impl map_Isolate_ptr_32c4 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *mut Isolate) -> __map_iterator_283e {
        __map_iterator_283e::new(__tree_daff::find_Isolate_ptr(&raw mut (*this).__tree_, __k))
    }
}

impl map_fd8b {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const shared_ptr_Worker) -> __map_const_iterator_df52 {
        __map_const_iterator_df52::new(__tree_f33f::find_shared_ptr_Worker_const(&raw const (*this).__tree_, __k))
    }
}

impl map_16a7 {
    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const pair_string_ModuleType) -> usize {
        __tree_d522::__count_unique_pair_string_ModuleType(&raw const (*this).__tree_, __k)
    }
}

impl map_c187 {
    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const pair_string_ModuleType) -> usize {
        __tree_4bc3::__count_unique_pair_string_ModuleType(&raw const (*this).__tree_, __k)
    }
}

impl map_u32_u32 {
    #[inline]
    pub unsafe fn upper_bound(this: *mut Self, __k: *const u32) -> __map_iterator_51cf {
        __map_iterator_51cf::new(__tree_32b9::__upper_bound_unique_u32(&raw mut (*this).__tree_, __k))
    }
}

impl map_6c33 {
    pub unsafe fn op_index(this: *mut Self, __k: *const pair_string_ScriptType) -> *mut unique_ptr_CachedData {
        &raw mut (*__tree_iterator_9024::op_arrow(
            &__tree_2746::__emplace_unique_3f45(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_pair_string_ScriptType_ref(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_Isolate_ptr_32c4 {
    pub unsafe fn op_index(this: *mut Self, __k: *const *mut Isolate) -> *mut pair_Global_Function_Global_Context {
        &raw mut (*__tree_iterator_538c::op_arrow(
            &__tree_daff::__emplace_unique_a8d5(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_Isolate_ptr_ref_Isolate_ptr_ref_1154_59bd3(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_u32_u32 {
    pub unsafe fn __Cr_op_index_u32_ref_c1333(this: *mut Self, __k: *mut u32) -> *mut u32 {
        &raw mut (*__tree_iterator_ce59::op_arrow(
            &__tree_32b9::__emplace_unique_257a(
                &raw mut (*this).__tree_,
                piecewise_construct,
                &mut forward_as_tuple_u32(__k),
                forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}
