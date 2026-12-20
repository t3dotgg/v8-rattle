// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__hash_table

use crate::lib::__hash_table::{
    __Cr___constrain_hash_usize_usize_50bfb, __Cr___is_hash_power2_usize_9e0d9, __Cr_op_eq_T_T_1717d,
    __bucket_list_deallocator_b6cf, __hash_const_iterator, __hash_const_iterator___hash_node_string_void_ptr_ptr,
    __hash_const_iterator_b533, __hash_const_iterator_ed97, __hash_iterator, __hash_iterator_0065,
    __hash_iterator___hash_node_string_void_ptr_ptr, __hash_iterator_b6d1, __hash_iterator_c822, __hash_iterator_ee00,
    __hash_iterator_ffa9, __hash_node, __hash_node_0906, __hash_node_0dda, __hash_node_2dd3, __hash_node_30c1,
    __hash_node_459f, __hash_node_57fd, __hash_node_5ff8, __hash_node_9506, __hash_node_base, __hash_node_base_6e6e,
    __hash_node_base_889a, __hash_node_base_9947, __hash_node_base___hash_node_string_void_ptr_ptr,
    __hash_node_base_d60a, __hash_node_base_e817, __hash_node_d4ca, __hash_node_destructor, __hash_node_ed6e,
    __hash_node_f7c6, __hash_table_05a1, __hash_table_179b, __hash_table_251f,
    __hash_table_251f___emplace_unique_b820_Lambda_792, __hash_table_251f___emplace_unique_b820_Lambda_841,
    __hash_table_29a1, __hash_table_29a1___emplace_unique_e4f5_Lambda_792,
    __hash_table_29a1___emplace_unique_e4f5_Lambda_841, __hash_table_46de,
    __hash_table_46de___emplace_unique_39e7_Lambda_792, __hash_table_46de___emplace_unique_39e7_Lambda_841,
    __hash_table_4eec, __hash_table_4eec___emplace_unique_pair_Callable_ptr_usize_Lambda_792,
    __hash_table_4eec___emplace_unique_pair_Callable_ptr_usize_Lambda_841, __hash_table_5868,
    __hash_table_5868___emplace_unique_c034_Lambda_792, __hash_table_5868___emplace_unique_c034_Lambda_841,
    __hash_table_5d2b, __hash_table_67aa, __hash_table_67aa___emplace_unique_pair_const_string_string_ref_Lambda_792,
    __hash_table_67aa___emplace_unique_pair_const_string_string_ref_Lambda_841, __hash_table_6a05,
    __hash_table_6a05___emplace_unique_const_ClassType_ptr_Lambda_792,
    __hash_table_6a05___emplace_unique_const_ClassType_ptr_Lambda_841, __hash_table_95e2, __hash_table_9907,
    __hash_table_9907___emplace_unique_43a4_Lambda_792, __hash_table_9907___emplace_unique_43a4_Lambda_841,
    __hash_table_9e14, __hash_table_9e14___emplace_unique_038b_Lambda_792,
    __hash_table_9e14___emplace_unique_038b_Lambda_841, __hash_table_9e14___emplace_unique_1449_Lambda_792,
    __hash_table_9e14___emplace_unique_1449_Lambda_841, __hash_table_Block_ptr_6073,
    __hash_table_Block_ptr_6073___emplace_unique_Block_ptr_ref_Lambda_792,
    __hash_table_Block_ptr_6073___emplace_unique_Block_ptr_ref_Lambda_841, __hash_table_UnionType_132e,
    __hash_table_UnionType_132e___emplace_unique_UnionType_Lambda_792,
    __hash_table_UnionType_132e___emplace_unique_UnionType_Lambda_841, __hash_table_adc8,
    __hash_table_adc8___emplace_unique_4f94_Lambda_792, __hash_table_adc8___emplace_unique_4f94_Lambda_841,
    __hash_table_c4d3, __hash_table_c4d3___emplace_unique_pair_usize_usize_Lambda_792,
    __hash_table_c4d3___emplace_unique_pair_usize_usize_Lambda_841, __hash_table_caa5,
    __hash_table_const_Macro_ptr_58cf, __hash_table_const_Macro_ptr_58cf___emplace_unique_Macro_ptr_ref_Lambda_792,
    __hash_table_const_Macro_ptr_58cf___emplace_unique_Macro_ptr_ref_Lambda_841, __hash_table_d359, __hash_table_d3ae,
    __hash_table_d3ae___emplace_unique_BuiltinPointerType_Lambda_792,
    __hash_table_d3ae___emplace_unique_BuiltinPointerType_Lambda_841, __hash_table_string_e946,
    __hash_table_string_e946___emplace_unique_string_ref_Lambda_792,
    __hash_table_string_e946___emplace_unique_string_ref_Lambda_841,
};
use crate::lib::__math::rounding_functions::__math_ceil_f32_15235;
use crate::lib::__memory::allocator::{
    allocator, allocator_9202, allocator___hash_node_UnionType_void_ptr, allocator___hash_node_string_void_ptr,
};
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__memory::construct_at::__Cr___destroy_at_T_58_5bb27;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_1e5d_31e5d, __Cr_unique_ptr_1e64_b1e64, __Cr_unique_ptr_2209_42209, __Cr_unique_ptr_2d5b_e2d5b,
    __Cr_unique_ptr_6821_16821, __Cr_unique_ptr_8f75_a8f75, __Cr_unique_ptr_978a_9978a, __Cr_unique_ptr_a298_1a298,
    __Cr_unique_ptr_c8ee_3c8ee, __Cr_unique_ptr_cf93_9cf93, unique_ptr_19e2, unique_ptr_2438, unique_ptr_297a,
    unique_ptr_2c64, unique_ptr_3daf, unique_ptr_3f40, unique_ptr_479e, unique_ptr_48ba, unique_ptr_4f2c,
    unique_ptr_5458, unique_ptr_6d15, unique_ptr_6e55, unique_ptr_8d79, unique_ptr_a39c, unique_ptr_a644,
    unique_ptr_ab0b, unique_ptr_c752, unique_ptr_c88e, unique_ptr_d3c8, unique_ptr_e2be, unique_ptr_f517,
    unique_ptr_fa59, unique_ptr_ff13,
};
use crate::lib::__utility::pair::{
    pair, pair_00ca, pair_2054, pair_2246, pair_35fc, pair_4b48, pair_9d8a, pair_d049, pair_d459, pair_d765, pair_e9ac,
};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::__vector::vector::{vector_Declarable_ptr, vector_const_Type_ptr};
use crate::lib::set::set_SourcePosition;
use crate::lib::string::{__string_hash_i8_allocator_i8, string};
use crate::lib::tuple::{__Cr_tuple_39ed7, __Cr_tuple_ae173};
use crate::lib::unordered_map::{__unordered_map_equal_string_e87e, __unordered_map_hasher_string_3c4e};
use crate::opaque::__hash_value_type;
use crate::src::torque::ast::Expression;
use crate::src::torque::cfg::Block;
use crate::src::torque::copies::lib::__memory::construct_at::{
    __construct_at_096d, __construct_at_10e0, __construct_at_1754, __construct_at_72a6, __construct_at_8e43,
    __construct_at_a23b, __construct_at_a2c0, __construct_at_b1c7, __construct_at_d9c1, __construct_at_e317,
    __construct_at_ed4a, __construct_at_f0d1,
};
use crate::src::torque::copies::lib::__utility::try_key_extraction::{
    __Cr___try_key_extraction_string_Lambda_Lambda_string_ref_Lambda_Lambda_string_ref_106_3240a,
    __try_key_extraction_0ef1, __try_key_extraction_3d9c, __try_key_extraction_4541, __try_key_extraction_54e0,
    __try_key_extraction_5f61, __try_key_extraction_5f98, __try_key_extraction_Block_ptr_Lambda_c3ee,
    __try_key_extraction_Callable_ptr_3b07, __try_key_extraction_UnionType_Lambda_83d8,
    __try_key_extraction_const_Macro_ptr_bd0a, __try_key_extraction_e997, __try_key_extraction_string_Lambda_98b8,
    __try_key_extraction_string_Lambda_c16c, __try_key_extraction_string_Lambda_c1ec,
    __try_key_extraction_string_Lambda_d1b2, __try_key_extraction_usize_Lambda_4b17,
};
use crate::src::torque::declarable::{Callable, Declarable, Macro};
use crate::src::torque::source_positions::SourcePosition;
use crate::src::torque::types::{BuiltinPointerType, ClassType, Field, UnionType};

impl __hash_node_2dd3 {
    #[inline]
    pub unsafe fn ctor_f636(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const *const ClassType>,
        __args_5: __Cr_tuple_ae173,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) =
            __hash_node_base::<*mut Self>::new_T(std::ptr::null_mut::<__hash_node_base<*mut Self>>());
        (*this).__hash_ = __hash;
        allocator_traits::<allocator<Self>>::construct_9696(__na, Self::__get_value(this), __args, __args_4, __args_5);
    }
}

impl __hash_node_f7c6 {
    #[inline]
    pub unsafe fn ctor_ad50(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*mut *const Expression>,
        __args_5: __Cr_tuple_ae173,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) =
            __hash_node_base::<*mut Self>::new_T(std::ptr::null_mut::<__hash_node_base<*mut Self>>());
        (*this).__hash_ = __hash;
        allocator_traits::<allocator<Self>>::construct_3741(__na, Self::__get_value(this), __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn ctor_a2f2(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const *const Expression>,
        __args_5: __Cr_tuple_ae173,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) =
            __hash_node_base::<*mut Self>::new_T(std::ptr::null_mut::<__hash_node_base<*mut Self>>());
        (*this).__hash_ = __hash;
        allocator_traits::<allocator<Self>>::construct_c14d(__na, Self::__get_value(this), __args, __args_4, __args_5);
    }
}

impl __hash_node_0dda {
    #[inline]
    pub unsafe fn ctor_dfaa(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*mut string>,
        __args_5: __Cr_tuple_ae173,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) =
            __hash_node_base::<*mut Self>::new_T(std::ptr::null_mut::<__hash_node_base<*mut Self>>());
        (*this).__hash_ = __hash;
        allocator_traits::<allocator<Self>>::construct_d6af_allocator_a10f_ref(
            __na,
            Self::__get_value(this),
            __args,
            __args_4,
            __args_5,
        );
    }
}

impl __hash_node_459f {
    #[inline]
    pub unsafe fn ctor_2b40(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: *const pair<string, string>,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) =
            __hash_node_base::<*mut Self>::new_T(std::ptr::null_mut::<__hash_node_base<*mut Self>>());
        (*this).__hash_ = __hash;
        allocator_traits::<allocator<Self>>::__Cr_construct_T_T_T_361_b8a59(__na, Self::__get_value(this), __args);
    }
}

impl __hash_node_d4ca {
    #[inline]
    pub unsafe fn ctor_e0a7(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const string>,
        __args_5: __Cr_tuple_ae173,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) =
            __hash_node_base::<*mut Self>::new_T(std::ptr::null_mut::<__hash_node_base<*mut Self>>());
        (*this).__hash_ = __hash;
        allocator_traits::<allocator<Self>>::__Cr_construct_T_T_piecewise_construct_t_ref_tuple_string_ref__dacf5::<
            *mut Declarable,
        >(__na, Self::__get_value(this), __args, __args_4, __args_5);
    }
}

impl __hash_node_5ff8 {
    #[inline]
    pub unsafe fn ctor_45ff(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const string>,
        __args_5: __Cr_tuple_ae173,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) =
            __hash_node_base::<*mut Self>::new_T(std::ptr::null_mut::<__hash_node_base<*mut Self>>());
        (*this).__hash_ = __hash;
        allocator_traits::<allocator<Self>>::construct_pair_const_string_usize_ptr(
            __na,
            Self::__get_value(this),
            __args,
            __args_4,
            __args_5,
        );
    }
}

impl __hash_node_57fd {
    #[inline]
    pub unsafe fn ctor_cfd2(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const vector_const_Type_ptr>,
        __args_5: __Cr_tuple_ae173,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) =
            __hash_node_base::<*mut Self>::new_T(std::ptr::null_mut::<__hash_node_base<*mut Self>>());
        (*this).__hash_ = __hash;
        allocator_traits::<allocator<Self>>::construct_a594(__na, Self::__get_value(this), __args, __args_4, __args_5);
    }
}

impl __hash_node_0906 {
    #[inline]
    pub unsafe fn ctor_cfb4(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const vector_const_Type_ptr>,
        __args_5: __Cr_tuple_ae173,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) =
            __hash_node_base::<*mut Self>::new_T(std::ptr::null_mut::<__hash_node_base<*mut Self>>());
        (*this).__hash_ = __hash;
        allocator_traits::<allocator<Self>>::construct_9648(__na, Self::__get_value(this), __args, __args_4, __args_5);
    }
}

