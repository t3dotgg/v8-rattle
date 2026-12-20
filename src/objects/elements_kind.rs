// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/elements-kind.cc, src/objects/elements-kind.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::include::v8_internal::kHeapObjectTag;
use crate::src::base::bounds::base_IsInRange_T_T_T_20_971a3;
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::kTaggedSizeLog2;
use crate::src::objects::fixed_array::FixedArray;

pub static kTypedArrayAndRabGsabTypedArrayElementsKindShifts: rt::Const<[u8; 32]> =
    rt::Const::new(rt::filled([0u8, 0, 1, 1, 2, 2, 3, 3, 0, 2, 3, 1, 0, 0, 1, 1, 2, 2, 3, 3, 0, 2, 3, 1], 0u8));

pub static kTypedArrayAndRabGsabTypedArrayElementsKindSizes: rt::Const<[u8; 32]> = rt::Const::new(rt::filled(
    [
        size_of::<u8>() as u8,
        size_of::<i8>() as u8,
        size_of::<u16>() as u8,
        size_of::<i16>() as u8,
        size_of::<u32>() as u8,
        size_of::<i32>() as u8,
        size_of::<usize>() as u8,
        size_of::<isize>() as u8,
        size_of::<u8>() as u8,
        size_of::<f32>() as u8,
        size_of::<f64>() as u8,
        size_of::<u16>() as u8,
        size_of::<u8>() as u8,
        size_of::<i8>() as u8,
        size_of::<u16>() as u8,
        size_of::<i16>() as u8,
        size_of::<u32>() as u8,
        size_of::<i32>() as u8,
        size_of::<usize>() as u8,
        size_of::<isize>() as u8,
        size_of::<u8>() as u8,
        size_of::<f32>() as u8,
        size_of::<f64>() as u8,
        size_of::<u16>() as u8,
    ],
    0u8,
));

pub unsafe fn TypedArrayAndRabGsabTypedArrayElementsKindShifts() -> *const u8 {
    &raw const (*kTypedArrayAndRabGsabTypedArrayElementsKindShifts.p())[0]
}

pub unsafe fn TypedArrayAndRabGsabTypedArrayElementsKindSizes() -> *const u8 {
    &raw const (*kTypedArrayAndRabGsabTypedArrayElementsKindSizes.p())[0]
}

pub unsafe fn GetDefaultHeaderSizeForElementsKind(elements_kind: ElementsKind) -> i32 {
    if IsTypedArrayOrRabGsabTypedArrayElementsKind(elements_kind) {
        0
    } else {
        FixedArray::OffsetOfDataStart_FixedArray().wrapping_sub(kHeapObjectTag)
    }
}

