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

use crate::experimental::redline::copies::lib::string_view::__string_view_hash;
use crate::experimental::redline::core_::builder::BindingInfo;
use crate::experimental::redline::mutators::explore::Action;
use crate::lib::hash_table::{HashNodeBindingInfo, HashTableAction, HashTableBindingInfo, __hash_iterator};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{forward_as_tuple, forward_as_tuple_2, forward_as_tuple_with_arg, tuple_1, tuple_1_2};
use crate::lib::unordered_map::{
    UnorderedMapAction, UnorderedMapBindingInfo, UnorderedMapHasherI8CharTraitsStringView, __hash_map_iterator,
};
use crate::lib::utility::{PIECEWISE_CONSTRUCT_STATIC, pair};

impl UnorderedMapHasherI8CharTraitsStringView {
    #[inline]
    pub unsafe fn call(self, __x: *const pair<string_view, BindingInfo>) -> usize {
        __string_view_hash { _empty: 0 }.call((*__x).first)
    }

    #[inline]
    pub unsafe fn call_value(self, __x: string_view) -> usize { __string_view_hash { _empty: 0 }.call(__x) }
}

impl UnorderedMapBindingInfo {
    #[inline]
    pub unsafe fn try_emplace_move(
        this: *mut Self,
        __k: *mut string_view,
        __args: *mut BindingInfo,
    ) -> pair<__hash_map_iterator<__hash_iterator<*mut HashNodeBindingInfo>>, bool> {
        pair::<__hash_map_iterator<__hash_iterator<*mut HashNodeBindingInfo>>, bool>::from_pair(
            HashTableBindingInfo::__emplace_unique_string_view(
                &raw mut (*this).__table,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_2::<string_view, _, tuple_1_2<*mut string_view>>(__k),
                &mut forward_as_tuple_2::<BindingInfo, _, tuple_1_2<*mut BindingInfo>>(__args),
            ),
        )
    }
}

impl rt::Destroy for UnorderedMapAction {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapAction) { UnorderedMapAction::destroy_6(this) }
}

impl UnorderedMapAction {
    pub unsafe fn index_copy_action(this: *mut Self, __k: *const string) -> *mut Action {
        &raw mut (*HashTableAction::__emplace_unique_string_tuple(
            &raw mut (*this).__table,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple_with_arg::<_, tuple_1<*const string>>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .arrow())
        .second
    }
}