impl __hash_node<string, string> {
    #[inline]
    pub unsafe fn ctor_3b70(
        this: *mut Self,
        __hash: usize,
        __na: allocator___hash_node_string_void_ptr,
        __args: *const string,
    ) {
        *(this as *mut __hash_node_base___hash_node_string_void_ptr_ptr) =
            __hash_node_base___hash_node_string_void_ptr_ptr::new_T(std::ptr::null_mut::<
                __hash_node_base___hash_node_string_void_ptr_ptr,
            >());
        (*this).__hash_ = __hash;
        allocator_traits::<allocator___hash_node_string_void_ptr>::__Cr_construct_T_string_ptr_string_ref_361_db93b(
            __na,
            Self::__get_value(this),
            __args,
        );
    }
}

impl __hash_node<BuiltinPointerType, BuiltinPointerType> {
    #[inline]
    pub unsafe fn ctor_1585(this: *mut Self, __hash: usize, __na: allocator_9202, __args: *mut BuiltinPointerType) {
        *(this as *mut __hash_node_base_889a) =
            __hash_node_base_889a::new_T(std::ptr::null_mut::<__hash_node_base_889a>());
        (*this).__hash_ = __hash;
        allocator_traits::<allocator_9202>::construct_e3fd(__na, Self::__get_value(this), __args);
    }
}

impl __hash_node<UnionType, UnionType> {
    #[inline]
    pub unsafe fn ctor_3945(
        this: *mut Self,
        __hash: usize,
        __na: allocator___hash_node_UnionType_void_ptr,
        __args: *mut UnionType,
    ) {
        *(this as *mut __hash_node_base_d60a) =
            __hash_node_base_d60a::new_T(std::ptr::null_mut::<__hash_node_base_d60a>());
        (*this).__hash_ = __hash;
        allocator_traits::<allocator___hash_node_UnionType_void_ptr>::construct_UnionType_UnionType_0(
            __na,
            Self::__get_value(this),
            __args,
        );
    }
}

impl __hash_node_destructor<allocator<__hash_node_d4ca>> {
    #[inline]
    pub unsafe fn call___hash_node_d4ca_ptr(this: *mut Self, __p: *mut __hash_node_d4ca) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<__hash_node_d4ca>>::__Cr_destroy_T_T_372_2f3f3::<*mut Declarable>(
                *(*this).__na_,
                __hash_node_d4ca::__get_value(__p),
            );
            __Cr___destroy_at_T_58_5bb27::<
                __hash_value_type<string, vector_Declarable_ptr>,
                pair<string, vector_Declarable_ptr>,
            >(__p);
        }
        if !__p.is_null() {
            allocator_traits::<allocator<__hash_node_d4ca>>::__Cr_deallocate_T_T_usize_80f13((*this).__na_, __p, 1);
        }
    }
}

impl __hash_node_destructor<allocator_9202> {
    #[inline]
    pub unsafe fn call___hash_node_BuiltinPointerType_void_ptr_ptr(
        this: *mut Self,
        __p: *mut __hash_node<BuiltinPointerType, BuiltinPointerType>,
    ) {
        if (*this).__value_constructed {
            allocator_traits::<allocator_9202>::destroy_BuiltinPointerType_0(
                *(*this).__na_,
                __hash_node::<BuiltinPointerType, BuiltinPointerType>::__get_value(__p),
            );
            __Cr___destroy_at_T_58_5bb27::<BuiltinPointerType, BuiltinPointerType>(__p);
        }
        if !__p.is_null() {
            allocator_traits::<allocator_9202>::__Cr_deallocate_T_T_usize_80f13((*this).__na_, __p, 1);
        }
    }
}

impl __hash_node_destructor<allocator___hash_node_UnionType_void_ptr> {
    #[inline]
    pub unsafe fn call___hash_node_UnionType_void_ptr_ptr(
        this: *mut Self,
        __p: *mut __hash_node<UnionType, UnionType>,
    ) {
        if (*this).__value_constructed {
            allocator_traits::<allocator___hash_node_UnionType_void_ptr>::destroy_UnionType_0(
                *(*this).__na_,
                __hash_node::<UnionType, UnionType>::__get_value(__p),
            );
            __Cr___destroy_at_T_58_5bb27::<UnionType, UnionType>(__p);
        }
        if !__p.is_null() {
            allocator_traits::<allocator___hash_node_UnionType_void_ptr>::__Cr_deallocate_T_T_usize_80f13(
                (*this).__na_,
                __p,
                1,
            );
        }
    }
}

impl rt::Destroy for __hash_table_6a05 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __hash_table_6a05) { __hash_table_6a05::__Cr_dtor_cc257(this) }
}

impl rt::Destroy for __hash_table_const_Macro_ptr_58cf {
    #[inline(always)]
    unsafe fn destroy(this: *mut __hash_table_const_Macro_ptr_58cf) {
        __hash_table_const_Macro_ptr_58cf::__Cr_dtor_cc257(this)
    }
}

impl rt::Destroy for __hash_table_adc8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __hash_table_adc8) { __hash_table_adc8::__Cr_dtor_cc257(this) }
}

impl rt::Destroy for __hash_table_d359 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __hash_table_d359) { __hash_table_d359::__Cr_dtor_cc257(this) }
}

impl rt::Destroy for __hash_table_9e14 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __hash_table_9e14) { __hash_table_9e14::__Cr_dtor_cc257(this) }
}

impl rt::Destroy for __hash_table_95e2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __hash_table_95e2) { __hash_table_95e2::__Cr_dtor_c9ee4(this) }
}

impl rt::Destroy for __hash_table_caa5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __hash_table_caa5) { __hash_table_caa5::__Cr_dtor_cc257(this) }
}

impl rt::Destroy for __hash_table_179b {
    #[inline(always)]
    unsafe fn destroy(this: *mut __hash_table_179b) { __hash_table_179b::__Cr_dtor_cc257(this) }
}

impl rt::Destroy for __hash_table_29a1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __hash_table_29a1) { __hash_table_29a1::__Cr_dtor_06a49(this) }
}

impl rt::Destroy for __hash_table_5d2b {
    #[inline(always)]
    unsafe fn destroy(this: *mut __hash_table_5d2b) { __hash_table_5d2b::__Cr_dtor_06a49(this) }
}

impl rt::Destroy for __hash_table_05a1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __hash_table_05a1) { __hash_table_05a1::__Cr_dtor_06a49(this) }
}

impl rt::Destroy for __hash_table_67aa {
    #[inline(always)]
    unsafe fn destroy(this: *mut __hash_table_67aa) { __hash_table_67aa::__Cr_dtor_c44ca(this) }
}

impl rt::Destroy for __hash_table_46de {
    #[inline(always)]
    unsafe fn destroy(this: *mut __hash_table_46de) { __hash_table_46de::__Cr_dtor_dd2dd(this) }
}

impl rt::Destroy for __hash_table_9907 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __hash_table_9907) { __hash_table_9907::__Cr_dtor_06a49(this) }
}

impl rt::Destroy for __hash_table_5868 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __hash_table_5868) { __hash_table_5868::__Cr_dtor_07d0d(this) }
}

impl rt::Destroy for __hash_table_251f {
    #[inline(always)]
    unsafe fn destroy(this: *mut __hash_table_251f) { __hash_table_251f::__Cr_dtor_07d0d(this) }
}

impl rt::Destroy for __hash_table_c4d3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __hash_table_c4d3) { __hash_table_c4d3::__Cr_dtor_cc257(this) }
}

impl rt::Destroy for __hash_table_4eec {
    #[inline(always)]
    unsafe fn destroy(this: *mut __hash_table_4eec) { __hash_table_4eec::__Cr_dtor_cc257(this) }
}

impl rt::Destroy for __hash_table_string_e946 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __hash_table_string_e946) { __hash_table_string_e946::__Cr_dtor_4b3ed(this) }
}

impl rt::Destroy for __hash_table_Block_ptr_6073 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __hash_table_Block_ptr_6073) { __hash_table_Block_ptr_6073::__Cr_dtor_cc257(this) }
}

impl rt::Destroy for __hash_table_d3ae {
    #[inline(always)]
    unsafe fn destroy(this: *mut __hash_table_d3ae) { __hash_table_d3ae::__Cr_dtor_66c5b(this) }
}

impl rt::Destroy for __hash_table_UnionType_132e {
    #[inline(always)]
    unsafe fn destroy(this: *mut __hash_table_UnionType_132e) { __hash_table_UnionType_132e::__Cr_dtor_de2f8(this) }
}

impl __hash_table_6a05 {
    #[inline]
    pub unsafe fn __emplace_unique_const_ClassType_ptr(
        this: *mut Self,
        __args: *mut *const ClassType,
    ) -> pair<__hash_iterator_b6d1, bool> {
        __try_key_extraction_5f98(
            __hash_table_6a05___emplace_unique_const_ClassType_ptr_Lambda_792 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __hash_table_6a05___emplace_unique_const_ClassType_ptr_Lambda_841 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }
}

impl __hash_table_const_Macro_ptr_58cf {
    #[inline]
    pub unsafe fn __emplace_unique_Macro_ptr_ref(
        this: *mut Self,
        __args: *const *const Macro,
    ) -> pair<__hash_iterator_ee00, bool> {
        __try_key_extraction_const_Macro_ptr_bd0a(
            __hash_table_const_Macro_ptr_58cf___emplace_unique_Macro_ptr_ref_Lambda_792 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __hash_table_const_Macro_ptr_58cf___emplace_unique_Macro_ptr_ref_Lambda_841 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    pub unsafe fn find_const_Macro_ptr(this: *mut Self, __k: *const *const Macro) -> __hash_iterator_ee00 {
        let bc: usize = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash: usize = (*Self::hash_function(this)).call(*__k);
            let chash: usize = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
            let mut nd = *unique_ptr_a39c::__Cr_op_index_usize_const_8e651(&raw const (*this).__bucket_list_, chash);
            if !nd.is_null() {
                nd = (*nd).__next_;
                while !nd.is_null()
                    && (__hash_node_base_6e6e::__hash(nd) == hash
                        || __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_6e6e::__hash(nd), bc) == chash)
                {
                    if __hash_node_base_6e6e::__hash(nd) == hash
                        && (*Self::key_eq(this)).__Cr_call_T_T_const_1419d(
                            *__hash_node::<*const Macro, *const Macro>::__get_value(__hash_node_base_6e6e::__upcast(
                                nd,
                            )),
                            *__k,
                        )
                    {
                        return __hash_iterator_ee00::new_T(nd);
                    }
                    nd = (*nd).__next_;
                }
            }
        }
        Self::end(this)
    }

