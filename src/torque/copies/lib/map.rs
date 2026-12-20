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

use crate::lib::__functional::operations::__Cr_less_755af;
use crate::lib::__iterator::reverse_iterator::reverse_iterator;
use crate::lib::__memory::pointer_traits::__Cr___static_fancy_pointer_cast_T_245_164bf;
use crate::lib::__memory::unique_ptr::unique_ptr_InstanceTypeTree;
use crate::lib::__tree::{
    __Cr___tree_iterator_0cf1_a0cf1, __Cr___tree_iterator_0cf1_e0cf1, __Cr___tree_node_c55ed, __tree_07ad, __tree_0a60,
    __tree_1524, __tree_1b91, __tree_1cc0, __tree_2d39, __tree_31fe, __tree_336d, __tree_34ed, __tree_4121,
    __tree_4ebd, __tree_5310, __tree_6eee, __tree_77e3, __tree_b174, __tree_const_iterator_22d6,
    __tree_const_iterator_2344, __tree_d4a6, __tree_d7a3, __tree_e16a, __tree_ef20,
    __tree_end_node___tree_node_base_void_ptr_ptr, __tree_iterator_00c8, __tree_iterator_1821, __tree_iterator_2608,
    __tree_iterator_3432, __tree_iterator_34c1, __tree_iterator_3813, __tree_iterator_846b, __tree_iterator_a6cf,
    __tree_iterator_af2b, __tree_iterator_b06b, __tree_iterator_b180, __tree_iterator_da91, __tree_iterator_ec79,
    __tree_node_base_void_ptr,
};
use crate::lib::__utility::pair::{
    __Cr_get_T_610_df36d, pair, pair_13c7, pair_b505, pair_const_DefinitionLocation_string,
    pair_const_ExternMacro_ptr_string, pair_const_string_JsonValue, pair_const_string_LocalValue,
    pair_const_string_Symbol, pair_const_string_VisitResult, pair_const_string_ab2a, pair_const_string_const_string,
    pair_d6d5, pair_ddf2, pair_fcb5, pair_fe2e,
};
use crate::lib::__utility::piecewise_construct::piecewise_construct_;
use crate::lib::__vector::vector::vector_const_ExternMacro_ptr;
use crate::lib::map::{
    JsonObject, __Cr_op_ne_T_T_02a41, __map_const_iterator, __map_iterator, __map_value_compare_i32_a760, map_3afa,
    map_DefinitionLocation_string, map_SourceId_5811, map_SourceId_918b, map_SourceId_PerFileStreams,
    map_SourceId_set_SourceId, map_SourceId_vector_Declarable_ptr, map_const_ExternMacro_ptr_string, map_fn_Symbol,
    map_string_4467, map_string_LocalValue, map_string_SourceId, map_string_SourcePosition, map_string_Symbol,
    map_string_VisitResult, map_string_a747, map_string_adf1, map_string_const_AggregateType_ptr,
    map_string_const_ClassType_ptr, map_string_const_JsonObject_ptr, map_string_map_string_SourcePosition,
    map_string_string, map_string_usize, multimap_i32_unique_ptr_InstanceTypeTree,
};
use crate::lib::set::set_SourceId;
use crate::lib::stdexcept::__Cr___throw_out_of_range_i8_ptr_10fbe;
use crate::lib::string::basic_string;
use crate::lib::tuple::{__Cr_forward_as_tuple_T_1154_3845f, __Cr_forward_as_tuple_T_1154_70407, forward_as_tuple};
use crate::opaque::{
    __value_type_const_ExternMacro_ptr_string, __value_type_const_string_const_string, __value_type_string_Symbol,
    __value_type_string_VisitResult,
};
use crate::src::torque::declarable::ExternMacro;
use crate::src::torque::earley_parser::Symbol;
use crate::src::torque::global_context::GlobalContext_PerFileStreams;
use crate::src::torque::instance_type_generator::InstanceTypeTree;
use crate::src::torque::instructions::DefinitionLocation;
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::ls::message::{PublishDiagnosticsParams, Request};
use crate::src::torque::source_positions::SourceId;
use crate::src::torque::types::VisitResult;

