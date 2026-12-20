// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/flags.h

use crate::test_::cctest::cctest::ApiCheckerResult;

// The Flags class provides a type-safe way of storing OR-combinations of enum
// values.
//
// The traditional C++ approach for storing OR-combinations of enum values is to
// use an int or unsigned int variable. The inconvenience with this approach is
// that there's no type checking at all; any enum value can be OR'd with any
// other enum value and passed on to a function that takes an int or unsigned
// int.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiCheckerResultFlags {
    pub mask_: u8,
}

impl ApiCheckerResultFlags {
    #[inline]
    pub unsafe fn new_ApiCheckerResult(flag: ApiCheckerResult) -> Self { Self { mask_: flag } }

    #[inline]
    pub unsafe fn new(mask: u8) -> Self { Self { mask_: mask } }

    #[inline]
    pub unsafe fn op_eq(self, flag: ApiCheckerResult) -> bool { self.mask_ == flag }
}

#[inline]
pub unsafe fn op_and_ApiCheckerResultFlags_ref(
    flags1: ApiCheckerResultFlags,
    flags2: ApiCheckerResultFlags,
) -> ApiCheckerResultFlags {
    ApiCheckerResultFlags::new(flags1.mask_ & flags2.mask_)
}

#[inline]
pub unsafe fn op_and(flags: ApiCheckerResultFlags, flag: ApiCheckerResult) -> ApiCheckerResultFlags {
    op_and_ApiCheckerResultFlags_ref(flags, ApiCheckerResultFlags::new_ApiCheckerResult(flag))
}

impl ApiCheckerResultFlags {
    #[inline]
    pub unsafe fn op_or_assign(this: *mut Self, flag: ApiCheckerResult) -> *mut Self {
        Self::op_or_assign_ApiCheckerResultFlags_ref(this, Self::new_ApiCheckerResult(flag))
    }

    #[inline]
    pub unsafe fn op_or_assign_ApiCheckerResultFlags_ref(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ |= flags.mask_;
        this
    }

    // NOLINTNEXTLINE
    #[inline]
    pub unsafe fn to_u8(self) -> u8 { self.mask_ }
}
