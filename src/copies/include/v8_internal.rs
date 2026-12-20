// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-internal.h

use crate::include::v8_internal::{Internals, PlatformSmiTagging, WrappedIterator_ec79};
use crate::lib::__optional::optional::__Cr_optional_15d95;

impl PlatformSmiTagging {
    #[inline(always)]
    pub unsafe fn IsValidSmi_i32(value: i32) -> bool {
        // Is value in range [kSmiMinValue, kSmiMaxValue].
        // Use unsigned operations in order to avoid undefined behaviour in case of
        // signed integer overflow.
        (value as usize).wrapping_sub(Self::kSmiMinValue as usize)
            <= (Self::kSmiMaxValue as usize).wrapping_sub(Self::kSmiMinValue as usize)
    }

    #[inline(always)]
    pub unsafe fn IsValidSmi_u32(value: u32) -> bool { value as usize <= Self::kSmiMaxValue as usize }
}

impl Internals {
    #[inline(always)]
    pub unsafe fn IntegralToSmi_i32(value: i32) -> usize { Self::AddressToSmi(value as usize) }

    #[inline(always)]
    pub unsafe fn IntegralToSmi_u32(value: u32) -> usize { Self::AddressToSmi(value as usize) }

    #[inline(always)]
    pub unsafe fn IsValidSmi_i32(value: i32) -> bool { PlatformSmiTagging::IsValidSmi_i32(value) }

    #[inline(always)]
    pub unsafe fn IsValidSmi_isize(value: isize) -> bool { PlatformSmiTagging::IsValidSmi(value) }

    #[inline(always)]
    pub unsafe fn IsValidSmi_u32(value: u32) -> bool { PlatformSmiTagging::IsValidSmi_u32(value) }

    #[inline]
    pub unsafe fn TryIntegralToSmi_i32(value: i32) -> __Cr_optional_15d95<usize> {
        if PlatformSmiTagging::IsValidSmi_i32(value) {
            return __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(Self::AddressToSmi(value as usize));
        }
        __Cr_optional_15d95::<usize>::__Cr_new_2e22f()
    }

    #[inline]
    pub unsafe fn TryIntegralToSmi_isize(value: isize) -> __Cr_optional_15d95<usize> {
        if PlatformSmiTagging::IsValidSmi(value) {
            return __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(Self::AddressToSmi(value as usize));
        }
        __Cr_optional_15d95::<usize>::__Cr_new_2e22f()
    }

    #[inline]
    pub unsafe fn TryIntegralToSmi_u32(value: u32) -> __Cr_optional_15d95<usize> {
        if PlatformSmiTagging::IsValidSmi_u32(value) {
            return __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(Self::AddressToSmi(value as usize));
        }
        __Cr_optional_15d95::<usize>::__Cr_new_2e22f()
    }
}

impl WrappedIterator_ec79 {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let result = *this;
        Self::internal_op_inc_2ec0d(this);
        result
    }
}
