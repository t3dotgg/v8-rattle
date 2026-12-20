//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/exception_guard.h

use crate::src::builtins::copies::lib::__memory::uninitialized_algorithms::_AllocatorDestroyRangeReverse_f62a;
use crate::src::copies::lib::__vector::vector::vector_pair_const_i8_ptr_i32___destroy_vector;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_dd57 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions___destroy_vector {
    pub __completed_: bool,
}

impl __exception_guard_noexceptions_dd57 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_f62a) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions___destroy_vector {
    #[inline]
    pub unsafe fn new(p1: vector_pair_const_i8_ptr_i32___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_dd57 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions___destroy_vector {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

#[inline]
pub unsafe fn __make_exception_guard_bf85(
    ret: *mut __exception_guard_noexceptions_dd57,
    __rollback: _AllocatorDestroyRangeReverse_f62a,
) {
    *ret = __exception_guard_noexceptions_dd57::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard___destroy_vector(
    ret: *mut __exception_guard_noexceptions___destroy_vector,
    __rollback: vector_pair_const_i8_ptr_i32___destroy_vector,
) {
    *ret = __exception_guard_noexceptions___destroy_vector::new(__rollback);
}
