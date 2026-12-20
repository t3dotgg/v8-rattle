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

use crate::lib::__tree::{__tree_end_node___tree_node_base_void_ptr_ptr, __tree_node_base_void_ptr};
use crate::lib::__utility::pair::{get_0_8344, get_1_a892};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::string::string;
use crate::lib::tuple::{__Cr_tuple_string_ref_7c4f5, tuple};
use crate::test_::benchmarks::cpp::copies::lib::__memory::allocator::allocator_2dd9;
use crate::test_::benchmarks::cpp::copies::lib::__memory::allocator_traits::allocator_traits_bfc0;
use crate::test_::benchmarks::cpp::copies::lib::__memory::pointer_traits::{
    __static_fancy_pointer_cast_3b6c, __static_fancy_pointer_cast_adbf,
};
use crate::test_::benchmarks::cpp::copies::lib::__memory::unique_ptr::unique_ptr_4e76;
use crate::test_::benchmarks::cpp::copies::lib::__tree::{
    __tree_b5b3, __tree_iterator_d769, __tree_node_8d61, __tree_node_destructor_30e2,
};
use crate::test_::benchmarks::cpp::copies::lib::__utility::pair::pair_f7b1;
use crate::test_::benchmarks::cpp::cppgc::copies::lib::__memory::construct_at::__construct_at_5a06;
use crate::test_::benchmarks::cpp::cppgc::copies::lib::__utility::try_key_extraction::__try_key_extraction_string_Lambda_6ce3;

impl __tree_node_8d61 {
    #[inline]
    pub unsafe fn ctor_38bf(
        this: *mut Self,
        __na: allocator_2dd9,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_string_ref_7c4f5,
        __args_4: tuple,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_bfc0::construct_69c7(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_b5b3 {
    #[inline]
    pub unsafe fn __emplace_unique_c2bb(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_ref_7c4f5,
        __args_3: *mut tuple,
    ) -> pair_f7b1 {
        __try_key_extraction_string_Lambda_6ce3(
            __tree_b5b3___emplace_unique_c2bb_Lambda_1078 { this_: this },
            __tree_b5b3___emplace_unique_c2bb_Lambda_1090 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_b5b3___emplace_unique_c2bb_Lambda_1078 {
    pub this_: *mut __tree_b5b3,
}

impl __tree_b5b3___emplace_unique_c2bb_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_string_ref_7c4f5,
        __args2_4: *mut tuple,
    ) -> pair_f7b1 {
        let mut parts = __tree_b5b3::__find_equal_string((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_adbf(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_b5b3::__construct_node_6ed4((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_b5b3::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_3b6c(unique_ptr_4e76::get(&raw const h)),
            );
            r = unique_ptr_4e76::release(&raw mut h);
            inserted = true;
        }
        pair_f7b1::new_a614(__tree_iterator_d769::new(r), inserted)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_b5b3___emplace_unique_c2bb_Lambda_1090 {
    pub this_: *mut __tree_b5b3,
}

impl __tree_b5b3 {
    pub unsafe fn __construct_node_6ed4(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_ref_7c4f5,
        __args_3: *mut tuple,
    ) -> unique_ptr_4e76 {
        let na: *mut allocator_2dd9 = Self::__node_alloc(this);
        let mut h = unique_ptr_4e76::new_15d1(
            allocator_traits_bfc0::allocate(na, 1),
            __tree_node_destructor_30e2::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_5a06(unique_ptr_4e76::op_deref_23d1(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_4e76::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}
