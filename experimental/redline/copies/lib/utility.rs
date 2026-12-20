//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/pair.h, third_party/libc++/src/include/__utility/try_key_extraction.h

use crate::experimental::redline::core_::builder::BindingInfo;
use crate::lib::map::MapUsizeString;
use crate::lib::memory::allocator;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tree::{TreeInsertRangeUniqueClosureU32PtrWrapIter, TreeInsertRangeUniqueClosureU32PtrWrapIter_2};
use crate::lib::tuple::{TupleStringViewMove, get_0, tuple};
use crate::lib::utility::{
    IntegerSequence0_3, PairStringBasicStringConstHit, PairStringBasicStringConstStringBasicStringConst,
    PairStringBasicStringConstStringMapUsize, PairStringViewBasicStringViewConstBindingInfo, PriorityTag1, pair,
    piecewise_construct_t,
};
use crate::lib::vector::VectorHit;

impl PairStringBasicStringConstStringMapUsize {
    #[inline]
    pub unsafe fn destroy_string_map(this: *mut Self) {
        MapUsizeString::destroy_7(&raw mut (*this).second);
        <basic_string<i8>>::destroy(&raw mut (*this).first);
    }
}

impl PairStringBasicStringConstHit {
    #[inline]
    pub unsafe fn destroy_hit(this: *mut Self) {
        VectorHit::destroy_2(&raw mut (*this).second);
        <basic_string<i8>>::destroy(&raw mut (*this).first);
    }
}

impl PairStringBasicStringConstStringBasicStringConst {
    #[inline]
    pub unsafe fn construct_with_u1_string_i8(this: *mut Self, __u1: *const [i8; 7], __u2: *const basic_string<i8>) {
        <basic_string<i8>>::construct_with_s(&raw mut (*this).first, __u1 as *const i8, rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::construct_copy(&raw mut (*this).second, __u2);
    }

    #[inline]
    pub unsafe fn construct_with_u1_string_ref_i8(this: *mut Self, __u1: *const [i8; 9], __u2: *mut basic_string<i8>) {
        <basic_string<i8>>::construct_with_s(&raw mut (*this).first, __u1 as *const i8, rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::construct_copy(&raw mut (*this).second, __u2);
    }

    #[inline]
    pub unsafe fn construct_with_u1_string_ref_string(
        this: *mut Self,
        __u1: *const basic_string<i8>,
        __u2: *mut basic_string<i8>,
    ) {
        <basic_string<i8>>::construct_copy(&raw mut (*this).first, __u1);
        <basic_string<i8>>::construct_copy(&raw mut (*this).second, __u2);
    }
}

impl pair<u32, u8> {
    #[inline]
    pub unsafe fn with_u1_i32_u32(__u1: i32, __u2: i32) -> Self { Self { first: __u1 as u32, second: __u2 as u8 } }
}

impl PairStringViewBasicStringViewConstBindingInfo {
    #[inline]
    pub unsafe fn with_piecewise_construct_t_string_view(
        p1: piecewise_construct_t,
        __first_args: *mut TupleStringViewMove,
        __second_args: *mut tuple<*mut BindingInfo>,
        p4: IntegerSequence0_3,
        p5: IntegerSequence0_3,
    ) -> Self {
        Self {
            first: *get_0::<*mut basic_string_view<i8, CharTraitsI8>>(__first_args),
            second: BindingInfo::new_move(get_0::<*mut BindingInfo>(__second_args)),
        }
    }
}

pub unsafe fn __try_key_extraction_impl(
    p1: PriorityTag1,
    __with_key: TreeInsertRangeUniqueClosureU32PtrWrapIter,
    p3: TreeInsertRangeUniqueClosureU32PtrWrapIter_2,
    __arg: *mut u32,
) {
    TreeInsertRangeUniqueClosureU32PtrWrapIter::call_u32_ptr___wrap_iter(&raw const __with_key, __arg, __arg);
}
