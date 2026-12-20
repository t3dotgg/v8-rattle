// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/globals.h

use crate::lib::ostream::{basic_ostream, print_str};
use crate::opaque::LazyDeoptOnThrowTag;
use crate::src::base::address_region::PrintOpcode;
use crate::src::base::hashing::HashValue;
use crate::src::base::logging::unreachable;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{
    EXTERNAL_BIGINT64_ARRAY, EXTERNAL_BIG_UINT64_ARRAY, EXTERNAL_FLOAT16_ARRAY, EXTERNAL_FLOAT32_ARRAY,
    EXTERNAL_FLOAT64_ARRAY, EXTERNAL_INT16_ARRAY, EXTERNAL_INT32_ARRAY, EXTERNAL_INT8_ARRAY, EXTERNAL_UINT16_ARRAY,
    EXTERNAL_UINT32_ARRAY, EXTERNAL_UINT8_ARRAY, EXTERNAL_UINT8_CLAMPED_ARRAY, ExternalArrayType,
};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::js_objects::JSObject;

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StackCheckKind {
    JSFunctionEntry = 0,
    JSIterationBody,
    CodeStubAssembler,
    Wasm,
}

impl StackCheckKind {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn stack_check_kind(number: u8) -> Self {
        if !matches!(number, 0..=3) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[inline]
pub unsafe fn print_lazy_deopt_on_throw(
    os: *mut basic_ostream,
    lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
) -> *mut basic_ostream {
    print_str(
        os,
        if *StrongAlias::<LazyDeoptOnThrowTag, bool>::to_bool(&raw const lazy_deopt_on_throw) {
            c"LazyDeoptOnThrow".as_ptr()
        } else {
            c"DoNOTLazyDeoptOnThrow".as_ptr()
        },
    )
}

impl PrintOpcode<StrongAlias<LazyDeoptOnThrowTag, bool>> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_opcode(os: Self, lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>) -> Self {
        print_lazy_deopt_on_throw(os, lazy_deopt_on_throw)
    }
}

#[inline]
pub unsafe fn print_stack_check_kind(os: *mut basic_ostream, kind: StackCheckKind) -> *mut basic_ostream {
    match kind {
        StackCheckKind::JSFunctionEntry => print_str(os, c"JSFunctionEntry".as_ptr()),
        StackCheckKind::JSIterationBody => print_str(os, c"JSIterationBody".as_ptr()),
        StackCheckKind::CodeStubAssembler => print_str(os, c"CodeStubAssembler".as_ptr()),
        StackCheckKind::Wasm => print_str(os, c"Wasm".as_ptr()),
    }
}

impl PrintOpcode<StackCheckKind> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_opcode(os: Self, kind: StackCheckKind) -> Self { print_stack_check_kind(os, kind) }
}

#[inline]
pub unsafe fn hash_value(kind: StackCheckKind) -> usize { kind as usize }

impl HashValue for StackCheckKind {
    #[inline(always)]
    unsafe fn hash_value(kind: Self) -> usize { hash_value(kind) }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CheckForMinusZeroMode {
    CheckForMinusZero,
    DontCheckForMinusZero,
}

#[inline]
pub unsafe fn hash_value_check_for_minus_zero_mode(mode: CheckForMinusZeroMode) -> usize { mode as usize }

impl HashValue for CheckForMinusZeroMode {
    #[inline(always)]
    unsafe fn hash_value(mode: Self) -> usize { hash_value_check_for_minus_zero_mode(mode) }
}

#[inline]
pub unsafe fn print_check_for_minus_zero_mode(
    os: *mut basic_ostream,
    mode: CheckForMinusZeroMode,
) -> *mut basic_ostream {
    match mode {
        CheckForMinusZeroMode::CheckForMinusZero => print_str(os, c"check-for-minus-zero".as_ptr()),
        CheckForMinusZeroMode::DontCheckForMinusZero => print_str(os, c"dont-check-for-minus-zero".as_ptr()),
    }
}

impl PrintOpcode<CheckForMinusZeroMode> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_opcode(os: Self, mode: CheckForMinusZeroMode) -> Self { print_check_for_minus_zero_mode(os, mode) }
}

