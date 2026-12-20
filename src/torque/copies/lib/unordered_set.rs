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

use crate::lib::__hash_table::{
    __Cr_op_ne_T_T_abc4b, __hash_const_iterator_3e32, __hash_const_iterator_670a,
    __hash_const_iterator___hash_node_string_void_ptr_ptr, __hash_const_iterator_a7c4, __hash_const_iterator_b533,
    __hash_const_iterator_ed97, __hash_table_6a05, __hash_table_Block_ptr_6073, __hash_table_UnionType_132e,
    __hash_table_const_Macro_ptr_58cf, __hash_table_d3ae, __hash_table_string_e946,
};
use crate::lib::__utility::pair::pair;
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::string;
use crate::lib::unordered_set::{
    unordered_set_2d68, unordered_set_Block_ptr, unordered_set_UnionType_hash_UnionType,
    unordered_set_const_ClassType_ptr, unordered_set_const_Macro_ptr, unordered_set_string,
};
use crate::src::torque::cfg::Block;
use crate::src::torque::declarable::Macro;
use crate::src::torque::types::{BuiltinPointerType, ClassType, UnionType};

impl rt::Destroy for unordered_set_const_ClassType_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_set_const_ClassType_ptr) {
        unordered_set_const_ClassType_ptr::__Cr_dtor_0f29f(this)
    }
}

impl rt::Destroy for unordered_set_const_Macro_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_set_const_Macro_ptr) { unordered_set_const_Macro_ptr::__Cr_dtor_0f29f(this) }
}

impl rt::Destroy for unordered_set_Block_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_set_Block_ptr) { unordered_set_Block_ptr::__Cr_dtor_0f29f(this) }
}

impl rt::Destroy for unordered_set_2d68 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_set_2d68) { unordered_set_2d68::__Cr_dtor_a9ee4(this) }
}

impl rt::Destroy for unordered_set_UnionType_hash_UnionType {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_set_UnionType_hash_UnionType) {
        unordered_set_UnionType_hash_UnionType::__Cr_dtor_5f079(this)
    }
}

impl unordered_set_2d68 {
    #[inline]
    pub unsafe fn __Cr_dtor_a9ee4(this: *mut Self) { __hash_table_d3ae::__Cr_dtor_66c5b(&raw mut (*this).__table_); }

    #[inline]
    pub unsafe fn insert_BuiltinPointerType_ref(
        this: *mut Self,
        __x: *mut BuiltinPointerType,
    ) -> pair<__hash_const_iterator_3e32, bool> {
        pair::<__hash_const_iterator_3e32, bool>::__Cr_new_T_185_0b785(
            __hash_table_d3ae::__emplace_unique_BuiltinPointerType(&raw mut (*this).__table_, __x),
        )
    }
}

impl unordered_set_UnionType_hash_UnionType {
    #[inline]
    pub unsafe fn __Cr_dtor_5f079(this: *mut Self) {
        __hash_table_UnionType_132e::__Cr_dtor_de2f8(&raw mut (*this).__table_);
    }

    #[inline]
    pub unsafe fn insert_UnionType_ref(this: *mut Self, __x: *mut UnionType) -> pair<__hash_const_iterator_670a, bool> {
        pair::<__hash_const_iterator_670a, bool>::__Cr_new_T_185_0b785(
            __hash_table_UnionType_132e::__emplace_unique_UnionType(&raw mut (*this).__table_, __x),
        )
    }
}

impl unordered_set_const_ClassType_ptr {
    #[inline]
    pub unsafe fn insert_ClassType_ptr_ref(
        this: *mut Self,
        __x: *mut *const ClassType,
    ) -> pair<__hash_const_iterator_a7c4, bool> {
        pair::<__hash_const_iterator_a7c4, bool>::__Cr_new_T_185_0b785(
            __hash_table_6a05::__emplace_unique_const_ClassType_ptr(&raw mut (*this).__table_, __x),
        )
    }
}

impl unordered_set_const_Macro_ptr {
    #[inline]
    pub unsafe fn insert_Macro_ptr_ref(
        this: *mut Self,
        __x: *const *const Macro,
    ) -> pair<__hash_const_iterator_b533, bool> {
        pair::<__hash_const_iterator_b533, bool>::__Cr_new_T_185_0b785(
            __hash_table_const_Macro_ptr_58cf::__emplace_unique_Macro_ptr_ref(&raw mut (*this).__table_, __x),
        )
    }

    #[inline]
    pub unsafe fn erase_Macro_ptr_ref(this: *mut Self, __k: *const *const Macro) -> usize {
        __hash_table_const_Macro_ptr_58cf::__erase_unique_const_Macro_ptr(&raw mut (*this).__table_, __k)
    }
}

impl unordered_set_string {
    #[inline]
    pub unsafe fn __Cr_insert_string_ref_1e412(
        this: *mut Self,
        __x: *const string,
    ) -> pair<__hash_const_iterator___hash_node_string_void_ptr_ptr, bool> {
        pair::<__hash_const_iterator___hash_node_string_void_ptr_ptr, bool>::__Cr_new_T_185_0b785(
            __hash_table_string_e946::__Cr___emplace_unique_string_ref_string_ref_790_29ac6(
                &raw mut (*this).__table_,
                __x,
            ),
        )
    }

    #[inline]
    pub unsafe fn __Cr_find_string_ref_const_95ebb(
        this: *const Self,
        __k: *const string,
    ) -> __hash_const_iterator___hash_node_string_void_ptr_ptr {
        __hash_table_string_e946::__Cr_find_string_string_ref_const_1813_84a75(&raw const (*this).__table_, __k)
    }

    #[inline]
    pub unsafe fn contains_string_ref(this: *const Self, __k: *const string) -> bool {
        __Cr_op_ne_T_T_abc4b::<string, string>(
            Self::__Cr_find_string_ref_const_95ebb(this, __k),
            Self::__Cr_end_const_f7e45(this),
        )
    }

    pub unsafe fn ctor_initializer_list_string(this: *mut Self, __il: initializer_list<string>) {
        (*this).__table_ = __hash_table_string_e946::__Cr_new_b0c7b();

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

impl unordered_set_Block_ptr {
    #[inline]
    pub unsafe fn insert_Block_ptr_ref(
        this: *mut Self,
        __x: *const *mut Block,
    ) -> pair<__hash_const_iterator_ed97, bool> {
        pair::<__hash_const_iterator_ed97, bool>::__Cr_new_T_185_0b785(
            __hash_table_Block_ptr_6073::__emplace_unique_Block_ptr_ref(&raw mut (*this).__table_, __x),
        )
    }

    #[inline]
    pub unsafe fn erase_Block_ptr_ref(this: *mut Self, __k: *const *mut Block) -> usize {
        __hash_table_Block_ptr_6073::__erase_unique_Block_ptr(&raw mut (*this).__table_, __k)
    }

    #[inline]
    pub unsafe fn find_Block_ptr_ref(this: *mut Self, __k: *const *mut Block) -> __hash_const_iterator_ed97 {
        __hash_const_iterator_ed97::__Cr_new_T_f085d(__hash_table_Block_ptr_6073::find_Block_ptr(
            &raw mut (*this).__table_,
            __k,
        ))
    }
}