impl __map_value_compare_i32_a760 {
    #[inline]
    pub unsafe fn call_pair_const_i32_0c2c_ref(
        self,
        __x: pair<i32, unique_ptr_InstanceTypeTree>,
        __y: pair<i32, unique_ptr_InstanceTypeTree>,
    ) -> bool {
        __Cr_less_755af::<i32> { _empty: 0, _of: std::marker::PhantomData }
            .__Cr_call_T_T_const_07e87(__x.first, __y.first)
    }
}

impl __map_iterator<__tree_iterator_a6cf> {
    #[inline]
    pub unsafe fn __Cr_op_dec_35e5d(this: *mut Self) -> *mut Self {
        __tree_iterator_a6cf::__Cr_op_dec_d09d4(&raw mut (*this).__i_);
        this
    }
}

impl rt::Destroy for map_fn_Symbol {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_fn_Symbol) { map_fn_Symbol::__Cr_dtor_4d13f(this) }
}

impl rt::Destroy for map_const_ExternMacro_ptr_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_const_ExternMacro_ptr_string) {
        map_const_ExternMacro_ptr_string::__Cr_dtor_069d7(this)
    }
}

impl rt::Destroy for map_string_const_JsonObject_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_string_const_JsonObject_ptr) {
        map_string_const_JsonObject_ptr::__Cr_dtor_80209(this)
    }
}

impl rt::Destroy for map_string_const_AggregateType_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_string_const_AggregateType_ptr) {
        map_string_const_AggregateType_ptr::__Cr_dtor_80209(this)
    }
}

impl rt::Destroy for map_string_const_ClassType_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_string_const_ClassType_ptr) {
        map_string_const_ClassType_ptr::__Cr_dtor_80209(this)
    }
}

impl rt::Destroy for map_string_map_string_SourcePosition {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_string_map_string_SourcePosition) {
        map_string_map_string_SourcePosition::__Cr_dtor_dc86e(this)
    }
}

impl rt::Destroy for map_string_adf1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_string_adf1) { map_string_adf1::__Cr_dtor_9a0f6(this) }
}

impl rt::Destroy for map_string_a747 {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_string_a747) { map_string_a747::__Cr_dtor_2e7cf(this) }
}

impl rt::Destroy for map_string_4467 {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_string_4467) { map_string_4467::__Cr_dtor_80209(this) }
}

impl rt::Destroy for map_string_LocalValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_string_LocalValue) { map_string_LocalValue::__Cr_dtor_051cb(this) }
}

impl rt::Destroy for map_string_SourceId {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_string_SourceId) { map_string_SourceId::__Cr_dtor_80209(this) }
}

impl rt::Destroy for map_string_SourcePosition {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_string_SourcePosition) { map_string_SourcePosition::__Cr_dtor_80209(this) }
}

impl rt::Destroy for map_string_Symbol {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_string_Symbol) { map_string_Symbol::__Cr_dtor_6be80(this) }
}

impl rt::Destroy for map_string_VisitResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_string_VisitResult) { map_string_VisitResult::__Cr_dtor_0c284(this) }
}

impl rt::Destroy for JsonObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsonObject) { JsonObject::__Cr_dtor_86b70(this) }
}

impl rt::Destroy for map_3afa {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_3afa) { map_3afa::__Cr_dtor_25ec1(this) }
}

impl rt::Destroy for map_DefinitionLocation_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_DefinitionLocation_string) { map_DefinitionLocation_string::__Cr_dtor_069d7(this) }
}

impl rt::Destroy for map_SourceId_set_SourceId {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_SourceId_set_SourceId) { map_SourceId_set_SourceId::__Cr_dtor_2cde9(this) }
}

impl rt::Destroy for map_SourceId_918b {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_SourceId_918b) { map_SourceId_918b::__Cr_dtor_577a1(this) }
}

impl rt::Destroy for map_SourceId_vector_Declarable_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_SourceId_vector_Declarable_ptr) {
        map_SourceId_vector_Declarable_ptr::__Cr_dtor_577a1(this)
    }
}

impl rt::Destroy for map_SourceId_PerFileStreams {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_SourceId_PerFileStreams) { map_SourceId_PerFileStreams::__Cr_dtor_cb96c(this) }
}

