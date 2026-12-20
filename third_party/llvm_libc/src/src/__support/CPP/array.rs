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
    pub data: [usize; N],
}

impl array<2> {
    #[inline]
    pub unsafe fn front_mut(this: *mut Self) -> *mut usize { &raw mut (*this).data[0] }

    #[inline]
    pub unsafe fn front(this: *const Self) -> *const usize { &raw const (*this).data[0] }

    #[inline]
    pub unsafe fn back(this: *const Self) -> *const usize { &raw const (*this).data[2 - 1] }
}

impl<const N: usize> array<N> {
    #[inline]
    pub unsafe fn back_mut(this: *mut Self) -> *mut usize { &raw mut (*this).data[N - 1] }

    #[inline]
    pub unsafe fn index_mut(this: *mut Self, index: usize) -> *mut usize {
        (&raw mut (*this).data as *mut usize).add(index)
    }

    #[inline]
    pub unsafe fn index(this: *const Self, index: usize) -> *const usize {
        (&raw const (*this).data as *const usize).add(index)
    }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> *const usize { &raw const (*this).data as *const usize }

    #[inline]
    pub unsafe fn end(this: *const Self) -> *const usize { (&raw const (*this).data as *const usize).add(N) }
}
