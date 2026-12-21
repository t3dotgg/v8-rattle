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
use crate::lib::hash_table::{HashNodeBindingInfo, __hash_iterator};
use crate::lib::string_view::string_view;
use crate::lib::tuple::forward_as_tuple;
use crate::lib::unordered_map::{
    UnorderedMapAction, UnorderedMapBindingInfo, UnorderedMapHasherI8CharTraitsStringView, __hash_map_iterator,
};
use crate::lib::utility::{PIECEWISE_CONSTRUCT_STATIC, pair};
use rt::{Place as _, Ptr, Text as _};

impl UnorderedMapHasherI8CharTraitsStringView {
    #[inline]
    pub unsafe fn call(self, __x: Ptr<pair<string_view, BindingInfo>>) -> usize {
        __string_view_hash { _empty: 0 }.call(__x.first)
    }

    #[inline]
    pub unsafe fn call_value(self, __x: string_view) -> usize { __string_view_hash { _empty: 0 }.call(__x) }
}

impl UnorderedMapBindingInfo {
    #[inline]
    pub unsafe fn try_emplace_move(
        &self,
        __k: Ptr<string_view>,
        __args: Ptr<BindingInfo>,
    ) -> pair<__hash_map_iterator<__hash_iterator<Ptr<HashNodeBindingInfo>>>, bool> {
        pair::<__hash_map_iterator<__hash_iterator<Ptr<HashNodeBindingInfo>>>, bool>::from_pair(
            self.__table.__emplace_unique_tuple_move_tuple(
                PIECEWISE_CONSTRUCT_STATIC.p(),
                Ptr::to(&mut forward_as_tuple(__k)),
                Ptr::to(&mut forward_as_tuple(__args)),
            ),
        )
    }
}

impl rt::Destroy for UnorderedMapAction {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapAction) { UnorderedMapAction::destroy(&*this) }
}
