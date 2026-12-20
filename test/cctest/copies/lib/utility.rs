//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/pair.h, third_party/libc++/src/include/__utility/try_key_extraction.h

use crate::lib::hash_table::{
    HashIteratorU32HashNodePtr, HashTableEmplaceUniqueClosureNodeType, HashTableEmplaceUniqueClosureNodeType_2,
};
use crate::lib::utility::{PriorityTag1, pair};
use crate::test_::cctest::test_sampler_api::CodeEventEntry;

impl rt::Destroy for pair<*const rt::c_void, CodeEventEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<*const rt::c_void, CodeEventEntry>) {
        pair::<*const rt::c_void, CodeEventEntry>::destroy::<(), 0>(this)
    }
}

#[inline]
pub unsafe fn make_pair(
    ret: *mut pair<*const rt::c_void, CodeEventEntry>,
    __t1: *const rt::c_void,
    __t2: *mut CodeEventEntry,
) {
    pair::<*const rt::c_void, CodeEventEntry>::construct_with_u1_ref_2::<0>(ret, __t1, __t2);
}

pub unsafe fn __try_key_extraction_impl(
    p1: PriorityTag1,
    __with_key: HashTableEmplaceUniqueClosureNodeType,
    p3: HashTableEmplaceUniqueClosureNodeType_2,
    __arg: *const u32,
) -> pair<HashIteratorU32HashNodePtr, bool> {
    HashTableEmplaceUniqueClosureNodeType::call_u32(&raw const __with_key, __arg, __arg)
}

/// This function tries extracting the given _KeyT from _Args...
/// If it succeeds to extract the key, it calls the `__with_key` function with the extracted key and all of the
/// arguments. Otherwise it calls the `__without_key` function with all of the arguments.
///
/// Both `__with_key` and `__without_key` must take all arguments by reference.
pub unsafe fn __try_key_extraction(
    __with_key: HashTableEmplaceUniqueClosureNodeType,
    __without_key: HashTableEmplaceUniqueClosureNodeType_2,
    __args: *const u32,
) -> pair<HashIteratorU32HashNodePtr, bool> {
    __try_key_extraction_impl(rt::zeroed!(PriorityTag1), __with_key, __without_key, __args)
}