impl rt::Destroy for map_SourceId_5811 {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_SourceId_5811) { map_SourceId_5811::__Cr_dtor_ec711(this) }
}

impl map_string_string {
    #[inline]
    pub unsafe fn __Cr_ctor_map_string_string_ref_9729a(this: *mut Self, __m: *const Self) {
        __tree_2d39::__Cr_ctor___tree_2d39_ref_156f5(&raw mut (*this).__tree_, &raw const (*__m).__tree_);
    }

    #[inline]
    pub unsafe fn __Cr_emplace_string_ref_string_ref_string_ref_string_ref_1185_31b63(
        this: *mut Self,
        __args: *mut basic_string<i8>,
        __args_2: *const basic_string<i8>,
    ) -> pair_b505 {
        pair_b505::__Cr_new_T_185_7f1c3(
            __tree_2d39::__Cr___emplace_unique_string_ref_string_ref_string_ref_string_ref_1076_aff0e(
                &raw mut (*this).__tree_,
                __args,
                __args_2,
            ),
        )
    }

    #[inline]
    pub unsafe fn __Cr_insert_pair_const_string_string_ref_54ac8(
        this: *mut Self,
        __v: *mut pair_const_string_const_string,
    ) -> pair_b505 {
        pair_b505::__Cr_new_T_185_7f1c3(
            __tree_2d39::__Cr___emplace_unique_pair_const_string_string_pair_const_string_string_ref_1076_50d0c(
                &raw mut (*this).__tree_,
                __v,
            ),
        )
    }

    #[inline]
    pub unsafe fn contains_string_ref(this: *const Self, __k: *const basic_string<i8>) -> bool {
        __Cr_op_ne_T_T_02a41::<
            basic_string<i8>,
            basic_string<i8>,
            __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
        >(
            Self::__Cr_find_string_ref_const_e7039(this, __k),
            Self::end_const::<
                __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
            >(this),
        )
    }

