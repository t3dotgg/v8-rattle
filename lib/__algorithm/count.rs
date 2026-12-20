// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/count.h

use crate::lib::__bit::invert_if::{__invert_if_0_usize, __invert_if_1_usize};
use crate::lib::__bit::popcount::__popcount_usize;
use crate::lib::__bit_reference::{__bit_iterator___bitset_1_8_1, __middle_mask_usize, __trailing_mask_usize, op_sub};
use crate::lib::__functional::identity::__identity;
use crate::src::builtins::builtins::Builtin;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::copies::lib::__type_traits::invoke::{
    __Cr___invoke___identity_ref_u8_ref___identity_ref_u8_ref_88_f37ee, __invoke___identity_ref_Builtin_ref,
    __invoke___identity_ref_OpIndex_ref, __invoke___identity_ref_ValueType_ref,
};
use crate::src::wasm::value_type::ValueType;

// generic implementation
#[inline]
pub unsafe fn __count_3602(
    mut __first: *const Builtin,
    __last: *const Builtin,
    __value: *const Builtin,
    __proj: __identity,
) -> isize {
    let mut r: isize = 0;
    while __first != __last {
        if *__invoke___identity_ref_Builtin_ref(__proj, __first) == *__value {
            r = r.wrapping_add(1);
        }
        __first = __first.add(1);
    }
    r
}

#[inline]
pub unsafe fn __count_c0f1(
    mut __first: *const OpIndex,
    __last: *const OpIndex,
    __value: *const OpIndex,
    __proj: __identity,
) -> isize {
    let mut r: isize = 0;
    while __first != __last {
        if (*__invoke___identity_ref_OpIndex_ref(__proj, __first)).op_eq(*__value) {
            r = r.wrapping_add(1);
        }
        __first = __first.add(1);
    }
    r
}

#[inline]
pub unsafe fn __count_7c31(
    mut __first: *const ValueType,
    __last: *const ValueType,
    __value: *const ValueType,
    __proj: __identity,
) -> isize {
    let mut r: isize = 0;
    while __first != __last {
        if (*__invoke___identity_ref_ValueType_ref(__proj, __first)).op_eq(*__value) {
            r = r.wrapping_add(1);
        }
        __first = __first.add(1);
    }
    r
}

#[inline]
pub unsafe fn __count_d44f(mut __first: *mut u8, __last: *mut u8, __value: *const i32, __proj: __identity) -> isize {
    let mut r: isize = 0;
    while __first != __last {
        if *__Cr___invoke___identity_ref_u8_ref___identity_ref_u8_ref_88_f37ee(__proj, __first) as i32 == *__value {
            r = r.wrapping_add(1);
        }
        __first = __first.add(1);
    }
    r
}

// __bit_iterator implementation
#[inline]
pub unsafe fn __count_bool_0___bitset_1_8_1(mut __first: __bit_iterator___bitset_1_8_1, mut __n: usize) -> isize {
    let bits_per_word: i32 = 64;
    let mut r: isize = 0;
    // do first partial word
    if __first.__ctz_ != 0 {
        let clz_f = (bits_per_word as u32).wrapping_sub(__first.__ctz_) as usize;
        let dn: usize = clz_f.min(__n);
        let m = __middle_mask_usize(clz_f.wrapping_sub(dn) as u32, __first.__ctz_);
        r = __popcount_usize(__invert_if_1_usize(*__first.__seg_) & m) as isize;
        __n = __n.wrapping_sub(dn);
        __first.__seg_ = __first.__seg_.add(1);
    }
    // do middle whole words
    while __n >= bits_per_word as usize {
        r = r.wrapping_add(__popcount_usize(__invert_if_1_usize(*__first.__seg_)) as isize);
        __first.__seg_ = __first.__seg_.add(1);
        __n = __n.wrapping_sub(bits_per_word as usize);
    }
    // do last partial word
    if __n > 0 {
        let m_2 = __trailing_mask_usize((bits_per_word as usize).wrapping_sub(__n) as u32);
        r = r.wrapping_add(__popcount_usize(__invert_if_1_usize(*__first.__seg_) & m_2) as isize);
    }
    r
}

#[inline]
pub unsafe fn __count_bool_1___bitset_1_8_1(mut __first: __bit_iterator___bitset_1_8_1, mut __n: usize) -> isize {
    let bits_per_word: i32 = 64;
    let mut r: isize = 0;
    // do first partial word
    if __first.__ctz_ != 0 {
        let clz_f = (bits_per_word as u32).wrapping_sub(__first.__ctz_) as usize;
        let dn: usize = clz_f.min(__n);
        let m = __middle_mask_usize(clz_f.wrapping_sub(dn) as u32, __first.__ctz_);
        r = __popcount_usize(__invert_if_0_usize(*__first.__seg_) & m) as isize;
        __n = __n.wrapping_sub(dn);
        __first.__seg_ = __first.__seg_.add(1);
    }
    // do middle whole words
    while __n >= bits_per_word as usize {
        r = r.wrapping_add(__popcount_usize(__invert_if_0_usize(*__first.__seg_)) as isize);
        __first.__seg_ = __first.__seg_.add(1);
        __n = __n.wrapping_sub(bits_per_word as usize);
    }
    // do last partial word
    if __n > 0 {
        let m_2 = __trailing_mask_usize((bits_per_word as usize).wrapping_sub(__n) as u32);
        r = r.wrapping_add(__popcount_usize(__invert_if_0_usize(*__first.__seg_) & m_2) as isize);
    }
    r
}

#[inline]
pub unsafe fn __count_c2df(
    __first: __bit_iterator___bitset_1_8_1,
    __last: __bit_iterator___bitset_1_8_1,
    __value: bool,
    p4: __identity,
) -> isize {
    if __value {
        return __count_bool_1___bitset_1_8_1(__first, op_sub(__last, __first) as usize);
    }
    __count_bool_0___bitset_1_8_1(__first, op_sub(__last, __first) as usize)
}

#[inline]
pub unsafe fn count_const_Builtin_ptr_Builtin(
    __first: *const Builtin,
    __last: *const Builtin,
    __value: *const Builtin,
) -> isize {
    let proj = rt::room!(__identity);
    __count_3602(__first, __last, __value, proj)
}

#[inline]
pub unsafe fn count_const_OpIndex_ptr_OpIndex(
    __first: *const OpIndex,
    __last: *const OpIndex,
    __value: *const OpIndex,
) -> isize {
    let proj = rt::room!(__identity);
    __count_c0f1(__first, __last, __value, proj)
}

#[inline]
pub unsafe fn count_const_ValueType_ptr_ValueType(
    __first: *const ValueType,
    __last: *const ValueType,
    __value: *const ValueType,
) -> isize {
    let proj = rt::room!(__identity);
    __count_7c31(__first, __last, __value, proj)
}

#[inline]
pub unsafe fn count_ba9f(
    __first: __bit_iterator___bitset_1_8_1,
    __last: __bit_iterator___bitset_1_8_1,
    __value: bool,
) -> isize {
    let proj = rt::room!(__identity);
    __count_c2df(__first, __last, __value, proj)
}

#[inline]
pub unsafe fn count_u8_ptr_i32(__first: *mut u8, __last: *mut u8, __value: *const i32) -> isize {
    let proj = rt::room!(__identity);
    __count_d44f(__first, __last, __value, proj)
}
