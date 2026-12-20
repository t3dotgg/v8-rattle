//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/exception_guard.h

use crate::src::copies::lib::__vector::vector::__Cr_vector_shared_ptr_BackingStore___destroy_vector_b4447;
use crate::src::d8::copies::lib::__memory::uninitialized_algorithms::{
    _AllocatorDestroyRangeReverse_3e17, _AllocatorDestroyRangeReverse_50d9, _AllocatorDestroyRangeReverse_673d,
    _AllocatorDestroyRangeReverse_8ad0, _AllocatorDestroyRangeReverse_a04a, _AllocatorDestroyRangeReverse_a10d,
    _AllocatorDestroyRangeReverse_allocator_Realm_Realm_ptr, _AllocatorDestroyRangeReverse_b120,
    _AllocatorDestroyRangeReverse_c4bc,
};
use crate::src::d8::copies::lib::__vector::vector::vector_pair_string_Counter_ptr___destroy_vector;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_d065 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_6e9a {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_6b2b {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_c6f3 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_b18c {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_16c8 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_14b4 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_90c4 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_5555 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_ec0bb {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_365ae {
    pub __completed_: bool,
}

impl __exception_guard_noexceptions_d065 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_673d) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_6e9a {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_a10d) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_6b2b {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_b120) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_c6f3 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_3e17) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_b18c {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_8ad0) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_16c8 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_50d9) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_14b4 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_c4bc) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_90c4 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_a04a) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_5555 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_allocator_Realm_Realm_ptr) -> Self {
        Self { __completed_: false }
    }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_ec0bb {
    #[inline]
    pub unsafe fn new(p1: vector_pair_string_Counter_ptr___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_365ae {
    #[inline]
    pub unsafe fn new(p1: __Cr_vector_shared_ptr_BackingStore___destroy_vector_b4447) -> Self {
        Self { __completed_: false }
    }
}

impl __exception_guard_noexceptions_d065 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_6e9a {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_6b2b {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_c6f3 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_b18c {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_16c8 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_14b4 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_90c4 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_5555 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_ec0bb {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_365ae {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

#[inline]
pub unsafe fn __make_exception_guard_2714(
    ret: *mut __exception_guard_noexceptions_d065,
    __rollback: _AllocatorDestroyRangeReverse_673d,
) {
    *ret = __exception_guard_noexceptions_d065::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_cef1(
    ret: *mut __exception_guard_noexceptions_6e9a,
    __rollback: _AllocatorDestroyRangeReverse_a10d,
) {
    *ret = __exception_guard_noexceptions_6e9a::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_9766(
    ret: *mut __exception_guard_noexceptions_6b2b,
    __rollback: _AllocatorDestroyRangeReverse_b120,
) {
    *ret = __exception_guard_noexceptions_6b2b::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_5200(
    ret: *mut __exception_guard_noexceptions_c6f3,
    __rollback: _AllocatorDestroyRangeReverse_3e17,
) {
    *ret = __exception_guard_noexceptions_c6f3::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_0e61(
    ret: *mut __exception_guard_noexceptions_b18c,
    __rollback: _AllocatorDestroyRangeReverse_8ad0,
) {
    *ret = __exception_guard_noexceptions_b18c::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_6553(
    ret: *mut __exception_guard_noexceptions_16c8,
    __rollback: _AllocatorDestroyRangeReverse_50d9,
) {
    *ret = __exception_guard_noexceptions_16c8::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_6d5d(
    ret: *mut __exception_guard_noexceptions_14b4,
    __rollback: _AllocatorDestroyRangeReverse_c4bc,
) {
    *ret = __exception_guard_noexceptions_14b4::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_245a(
    ret: *mut __exception_guard_noexceptions_90c4,
    __rollback: _AllocatorDestroyRangeReverse_a04a,
) {
    *ret = __exception_guard_noexceptions_90c4::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_df39(
    ret: *mut __exception_guard_noexceptions_5555,
    __rollback: _AllocatorDestroyRangeReverse_allocator_Realm_Realm_ptr,
) {
    *ret = __exception_guard_noexceptions_5555::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_a5ee6(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_ec0bb,
    __rollback: vector_pair_string_Counter_ptr___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_ec0bb::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_ccd00(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_365ae,
    __rollback: __Cr_vector_shared_ptr_BackingStore___destroy_vector_b4447,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_365ae::new(__rollback);
}
