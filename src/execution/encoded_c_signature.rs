// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/encoded-c-signature.cc, src/execution/encoded-c-signature.h

use crate::include::v8_fast_api_calls::{CFunctionInfo, CTypeInfo, c_type_info_type};
use crate::src::base::logging::check;
use crate::src::copies::base::bits::count_population_u32;

/// This structure represents whether the parameters for a given function
/// should be read from general purpose or FP registers. parameter_count =
/// INVALID_PARAM_COUNT represents "invalid" signature, a placeholder for
/// non-existing elements in the mapping.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodedCSignature {
    /// Bit i is set if floating point, unset if not.
    pub bitfield: u32,
    pub parameter_count: i32,
}

impl EncodedCSignature {
    #[inline]
    pub unsafe fn new(parameter_count: i32) -> Self { Self { bitfield: 0, parameter_count } }

    #[inline]
    pub unsafe fn set_float(this: *mut Self, index: i32) { (*this).bitfield |= 1u32.wrapping_shl(index as u32); }

    #[inline]
    pub unsafe fn set_return_float64(this: *mut Self) { Self::set_float(this, Self::RETURN_INDEX); }

    #[inline]
    pub unsafe fn set_return_float32(this: *mut Self) { Self::set_float(this, Self::RETURN_INDEX); }

    #[inline]
    pub unsafe fn is_valid(self) -> bool { self.parameter_count < Self::INVALID_PARAM_COUNT }

    pub const RETURN_INDEX: i32 = 31;

    pub const INVALID_PARAM_COUNT: i32 = Self::RETURN_INDEX + 1;

    pub unsafe fn fp_parameter_count(this: *const Self) -> i32 {
        check!((*this).is_valid(), c"IsValid()");
        count_population_u32((*this).bitfield & !(1i32 << Self::RETURN_INDEX) as u32) as i32
    }

    pub unsafe fn construct(this: *mut Self, signature: *const CFunctionInfo) {
        (*this).bitfield = 0;
        (*this).parameter_count = Self::INVALID_PARAM_COUNT;
        (*this).parameter_count = (*signature).argument_count() as i32;
        let mut i: i32 = 0;
        while i < (*this).parameter_count {
            if CTypeInfo::is_floating_point_type((*CFunctionInfo::argument_info(signature, i as u32)).get_type()) {
                Self::set_float(this, i);
            }
            i += 1;
        }
        // The struct holding the options of the CFunction (e.g. callback) is not
        // included in the number of regular parameters, so we add it manually here.
        if (*signature).has_options() {
            (*this).parameter_count = (*this).parameter_count.wrapping_add(1);
        }
        if CTypeInfo::is_floating_point_type((*CFunctionInfo::return_info(signature)).get_type()) {
            if (*CFunctionInfo::return_info(signature)).get_type() == c_type_info_type::FLOAT64 {
                Self::set_return_float64(this);
            } else {
                Self::set_return_float32(this);
            }
        }
    }
}