impl CallFeedbackRelation {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn call_feedback_relation(number: i32) -> Self {
        if !matches!(number, 0..=2) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CallFeedbackRelation {
    Receiver,
    Target,
    Unrelated,
}

#[inline]
pub unsafe fn print_call_feedback_relation(
    os: *mut basic_ostream,
    call_feedback_relation: CallFeedbackRelation,
) -> *mut basic_ostream {
    match call_feedback_relation {
        CallFeedbackRelation::Receiver => print_str(os, c"CallFeedbackRelation::kReceiver".as_ptr()),
        CallFeedbackRelation::Target => print_str(os, c"CallFeedbackRelation::kTarget".as_ptr()),
        CallFeedbackRelation::Unrelated => print_str(os, c"CallFeedbackRelation::kUnrelated".as_ptr()),
    }
}

/// Maximum depth and total number of elements and properties for literal
/// graphs to be considered for fast deep-copying. The limit is chosen to
/// match the maximum number of inobject properties, to ensure that the
/// performance of using object literals is not worse than using constructor
/// functions, see crbug.com/v8/6211 for details.
pub const MAX_FAST_LITERAL_DEPTH: i32 = 3;

pub const MAX_FAST_LITERAL_PROPERTIES: i32 = JSObject::MAX_IN_OBJECT_PROPERTIES;

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BaseTaggedness {
    UntaggedBase,
    TaggedBase,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MemoryAccessKind {
    Normal,
    Unaligned,
    Trapping,
}

#[inline]
pub unsafe fn get_array_type_from_elements_kind(kind: ElementsKind) -> ExternalArrayType {
    match kind {
        ElementsKind::UINT8_ELEMENTS | ElementsKind::RAB_GSAB_UINT8_ELEMENTS => return EXTERNAL_UINT8_ARRAY,
        ElementsKind::INT8_ELEMENTS | ElementsKind::RAB_GSAB_INT8_ELEMENTS => return EXTERNAL_INT8_ARRAY,
        ElementsKind::UINT16_ELEMENTS | ElementsKind::RAB_GSAB_UINT16_ELEMENTS => return EXTERNAL_UINT16_ARRAY,
        ElementsKind::INT16_ELEMENTS | ElementsKind::RAB_GSAB_INT16_ELEMENTS => return EXTERNAL_INT16_ARRAY,
        ElementsKind::UINT32_ELEMENTS | ElementsKind::RAB_GSAB_UINT32_ELEMENTS => return EXTERNAL_UINT32_ARRAY,
        ElementsKind::INT32_ELEMENTS | ElementsKind::RAB_GSAB_INT32_ELEMENTS => return EXTERNAL_INT32_ARRAY,
        ElementsKind::BIGUINT64_ELEMENTS | ElementsKind::RAB_GSAB_BIGUINT64_ELEMENTS => {
            return EXTERNAL_BIG_UINT64_ARRAY;
        }
        ElementsKind::BIGINT64_ELEMENTS | ElementsKind::RAB_GSAB_BIGINT64_ELEMENTS => return EXTERNAL_BIGINT64_ARRAY,
        ElementsKind::UINT8_CLAMPED_ELEMENTS | ElementsKind::RAB_GSAB_UINT8_CLAMPED_ELEMENTS => {
            return EXTERNAL_UINT8_CLAMPED_ARRAY;
        }
        ElementsKind::FLOAT32_ELEMENTS | ElementsKind::RAB_GSAB_FLOAT32_ELEMENTS => return EXTERNAL_FLOAT32_ARRAY,
        ElementsKind::FLOAT64_ELEMENTS | ElementsKind::RAB_GSAB_FLOAT64_ELEMENTS => return EXTERNAL_FLOAT64_ARRAY,
        ElementsKind::FLOAT16_ELEMENTS | ElementsKind::RAB_GSAB_FLOAT16_ELEMENTS => return EXTERNAL_FLOAT16_ARRAY,
        _ => {}
    }
    unreachable!()
}

#[inline]
pub unsafe fn external_array_element_size(element_type: ExternalArrayType) -> i32 {
    match element_type {
        EXTERNAL_UINT8_ARRAY => size_of::<u8>() as i32,
        EXTERNAL_INT8_ARRAY => size_of::<i8>() as i32,
        EXTERNAL_UINT16_ARRAY => size_of::<u16>() as i32,
        EXTERNAL_INT16_ARRAY => size_of::<i16>() as i32,
        EXTERNAL_UINT32_ARRAY => size_of::<u32>() as i32,
        EXTERNAL_INT32_ARRAY => size_of::<i32>() as i32,
        EXTERNAL_BIG_UINT64_ARRAY => size_of::<usize>() as i32,
        EXTERNAL_BIGINT64_ARRAY => size_of::<isize>() as i32,
        EXTERNAL_UINT8_CLAMPED_ARRAY => size_of::<u8>() as i32,
        EXTERNAL_FLOAT32_ARRAY => size_of::<f32>() as i32,
        EXTERNAL_FLOAT64_ARRAY => size_of::<f64>() as i32,
        EXTERNAL_FLOAT16_ARRAY => size_of::<u16>() as i32,
        _ => unreachable!(),
    }
}

/// The biggest double value that fits within the int64_t/uint64_t value range.
/// This is different from safe integer range in that there are gaps of integers
/// in-between that cannot be represented as a double.
pub const MAX_DOUBLE_REPRESENTABLE_INT64: f64 = 9223372036854774784.0;

pub const MAX_DOUBLE_REPRESENTABLE_UINT64: f64 = 18446744073709549568.0;

/// There is no (currently) available constexpr version of base::bit_cast, so
/// we have to make do with constructing the -0.0 bits manually (by setting the
/// sign bit to 1 and everything else to 0).
/// TODO(leszeks): Revisit when upgrading to C++20.
pub const MINUS_ZERO_LO_BITS: i32 = 0;

pub const MINUS_ZERO_HI_BITS: i32 = 1 << 31;

pub const MINUS_ZERO_BITS: isize = ((MINUS_ZERO_HI_BITS as isize) << 32) | MINUS_ZERO_LO_BITS as isize;
