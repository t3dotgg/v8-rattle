// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/unordered_map

use crate::lib::__functional::operations::__Cr_equal_to_7c429;
use crate::lib::__hash_table::{
    __hash_const_iterator, __hash_const_iterator_5cea, __hash_iterator, __hash_node_30c1, __hash_node_9506,
    __hash_node_f7c6, __hash_table_251f, __hash_table_29a1, __hash_table_46de, __hash_table_4eec, __hash_table_5868,
    __hash_table_67aa, __hash_table_95e2, __hash_table_9907, __hash_table_9e14, __hash_table_adc8, __hash_table_c4d3,
};
use crate::lib::__utility::pair::{pair, pair_c7ea, pair_const_string_const_string, pair_e235};
use crate::lib::__utility::piecewise_construct::piecewise_construct_;
use crate::lib::__vector::vector::{vector_Declarable_ptr, vector_const_Type_ptr};
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::{basic_string, hash_string};
use crate::lib::tuple::{__Cr_forward_as_tuple_T_1154_3845f, __Cr_forward_as_tuple_T_1154_70407, forward_as_tuple};
use crate::lib::unordered_map::{
    __hash_map_const_iterator, __hash_map_iterator, __unordered_map_equal_string_e87e,
    __unordered_map_hasher_string_3c4e, unordered_map_1b46, unordered_map_2366, unordered_map_3528, unordered_map_9a6c,
    unordered_map_Callable_ptr_usize, unordered_map_const_Declarable_ptr_usize, unordered_map_const_Field_ptr_5242,
    unordered_map_const_Field_ptr_usize, unordered_map_const_Value_ptr_usize, unordered_map_string_06d4,
    unordered_map_string_bool, unordered_map_string_e2d2, unordered_map_string_string, unordered_map_string_usize,
    unordered_map_string_vector_Declarable_ptr, unordered_map_usize_usize,
};
use crate::src::torque::ast::{Expression, Identifier};
use crate::src::torque::declarable::Callable;
use crate::src::torque::instance_type_generator::InstanceTypeTree;
use crate::src::torque::types::{ClassType, Type};

impl rt::Destroy for unordered_map_1b46 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_1b46) { unordered_map_1b46::__Cr_dtor_a89c1(this) }
}

impl rt::Destroy for unordered_map_const_Declarable_ptr_usize {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_const_Declarable_ptr_usize) {
        unordered_map_const_Declarable_ptr_usize::__Cr_dtor_a89c1(this)
    }
}

impl rt::Destroy for unordered_map_9a6c {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_9a6c) { unordered_map_9a6c::__Cr_dtor_a89c1(this) }
}

impl rt::Destroy for unordered_map_const_Field_ptr_5242 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_const_Field_ptr_5242) {
        unordered_map_const_Field_ptr_5242::__Cr_dtor_d4ffb(this)
    }
}

impl rt::Destroy for unordered_map_const_Field_ptr_usize {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_const_Field_ptr_usize) {
        unordered_map_const_Field_ptr_usize::__Cr_dtor_a89c1(this)
    }
}

impl rt::Destroy for unordered_map_const_Value_ptr_usize {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_const_Value_ptr_usize) {
        unordered_map_const_Value_ptr_usize::__Cr_dtor_a89c1(this)
    }
}

impl rt::Destroy for unordered_map_string_bool {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_string_bool) { unordered_map_string_bool::__Cr_dtor_2e4bd(this) }
}

impl rt::Destroy for unordered_map_string_e2d2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_string_e2d2) { unordered_map_string_e2d2::__Cr_dtor_2e4bd(this) }
}

impl rt::Destroy for unordered_map_string_06d4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_string_06d4) { unordered_map_string_06d4::__Cr_dtor_2e4bd(this) }
}

impl rt::Destroy for unordered_map_string_vector_Declarable_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_string_vector_Declarable_ptr) {
        unordered_map_string_vector_Declarable_ptr::__Cr_dtor_c62d5(this)
    }
}