pub unsafe fn ElementsKindToString(kind: ElementsKind) -> *const i8 {
    match kind {
        PACKED_SMI_ELEMENTS => return c"PACKED_SMI_ELEMENTS".as_ptr(),
        HOLEY_SMI_ELEMENTS => return c"HOLEY_SMI_ELEMENTS".as_ptr(),
        PACKED_ELEMENTS => return c"PACKED_ELEMENTS".as_ptr(),
        HOLEY_ELEMENTS => return c"HOLEY_ELEMENTS".as_ptr(),
        PACKED_DOUBLE_ELEMENTS => return c"PACKED_DOUBLE_ELEMENTS".as_ptr(),
        HOLEY_DOUBLE_ELEMENTS => return c"HOLEY_DOUBLE_ELEMENTS".as_ptr(),
        PACKED_NONEXTENSIBLE_ELEMENTS => return c"PACKED_NONEXTENSIBLE_ELEMENTS".as_ptr(),
        HOLEY_NONEXTENSIBLE_ELEMENTS => return c"HOLEY_NONEXTENSIBLE_ELEMENTS".as_ptr(),
        PACKED_SEALED_ELEMENTS => return c"PACKED_SEALED_ELEMENTS".as_ptr(),
        HOLEY_SEALED_ELEMENTS => return c"HOLEY_SEALED_ELEMENTS".as_ptr(),
        PACKED_FROZEN_ELEMENTS => return c"PACKED_FROZEN_ELEMENTS".as_ptr(),
        HOLEY_FROZEN_ELEMENTS => return c"HOLEY_FROZEN_ELEMENTS".as_ptr(),
        DICTIONARY_ELEMENTS => return c"DICTIONARY_ELEMENTS".as_ptr(),
        FAST_SLOPPY_ARGUMENTS_ELEMENTS => return c"FAST_SLOPPY_ARGUMENTS_ELEMENTS".as_ptr(),
        SLOW_SLOPPY_ARGUMENTS_ELEMENTS => return c"SLOW_SLOPPY_ARGUMENTS_ELEMENTS".as_ptr(),
        FAST_STRING_WRAPPER_ELEMENTS => return c"FAST_STRING_WRAPPER_ELEMENTS".as_ptr(),
        SLOW_STRING_WRAPPER_ELEMENTS => return c"SLOW_STRING_WRAPPER_ELEMENTS".as_ptr(),
        UINT8_ELEMENTS => return c"UINT8ELEMENTS".as_ptr(),
        INT8_ELEMENTS => return c"INT8ELEMENTS".as_ptr(),
        UINT16_ELEMENTS => return c"UINT16ELEMENTS".as_ptr(),
        INT16_ELEMENTS => return c"INT16ELEMENTS".as_ptr(),
        UINT32_ELEMENTS => return c"UINT32ELEMENTS".as_ptr(),
        INT32_ELEMENTS => return c"INT32ELEMENTS".as_ptr(),
        BIGUINT64_ELEMENTS => return c"BIGUINT64ELEMENTS".as_ptr(),
        BIGINT64_ELEMENTS => return c"BIGINT64ELEMENTS".as_ptr(),
        UINT8_CLAMPED_ELEMENTS => return c"UINT8_CLAMPEDELEMENTS".as_ptr(),
        FLOAT32_ELEMENTS => return c"FLOAT32ELEMENTS".as_ptr(),
        FLOAT64_ELEMENTS => return c"FLOAT64ELEMENTS".as_ptr(),
        FLOAT16_ELEMENTS => return c"FLOAT16ELEMENTS".as_ptr(),
        RAB_GSAB_UINT8_ELEMENTS => return c"RAB_GSAB_UINT8ELEMENTS".as_ptr(),
        RAB_GSAB_INT8_ELEMENTS => return c"RAB_GSAB_INT8ELEMENTS".as_ptr(),
        RAB_GSAB_UINT16_ELEMENTS => return c"RAB_GSAB_UINT16ELEMENTS".as_ptr(),
        RAB_GSAB_INT16_ELEMENTS => return c"RAB_GSAB_INT16ELEMENTS".as_ptr(),
        RAB_GSAB_UINT32_ELEMENTS => return c"RAB_GSAB_UINT32ELEMENTS".as_ptr(),
        RAB_GSAB_INT32_ELEMENTS => return c"RAB_GSAB_INT32ELEMENTS".as_ptr(),
        RAB_GSAB_BIGUINT64_ELEMENTS => return c"RAB_GSAB_BIGUINT64ELEMENTS".as_ptr(),
        RAB_GSAB_BIGINT64_ELEMENTS => return c"RAB_GSAB_BIGINT64ELEMENTS".as_ptr(),
        RAB_GSAB_UINT8_CLAMPED_ELEMENTS => return c"RAB_GSAB_UINT8_CLAMPEDELEMENTS".as_ptr(),
        RAB_GSAB_FLOAT32_ELEMENTS => return c"RAB_GSAB_FLOAT32ELEMENTS".as_ptr(),
        RAB_GSAB_FLOAT64_ELEMENTS => return c"RAB_GSAB_FLOAT64ELEMENTS".as_ptr(),
        RAB_GSAB_FLOAT16_ELEMENTS => return c"RAB_GSAB_FLOAT16ELEMENTS".as_ptr(),
        WASM_ARRAY_ELEMENTS => return c"WASM_ARRAY_ELEMENTS".as_ptr(),
        NO_ELEMENTS => return c"NO_ELEMENTS".as_ptr(),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub static kFastElementsKindSequence: rt::Const<[ElementsKind; kFastElementsKindCount as usize]> = rt::Const::new([
    PACKED_SMI_ELEMENTS,
    HOLEY_SMI_ELEMENTS,
    PACKED_DOUBLE_ELEMENTS,
    HOLEY_DOUBLE_ELEMENTS,
    PACKED_ELEMENTS,
    HOLEY_ELEMENTS,
]);

const _: () = assert!(PACKED_SMI_ELEMENTS as i32 == FIRST_FAST_ELEMENTS_KIND as i32);

pub unsafe fn GetFastElementsKindFromSequenceIndex(sequence_number: i32) -> ElementsKind {
    *(kFastElementsKindSequence.p() as *const ElementsKind).offset(sequence_number as isize)
}

pub unsafe fn GetSequenceIndexFromFastElementsKind(elements_kind: ElementsKind) -> i32 {
    for i in 0..kFastElementsKindCount {
        if *(kFastElementsKindSequence.p() as *const ElementsKind).offset(i as isize) == elements_kind {
            return i;
        }
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn GetNextTransitionElementsKind(kind: ElementsKind) -> ElementsKind {
    let index = GetSequenceIndexFromFastElementsKind(kind);
    GetFastElementsKindFromSequenceIndex(index.wrapping_add(1))
}

#[inline]
pub unsafe fn IsFastTransitionTarget(elements_kind: ElementsKind) -> bool {
    IsFastElementsKind(elements_kind) || elements_kind == DICTIONARY_ELEMENTS
}

pub unsafe fn IsMoreGeneralElementsKindTransition(from_kind: ElementsKind, to_kind: ElementsKind) -> bool {
    if !IsFastElementsKind(from_kind) {
        return false;
    }
    if !IsFastTransitionTarget(to_kind) {
        return false;
    }
    match from_kind {
        PACKED_SMI_ELEMENTS => to_kind != PACKED_SMI_ELEMENTS,
        HOLEY_SMI_ELEMENTS => to_kind != PACKED_SMI_ELEMENTS && to_kind != HOLEY_SMI_ELEMENTS,
        PACKED_DOUBLE_ELEMENTS => {
            to_kind != PACKED_SMI_ELEMENTS && to_kind != HOLEY_SMI_ELEMENTS && to_kind != PACKED_DOUBLE_ELEMENTS
        }
        HOLEY_DOUBLE_ELEMENTS => to_kind == PACKED_ELEMENTS || to_kind == HOLEY_ELEMENTS,
        PACKED_ELEMENTS => to_kind == HOLEY_ELEMENTS,
        HOLEY_ELEMENTS => false,
        _ => false,
    }
}

pub unsafe fn UnionElementsKindUptoSize(a_out: *mut ElementsKind, b: ElementsKind) -> bool {
    // Assert that the union of two ElementKinds can be computed via std::max.
    const {
        assert!(
            (PACKED_SMI_ELEMENTS as i32) < HOLEY_SMI_ELEMENTS as i32,
            "ElementsKind union not computable via std::max."
        )
    };
    const {
        assert!((HOLEY_SMI_ELEMENTS as i32) < PACKED_ELEMENTS as i32, "ElementsKind union not computable via std::max.")
    };
    const { assert!((PACKED_ELEMENTS as i32) < HOLEY_ELEMENTS as i32, "ElementsKind union not computable via std::max.") };
    const {
        assert!(
            (PACKED_DOUBLE_ELEMENTS as i32) < HOLEY_DOUBLE_ELEMENTS as i32,
            "ElementsKind union not computable via std::max."
        )
    };
    let a = *a_out;
    match a {
        PACKED_SMI_ELEMENTS => match b {
            PACKED_SMI_ELEMENTS | HOLEY_SMI_ELEMENTS | PACKED_ELEMENTS | HOLEY_ELEMENTS => {
                *a_out = b;
                return true;
            }
            _ => return false,
        },
        HOLEY_SMI_ELEMENTS => match b {
            PACKED_SMI_ELEMENTS | HOLEY_SMI_ELEMENTS => {
                *a_out = HOLEY_SMI_ELEMENTS;
                return true;
            }
            PACKED_ELEMENTS | HOLEY_ELEMENTS => {
                *a_out = HOLEY_ELEMENTS;
                return true;
            }
            _ => return false,
        },
        PACKED_ELEMENTS => match b {
            PACKED_SMI_ELEMENTS | PACKED_ELEMENTS => {
                *a_out = PACKED_ELEMENTS;
                return true;
            }
            HOLEY_SMI_ELEMENTS | HOLEY_ELEMENTS => {
                *a_out = HOLEY_ELEMENTS;
                return true;
            }
            _ => return false,
        },
        HOLEY_ELEMENTS => match b {
            PACKED_SMI_ELEMENTS | HOLEY_SMI_ELEMENTS | PACKED_ELEMENTS | HOLEY_ELEMENTS => {
                *a_out = HOLEY_ELEMENTS;
                return true;
            }
            _ => return false,
        },
        PACKED_DOUBLE_ELEMENTS => match b {
            PACKED_DOUBLE_ELEMENTS | HOLEY_DOUBLE_ELEMENTS => {
                *a_out = b;
                return true;
            }
            _ => return false,
        },
        HOLEY_DOUBLE_ELEMENTS => match b {
            PACKED_DOUBLE_ELEMENTS | HOLEY_DOUBLE_ELEMENTS => {
                *a_out = HOLEY_DOUBLE_ELEMENTS;
                return true;
            }
            _ => return false,
        },
        _ => {}
    }
    false
}

pub unsafe fn op_shl(os: *mut ostream, kind: ElementsKind) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(os, ElementsKindToString(kind))
}

pub type ElementsKind = u8;
/// The "fast" kind for elements that only contain SMI values. Must be first
/// to make it possible to efficiently check maps for this kind.
pub const PACKED_SMI_ELEMENTS: ElementsKind = 0;
pub const HOLEY_SMI_ELEMENTS: ElementsKind = 1;
/// The "fast" kind for tagged values. Must be second to make it possible to
/// efficiently check maps for this and the PACKED_SMI_ELEMENTS kind
/// together at once.
pub const PACKED_ELEMENTS: ElementsKind = 2;
pub const HOLEY_ELEMENTS: ElementsKind = 3;
/// The "fast" kind for unwrapped, non-tagged double values.
pub const PACKED_DOUBLE_ELEMENTS: ElementsKind = 4;
pub const HOLEY_DOUBLE_ELEMENTS: ElementsKind = 5;
/// The nonextensible kind for elements.
pub const PACKED_NONEXTENSIBLE_ELEMENTS: ElementsKind = 6;
pub const HOLEY_NONEXTENSIBLE_ELEMENTS: ElementsKind = 7;
/// The sealed kind for elements.
pub const PACKED_SEALED_ELEMENTS: ElementsKind = 8;
pub const HOLEY_SEALED_ELEMENTS: ElementsKind = 9;
/// The frozen kind for elements.
pub const PACKED_FROZEN_ELEMENTS: ElementsKind = 10;
pub const HOLEY_FROZEN_ELEMENTS: ElementsKind = 11;
/// The "slow" kind.
pub const DICTIONARY_ELEMENTS: ElementsKind = 12;
/// Elements kind of the "arguments" object (only in sloppy mode).
pub const FAST_SLOPPY_ARGUMENTS_ELEMENTS: ElementsKind = 13;
pub const SLOW_SLOPPY_ARGUMENTS_ELEMENTS: ElementsKind = 14;
/// For string wrapper objects ("new String('...')"), the string's characters
/// are overlaid onto a regular elements backing store.
pub const FAST_STRING_WRAPPER_ELEMENTS: ElementsKind = 15;
pub const SLOW_STRING_WRAPPER_ELEMENTS: ElementsKind = 16;
pub const UINT8_ELEMENTS: ElementsKind = 17;
pub const INT8_ELEMENTS: ElementsKind = 18;
pub const UINT16_ELEMENTS: ElementsKind = 19;
pub const INT16_ELEMENTS: ElementsKind = 20;
pub const UINT32_ELEMENTS: ElementsKind = 21;
pub const INT32_ELEMENTS: ElementsKind = 22;
pub const BIGUINT64_ELEMENTS: ElementsKind = 23;
pub const BIGINT64_ELEMENTS: ElementsKind = 24;
pub const UINT8_CLAMPED_ELEMENTS: ElementsKind = 25;
pub const FLOAT32_ELEMENTS: ElementsKind = 26;
pub const FLOAT64_ELEMENTS: ElementsKind = 27;
pub const FLOAT16_ELEMENTS: ElementsKind = 28;
pub const RAB_GSAB_UINT8_ELEMENTS: ElementsKind = 29;
pub const RAB_GSAB_INT8_ELEMENTS: ElementsKind = 30;
pub const RAB_GSAB_UINT16_ELEMENTS: ElementsKind = 31;
pub const RAB_GSAB_INT16_ELEMENTS: ElementsKind = 32;
pub const RAB_GSAB_UINT32_ELEMENTS: ElementsKind = 33;
pub const RAB_GSAB_INT32_ELEMENTS: ElementsKind = 34;
pub const RAB_GSAB_BIGUINT64_ELEMENTS: ElementsKind = 35;
pub const RAB_GSAB_BIGINT64_ELEMENTS: ElementsKind = 36;
pub const RAB_GSAB_UINT8_CLAMPED_ELEMENTS: ElementsKind = 37;
pub const RAB_GSAB_FLOAT32_ELEMENTS: ElementsKind = 38;
pub const RAB_GSAB_FLOAT64_ELEMENTS: ElementsKind = 39;
pub const RAB_GSAB_FLOAT16_ELEMENTS: ElementsKind = 40;
/// WasmObject elements kind. The actual elements type is read from the
/// respective WasmTypeInfo.
pub const WASM_ARRAY_ELEMENTS: ElementsKind = 41;
/// Sentinel ElementsKind for objects with no elements.
pub const NO_ELEMENTS: ElementsKind = 42;
/// Derived constants from ElementsKind.
pub const FIRST_ELEMENTS_KIND: ElementsKind = PACKED_SMI_ELEMENTS;
pub const LAST_ELEMENTS_KIND: ElementsKind = RAB_GSAB_FLOAT16_ELEMENTS;
pub const FIRST_FAST_ELEMENTS_KIND: ElementsKind = PACKED_SMI_ELEMENTS;
pub const LAST_FAST_ELEMENTS_KIND: ElementsKind = HOLEY_DOUBLE_ELEMENTS;
pub const FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND: ElementsKind = UINT8_ELEMENTS;
pub const LAST_FIXED_TYPED_ARRAY_ELEMENTS_KIND: ElementsKind = FLOAT16_ELEMENTS;
pub const FIRST_RAB_GSAB_FIXED_TYPED_ARRAY_ELEMENTS_KIND: ElementsKind = RAB_GSAB_UINT8_ELEMENTS;
pub const LAST_RAB_GSAB_FIXED_TYPED_ARRAY_ELEMENTS_KIND: ElementsKind = RAB_GSAB_FLOAT16_ELEMENTS;
pub const TERMINAL_FAST_ELEMENTS_KIND: ElementsKind = HOLEY_ELEMENTS;
pub const FIRST_ANY_NONEXTENSIBLE_ELEMENTS_KIND: ElementsKind = PACKED_NONEXTENSIBLE_ELEMENTS;
pub const LAST_ANY_NONEXTENSIBLE_ELEMENTS_KIND: ElementsKind = HOLEY_FROZEN_ELEMENTS;
pub const FIRST_VALID_ATOMICS_TYPED_ARRAY_ELEMENTS_KIND: ElementsKind = UINT8_ELEMENTS;
pub const LAST_VALID_ATOMICS_TYPED_ARRAY_ELEMENTS_KIND: ElementsKind = BIGINT64_ELEMENTS;
// Alias for kSystemPointerSize-sized elements

pub const SYSTEM_POINTER_ELEMENTS: ElementsKind = PACKED_DOUBLE_ELEMENTS;

pub const kElementsKindCount: i32 = LAST_ELEMENTS_KIND as i32 - FIRST_ELEMENTS_KIND as i32 + 1;

pub const kFastElementsKindCount: i32 = LAST_FAST_ELEMENTS_KIND as i32 - FIRST_FAST_ELEMENTS_KIND as i32 + 1;

#[inline]
pub unsafe fn ElementsKindToShiftSize(elements_kind: ElementsKind) -> i32 {
    match elements_kind {
        UINT8_ELEMENTS
        | INT8_ELEMENTS
        | UINT8_CLAMPED_ELEMENTS
        | RAB_GSAB_UINT8_ELEMENTS
        | RAB_GSAB_INT8_ELEMENTS
        | RAB_GSAB_UINT8_CLAMPED_ELEMENTS => return 0,
        UINT16_ELEMENTS
        | INT16_ELEMENTS
        | FLOAT16_ELEMENTS
        | RAB_GSAB_FLOAT16_ELEMENTS
        | RAB_GSAB_UINT16_ELEMENTS
        | RAB_GSAB_INT16_ELEMENTS => return 1,
        UINT32_ELEMENTS
        | INT32_ELEMENTS
        | FLOAT32_ELEMENTS
        | RAB_GSAB_UINT32_ELEMENTS
        | RAB_GSAB_INT32_ELEMENTS
        | RAB_GSAB_FLOAT32_ELEMENTS => return 2,
        PACKED_DOUBLE_ELEMENTS
        | HOLEY_DOUBLE_ELEMENTS
        | FLOAT64_ELEMENTS
        | BIGINT64_ELEMENTS
        | BIGUINT64_ELEMENTS
        | RAB_GSAB_FLOAT64_ELEMENTS
        | RAB_GSAB_BIGINT64_ELEMENTS
        | RAB_GSAB_BIGUINT64_ELEMENTS => return 3,
        PACKED_SMI_ELEMENTS
        | PACKED_ELEMENTS
        | PACKED_FROZEN_ELEMENTS
        | PACKED_SEALED_ELEMENTS
        | PACKED_NONEXTENSIBLE_ELEMENTS
        | HOLEY_SMI_ELEMENTS
        | HOLEY_ELEMENTS
        | HOLEY_FROZEN_ELEMENTS
        | HOLEY_SEALED_ELEMENTS
        | HOLEY_NONEXTENSIBLE_ELEMENTS
        | DICTIONARY_ELEMENTS
        | FAST_SLOPPY_ARGUMENTS_ELEMENTS
        | SLOW_SLOPPY_ARGUMENTS_ELEMENTS
        | FAST_STRING_WRAPPER_ELEMENTS
        | SLOW_STRING_WRAPPER_ELEMENTS => return kTaggedSizeLog2,
        WASM_ARRAY_ELEMENTS | NO_ELEMENTS => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

#[inline]
pub unsafe fn ElementsKindToByteSize(elements_kind: ElementsKind) -> i32 {
    1i32.wrapping_shl(ElementsKindToShiftSize(elements_kind) as u32)
}

#[inline]
pub unsafe fn GetInitialFastElementsKind() -> ElementsKind { PACKED_SMI_ELEMENTS }

#[inline]
pub unsafe fn IsDictionaryElementsKind(kind: ElementsKind) -> bool { kind == DICTIONARY_ELEMENTS }

#[inline]
pub unsafe fn IsSlowArgumentsElementsKind(kind: ElementsKind) -> bool { kind == SLOW_SLOPPY_ARGUMENTS_ELEMENTS }

#[inline]
pub unsafe fn IsSloppyArgumentsElementsKind(kind: ElementsKind) -> bool {
    base_IsInRange_T_T_T_20_971a3(kind, FAST_SLOPPY_ARGUMENTS_ELEMENTS, SLOW_SLOPPY_ARGUMENTS_ELEMENTS)
}

#[inline]
pub unsafe fn IsStringWrapperElementsKind(kind: ElementsKind) -> bool {
    base_IsInRange_T_T_T_20_971a3(kind, FAST_STRING_WRAPPER_ELEMENTS, SLOW_STRING_WRAPPER_ELEMENTS)
}

#[inline]
pub unsafe fn IsTypedArrayElementsKind(kind: ElementsKind) -> bool {
    base_IsInRange_T_T_T_20_971a3(kind, FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND, LAST_FIXED_TYPED_ARRAY_ELEMENTS_KIND)
}

#[inline]
pub unsafe fn IsRabGsabTypedArrayElementsKind(kind: ElementsKind) -> bool {
    base_IsInRange_T_T_T_20_971a3(
        kind,
        FIRST_RAB_GSAB_FIXED_TYPED_ARRAY_ELEMENTS_KIND,
        LAST_RAB_GSAB_FIXED_TYPED_ARRAY_ELEMENTS_KIND,
    )
}

#[inline]
pub unsafe fn IsTypedArrayOrRabGsabTypedArrayElementsKind(kind: ElementsKind) -> bool {
    base_IsInRange_T_T_T_20_971a3(
        kind,
        FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND,
        LAST_RAB_GSAB_FIXED_TYPED_ARRAY_ELEMENTS_KIND,
    )
}

#[inline]
pub unsafe fn IsBigIntTypedArrayElementsKind(kind: ElementsKind) -> bool {
    kind == BIGINT64_ELEMENTS
        || kind == BIGUINT64_ELEMENTS
        || kind == RAB_GSAB_BIGINT64_ELEMENTS
        || kind == RAB_GSAB_BIGUINT64_ELEMENTS
}

#[inline]
pub unsafe fn IsFloat16TypedArrayElementsKind(kind: ElementsKind) -> bool {
    kind == FLOAT16_ELEMENTS || kind == RAB_GSAB_FLOAT16_ELEMENTS
}

#[inline]
pub unsafe fn IsFloatTypedArrayElementsKind(kind: ElementsKind) -> bool {
    kind == FLOAT16_ELEMENTS
        || kind == RAB_GSAB_FLOAT16_ELEMENTS
        || kind == FLOAT32_ELEMENTS
        || kind == FLOAT64_ELEMENTS
        || kind == RAB_GSAB_FLOAT32_ELEMENTS
        || kind == RAB_GSAB_FLOAT64_ELEMENTS
}

#[inline]
pub unsafe fn IsSignedIntTypedArrayElementsKind(kind: ElementsKind) -> bool {
    kind == INT8_ELEMENTS
        || kind == RAB_GSAB_INT8_ELEMENTS
        || kind == INT16_ELEMENTS
        || kind == RAB_GSAB_INT16_ELEMENTS
        || kind == INT32_ELEMENTS
        || kind == RAB_GSAB_INT32_ELEMENTS
}

#[inline]
pub unsafe fn IsWasmArrayElementsKind(kind: ElementsKind) -> bool { kind == WASM_ARRAY_ELEMENTS }

#[inline]
pub unsafe fn IsTerminalElementsKind(kind: ElementsKind) -> bool {
    kind == TERMINAL_FAST_ELEMENTS_KIND
        || IsTypedArrayOrRabGsabTypedArrayElementsKind(kind)
        || IsRabGsabTypedArrayElementsKind(kind)
}

#[inline]
pub unsafe fn IsFastElementsKind(kind: ElementsKind) -> bool {
    const { assert!(FIRST_FAST_ELEMENTS_KIND as i32 == 0) };
    kind <= LAST_FAST_ELEMENTS_KIND
}

#[inline]
pub unsafe fn IsTransitionElementsKind(kind: ElementsKind) -> bool {
    IsFastElementsKind(kind)
        || IsTypedArrayOrRabGsabTypedArrayElementsKind(kind)
        || kind == FAST_SLOPPY_ARGUMENTS_ELEMENTS
        || kind == FAST_STRING_WRAPPER_ELEMENTS
}

#[inline]
pub unsafe fn IsDoubleElementsKind(kind: ElementsKind) -> bool {
    base_IsInRange_T_T_T_20_971a3(kind, PACKED_DOUBLE_ELEMENTS, HOLEY_DOUBLE_ELEMENTS)
}

/// This predicate is used for disabling respective functionality in builtins.
#[inline]
pub unsafe fn IsAnyNonextensibleElementsKindUnchecked(kind: ElementsKind) -> bool {
    base_IsInRange_T_T_T_20_971a3(kind, FIRST_ANY_NONEXTENSIBLE_ELEMENTS_KIND, LAST_ANY_NONEXTENSIBLE_ELEMENTS_KIND)
}

#[inline]
pub unsafe fn IsAnyNonextensibleElementsKind(kind: ElementsKind) -> bool {
    IsAnyNonextensibleElementsKindUnchecked(kind)
}

#[inline]
pub unsafe fn IsNonextensibleElementsKind(kind: ElementsKind) -> bool {
    base_IsInRange_T_T_T_20_971a3(kind, PACKED_NONEXTENSIBLE_ELEMENTS, HOLEY_NONEXTENSIBLE_ELEMENTS)
}

#[inline]
pub unsafe fn IsSealedElementsKind(kind: ElementsKind) -> bool {
    base_IsInRange_T_T_T_20_971a3(kind, PACKED_SEALED_ELEMENTS, HOLEY_SEALED_ELEMENTS)
}

#[inline]
pub unsafe fn IsFrozenElementsKind(kind: ElementsKind) -> bool {
    base_IsInRange_T_T_T_20_971a3(kind, PACKED_FROZEN_ELEMENTS, HOLEY_FROZEN_ELEMENTS)
}

#[inline]
pub unsafe fn IsFastOrNonextensibleOrSealedElementsKind(kind: ElementsKind) -> bool {
    let result = kind <= HOLEY_SEALED_ELEMENTS;
    result
}

#[inline]
pub unsafe fn IsSmiOrObjectElementsKind(kind: ElementsKind) -> bool {
    base_IsInRange_T_T_T_20_971a3(kind, PACKED_SMI_ELEMENTS, HOLEY_ELEMENTS)
}

#[inline]
pub unsafe fn IsSmiElementsKind(kind: ElementsKind) -> bool {
    base_IsInRange_T_T_T_20_971a3(kind, PACKED_SMI_ELEMENTS, HOLEY_SMI_ELEMENTS)
}

#[inline]
pub unsafe fn IsFastNumberElementsKind(kind: ElementsKind) -> bool {
    IsSmiElementsKind(kind) || IsDoubleElementsKind(kind)
}

#[inline]
pub unsafe fn IsObjectElementsKind(kind: ElementsKind) -> bool {
    base_IsInRange_T_T_T_20_971a3(kind, PACKED_ELEMENTS, HOLEY_ELEMENTS)
}

#[inline]
pub unsafe fn IsHoleyElementsKind(kind: ElementsKind) -> bool { kind as i32 % 2 == 1 && kind <= HOLEY_DOUBLE_ELEMENTS }

#[inline]
pub unsafe fn IsHoleyElementsKindForRead(kind: ElementsKind) -> bool {
    kind as i32 % 2 == 1 && kind <= HOLEY_FROZEN_ELEMENTS
}

#[inline]
pub unsafe fn IsHoleyOrDictionaryElementsKind(kind: ElementsKind) -> bool {
    IsHoleyElementsKindForRead(kind) || kind == DICTIONARY_ELEMENTS
}

#[inline]
pub unsafe fn IsFastPackedElementsKind(kind: ElementsKind) -> bool {
    kind as i32 % 2 == 0 && kind <= PACKED_DOUBLE_ELEMENTS
}

#[inline]
pub unsafe fn GetPackedElementsKind(holey_kind: ElementsKind) -> ElementsKind {
    if holey_kind == HOLEY_SMI_ELEMENTS {
        return PACKED_SMI_ELEMENTS;
    }
    if holey_kind == HOLEY_DOUBLE_ELEMENTS {
        return PACKED_DOUBLE_ELEMENTS;
    }
    if holey_kind == HOLEY_ELEMENTS {
        return PACKED_ELEMENTS;
    }
    holey_kind
}

#[inline]
pub unsafe fn GetHoleyElementsKind(packed_kind: ElementsKind) -> ElementsKind {
    if packed_kind == PACKED_SMI_ELEMENTS {
        return HOLEY_SMI_ELEMENTS;
    }
    if packed_kind == PACKED_DOUBLE_ELEMENTS {
        return HOLEY_DOUBLE_ELEMENTS;
    }
    if packed_kind == PACKED_ELEMENTS {
        return HOLEY_ELEMENTS;
    }
    if packed_kind == PACKED_NONEXTENSIBLE_ELEMENTS {
        return HOLEY_NONEXTENSIBLE_ELEMENTS;
    }
    packed_kind
}

#[inline]
pub unsafe fn GetCorrespondingRabGsabElementsKind(typed_array_kind: ElementsKind) -> ElementsKind {
    typed_array_kind
        .wrapping_sub(FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND)
        .wrapping_add(FIRST_RAB_GSAB_FIXED_TYPED_ARRAY_ELEMENTS_KIND)
}

#[inline]
pub unsafe fn GetCorrespondingNonRabGsabElementsKind(typed_array_kind: ElementsKind) -> ElementsKind {
    typed_array_kind
        .wrapping_sub(FIRST_RAB_GSAB_FIXED_TYPED_ARRAY_ELEMENTS_KIND)
        .wrapping_add(FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND)
}

#[inline]
pub unsafe fn UnionElementsKindUptoPackedness(a_out: *mut ElementsKind, b: ElementsKind) -> bool {
    // Assert that the union of two ElementKinds can be computed via std::max.
    const {
        assert!(
            (PACKED_SMI_ELEMENTS as i32) < HOLEY_SMI_ELEMENTS as i32,
            "ElementsKind union not computable via std::max."
        )
    };
    const { assert!((PACKED_ELEMENTS as i32) < HOLEY_ELEMENTS as i32, "ElementsKind union not computable via std::max.") };
    const {
        assert!(
            (PACKED_DOUBLE_ELEMENTS as i32) < HOLEY_DOUBLE_ELEMENTS as i32,
            "ElementsKind union not computable via std::max."
        )
    };
    let a = *a_out;
    match a {
        HOLEY_SMI_ELEMENTS | PACKED_SMI_ELEMENTS => {
            if b == PACKED_SMI_ELEMENTS || b == HOLEY_SMI_ELEMENTS {
                *a_out = a.max(b);
                return true;
            }
        }
        PACKED_ELEMENTS | HOLEY_ELEMENTS => {
            if b == PACKED_ELEMENTS || b == HOLEY_ELEMENTS {
                *a_out = a.max(b);
                return true;
            }
        }
        PACKED_DOUBLE_ELEMENTS | HOLEY_DOUBLE_ELEMENTS => {
            if b == PACKED_DOUBLE_ELEMENTS || b == HOLEY_DOUBLE_ELEMENTS {
                *a_out = a.max(b);
                return true;
            }
        }
        _ => {}
    }
    false
}

#[inline]
pub unsafe fn IsSimpleMapChangeTransition(from_kind: ElementsKind, to_kind: ElementsKind) -> bool {
    GetHoleyElementsKind(from_kind) == to_kind || (IsSmiElementsKind(from_kind) && IsObjectElementsKind(to_kind))
}

#[inline]
pub unsafe fn GetMoreGeneralElementsKind(from_kind: ElementsKind, to_kind: ElementsKind) -> ElementsKind {
    if IsMoreGeneralElementsKindTransition(from_kind, to_kind) {
        return to_kind;
    }
    from_kind
}

#[inline]
pub unsafe fn IsTransitionableFastElementsKind(from_kind: ElementsKind) -> bool {
    IsFastElementsKind(from_kind) && from_kind != TERMINAL_FAST_ELEMENTS_KIND
}
