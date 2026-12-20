// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/move_iterator.h

use crate::lib::__iterator::iter_move::iter_move;
use crate::src::d8::async_hooks_wrapper::AsyncContext;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_AsyncContext_ptr_ptr {
    pub __current_: *mut *mut AsyncContext,
}

impl move_iterator_AsyncContext_ptr_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut *mut AsyncContext) -> Self { Self { __current_: __i } }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }

    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut AsyncContext { &raw const (*this).__current_ }

    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut AsyncContext {
        iter_move.call_AsyncContext_ptr_ptr_ref((*this).__current_)
    }
}

#[inline]
pub unsafe fn op_sub_b702(
    __x: *const move_iterator_AsyncContext_ptr_ptr,
    __y: *const move_iterator_AsyncContext_ptr_ptr,
) -> isize {
    rt::ptr_diff(*move_iterator_AsyncContext_ptr_ptr::base(__x), *move_iterator_AsyncContext_ptr_ptr::base(__y))
}
