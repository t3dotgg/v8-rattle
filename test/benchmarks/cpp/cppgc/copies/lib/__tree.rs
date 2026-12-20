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

use crate::lib::__memory::allocator::allocator_2dd9;
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__memory::pointer_traits::__Cr___static_fancy_pointer_cast_T_245_164bf;
use crate::lib::__memory::unique_ptr::unique_ptr_4e76;
use crate::lib::__tree::{
    __Cr___tree_node_c55ed, __tree_b5b3, __tree_b5b3___emplace_unique_c2bb_Lambda_1078,
    __tree_b5b3___emplace_unique_c2bb_Lambda_1090, __tree_end_node___tree_node_base_void_ptr_ptr, __tree_iterator_d769,
    __tree_node_base_void_ptr, __tree_node_destructor,
};
use crate::lib::__utility::pair::{__Cr_get_T_610_8d36b, __Cr_get_T_610_df36d, pair, pair_const_string_Counter};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::string::basic_string;
use crate::lib::tuple::{__Cr_tuple_39ed7, __Cr_tuple_ae173};
use crate::opaque::__value_type_string_Counter;
use crate::test_::benchmarks::cpp::cppgc::copies::lib::__memory::construct_at::__construct_at_5a06;
use crate::test_::benchmarks::cpp::cppgc::copies::lib::__utility::try_key_extraction::__try_key_extraction_string_Lambda_6ce3;

impl __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter> {
    #[inline]
    pub unsafe fn ctor_38bf(
        this: *mut Self,
        __na: allocator_2dd9,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*mut basic_string<i8>>,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_2dd9>::construct_69c7(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_b5b3 {
    #[inline]
    pub unsafe fn __emplace_unique_c2bb(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*mut basic_string<i8>>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_d769, bool> {
        __try_key_extraction_string_Lambda_6ce3(
            __tree_b5b3___emplace_unique_c2bb_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_b5b3___emplace_unique_c2bb_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    pub unsafe fn __construct_node_6ed4(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*mut basic_string<i8>>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> unique_ptr_4e76 {
        let na = Self::__node_alloc::<allocator_2dd9>(this);
        let mut h = unique_ptr_4e76::new_T_T_176(
            allocator_traits::<allocator_2dd9>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator_2dd9>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_5a06(unique_ptr_4e76::op_deref(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_4e76::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_b5b3___emplace_unique_c2bb_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_piecewise_construct_t_ref_tuple_stri_09c33(
        this: *const Self,
        __key: *const basic_string<i8>,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*mut basic_string<i8>>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_d769, bool> {
        let mut parts = __tree_b5b3::__Cr___find_equal_string_ref_1944_0ce85((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_b5b3::__construct_node_6ed4((*this).this_, __args2, __args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_b5b3::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_4e76::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_4e76::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_d769, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_d769::new_T(r), inserted)
    }
}