    pub unsafe fn __erase_unique_const_Macro_ptr(this: *mut Self, __k: *const *const Macro) -> usize {
        let i: __hash_iterator_ee00 = Self::find_const_Macro_ptr(this, __k);
        if __Cr_op_eq_T_T_1717d::<*const Macro, *const Macro>(i, Self::end(this)) {
            return 0;
        }
        Self::__Cr_erase_T_38d63(this, __hash_const_iterator_b533::__Cr_new_T_f085d(i));
        1
    }
}

impl __hash_table_adc8 {
    #[inline]
    pub unsafe fn __emplace_unique_4f94(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const *const ClassType>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair_2054 {
        __try_key_extraction_5f61(
            __hash_table_adc8___emplace_unique_4f94_Lambda_792 { this_: this, _of: std::marker::PhantomData },
            __hash_table_adc8___emplace_unique_4f94_Lambda_841 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    pub unsafe fn __construct_node_hash_1723(
        this: *mut Self,
        __hash: usize,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*const *const ClassType>,
        __args_4: __Cr_tuple_ae173,
    ) -> unique_ptr_c752 {
        let na: *mut allocator<__hash_node_2dd3> = Self::__node_alloc(this);
        let mut h: unique_ptr_c752 = unique_ptr_c752::new_T_T_176(
            allocator_traits::<allocator<__hash_node_2dd3>>::__Cr_allocate_T_usize_3aed9(na, 1),
            __hash_node_destructor::<allocator<__hash_node_2dd3>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_a23b(
            unique_ptr_c752::op_deref(&raw const h),
            /* hash = */ __hash,
            *na,
            __args,
            __args_3,
            __args_4,
        );
        (*unique_ptr_c752::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __hash_table_9e14 {
    #[inline]
    pub unsafe fn __emplace_unique_1449(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*mut *const Expression>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair_d765 {
        __try_key_extraction_54e0(
            __hash_table_9e14___emplace_unique_1449_Lambda_792 { this_: this, _of: std::marker::PhantomData },
            __hash_table_9e14___emplace_unique_1449_Lambda_841 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_038b(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const *const Expression>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair_d765 {
        __try_key_extraction_3d9c(
            __hash_table_9e14___emplace_unique_038b_Lambda_792 { this_: this, _of: std::marker::PhantomData },
            __hash_table_9e14___emplace_unique_038b_Lambda_841 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    pub unsafe fn find_const_Expression_ptr(
        this: *const Self,
        __k: *const *const Expression,
    ) -> __hash_const_iterator<*mut __hash_node_f7c6> {
        let bc: usize = Self::bucket_count(this);
        if bc != 0 && Self::size_const(this) != 0 {
            let hash: usize = (*Self::hash_function_const(this)).__Cr_call_T_const_147dd(*__k);
            let chash: usize = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
            let mut nd = *unique_ptr_3f40::__Cr_op_index_usize_const_8e651(&raw const (*this).__bucket_list_, chash);
            if !nd.is_null() {
                nd = (*nd).__next_;
                while !nd.is_null()
                    && (hash == __hash_node_base::<*mut __hash_node_f7c6>::__hash(nd)
                        || __Cr___constrain_hash_usize_usize_50bfb(
                            __hash_node_base::<*mut __hash_node_f7c6>::__hash(nd),
                            bc,
                        ) == chash)
                {
                    if __hash_node_base::<*mut __hash_node_f7c6>::__hash(nd) == hash
                        && (*Self::key_eq_const(this)).__Cr_call_T_T_const_de733(
                            *__hash_node_f7c6::__get_value(__hash_node_base::<*mut __hash_node_f7c6>::__upcast(nd)),
                            *__k,
                        )
                    {
                        return __hash_const_iterator::<*mut __hash_node_f7c6>::__Cr_new_T_4a321(nd);
                    }
                    nd = (*nd).__next_;
                }
            }
        }
        Self::end_const(this)
    }

    pub unsafe fn __construct_node_hash_3a4f(
        this: *mut Self,
        __hash: usize,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*mut *const Expression>,
        __args_4: __Cr_tuple_ae173,
    ) -> unique_ptr_a644 {
        let na: *mut allocator<__hash_node_f7c6> = Self::__node_alloc(this);
        let mut h: unique_ptr_a644 = unique_ptr_a644::new_T_T_176(
            allocator_traits::<allocator<__hash_node_f7c6>>::__Cr_allocate_T_usize_3aed9(na, 1),
            __hash_node_destructor::<allocator<__hash_node_f7c6>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_10e0(
            unique_ptr_a644::op_deref(&raw const h),
            /* hash = */ __hash,
            *na,
            __args,
            __args_3,
            __args_4,
        );
        (*unique_ptr_a644::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_hash_e329(
        this: *mut Self,
        __hash: usize,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*const *const Expression>,
        __args_4: __Cr_tuple_ae173,
    ) -> unique_ptr_a644 {
        let na: *mut allocator<__hash_node_f7c6> = Self::__node_alloc(this);
        let mut h: unique_ptr_a644 = unique_ptr_a644::new_T_T_176(
            allocator_traits::<allocator<__hash_node_f7c6>>::__Cr_allocate_T_usize_3aed9(na, 1),
            __hash_node_destructor::<allocator<__hash_node_f7c6>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_ed4a(
            unique_ptr_a644::op_deref(&raw const h),
            /* hash = */ __hash,
            *na,
            __args,
            __args_3,
            __args_4,
        );
        (*unique_ptr_a644::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __hash_table_29a1 {
    #[inline]
    pub unsafe fn __emplace_unique_e4f5(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*mut string>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair_35fc {
        __try_key_extraction_string_Lambda_98b8(
            __hash_table_29a1___emplace_unique_e4f5_Lambda_792 { this_: this, _of: std::marker::PhantomData },
            __hash_table_29a1___emplace_unique_e4f5_Lambda_841 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    pub unsafe fn __construct_node_hash_39ef(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_3: *mut __Cr_tuple_39ed7<*mut string>,
        __args_4: *mut __Cr_tuple_ae173,
    ) -> __Cr_unique_ptr_1e5d_31e5d {
        let na: *mut allocator<__hash_node_0dda> = Self::__node_alloc(this);
        let mut h: __Cr_unique_ptr_1e5d_31e5d = __Cr_unique_ptr_1e5d_31e5d::new_T_T_176(
            allocator_traits::<allocator<__hash_node_0dda>>::__Cr_allocate_T_usize_3aed9(na, 1),
            __hash_node_destructor::<allocator<__hash_node_0dda>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_a2c0(
            __Cr_unique_ptr_1e5d_31e5d::op_deref(&raw const h),
            /* hash = */ __hash,
            *na,
            *__args,
            *__args_3,
            *__args_4,
        );
        (*__Cr_unique_ptr_1e5d_31e5d::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __hash_table_67aa {
    #[inline]
    pub unsafe fn __emplace_unique_pair_const_string_string_ref(
        this: *mut Self,
        __args: *const pair<string, string>,
    ) -> pair_9d8a {
        __try_key_extraction_string_Lambda_d1b2(
            __hash_table_67aa___emplace_unique_pair_const_string_string_ref_Lambda_792 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __hash_table_67aa___emplace_unique_pair_const_string_string_ref_Lambda_841 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    pub unsafe fn __Cr_find_string_string_ref_const_1813_212bf(
        this: *const Self,
        __k: *const string,
    ) -> __hash_const_iterator<*mut __hash_node_459f> {
        let bc: usize = Self::bucket_count(this);
        if bc != 0 && Self::size_const(this) != 0 {
            let hash: usize = (*Self::hash_function_const(this)).call_string_ref(__k);
            let chash: usize = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
            let mut nd = *unique_ptr_d3c8::__Cr_op_index_usize_const_8e651(&raw const (*this).__bucket_list_, chash);
            if !nd.is_null() {
                nd = (*nd).__next_;
                while !nd.is_null()
                    && (hash == __hash_node_base::<*mut __hash_node_459f>::__hash(nd)
                        || __Cr___constrain_hash_usize_usize_50bfb(
                            __hash_node_base::<*mut __hash_node_459f>::__hash(nd),
                            bc,
                        ) == chash)
                {
                    if __hash_node_base::<*mut __hash_node_459f>::__hash(nd) == hash
                        && (*Self::key_eq_const(this)).call_string_ref(
                            __hash_node_459f::__get_value(__hash_node_base::<*mut __hash_node_459f>::__upcast(nd)),
                            __k,
                        )
                    {
                        return __hash_const_iterator::<*mut __hash_node_459f>::__Cr_new_T_4a321(nd);
                    }
                    nd = (*nd).__next_;
                }
            }
        }
        Self::end_const(this)
    }

    pub unsafe fn __construct_node_hash_pair_const_string_string_ref(
        this: *mut Self,
        __hash: usize,
        __args: *const pair<string, string>,
    ) -> unique_ptr_2c64 {
        let na: *mut allocator<__hash_node_459f> = Self::__node_alloc(this);
        let mut h: unique_ptr_2c64 = unique_ptr_2c64::new_T_T_176(
            allocator_traits::<allocator<__hash_node_459f>>::__Cr_allocate_T_usize_3aed9(na, 1),
            __hash_node_destructor::<allocator<__hash_node_459f>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_72a6(unique_ptr_2c64::op_deref(&raw const h), /* hash = */ __hash, *na, __args);
        (*unique_ptr_2c64::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __hash_table_46de {
    #[inline]
    pub unsafe fn __emplace_unique_39e7(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const string>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair_4b48 {
        __try_key_extraction_string_Lambda_c1ec(
            __hash_table_46de___emplace_unique_39e7_Lambda_792 { this_: this, _of: std::marker::PhantomData },
            __hash_table_46de___emplace_unique_39e7_Lambda_841 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __deallocate_node___hash_node_d4ca_ptr(this: *mut Self, __nd: *mut __hash_node_d4ca) {
        let alloc_: *mut allocator<__hash_node_d4ca> = Self::__node_alloc(this);
        allocator_traits::<allocator<__hash_node_d4ca>>::__Cr_destroy_T_T_372_2f3f3::<*mut Declarable>(
            *alloc_,
            __hash_node_d4ca::__get_value(__nd),
        );
        __Cr___destroy_at_T_58_5bb27::<
            __hash_value_type<string, vector_Declarable_ptr>,
            pair<string, vector_Declarable_ptr>,
        >(__nd);
        allocator_traits::<allocator<__hash_node_d4ca>>::__Cr_deallocate_T_T_usize_80f13(alloc_, __nd, 1);
    }

    #[inline]
    pub unsafe fn __deallocate_node_list___hash_node_base_1db0_ptr(
        this: *mut Self,
        mut __np: *mut __hash_node_base<*mut __hash_node_d4ca>,
    ) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__deallocate_node___hash_node_d4ca_ptr(
                this,
                __hash_node_base::<*mut __hash_node_d4ca>::__upcast(__np),
            );
            __np = next;
        }
    }

    pub unsafe fn __Cr_dtor_dd2dd(this: *mut Self) {
        Self::__deallocate_node_list___hash_node_base_1db0_ptr(this, (*this).__first_node_.__next_);
        __Cr_unique_ptr_1e64_b1e64::__Cr_dtor_68471(&raw mut (*this).__bucket_list_);
    }

    pub unsafe fn __construct_node_hash_b3b4(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_3: *mut __Cr_tuple_39ed7<*const string>,
        __args_4: *mut __Cr_tuple_ae173,
    ) -> unique_ptr_2438 {
        let na: *mut allocator<__hash_node_d4ca> = Self::__node_alloc(this);
        let mut h: unique_ptr_2438 = unique_ptr_2438::new_T_T_176(
            allocator_traits::<allocator<__hash_node_d4ca>>::__Cr_allocate_T_usize_3aed9(na, 1),
            __hash_node_destructor::<allocator<__hash_node_d4ca>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_e317(
            unique_ptr_2438::op_deref(&raw const h),
            /* hash = */ __hash,
            *na,
            *__args,
            *__args_3,
            *__args_4,
        );
        (*unique_ptr_2438::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __hash_table_9907 {
    #[inline]
    pub unsafe fn __emplace_unique_43a4(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const string>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair_d049 {
        __try_key_extraction_string_Lambda_c16c(
            __hash_table_9907___emplace_unique_43a4_Lambda_792 { this_: this, _of: std::marker::PhantomData },
            __hash_table_9907___emplace_unique_43a4_Lambda_841 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn new___unordered_map_hasher_string_3c4e_ref(
        __hf: *const __unordered_map_hasher_string_3c4e,
        __eql: *const __unordered_map_equal_string_e87e,
    ) -> Self {
        Self {
            __bucket_list_: unique_ptr_ff13::__Cr_new_mutrtcvoid_T_478_5681f(
                std::ptr::null_mut::<rt::c_void>(),
                &mut __bucket_list_deallocator_b6cf::new(),
            ),
            __first_node_: __hash_node_base::<*mut __hash_node_5ff8>::new(),
            __size_: 0,
            __max_load_factor_: 1.0,
            _of: std::marker::PhantomData,
        }
    }

    pub unsafe fn __construct_node_hash_ab28(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_3: *mut __Cr_tuple_39ed7<*const string>,
        __args_4: *mut __Cr_tuple_ae173,
    ) -> unique_ptr_297a {
        let na: *mut allocator<__hash_node_5ff8> = Self::__node_alloc(this);
        let mut h: unique_ptr_297a = unique_ptr_297a::new_T_T_176(
            allocator_traits::<allocator<__hash_node_5ff8>>::__Cr_allocate_T_usize_3aed9(na, 1),
            __hash_node_destructor::<allocator<__hash_node_5ff8>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_8e43(
            unique_ptr_297a::op_deref(&raw const h),
            /* hash = */ __hash,
            *na,
            *__args,
            *__args_3,
            *__args_4,
        );
        (*unique_ptr_297a::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __hash_table_5868 {
    #[inline]
    pub unsafe fn __emplace_unique_c034(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const vector_const_Type_ptr>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair_d459 {
        __try_key_extraction_0ef1(
            __hash_table_5868___emplace_unique_c034_Lambda_792 { this_: this, _of: std::marker::PhantomData },
            __hash_table_5868___emplace_unique_c034_Lambda_841 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    pub unsafe fn __construct_node_hash_ce2a(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_3: *mut __Cr_tuple_39ed7<*const vector_const_Type_ptr>,
        __args_4: *mut __Cr_tuple_ae173,
    ) -> unique_ptr_5458 {
        let na: *mut allocator<__hash_node_57fd> = Self::__node_alloc(this);
        let mut h: unique_ptr_5458 = unique_ptr_5458::new_T_T_176(
            allocator_traits::<allocator<__hash_node_57fd>>::__Cr_allocate_T_usize_3aed9(na, 1),
            __hash_node_destructor::<allocator<__hash_node_57fd>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_1754(
            unique_ptr_5458::op_deref(&raw const h),
            /* hash = */ __hash,
            *na,
            *__args,
            *__args_3,
            *__args_4,
        );
        (*unique_ptr_5458::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __hash_table_251f {
    #[inline]
    pub unsafe fn __emplace_unique_b820(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const vector_const_Type_ptr>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair_2246 {
        __try_key_extraction_e997(
            __hash_table_251f___emplace_unique_b820_Lambda_792 { this_: this, _of: std::marker::PhantomData },
            __hash_table_251f___emplace_unique_b820_Lambda_841 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    pub unsafe fn __construct_node_hash_2d50(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_3: *mut __Cr_tuple_39ed7<*const vector_const_Type_ptr>,
        __args_4: *mut __Cr_tuple_ae173,
    ) -> unique_ptr_48ba {
        let na: *mut allocator<__hash_node_0906> = Self::__node_alloc(this);
        let mut h: unique_ptr_48ba = unique_ptr_48ba::new_T_T_176(
            allocator_traits::<allocator<__hash_node_0906>>::__Cr_allocate_T_usize_3aed9(na, 1),
            __hash_node_destructor::<allocator<__hash_node_0906>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_d9c1(
            unique_ptr_48ba::op_deref(&raw const h),
            /* hash = */ __hash,
            *na,
            *__args,
            *__args_3,
            *__args_4,
        );
        (*unique_ptr_48ba::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __hash_table_c4d3 {
    #[inline]
    pub unsafe fn __emplace_unique_pair_usize_usize(this: *mut Self, __args: *mut pair<usize, usize>) -> pair_e9ac {
        __try_key_extraction_usize_Lambda_4b17(
            __hash_table_c4d3___emplace_unique_pair_usize_usize_Lambda_792 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __hash_table_c4d3___emplace_unique_pair_usize_usize_Lambda_841 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    pub unsafe fn __Cr_find_usize_usize_ref_1792_e3552(
        this: *mut Self,
        __k: *const usize,
    ) -> __hash_iterator<*mut __hash_node_9506> {
        let bc: usize = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash: usize = (*Self::hash_function(this)).__Cr_call_usize_ref_const_0a9e7(*__k);
            let chash: usize = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
            let mut nd = *unique_ptr_4f2c::__Cr_op_index_usize_const_8e651(&raw const (*this).__bucket_list_, chash);
            if !nd.is_null() {
                nd = (*nd).__next_;
                while !nd.is_null()
                    && (__hash_node_base::<*mut __hash_node_9506>::__hash(nd) == hash
                        || __Cr___constrain_hash_usize_usize_50bfb(
                            __hash_node_base::<*mut __hash_node_9506>::__hash(nd),
                            bc,
                        ) == chash)
                {
                    if __hash_node_base::<*mut __hash_node_9506>::__hash(nd) == hash
                        && (*Self::key_eq(this)).__Cr_call_T_usize_ref_const_a3099(
                            *__hash_node_9506::__get_value(__hash_node_base::<*mut __hash_node_9506>::__upcast(nd)),
                            *__k,
                        )
                    {
                        return __hash_iterator::<*mut __hash_node_9506>::new_T(nd);
                    }
                    nd = (*nd).__next_;
                }
            }
        }
        Self::end(this)
    }
}

impl __hash_table_4eec {
    #[inline]
    pub unsafe fn __emplace_unique_pair_Callable_ptr_usize(
        this: *mut Self,
        __args: *mut pair<*mut Callable, usize>,
    ) -> pair_00ca {
        __try_key_extraction_Callable_ptr_3b07(
            __hash_table_4eec___emplace_unique_pair_Callable_ptr_usize_Lambda_792 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __hash_table_4eec___emplace_unique_pair_Callable_ptr_usize_Lambda_841 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    pub unsafe fn find_Callable_ptr(
        this: *mut Self,
        __k: *const *mut Callable,
    ) -> __hash_iterator<*mut __hash_node_30c1> {
        let bc: usize = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash: usize = (*Self::hash_function(this)).__Cr_call_T_const_147dd(*__k);
            let chash: usize = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
            let mut nd = *unique_ptr_19e2::__Cr_op_index_usize_const_8e651(&raw const (*this).__bucket_list_, chash);
            if !nd.is_null() {
                nd = (*nd).__next_;
                while !nd.is_null()
                    && (__hash_node_base::<*mut __hash_node_30c1>::__hash(nd) == hash
                        || __Cr___constrain_hash_usize_usize_50bfb(
                            __hash_node_base::<*mut __hash_node_30c1>::__hash(nd),
                            bc,
                        ) == chash)
                {
                    if __hash_node_base::<*mut __hash_node_30c1>::__hash(nd) == hash
                        && (*Self::key_eq(this)).__Cr_call_T_T_const_84e71(
                            *__hash_node_30c1::__get_value(__hash_node_base::<*mut __hash_node_30c1>::__upcast(nd)),
                            *__k,
                        )
                    {
                        return __hash_iterator::<*mut __hash_node_30c1>::new_T(nd);
                    }
                    nd = (*nd).__next_;
                }
            }
        }
        Self::end(this)
    }
}

impl __hash_table_string_e946 {
    #[inline]
    pub unsafe fn __Cr___emplace_unique_string_ref_string_ref_790_29ac6(
        this: *mut Self,
        __args: *const string,
    ) -> pair<__hash_iterator___hash_node_string_void_ptr_ptr, bool> {
        __Cr___try_key_extraction_string_Lambda_Lambda_string_ref_Lambda_Lambda_string_ref_106_3240a(
            __hash_table_string_e946___emplace_unique_string_ref_Lambda_792 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __hash_table_string_e946___emplace_unique_string_ref_Lambda_841 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    pub unsafe fn __Cr_find_string_string_ref_const_1813_84a75(
        this: *const Self,
        __k: *const string,
    ) -> __hash_const_iterator___hash_node_string_void_ptr_ptr {
        let bc: usize = Self::bucket_count(this);
        if bc != 0 && Self::size_const(this) != 0 {
            let hash: usize = (*(Self::hash_function_const(this) as *const __string_hash_i8_allocator_i8)).call(__k);
            let chash: usize = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
            let mut nd = *unique_ptr_f517::__Cr_op_index_usize_const_8e651(&raw const (*this).__bucket_list_, chash);
            if !nd.is_null() {
                nd = (*nd).__next_;
                while !nd.is_null()
                    && (hash == __hash_node_base___hash_node_string_void_ptr_ptr::__hash(nd)
                        || __Cr___constrain_hash_usize_usize_50bfb(
                            __hash_node_base___hash_node_string_void_ptr_ptr::__hash(nd),
                            bc,
                        ) == chash)
                {
                    if __hash_node_base___hash_node_string_void_ptr_ptr::__hash(nd) == hash
                        && (*Self::key_eq_const(this)).call_string_ref(
                            __hash_node::<string, string>::__get_value(
                                __hash_node_base___hash_node_string_void_ptr_ptr::__upcast(nd),
                            ),
                            __k,
                        )
                    {
                        return __hash_const_iterator___hash_node_string_void_ptr_ptr::__Cr_new_T_4a321(nd);
                    }
                    nd = (*nd).__next_;
                }
            }
        }
        Self::end_const(this)
    }

    pub unsafe fn __Cr___construct_node_hash_string_ref_usize_string_ref_1855_b6c98(
        this: *mut Self,
        __hash: usize,
        __args: *const string,
    ) -> unique_ptr_3daf {
        let na: *mut allocator___hash_node_string_void_ptr = Self::__node_alloc(this);
        let mut h: unique_ptr_3daf = unique_ptr_3daf::new_T_T_176(
            allocator_traits::<allocator___hash_node_string_void_ptr>::__Cr_allocate_T_usize_3aed9(na, 1),
            __hash_node_destructor::<allocator___hash_node_string_void_ptr>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_096d(unique_ptr_3daf::op_deref(&raw const h), /* hash = */ __hash, *na, __args);
        (*unique_ptr_3daf::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __hash_table_Block_ptr_6073 {
    #[inline]
    pub unsafe fn __emplace_unique_Block_ptr_ref(
        this: *mut Self,
        __args: *const *mut Block,
    ) -> pair<__hash_iterator_c822, bool> {
        __try_key_extraction_Block_ptr_Lambda_c3ee(
            __hash_table_Block_ptr_6073___emplace_unique_Block_ptr_ref_Lambda_792 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __hash_table_Block_ptr_6073___emplace_unique_Block_ptr_ref_Lambda_841 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    pub unsafe fn find_Block_ptr(this: *mut Self, __k: *const *mut Block) -> __hash_iterator_c822 {
        let bc: usize = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash: usize = (*Self::hash_function(this)).call(*__k);
            let chash: usize = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
            let mut nd =
                *__Cr_unique_ptr_a298_1a298::__Cr_op_index_usize_const_8e651(&raw const (*this).__bucket_list_, chash);
            if !nd.is_null() {
                nd = (*nd).__next_;
                while !nd.is_null()
                    && (__hash_node_base_9947::__hash(nd) == hash
                        || __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_9947::__hash(nd), bc) == chash)
                {
                    if __hash_node_base_9947::__hash(nd) == hash
                        && (*Self::key_eq(this)).__Cr_call_T_T_const_5f213(
                            *__hash_node::<*mut Block, *mut Block>::__get_value(__hash_node_base_9947::__upcast(nd)),
                            *__k,
                        )
                    {
                        return __hash_iterator_c822::new_T(nd);
                    }
                    nd = (*nd).__next_;
                }
            }
        }
        Self::end(this)
    }

    pub unsafe fn __erase_unique_Block_ptr(this: *mut Self, __k: *const *mut Block) -> usize {
        let i: __hash_iterator_c822 = Self::find_Block_ptr(this, __k);
        if __Cr_op_eq_T_T_1717d::<*mut Block, *mut Block>(i, Self::end(this)) {
            return 0;
        }
        Self::__Cr_erase_T_38d63(this, __hash_const_iterator_ed97::__Cr_new_T_f085d(i));
        1
    }
}

impl __hash_table_d3ae {
    #[inline]
    pub unsafe fn __emplace_unique_BuiltinPointerType(
        this: *mut Self,
        __args: *mut BuiltinPointerType,
    ) -> pair<__hash_iterator_ffa9, bool> {
        __try_key_extraction_4541(
            __hash_table_d3ae___emplace_unique_BuiltinPointerType_Lambda_792 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __hash_table_d3ae___emplace_unique_BuiltinPointerType_Lambda_841 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __deallocate_node___hash_node_BuiltinPointerType_void_ptr_ptr(
        this: *mut Self,
        __nd: *mut __hash_node<BuiltinPointerType, BuiltinPointerType>,
    ) {
        let alloc_: *mut allocator_9202 = Self::__node_alloc(this);
        allocator_traits::<allocator_9202>::destroy_BuiltinPointerType_0(
            *alloc_,
            __hash_node::<BuiltinPointerType, BuiltinPointerType>::__get_value(__nd),
        );
        __Cr___destroy_at_T_58_5bb27::<BuiltinPointerType, BuiltinPointerType>(__nd);
        allocator_traits::<allocator_9202>::__Cr_deallocate_T_T_usize_80f13(alloc_, __nd, 1);
    }

    #[inline]
    pub unsafe fn __deallocate_node_list___hash_node_base_889a_ptr(
        this: *mut Self,
        mut __np: *mut __hash_node_base_889a,
    ) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__deallocate_node___hash_node_BuiltinPointerType_void_ptr_ptr(
                this,
                __hash_node_base_889a::__upcast(__np),
            );
            __np = next;
        }
    }

    pub unsafe fn __Cr_dtor_66c5b(this: *mut Self) {
        Self::__deallocate_node_list___hash_node_base_889a_ptr(this, (*this).__first_node_.__next_);
        __Cr_unique_ptr_978a_9978a::__Cr_dtor_68471(&raw mut (*this).__bucket_list_);
    }

    pub unsafe fn __construct_node_hash_BuiltinPointerType(
        this: *mut Self,
        __hash: usize,
        __args: *mut BuiltinPointerType,
    ) -> __Cr_unique_ptr_c8ee_3c8ee {
        let na: *mut allocator_9202 = Self::__node_alloc(this);
        let mut h: __Cr_unique_ptr_c8ee_3c8ee = __Cr_unique_ptr_c8ee_3c8ee::new_T_T_176(
            allocator_traits::<allocator_9202>::__Cr_allocate_T_usize_3aed9(na, 1),
            __hash_node_destructor::<allocator_9202>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_b1c7(__Cr_unique_ptr_c8ee_3c8ee::op_deref(&raw const h), /* hash = */ __hash, *na, __args);
        (*__Cr_unique_ptr_c8ee_3c8ee::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __hash_table_UnionType_132e {
    #[inline]
    pub unsafe fn __emplace_unique_UnionType(
        this: *mut Self,
        __args: *mut UnionType,
    ) -> pair<__hash_iterator_0065, bool> {
        __try_key_extraction_UnionType_Lambda_83d8(
            __hash_table_UnionType_132e___emplace_unique_UnionType_Lambda_792 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __hash_table_UnionType_132e___emplace_unique_UnionType_Lambda_841 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __deallocate_node___hash_node_UnionType_void_ptr_ptr(
        this: *mut Self,
        __nd: *mut __hash_node<UnionType, UnionType>,
    ) {
        let alloc_: *mut allocator___hash_node_UnionType_void_ptr = Self::__node_alloc(this);
        allocator_traits::<allocator___hash_node_UnionType_void_ptr>::destroy_UnionType_0(
            *alloc_,
            __hash_node::<UnionType, UnionType>::__get_value(__nd),
        );
        __Cr___destroy_at_T_58_5bb27::<UnionType, UnionType>(__nd);
        allocator_traits::<allocator___hash_node_UnionType_void_ptr>::__Cr_deallocate_T_T_usize_80f13(alloc_, __nd, 1);
    }

    #[inline]
    pub unsafe fn __deallocate_node_list___hash_node_base_d60a_ptr(
        this: *mut Self,
        mut __np: *mut __hash_node_base_d60a,
    ) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__deallocate_node___hash_node_UnionType_void_ptr_ptr(this, __hash_node_base_d60a::__upcast(__np));
            __np = next;
        }
    }

    pub unsafe fn __Cr_dtor_de2f8(this: *mut Self) {
        Self::__deallocate_node_list___hash_node_base_d60a_ptr(this, (*this).__first_node_.__next_);
        __Cr_unique_ptr_cf93_9cf93::__Cr_dtor_68471(&raw mut (*this).__bucket_list_);
    }

    pub unsafe fn __construct_node_hash_UnionType(
        this: *mut Self,
        __hash: usize,
        __args: *mut UnionType,
    ) -> __Cr_unique_ptr_8f75_a8f75 {
        let na: *mut allocator___hash_node_UnionType_void_ptr = Self::__node_alloc(this);
        let mut h: __Cr_unique_ptr_8f75_a8f75 = __Cr_unique_ptr_8f75_a8f75::new_T_T_176(
            allocator_traits::<allocator___hash_node_UnionType_void_ptr>::__Cr_allocate_T_usize_3aed9(na, 1),
            __hash_node_destructor::<allocator___hash_node_UnionType_void_ptr>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_f0d1(__Cr_unique_ptr_8f75_a8f75::op_deref(&raw const h), /* hash = */ __hash, *na, __args);
        (*__Cr_unique_ptr_8f75_a8f75::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __hash_table_6a05___emplace_unique_const_ClassType_ptr_Lambda_792 {
    #[inline]
    pub unsafe fn call_ClassType_ptr_ref(
        this: *const Self,
        __key: *const *const ClassType,
        __args2: *mut *const ClassType,
    ) -> pair<__hash_iterator_b6d1, bool> {
        let hash: usize = (*__hash_table_6a05::hash_function((*this).this_)).call(*__key);
        let mut bc: usize = __hash_table_6a05::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_e817>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                nd = *__Cr_unique_ptr_2d5b_e2d5b::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_e817::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_e817::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_e817::__hash(nd) == hash
                            && (*__hash_table_6a05::key_eq((*this).this_)).__Cr_call_T_T_const_1419d(
                                *__hash_node::<*const ClassType, *const ClassType>::__get_value(
                                    __hash_node_base_e817::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h: unique_ptr_6e55 =
                    __hash_table_6a05::__Cr___construct_node_hash_usize_T_1855_950ad((*this).this_, hash, *__args2);
                let _h = rt::guard(&raw mut h);
                if (*__hash_table_6a05::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_6a05::max_load_factor((*this).this_)
                {
                    __hash_table_6a05::__Cr___rehash_unique_usize_df375(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_9e0d9(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_15235(
                                (*__hash_table_6a05::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_6a05::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_6a05::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *__Cr_unique_ptr_2d5b_e2d5b::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base_e817::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_6e55::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __hash_node_base_e817::__ptr(
                        unique_ptr_6e55::__Cr_get_const_01239(&raw const h) as *mut __hash_node_base_e817
                    );
                    // fix up __bucket_list_
                    *__Cr_unique_ptr_2d5b_e2d5b::__Cr_op_index_usize_const_8e651(
                        &raw const (*(*this).this_).__bucket_list_,
                        chash,
                    ) = pn;
                    if !(*unique_ptr_6e55::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_.is_null() {
                        *__Cr_unique_ptr_2d5b_e2d5b::__Cr_op_index_usize_const_8e651(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_50bfb(
                                __hash_node_base_e817::__hash(
                                    (*unique_ptr_6e55::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base_e817::__ptr(
                            unique_ptr_6e55::__Cr_get_const_01239(&raw const h) as *mut __hash_node_base_e817
                        );
                    }
                } else {
                    (*unique_ptr_6e55::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_6e55::__Cr_get_const_01239(&raw const h) as *mut __hash_node_base_e817;
                }
                nd = unique_ptr_6e55::release(&raw mut h) as *mut __hash_node_base_e817;
                // increment size
                let p_2 = __hash_table_6a05::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair::<__hash_iterator_b6d1, bool>::__Cr_new_T_T_155_a811d(__hash_iterator_b6d1::new_T(nd), inserted)
    }
}

impl __hash_table_const_Macro_ptr_58cf___emplace_unique_Macro_ptr_ref_Lambda_792 {
    #[inline]
    pub unsafe fn call_Macro_ptr_ref(
        this: *const Self,
        __key: *const *const Macro,
        __args2: *const *const Macro,
    ) -> pair<__hash_iterator_ee00, bool> {
        let hash: usize = (*__hash_table_const_Macro_ptr_58cf::hash_function((*this).this_)).call(*__key);
        let mut bc: usize = __hash_table_const_Macro_ptr_58cf::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_6e6e>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                nd = *unique_ptr_a39c::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_6e6e::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_6e6e::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_6e6e::__hash(nd) == hash
                            && (*__hash_table_const_Macro_ptr_58cf::key_eq((*this).this_)).__Cr_call_T_T_const_1419d(
                                *__hash_node::<*const Macro, *const Macro>::__get_value(
                                    __hash_node_base_6e6e::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h: unique_ptr_fa59 =
                    __hash_table_const_Macro_ptr_58cf::__Cr___construct_node_hash_usize_T_1855_950ad(
                        (*this).this_,
                        hash,
                        *__args2,
                    );
                let _h = rt::guard(&raw mut h);
                if (*__hash_table_const_Macro_ptr_58cf::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_const_Macro_ptr_58cf::max_load_factor((*this).this_)
                {
                    __hash_table_const_Macro_ptr_58cf::__Cr___rehash_unique_usize_df375(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_9e0d9(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_15235(
                                (*__hash_table_const_Macro_ptr_58cf::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_const_Macro_ptr_58cf::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_const_Macro_ptr_58cf::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_a39c::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base_6e6e::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_fa59::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __hash_node_base_6e6e::__ptr(
                        unique_ptr_fa59::__Cr_get_const_01239(&raw const h) as *mut __hash_node_base_6e6e
                    );
                    // fix up __bucket_list_
                    *unique_ptr_a39c::__Cr_op_index_usize_const_8e651(
                        &raw const (*(*this).this_).__bucket_list_,
                        chash,
                    ) = pn;
                    if !(*unique_ptr_fa59::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_a39c::__Cr_op_index_usize_const_8e651(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_50bfb(
                                __hash_node_base_6e6e::__hash(
                                    (*unique_ptr_fa59::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base_6e6e::__ptr(
                            unique_ptr_fa59::__Cr_get_const_01239(&raw const h) as *mut __hash_node_base_6e6e
                        );
                    }
                } else {
                    (*unique_ptr_fa59::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_fa59::__Cr_get_const_01239(&raw const h) as *mut __hash_node_base_6e6e;
                }
                nd = unique_ptr_fa59::release(&raw mut h) as *mut __hash_node_base_6e6e;
                // increment size
                let p_2 = __hash_table_const_Macro_ptr_58cf::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair::<__hash_iterator_ee00, bool>::__Cr_new_T_T_155_a811d(__hash_iterator_ee00::new_T(nd), inserted)
    }
}

impl __hash_table_adc8___emplace_unique_4f94_Lambda_792 {
    #[inline]
    pub unsafe fn call_ClassType_ptr_ref(
        this: *const Self,
        __key: *const *const ClassType,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const *const ClassType>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair_2054 {
        let hash: usize = (*__hash_table_adc8::hash_function((*this).this_)).__Cr_call_T_const_147dd(*__key);
        let mut bc: usize = __hash_table_adc8::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut __hash_node_2dd3>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                nd = *unique_ptr_c88e::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut __hash_node_2dd3>::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_50bfb(
                                __hash_node_base::<*mut __hash_node_2dd3>::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut __hash_node_2dd3>::__hash(nd) == hash
                            && (*__hash_table_adc8::key_eq((*this).this_)).__Cr_call_T_T_const_de733(
                                *__hash_node_2dd3::__get_value(__hash_node_base::<*mut __hash_node_2dd3>::__upcast(nd)),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h: unique_ptr_c752 = __hash_table_adc8::__construct_node_hash_1723(
                    (*this).this_,
                    hash,
                    *__args2,
                    *__args2_3,
                    *__args2_4,
                );
                let _h = rt::guard(&raw mut h);
                if (*__hash_table_adc8::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_adc8::max_load_factor((*this).this_)
                {
                    __hash_table_adc8::__Cr___rehash_unique_usize_df375(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_9e0d9(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_15235(
                                (*__hash_table_adc8::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_adc8::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_adc8::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_c88e::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node_2dd3>::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_c752::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __hash_node_base::<*mut __hash_node_2dd3>::__ptr(
                        unique_ptr_c752::__Cr_get_const_01239(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node_2dd3>,
                    );
                    // fix up __bucket_list_
                    *unique_ptr_c88e::__Cr_op_index_usize_const_8e651(
                        &raw const (*(*this).this_).__bucket_list_,
                        chash,
                    ) = pn;
                    if !(*unique_ptr_c752::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_c88e::__Cr_op_index_usize_const_8e651(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_50bfb(
                                __hash_node_base::<*mut __hash_node_2dd3>::__hash(
                                    (*unique_ptr_c752::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut __hash_node_2dd3>::__ptr(unique_ptr_c752::__Cr_get_const_01239(
                            &raw const h,
                        )
                            as *mut __hash_node_base<*mut __hash_node_2dd3>);
                    }
                } else {
                    (*unique_ptr_c752::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_c752::__Cr_get_const_01239(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node_2dd3>;
                }
                nd = unique_ptr_c752::release(&raw mut h) as *mut __hash_node_base<*mut __hash_node_2dd3>;
                // increment size
                let p_2 = __hash_table_adc8::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_2054::__Cr_new_T_T_155_a811d(__hash_iterator::<*mut __hash_node_2dd3>::new_T(nd), inserted)
    }
}

impl __hash_table_9e14___emplace_unique_1449_Lambda_792 {
    #[inline]
    pub unsafe fn __Cr_call_Expression_ptr_ref_piecewise_construct_t_ref_tu_b0bad(
        this: *const Self,
        __key: *const *const Expression,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*mut *const Expression>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair_d765 {
        let hash: usize = (*__hash_table_9e14::hash_function((*this).this_)).__Cr_call_T_const_147dd(*__key);
        let mut bc: usize = __hash_table_9e14::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut __hash_node_f7c6>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                nd = *unique_ptr_3f40::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut __hash_node_f7c6>::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_50bfb(
                                __hash_node_base::<*mut __hash_node_f7c6>::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut __hash_node_f7c6>::__hash(nd) == hash
                            && (*__hash_table_9e14::key_eq((*this).this_)).__Cr_call_T_T_const_de733(
                                *__hash_node_f7c6::__get_value(__hash_node_base::<*mut __hash_node_f7c6>::__upcast(nd)),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h: unique_ptr_a644 = __hash_table_9e14::__construct_node_hash_3a4f(
                    (*this).this_,
                    hash,
                    *__args2,
                    *__args2_3,
                    *__args2_4,
                );
                let _h = rt::guard(&raw mut h);
                if (*__hash_table_9e14::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_9e14::max_load_factor((*this).this_)
                {
                    __hash_table_9e14::__Cr___rehash_unique_usize_df375(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_9e0d9(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_15235(
                                (*__hash_table_9e14::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_9e14::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_9e14::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_3f40::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node_f7c6>::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_a644::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __hash_node_base::<*mut __hash_node_f7c6>::__ptr(
                        unique_ptr_a644::__Cr_get_const_01239(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node_f7c6>,
                    );
                    // fix up __bucket_list_
                    *unique_ptr_3f40::__Cr_op_index_usize_const_8e651(
                        &raw const (*(*this).this_).__bucket_list_,
                        chash,
                    ) = pn;
                    if !(*unique_ptr_a644::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_3f40::__Cr_op_index_usize_const_8e651(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_50bfb(
                                __hash_node_base::<*mut __hash_node_f7c6>::__hash(
                                    (*unique_ptr_a644::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut __hash_node_f7c6>::__ptr(unique_ptr_a644::__Cr_get_const_01239(
                            &raw const h,
                        )
                            as *mut __hash_node_base<*mut __hash_node_f7c6>);
                    }
                } else {
                    (*unique_ptr_a644::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_a644::__Cr_get_const_01239(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node_f7c6>;
                }
                nd = unique_ptr_a644::release(&raw mut h) as *mut __hash_node_base<*mut __hash_node_f7c6>;
                // increment size
                let p_2 = __hash_table_9e14::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_d765::__Cr_new_T_T_155_a811d(__hash_iterator::<*mut __hash_node_f7c6>::new_T(nd), inserted)
    }
}

impl __hash_table_9e14___emplace_unique_038b_Lambda_792 {
    #[inline]
    pub unsafe fn __Cr_call_Expression_ptr_ref_piecewise_construct_t_ref_tu_3d01b(
        this: *const Self,
        __key: *const *const Expression,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const *const Expression>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair_d765 {
        let hash: usize = (*__hash_table_9e14::hash_function((*this).this_)).__Cr_call_T_const_147dd(*__key);
        let mut bc: usize = __hash_table_9e14::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut __hash_node_f7c6>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                nd = *unique_ptr_3f40::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut __hash_node_f7c6>::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_50bfb(
                                __hash_node_base::<*mut __hash_node_f7c6>::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut __hash_node_f7c6>::__hash(nd) == hash
                            && (*__hash_table_9e14::key_eq((*this).this_)).__Cr_call_T_T_const_de733(
                                *__hash_node_f7c6::__get_value(__hash_node_base::<*mut __hash_node_f7c6>::__upcast(nd)),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h: unique_ptr_a644 = __hash_table_9e14::__construct_node_hash_e329(
                    (*this).this_,
                    hash,
                    *__args2,
                    *__args2_3,
                    *__args2_4,
                );
                let _h = rt::guard(&raw mut h);
                if (*__hash_table_9e14::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_9e14::max_load_factor((*this).this_)
                {
                    __hash_table_9e14::__Cr___rehash_unique_usize_df375(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_9e0d9(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_15235(
                                (*__hash_table_9e14::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_9e14::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_9e14::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_3f40::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node_f7c6>::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_a644::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __hash_node_base::<*mut __hash_node_f7c6>::__ptr(
                        unique_ptr_a644::__Cr_get_const_01239(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node_f7c6>,
                    );
                    // fix up __bucket_list_
                    *unique_ptr_3f40::__Cr_op_index_usize_const_8e651(
                        &raw const (*(*this).this_).__bucket_list_,
                        chash,
                    ) = pn;
                    if !(*unique_ptr_a644::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_3f40::__Cr_op_index_usize_const_8e651(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_50bfb(
                                __hash_node_base::<*mut __hash_node_f7c6>::__hash(
                                    (*unique_ptr_a644::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut __hash_node_f7c6>::__ptr(unique_ptr_a644::__Cr_get_const_01239(
                            &raw const h,
                        )
                            as *mut __hash_node_base<*mut __hash_node_f7c6>);
                    }
                } else {
                    (*unique_ptr_a644::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_a644::__Cr_get_const_01239(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node_f7c6>;
                }
                nd = unique_ptr_a644::release(&raw mut h) as *mut __hash_node_base<*mut __hash_node_f7c6>;
                // increment size
                let p_2 = __hash_table_9e14::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_d765::__Cr_new_T_T_155_a811d(__hash_iterator::<*mut __hash_node_f7c6>::new_T(nd), inserted)
    }
}

impl __hash_table_29a1___emplace_unique_e4f5_Lambda_792 {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_piecewise_construct_t_ref_tuple_stri_86765(
        this: *const Self,
        __key: *const string,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*mut string>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair_35fc {
        let hash: usize = (*__hash_table_29a1::hash_function((*this).this_)).call_string_ref(__key);
        let mut bc: usize = __hash_table_29a1::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut __hash_node_0dda>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                nd = *__Cr_unique_ptr_6821_16821::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut __hash_node_0dda>::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_50bfb(
                                __hash_node_base::<*mut __hash_node_0dda>::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut __hash_node_0dda>::__hash(nd) == hash
                            && (*__hash_table_29a1::key_eq((*this).this_)).call_string_ref(
                                __hash_node_0dda::__get_value(__hash_node_base::<*mut __hash_node_0dda>::__upcast(nd)),
                                __key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h: __Cr_unique_ptr_1e5d_31e5d =
                    __hash_table_29a1::__construct_node_hash_39ef((*this).this_, hash, __args2, __args2_3, __args2_4);
                let _h = rt::guard(&raw mut h);
                if (*__hash_table_29a1::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_29a1::max_load_factor((*this).this_)
                {
                    __hash_table_29a1::__Cr___rehash_unique_usize_df375(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_9e0d9(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_15235(
                                (*__hash_table_29a1::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_29a1::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_29a1::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *__Cr_unique_ptr_6821_16821::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node_0dda>::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*__Cr_unique_ptr_1e5d_31e5d::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __hash_node_base::<*mut __hash_node_0dda>::__ptr(
                        __Cr_unique_ptr_1e5d_31e5d::__Cr_get_const_01239(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node_0dda>,
                    );
                    // fix up __bucket_list_
                    *__Cr_unique_ptr_6821_16821::__Cr_op_index_usize_const_8e651(
                        &raw const (*(*this).this_).__bucket_list_,
                        chash,
                    ) = pn;
                    if !(*__Cr_unique_ptr_1e5d_31e5d::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_.is_null() {
                        *__Cr_unique_ptr_6821_16821::__Cr_op_index_usize_const_8e651(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_50bfb(
                                __hash_node_base::<*mut __hash_node_0dda>::__hash(
                                    (*__Cr_unique_ptr_1e5d_31e5d::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut __hash_node_0dda>::__ptr(
                            __Cr_unique_ptr_1e5d_31e5d::__Cr_get_const_01239(&raw const h)
                                as *mut __hash_node_base<*mut __hash_node_0dda>,
                        );
                    }
                } else {
                    (*__Cr_unique_ptr_1e5d_31e5d::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __Cr_unique_ptr_1e5d_31e5d::__Cr_get_const_01239(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node_0dda>;
                }
                nd = __Cr_unique_ptr_1e5d_31e5d::release(&raw mut h) as *mut __hash_node_base<*mut __hash_node_0dda>;
                // increment size
                let p_1 = __hash_table_29a1::size((*this).this_);
                *p_1 = (*p_1).wrapping_add(1);
                inserted = true;
            }
        }
        pair_35fc::__Cr_new_T_T_155_a811d(__hash_iterator::<*mut __hash_node_0dda>::new_T(nd), inserted)
    }
}

impl __hash_table_67aa___emplace_unique_pair_const_string_string_ref_Lambda_792 {
    #[inline]
    pub unsafe fn call_string_ref_pair_const_string_string_ref_const(
        this: *const Self,
        __key: *const string,
        __args2: *const pair<string, string>,
    ) -> pair_9d8a {
        let hash: usize = (*__hash_table_67aa::hash_function((*this).this_)).call_string_ref(__key);
        let mut bc: usize = __hash_table_67aa::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut __hash_node_459f>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                nd = *unique_ptr_d3c8::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut __hash_node_459f>::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_50bfb(
                                __hash_node_base::<*mut __hash_node_459f>::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut __hash_node_459f>::__hash(nd) == hash
                            && (*__hash_table_67aa::key_eq((*this).this_)).call_string_ref(
                                __hash_node_459f::__get_value(__hash_node_base::<*mut __hash_node_459f>::__upcast(nd)),
                                __key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h: unique_ptr_2c64 =
                    __hash_table_67aa::__construct_node_hash_pair_const_string_string_ref((*this).this_, hash, __args2);
                let _h = rt::guard(&raw mut h);
                if (*__hash_table_67aa::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_67aa::max_load_factor((*this).this_)
                {
                    __hash_table_67aa::__Cr___rehash_unique_usize_df375(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_9e0d9(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_15235(
                                (*__hash_table_67aa::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_67aa::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_67aa::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_d3c8::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node_459f>::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_2c64::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __hash_node_base::<*mut __hash_node_459f>::__ptr(
                        unique_ptr_2c64::__Cr_get_const_01239(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node_459f>,
                    );
                    // fix up __bucket_list_
                    *unique_ptr_d3c8::__Cr_op_index_usize_const_8e651(
                        &raw const (*(*this).this_).__bucket_list_,
                        chash,
                    ) = pn;
                    if !(*unique_ptr_2c64::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_d3c8::__Cr_op_index_usize_const_8e651(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_50bfb(
                                __hash_node_base::<*mut __hash_node_459f>::__hash(
                                    (*unique_ptr_2c64::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut __hash_node_459f>::__ptr(unique_ptr_2c64::__Cr_get_const_01239(
                            &raw const h,
                        )
                            as *mut __hash_node_base<*mut __hash_node_459f>);
                    }
                } else {
                    (*unique_ptr_2c64::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_2c64::__Cr_get_const_01239(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node_459f>;
                }
                nd = unique_ptr_2c64::release(&raw mut h) as *mut __hash_node_base<*mut __hash_node_459f>;
                // increment size
                let p_1 = __hash_table_67aa::size((*this).this_);
                *p_1 = (*p_1).wrapping_add(1);
                inserted = true;
            }
        }
        pair_9d8a::__Cr_new_T_T_155_a811d(__hash_iterator::<*mut __hash_node_459f>::new_T(nd), inserted)
    }
}

impl __hash_table_46de___emplace_unique_39e7_Lambda_792 {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_piecewise_construct_t_ref_tuple_stri_77da6(
        this: *const Self,
        __key: *const string,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const string>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair_4b48 {
        let hash: usize = (*__hash_table_46de::hash_function((*this).this_)).call_string_ref(__key);
        let mut bc: usize = __hash_table_46de::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut __hash_node_d4ca>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                nd = *__Cr_unique_ptr_1e64_b1e64::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut __hash_node_d4ca>::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_50bfb(
                                __hash_node_base::<*mut __hash_node_d4ca>::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut __hash_node_d4ca>::__hash(nd) == hash
                            && (*__hash_table_46de::key_eq((*this).this_)).call_string_ref(
                                __hash_node_d4ca::__get_value(__hash_node_base::<*mut __hash_node_d4ca>::__upcast(nd)),
                                __key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h: unique_ptr_2438 =
                    __hash_table_46de::__construct_node_hash_b3b4((*this).this_, hash, __args2, __args2_3, __args2_4);
                let _h = rt::guard(&raw mut h);
                if (*__hash_table_46de::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_46de::max_load_factor((*this).this_)
                {
                    __hash_table_46de::__Cr___rehash_unique_usize_df375(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_9e0d9(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_15235(
                                (*__hash_table_46de::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_46de::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_46de::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *__Cr_unique_ptr_1e64_b1e64::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node_d4ca>::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_2438::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __hash_node_base::<*mut __hash_node_d4ca>::__ptr(
                        unique_ptr_2438::__Cr_get_const_01239(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node_d4ca>,
                    );
                    // fix up __bucket_list_
                    *__Cr_unique_ptr_1e64_b1e64::__Cr_op_index_usize_const_8e651(
                        &raw const (*(*this).this_).__bucket_list_,
                        chash,
                    ) = pn;
                    if !(*unique_ptr_2438::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_.is_null() {
                        *__Cr_unique_ptr_1e64_b1e64::__Cr_op_index_usize_const_8e651(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_50bfb(
                                __hash_node_base::<*mut __hash_node_d4ca>::__hash(
                                    (*unique_ptr_2438::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut __hash_node_d4ca>::__ptr(unique_ptr_2438::__Cr_get_const_01239(
                            &raw const h,
                        )
                            as *mut __hash_node_base<*mut __hash_node_d4ca>);
                    }
                } else {
                    (*unique_ptr_2438::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_2438::__Cr_get_const_01239(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node_d4ca>;
                }
                nd = unique_ptr_2438::release(&raw mut h) as *mut __hash_node_base<*mut __hash_node_d4ca>;
                // increment size
                let p_1 = __hash_table_46de::size((*this).this_);
                *p_1 = (*p_1).wrapping_add(1);
                inserted = true;
            }
        }
        pair_4b48::__Cr_new_T_T_155_a811d(__hash_iterator::<*mut __hash_node_d4ca>::new_T(nd), inserted)
    }
}

impl __hash_table_9907___emplace_unique_43a4_Lambda_792 {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_piecewise_construct_t_ref_tuple_stri_a1e06(
        this: *const Self,
        __key: *const string,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const string>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair_d049 {
        let hash: usize = (*__hash_table_9907::hash_function((*this).this_)).call_string_ref(__key);
        let mut bc: usize = __hash_table_9907::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut __hash_node_5ff8>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                nd = *unique_ptr_ff13::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut __hash_node_5ff8>::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_50bfb(
                                __hash_node_base::<*mut __hash_node_5ff8>::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut __hash_node_5ff8>::__hash(nd) == hash
                            && (*__hash_table_9907::key_eq((*this).this_)).call_string_ref(
                                __hash_node_5ff8::__get_value(__hash_node_base::<*mut __hash_node_5ff8>::__upcast(nd)),
                                __key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h: unique_ptr_297a =
                    __hash_table_9907::__construct_node_hash_ab28((*this).this_, hash, __args2, __args2_3, __args2_4);
                let _h = rt::guard(&raw mut h);
                if (*__hash_table_9907::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_9907::max_load_factor((*this).this_)
                {
                    __hash_table_9907::__Cr___rehash_unique_usize_df375(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_9e0d9(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_15235(
                                (*__hash_table_9907::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_9907::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_9907::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_ff13::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node_5ff8>::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_297a::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __hash_node_base::<*mut __hash_node_5ff8>::__ptr(
                        unique_ptr_297a::__Cr_get_const_01239(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node_5ff8>,
                    );
                    // fix up __bucket_list_
                    *unique_ptr_ff13::__Cr_op_index_usize_const_8e651(
                        &raw const (*(*this).this_).__bucket_list_,
                        chash,
                    ) = pn;
                    if !(*unique_ptr_297a::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_ff13::__Cr_op_index_usize_const_8e651(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_50bfb(
                                __hash_node_base::<*mut __hash_node_5ff8>::__hash(
                                    (*unique_ptr_297a::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut __hash_node_5ff8>::__ptr(unique_ptr_297a::__Cr_get_const_01239(
                            &raw const h,
                        )
                            as *mut __hash_node_base<*mut __hash_node_5ff8>);
                    }
                } else {
                    (*unique_ptr_297a::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_297a::__Cr_get_const_01239(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node_5ff8>;
                }
                nd = unique_ptr_297a::release(&raw mut h) as *mut __hash_node_base<*mut __hash_node_5ff8>;
                // increment size
                let p_1 = __hash_table_9907::size((*this).this_);
                *p_1 = (*p_1).wrapping_add(1);
                inserted = true;
            }
        }
        pair_d049::__Cr_new_T_T_155_a811d(__hash_iterator::<*mut __hash_node_5ff8>::new_T(nd), inserted)
    }
}

impl __hash_table_5868___emplace_unique_c034_Lambda_792 {
    #[inline]
    pub unsafe fn __Cr_call_vector_const_Type_ptr_ref_piecewise_construct_t_469fc(
        this: *const Self,
        __key: *const vector_const_Type_ptr,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const vector_const_Type_ptr>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair_d459 {
        let hash: usize = (*__hash_table_5868::hash_function((*this).this_)).call_vector_const_Type_ptr_ref(__key);
        let mut bc: usize = __hash_table_5868::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut __hash_node_57fd>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                nd = *__Cr_unique_ptr_2209_42209::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut __hash_node_57fd>::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_50bfb(
                                __hash_node_base::<*mut __hash_node_57fd>::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut __hash_node_57fd>::__hash(nd) == hash
                            && (*__hash_table_5868::key_eq((*this).this_)).call_vector_const_Type_ptr_ref(
                                __hash_node_57fd::__get_value(__hash_node_base::<*mut __hash_node_57fd>::__upcast(nd)),
                                __key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h: unique_ptr_5458 =
                    __hash_table_5868::__construct_node_hash_ce2a((*this).this_, hash, __args2, __args2_3, __args2_4);
                let _h = rt::guard(&raw mut h);
                if (*__hash_table_5868::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_5868::max_load_factor((*this).this_)
                {
                    __hash_table_5868::__Cr___rehash_unique_usize_df375(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_9e0d9(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_15235(
                                (*__hash_table_5868::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_5868::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_5868::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *__Cr_unique_ptr_2209_42209::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node_57fd>::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_5458::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __hash_node_base::<*mut __hash_node_57fd>::__ptr(
                        unique_ptr_5458::__Cr_get_const_01239(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node_57fd>,
                    );
                    // fix up __bucket_list_
                    *__Cr_unique_ptr_2209_42209::__Cr_op_index_usize_const_8e651(
                        &raw const (*(*this).this_).__bucket_list_,
                        chash,
                    ) = pn;
                    if !(*unique_ptr_5458::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_.is_null() {
                        *__Cr_unique_ptr_2209_42209::__Cr_op_index_usize_const_8e651(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_50bfb(
                                __hash_node_base::<*mut __hash_node_57fd>::__hash(
                                    (*unique_ptr_5458::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut __hash_node_57fd>::__ptr(unique_ptr_5458::__Cr_get_const_01239(
                            &raw const h,
                        )
                            as *mut __hash_node_base<*mut __hash_node_57fd>);
                    }
                } else {
                    (*unique_ptr_5458::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_5458::__Cr_get_const_01239(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node_57fd>;
                }
                nd = unique_ptr_5458::release(&raw mut h) as *mut __hash_node_base<*mut __hash_node_57fd>;
                // increment size
                let p_1 = __hash_table_5868::size((*this).this_);
                *p_1 = (*p_1).wrapping_add(1);
                inserted = true;
            }
        }
        pair_d459::__Cr_new_T_T_155_a811d(__hash_iterator::<*mut __hash_node_57fd>::new_T(nd), inserted)
    }
}

impl __hash_table_251f___emplace_unique_b820_Lambda_792 {
    #[inline]
    pub unsafe fn __Cr_call_vector_const_Type_ptr_ref_piecewise_construct_t_a1aad(
        this: *const Self,
        __key: *const vector_const_Type_ptr,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const vector_const_Type_ptr>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair_2246 {
        let hash: usize = (*__hash_table_251f::hash_function((*this).this_)).call_vector_const_Type_ptr_ref(__key);
        let mut bc: usize = __hash_table_251f::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut __hash_node_0906>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                nd = *unique_ptr_8d79::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut __hash_node_0906>::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_50bfb(
                                __hash_node_base::<*mut __hash_node_0906>::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut __hash_node_0906>::__hash(nd) == hash
                            && (*__hash_table_251f::key_eq((*this).this_)).call_vector_const_Type_ptr_ref(
                                __hash_node_0906::__get_value(__hash_node_base::<*mut __hash_node_0906>::__upcast(nd)),
                                __key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h: unique_ptr_48ba =
                    __hash_table_251f::__construct_node_hash_2d50((*this).this_, hash, __args2, __args2_3, __args2_4);
                let _h = rt::guard(&raw mut h);
                if (*__hash_table_251f::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_251f::max_load_factor((*this).this_)
                {
                    __hash_table_251f::__Cr___rehash_unique_usize_df375(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_9e0d9(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_15235(
                                (*__hash_table_251f::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_251f::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_251f::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_8d79::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node_0906>::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_48ba::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __hash_node_base::<*mut __hash_node_0906>::__ptr(
                        unique_ptr_48ba::__Cr_get_const_01239(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node_0906>,
                    );
                    // fix up __bucket_list_
                    *unique_ptr_8d79::__Cr_op_index_usize_const_8e651(
                        &raw const (*(*this).this_).__bucket_list_,
                        chash,
                    ) = pn;
                    if !(*unique_ptr_48ba::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_8d79::__Cr_op_index_usize_const_8e651(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_50bfb(
                                __hash_node_base::<*mut __hash_node_0906>::__hash(
                                    (*unique_ptr_48ba::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut __hash_node_0906>::__ptr(unique_ptr_48ba::__Cr_get_const_01239(
                            &raw const h,
                        )
                            as *mut __hash_node_base<*mut __hash_node_0906>);
                    }
                } else {
                    (*unique_ptr_48ba::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_48ba::__Cr_get_const_01239(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node_0906>;
                }
                nd = unique_ptr_48ba::release(&raw mut h) as *mut __hash_node_base<*mut __hash_node_0906>;
                // increment size
                let p_1 = __hash_table_251f::size((*this).this_);
                *p_1 = (*p_1).wrapping_add(1);
                inserted = true;
            }
        }
        pair_2246::__Cr_new_T_T_155_a811d(__hash_iterator::<*mut __hash_node_0906>::new_T(nd), inserted)
    }
}

impl __hash_table_c4d3___emplace_unique_pair_usize_usize_Lambda_792 {
    #[inline]
    pub unsafe fn call_usize_ref_pair_usize_usize_ref_const(
        this: *const Self,
        __key: *const usize,
        __args2: *mut pair<usize, usize>,
    ) -> pair_e9ac {
        let hash: usize = (*__hash_table_c4d3::hash_function((*this).this_)).__Cr_call_usize_ref_const_0a9e7(*__key);
        let mut bc: usize = __hash_table_c4d3::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut __hash_node_9506>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                nd = *unique_ptr_4f2c::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut __hash_node_9506>::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_50bfb(
                                __hash_node_base::<*mut __hash_node_9506>::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut __hash_node_9506>::__hash(nd) == hash
                            && (*__hash_table_c4d3::key_eq((*this).this_)).__Cr_call_T_usize_ref_const_a3099(
                                *__hash_node_9506::__get_value(__hash_node_base::<*mut __hash_node_9506>::__upcast(nd)),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h: unique_ptr_ab0b =
                    __hash_table_c4d3::__Cr___construct_node_hash_usize_T_1855_25f09((*this).this_, hash, *__args2);
                let _h = rt::guard(&raw mut h);
                if (*__hash_table_c4d3::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_c4d3::max_load_factor((*this).this_)
                {
                    __hash_table_c4d3::__Cr___rehash_unique_usize_df375(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_9e0d9(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_15235(
                                (*__hash_table_c4d3::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_c4d3::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_c4d3::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_4f2c::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node_9506>::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_ab0b::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __hash_node_base::<*mut __hash_node_9506>::__ptr(
                        unique_ptr_ab0b::__Cr_get_const_01239(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node_9506>,
                    );
                    // fix up __bucket_list_
                    *unique_ptr_4f2c::__Cr_op_index_usize_const_8e651(
                        &raw const (*(*this).this_).__bucket_list_,
                        chash,
                    ) = pn;
                    if !(*unique_ptr_ab0b::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_4f2c::__Cr_op_index_usize_const_8e651(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_50bfb(
                                __hash_node_base::<*mut __hash_node_9506>::__hash(
                                    (*unique_ptr_ab0b::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut __hash_node_9506>::__ptr(unique_ptr_ab0b::__Cr_get_const_01239(
                            &raw const h,
                        )
                            as *mut __hash_node_base<*mut __hash_node_9506>);
                    }
                } else {
                    (*unique_ptr_ab0b::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_ab0b::__Cr_get_const_01239(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node_9506>;
                }
                nd = unique_ptr_ab0b::release(&raw mut h) as *mut __hash_node_base<*mut __hash_node_9506>;
                // increment size
                let p_2 = __hash_table_c4d3::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_e9ac::__Cr_new_T_T_155_a811d(__hash_iterator::<*mut __hash_node_9506>::new_T(nd), inserted)
    }
}

impl __hash_table_4eec___emplace_unique_pair_Callable_ptr_usize_Lambda_792 {
    #[inline]
    pub unsafe fn call_Callable_ptr_ref(
        this: *const Self,
        __key: *const *mut Callable,
        __args2: *mut pair<*mut Callable, usize>,
    ) -> pair_00ca {
        let hash: usize = (*__hash_table_4eec::hash_function((*this).this_)).__Cr_call_T_const_147dd(*__key);
        let mut bc: usize = __hash_table_4eec::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut __hash_node_30c1>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                nd = *unique_ptr_19e2::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut __hash_node_30c1>::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_50bfb(
                                __hash_node_base::<*mut __hash_node_30c1>::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut __hash_node_30c1>::__hash(nd) == hash
                            && (*__hash_table_4eec::key_eq((*this).this_)).__Cr_call_T_T_const_84e71(
                                *__hash_node_30c1::__get_value(__hash_node_base::<*mut __hash_node_30c1>::__upcast(nd)),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h: unique_ptr_479e =
                    __hash_table_4eec::__Cr___construct_node_hash_usize_T_1855_25f09((*this).this_, hash, *__args2);
                let _h = rt::guard(&raw mut h);
                if (*__hash_table_4eec::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_4eec::max_load_factor((*this).this_)
                {
                    __hash_table_4eec::__Cr___rehash_unique_usize_df375(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_9e0d9(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_15235(
                                (*__hash_table_4eec::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_4eec::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_4eec::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_19e2::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node_30c1>::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_479e::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __hash_node_base::<*mut __hash_node_30c1>::__ptr(
                        unique_ptr_479e::__Cr_get_const_01239(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node_30c1>,
                    );
                    // fix up __bucket_list_
                    *unique_ptr_19e2::__Cr_op_index_usize_const_8e651(
                        &raw const (*(*this).this_).__bucket_list_,
                        chash,
                    ) = pn;
                    if !(*unique_ptr_479e::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_19e2::__Cr_op_index_usize_const_8e651(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_50bfb(
                                __hash_node_base::<*mut __hash_node_30c1>::__hash(
                                    (*unique_ptr_479e::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut __hash_node_30c1>::__ptr(unique_ptr_479e::__Cr_get_const_01239(
                            &raw const h,
                        )
                            as *mut __hash_node_base<*mut __hash_node_30c1>);
                    }
                } else {
                    (*unique_ptr_479e::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_479e::__Cr_get_const_01239(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node_30c1>;
                }
                nd = unique_ptr_479e::release(&raw mut h) as *mut __hash_node_base<*mut __hash_node_30c1>;
                // increment size
                let p_2 = __hash_table_4eec::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_00ca::__Cr_new_T_T_155_a811d(__hash_iterator::<*mut __hash_node_30c1>::new_T(nd), inserted)
    }
}

impl __hash_table_string_e946___emplace_unique_string_ref_Lambda_792 {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_string_ref_const_e54ba(
        this: *const Self,
        __key: *const string,
        __args2: *const string,
    ) -> pair<__hash_iterator___hash_node_string_void_ptr_ptr, bool> {
        let hash: usize = (*(__hash_table_string_e946::hash_function((*this).this_)
            as *const __string_hash_i8_allocator_i8))
            .call(__key);
        let mut bc: usize = __hash_table_string_e946::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base___hash_node_string_void_ptr_ptr>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                nd = *unique_ptr_f517::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base___hash_node_string_void_ptr_ptr::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_50bfb(
                                __hash_node_base___hash_node_string_void_ptr_ptr::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base___hash_node_string_void_ptr_ptr::__hash(nd) == hash
                            && (*__hash_table_string_e946::key_eq((*this).this_)).call_string_ref(
                                __hash_node::<string, string>::__get_value(
                                    __hash_node_base___hash_node_string_void_ptr_ptr::__upcast(nd),
                                ),
                                __key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h: unique_ptr_3daf =
                    __hash_table_string_e946::__Cr___construct_node_hash_string_ref_usize_string_ref_1855_b6c98(
                        (*this).this_,
                        hash,
                        __args2,
                    );
                let _h = rt::guard(&raw mut h);
                if (*__hash_table_string_e946::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_string_e946::max_load_factor((*this).this_)
                {
                    __hash_table_string_e946::__Cr___rehash_unique_usize_df375(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_9e0d9(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_15235(
                                (*__hash_table_string_e946::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_string_e946::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_string_e946::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_f517::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base___hash_node_string_void_ptr_ptr::__ptr(
                        &raw mut (*(*this).this_).__first_node_,
                    );
                    (*unique_ptr_3daf::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __hash_node_base___hash_node_string_void_ptr_ptr::__ptr(
                        unique_ptr_3daf::__Cr_get_const_01239(&raw const h)
                            as *mut __hash_node_base___hash_node_string_void_ptr_ptr,
                    );
                    // fix up __bucket_list_
                    *unique_ptr_f517::__Cr_op_index_usize_const_8e651(
                        &raw const (*(*this).this_).__bucket_list_,
                        chash,
                    ) = pn;
                    if !(*unique_ptr_3daf::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_f517::__Cr_op_index_usize_const_8e651(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_50bfb(
                                __hash_node_base___hash_node_string_void_ptr_ptr::__hash(
                                    (*unique_ptr_3daf::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base___hash_node_string_void_ptr_ptr::__ptr(
                            unique_ptr_3daf::__Cr_get_const_01239(&raw const h)
                                as *mut __hash_node_base___hash_node_string_void_ptr_ptr,
                        );
                    }
                } else {
                    (*unique_ptr_3daf::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_3daf::__Cr_get_const_01239(&raw const h)
                        as *mut __hash_node_base___hash_node_string_void_ptr_ptr;
                }
                nd = unique_ptr_3daf::release(&raw mut h) as *mut __hash_node_base___hash_node_string_void_ptr_ptr;
                // increment size
                let p_1 = __hash_table_string_e946::size((*this).this_);
                *p_1 = (*p_1).wrapping_add(1);
                inserted = true;
            }
        }
        pair::<__hash_iterator___hash_node_string_void_ptr_ptr, bool>::__Cr_new_T_T_155_a811d(
            __hash_iterator___hash_node_string_void_ptr_ptr::new_T(nd),
            inserted,
        )
    }
}

impl __hash_table_Block_ptr_6073___emplace_unique_Block_ptr_ref_Lambda_792 {
    #[inline]
    pub unsafe fn call_Block_ptr_ref_Block_ptr_ref_const(
        this: *const Self,
        __key: *const *mut Block,
        __args2: *const *mut Block,
    ) -> pair<__hash_iterator_c822, bool> {
        let hash: usize = (*__hash_table_Block_ptr_6073::hash_function((*this).this_)).call(*__key);
        let mut bc: usize = __hash_table_Block_ptr_6073::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_9947>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                nd = *__Cr_unique_ptr_a298_1a298::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_9947::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_9947::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_9947::__hash(nd) == hash
                            && (*__hash_table_Block_ptr_6073::key_eq((*this).this_)).__Cr_call_T_T_const_5f213(
                                *__hash_node::<*mut Block, *mut Block>::__get_value(__hash_node_base_9947::__upcast(
                                    nd,
                                )),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h: unique_ptr_e2be = __hash_table_Block_ptr_6073::__Cr___construct_node_hash_usize_T_1855_950ad(
                    (*this).this_,
                    hash,
                    *__args2,
                );
                let _h = rt::guard(&raw mut h);
                if (*__hash_table_Block_ptr_6073::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_Block_ptr_6073::max_load_factor((*this).this_)
                {
                    __hash_table_Block_ptr_6073::__Cr___rehash_unique_usize_df375(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_9e0d9(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_15235(
                                (*__hash_table_Block_ptr_6073::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_Block_ptr_6073::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_Block_ptr_6073::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *__Cr_unique_ptr_a298_1a298::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base_9947::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_e2be::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __hash_node_base_9947::__ptr(
                        unique_ptr_e2be::__Cr_get_const_01239(&raw const h) as *mut __hash_node_base_9947
                    );
                    // fix up __bucket_list_
                    *__Cr_unique_ptr_a298_1a298::__Cr_op_index_usize_const_8e651(
                        &raw const (*(*this).this_).__bucket_list_,
                        chash,
                    ) = pn;
                    if !(*unique_ptr_e2be::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_.is_null() {
                        *__Cr_unique_ptr_a298_1a298::__Cr_op_index_usize_const_8e651(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_50bfb(
                                __hash_node_base_9947::__hash(
                                    (*unique_ptr_e2be::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base_9947::__ptr(
                            unique_ptr_e2be::__Cr_get_const_01239(&raw const h) as *mut __hash_node_base_9947
                        );
                    }
                } else {
                    (*unique_ptr_e2be::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_e2be::__Cr_get_const_01239(&raw const h) as *mut __hash_node_base_9947;
                }
                nd = unique_ptr_e2be::release(&raw mut h) as *mut __hash_node_base_9947;
                // increment size
                let p_2 = __hash_table_Block_ptr_6073::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair::<__hash_iterator_c822, bool>::__Cr_new_T_T_155_a811d(__hash_iterator_c822::new_T(nd), inserted)
    }
}

impl __hash_table_d3ae___emplace_unique_BuiltinPointerType_Lambda_792 {
    #[inline]
    pub unsafe fn call_BuiltinPointerType_ref(
        this: *const Self,
        __key: *const BuiltinPointerType,
        __args2: *mut BuiltinPointerType,
    ) -> pair<__hash_iterator_ffa9, bool> {
        let hash: usize = (*__hash_table_d3ae::hash_function((*this).this_)).call_BuiltinPointerType_ref(__key);
        let mut bc: usize = __hash_table_d3ae::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_889a>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                nd = *__Cr_unique_ptr_978a_9978a::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_889a::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_889a::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_889a::__hash(nd) == hash
                            && (*__hash_table_d3ae::key_eq((*this).this_)).call_BuiltinPointerType_ref(
                                __hash_node::<BuiltinPointerType, BuiltinPointerType>::__get_value(
                                    __hash_node_base_889a::__upcast(nd),
                                ),
                                __key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h: __Cr_unique_ptr_c8ee_3c8ee =
                    __hash_table_d3ae::__construct_node_hash_BuiltinPointerType((*this).this_, hash, __args2);
                let _h = rt::guard(&raw mut h);
                if (*__hash_table_d3ae::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_d3ae::max_load_factor((*this).this_)
                {
                    __hash_table_d3ae::__Cr___rehash_unique_usize_df375(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_9e0d9(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_15235(
                                (*__hash_table_d3ae::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_d3ae::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_d3ae::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *__Cr_unique_ptr_978a_9978a::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base_889a::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*__Cr_unique_ptr_c8ee_3c8ee::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __hash_node_base_889a::__ptr(__Cr_unique_ptr_c8ee_3c8ee::__Cr_get_const_01239(&raw const h)
                            as *mut __hash_node_base_889a);
                    // fix up __bucket_list_
                    *__Cr_unique_ptr_978a_9978a::__Cr_op_index_usize_const_8e651(
                        &raw const (*(*this).this_).__bucket_list_,
                        chash,
                    ) = pn;
                    if !(*__Cr_unique_ptr_c8ee_3c8ee::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_.is_null() {
                        *__Cr_unique_ptr_978a_9978a::__Cr_op_index_usize_const_8e651(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_50bfb(
                                __hash_node_base_889a::__hash(
                                    (*__Cr_unique_ptr_c8ee_3c8ee::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base_889a::__ptr(
                            __Cr_unique_ptr_c8ee_3c8ee::__Cr_get_const_01239(&raw const h)
                                as *mut __hash_node_base_889a,
                        );
                    }
                } else {
                    (*__Cr_unique_ptr_c8ee_3c8ee::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __Cr_unique_ptr_c8ee_3c8ee::__Cr_get_const_01239(&raw const h) as *mut __hash_node_base_889a;
                }
                nd = __Cr_unique_ptr_c8ee_3c8ee::release(&raw mut h) as *mut __hash_node_base_889a;
                // increment size
                let p_1 = __hash_table_d3ae::size((*this).this_);
                *p_1 = (*p_1).wrapping_add(1);
                inserted = true;
            }
        }
        pair::<__hash_iterator_ffa9, bool>::__Cr_new_T_T_155_a811d(__hash_iterator_ffa9::new_T(nd), inserted)
    }
}

impl __hash_table_UnionType_132e___emplace_unique_UnionType_Lambda_792 {
    #[inline]
    pub unsafe fn call_UnionType_ref(
        this: *const Self,
        __key: *const UnionType,
        __args2: *mut UnionType,
    ) -> pair<__hash_iterator_0065, bool> {
        let hash: usize = (*__hash_table_UnionType_132e::hash_function((*this).this_)).call_UnionType_ref(__key);
        let mut bc: usize = __hash_table_UnionType_132e::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_d60a>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                nd = *__Cr_unique_ptr_cf93_9cf93::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_d60a::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_d60a::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_d60a::__hash(nd) == hash
                            && (*__hash_table_UnionType_132e::key_eq((*this).this_)).call_UnionType_ref(
                                __hash_node::<UnionType, UnionType>::__get_value(__hash_node_base_d60a::__upcast(nd)),
                                __key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h: __Cr_unique_ptr_8f75_a8f75 =
                    __hash_table_UnionType_132e::__construct_node_hash_UnionType((*this).this_, hash, __args2);
                let _h = rt::guard(&raw mut h);
                if (*__hash_table_UnionType_132e::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_UnionType_132e::max_load_factor((*this).this_)
                {
                    __hash_table_UnionType_132e::__Cr___rehash_unique_usize_df375(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_9e0d9(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_15235(
                                (*__hash_table_UnionType_132e::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_UnionType_132e::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_UnionType_132e::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *__Cr_unique_ptr_cf93_9cf93::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base_d60a::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*__Cr_unique_ptr_8f75_a8f75::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __hash_node_base_d60a::__ptr(__Cr_unique_ptr_8f75_a8f75::__Cr_get_const_01239(&raw const h)
                            as *mut __hash_node_base_d60a);
                    // fix up __bucket_list_
                    *__Cr_unique_ptr_cf93_9cf93::__Cr_op_index_usize_const_8e651(
                        &raw const (*(*this).this_).__bucket_list_,
                        chash,
                    ) = pn;
                    if !(*__Cr_unique_ptr_8f75_a8f75::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_.is_null() {
                        *__Cr_unique_ptr_cf93_9cf93::__Cr_op_index_usize_const_8e651(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_50bfb(
                                __hash_node_base_d60a::__hash(
                                    (*__Cr_unique_ptr_8f75_a8f75::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base_d60a::__ptr(
                            __Cr_unique_ptr_8f75_a8f75::__Cr_get_const_01239(&raw const h)
                                as *mut __hash_node_base_d60a,
                        );
                    }
                } else {
                    (*__Cr_unique_ptr_8f75_a8f75::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __Cr_unique_ptr_8f75_a8f75::__Cr_get_const_01239(&raw const h) as *mut __hash_node_base_d60a;
                }
                nd = __Cr_unique_ptr_8f75_a8f75::release(&raw mut h) as *mut __hash_node_base_d60a;
                // increment size
                let p_1 = __hash_table_UnionType_132e::size((*this).this_);
                *p_1 = (*p_1).wrapping_add(1);
                inserted = true;
            }
        }
        pair::<__hash_iterator_0065, bool>::__Cr_new_T_T_155_a811d(__hash_iterator_0065::new_T(nd), inserted)
    }
}

impl __hash_table_95e2 {
    #[inline]
    pub unsafe fn __deallocate_node___hash_node_ed6e_ptr(this: *mut Self, __nd: *mut __hash_node_ed6e) {
        let alloc_: *mut allocator<__hash_node_ed6e> = Self::__node_alloc(this);
        allocator_traits::<allocator<__hash_node_ed6e>>::__Cr_destroy_T_T_372_8309b::<*const Field, SourcePosition>(
            *alloc_,
            __hash_node_ed6e::__get_value(__nd),
        );
        __Cr___destroy_at_T_58_5bb27::<
            __hash_value_type<*const Field, set_SourcePosition>,
            pair<*const Field, set_SourcePosition>,
        >(__nd);
        allocator_traits::<allocator<__hash_node_ed6e>>::__Cr_deallocate_T_T_usize_80f13(alloc_, __nd, 1);
    }

    #[inline]
    pub unsafe fn __deallocate_node_list___hash_node_base_d0b8_ptr(
        this: *mut Self,
        mut __np: *mut __hash_node_base<*mut __hash_node_ed6e>,
    ) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__deallocate_node___hash_node_ed6e_ptr(
                this,
                __hash_node_base::<*mut __hash_node_ed6e>::__upcast(__np),
            );
            __np = next;
        }
    }

    pub unsafe fn __Cr_dtor_c9ee4(this: *mut Self) {
        Self::__deallocate_node_list___hash_node_base_d0b8_ptr(this, (*this).__first_node_.__next_);
        unique_ptr_6d15::__Cr_dtor_68471(&raw mut (*this).__bucket_list_);
    }
}
