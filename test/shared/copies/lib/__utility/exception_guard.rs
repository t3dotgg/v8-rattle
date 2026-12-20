//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/exception_guard.h

use crate::test_::shared::copies::lib::__memory::uninitialized_algorithms::{
    _AllocatorDestroyRangeReverse_2bd5, _AllocatorDestroyRangeReverse_allocator_Chunk_Chunk_ptr,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_bf9e {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_cfef {
    pub __completed_: bool,
}

impl __exception_guard_noexceptions_bf9e {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_2bd5) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_cfef {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_allocator_Chunk_Chunk_ptr) -> Self {
        Self { __completed_: false }
    }
}

impl __exception_guard_noexceptions_bf9e {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_cfef {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

#[inline]
pub unsafe fn __make_exception_guard_d183(
    ret: *mut __exception_guard_noexceptions_bf9e,
    __rollback: _AllocatorDestroyRangeReverse_2bd5,
) {
    *ret = __exception_guard_noexceptions_bf9e::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_b844(
    ret: *mut __exception_guard_noexceptions_cfef,
    __rollback: _AllocatorDestroyRangeReverse_allocator_Chunk_Chunk_ptr,
) {
    *ret = __exception_guard_noexceptions_cfef::new(__rollback);
}
