//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/exception_guard.h

use crate::tools::debug_helper::copies::lib::__memory::uninitialized_algorithms::_AllocatorDestroyRangeReverse_7794;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_c333 {
    pub __completed_: bool,
}

impl __exception_guard_noexceptions_c333 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_7794) -> Self { Self { __completed_: false } }

    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

#[inline]
pub unsafe fn __make_exception_guard_6dc8(
    ret: *mut __exception_guard_noexceptions_c333,
    __rollback: _AllocatorDestroyRangeReverse_7794,
) {
    *ret = __exception_guard_noexceptions_c333::new(__rollback);
}
