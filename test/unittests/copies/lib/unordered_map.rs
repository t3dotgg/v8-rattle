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

use crate::lib::__functional::hash::__Cr_hash_27b25;
use crate::lib::__hash_table::{
    __hash_table_1c7b, __hash_table_29a1, __hash_table_44bf, __hash_table_4677, __hash_table_89cd, __hash_table_92c2,
    __hash_table_9907, __hash_table_b095, __hash_table_efee,
};
use crate::lib::__utility::pair::{
    pair, pair_2ce3, pair_310d, pair_a550, pair_aed1, pair_const_string_i32, pair_const_usize_string, pair_e3db,
    pair_efae,
};
use crate::lib::__utility::piecewise_construct::piecewise_construct_;
use crate::lib::string::basic_string;
use crate::lib::tuple::{__Cr_forward_as_tuple_T_1154_3845f, __Cr_forward_as_tuple_T_1154_70407, forward_as_tuple};
use crate::lib::unordered_map::{
    BranchHintInfo, KeyCache, __unordered_map_hasher_i32_59a3, unordered_map_i32_String16, unordered_map_i32_i32,
    unordered_map_string_bool, unordered_map_string_i32, unordered_map_string_unique_ptr_Entry,
    unordered_map_string_usize, unordered_map_usize_string,
};
use crate::src::inspector::string_16::String16;
use crate::src::objects::script::Script_Type;
use crate::src::wasm::branch_hint_map::BranchHintMap;
use crate::test_::unittests::objects::swiss_name_dictionary_infra::CachedKey;

impl __unordered_map_hasher_i32_59a3 {
    #[inline]
    pub unsafe fn op_assign___unordered_map_hasher_i32_59a3_ref(this: *mut Self, p1: *const Self) -> *mut Self {
        __Cr_hash_27b25::<i32>::op_assign_hash_i32_ref(
            this as *mut __Cr_hash_27b25<i32>,
            __Cr_hash_27b25::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        this
    }
}

impl rt::Destroy for unordered_map_i32_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_i32_i32) { unordered_map_i32_i32::__Cr_dtor_0fbf7(this) }
}

impl rt::Destroy for unordered_map_usize_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_usize_string) { unordered_map_usize_string::__Cr_dtor_c7bef(this) }
}

impl unordered_map_string_unique_ptr_Entry {
    #[inline]
    pub unsafe fn __Cr_dtor_6bde2(this: *mut Self) { __hash_table_92c2::__Cr_dtor_1f210(&raw mut (*this).__table_); }

    #[inline]
    pub unsafe fn emplace_i8_ptr_ref_mutrtcvoid(
        this: *mut Self,
        __args: *mut *const i8,
        __args_2: *mut *mut rt::c_void,
    ) -> pair_a550 {
        pair_a550::__Cr_new_T_185_9f4a5(__hash_table_92c2::__emplace_unique_i8_ptr_ref_mutrtcvoid(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }
}

impl unordered_map_usize_string {
    #[inline]
    pub unsafe fn __Cr_dtor_c7bef(this: *mut Self) { __hash_table_4677::__Cr_dtor_3b7f3(&raw mut (*this).__table_); }

    #[inline]
    pub unsafe fn insert_pair_const_usize_string_ref(this: *mut Self, __x: *mut pair_const_usize_string) -> pair_2ce3 {
        pair_2ce3::__Cr_new_T_185_9f4a5(__hash_table_4677::__emplace_unique_pair_const_usize_string(
            &raw mut (*this).__table_,
            __x,
        ))
    }
}

impl unordered_map_i32_i32 {
    #[inline]
    pub unsafe fn op_assign_unordered_map_i32_i32_ref(this: *mut Self, __u: *const Self) -> *mut Self {
        __hash_table_89cd::op_assign___hash_table_89cd_ref(&raw mut (*this).__table_, &raw const (*__u).__table_);
        this
    }

    #[inline]
    pub unsafe fn __Cr_insert_pair_const_i32_i32_ref_24cac(this: *mut Self, __x: *const pair<i32, i32>) -> pair_efae {
        pair_efae::__Cr_new_T_185_9f4a5(__hash_table_89cd::__emplace_unique_pair_const_i32_i32_ref(
            &raw mut (*this).__table_,
            __x,
        ))
    }

    #[inline]
    pub unsafe fn __Cr_insert_pair_const_i32_i32_ref_427ca(this: *mut Self, __x: *mut pair<i32, i32>) -> pair_efae {
        pair_efae::__Cr_new_T_185_9f4a5(__hash_table_89cd::__emplace_unique_pair_const_i32_i32(
            &raw mut (*this).__table_,
            __x,
        ))
    }

    #[inline]
    pub unsafe fn insert_pair_i32_i32_ref_0(this: *mut Self, __x: *const pair<i32, i32>) -> pair_efae {
        pair_efae::__Cr_new_T_185_9f4a5(__hash_table_89cd::__emplace_unique_pair_i32_i32_ref(
            &raw mut (*this).__table_,
            __x,
        ))
    }

    #[inline]
    pub unsafe fn insert_pair_i32_i32_0(this: *mut Self, __x: *mut pair<i32, i32>) -> pair_efae {
        pair_efae::__Cr_new_T_185_9f4a5(__hash_table_89cd::__emplace_unique_pair_i32_i32(
            &raw mut (*this).__table_,
            __x,
        ))
    }

    pub unsafe fn op_index_Type_ref(this: *mut Self, __k: *mut Script_Type) -> *mut i32 {
        &raw mut (*__hash_table_89cd::__emplace_unique_1f7a(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_70407::<*mut Script_Type>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_string_i32 {
    #[inline]
    pub unsafe fn insert_pair_const_string_i32_ref(this: *mut Self, __x: *mut pair_const_string_i32) -> pair_aed1 {
        pair_aed1::__Cr_new_T_185_9f4a5(__hash_table_1c7b::__emplace_unique_pair_const_string_i32(
            &raw mut (*this).__table_,
            __x,
        ))
    }
}

impl unordered_map_string_bool {
    #[inline]
    pub unsafe fn insert_pair_i8_ptr_bool_0(this: *mut Self, __x: *mut pair<*mut i8, bool>) -> pair_310d {
        pair_310d::__Cr_new_T_185_9f4a5(__hash_table_29a1::__emplace_unique_pair_i8_ptr_bool(
            &raw mut (*this).__table_,
            __x,
        ))
    }
}

impl unordered_map_string_usize {
    #[inline]
    pub unsafe fn emplace_string_usize(
        this: *mut Self,
        __args: *mut basic_string<i8>,
        __args_2: *mut usize,
    ) -> pair_e3db {
        pair_e3db::__Cr_new_T_185_9f4a5(__hash_table_9907::__emplace_unique_string_usize(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }
}

impl KeyCache {
    pub unsafe fn __Cr_op_index_string_ref_1d59e(this: *mut Self, __k: *const basic_string<i8>) -> *mut CachedKey {
        &raw mut (*__hash_table_b095::__emplace_unique_ee6b(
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

impl unordered_map_i32_String16 {
    pub unsafe fn __Cr_op_index_i32_ref_35a7e(this: *mut Self, __k: *mut i32) -> *mut String16 {
        &raw mut (*__hash_table_efee::__emplace_unique_c759(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_70407::<*mut i32>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl BranchHintInfo {
    pub unsafe fn __Cr_op_index_u32_ref_6e322(this: *mut Self, __k: *mut u32) -> *mut BranchHintMap {
        &raw mut (*__hash_table_44bf::__emplace_unique_b656(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_70407::<*mut u32>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}
