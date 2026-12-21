// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-internal.h

use crate::include::v8_internal::{Internals, PlatformSmiTagging, WrappedIterator};
use crate::lib::optional::optional_2;
use crate::src::handles::handles::{DirectHandle, DirectHandleUnchecked};
use crate::src::objects::js_generator::JSGeneratorObject;
use rt::{Place as _, Ptr, Text as _};

impl PlatformSmiTagging {
    #[inline(always)]
    pub unsafe fn is_valid_smi(value: i32) -> bool {
        // Is value in range [SMI_MIN_VALUE, SMI_MAX_VALUE].
        // Use unsigned operations in order to avoid undefined behaviour in case of
        // signed integer overflow.
        (value as usize).wrapping_sub(Self::SMI_MIN_VALUE as usize)
            <= (Self::SMI_MAX_VALUE as usize).wrapping_sub(Self::SMI_MIN_VALUE as usize)
    }

    #[inline(always)]
    pub unsafe fn is_valid_smi_u32(value: u32) -> bool { value as usize <= Self::SMI_MAX_VALUE as usize }
}

impl Internals {
    #[inline(always)]
    pub unsafe fn integral_to_smi_i32(value: i32) -> usize { Self::address_to_smi(value as usize) }

    #[inline(always)]
    pub unsafe fn integral_to_smi_u32(value: u32) -> usize { Self::address_to_smi(value as usize) }

    #[inline]
    pub unsafe fn try_integral_to_smi_i32(value: i32) -> optional_2<usize> {
        if PlatformSmiTagging::is_valid_smi(value) {
            return optional_2::from_value(Self::address_to_smi(value as usize));
        }
        optional_2::new()
    }

    #[inline]
    pub unsafe fn try_integral_to_smi_isize(value: isize) -> optional_2<usize> {
        if PlatformSmiTagging::is_valid_smi_isize(value) {
            return optional_2::from_value(Self::address_to_smi(value as usize));
        }
        optional_2::new()
    }

    #[inline]
    pub unsafe fn try_integral_to_smi_u32(value: u32) -> optional_2<usize> {
        if PlatformSmiTagging::is_valid_smi_u32(value) {
            return optional_2::from_value(Self::address_to_smi(value as usize));
        }
        optional_2::new()
    }
}

impl WrappedIterator<Ptr<DirectHandleUnchecked<JSGeneratorObject>>, DirectHandle<JSGeneratorObject>> {
    #[inline]
    pub unsafe fn post_inc(&self, p1: i32) -> Self {
        let result = *self;
        self.inc();
        result
    }
}
