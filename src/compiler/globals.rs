// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/globals.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::opaque::LazyDeoptOnThrowTag;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{
    ExternalArrayType, kExternalBigInt64Array, kExternalBigUint64Array, kExternalFloat16Array, kExternalFloat32Array,
    kExternalFloat64Array, kExternalInt16Array, kExternalInt32Array, kExternalInt8Array, kExternalUint16Array,
    kExternalUint32Array, kExternalUint8Array, kExternalUint8ClampedArray,
};
use crate::src::objects::elements_kind::{
    BIGINT64_ELEMENTS, BIGUINT64_ELEMENTS, ElementsKind, FLOAT16_ELEMENTS, FLOAT32_ELEMENTS, FLOAT64_ELEMENTS,
    INT16_ELEMENTS, INT32_ELEMENTS, INT8_ELEMENTS, RAB_GSAB_BIGINT64_ELEMENTS, RAB_GSAB_BIGUINT64_ELEMENTS,
    RAB_GSAB_FLOAT16_ELEMENTS, RAB_GSAB_FLOAT32_ELEMENTS, RAB_GSAB_FLOAT64_ELEMENTS, RAB_GSAB_INT16_ELEMENTS,
    RAB_GSAB_INT32_ELEMENTS, RAB_GSAB_INT8_ELEMENTS, RAB_GSAB_UINT16_ELEMENTS, RAB_GSAB_UINT32_ELEMENTS,
    RAB_GSAB_UINT8_CLAMPED_ELEMENTS, RAB_GSAB_UINT8_ELEMENTS, UINT16_ELEMENTS, UINT32_ELEMENTS, UINT8_CLAMPED_ELEMENTS,
    UINT8_ELEMENTS,
};
use crate::src::objects::js_objects::JSObject;

pub type StackCheckKind = u8;
pub mod stack_check_kind {
    pub const kJSFunctionEntry: u8 = 0;
    pub const kJSIterationBody: u8 = 1;
    pub const kCodeStubAssembler: u8 = 2;
    pub const kWasm: u8 = 3;
}

#[inline]
pub unsafe fn op_shl_LazyDeoptOnThrow(
    os: *mut ostream,
    lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(
        os,
        if *StrongAlias::<LazyDeoptOnThrowTag, bool>::to_bool_ref(&raw const lazy_deopt_on_throw) {
            c"LazyDeoptOnThrow".as_ptr()
        } else {
            c"DoNOTLazyDeoptOnThrow".as_ptr()
        },
    )
}

