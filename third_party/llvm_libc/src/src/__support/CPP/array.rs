//===-- A self contained equivalent of std::array ---------------*- C++ -*-===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/CPP/array.h

use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array<const N: usize> {
    pub data: [usize; N],
}

impl array<2> {
    #[inline]
    pub unsafe fn front_mut(&self) -> Ptr<usize> { self.data[0].p() }

    #[inline]
    pub unsafe fn front(&self) -> Ptr<usize> { self.data[0].p() }

    #[inline]
    pub unsafe fn back(&self) -> Ptr<usize> { self.data[2 - 1].p() }
}

impl<const N: usize> array<N> {
    #[inline]
    pub unsafe fn back_mut(&self) -> Ptr<usize> { self.data[N - 1].p() }

    #[inline]
    pub unsafe fn index_mut(&self, index: usize) -> Ptr<usize> { self.data.p().cast::<usize>().add(index) }

    #[inline]
    pub unsafe fn index(&self, index: usize) -> Ptr<usize> { self.data.p().cast::<usize>().add(index) }

    #[inline]
    pub unsafe fn begin(&self) -> Ptr<usize> { self.data.p().cast() }

    #[inline]
    pub unsafe fn end(&self) -> Ptr<usize> { self.data.p().cast::<usize>().add(N) }
}
