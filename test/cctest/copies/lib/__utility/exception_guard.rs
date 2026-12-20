//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/exception_guard.h

use crate::src::copies::lib::__vector::vector::{
    __Cr_vector_Node_ptr___destroy_vector_42e7e, vector_CodeEntry_ptr___destroy_vector,
};
use crate::test_::cctest::copies::lib::__memory::uninitialized_algorithms::{
    _AllocatorDestroyRangeReverse_3178, _AllocatorDestroyRangeReverse_3e90, _AllocatorDestroyRangeReverse_c261,
    _AllocatorDestroyRangeReverse_d007, _AllocatorDestroyRangeReverse_fe83,
};
use crate::test_::cctest::copies::lib::__vector::vector::{
    vector_4d61___destroy_vector, vector_ScriptData___destroy_vector, vector_ScriptIdAndContext___destroy_vector,
    vector_pair_u32_i32___destroy_vector,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_16cd {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_5c57 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_fe3b {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_b182 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_17f4 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_eae9c {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_a0ef4 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_043f6 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_e7da2 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_75609 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_a70e9 {
    pub __completed_: bool,
}

impl __exception_guard_noexceptions_16cd {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_3178) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_5c57 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_d007) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_fe3b {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_c261) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_b182 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_3e90) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_17f4 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_fe83) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_eae9c {
    #[inline]
    pub unsafe fn new(p1: vector_4d61___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_a0ef4 {
    #[inline]
    pub unsafe fn new(p1: vector_pair_u32_i32___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_043f6 {
    #[inline]
    pub unsafe fn new(p1: __Cr_vector_Node_ptr___destroy_vector_42e7e) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_e7da2 {
    #[inline]
    pub unsafe fn new(p1: vector_ScriptData___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_75609 {
    #[inline]
    pub unsafe fn new(p1: vector_ScriptIdAndContext___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_a70e9 {
    #[inline]
    pub unsafe fn new(p1: vector_CodeEntry_ptr___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_16cd {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_5c57 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_fe3b {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_b182 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_17f4 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_eae9c {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_a0ef4 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_043f6 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_e7da2 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_75609 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_a70e9 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

#[inline]
pub unsafe fn __make_exception_guard_8579(
    ret: *mut __exception_guard_noexceptions_16cd,
    __rollback: _AllocatorDestroyRangeReverse_3178,
) {
    *ret = __exception_guard_noexceptions_16cd::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_44e6(
    ret: *mut __exception_guard_noexceptions_5c57,
    __rollback: _AllocatorDestroyRangeReverse_d007,
) {
    *ret = __exception_guard_noexceptions_5c57::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_c0b3(
    ret: *mut __exception_guard_noexceptions_fe3b,
    __rollback: _AllocatorDestroyRangeReverse_c261,
) {
    *ret = __exception_guard_noexceptions_fe3b::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_1de0(
    ret: *mut __exception_guard_noexceptions_b182,
    __rollback: _AllocatorDestroyRangeReverse_3e90,
) {
    *ret = __exception_guard_noexceptions_b182::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_a58e(
    ret: *mut __exception_guard_noexceptions_17f4,
    __rollback: _AllocatorDestroyRangeReverse_fe83,
) {
    *ret = __exception_guard_noexceptions_17f4::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_53a23(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_eae9c,
    __rollback: vector_4d61___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_eae9c::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_99216(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_a0ef4,
    __rollback: vector_pair_u32_i32___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_a0ef4::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_429b2(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_043f6,
    __rollback: __Cr_vector_Node_ptr___destroy_vector_42e7e,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_043f6::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_6f435(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_e7da2,
    __rollback: vector_ScriptData___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_e7da2::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_11dfc(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_75609,
    __rollback: vector_ScriptIdAndContext___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_75609::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_ff5ee(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_a70e9,
    __rollback: vector_CodeEntry_ptr___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_a70e9::new(__rollback);
}
