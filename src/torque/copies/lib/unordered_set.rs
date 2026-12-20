// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/unordered_set

use crate::lib::__hash_table::{__hash_const_iterator___hash_node_string_void_ptr_ptr, __hash_table_string_e946};
use crate::lib::__utility::pair::pair_9f05;
use crate::lib::initializer_list::initializer_list_string;
use crate::lib::string::string;
use crate::lib::unordered_set::unordered_set_string;
use crate::src::torque::cfg::Block;
use crate::src::torque::copies::lib::__hash_table::{
    __hash_const_iterator_ed97, __hash_table_6a05, __hash_table_Block_ptr_6073, __hash_table_UnionType_132e,
    __hash_table_const_Macro_ptr_58cf, __hash_table_d3ae,
    op_ne___hash_const_iterator___hash_node_string_void_ptr_ptr_ref,
};
use crate::src::torque::copies::lib::__utility::pair::{pair_2ebd, pair_512a, pair_56d7, pair_5765, pair_f75e};
use crate::src::torque::declarable::Macro;
use crate::src::torque::types::{BuiltinPointerType, ClassType, UnionType};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_set_const_ClassType_ptr {
    pub __table_: __hash_table_6a05,
}

impl rt::Destroy for unordered_set_const_ClassType_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_set_const_ClassType_ptr) { unordered_set_const_ClassType_ptr::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_set_const_Macro_ptr {
    pub __table_: __hash_table_const_Macro_ptr_58cf,
}

impl rt::Destroy for unordered_set_const_Macro_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_set_const_Macro_ptr) { unordered_set_const_Macro_ptr::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_set_Block_ptr {
    pub __table_: __hash_table_Block_ptr_6073,
}

impl rt::Destroy for unordered_set_Block_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_set_Block_ptr) { unordered_set_Block_ptr::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_set_2d68 {
    pub __table_: __hash_table_d3ae,
}

impl rt::Destroy for unordered_set_2d68 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_set_2d68) { unordered_set_2d68::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_set_UnionType_hash_UnionType {
    pub __table_: __hash_table_UnionType_132e,
}

impl rt::Destroy for unordered_set_UnionType_hash_UnionType {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_set_UnionType_hash_UnionType) {
        unordered_set_UnionType_hash_UnionType::dtor(this)
    }
}

impl unordered_set_const_ClassType_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_6a05::new() } }
}

impl unordered_set_const_Macro_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_const_Macro_ptr_58cf::new() } }
}

impl unordered_set_string {
    #[inline]
    pub unsafe fn __Cr_new_ba8a5() -> Self { Self { __table_: __hash_table_string_e946::__Cr_new_1a87f() } }
}

impl unordered_set_Block_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_Block_ptr_6073::new() } }
}

impl unordered_set_2d68 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_d3ae::new() } }
}

impl unordered_set_UnionType_hash_UnionType {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_UnionType_132e::new() } }
}

impl unordered_set_2d68 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __u: *mut Self) {
        __hash_table_d3ae::ctor(&raw mut (*this).__table_, &raw mut (*__u).__table_);
    }
}

impl unordered_set_UnionType_hash_UnionType {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __u: *mut Self) {
        __hash_table_UnionType_132e::ctor(&raw mut (*this).__table_, &raw mut (*__u).__table_);
    }
}

impl unordered_set_const_ClassType_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_6a05::dtor(&raw mut (*this).__table_); }
}

impl unordered_set_const_Macro_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_const_Macro_ptr_58cf::dtor(&raw mut (*this).__table_); }
}

impl unordered_set_Block_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_Block_ptr_6073::dtor(&raw mut (*this).__table_); }
}

impl unordered_set_2d68 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_d3ae::dtor(&raw mut (*this).__table_); }
}

impl unordered_set_UnionType_hash_UnionType {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_UnionType_132e::dtor(&raw mut (*this).__table_); }
}

impl unordered_set_Block_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_const_iterator_ed97 {
        __hash_const_iterator_ed97::new(__hash_table_Block_ptr_6073::end(&raw mut (*this).__table_))
    }
}

