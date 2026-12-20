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

use crate::lib::__memory::pointer_traits::{__static_fancy_pointer_cast_b863, pointer_traits_ee1e};
use crate::lib::__tree::{
    __tree_balance_after_insert___tree_node_base_void_ptr_ptr, __tree_end_node___tree_node_base_void_ptr_ptr,
    __tree_node_base_void_ptr,
};
use crate::lib::__utility::pair::{get_0_8344, get_1_a892, pair_usize_usize};
use crate::src::builtins::copies::lib::__memory::allocator::{allocator_88ad, allocator_ef50};
use crate::src::builtins::copies::lib::__memory::allocator_traits::{allocator_traits_4d06, allocator_traits_9466};
use crate::src::builtins::copies::lib::__memory::construct_at::__construct_at_9141;
use crate::src::builtins::copies::lib::__memory::pointer_traits::{
    __static_fancy_pointer_cast_0c50, __static_fancy_pointer_cast_860d, __static_fancy_pointer_cast_d118,
    __static_fancy_pointer_cast_e9d6,
};
use crate::src::builtins::copies::lib::__memory::unique_ptr::unique_ptr_fa8e;
use crate::src::builtins::copies::lib::__utility::pair::{pair_b9e3, pair_pair_usize_usize_bool};
use crate::src::builtins::copies::lib::__utility::try_key_extraction::__try_key_extraction_pair_usize_usize_8d9b;
use crate::src::builtins::copies::lib::map::__map_value_compare_string_9b2f;
use crate::src::copies::lib::__memory::pointer_traits::{
    __static_fancy_pointer_cast_0a18, __static_fancy_pointer_cast_0f53,
};
use crate::src::copies::lib::__tree::{__tree_4a9c, __tree_node_0dde};
use crate::src::copies::lib::__utility::pair::pair_const_string_i32;
use crate::src::copies::lib::map::__map_value_compare_pair_usize_usize_4e11;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node___value_type_string_i32_void_ptr {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_const_string_i32,
}

impl __tree_node___value_type_string_i32_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_string_i32 { &raw mut (*this).__value_ }
}

impl __tree_node_0dde {
    #[inline]
    pub unsafe fn ctor_664c(this: *mut Self, __na: allocator_88ad, __args: *mut pair_pair_usize_usize_bool) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_9466::construct_eb02(__na, Self::__get_value(this), __args);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_271a {
    pub __na_: *mut allocator_88ad,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_82ed {
    pub __na_: *mut allocator_ef50,
    pub __value_constructed: bool,
}

impl __tree_node_destructor_271a {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_88ad, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_82ed {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_ef50, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_271a {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_0dde) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_9466::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_82ed {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node___value_type_string_i32_void_ptr) {
        if (*this).__value_constructed {
            allocator_traits_4d06::destroy_pair_const_string_i32_0(
                *(*this).__na_,
                __tree_node___value_type_string_i32_void_ptr::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits_4d06::deallocate((*this).__na_, __p, 1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_8f1b {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_988f {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

impl __tree_iterator_8f1b {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_0dde) -> Self { Self { __ptr_: __static_fancy_pointer_cast_0f53(__p) } }
}

impl __tree_iterator_988f {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node___value_type_string_i32_void_ptr) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_e9d6(__p) }
    }

    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node___value_type_string_i32_void_ptr {
        __static_fancy_pointer_cast_d118((*this).__ptr_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_dd3b {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

impl __tree_dd3b {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }

    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_4a9c {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_88ad { this as *mut allocator_88ad }
}

impl __tree_dd3b {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_ef50 { this as *mut allocator_ef50 }

    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_string_9b2f {
        this as *mut __map_value_compare_string_9b2f
    }

    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node___value_type_string_i32_void_ptr {
        __static_fancy_pointer_cast_0c50((*Self::__end_node_const(this)).__left_)
    }

    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_4a9c {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_pair_usize_usize_4e11) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_dd3b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_string_9b2f) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_4a9c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_dd3b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_4a9c {
    #[inline]
    pub unsafe fn __emplace_unique_pair_pair_usize_usize_bool(
        this: *mut Self,
        __args: *mut pair_pair_usize_usize_bool,
    ) -> pair_b9e3 {
        __try_key_extraction_pair_usize_usize_8d9b(
            __tree_4a9c___emplace_unique_pair_pair_usize_usize_bool_Lambda_1078 { this_: this },
            __tree_4a9c___emplace_unique_pair_pair_usize_usize_bool_Lambda_1090 { this_: this },
            __args,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_4a9c___emplace_unique_pair_pair_usize_usize_bool_Lambda_1078 {
    pub this_: *mut __tree_4a9c,
}

impl __tree_4a9c___emplace_unique_pair_pair_usize_usize_bool_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const pair_usize_usize,
        __args2: *mut pair_pair_usize_usize_bool,
    ) -> pair_b9e3 {
        let mut parts = __tree_4a9c::__find_equal_pair_usize_usize((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_0a18(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_4a9c::__construct_node_pair_pair_usize_usize_bool((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_4a9c::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_860d(unique_ptr_fa8e::get(&raw const h)),
            );
            r = unique_ptr_fa8e::release(&raw mut h);
            inserted = true;
        }
        pair_b9e3::new_d976(__tree_iterator_8f1b::new(r), inserted)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_4a9c___emplace_unique_pair_pair_usize_usize_bool_Lambda_1090 {
    pub this_: *mut __tree_4a9c,
}

impl __tree_4a9c {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_0dde) {
        __tree_4a9c___tree_deleter::call(&mut __tree_4a9c___tree_deleter::new(this as *mut allocator_88ad), __nd);
    }
}

impl __tree_dd3b {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node___value_type_string_i32_void_ptr) {
        __tree_dd3b___tree_deleter::call(&mut __tree_dd3b___tree_deleter::new(this as *mut allocator_ef50), __nd);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_4a9c___tree_deleter {
    pub __alloc_: *mut allocator_88ad,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_dd3b___tree_deleter {
    pub __alloc_: *mut allocator_ef50,
}

impl __tree_4a9c___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_88ad) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_dd3b___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_ef50) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_4a9c___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_0dde) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_0a18((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_9466::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_0a18(right));
    }
}

impl __tree_dd3b___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node___value_type_string_i32_void_ptr) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_0c50((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_4d06::destroy_pair_const_string_i32_0(
            *(*this).__alloc_,
            __tree_node___value_type_string_i32_void_ptr::__get_value(__ptr),
        );
        allocator_traits_4d06::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_0c50(right));
    }
}

impl __tree_4a9c {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_dd3b {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_4a9c {
    pub unsafe fn __construct_node_pair_pair_usize_usize_bool(
        this: *mut Self,
        __args: *mut pair_pair_usize_usize_bool,
    ) -> unique_ptr_fa8e {
        let na: *mut allocator_88ad = Self::__node_alloc(this);
        let mut h = unique_ptr_fa8e::new_676e(
            allocator_traits_9466::allocate(na, 1),
            __tree_node_destructor_271a::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_9141(unique_ptr_fa8e::op_deref_97b9(&raw const h), *na, __args);
        (*unique_ptr_fa8e::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}
