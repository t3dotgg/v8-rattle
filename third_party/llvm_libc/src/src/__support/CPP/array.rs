//===-- A self contained equivalent of std::array ---------------*- C++ -*-===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/CPP/array.h

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array<const N: usize> {
    pub Data: [usize; N],
}

impl array<2> {
    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut usize { &raw mut (*this).Data[0] }

    #[inline]
    pub unsafe fn front_const(this: *const Self) -> *const usize { &raw const (*this).Data[0] }

    #[inline]
    pub unsafe fn back_const(this: *const Self) -> *const usize { &raw const (*this).Data[1] }
}

impl<const N: usize> array<N> {
    #[inline]
    pub unsafe fn back<const M: usize>(this: *mut Self) -> *mut usize { &raw mut (*this).Data[M] }

    #[inline]
    pub unsafe fn op_index(this: *mut Self, Index: usize) -> *mut usize {
        (&raw mut (*this).Data as *mut usize).add(Index)
    }

    #[inline]
    pub unsafe fn op_index_const(this: *const Self, Index: usize) -> *const usize {
        (&raw const (*this).Data as *const usize).add(Index)
    }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> *const usize { &raw const (*this).Data as *const usize }

    #[inline]
    pub unsafe fn end(this: *const Self) -> *const usize { (&raw const (*this).Data as *const usize).add(N) }
}