#[inline]
pub unsafe fn op_shl(os: *mut ostream, kind: StackCheckKind) -> *mut ostream {
    match kind {
        stack_check_kind::kJSFunctionEntry => return op_shl_char_traits_i8_i8_ptr(os, c"JSFunctionEntry".as_ptr()),
        stack_check_kind::kJSIterationBody => return op_shl_char_traits_i8_i8_ptr(os, c"JSIterationBody".as_ptr()),
        stack_check_kind::kCodeStubAssembler => return op_shl_char_traits_i8_i8_ptr(os, c"CodeStubAssembler".as_ptr()),
        stack_check_kind::kWasm => return op_shl_char_traits_i8_i8_ptr(os, c"Wasm".as_ptr()),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

#[inline]
pub unsafe fn hash_value(kind: StackCheckKind) -> usize { kind as usize }

pub type CheckForMinusZeroMode = u8;
pub mod check_for_minus_zero_mode {
    pub const kCheckForMinusZero: u8 = 0;
    pub const kDontCheckForMinusZero: u8 = 1;
}

#[inline]
pub unsafe fn hash_value_CheckForMinusZeroMode(mode: CheckForMinusZeroMode) -> usize { mode as usize }

#[inline]
pub unsafe fn op_shl_CheckForMinusZeroMode(os: *mut ostream, mode: CheckForMinusZeroMode) -> *mut ostream {
    match mode {
        check_for_minus_zero_mode::kCheckForMinusZero => {
            return op_shl_char_traits_i8_i8_ptr(os, c"check-for-minus-zero".as_ptr());
        }
        check_for_minus_zero_mode::kDontCheckForMinusZero => {
            return op_shl_char_traits_i8_i8_ptr(os, c"dont-check-for-minus-zero".as_ptr());
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

/// The CallFeedbackRelation provides the meaning of the call feedback for a
/// TurboFan JSCall operator
/// - kReceiver: The call target was Function.prototype.apply and its receiver
///   was recorded as the feedback value.
/// - kTarget: The call target was recorded as the feedback value.
/// - kUnrelated: The feedback is no longer related to the call. If, during
///   lowering, a JSCall (e.g. of a higher order function) is replaced by a
///   JSCall with another target, the feedback has to be kept but is now
///   unrelated.
pub type CallFeedbackRelation = i32;
pub mod call_feedback_relation {
    pub const kReceiver: i32 = 0;
    pub const kTarget: i32 = 1;
    pub const kUnrelated: i32 = 2;
}

#[inline]
pub unsafe fn op_shl_CallFeedbackRelation(
    os: *mut ostream,
    call_feedback_relation: CallFeedbackRelation,
) -> *mut ostream {
    match call_feedback_relation {
        call_feedback_relation::kReceiver => {
            return op_shl_char_traits_i8_i8_ptr(os, c"CallFeedbackRelation::kReceiver".as_ptr());
        }
        call_feedback_relation::kTarget => {
            return op_shl_char_traits_i8_i8_ptr(os, c"CallFeedbackRelation::kTarget".as_ptr());
        }
        call_feedback_relation::kUnrelated => {
            return op_shl_char_traits_i8_i8_ptr(os, c"CallFeedbackRelation::kUnrelated".as_ptr());
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

/// Maximum depth and total number of elements and properties for literal
/// graphs to be considered for fast deep-copying. The limit is chosen to
/// match the maximum number of inobject properties, to ensure that the
/// performance of using object literals is not worse than using constructor
/// functions, see crbug.com/v8/6211 for details.
pub const kMaxFastLiteralDepth: i32 = 3;

pub const kMaxFastLiteralProperties: i32 = JSObject::kMaxInObjectProperties;

pub type BaseTaggedness = u8;
pub const kUntaggedBase: BaseTaggedness = 0;
pub const kTaggedBase: BaseTaggedness = 1;

pub type MemoryAccessKind = u8;
pub mod memory_access_kind {
    pub const kNormal: u8 = 0;
    pub const kUnaligned: u8 = 1;
    pub const kTrapping: u8 = 2;
}

#[inline]
pub unsafe fn GetArrayTypeFromElementsKind(kind: ElementsKind) -> ExternalArrayType {
    match kind {
        UINT8_ELEMENTS | RAB_GSAB_UINT8_ELEMENTS => return kExternalUint8Array,
        INT8_ELEMENTS | RAB_GSAB_INT8_ELEMENTS => return kExternalInt8Array,
        UINT16_ELEMENTS | RAB_GSAB_UINT16_ELEMENTS => return kExternalUint16Array,
        INT16_ELEMENTS | RAB_GSAB_INT16_ELEMENTS => return kExternalInt16Array,
        UINT32_ELEMENTS | RAB_GSAB_UINT32_ELEMENTS => return kExternalUint32Array,
        INT32_ELEMENTS | RAB_GSAB_INT32_ELEMENTS => return kExternalInt32Array,
        BIGUINT64_ELEMENTS | RAB_GSAB_BIGUINT64_ELEMENTS => return kExternalBigUint64Array,
        BIGINT64_ELEMENTS | RAB_GSAB_BIGINT64_ELEMENTS => return kExternalBigInt64Array,
        UINT8_CLAMPED_ELEMENTS | RAB_GSAB_UINT8_CLAMPED_ELEMENTS => return kExternalUint8ClampedArray,
        FLOAT32_ELEMENTS | RAB_GSAB_FLOAT32_ELEMENTS => return kExternalFloat32Array,
        FLOAT64_ELEMENTS | RAB_GSAB_FLOAT64_ELEMENTS => return kExternalFloat64Array,
        FLOAT16_ELEMENTS | RAB_GSAB_FLOAT16_ELEMENTS => return kExternalFloat16Array,
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

#[inline]
pub unsafe fn ExternalArrayElementSize(element_type: ExternalArrayType) -> i32 {
    match element_type {
        kExternalUint8Array => size_of::<u8>() as i32,
        kExternalInt8Array => size_of::<i8>() as i32,
        kExternalUint16Array => size_of::<u16>() as i32,
        kExternalInt16Array => size_of::<i16>() as i32,
        kExternalUint32Array => size_of::<u32>() as i32,
        kExternalInt32Array => size_of::<i32>() as i32,
        kExternalBigUint64Array => size_of::<usize>() as i32,
        kExternalBigInt64Array => size_of::<isize>() as i32,
        kExternalUint8ClampedArray => size_of::<u8>() as i32,
        kExternalFloat32Array => size_of::<f32>() as i32,
        kExternalFloat64Array => size_of::<f64>() as i32,
        kExternalFloat16Array => size_of::<u16>() as i32,
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    }
}

/// The biggest double value that fits within the int64_t/uint64_t value range.
/// This is different from safe integer range in that there are gaps of integers
/// in-between that cannot be represented as a double.
pub const kMaxDoubleRepresentableInt64: f64 = 9223372036854774784.0;

pub const kMaxDoubleRepresentableUint64: f64 = 18446744073709549568.0;

/// There is no (currently) available constexpr version of base::bit_cast, so
/// we have to make do with constructing the -0.0 bits manually (by setting the
/// sign bit to 1 and everything else to 0).
/// TODO(leszeks): Revisit when upgrading to C++20.
pub const kMinusZeroLoBits: i32 = 0;

pub const kMinusZeroHiBits: i32 = 1 << 31;

pub const kMinusZeroBits: isize = ((kMinusZeroHiBits as isize) << 32) | kMinusZeroLoBits as isize;
