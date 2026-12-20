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

use crate::lib::functional::LessVoid;
use crate::lib::memory::allocator;
use crate::lib::set::SetStringVoid;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tree::{__tree, __tree_iterator, __tree_node};
use crate::lib::utility::PairStringTreeConstIterator;

impl SetStringVoid {
    // modifiers:

    #[inline]
    pub unsafe fn emplace(this: *mut Self, __args: *mut string_view) -> PairStringTreeConstIterator {
        PairStringTreeConstIterator::from_pair::<__tree_iterator<string, *mut __tree_node<string, string>>>(
            __tree::<string, LessVoid, allocator<string>>::__emplace_unique_string_basic_string_void(
                &raw mut (*this).__tree,
                __args,
            ),
        )
    }
}
