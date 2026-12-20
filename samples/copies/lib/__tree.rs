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

use crate::lib::__memory::allocator::allocator_3c13;
use crate::lib::__memory::allocator_traits::allocator_traits_eb5f;
use crate::lib::__memory::unique_ptr::unique_ptr_473f;
use crate::lib::__tree::{
    __tree_2d39, __tree_end_node___tree_node_base_void_ptr_ptr, __tree_iterator_98de, __tree_node_7f6d,
    __tree_node_base_void_ptr, __tree_node_destructor_de30,
};
use crate::lib::__utility::pair::{get_0_8344, get_1_a892, pair_4f21};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::string::string;
use crate::lib::tuple::{__Cr_tuple_string_ref_3e9f0, tuple};
use crate::samples::copies::lib::__memory::construct_at::__construct_at_b044;
use crate::samples::copies::lib::__utility::try_key_extraction::__try_key_extraction_string_Lambda_1f28;
use crate::src::copies::lib::__memory::pointer_traits::{
    __static_fancy_pointer_cast_484e, __static_fancy_pointer_cast_fde3,
};

impl __tree_node_7f6d {
    #[inline]
    pub unsafe fn ctor_3dff(
        this: *mut Self,
        __na: allocator_3c13,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_string_ref_3e9f0,
        __args_4: tuple,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_eb5f::construct_fec4(__na, Self::__Cr___get_value_2260e(this), __args, __args_3, __args_4);
    }
}

impl __tree_2d39 {
    #[inline]
    pub unsafe fn __emplace_unique_4bf6(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_ref_3e9f0,
        __args_3: *mut tuple,
    ) -> pair_4f21 {
        __try_key_extraction_string_Lambda_1f28(
            __tree_2d39___emplace_unique_4bf6_Lambda_1078 { this_: this },
            __tree_2d39___emplace_unique_4bf6_Lambda_1090 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_2d39___emplace_unique_4bf6_Lambda_1078 {
    pub this_: *mut __tree_2d39,
}

impl __tree_2d39___emplace_unique_4bf6_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_string_ref_3e9f0,
        __args2_4: *mut tuple,
    ) -> pair_4f21 {
        let mut parts = __tree_2d39::__Cr___find_equal_string_string_ref_1944_efce9((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_fde3(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_2d39::__construct_node_2a82((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_2d39::__Cr___insert_node_at___tree_end_node___tree_node_base_void_ptr_ptr_p_04609(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_484e(unique_ptr_473f::__Cr_get_const_d74e0(&raw const h)),
            );
            r = unique_ptr_473f::__Cr_release_325f3(&raw mut h);
            inserted = true;
        }
        pair_4f21::new_b0c9(__tree_iterator_98de::__Cr_new___tree_node_7f6d_ptr_1cb3a(r), inserted)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_2d39___emplace_unique_4bf6_Lambda_1090 {
    pub this_: *mut __tree_2d39,
}

impl __tree_2d39 {
    pub unsafe fn __construct_node_2a82(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_ref_3e9f0,
        __args_3: *mut tuple,
    ) -> unique_ptr_473f {
        let na: *mut allocator_3c13 = Self::__Cr___node_alloc_92d45(this);
        let mut h = unique_ptr_473f::new_880e(
            allocator_traits_eb5f::__Cr_allocate_allocator_3c13_ref_usize_6660d(na, 1),
            __tree_node_destructor_de30::__Cr_new_allocator_3c13_ref_bool_3f0c7(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_b044(unique_ptr_473f::op_deref_6b04(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_473f::__Cr_get_deleter_d7ba9(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}