    pub unsafe fn __Cr_op_index_string_ref_a1574(
        this: *mut Self,
        __k: *const basic_string<i8>,
    ) -> *mut basic_string<i8> {
        &raw mut (*__tree_iterator_af2b::__Cr_op_arrow_const_e5f95(
            &__tree_2d39::__emplace_unique_6010(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const basic_string<i8>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }

    pub unsafe fn __Cr_op_index_string_ref_5a9b9(this: *mut Self, __k: *mut basic_string<i8>) -> *mut basic_string<i8> {
        &raw mut (*__tree_iterator_af2b::__Cr_op_arrow_const_e5f95(
            &__tree_2d39::__emplace_unique_10a2(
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

impl map_string_const_JsonObject_ptr {
    #[inline]
    pub unsafe fn op_assign_map_string_const_JsonObject_ptr_ref(this: *mut Self, __m: *mut Self) -> *mut Self {
        __tree_d4a6::op_assign___tree_d4a6_ref(&raw mut (*this).__tree_, &raw mut (*__m).__tree_);
        this
    }
}

impl map_fn_Symbol {
    #[inline]
    pub unsafe fn __Cr_dtor_4d13f(this: *mut Self) { __tree_e16a::__Cr_dtor_0abd5(&raw mut (*this).__tree_); }

    pub unsafe fn op_index(this: *mut Self, __k: *const Option<unsafe fn(*mut *const i8) -> bool>) -> *mut Symbol {
        &raw mut (*__tree_iterator_b180::__Cr_op_arrow_const_e5f95(
            &__tree_e16a::__emplace_unique_65a4(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const Option<unsafe fn(*mut *const i8) -> bool>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_string_map_string_SourcePosition {
    #[inline]
    pub unsafe fn __Cr_dtor_dc86e(this: *mut Self) { __tree_0a60::__Cr_dtor_0c312(&raw mut (*this).__tree_); }

    pub unsafe fn __Cr_op_index_string_ref_a90c4(
        this: *mut Self,
        __k: *const basic_string<i8>,
    ) -> *mut map_string_SourcePosition {
        &raw mut (*__tree_iterator_ec79::__Cr_op_arrow_const_e5f95(
            &__tree_0a60::__emplace_unique_0d4b(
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

impl map_string_adf1 {
    #[inline]
    pub unsafe fn __Cr_dtor_9a0f6(this: *mut Self) { __tree_77e3::__Cr_dtor_15740(&raw mut (*this).__tree_); }

    #[inline]
    pub unsafe fn insert_pair_const_string_ab2a_ref(this: *mut Self, __v: *mut pair_const_string_ab2a) -> pair_ddf2 {
        pair_ddf2::__Cr_new_T_185_7f1c3(__tree_77e3::__emplace_unique_32b5(&raw mut (*this).__tree_, __v))
    }
}

impl map_string_a747 {
    #[inline]
    pub unsafe fn __Cr_dtor_2e7cf(this: *mut Self) { __tree_336d::__Cr_dtor_f918b(&raw mut (*this).__tree_); }

    pub unsafe fn __Cr_op_index_string_ref_f68ac(
        this: *mut Self,
        __k: *const basic_string<i8>,
    ) -> *mut vector_const_ExternMacro_ptr {
        &raw mut (*__tree_iterator_34c1::__Cr_op_arrow_const_e5f95(
            &__tree_336d::__emplace_unique_9ad6(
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

impl map_string_LocalValue {
    #[inline]
    pub unsafe fn __Cr_dtor_051cb(this: *mut Self) { __tree_4121::__Cr_dtor_162d9(&raw mut (*this).__tree_); }

    #[inline]
    pub unsafe fn insert_pair_const_string_LocalValue_ref(
        this: *mut Self,
        __v: *mut pair_const_string_LocalValue,
    ) -> pair_fcb5 {
        pair_fcb5::__Cr_new_T_185_7f1c3(__tree_4121::__emplace_unique_pair_const_string_LocalValue(
            &raw mut (*this).__tree_,
            __v,
        ))
    }
}

impl map_string_Symbol {
    #[inline]
    pub unsafe fn __Cr_dtor_6be80(this: *mut Self) { __tree_1524::__Cr_dtor_cbc3a(&raw mut (*this).__tree_); }

    #[inline]
    pub unsafe fn rend(this: *mut Self) -> reverse_iterator<__map_iterator<__tree_iterator_a6cf>> {
        reverse_iterator::<__map_iterator<__tree_iterator_a6cf>>::new(Self::begin::<
            __Cr___tree_node_c55ed<__value_type_string_Symbol, pair_const_string_Symbol>,
        >(this))
    }

    pub unsafe fn __Cr_op_index_string_ref_0a4ad(this: *mut Self, __k: *const basic_string<i8>) -> *mut Symbol {
        &raw mut (*__tree_iterator_a6cf::__Cr_op_arrow_const_e5f95(
            &__tree_1524::__emplace_unique_859f_piecewise_construct_t_ref(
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

impl map_string_VisitResult {
    #[inline]
    pub unsafe fn __Cr_dtor_0c284(this: *mut Self) { __tree_1b91::__Cr_dtor_12fdf(&raw mut (*this).__tree_); }

    pub unsafe fn __Cr_op_index_string_ref_7d670(this: *mut Self, __k: *const basic_string<i8>) -> *mut VisitResult {
        &raw mut (*__tree_iterator_b06b::__Cr_op_arrow_const_e5f95(
            &__tree_1b91::__emplace_unique_89c7(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const basic_string<i8>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }

    pub unsafe fn __Cr_at_string_ref_const_52c90(
        this: *const Self,
        __k: *const basic_string<i8>,
    ) -> *const VisitResult {
        let mut parts: pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> =
            __tree_1b91::__Cr___find_equal_string_ref_const_1437_9d9e9(&raw const (*this).__tree_, __k);
        let child: *mut *mut __tree_node_base_void_ptr = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*child).is_null() {
            {
                __Cr___throw_out_of_range_i8_ptr_10fbe(c"map::at:  key not found".as_ptr());
                return rt::nothing();
            };
        }
        &raw const (*__Cr___tree_node_c55ed::<__value_type_string_VisitResult, pair_const_string_VisitResult>::__get_value(__Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __Cr___tree_node_c55ed<__value_type_string_VisitResult, pair_const_string_VisitResult>>(*child))).second
    }
}

impl JsonObject {
    #[inline]
    pub unsafe fn __Cr_dtor_86b70(this: *mut Self) { __tree_5310::__Cr_dtor_21b4a(&raw mut (*this).__tree_); }

    #[inline]
    pub unsafe fn insert_pair_string_JsonValue_0(this: *mut Self, __p: *mut pair_const_string_JsonValue) -> pair_d6d5 {
        pair_d6d5::__Cr_new_T_185_7f1c3(__tree_5310::__emplace_unique_pair_string_JsonValue(
            &raw mut (*this).__tree_,
            __p,
        ))
    }

    #[inline]
    pub unsafe fn __Cr_find_i8_array_less_string_0_i8_array_ref_const_1404_3bfb3(
        this: *const Self,
        __k: *const [i8; 7],
    ) -> __map_const_iterator<__tree_const_iterator_22d6> {
        __map_const_iterator::<__tree_const_iterator_22d6>::__Cr_new_T_dfe2f(
            __tree_5310::__Cr_find_i8_array_i8_array_ref_const_1267_787ee(&raw const (*this).__tree_, __k),
        )
    }

    pub unsafe fn __Cr_op_index_string_ref_4071e(this: *mut Self, __k: *const basic_string<i8>) -> *mut JsonValue {
        &raw mut (*__tree_iterator_1821::__Cr_op_arrow_const_e5f95(
            &__tree_5310::__emplace_unique_1ba2(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const basic_string<i8>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }

    pub unsafe fn __Cr_op_index_string_ref_b3dc1(this: *mut Self, __k: *mut basic_string<i8>) -> *mut JsonValue {
        &raw mut (*__tree_iterator_1821::__Cr_op_arrow_const_e5f95(
            &__tree_5310::__emplace_unique_7c25(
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

impl map_3afa {
    #[inline]
    pub unsafe fn __Cr_dtor_25ec1(this: *mut Self) { __tree_4ebd::__Cr_dtor_5f3ff(&raw mut (*this).__tree_); }

    #[inline]
    pub unsafe fn insert_9d6e(
        this: *mut Self,
        __p: *mut pair<*mut InstanceTypeTree, unique_ptr_InstanceTypeTree>,
    ) -> pair_13c7 {
        pair_13c7::__Cr_new_T_185_7f1c3(__tree_4ebd::__emplace_unique_4883(&raw mut (*this).__tree_, __p))
    }

    #[inline]
    pub unsafe fn erase___map_iterator_2a5f(
        this: *mut Self,
        __p: __map_iterator<__tree_iterator_3813>,
    ) -> __map_iterator<__tree_iterator_3813> {
        __map_iterator::<__tree_iterator_3813>::new_T(__tree_4ebd::erase___tree_const_iterator_2344(
            &raw mut (*this).__tree_,
            __tree_const_iterator_2344::__Cr_new_T_f762f(__p.__i_),
        ))
    }
}

impl map_SourceId_set_SourceId {
    #[inline]
    pub unsafe fn __Cr_dtor_2cde9(this: *mut Self) { __tree_d7a3::__Cr_dtor_af361(&raw mut (*this).__tree_); }

    pub unsafe fn __Cr_op_index_SourceId_ref_290bb(this: *mut Self, __k: *const SourceId) -> *mut set_SourceId {
        &raw mut (*__tree_iterator_2608::__Cr_op_arrow_const_e5f95(
            &__tree_d7a3::__emplace_unique_d99a(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const SourceId>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_SourceId_PerFileStreams {
    #[inline]
    pub unsafe fn __Cr_dtor_cb96c(this: *mut Self) { __tree_31fe::__Cr_dtor_c11c0(&raw mut (*this).__tree_); }

    pub unsafe fn __Cr_op_index_SourceId_ref_39cc7(
        this: *mut Self,
        __k: *const SourceId,
    ) -> *mut GlobalContext_PerFileStreams {
        &raw mut (*__tree_iterator_00c8::__Cr_op_arrow_const_e5f95(
            &__tree_31fe::__emplace_unique_38a9(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const SourceId>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_SourceId_5811 {
    #[inline]
    pub unsafe fn __Cr_dtor_ec711(this: *mut Self) { __tree_1cc0::__Cr_dtor_80b68(&raw mut (*this).__tree_); }

    pub unsafe fn __Cr_op_index_SourceId_ref_beffe(
        this: *mut Self,
        __k: *const SourceId,
    ) -> *mut Request<PublishDiagnosticsParams> {
        &raw mut (*__tree_iterator_da91::__Cr_op_arrow_const_e5f95(
            &__tree_1cc0::__emplace_unique_dc4f(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const SourceId>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_DefinitionLocation_string {
    #[inline]
    pub unsafe fn insert_pair_DefinitionLocation_string_0(
        this: *mut Self,
        __p: *mut pair_const_DefinitionLocation_string,
    ) -> pair_fe2e {
        pair_fe2e::__Cr_new_T_185_7f1c3(__tree_07ad::__emplace_unique_pair_DefinitionLocation_string(
            &raw mut (*this).__tree_,
            __p,
        ))
    }

    #[inline]
    pub unsafe fn find_DefinitionLocation_ref(
        this: *mut Self,
        __k: *const DefinitionLocation,
    ) -> __map_iterator<__Cr___tree_iterator_0cf1_e0cf1> {
        __map_iterator::<__Cr___tree_iterator_0cf1_e0cf1>::new_T(__tree_07ad::find_DefinitionLocation(
            &raw mut (*this).__tree_,
            __k,
        ))
    }
}

impl map_string_const_ClassType_ptr {
    #[inline]
    pub unsafe fn __Cr_count_string_ref_const_4177f(this: *const Self, __k: *const basic_string<i8>) -> usize {
        __tree_b174::__Cr___count_unique_string_string_ref_const_2244_a6a47(&raw const (*this).__tree_, __k)
    }
}

impl map_const_ExternMacro_ptr_string {
    pub unsafe fn op_index_ExternMacro_ptr_ref(
        this: *mut Self,
        __k: *const *const ExternMacro,
    ) -> *mut basic_string<i8> {
        &raw mut (*__Cr___tree_iterator_0cf1_a0cf1::__Cr_op_arrow_const_e5f95(
            &__tree_34ed::__emplace_unique_30a0(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const *const ExternMacro>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }

    pub unsafe fn at_ExternMacro_ptr_ref(this: *mut Self, __k: *const *const ExternMacro) -> *mut basic_string<i8> {
        let mut parts: pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> =
            __tree_34ed::__find_equal_const_ExternMacro_ptr(&raw mut (*this).__tree_, __k);
        let child: *mut *mut __tree_node_base_void_ptr = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*child).is_null() {
            {
                __Cr___throw_out_of_range_i8_ptr_10fbe(c"map::at:  key not found".as_ptr());
                return rt::nothing();
            };
        }
        &raw mut (*__Cr___tree_node_c55ed::<__value_type_const_ExternMacro_ptr_string, pair_const_ExternMacro_ptr_string>::__get_value(__Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __Cr___tree_node_c55ed<__value_type_const_ExternMacro_ptr_string, pair_const_ExternMacro_ptr_string>>(*child))).second
    }
}

impl map_string_usize {
    pub unsafe fn __Cr_op_index_string_ref_96505(this: *mut Self, __k: *const basic_string<i8>) -> *mut usize {
        &raw mut (*__tree_iterator_846b::__Cr_op_arrow_const_e5f95(
            &__tree_6eee::__emplace_unique_332f(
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

impl rt::Destroy for multimap_i32_unique_ptr_InstanceTypeTree {
    #[inline(always)]
    unsafe fn destroy(this: *mut multimap_i32_unique_ptr_InstanceTypeTree) {
        multimap_i32_unique_ptr_InstanceTypeTree::__Cr_dtor_acfc7(this)
    }
}

impl multimap_i32_unique_ptr_InstanceTypeTree {
    #[inline]
    pub unsafe fn __Cr_dtor_acfc7(this: *mut Self) { __tree_ef20::__Cr_dtor_5f3ff(&raw mut (*this).__tree_); }

    #[inline]
    pub unsafe fn insert_b50b(
        this: *mut Self,
        __p: *mut pair<i32, unique_ptr_InstanceTypeTree>,
    ) -> __map_iterator<__tree_iterator_3432> {
        __map_iterator::<__tree_iterator_3432>::new_T(__tree_ef20::__emplace_multi_6fe4(&raw mut (*this).__tree_, __p))
    }
}
