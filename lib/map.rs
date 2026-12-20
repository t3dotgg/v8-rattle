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

use crate::lib::__functional::operations::less;
use crate::lib::__memory::pointer_traits::pointer_traits_1d14;
use crate::lib::__memory::unique_ptr::unique_ptr_SyncPointState;
use crate::lib::__tree::{
    __tree_2d39, __tree_6eee, __tree_ae29, __tree_const_iterator_4a92, __tree_iterator_98de, __tree_iterator_f3e2,
};
use crate::lib::__utility::lazy_synth_three_way_comparator::{
    __eager_compare_result, __lazy_synth_three_way_comparator_less_string_string,
    __lazy_synth_three_way_comparator_less_string_view_string,
};
use crate::lib::__utility::pair::pair_const_string_4bbf;
use crate::lib::__utility::piecewise_construct::piecewise_construct_;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{forward_as_tuple, forward_as_tuple_string};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_a718 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_d2b3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_e632 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_5332 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_2888 {
    pub _empty: u8,
}

impl __map_value_compare_string_e632 {
    #[inline]
    pub unsafe fn new(__c: less) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_91ce {
    pub __comp_: __lazy_synth_three_way_comparator_less_string_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_eba7 {
    pub __comp_: __lazy_synth_three_way_comparator_less_string_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_5aa3 {
    pub __comp_: __lazy_synth_three_way_comparator_less_string_view_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_8279 {
    pub __comp_: __lazy_synth_three_way_comparator_less_string_string,
}

impl __lazy_synth_three_way_comparator_eba7 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_string_e632) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_string_string::__Cr_new_less_ref_a7066(
                *__map_value_compare_string_e632::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_5aa3 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_string_e632) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_string_view_string::new(
                *__map_value_compare_string_e632::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_eba7 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const string,
        __rhs: *const pair_const_string_4bbf,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_string_string::__Cr_call_string_ref_string_ref_ee82f(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_5aa3 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: string_view,
        __rhs: *const pair_const_string_4bbf,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_string_view_string::call(__lhs, &raw const (*__rhs).first)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_5ad6 {
    pub __i_: __tree_iterator_98de,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_df77 {
    pub __i_: __tree_iterator_f3e2,
}

impl __map_iterator_df77 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_f3e2) -> Self { Self { __i_: __i } }

    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_string_4bbf {
        pointer_traits_1d14::pointer_to(__tree_iterator_f3e2::op_deref(&raw const (*this).__i_))
    }
}

#[inline]
pub unsafe fn op_eq(__x: __map_iterator_df77, __y: __map_iterator_df77) -> bool {
    crate::lib::__tree::op_eq(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne(__x: __map_iterator_df77, __y: __map_iterator_df77) -> bool {
    crate::lib::__tree::op_ne(__x.__i_, __y.__i_)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_4d8f {
    pub __i_: __tree_const_iterator_4a92,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_string_string {
    pub __tree_: __tree_2d39,
}

impl rt::Destroy for map_string_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_string_string) { map_string_string::__Cr_dtor_b6faa(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_string_222b {
    pub __tree_: __tree_ae29,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_string_usize {
    pub __tree_: __tree_6eee,
}

impl rt::Destroy for map_string_usize {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_string_usize) { map_string_usize::__Cr_dtor_1cd52(this) }
}

impl map_string_222b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_ae29::ctor(&raw mut (*this).__tree_, __map_value_compare_string_e632::new(rt::zeroed!(less)));
    }
}

impl map_string_string {
    #[inline]
    pub unsafe fn __Cr_dtor_b6faa(this: *mut Self) { __tree_2d39::__Cr_dtor_569d5(&raw mut (*this).__tree_); }
}

impl map_string_usize {
    #[inline]
    pub unsafe fn __Cr_dtor_1cd52(this: *mut Self) { __tree_6eee::__Cr_dtor_a95f6(&raw mut (*this).__tree_); }
}

impl map_string_222b {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_df77 {
        __map_iterator_df77::new(__tree_ae29::end(&raw mut (*this).__tree_))
    }

    #[inline]
    pub unsafe fn find_string_view_less_0(this: *mut Self, __k: *const string_view) -> __map_iterator_df77 {
        __map_iterator_df77::new(__tree_ae29::find_string_view(&raw mut (*this).__tree_, __k))
    }

    pub unsafe fn op_index(this: *mut Self, __k: *mut string) -> *mut unique_ptr_SyncPointState {
        &raw mut (*__tree_iterator_f3e2::op_arrow(
            &__tree_ae29::__emplace_unique_c497(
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
