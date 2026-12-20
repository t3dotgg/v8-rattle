//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__optional/comparison.h

use crate::lib::__optional::nullopt_t::nullopt_t;
use crate::lib::__optional::optional::{optional_i32, optional_string, optional_usize};
use crate::src::common::globals::RequestedGCKind;
use crate::src::copies::lib::__optional::optional::{optional_RequestedGCKind, optional_Tagged_Map};
use crate::src::objects::tagged::Tagged_Map;
use crate::test_::unittests::copies::lib::__optional::optional::{FakeH1Opt, FakeH2Opt};

#[inline]
pub unsafe fn op_eq_usize_usize_0_optional_usize_ref(__x: *const optional_usize, __y: *const optional_usize) -> bool {
    if (*__x).__Cr_to_bool_const_8ddb6() != (*__y).__Cr_to_bool_const_8ddb6() {
        return false;
    }
    if !(*__x).__Cr_to_bool_const_8ddb6() {
        return true;
    }
    *optional_usize::__Cr_op_deref_const_fee27(__x) == *optional_usize::__Cr_op_deref_const_fee27(__y)
}

#[inline]
pub unsafe fn op_eq_FakeH1_FakeH1_0(__x: *const FakeH1Opt, __y: *const FakeH1Opt) -> bool {
    if (*__x).to_bool() != (*__y).to_bool() {
        return false;
    }
    if !(*__x).to_bool() {
        return true;
    }
    (*FakeH1Opt::op_deref(__x)).op_eq(*FakeH1Opt::op_deref(__y))
}

#[inline]
pub unsafe fn op_eq_FakeH2_FakeH2_0(__x: *const FakeH2Opt, __y: *const FakeH2Opt) -> bool {
    if (*__x).to_bool() != (*__y).to_bool() {
        return false;
    }
    if !(*__x).to_bool() {
        return true;
    }
    (*FakeH2Opt::op_deref(__x)).op_eq(*FakeH2Opt::op_deref(__y))
}

#[inline]
pub unsafe fn op_eq_string(__x: *const optional_string, p2: nullopt_t) -> bool {
    !optional_string::__Cr_to_bool_const_a2d0d(__x)
}

#[inline]
pub unsafe fn op_eq_usize(__x: optional_usize, p2: nullopt_t) -> bool { !__x.__Cr_to_bool_const_8ddb6() }

#[inline]
pub unsafe fn op_eq_RequestedGCKind(__x: optional_RequestedGCKind, p2: nullopt_t) -> bool { !__x.to_bool() }

#[inline]
pub unsafe fn op_eq_usize_usize_0(__x: *const optional_usize, __v: *const usize) -> bool {
    if (*__x).base.base.base.base.base.__Cr_has_value_const_914d6() {
        return *optional_usize::__Cr_op_deref_const_fee27(__x) == *__v;
    }
    false
}

#[inline]
pub unsafe fn op_eq_RequestedGCKind_4218(__x: *const optional_RequestedGCKind, __v: *const RequestedGCKind) -> bool {
    if (*__x).base.base.base.base.base.has_value() {
        return *optional_RequestedGCKind::op_deref_const(__x) == *__v;
    }
    false
}

#[inline]
pub unsafe fn op_eq_Tagged_Map_Tagged_Map_0(__x: *const optional_Tagged_Map, __v: *const Tagged_Map) -> bool {
    if (*__x).base.base.base.base.base.has_value() {
        return (*optional_Tagged_Map::op_deref_const(__x)).base.base.op_eq_1_usize((*__v).base.base);
    }
    false
}

#[inline]
pub unsafe fn op_eq_u32_usize_0(__v: *const u32, __x: *const optional_usize) -> bool {
    if (*__x).base.base.base.base.base.__Cr_has_value_const_914d6() {
        return *__v as usize == *optional_usize::__Cr_op_deref_const_fee27(__x);
    }
    false
}

#[inline]
pub unsafe fn op_ne_i32_i32_0(__x: *const optional_i32, __v: *const i32) -> bool {
    if (*__x).base.base.base.base.base.__Cr_has_value_const_aec2f() {
        return *optional_i32::__Cr_op_deref_const_d203b(__x) != *__v;
    }
    true
}
