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
use crate::lib::functional::EqualToStringView;
use crate::lib::hash_table::{HashIteratorStringView, HashTableBindingInfo};
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{forward_as_tuple, tuple};
use crate::lib::unordered_map::{
    UnorderedMapAction, UnorderedMapBindingInfo, UnorderedMapEqualI8CharTraitsStringView,
    UnorderedMapHasherI8CharTraitsStringView,
};
use crate::lib::utility::{
    PIECEWISE_CONSTRUCT_STATIC, PairStringViewBasicStringViewConstBindingInfo,
    PairStringViewHashValueTypeHashNodePtrHashIteratorHashMapIterator,
};

impl UnorderedMapHasherI8CharTraitsStringView {
    #[inline]
    pub unsafe fn call_x_string_view(self, __x: basic_string_view<i8, CharTraitsI8>) -> usize {
        __string_view_hash { _empty: 0 }.call(__x)
    }
}

impl UnorderedMapEqualI8CharTraitsStringView {
    #[inline]
    pub unsafe fn call_y_string_view(
        self,
        __x: *const PairStringViewBasicStringViewConstBindingInfo,
        __y: basic_string_view<i8, CharTraitsI8>,
    ) -> bool {
        EqualToStringView { _empty: 0, _of: std::marker::PhantomData }.call_string_view((*__x).first, __y)
    }
}

impl UnorderedMapBindingInfo {
    #[inline]
    pub unsafe fn try_emplace_move(
        this: *mut Self,
        __k: *mut basic_string_view<i8, CharTraitsI8>,
        __args: *mut BindingInfo,
    ) -> PairStringViewHashValueTypeHashNodePtrHashIteratorHashMapIterator {
        PairStringViewHashValueTypeHashNodePtrHashIteratorHashMapIterator::from_pair_move::<HashIteratorStringView>(
            HashTableBindingInfo::__emplace_unique_tuple::<
                *mut basic_string_view<i8, CharTraitsI8>,
                tuple<*mut BindingInfo>,
            >(
                &raw mut (*this).__table,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple::<*mut basic_string_view<i8, CharTraitsI8>>(__k),
                &mut forward_as_tuple::<*mut BindingInfo>(__args),
            ),
        )
    }
}

impl rt::Destroy for UnorderedMapAction {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapAction) { UnorderedMapAction::destroy_7(this) }
}
