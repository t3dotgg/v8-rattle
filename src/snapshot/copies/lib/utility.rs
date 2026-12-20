//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/pair.h, third_party/libc++/src/include/__utility/try_key_extraction.h

use crate::lib::list::ListRootIndex;
use crate::lib::memory::allocator;
use crate::lib::string::basic_string;
use crate::lib::tree::{TreeEmplaceUniqueClosureI32String, TreeEmplaceUniqueClosureI32String_2, TreeIteratorI32String};
use crate::lib::utility::{PairStringBasicStringConstI32, PriorityTag0, pair};

impl pair<u32, ListRootIndex> {
    #[inline]
    pub unsafe fn destroy_root_index(this: *mut Self) { ListRootIndex::destroy(&raw mut (*this).second); }
}

impl PairStringBasicStringConstI32 {
    #[inline]
    pub unsafe fn construct_from_pair_i32(this: *mut Self, __p: *mut pair<*const i8, i32>) {
        <basic_string<i8>>::construct_with_s(&raw mut (*this).first, (*__p).first, rt::zeroed!(allocator<i8>));
        (*this).second = (*__p).second;
    }
}

pub unsafe fn __try_key_extraction_impl(
    p1: PriorityTag0,
    p2: TreeEmplaceUniqueClosureI32String,
    __without_key: TreeEmplaceUniqueClosureI32String_2,
    __args: *mut *const i8,
    __args_5: *mut i32,
) -> pair<TreeIteratorI32String, bool> {
    TreeEmplaceUniqueClosureI32String_2::call_str(&raw const __without_key, __args, __args_5)
}

/// This function tries extracting the given _KeyT from _Args...
/// If it succeeds to extract the key, it calls the `__with_key` function with the extracted key and all of the
/// arguments. Otherwise it calls the `__without_key` function with all of the arguments.
///
/// Both `__with_key` and `__without_key` must take all arguments by reference.
pub unsafe fn __try_key_extraction(
    __with_key: TreeEmplaceUniqueClosureI32String,
    __without_key: TreeEmplaceUniqueClosureI32String_2,
    __args: *mut *const i8,
    __args_4: *mut i32,
) -> pair<TreeIteratorI32String, bool> {
    __try_key_extraction_impl(PriorityTag0 { _empty: 0 }, __with_key, __without_key, __args, __args_4)
}
