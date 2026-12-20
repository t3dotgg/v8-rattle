//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/pair.h, third_party/libc++/src/include/__utility/try_key_extraction.h

use crate::lib::string::string;
use crate::lib::tuple::{get_mut_tuple_ref_2, tuple_0, tuple_1};
use crate::lib::utility::{PairStringValueTypeStringBasicString, __priority_tag_1, pair, piecewise_construct_t};

impl pair<string, string> {
    #[inline]
    pub unsafe fn from_pair_copy(__p: *const pair<string, string>) -> Self {
        Self { first: string::new_copy(&raw const (*__p).first), second: string::new_copy(&raw const (*__p).second) }
    }
}

pub unsafe fn __try_key_extraction_impl(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const string,
        *const piecewise_construct_t,
        *mut tuple_1<*const string>,
        *mut tuple_0,
    ) -> PairStringValueTypeStringBasicString
    + Copy,
    p3: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const string>,
        *mut tuple_0,
    ) -> PairStringValueTypeStringBasicString
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const string>,
    __tuple2: *mut tuple_0,
) -> PairStringValueTypeStringBasicString {
    __with_key(get_mut_tuple_ref_2::<string>(__tuple1), __pc, __tuple1, __tuple2)
}

/// This function tries extracting the given _KeyT from _Args...
/// If it succeeds to extract the key, it calls the `__with_key` function with the extracted key and all of the
/// arguments. Otherwise it calls the `__without_key` function with all of the arguments.
///
/// Both `__with_key` and `__without_key` must take all arguments by reference.
pub unsafe fn __try_key_extraction(
    __with_key: impl Fn(
        *const string,
        *const piecewise_construct_t,
        *mut tuple_1<*const string>,
        *mut tuple_0,
    ) -> PairStringValueTypeStringBasicString
    + Copy,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const string>,
        *mut tuple_0,
    ) -> PairStringValueTypeStringBasicString
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const string>,
    __args_3: *mut tuple_0,
) -> PairStringValueTypeStringBasicString {
    __try_key_extraction_impl(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_2, __args_3)
}
