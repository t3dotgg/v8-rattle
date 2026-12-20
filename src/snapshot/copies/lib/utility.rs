//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/pair.h, third_party/libc++/src/include/__utility/try_key_extraction.h

use crate::lib::list::list;
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::tuple::{get_mut_tuple_ref_2, tuple_0, tuple_1};
use crate::lib::utility::{
    PairStringValueTypeI32, PairU32ConstRootIndex, PairU32ValueTypeRootIndex, __priority_tag_0, __priority_tag_1, pair,
    piecewise_construct_t,
};
use crate::src::roots::roots::RootIndex;

impl PairU32ConstRootIndex {
    #[inline]
    pub unsafe fn destroy_root_index(this: *mut Self) {
        list::<RootIndex, allocator<RootIndex>>::destroy(&raw mut (*this).second);
    }
}

impl pair<string, i32> {
    #[inline]
    pub unsafe fn from_pair(__p: *mut pair<*const i8, i32>) -> Self {
        Self { first: string::with_s((*__p).first, rt::zeroed!(allocator<i8>)), second: (*__p).second }
    }
}

pub unsafe fn __try_key_extraction_impl_ref(
    p1: __priority_tag_0,
    p2: impl Fn(*const string, *mut *const i8, *mut i32) -> PairStringValueTypeI32 + Copy,
    __without_key: impl Fn(*mut *const i8, *mut i32) -> PairStringValueTypeI32 + Copy,
    __args: *mut *const i8,
    __args_2: *mut i32,
) -> PairStringValueTypeI32 {
    __without_key(__args, __args_2)
}

pub unsafe fn __try_key_extraction_impl_pair(
    p1: __priority_tag_0,
    p2: impl Fn(*const string, *mut pair<*const i8, i32>) -> PairStringValueTypeI32 + Copy,
    __without_key: impl Fn(*mut pair<*const i8, i32>) -> PairStringValueTypeI32 + Copy,
    __args: *mut pair<*const i8, i32>,
) -> PairStringValueTypeI32 {
    __without_key(__args)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const u32,
        *const piecewise_construct_t,
        *mut tuple_1<*const u32>,
        *mut tuple_0,
    ) -> PairU32ValueTypeRootIndex
    + Copy,
    p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const u32>, *mut tuple_0) -> PairU32ValueTypeRootIndex + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const u32>,
    __tuple2: *mut tuple_0,
) -> PairU32ValueTypeRootIndex {
    __with_key(get_mut_tuple_ref_2::<u32>(__tuple1), __pc, __tuple1, __tuple2)
}

/// This function tries extracting the given _KeyT from _Args...
/// If it succeeds to extract the key, it calls the `__with_key` function with the extracted key and all of the
/// arguments. Otherwise it calls the `__without_key` function with all of the arguments.
///
/// Both `__with_key` and `__without_key` must take all arguments by reference.
pub unsafe fn __try_key_extraction_str_ref(
    __with_key: impl Fn(*const string, *mut *const i8, *mut i32) -> PairStringValueTypeI32 + Copy,
    __without_key: impl Fn(*mut *const i8, *mut i32) -> PairStringValueTypeI32 + Copy,
    __args: *mut *const i8,
    __args_2: *mut i32,
) -> PairStringValueTypeI32 {
    __try_key_extraction_impl_ref(__priority_tag_0 { _empty: 0 }, __with_key, __without_key, __args, __args_2)
}

pub unsafe fn __try_key_extraction_str_pair(
    __with_key: impl Fn(*const string, *mut pair<*const i8, i32>) -> PairStringValueTypeI32 + Copy,
    __without_key: impl Fn(*mut pair<*const i8, i32>) -> PairStringValueTypeI32 + Copy,
    __args: *mut pair<*const i8, i32>,
) -> PairStringValueTypeI32 {
    __try_key_extraction_impl_pair(__priority_tag_0 { _empty: 0 }, __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_piecewise_construct_t(
    __with_key: impl Fn(
        *const u32,
        *const piecewise_construct_t,
        *mut tuple_1<*const u32>,
        *mut tuple_0,
    ) -> PairU32ValueTypeRootIndex
    + Copy,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const u32>,
        *mut tuple_0,
    ) -> PairU32ValueTypeRootIndex
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const u32>,
    __args_3: *mut tuple_0,
) -> PairU32ValueTypeRootIndex {
    __try_key_extraction_impl_piecewise_construct_t(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}
