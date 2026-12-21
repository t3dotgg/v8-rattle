//===-- A simple sign type --------------------------------------*- C++ -*-===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/sign.h

use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

/// A type to interact with signed arithmetic types.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Sign {
    pub is_negative: bool,
}

impl Sign {
    #[inline]
    pub unsafe fn is_pos(self) -> bool { !self.is_negative }

    #[inline]
    pub unsafe fn is_neg(self) -> bool { self.is_negative }
}

#[inline]
pub unsafe fn eq(a: Sign, b: Sign) -> bool { a.is_negative == b.is_negative }

#[inline]
pub unsafe fn ne(a: Sign, b: Sign) -> bool { !eq(a, b) }

impl Sign {
    #[inline]
    pub unsafe fn negate(self) -> Self { Self::new(!self.is_negative) }

    #[inline]
    pub unsafe fn new(is_negative: bool) -> Self { Self { is_negative } }

    pub const NEG: Self = Self { is_negative: true };

    pub const POS: Self = Self { is_negative: false };
}
