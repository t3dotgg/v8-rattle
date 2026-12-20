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

use crate::experimental::redline::copies::lib::__memory::pointer_traits::{
    pointer_traits_65e8, pointer_traits_8bf8, pointer_traits_beea, pointer_traits_dbb2,
    pointer_traits_pair_const_string_vector_Hit_ptr, pointer_traits_pair_const_string_view_i32_ptr,
};
use crate::experimental::redline::copies::lib::__tree::{
    __tree_056b, __tree_3152, __tree_6f32, __tree_8156, __tree_b6eb, __tree_bf3c, __tree_c2e5, __tree_cc5a,
    __tree_const_iterator_0ef5, __tree_const_iterator_6f40, __tree_const_iterator_7675, __tree_const_iterator_f121,
    __tree_e6ef, __tree_iterator_25f7, __tree_iterator_380e, __tree_iterator_3fdf, __tree_iterator_60b0,
    __tree_iterator_7a8e, __tree_iterator_a2c5, __tree_iterator_a6a2, __tree_iterator_d14f,
    op_eq___tree_const_iterator_0ef5_ref, op_eq___tree_const_iterator_4a92_ref, op_eq___tree_const_iterator_6f40_ref,
    op_eq___tree_const_iterator_f121_ref, op_eq___tree_iterator_a6a2_ref, op_ne___tree_const_iterator_0ef5_ref,
    op_ne___tree_const_iterator_4a92_ref, op_ne___tree_const_iterator_663f_ref, op_ne___tree_const_iterator_6f40_ref,
    op_ne___tree_const_iterator_7675_ref, op_ne___tree_const_iterator_f121_ref, op_ne___tree_iterator_7a8e_ref,
    op_ne___tree_iterator_a2c5_ref,
};
use crate::experimental::redline::copies::lib::__utility::pair::{
    __Cr_pair_const_string_Entry_2a43b, __Cr_pair_const_string_Entry_90ce0, __Cr_pair_const_string_Entry_cdd78,
    pair_9b51, pair_b8f6, pair_const_string_map_string_usize, pair_const_string_vector_Hit, pair_const_string_view_i32,
    pair_const_usize_SignatureInfo, pair_eeb5,
};
use crate::experimental::redline::copies::lib::__vector::vector::vector_Hit;
use crate::experimental::redline::copies::lib::tuple::forward_as_tuple_string_view_ref;
use crate::experimental::redline::core_::selection::{
    SelectorRegistry_Generator_Entry, SelectorRegistry_Mutator_Entry, SelectorRegistry_const_Program_Entry,
};
use crate::experimental::redline::engine::fuzzer::Fuzzer_SignatureInfo;
use crate::lib::__functional::operations::{less, less_string};
use crate::lib::__memory::pointer_traits::pointer_traits_1a38;
use crate::lib::__tree::{
    __tree_6eee, __tree_const_iterator_4a92, __tree_end_node___tree_node_base_void_ptr_ptr, __tree_iterator_846b,
    __tree_iterator_98de, __tree_node_2ade, __tree_node_base_void_ptr,
};
use crate::lib::__utility::lazy_synth_three_way_comparator::{
    __eager_compare_result, __lazy_synth_three_way_comparator_less_string_string,
    __lazy_synth_three_way_comparator_less_string_view_string,
};
use crate::lib::__utility::pair::{get_0_8344, get_1_a892, pair_const_string_string, pair_const_string_usize};
use crate::lib::__utility::piecewise_construct::{piecewise_construct, piecewise_construct_};
use crate::lib::__vector::vector::vector_usize;
use crate::lib::map::{__map_const_iterator_4d8f, __map_value_compare_string_d2b3, map_string_usize};
use crate::lib::stdexcept::__Cr___throw_out_of_range_i8_ptr_e8486;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{forward_as_tuple, forward_as_tuple_string};
use crate::src::copies::lib::__functional::operations::{less_string_view, less_usize};
use crate::src::copies::lib::__memory::pointer_traits::__static_fancy_pointer_cast_29b7;
use crate::src::copies::lib::__tree::__tree_const_iterator_663f;
use crate::src::copies::lib::__utility::lazy_synth_three_way_comparator::{
    __lazy_synth_three_way_comparator_less_string_view_string_view, __lazy_synth_three_way_comparator_less_usize_usize,
};
use crate::src::copies::lib::__utility::pair::pair_const_usize_vector_usize;
use crate::src::copies::lib::map::__map_iterator_4b37;
use crate::src::copies::lib::tuple::{
    __Cr_forward_as_tuple_usize_ref_usize_ref_1154_19b4e, forward_as_tuple_string_ref, forward_as_tuple_usize,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_3c3c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_514d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_3eb0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_acd6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_f310 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_43ab {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_eea0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_5ac0 {
    pub _empty: u8,
}

impl __map_value_compare_string_d2b3 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: Self) -> *mut Self { this }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_fbc7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_c344 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_view_a81d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_view_de5c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_usize_f128 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_usize_ea94 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_usize_e81b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_usize_521d {
    pub _empty: u8,
}

impl __map_value_compare_string_514d {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_acd6 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_43ab {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_5ac0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_c344 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_view_de5c {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_usize_ea94 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_usize_521d {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_3c3c {
    #[inline]
    pub unsafe fn new(__c: less_string) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_3eb0 {
    #[inline]
    pub unsafe fn new(__c: less_string) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_f310 {
    #[inline]
    pub unsafe fn new(__c: less_string) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_eea0 {
    #[inline]
    pub unsafe fn new(__c: less_string) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_d2b3 {
    #[inline]
    pub unsafe fn new_less(__c: less) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_fbc7 {
    #[inline]
    pub unsafe fn new(__c: less_string) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_view_a81d {
    #[inline]
    pub unsafe fn new(__c: less_string_view) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_usize_f128 {
    #[inline]
    pub unsafe fn new(__c: less_usize) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_usize_e81b {
    #[inline]
    pub unsafe fn new(__c: less_usize) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_514d {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_string_acd6 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_string_43ab {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_string_5ac0 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_string_c344 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_string_view_de5c {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_usize_ea94 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_usize_521d {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_e9bd {
    pub __comp_: __lazy_synth_three_way_comparator_less_string_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_38a0 {
    pub __comp_: __lazy_synth_three_way_comparator_less_string_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_a0d3 {
    pub __comp_: __lazy_synth_three_way_comparator_less_string_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_29f2 {
    pub __comp_: __lazy_synth_three_way_comparator_less_string_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_597a {
    pub __comp_: __lazy_synth_three_way_comparator_less_string_view_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_8996 {
    pub __comp_: __lazy_synth_three_way_comparator_less_string_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_3d94 {
    pub __comp_: __lazy_synth_three_way_comparator_less_string_view_string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_0148 {
    pub __comp_: __lazy_synth_three_way_comparator_less_usize_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_4590 {
    pub __comp_: __lazy_synth_three_way_comparator_less_usize_usize,
}

impl __lazy_synth_three_way_comparator_e9bd {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_string_514d) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_string_string::__Cr_new_less_ref_a7066(
                *__map_value_compare_string_514d::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_38a0 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_string_acd6) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_string_string::__Cr_new_less_ref_a7066(
                *__map_value_compare_string_acd6::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_a0d3 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_string_43ab) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_string_string::__Cr_new_less_ref_a7066(
                *__map_value_compare_string_43ab::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_29f2 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_string_5ac0) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_string_string::__Cr_new_less_ref_a7066(
                *__map_value_compare_string_5ac0::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_597a {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_string_d2b3) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_string_view_string::new(
                *__map_value_compare_string_d2b3::__Cr_key_comp_const_aab4c(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_8996 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_string_c344) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_string_string::__Cr_new_less_ref_a7066(
                *__map_value_compare_string_c344::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_3d94 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_string_view_de5c) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_string_view_string_view::new(
                *__map_value_compare_string_view_de5c::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_0148 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_usize_ea94) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_usize_usize::new(
                *__map_value_compare_usize_ea94::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_4590 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_usize_521d) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_usize_usize::new(
                *__map_value_compare_usize_521d::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_e9bd {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const string,
        __rhs: *const __Cr_pair_const_string_Entry_2a43b,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_string_string::__Cr_call_string_ref_string_ref_ee82f(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_38a0 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const string,
        __rhs: *const __Cr_pair_const_string_Entry_cdd78,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_string_string::__Cr_call_string_ref_string_ref_ee82f(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_a0d3 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const string,
        __rhs: *const __Cr_pair_const_string_Entry_90ce0,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_string_string::__Cr_call_string_ref_string_ref_ee82f(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_29f2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const string,
        __rhs: *const pair_const_string_map_string_usize,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_string_string::__Cr_call_string_ref_string_ref_ee82f(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_597a {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: string_view,
        __rhs: *const pair_const_string_string,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_string_view_string::call(__lhs, &raw const (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_8996 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const string,
        __rhs: *const pair_const_string_vector_Hit,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_string_string::__Cr_call_string_ref_string_ref_ee82f(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_3d94 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: string_view,
        __rhs: *const pair_const_string_view_i32,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_string_view_string_view::call(__lhs, (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_0148 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: usize,
        __rhs: *const pair_const_usize_SignatureInfo,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_usize_usize::call(__lhs, (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_4590 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: usize,
        __rhs: *const pair_const_usize_vector_usize,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_usize_usize::call(__lhs, (*__rhs).first)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_d15d {
    pub __i_: __tree_iterator_3fdf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_14c5 {
    pub __i_: __tree_iterator_d14f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_4a6a {
    pub __i_: __tree_iterator_25f7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_1299 {
    pub __i_: __tree_iterator_60b0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_0483 {
    pub __i_: __tree_iterator_a6a2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_cdbd {
    pub __i_: __tree_iterator_7a8e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_f24c {
    pub __i_: __tree_iterator_a2c5,
}

impl __map_iterator_d15d {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_3fdf) -> Self { Self { __i_: __i } }
}

impl __map_iterator_14c5 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_d14f) -> Self { Self { __i_: __i } }
}

impl __map_iterator_4a6a {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_25f7) -> Self { Self { __i_: __i } }
}

impl __map_iterator_1299 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_60b0) -> Self { Self { __i_: __i } }
}

impl __map_iterator_0483 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_a6a2) -> Self { Self { __i_: __i } }
}

impl __map_iterator_cdbd {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_7a8e) -> Self { Self { __i_: __i } }
}

impl __map_iterator_f24c {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_a2c5) -> Self { Self { __i_: __i } }
}

impl __map_iterator_4b37 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_string_usize {
        __tree_iterator_846b::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_cdbd {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_usize_SignatureInfo {
        __tree_iterator_7a8e::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_f24c {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_usize_vector_usize {
        __tree_iterator_a2c5::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_1299 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_string_vector_Hit {
        pointer_traits_pair_const_string_vector_Hit_ptr::pointer_to(__tree_iterator_60b0::op_deref(
            &raw const (*this).__i_,
        ))
    }
}

impl __map_iterator_0483 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_string_view_i32 {
        pointer_traits_pair_const_string_view_i32_ptr::pointer_to(__tree_iterator_a6a2::op_deref(
            &raw const (*this).__i_,
        ))
    }
}

impl __map_iterator_cdbd {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_7a8e::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_f24c {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_a2c5::op_inc(&raw mut (*this).__i_);
        this
    }
}

#[inline]
pub unsafe fn op_eq(__x: __map_iterator_0483, __y: __map_iterator_0483) -> bool {
    op_eq___tree_iterator_a6a2_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_f24c_ref(__x: __map_iterator_f24c, __y: __map_iterator_f24c) -> bool {
    op_ne___tree_iterator_a2c5_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_cdbd_ref(__x: __map_iterator_cdbd, __y: __map_iterator_cdbd) -> bool {
    op_ne___tree_iterator_7a8e_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne(__x: __map_iterator_1299, __y: __map_iterator_1299) -> bool {
    crate::experimental::redline::copies::lib::__tree::op_ne(__x.__i_, __y.__i_)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_6339 {
    pub __i_: __tree_const_iterator_f121,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_bdb0 {
    pub __i_: __tree_const_iterator_0ef5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_5da5 {
    pub __i_: __tree_const_iterator_6f40,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_5c61 {
    pub __i_: __tree_const_iterator_7675,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_dc4b {
    pub __i_: __tree_const_iterator_663f,
}

impl __map_const_iterator_6339 {
    #[inline]
    pub unsafe fn new(__i: __tree_const_iterator_f121) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_bdb0 {
    #[inline]
    pub unsafe fn new(__i: __tree_const_iterator_0ef5) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_5da5 {
    #[inline]
    pub unsafe fn new(__i: __tree_const_iterator_6f40) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_5c61 {
    #[inline]
    pub unsafe fn new(__i: __tree_const_iterator_7675) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_4d8f {
    #[inline]
    pub unsafe fn __Cr_new___tree_const_iterator_4a92_c0688(__i: __tree_const_iterator_4a92) -> Self {
        Self { __i_: __i }
    }
}

impl __map_const_iterator_dc4b {
    #[inline]
    pub unsafe fn new(__i: __tree_const_iterator_663f) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_6339 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const __Cr_pair_const_string_Entry_2a43b {
        __tree_const_iterator_f121::op_deref(&raw const (*this).__i_)
    }
}

impl __map_const_iterator_bdb0 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const __Cr_pair_const_string_Entry_cdd78 {
        __tree_const_iterator_0ef5::op_deref(&raw const (*this).__i_)
    }
}

impl __map_const_iterator_5da5 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const __Cr_pair_const_string_Entry_90ce0 {
        __tree_const_iterator_6f40::op_deref(&raw const (*this).__i_)
    }
}

impl __map_const_iterator_5c61 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_string_map_string_usize {
        __tree_const_iterator_7675::op_deref(&raw const (*this).__i_)
    }
}

impl __map_const_iterator_4d8f {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_string_string {
        __tree_const_iterator_4a92::op_deref(&raw const (*this).__i_)
    }
}

impl __map_const_iterator_dc4b {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_string_usize {
        __tree_const_iterator_663f::op_deref(&raw const (*this).__i_)
    }
}

impl __map_const_iterator_6339 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const __Cr_pair_const_string_Entry_2a43b {
        pointer_traits_65e8::pointer_to(__tree_const_iterator_f121::op_deref(&raw const (*this).__i_))
    }
}

impl __map_const_iterator_bdb0 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const __Cr_pair_const_string_Entry_cdd78 {
        pointer_traits_beea::pointer_to(__tree_const_iterator_0ef5::op_deref(&raw const (*this).__i_))
    }
}

impl __map_const_iterator_5da5 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const __Cr_pair_const_string_Entry_90ce0 {
        pointer_traits_dbb2::pointer_to(__tree_const_iterator_6f40::op_deref(&raw const (*this).__i_))
    }
}

impl __map_const_iterator_4d8f {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_const_string_string {
        pointer_traits_1a38::__Cr_pointer_to_pair_const_string_string_ref_90b26(__tree_const_iterator_4a92::op_deref(
            &raw const (*this).__i_,
        ))
    }
}

impl __map_const_iterator_dc4b {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_const_string_usize {
        pointer_traits_8bf8::pointer_to(__tree_const_iterator_663f::op_deref(&raw const (*this).__i_))
    }
}

impl __map_const_iterator_6339 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_const_iterator_f121::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_const_iterator_bdb0 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_const_iterator_0ef5::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_const_iterator_5da5 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_const_iterator_6f40::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_const_iterator_5c61 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_const_iterator_7675::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_const_iterator_4d8f {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_const_iterator_4a92::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_const_iterator_dc4b {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_const_iterator_663f::op_inc(&raw mut (*this).__i_);
        this
    }
}

#[inline]
pub unsafe fn op_eq___map_const_iterator_6339_ref(
    __x: __map_const_iterator_6339,
    __y: __map_const_iterator_6339,
) -> bool {
    op_eq___tree_const_iterator_f121_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_const_iterator_bdb0_ref(
    __x: __map_const_iterator_bdb0,
    __y: __map_const_iterator_bdb0,
) -> bool {
    op_eq___tree_const_iterator_0ef5_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_const_iterator_4d8f_ref(
    __x: __map_const_iterator_4d8f,
    __y: __map_const_iterator_4d8f,
) -> bool {
    op_eq___tree_const_iterator_4a92_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_const_iterator_5da5_ref(
    __x: __map_const_iterator_5da5,
    __y: __map_const_iterator_5da5,
) -> bool {
    op_eq___tree_const_iterator_6f40_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_const_iterator_dc4b_ref(
    __x: __map_const_iterator_dc4b,
    __y: __map_const_iterator_dc4b,
) -> bool {
    op_ne___tree_const_iterator_663f_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_const_iterator_6339_ref(
    __x: __map_const_iterator_6339,
    __y: __map_const_iterator_6339,
) -> bool {
    op_ne___tree_const_iterator_f121_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_const_iterator_5c61_ref(
    __x: __map_const_iterator_5c61,
    __y: __map_const_iterator_5c61,
) -> bool {
    op_ne___tree_const_iterator_7675_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_const_iterator_bdb0_ref(
    __x: __map_const_iterator_bdb0,
    __y: __map_const_iterator_bdb0,
) -> bool {
    op_ne___tree_const_iterator_0ef5_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_const_iterator_4d8f_ref(
    __x: __map_const_iterator_4d8f,
    __y: __map_const_iterator_4d8f,
) -> bool {
    op_ne___tree_const_iterator_4a92_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_const_iterator_5da5_ref(
    __x: __map_const_iterator_5da5,
    __y: __map_const_iterator_5da5,
) -> bool {
    op_ne___tree_const_iterator_6f40_ref(__x.__i_, __y.__i_)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_map_string_Entry_a6503 {
    pub __tree_: __tree_e6ef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_map_string_Entry_97a73 {
    pub __tree_: __tree_cc5a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_map_string_Entry_6911d {
    pub __tree_: __tree_056b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_string_map_string_usize {
    pub __tree_: __tree_8156,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_string_string_less {
    pub __tree_: __tree_3152,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_string_vector_Hit {
    pub __tree_: __tree_6f32,
}

impl rt::Destroy for map_string_vector_Hit {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_string_vector_Hit) { map_string_vector_Hit::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_string_view_i32 {
    pub __tree_: __tree_b6eb,
}

impl rt::Destroy for map_string_view_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_string_view_i32) { map_string_view_i32::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_usize_SignatureInfo {
    pub __tree_: __tree_c2e5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_usize_vector_usize {
    pub __tree_: __tree_bf3c,
}

impl rt::Destroy for map_usize_vector_usize {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_usize_vector_usize) { map_usize_vector_usize::dtor(this) }
}

impl __Cr_map_string_Entry_a6503 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_e6ef::ctor(&raw mut (*this).__tree_, __map_value_compare_string_3c3c::new(rt::zeroed!(less_string)));
    }
}

impl __Cr_map_string_Entry_97a73 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_cc5a::ctor(&raw mut (*this).__tree_, __map_value_compare_string_3eb0::new(rt::zeroed!(less_string)));
    }
}

impl __Cr_map_string_Entry_6911d {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_056b::ctor(&raw mut (*this).__tree_, __map_value_compare_string_f310::new(rt::zeroed!(less_string)));
    }
}

impl map_string_map_string_usize {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_8156::ctor(&raw mut (*this).__tree_, __map_value_compare_string_eea0::new(rt::zeroed!(less_string)));
    }
}

impl map_string_string_less {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_3152::ctor(&raw mut (*this).__tree_, __map_value_compare_string_d2b3::new_less(rt::zeroed!(less)));
    }
}

impl map_string_vector_Hit {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_6f32::ctor(&raw mut (*this).__tree_, __map_value_compare_string_fbc7::new(rt::zeroed!(less_string)));
    }
}

impl map_string_view_i32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_b6eb::ctor(
            &raw mut (*this).__tree_,
            __map_value_compare_string_view_a81d::new(rt::zeroed!(less_string_view)),
        );
    }
}

impl map_usize_SignatureInfo {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_c2e5::ctor(&raw mut (*this).__tree_, __map_value_compare_usize_f128::new(rt::zeroed!(less_usize)));
    }
}

impl map_usize_vector_usize {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_bf3c::ctor(&raw mut (*this).__tree_, __map_value_compare_usize_e81b::new(rt::zeroed!(less_usize)));
    }
}

impl map_string_string_less {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __m: *mut Self) -> *mut Self {
        __tree_3152::op_assign(&raw mut (*this).__tree_, &raw mut (*__m).__tree_);
        this
    }
}

impl map_string_map_string_usize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_8156::dtor(&raw mut (*this).__tree_); }
}

impl map_string_string_less {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_3152::dtor(&raw mut (*this).__tree_); }
}

impl map_string_vector_Hit {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_6f32::dtor(&raw mut (*this).__tree_); }
}

impl map_string_view_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_b6eb::dtor(&raw mut (*this).__tree_); }
}

impl map_usize_SignatureInfo {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_c2e5::dtor(&raw mut (*this).__tree_); }
}

impl map_usize_vector_usize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_bf3c::dtor(&raw mut (*this).__tree_); }
}

impl map_usize_SignatureInfo {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_cdbd {
        __map_iterator_cdbd::new(__tree_c2e5::begin(&raw mut (*this).__tree_))
    }
}

impl map_usize_vector_usize {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_f24c {
        __map_iterator_f24c::new(__tree_bf3c::begin(&raw mut (*this).__tree_))
    }
}

impl __Cr_map_string_Entry_a6503 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __map_const_iterator_6339 {
        __map_const_iterator_6339::new(__tree_e6ef::begin(&raw const (*this).__tree_))
    }
}

impl __Cr_map_string_Entry_97a73 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __map_const_iterator_bdb0 {
        __map_const_iterator_bdb0::new(__tree_cc5a::begin(&raw const (*this).__tree_))
    }
}

impl __Cr_map_string_Entry_6911d {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __map_const_iterator_5da5 {
        __map_const_iterator_5da5::new(__tree_056b::begin(&raw const (*this).__tree_))
    }
}

impl map_string_map_string_usize {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __map_const_iterator_5c61 {
        __map_const_iterator_5c61::new(__tree_8156::begin(&raw const (*this).__tree_))
    }
}

impl map_string_string_less {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __map_const_iterator_4d8f {
        __map_const_iterator_4d8f::__Cr_new___tree_const_iterator_4a92_c0688(__tree_3152::begin(
            &raw const (*this).__tree_,
        ))
    }
}

impl map_string_usize {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __map_const_iterator_dc4b {
        __map_const_iterator_dc4b::new(__tree_6eee::begin_const(&raw const (*this).__tree_))
    }
}

impl map_string_vector_Hit {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_1299 {
        __map_iterator_1299::new(__tree_6f32::end(&raw mut (*this).__tree_))
    }
}

impl map_string_view_i32 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_0483 {
        __map_iterator_0483::new(__tree_b6eb::end(&raw mut (*this).__tree_))
    }
}

impl map_usize_SignatureInfo {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_cdbd {
        __map_iterator_cdbd::new(__tree_c2e5::end(&raw mut (*this).__tree_))
    }
}

impl map_usize_vector_usize {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_f24c {
        __map_iterator_f24c::new(__tree_bf3c::end(&raw mut (*this).__tree_))
    }
}

impl __Cr_map_string_Entry_a6503 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __map_const_iterator_6339 {
        __map_const_iterator_6339::new(__tree_e6ef::end(&raw const (*this).__tree_))
    }
}

impl __Cr_map_string_Entry_97a73 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __map_const_iterator_bdb0 {
        __map_const_iterator_bdb0::new(__tree_cc5a::end(&raw const (*this).__tree_))
    }
}

impl __Cr_map_string_Entry_6911d {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __map_const_iterator_5da5 {
        __map_const_iterator_5da5::new(__tree_056b::end(&raw const (*this).__tree_))
    }
}

impl map_string_map_string_usize {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __map_const_iterator_5c61 {
        __map_const_iterator_5c61::new(__tree_8156::end(&raw const (*this).__tree_))
    }
}

impl map_string_string_less {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __map_const_iterator_4d8f {
        __map_const_iterator_4d8f::__Cr_new___tree_const_iterator_4a92_c0688(__tree_3152::end(
            &raw const (*this).__tree_,
        ))
    }
}

impl map_string_usize {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __map_const_iterator_dc4b {
        __map_const_iterator_dc4b::new(__tree_6eee::end_const(&raw const (*this).__tree_))
    }
}

impl __Cr_map_string_Entry_a6503 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_e6ef::size(&raw const (*this).__tree_) }
}

impl __Cr_map_string_Entry_97a73 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_cc5a::size(&raw const (*this).__tree_) }
}

impl __Cr_map_string_Entry_6911d {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_056b::size(&raw const (*this).__tree_) }
}

impl map_string_map_string_usize {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_8156::size(&raw const (*this).__tree_) }
}

impl map_usize_SignatureInfo {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_c2e5::size(&raw const (*this).__tree_) }
}

impl map_usize_vector_usize {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_bf3c::size(&raw const (*this).__tree_) }
}

impl __Cr_map_string_Entry_a6503 {
    #[inline]
    pub unsafe fn emplace_string_ref_Entry(
        this: *mut Self,
        __args: *mut string,
        __args_2: *mut SelectorRegistry_const_Program_Entry,
    ) -> pair_9b51 {
        pair_9b51::new_452c(__tree_e6ef::__emplace_unique_string_ref_Entry(&raw mut (*this).__tree_, __args, __args_2))
    }
}

impl __Cr_map_string_Entry_97a73 {
    #[inline]
    pub unsafe fn emplace_string_ref_Entry(
        this: *mut Self,
        __args: *mut string,
        __args_2: *mut SelectorRegistry_Generator_Entry,
    ) -> pair_b8f6 {
        pair_b8f6::new_6f63(__tree_cc5a::__emplace_unique_string_ref_Entry(&raw mut (*this).__tree_, __args, __args_2))
    }
}

impl __Cr_map_string_Entry_6911d {
    #[inline]
    pub unsafe fn emplace_string_ref_Entry(
        this: *mut Self,
        __args: *mut string,
        __args_2: *mut SelectorRegistry_Mutator_Entry,
    ) -> pair_eeb5 {
        pair_eeb5::new_ef83(__tree_056b::__emplace_unique_string_ref_Entry(&raw mut (*this).__tree_, __args, __args_2))
    }
}

impl map_string_vector_Hit {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const string) -> __map_iterator_1299 {
        __map_iterator_1299::new(__tree_6f32::find_string(&raw mut (*this).__tree_, __k))
    }
}

impl map_string_view_i32 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const string_view) -> __map_iterator_0483 {
        __map_iterator_0483::new(__tree_b6eb::find_string_view(&raw mut (*this).__tree_, __k))
    }
}

impl __Cr_map_string_Entry_a6503 {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const string) -> __map_const_iterator_6339 {
        __map_const_iterator_6339::new(__tree_e6ef::find_string(&raw const (*this).__tree_, __k))
    }
}

impl __Cr_map_string_Entry_97a73 {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const string) -> __map_const_iterator_bdb0 {
        __map_const_iterator_bdb0::new(__tree_cc5a::find_string(&raw const (*this).__tree_, __k))
    }
}

impl __Cr_map_string_Entry_6911d {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const string) -> __map_const_iterator_5da5 {
        __map_const_iterator_5da5::new(__tree_056b::find_string(&raw const (*this).__tree_, __k))
    }
}

impl map_string_string_less {
    #[inline]
    pub unsafe fn find_string_view_less_0(this: *const Self, __k: *const string_view) -> __map_const_iterator_4d8f {
        __map_const_iterator_4d8f::__Cr_new___tree_const_iterator_4a92_c0688(__tree_3152::find_string_view(
            &raw const (*this).__tree_,
            __k,
        ))
    }
}

impl map_string_map_string_usize {
    pub unsafe fn op_index(this: *mut Self, __k: *const string) -> *mut map_string_usize {
        &raw mut (*__tree_iterator_380e::op_arrow(
            &__tree_8156::__emplace_unique_6ea8(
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

impl map_string_vector_Hit {
    pub unsafe fn op_index(this: *mut Self, __k: *const string) -> *mut vector_Hit {
        &raw mut (*__tree_iterator_60b0::op_arrow(
            &__tree_6f32::__emplace_unique_900a(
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

impl map_string_view_i32 {
    pub unsafe fn op_index(this: *mut Self, __k: *const string_view) -> *mut i32 {
        &raw mut (*__tree_iterator_a6a2::op_arrow(
            &__tree_b6eb::__emplace_unique_21c2(
                &raw mut (*this).__tree_,
                piecewise_construct,
                &mut forward_as_tuple_string_view_ref(__k),
                forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_usize_SignatureInfo {
    pub unsafe fn op_index(this: *mut Self, __k: *const usize) -> *mut Fuzzer_SignatureInfo {
        &raw mut (*__tree_iterator_7a8e::op_arrow(
            &__tree_c2e5::__emplace_unique_64b3(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_usize_ref_usize_ref_1154_19b4e(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_string_string_less {
    pub unsafe fn op_index(this: *mut Self, __k: *mut string) -> *mut string {
        &raw mut (*__tree_iterator_98de::__Cr_op_arrow_const_c5023(
            &__tree_3152::__emplace_unique_e49c(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_string(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_usize_vector_usize {
    pub unsafe fn op_index(this: *mut Self, __k: *mut usize) -> *mut vector_usize {
        &raw mut (*__tree_iterator_a2c5::op_arrow(
            &__tree_bf3c::__emplace_unique_1627(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_usize(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_string_usize {
    pub unsafe fn at(this: *const Self, __k: *const string) -> *const usize {
        let mut parts = __tree_6eee::__find_equal_string_const(&raw const (*this).__tree_, __k);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*child).is_null() {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"map::at:  key not found".as_ptr());
        }
        &raw const (*__tree_node_2ade::__Cr___get_value_90f44(__static_fancy_pointer_cast_29b7(*child))).second
    }
}
