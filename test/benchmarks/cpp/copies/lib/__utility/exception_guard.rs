//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/exception_guard.h

use crate::src::copies::lib::__vector::vector::vector_thread___destroy_vector;
use crate::test_::benchmarks::cpp::copies::lib::__memory::uninitialized_algorithms::{
    _AllocatorDestroyRangeReverse_8874, _AllocatorDestroyRangeReverse_94a1, _AllocatorDestroyRangeReverse_a7f8,
    _AllocatorDestroyRangeReverse_allocator_Run_Run_ptr, _AllocatorDestroyRangeReverse_d051,
};
use crate::test_::benchmarks::cpp::copies::lib::__vector::vector::{
    vector_BigO___destroy_vector, vector_vector_isize___destroy_vector,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_8ab2 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_6923 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_243d {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_29b3 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_bb79 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_69027 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_fe1ae {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_7ac87 {
    pub __completed_: bool,
}

impl __exception_guard_noexceptions_8ab2 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_allocator_Run_Run_ptr) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_6923 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_a7f8) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_243d {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_d051) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_29b3 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_8874) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_bb79 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_94a1) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_69027 {
    #[inline]
    pub unsafe fn new(p1: vector_BigO___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_fe1ae {
    #[inline]
    pub unsafe fn new(p1: vector_thread___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_7ac87 {
    #[inline]
    pub unsafe fn new(p1: vector_vector_isize___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_8ab2 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_6923 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_243d {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_29b3 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_bb79 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_69027 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_fe1ae {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_7ac87 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

#[inline]
pub unsafe fn __make_exception_guard_0e9a(
    ret: *mut __exception_guard_noexceptions_8ab2,
    __rollback: _AllocatorDestroyRangeReverse_allocator_Run_Run_ptr,
) {
    *ret = __exception_guard_noexceptions_8ab2::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_d321(
    ret: *mut __exception_guard_noexceptions_6923,
    __rollback: _AllocatorDestroyRangeReverse_a7f8,
) {
    *ret = __exception_guard_noexceptions_6923::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_5acd(
    ret: *mut __exception_guard_noexceptions_243d,
    __rollback: _AllocatorDestroyRangeReverse_d051,
) {
    *ret = __exception_guard_noexceptions_243d::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_26cd(
    ret: *mut __exception_guard_noexceptions_29b3,
    __rollback: _AllocatorDestroyRangeReverse_8874,
) {
    *ret = __exception_guard_noexceptions_29b3::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_2d06(
    ret: *mut __exception_guard_noexceptions_bb79,
    __rollback: _AllocatorDestroyRangeReverse_94a1,
) {
    *ret = __exception_guard_noexceptions_bb79::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_474a4(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_69027,
    __rollback: vector_BigO___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_69027::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_53402(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_fe1ae,
    __rollback: vector_thread___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_fe1ae::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_e24b5(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_7ac87,
    __rollback: vector_vector_isize___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_7ac87::new(__rollback);
}
