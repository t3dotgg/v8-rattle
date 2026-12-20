// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/encoded-c-signature.cc, src/execution/encoded-c-signature.h

use crate::include::v8_fast_api_calls::{CFunctionInfo, CTypeInfo, c_type_info_type};
use crate::src::base::logging::V8_Fatal;
use crate::src::copies::base::bits::CountPopulation_u32;

impl EncodedCSignature {
    pub unsafe fn FPParameterCount(this: *const Self) -> i32 {
        rt::check!((*this).IsValid(), V8_Fatal, c"IsValid()");
        CountPopulation_u32((*this).bitfield_ & !(1i32 << Self::kReturnIndex) as u32) as i32
    }

    pub unsafe fn ctor(this: *mut Self, signature: *const CFunctionInfo) {
        (*this).bitfield_ = 0;
        (*this).parameter_count_ = Self::kInvalidParamCount;
        (*this).parameter_count_ = (*signature).ArgumentCount() as i32;
        let mut i: i32 = 0;
        while i < (*this).parameter_count_ {
            if CTypeInfo::IsFloatingPointType((*CFunctionInfo::ArgumentInfo(signature, i as u32)).GetType()) {
                Self::SetFloat(this, i);
            }
            i = i.wrapping_add(1);
        }
        // The struct holding the options of the CFunction (e.g. callback) is not
        // included in the number of regular parameters, so we add it manually here.
        if (*signature).HasOptions() {
            (*this).parameter_count_ = (*this).parameter_count_.wrapping_add(1);
        }
        if CTypeInfo::IsFloatingPointType((*CFunctionInfo::ReturnInfo(signature)).GetType()) {
            if (*CFunctionInfo::ReturnInfo(signature)).GetType() == c_type_info_type::kFloat64 {
                Self::SetReturnFloat64(this);
            } else {
                Self::SetReturnFloat32(this);
            }
        }
    }
}

/// This structure represents whether the parameters for a given function
/// should be read from general purpose or FP registers. parameter_count =
/// kInvalidParamCount represents "invalid" signature, a placeholder for
/// non-existing elements in the mapping.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodedCSignature {
    /// Bit i is set if floating point, unset if not.
    pub bitfield_: u32,
    pub parameter_count_: i32,
}

impl EncodedCSignature {
    #[inline]
    pub unsafe fn new(parameter_count: i32) -> Self { Self { bitfield_: 0, parameter_count_: parameter_count } }

    #[inline]
    pub unsafe fn SetFloat(this: *mut Self, index: i32) { (*this).bitfield_ |= 1u32.wrapping_shl(index as u32); }

    #[inline]
    pub unsafe fn SetReturnFloat64(this: *mut Self) { Self::SetFloat(this, Self::kReturnIndex); }

    #[inline]
    pub unsafe fn SetReturnFloat32(this: *mut Self) { Self::SetFloat(this, Self::kReturnIndex); }

    #[inline]
    pub unsafe fn IsValid(self) -> bool { self.parameter_count_ < Self::kInvalidParamCount }

    pub const kReturnIndex: i32 = 31;

    pub const kInvalidParamCount: i32 = Self::kReturnIndex + 1;
}