impl rt::Destroy for unordered_map_string_usize {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_string_usize) { unordered_map_string_usize::__Cr_dtor_2e4bd(this) }
}

impl rt::Destroy for unordered_map_3528 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_3528) { unordered_map_3528::__Cr_dtor_bf5d3(this) }
}

impl rt::Destroy for unordered_map_2366 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_2366) { unordered_map_2366::__Cr_dtor_bf5d3(this) }
}

impl rt::Destroy for unordered_map_Callable_ptr_usize {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_Callable_ptr_usize) {
        unordered_map_Callable_ptr_usize::__Cr_dtor_a89c1(this)
    }
}

impl unordered_map_const_Field_ptr_5242 {
    #[inline]
    pub unsafe fn __Cr_dtor_d4ffb(this: *mut Self) { __hash_table_95e2::__Cr_dtor_c9ee4(&raw mut (*this).__table_); }
}

impl unordered_map_string_vector_Declarable_ptr {
    #[inline]
    pub unsafe fn __Cr_dtor_c62d5(this: *mut Self) { __hash_table_46de::__Cr_dtor_dd2dd(&raw mut (*this).__table_); }

    pub unsafe fn __Cr_op_index_string_ref_d7148(
        this: *mut Self,
        __k: *const basic_string<i8>,
    ) -> *mut vector_Declarable_ptr {
        &raw mut (*__hash_table_46de::__emplace_unique_39e7(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const basic_string<i8>>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_usize_usize {
    #[inline]
    pub unsafe fn insert_pair_usize_usize_0(this: *mut Self, __x: *mut pair<usize, usize>) -> pair_c7ea {
        pair_c7ea::__Cr_new_T_185_9f4a5(__hash_table_c4d3::__emplace_unique_pair_usize_usize(
            &raw mut (*this).__table_,
            __x,
        ))
    }

    #[inline]
    pub unsafe fn insert_pair_usize_usize_0___hash_map_const_iterator_1177(
        this: *mut Self,
        p1: __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node_9506>>,
        __x: *mut pair<usize, usize>,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node_9506>> {
        Self::insert_pair_usize_usize_0(this, __x).first
    }

    #[inline]
    pub unsafe fn __Cr_find_usize_ref_7f858(
        this: *mut Self,
        __k: *const usize,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node_9506>> {
        __hash_map_iterator::<__hash_iterator<*mut __hash_node_9506>>::new_T(
            __hash_table_c4d3::__Cr_find_usize_usize_ref_1792_e3552(&raw mut (*this).__table_, __k),
        )
    }
}

impl unordered_map_Callable_ptr_usize {
    #[inline]
    pub unsafe fn insert_pair_Callable_ptr_usize_0(this: *mut Self, __x: *mut pair<*mut Callable, usize>) -> pair_e235 {
        pair_e235::__Cr_new_T_185_9f4a5(__hash_table_4eec::__emplace_unique_pair_Callable_ptr_usize(
            &raw mut (*this).__table_,
            __x,
        ))
    }

    #[inline]
    pub unsafe fn insert_pair_Callable_ptr_usize_0___hash_map_const_iterator_5b8c(
        this: *mut Self,
        p1: __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node_30c1>>,
        __x: *mut pair<*mut Callable, usize>,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node_30c1>> {
        Self::insert_pair_Callable_ptr_usize_0(this, __x).first
    }

    #[inline]
    pub unsafe fn find_Callable_ptr_ref(
        this: *mut Self,
        __k: *const *mut Callable,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node_30c1>> {
        __hash_map_iterator::<__hash_iterator<*mut __hash_node_30c1>>::new_T(__hash_table_4eec::find_Callable_ptr(
            &raw mut (*this).__table_,
            __k,
        ))
    }
}

impl unordered_map_9a6c {
    #[inline]
    pub unsafe fn find_Expression_ptr_ref(
        this: *const Self,
        __k: *const *const Expression,
    ) -> __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node_f7c6>> {
        __hash_map_const_iterator::<__hash_const_iterator<*mut __hash_node_f7c6>>::__Cr_new_T_92fa9(
            __hash_table_9e14::find_const_Expression_ptr(&raw const (*this).__table_, __k),
        )
    }

    pub unsafe fn __Cr_op_index_Expression_ptr_ref_02e07(
        this: *mut Self,
        __k: *const *const Expression,
    ) -> *mut *const Identifier {
        &raw mut (*__hash_table_9e14::__emplace_unique_038b(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const *const Expression>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }

    pub unsafe fn __Cr_op_index_Expression_ptr_ref_e19a7(
        this: *mut Self,
        __k: *mut *const Expression,
    ) -> *mut *const Identifier {
        &raw mut (*__hash_table_9e14::__emplace_unique_1449(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_70407::<*mut *const Expression>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_string_string {
    #[inline]
    pub unsafe fn __Cr_find_string_ref_const_7751f(
        this: *const Self,
        __k: *const basic_string<i8>,
    ) -> __hash_map_const_iterator<__hash_const_iterator_5cea> {
        __hash_map_const_iterator::<__hash_const_iterator_5cea>::__Cr_new_T_92fa9(
            __hash_table_67aa::__Cr_find_string_string_ref_const_1813_212bf(&raw const (*this).__table_, __k),
        )
    }

    pub unsafe fn ctor_initializer_list_pair_const_string_string(
        this: *mut Self,
        __il: initializer_list<pair_const_string_const_string>,
    ) {
        (*this).__table_ = __hash_table_67aa::__Cr_new_a63f9();

        Self::insert_ea69(this, __il.begin(), __il.end());
    }

    #[inline]
    pub unsafe fn insert_ea69(
        this: *mut Self,
        mut __first: *const pair_const_string_const_string,
        __last: *const pair_const_string_const_string,
    ) {
        while __first != __last {
            __hash_table_67aa::__emplace_unique_pair_const_string_string_ref(&raw mut (*this).__table_, __first);
            __first = __first.add(1);
        }
    }
}

impl unordered_map_string_usize {
    pub unsafe fn ctor_usize(
        this: *mut Self,
        __n: usize,
        __hf: hash_string,
        __eql: __Cr_equal_to_7c429<basic_string<i8>>,
    ) {
        (*this).__table_ = __hash_table_9907::new___unordered_map_hasher_string_3c4e_ref(
            &__unordered_map_hasher_string_3c4e::new_T(__hf),
            &__unordered_map_equal_string_e87e::new_T(__eql),
        );

        __hash_table_9907::__Cr___rehash_unique_usize_df375(&raw mut (*this).__table_, __n);
    }

    pub unsafe fn __Cr_op_index_string_ref_53bd6(this: *mut Self, __k: *const basic_string<i8>) -> *mut usize {
        &raw mut (*__hash_table_9907::__emplace_unique_43a4(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const basic_string<i8>>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_1b46 {
    pub unsafe fn op_index_ClassType_ptr_ref(
        this: *mut Self,
        __k: *const *const ClassType,
    ) -> *mut *mut InstanceTypeTree {
        &raw mut (*__hash_table_adc8::__emplace_unique_4f94(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const *const ClassType>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_3528 {
    pub unsafe fn __Cr_op_index_vector_const_Type_ptr_ref_4c3c0(
        this: *mut Self,
        __k: *const vector_const_Type_ptr,
    ) -> *mut *const Type {
        &raw mut (*__hash_table_5868::__emplace_unique_c034(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const vector_const_Type_ptr>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_2366 {
    pub unsafe fn __Cr_op_index_vector_const_Type_ptr_ref_59f26(
        this: *mut Self,
        __k: *const vector_const_Type_ptr,
    ) -> *mut *mut Callable {
        &raw mut (*__hash_table_251f::__emplace_unique_b820(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const vector_const_Type_ptr>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_string_bool {
    pub unsafe fn __Cr_op_index_string_ref_4ff6e(this: *mut Self, __k: *mut basic_string<i8>) -> *mut bool {
        &raw mut (*__hash_table_29a1::__emplace_unique_e4f5(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_70407::<*mut basic_string<i8>>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}
