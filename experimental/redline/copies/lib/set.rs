// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/set

use crate::lib::set::SetStringVoid;
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::lib::tree::{TreeConstIteratorStringBasicString, TreeI8CharTraitsVoid, TreeIteratorI8CharTraits};
use crate::lib::utility::pair;

impl SetStringVoid {
    // modifiers:

    #[inline]
    pub unsafe fn emplace(
        this: *mut Self,
        __args: *mut basic_string_view<i8, CharTraitsI8>,
    ) -> pair<TreeConstIteratorStringBasicString, bool> {
        pair::<TreeConstIteratorStringBasicString, bool>::from_pair_move::<TreeIteratorI8CharTraits>(
            TreeI8CharTraitsVoid::__emplace_unique_9::<
                basic_string_view<i8, CharTraitsI8>,
                *mut basic_string_view<i8, CharTraitsI8>,
            >(&raw mut (*this).__tree, __args),
        )
    }
}
