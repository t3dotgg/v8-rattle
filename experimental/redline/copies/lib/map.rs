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

use crate::experimental::redline::engine::fuzzer::Fuzzer_SignatureInfo;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::{
    __tree_6f32, __tree_8156, __tree_9077, __tree_b6eb, __tree_bf3c, __tree_c2e5, __tree_iterator_380e,
    __tree_iterator_60b0, __tree_iterator_7a8e, __tree_iterator_a2c5, __tree_iterator_a6a2, __tree_iterator_af2b,
};
use crate::lib::__utility::lazy_synth_three_way_comparator::{
    __eager_compare_result, __lazy_synth_three_way_comparator_less_string_view_string_view,
};
use crate::lib::__utility::pair::pair_const_string_view_i32;
use crate::lib::__utility::piecewise_construct::{piecewise_construct, piecewise_construct_};
use crate::lib::__vector::vector::{vector_ElementOfImplCorpusType, vector_Hit};
use crate::lib::map::{
    __lazy_synth_three_way_comparator_3d94, __map_iterator, __map_value_compare_const_string_3438,
    map_const_string_const_string_less, map_string_map_string_usize, map_string_usize, map_string_vector_Hit,
    map_string_view_i32, map_usize_SignatureInfo, map_usize_vector_usize,
};
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{__Cr_forward_as_tuple_T_1154_3845f, __Cr_forward_as_tuple_T_1154_70407, forward_as_tuple};

impl __map_value_compare_const_string_3438 {
    #[inline]
    pub unsafe fn op_assign___map_value_compare_string_d2b3_ref(this: *mut Self, p1: *mut Self) -> *mut Self { this }
}

impl __lazy_synth_three_way_comparator_3d94 {
    #[inline]
    pub unsafe fn call_string_view_ref_pair_const_string_view_i32_ref_(
        this: *const Self,
        __lhs: basic_string_view<i8, char_traits_i8>,
        __rhs: *const pair_const_string_view_i32,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_string_view_string_view::call_string_view_ref_string_view_ref(
            __lhs,
            (*__rhs).first,
        )
    }
}

impl rt::Destroy for map_string_vector_Hit {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_string_vector_Hit) { map_string_vector_Hit::__Cr_dtor_b8220(this) }
}

impl rt::Destroy for map_string_view_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_string_view_i32) { map_string_view_i32::__Cr_dtor_d75ed(this) }
}

impl rt::Destroy for map_usize_vector_usize {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_usize_vector_usize) { map_usize_vector_usize::__Cr_dtor_9490b(this) }
}

impl map_const_string_const_string_less {
    #[inline]
    pub unsafe fn op_assign_map_string_string_less_ref(this: *mut Self, __m: *mut Self) -> *mut Self {
        __tree_9077::op_assign___tree_3152_ref(&raw mut (*this).__tree_, &raw mut (*__m).__tree_);
        this
    }

    pub unsafe fn __Cr_op_index_string_ref_be01f(this: *mut Self, __k: *mut basic_string<i8>) -> *mut basic_string<i8> {
        &raw mut (*__tree_iterator_af2b::__Cr_op_arrow_const_e5f95(
            &__tree_9077::__emplace_unique_e49c(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_70407::<*mut basic_string<i8>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_string_map_string_usize {
    #[inline]
    pub unsafe fn __Cr_dtor_108ff(this: *mut Self) { __tree_8156::__Cr_dtor_02a4f(&raw mut (*this).__tree_); }

    pub unsafe fn __Cr_op_index_string_ref_7b9c0(
        this: *mut Self,
        __k: *const basic_string<i8>,
    ) -> *mut map_string_usize {
        &raw mut (*__tree_iterator_380e::__Cr_op_arrow_const_e5f95(
            &__tree_8156::__emplace_unique_6ea8(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const basic_string<i8>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_string_vector_Hit {
    #[inline]
    pub unsafe fn __Cr_dtor_b8220(this: *mut Self) { __tree_6f32::__Cr_dtor_556cb(&raw mut (*this).__tree_); }

    pub unsafe fn __Cr_op_index_string_ref_9e5be(this: *mut Self, __k: *const basic_string<i8>) -> *mut vector_Hit {
        &raw mut (*__tree_iterator_60b0::__Cr_op_arrow_const_e5f95(
            &__tree_6f32::__emplace_unique_900a(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const basic_string<i8>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_usize_SignatureInfo {
    #[inline]
    pub unsafe fn __Cr_dtor_47d7c(this: *mut Self) { __tree_c2e5::__Cr_dtor_46204(&raw mut (*this).__tree_); }

    pub unsafe fn __Cr_op_index_usize_ref_abd97(this: *mut Self, __k: *const usize) -> *mut Fuzzer_SignatureInfo {
        &raw mut (*__tree_iterator_7a8e::__Cr_op_arrow_const_e5f95(
            &__tree_c2e5::__emplace_unique_64b3(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const usize>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_string_view_i32 {
    #[inline]
    pub unsafe fn find_string_view_ref(
        this: *mut Self,
        __k: *const basic_string_view<i8, char_traits_i8>,
    ) -> __map_iterator<__tree_iterator_a6a2> {
        __map_iterator::<__tree_iterator_a6a2>::new_T(__tree_b6eb::find_string_view(&raw mut (*this).__tree_, __k))
    }

    pub unsafe fn op_index_string_view_ref(
        this: *mut Self,
        __k: *const basic_string_view<i8, char_traits_i8>,
    ) -> *mut i32 {
        &raw mut (*__tree_iterator_a6a2::__Cr_op_arrow_const_e5f95(
            &__tree_b6eb::__emplace_unique_21c2(
                &raw mut (*this).__tree_,
                piecewise_construct,
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const basic_string_view<i8, char_traits_i8>>(__k),
                forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_usize_vector_usize {
    pub unsafe fn __Cr_op_index_usize_ref_faf33(
        this: *mut Self,
        __k: *mut usize,
    ) -> *mut vector_ElementOfImplCorpusType {
        &raw mut (*__tree_iterator_a2c5::__Cr_op_arrow_const_e5f95(
            &__tree_bf3c::__emplace_unique_1627(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_70407::<*mut usize>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}