impl unordered_set_string {
    #[inline]
    pub unsafe fn __Cr_end_const_db5cd(this: *const Self) -> __hash_const_iterator___hash_node_string_void_ptr_ptr {
        __hash_table_string_e946::__Cr_end_const_2012e(&raw const (*this).__table_)
    }
}

impl unordered_set_const_ClassType_ptr {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *mut *const ClassType) -> pair_56d7 {
        pair_56d7::new_6360(__hash_table_6a05::__emplace_unique_const_ClassType_ptr(&raw mut (*this).__table_, __x))
    }
}

impl unordered_set_2d68 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *mut BuiltinPointerType) -> pair_5765 {
        pair_5765::new_35dc(__hash_table_d3ae::__emplace_unique_BuiltinPointerType(&raw mut (*this).__table_, __x))
    }
}

impl unordered_set_UnionType_hash_UnionType {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *mut UnionType) -> pair_512a {
        pair_512a::new_650c(__hash_table_UnionType_132e::__emplace_unique_UnionType(&raw mut (*this).__table_, __x))
    }
}

impl unordered_set_const_Macro_ptr {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *const *const Macro) -> pair_f75e {
        pair_f75e::new_55c4(__hash_table_const_Macro_ptr_58cf::__emplace_unique_Macro_ptr_ref(
            &raw mut (*this).__table_,
            __x,
        ))
    }
}

impl unordered_set_string {
    #[inline]
    pub unsafe fn __Cr_insert_string_ref_1e412(this: *mut Self, __x: *const string) -> pair_9f05 {
        pair_9f05::new_a983(__hash_table_string_e946::__Cr___emplace_unique_string_ref_string_ref_790_29ac6(
            &raw mut (*this).__table_,
            __x,
        ))
    }
}

impl unordered_set_Block_ptr {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *const *mut Block) -> pair_2ebd {
        pair_2ebd::new_9b9e(__hash_table_Block_ptr_6073::__emplace_unique_Block_ptr_ref(&raw mut (*this).__table_, __x))
    }
}

impl unordered_set_const_Macro_ptr {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const *const Macro) -> usize {
        __hash_table_const_Macro_ptr_58cf::__erase_unique_const_Macro_ptr(&raw mut (*this).__table_, __k)
    }
}

impl unordered_set_Block_ptr {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const *mut Block) -> usize {
        __hash_table_Block_ptr_6073::__erase_unique_Block_ptr(&raw mut (*this).__table_, __k)
    }

    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *mut Block) -> __hash_const_iterator_ed97 {
        __hash_const_iterator_ed97::new(__hash_table_Block_ptr_6073::find_Block_ptr(&raw mut (*this).__table_, __k))
    }
}

impl unordered_set_string {
    #[inline]
    pub unsafe fn __Cr_find_string_ref_const_95ebb(
        this: *const Self,
        __k: *const string,
    ) -> __hash_const_iterator___hash_node_string_void_ptr_ptr {
        __hash_table_string_e946::__Cr_find_string_string_ref_const_1813_84a75(&raw const (*this).__table_, __k)
    }

    #[inline]
    pub unsafe fn contains(this: *const Self, __k: *const string) -> bool {
        op_ne___hash_const_iterator___hash_node_string_void_ptr_ptr_ref(
            Self::__Cr_find_string_ref_const_95ebb(this, __k),
            Self::__Cr_end_const_db5cd(this),
        )
    }

    pub unsafe fn ctor(this: *mut Self, __il: initializer_list_string) {
        (*this).__table_ = __hash_table_string_e946::__Cr_new_1a87f();
        Self::insert_const_string_ptr(this, __il.begin(), __il.end());
    }

    #[inline]
    pub unsafe fn insert_const_string_ptr(this: *mut Self, mut __first: *const string, __last: *const string) {
        while __first != __last {
            __hash_table_string_e946::__Cr___emplace_unique_string_ref_string_ref_790_29ac6(
                &raw mut (*this).__table_,
                __first,
            );
            __first = __first.add(1);
        }
    }
}
