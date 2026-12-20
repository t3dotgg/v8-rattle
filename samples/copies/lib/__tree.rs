// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__tree

use crate::lib::__memory::allocator::allocator_37d1;
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__memory::pointer_traits::__Cr___static_fancy_pointer_cast_T_245_164bf;
use crate::lib::__memory::unique_ptr::__Cr_unique_ptr_473f_6473f;
use crate::lib::__tree::{
    __Cr___tree_node_c55ed, __tree_2d39, __tree_2d39___emplace_unique_4bf6_Lambda,
    __tree_2d39___emplace_unique_6010_Lambda, __tree_end_node___tree_node_base_void_ptr_ptr, __tree_iterator_af2b,
    __tree_node_base_void_ptr, __tree_node_destructor,
};
use crate::lib::__utility::pair::{__Cr_get_T_610_8d36b, __Cr_get_T_610_df36d, pair, pair_const_string_const_string};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::string::basic_string;
use crate::lib::tuple::{__Cr_tuple_39ed7, __Cr_tuple_ae173};
use crate::opaque::__value_type_const_string_const_string;
use crate::samples::copies::lib::__memory::construct_at::__construct_at_b044;
use crate::samples::copies::lib::__utility::try_key_extraction::__try_key_extraction_string_Lambda_1f28;

impl __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string> {
    #[inline]
    pub unsafe fn ctor_3dff(
        this: *mut Self,
        __na: allocator_37d1,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_37d1>::construct_fec4(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_2d39 {
    #[inline]
    pub unsafe fn __emplace_unique_4bf6(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_af2b, bool> {
        __try_key_extraction_string_Lambda_1f28(
            __tree_2d39___emplace_unique_6010_Lambda { this_: this, _of: std::marker::PhantomData },
            __tree_2d39___emplace_unique_4bf6_Lambda { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    pub unsafe fn __construct_node_2a82(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> __Cr_unique_ptr_473f_6473f {
        let na = Self::__node_alloc::<allocator_37d1>(this);
        let mut h = __Cr_unique_ptr_473f_6473f::new(
            allocator_traits::<allocator_37d1>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator_37d1>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_b044(__Cr_unique_ptr_473f_6473f::op_deref(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*__Cr_unique_ptr_473f_6473f::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_2d39___emplace_unique_6010_Lambda {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_piecewise_construct_t_ref_tuple_stri_0ee50(
        this: *const Self,
        __key: *const basic_string<i8>,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_af2b, bool> {
        let mut parts = __tree_2d39::__Cr___find_equal_string_ref_1944_0ce85((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_2d39::__construct_node_2a82((*this).this_, __args2, __args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_2d39::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
                    __tree_node_base_void_ptr,
                >(__Cr_unique_ptr_473f_6473f::get(&raw const h)),
            );
            r = __Cr_unique_ptr_473f_6473f::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_af2b, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_af2b::new_T(r), inserted)
    }
}
