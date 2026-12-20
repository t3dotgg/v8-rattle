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
use crate::lib::functional::equal_to;
use crate::lib::hash_table::{HashNodeBindingInfo, HashTableBindingInfo, __hash_iterator};
use crate::lib::string_view::string_view;
use crate::lib::tuple::{forward_as_tuple_move, tuple_1_2};
use crate::lib::unordered_map::{
    UnorderedMapAction, UnorderedMapBindingInfo, UnorderedMapEqualI8CharTraitsStringView,
    UnorderedMapHasherI8CharTraitsStringView, __hash_map_iterator,
};
use crate::lib::utility::{PIECEWISE_CONSTRUCT_STATIC, pair, piecewise_construct_t};

impl UnorderedMapHasherI8CharTraitsStringView {
    #[inline]
    pub unsafe fn call(self, __x: *const pair<string_view, BindingInfo>) -> usize {
        __string_view_hash { _empty: 0 }.call((*__x).first)
    }

    #[inline]
    pub unsafe fn call_x(self, __x: string_view) -> usize { __string_view_hash { _empty: 0 }.call(__x) }
}

impl UnorderedMapEqualI8CharTraitsStringView {
    #[inline]
    pub unsafe fn call(
        self,
        __x: *const pair<string_view, BindingInfo>,
        __y: *const pair<string_view, BindingInfo>,
    ) -> bool {
        equal_to::<string_view> { _empty: 0, _of: std::marker::PhantomData }.call((*__x).first, (*__y).first)
    }

    #[inline]
    pub unsafe fn call_y(self, __x: *const pair<string_view, BindingInfo>, __y: string_view) -> bool {
        equal_to::<string_view> { _empty: 0, _of: std::marker::PhantomData }.call((*__x).first, __y)
    }
}

impl UnorderedMapBindingInfo {
    #[inline]
    pub unsafe fn try_emplace_move(
        this: *mut Self,
        __k: *mut string_view,
        __args: *mut BindingInfo,
    ) -> pair<__hash_map_iterator<__hash_iterator<*mut HashNodeBindingInfo>>, bool> {
        pair::<__hash_map_iterator<__hash_iterator<*mut HashNodeBindingInfo>>, bool>::from_pair::<
            __hash_iterator<*mut HashNodeBindingInfo>,
        >(HashTableBindingInfo::__emplace_unique_move_tuple::<
            tuple_1_2<*mut BindingInfo>,
            *const piecewise_construct_t,
            *mut tuple_1_2<*mut string_view>,
            *mut tuple_1_2<*mut BindingInfo>,
            (),
        >(
            &raw mut (*this).__table,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple_move::<*mut string_view, tuple_1_2<*mut string_view>, string_view>(__k),
            &mut forward_as_tuple_move::<*mut BindingInfo, tuple_1_2<*mut BindingInfo>, BindingInfo>(__args),
        ))
    }
}

impl rt::Destroy for UnorderedMapAction {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapAction) { UnorderedMapAction::destroy_6(this) }
}
