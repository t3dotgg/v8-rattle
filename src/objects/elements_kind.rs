// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/elements-kind.cc, src/objects/elements-kind.h

use crate::include::v8_internal::HEAP_OBJECT_TAG;
use crate::lib::algorithm::max;
use crate::lib::ostream::{ostream, print_str};
use crate::src::base::bounds::is_in_range_elements_kind;
use crate::src::base::logging::{unreachable, v8_fatal};
use crate::src::common::globals::TAGGED_SIZE_LOG2;
use crate::src::compiler::operator::OpShl;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_primitive_array::FixedDoubleArray;
use rt::offset_of;

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ElementsKind {
    /// The "fast" kind for elements that only contain SMI values. Must be first
    /// to make it possible to efficiently check maps for this kind.
    PACKED_SMI_ELEMENTS,
    HOLEY_SMI_ELEMENTS,
    /// The "fast" kind for tagged values. Must be second to make it possible to
    /// efficiently check maps for this and the PACKED_SMI_ELEMENTS kind
    /// together at once.
    PACKED_ELEMENTS,
    HOLEY_ELEMENTS,
    /// The "fast" kind for unwrapped, non-tagged double values.
    PACKED_DOUBLE_ELEMENTS,
    HOLEY_DOUBLE_ELEMENTS,
    /// The nonextensible kind for elements.
    PACKED_NONEXTENSIBLE_ELEMENTS,
    HOLEY_NONEXTENSIBLE_ELEMENTS,
    /// The sealed kind for elements.
    PACKED_SEALED_ELEMENTS,
    HOLEY_SEALED_ELEMENTS,
    /// The frozen kind for elements.
    PACKED_FROZEN_ELEMENTS,
    HOLEY_FROZEN_ELEMENTS,
    /// The "slow" kind.
    DICTIONARY_ELEMENTS,
    /// Elements kind of the "arguments" object (only in sloppy mode).
    FAST_SLOPPY_ARGUMENTS_ELEMENTS,
    SLOW_SLOPPY_ARGUMENTS_ELEMENTS,
    /// For string wrapper objects ("new String('...')"), the string's characters
    /// are overlaid onto a regular elements backing store.
    FAST_STRING_WRAPPER_ELEMENTS,
    SLOW_STRING_WRAPPER_ELEMENTS,
    UINT8_ELEMENTS,
    INT8_ELEMENTS,
    UINT16_ELEMENTS,
    INT16_ELEMENTS,
    UINT32_ELEMENTS,
    INT32_ELEMENTS,
    BIGUINT64_ELEMENTS,
    BIGINT64_ELEMENTS,
    UINT8_CLAMPED_ELEMENTS,
    FLOAT32_ELEMENTS,
    FLOAT64_ELEMENTS,
    FLOAT16_ELEMENTS,
    RAB_GSAB_UINT8_ELEMENTS,
    RAB_GSAB_INT8_ELEMENTS,
    RAB_GSAB_UINT16_ELEMENTS,
    RAB_GSAB_INT16_ELEMENTS,
    RAB_GSAB_UINT32_ELEMENTS,
    RAB_GSAB_INT32_ELEMENTS,
    RAB_GSAB_BIGUINT64_ELEMENTS,
    RAB_GSAB_BIGINT64_ELEMENTS,
    RAB_GSAB_UINT8_CLAMPED_ELEMENTS,
    RAB_GSAB_FLOAT32_ELEMENTS,
    RAB_GSAB_FLOAT64_ELEMENTS,
    RAB_GSAB_FLOAT16_ELEMENTS,
    /// WasmObject elements kind. The actual elements type is read from the
    /// respective WasmTypeInfo.
    WASM_ARRAY_ELEMENTS,
    /// Sentinel ElementsKind for objects with no elements.
    NO_ELEMENTS,
}

impl ElementsKind {
    /// Derived constants from ElementsKind.
    pub const FIRST_ELEMENTS_KIND: Self = Self::PACKED_SMI_ELEMENTS;

    pub const LAST_ELEMENTS_KIND: Self = Self::RAB_GSAB_FLOAT16_ELEMENTS;

    pub const FIRST_FAST_ELEMENTS_KIND: Self = Self::PACKED_SMI_ELEMENTS;

    pub const LAST_FAST_ELEMENTS_KIND: Self = Self::HOLEY_DOUBLE_ELEMENTS;

    pub const FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND: Self = Self::UINT8_ELEMENTS;

    pub const LAST_FIXED_TYPED_ARRAY_ELEMENTS_KIND: Self = Self::FLOAT16_ELEMENTS;

    pub const FIRST_RAB_GSAB_FIXED_TYPED_ARRAY_ELEMENTS_KIND: Self = Self::RAB_GSAB_UINT8_ELEMENTS;

    pub const LAST_RAB_GSAB_FIXED_TYPED_ARRAY_ELEMENTS_KIND: Self = Self::RAB_GSAB_FLOAT16_ELEMENTS;

    pub const TERMINAL_FAST_ELEMENTS_KIND: Self = Self::HOLEY_ELEMENTS;

    pub const FIRST_ANY_NONEXTENSIBLE_ELEMENTS_KIND: Self = Self::PACKED_NONEXTENSIBLE_ELEMENTS;

    pub const LAST_ANY_NONEXTENSIBLE_ELEMENTS_KIND: Self = Self::HOLEY_FROZEN_ELEMENTS;

    pub const FIRST_VALID_ATOMICS_TYPED_ARRAY_ELEMENTS_KIND: Self = Self::UINT8_ELEMENTS;

    pub const LAST_VALID_ATOMICS_TYPED_ARRAY_ELEMENTS_KIND: Self = Self::BIGINT64_ELEMENTS;

    // Alias for kSystemPointerSize-sized elements

    pub const SYSTEM_POINTER_ELEMENTS: Self = Self::PACKED_DOUBLE_ELEMENTS;
}

impl ElementsKind {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::NO_ELEMENTS as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub const ELEMENTS_KIND_COUNT: i32 =
    ElementsKind::LAST_ELEMENTS_KIND as i32 - ElementsKind::FIRST_ELEMENTS_KIND as i32 + 1;

pub const FAST_ELEMENTS_KIND_COUNT: i32 =
    ElementsKind::LAST_FAST_ELEMENTS_KIND as i32 - ElementsKind::FIRST_FAST_ELEMENTS_KIND as i32 + 1;

#[inline]
pub unsafe fn elements_kind_to_shift_size(elements_kind: ElementsKind) -> i32 {
    match elements_kind {
        ElementsKind::UINT8_ELEMENTS
        | ElementsKind::INT8_ELEMENTS
        | ElementsKind::UINT8_CLAMPED_ELEMENTS
        | ElementsKind::RAB_GSAB_UINT8_ELEMENTS
        | ElementsKind::RAB_GSAB_INT8_ELEMENTS
        | ElementsKind::RAB_GSAB_UINT8_CLAMPED_ELEMENTS => 0,
        ElementsKind::UINT16_ELEMENTS
        | ElementsKind::INT16_ELEMENTS
        | ElementsKind::FLOAT16_ELEMENTS
        | ElementsKind::RAB_GSAB_FLOAT16_ELEMENTS
        | ElementsKind::RAB_GSAB_UINT16_ELEMENTS
        | ElementsKind::RAB_GSAB_INT16_ELEMENTS => 1,
        ElementsKind::UINT32_ELEMENTS
        | ElementsKind::INT32_ELEMENTS
        | ElementsKind::FLOAT32_ELEMENTS
        | ElementsKind::RAB_GSAB_UINT32_ELEMENTS
        | ElementsKind::RAB_GSAB_INT32_ELEMENTS
        | ElementsKind::RAB_GSAB_FLOAT32_ELEMENTS => 2,
        ElementsKind::PACKED_DOUBLE_ELEMENTS
        | ElementsKind::HOLEY_DOUBLE_ELEMENTS
        | ElementsKind::FLOAT64_ELEMENTS
        | ElementsKind::BIGINT64_ELEMENTS
        | ElementsKind::BIGUINT64_ELEMENTS
        | ElementsKind::RAB_GSAB_FLOAT64_ELEMENTS
        | ElementsKind::RAB_GSAB_BIGINT64_ELEMENTS
        | ElementsKind::RAB_GSAB_BIGUINT64_ELEMENTS => 3,
        ElementsKind::PACKED_SMI_ELEMENTS
        | ElementsKind::PACKED_ELEMENTS
        | ElementsKind::PACKED_FROZEN_ELEMENTS
        | ElementsKind::PACKED_SEALED_ELEMENTS
        | ElementsKind::PACKED_NONEXTENSIBLE_ELEMENTS
        | ElementsKind::HOLEY_SMI_ELEMENTS
        | ElementsKind::HOLEY_ELEMENTS
        | ElementsKind::HOLEY_FROZEN_ELEMENTS
        | ElementsKind::HOLEY_SEALED_ELEMENTS
        | ElementsKind::HOLEY_NONEXTENSIBLE_ELEMENTS
        | ElementsKind::DICTIONARY_ELEMENTS
        | ElementsKind::FAST_SLOPPY_ARGUMENTS_ELEMENTS
        | ElementsKind::SLOW_SLOPPY_ARGUMENTS_ELEMENTS
        | ElementsKind::FAST_STRING_WRAPPER_ELEMENTS
        | ElementsKind::SLOW_STRING_WRAPPER_ELEMENTS => TAGGED_SIZE_LOG2,
        ElementsKind::WASM_ARRAY_ELEMENTS | ElementsKind::NO_ELEMENTS => rt::fatal!(v8_fatal, c"unreachable code"),
    }
}

#[inline]
pub unsafe fn elements_kind_to_byte_size(elements_kind: ElementsKind) -> i32 {
    1i32.wrapping_shl(elements_kind_to_shift_size(elements_kind) as u32)
}

#[inline]
pub unsafe fn get_initial_fast_elements_kind() -> ElementsKind { ElementsKind::PACKED_SMI_ELEMENTS }

#[inline]
pub unsafe fn is_dictionary_elements_kind(kind: ElementsKind) -> bool {
    matches!(kind, ElementsKind::DICTIONARY_ELEMENTS)
}

#[inline]
pub unsafe fn is_slow_arguments_elements_kind(kind: ElementsKind) -> bool {
    matches!(kind, ElementsKind::SLOW_SLOPPY_ARGUMENTS_ELEMENTS)
}

#[inline]
pub unsafe fn is_sloppy_arguments_elements_kind(kind: ElementsKind) -> bool {
    is_in_range_elements_kind(
        kind,
        ElementsKind::FAST_SLOPPY_ARGUMENTS_ELEMENTS,
        ElementsKind::SLOW_SLOPPY_ARGUMENTS_ELEMENTS,
    )
}

#[inline]
pub unsafe fn is_string_wrapper_elements_kind(kind: ElementsKind) -> bool {
    is_in_range_elements_kind(
        kind,
        ElementsKind::FAST_STRING_WRAPPER_ELEMENTS,
        ElementsKind::SLOW_STRING_WRAPPER_ELEMENTS,
    )
}

#[inline]
pub unsafe fn is_typed_array_elements_kind(kind: ElementsKind) -> bool {
    is_in_range_elements_kind(
        kind,
        ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND,
        ElementsKind::LAST_FIXED_TYPED_ARRAY_ELEMENTS_KIND,
    )
}

#[inline]
pub unsafe fn is_rab_gsab_typed_array_elements_kind(kind: ElementsKind) -> bool {
    is_in_range_elements_kind(
        kind,
        ElementsKind::FIRST_RAB_GSAB_FIXED_TYPED_ARRAY_ELEMENTS_KIND,
        ElementsKind::LAST_RAB_GSAB_FIXED_TYPED_ARRAY_ELEMENTS_KIND,
    )
}

#[inline]
pub unsafe fn is_typed_array_or_rab_gsab_typed_array_elements_kind(kind: ElementsKind) -> bool {
    is_in_range_elements_kind(
        kind,
        ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND,
        ElementsKind::LAST_RAB_GSAB_FIXED_TYPED_ARRAY_ELEMENTS_KIND,
    )
}

#[inline]
pub unsafe fn is_bigint_typed_array_elements_kind(kind: ElementsKind) -> bool {
    matches!(
        kind,
        ElementsKind::BIGINT64_ELEMENTS
            | ElementsKind::BIGUINT64_ELEMENTS
            | ElementsKind::RAB_GSAB_BIGINT64_ELEMENTS
            | ElementsKind::RAB_GSAB_BIGUINT64_ELEMENTS
    )
}

#[inline]
pub unsafe fn is_float16_typed_array_elements_kind(kind: ElementsKind) -> bool {
    matches!(kind, ElementsKind::FLOAT16_ELEMENTS | ElementsKind::RAB_GSAB_FLOAT16_ELEMENTS)
}

#[inline]
pub unsafe fn is_float_typed_array_elements_kind(kind: ElementsKind) -> bool {
    matches!(
        kind,
        ElementsKind::FLOAT16_ELEMENTS
            | ElementsKind::RAB_GSAB_FLOAT16_ELEMENTS
            | ElementsKind::FLOAT32_ELEMENTS
            | ElementsKind::FLOAT64_ELEMENTS
            | ElementsKind::RAB_GSAB_FLOAT32_ELEMENTS
            | ElementsKind::RAB_GSAB_FLOAT64_ELEMENTS
    )
}

#[inline]
pub unsafe fn is_signed_int_typed_array_elements_kind(kind: ElementsKind) -> bool {
    matches!(
        kind,
        ElementsKind::INT8_ELEMENTS
            | ElementsKind::RAB_GSAB_INT8_ELEMENTS
            | ElementsKind::INT16_ELEMENTS
            | ElementsKind::RAB_GSAB_INT16_ELEMENTS
            | ElementsKind::INT32_ELEMENTS
            | ElementsKind::RAB_GSAB_INT32_ELEMENTS
    )
}

#[inline]
pub unsafe fn is_wasm_array_elements_kind(kind: ElementsKind) -> bool {
    matches!(kind, ElementsKind::WASM_ARRAY_ELEMENTS)
}

#[inline]
pub unsafe fn is_terminal_elements_kind(kind: ElementsKind) -> bool {
    matches!(kind, ElementsKind::TERMINAL_FAST_ELEMENTS_KIND)
        || is_typed_array_or_rab_gsab_typed_array_elements_kind(kind)
        || is_rab_gsab_typed_array_elements_kind(kind)
}

#[inline]
pub unsafe fn is_fast_elements_kind(kind: ElementsKind) -> bool {
    const { assert!(ElementsKind::FIRST_FAST_ELEMENTS_KIND as i32 == 0) };
    kind as i32 <= ElementsKind::LAST_FAST_ELEMENTS_KIND as i32
}

#[inline]
pub unsafe fn is_transition_elements_kind(kind: ElementsKind) -> bool {
    is_fast_elements_kind(kind)
        || is_typed_array_or_rab_gsab_typed_array_elements_kind(kind)
        || matches!(kind, ElementsKind::FAST_SLOPPY_ARGUMENTS_ELEMENTS | ElementsKind::FAST_STRING_WRAPPER_ELEMENTS)
}

#[inline]
pub unsafe fn is_double_elements_kind(kind: ElementsKind) -> bool {
    is_in_range_elements_kind(kind, ElementsKind::PACKED_DOUBLE_ELEMENTS, ElementsKind::HOLEY_DOUBLE_ELEMENTS)
}

/// This predicate is used for disabling respective functionality in builtins.
#[inline]
pub unsafe fn is_any_nonextensible_elements_kind_unchecked(kind: ElementsKind) -> bool {
    is_in_range_elements_kind(
        kind,
        ElementsKind::FIRST_ANY_NONEXTENSIBLE_ELEMENTS_KIND,
        ElementsKind::LAST_ANY_NONEXTENSIBLE_ELEMENTS_KIND,
    )
}

#[inline]
pub unsafe fn is_any_nonextensible_elements_kind(kind: ElementsKind) -> bool {
    is_any_nonextensible_elements_kind_unchecked(kind)
}

#[inline]
pub unsafe fn is_nonextensible_elements_kind(kind: ElementsKind) -> bool {
    is_in_range_elements_kind(
        kind,
        ElementsKind::PACKED_NONEXTENSIBLE_ELEMENTS,
        ElementsKind::HOLEY_NONEXTENSIBLE_ELEMENTS,
    )
}

#[inline]
pub unsafe fn is_sealed_elements_kind(kind: ElementsKind) -> bool {
    is_in_range_elements_kind(kind, ElementsKind::PACKED_SEALED_ELEMENTS, ElementsKind::HOLEY_SEALED_ELEMENTS)
}

#[inline]
pub unsafe fn is_frozen_elements_kind(kind: ElementsKind) -> bool {
    is_in_range_elements_kind(kind, ElementsKind::PACKED_FROZEN_ELEMENTS, ElementsKind::HOLEY_FROZEN_ELEMENTS)
}

#[inline]
pub unsafe fn is_fast_or_nonextensible_or_sealed_elements_kind(kind: ElementsKind) -> bool {
    let result = kind as i32 <= ElementsKind::HOLEY_SEALED_ELEMENTS as i32;
    rt::dcheck!(
        !result
            || (is_fast_elements_kind(kind) || is_nonextensible_elements_kind(kind) || is_sealed_elements_kind(kind))
    );
    rt::dcheck!(!result || !is_frozen_elements_kind(kind));
    result
}

#[inline]
pub unsafe fn is_smi_or_object_elements_kind(kind: ElementsKind) -> bool {
    is_in_range_elements_kind(kind, ElementsKind::PACKED_SMI_ELEMENTS, ElementsKind::HOLEY_ELEMENTS)
}

#[inline]
pub unsafe fn is_smi_elements_kind(kind: ElementsKind) -> bool {
    is_in_range_elements_kind(kind, ElementsKind::PACKED_SMI_ELEMENTS, ElementsKind::HOLEY_SMI_ELEMENTS)
}

#[inline]
pub unsafe fn is_fast_number_elements_kind(kind: ElementsKind) -> bool {
    is_smi_elements_kind(kind) || is_double_elements_kind(kind)
}

#[inline]
pub unsafe fn is_object_elements_kind(kind: ElementsKind) -> bool {
    is_in_range_elements_kind(kind, ElementsKind::PACKED_ELEMENTS, ElementsKind::HOLEY_ELEMENTS)
}

#[inline]
pub unsafe fn is_holey_elements_kind(kind: ElementsKind) -> bool {
    kind as i32 % 2 == 1 && kind as i32 <= ElementsKind::HOLEY_DOUBLE_ELEMENTS as i32
}

#[inline]
pub unsafe fn is_holey_elements_kind_for_read(kind: ElementsKind) -> bool {
    kind as i32 % 2 == 1 && kind as i32 <= ElementsKind::HOLEY_FROZEN_ELEMENTS as i32
}

#[inline]
pub unsafe fn is_holey_or_dictionary_elements_kind(kind: ElementsKind) -> bool {
    is_holey_elements_kind_for_read(kind) || matches!(kind, ElementsKind::DICTIONARY_ELEMENTS)
}

#[inline]
pub unsafe fn is_fast_packed_elements_kind(kind: ElementsKind) -> bool {
    kind as i32 % 2 == 0 && kind as i32 <= ElementsKind::PACKED_DOUBLE_ELEMENTS as i32
}

#[inline]
pub unsafe fn get_packed_elements_kind(holey_kind: ElementsKind) -> ElementsKind {
    if matches!(holey_kind, ElementsKind::HOLEY_SMI_ELEMENTS) {
        return ElementsKind::PACKED_SMI_ELEMENTS;
    }
    if matches!(holey_kind, ElementsKind::HOLEY_DOUBLE_ELEMENTS) {
        return ElementsKind::PACKED_DOUBLE_ELEMENTS;
    }
    if matches!(holey_kind, ElementsKind::HOLEY_ELEMENTS) {
        return ElementsKind::PACKED_ELEMENTS;
    }
    holey_kind
}

#[inline]
pub unsafe fn get_holey_elements_kind(packed_kind: ElementsKind) -> ElementsKind {
    if matches!(packed_kind, ElementsKind::PACKED_SMI_ELEMENTS) {
        return ElementsKind::HOLEY_SMI_ELEMENTS;
    }
    if matches!(packed_kind, ElementsKind::PACKED_DOUBLE_ELEMENTS) {
        return ElementsKind::HOLEY_DOUBLE_ELEMENTS;
    }
    if matches!(packed_kind, ElementsKind::PACKED_ELEMENTS) {
        return ElementsKind::HOLEY_ELEMENTS;
    }
    if matches!(packed_kind, ElementsKind::PACKED_NONEXTENSIBLE_ELEMENTS) {
        return ElementsKind::HOLEY_NONEXTENSIBLE_ELEMENTS;
    }
    packed_kind
}

#[inline]
// DCHECK(is_typed_array_elements_kind(typed_array_kind));
pub unsafe fn get_corresponding_rab_gsab_elements_kind(typed_array_kind: ElementsKind) -> ElementsKind {
    ElementsKind::from_raw(
        (typed_array_kind as i32 - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
            + ElementsKind::FIRST_RAB_GSAB_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32) as u8,
    )
}

#[inline]
// DCHECK(is_rab_gsab_typed_array_elements_kind(typed_array_kind));
pub unsafe fn get_corresponding_non_rab_gsab_elements_kind(typed_array_kind: ElementsKind) -> ElementsKind {
    ElementsKind::from_raw(
        (typed_array_kind as i32 - ElementsKind::FIRST_RAB_GSAB_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
            + ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32) as u8,
    )
}

#[inline]
pub unsafe fn union_elements_kind_upto_packedness(a_out: *mut ElementsKind, b: ElementsKind) -> bool {
    // Assert that the union of two ElementKinds can be computed via std::max.
    const {
        assert!(
            (ElementsKind::PACKED_SMI_ELEMENTS as i32) < ElementsKind::HOLEY_SMI_ELEMENTS as i32,
            "ElementsKind union not computable via std::max."
        )
    };
    const {
        assert!(
            (ElementsKind::PACKED_ELEMENTS as i32) < ElementsKind::HOLEY_ELEMENTS as i32,
            "ElementsKind union not computable via std::max."
        )
    };
    const {
        assert!(
            (ElementsKind::PACKED_DOUBLE_ELEMENTS as i32) < ElementsKind::HOLEY_DOUBLE_ELEMENTS as i32,
            "ElementsKind union not computable via std::max."
        )
    };
    let a = *a_out;
    match a {
        ElementsKind::HOLEY_SMI_ELEMENTS | ElementsKind::PACKED_SMI_ELEMENTS => {
            if matches!(b, ElementsKind::PACKED_SMI_ELEMENTS | ElementsKind::HOLEY_SMI_ELEMENTS) {
                *a_out = *max(&raw const a, &raw const b);
                return true;
            }
        }
        ElementsKind::PACKED_ELEMENTS | ElementsKind::HOLEY_ELEMENTS => {
            if matches!(b, ElementsKind::PACKED_ELEMENTS | ElementsKind::HOLEY_ELEMENTS) {
                *a_out = *max(&raw const a, &raw const b);
                return true;
            }
        }
        ElementsKind::PACKED_DOUBLE_ELEMENTS | ElementsKind::HOLEY_DOUBLE_ELEMENTS => {
            if matches!(b, ElementsKind::PACKED_DOUBLE_ELEMENTS | ElementsKind::HOLEY_DOUBLE_ELEMENTS) {
                *a_out = *max(&raw const a, &raw const b);
                return true;
            }
        }
        _ => {}
    }
    false
}

#[inline]
pub unsafe fn is_simple_map_change_transition(from_kind: ElementsKind, to_kind: ElementsKind) -> bool {
    get_holey_elements_kind(from_kind) == to_kind
        || (is_smi_elements_kind(from_kind) && is_object_elements_kind(to_kind))
}

#[inline]
pub unsafe fn get_more_general_elements_kind(from_kind: ElementsKind, to_kind: ElementsKind) -> ElementsKind {
    if is_more_general_elements_kind_transition(from_kind, to_kind) {
        return to_kind;
    }
    from_kind
}

#[inline]
pub unsafe fn is_transitionable_fast_elements_kind(from_kind: ElementsKind) -> bool {
    is_fast_elements_kind(from_kind) && !matches!(from_kind, ElementsKind::TERMINAL_FAST_ELEMENTS_KIND)
}

pub static TYPED_ARRAY_AND_RAB_GSAB_TYPED_ARRAY_ELEMENTS_KIND_SHIFTS: rt::Const<[u8; 32]> =
    rt::Const::new(rt::filled([0u8, 0, 1, 1, 2, 2, 3, 3, 0, 2, 3, 1, 0, 0, 1, 1, 2, 2, 3, 3, 0, 2, 3, 1], 0u8));

pub static TYPED_ARRAY_AND_RAB_GSAB_TYPED_ARRAY_ELEMENTS_KIND_SIZES: rt::Const<[u8; 32]> = rt::Const::new(rt::filled(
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

pub unsafe fn typed_array_and_rab_gsab_typed_array_elements_kind_shifts() -> *const u8 {
    &raw const (*TYPED_ARRAY_AND_RAB_GSAB_TYPED_ARRAY_ELEMENTS_KIND_SHIFTS.p())[0]
}

pub unsafe fn typed_array_and_rab_gsab_typed_array_elements_kind_sizes() -> *const u8 {
    &raw const (*TYPED_ARRAY_AND_RAB_GSAB_TYPED_ARRAY_ELEMENTS_KIND_SIZES.p())[0]
}

pub unsafe fn get_default_header_size_for_elements_kind(elements_kind: ElementsKind) -> i32 {
    const {
        assert!(
            offset_of!(FixedArray, flexible_array_member_data) as i32
                == offset_of!(FixedDoubleArray, flexible_array_member_data) as i32
        )
    };
    if is_typed_array_or_rab_gsab_typed_array_elements_kind(elements_kind) {
        0
    } else {
        FixedArray::offset_of_data_start_fixed_array().wrapping_sub(HEAP_OBJECT_TAG)
    }
}

pub unsafe fn elements_kind_to_string(kind: ElementsKind) -> *const i8 {
    match kind {
        ElementsKind::PACKED_SMI_ELEMENTS => c"PACKED_SMI_ELEMENTS".as_ptr(),
        ElementsKind::HOLEY_SMI_ELEMENTS => c"HOLEY_SMI_ELEMENTS".as_ptr(),
        ElementsKind::PACKED_ELEMENTS => c"PACKED_ELEMENTS".as_ptr(),
        ElementsKind::HOLEY_ELEMENTS => c"HOLEY_ELEMENTS".as_ptr(),
        ElementsKind::PACKED_DOUBLE_ELEMENTS => c"PACKED_DOUBLE_ELEMENTS".as_ptr(),
        ElementsKind::HOLEY_DOUBLE_ELEMENTS => c"HOLEY_DOUBLE_ELEMENTS".as_ptr(),
        ElementsKind::PACKED_NONEXTENSIBLE_ELEMENTS => c"PACKED_NONEXTENSIBLE_ELEMENTS".as_ptr(),
        ElementsKind::HOLEY_NONEXTENSIBLE_ELEMENTS => c"HOLEY_NONEXTENSIBLE_ELEMENTS".as_ptr(),
        ElementsKind::PACKED_SEALED_ELEMENTS => c"PACKED_SEALED_ELEMENTS".as_ptr(),
        ElementsKind::HOLEY_SEALED_ELEMENTS => c"HOLEY_SEALED_ELEMENTS".as_ptr(),
        ElementsKind::PACKED_FROZEN_ELEMENTS => c"PACKED_FROZEN_ELEMENTS".as_ptr(),
        ElementsKind::HOLEY_FROZEN_ELEMENTS => c"HOLEY_FROZEN_ELEMENTS".as_ptr(),
        ElementsKind::DICTIONARY_ELEMENTS => c"DICTIONARY_ELEMENTS".as_ptr(),
        ElementsKind::FAST_SLOPPY_ARGUMENTS_ELEMENTS => c"FAST_SLOPPY_ARGUMENTS_ELEMENTS".as_ptr(),
        ElementsKind::SLOW_SLOPPY_ARGUMENTS_ELEMENTS => c"SLOW_SLOPPY_ARGUMENTS_ELEMENTS".as_ptr(),
        ElementsKind::FAST_STRING_WRAPPER_ELEMENTS => c"FAST_STRING_WRAPPER_ELEMENTS".as_ptr(),
        ElementsKind::SLOW_STRING_WRAPPER_ELEMENTS => c"SLOW_STRING_WRAPPER_ELEMENTS".as_ptr(),
        ElementsKind::UINT8_ELEMENTS => c"UINT8ELEMENTS".as_ptr(),
        ElementsKind::INT8_ELEMENTS => c"INT8ELEMENTS".as_ptr(),
        ElementsKind::UINT16_ELEMENTS => c"UINT16ELEMENTS".as_ptr(),
        ElementsKind::INT16_ELEMENTS => c"INT16ELEMENTS".as_ptr(),
        ElementsKind::UINT32_ELEMENTS => c"UINT32ELEMENTS".as_ptr(),
        ElementsKind::INT32_ELEMENTS => c"INT32ELEMENTS".as_ptr(),
        ElementsKind::BIGUINT64_ELEMENTS => c"BIGUINT64ELEMENTS".as_ptr(),
        ElementsKind::BIGINT64_ELEMENTS => c"BIGINT64ELEMENTS".as_ptr(),
        ElementsKind::UINT8_CLAMPED_ELEMENTS => c"UINT8_CLAMPEDELEMENTS".as_ptr(),
        ElementsKind::FLOAT32_ELEMENTS => c"FLOAT32ELEMENTS".as_ptr(),
        ElementsKind::FLOAT64_ELEMENTS => c"FLOAT64ELEMENTS".as_ptr(),
        ElementsKind::FLOAT16_ELEMENTS => c"FLOAT16ELEMENTS".as_ptr(),
        ElementsKind::RAB_GSAB_UINT8_ELEMENTS => c"RAB_GSAB_UINT8ELEMENTS".as_ptr(),
        ElementsKind::RAB_GSAB_INT8_ELEMENTS => c"RAB_GSAB_INT8ELEMENTS".as_ptr(),
        ElementsKind::RAB_GSAB_UINT16_ELEMENTS => c"RAB_GSAB_UINT16ELEMENTS".as_ptr(),
        ElementsKind::RAB_GSAB_INT16_ELEMENTS => c"RAB_GSAB_INT16ELEMENTS".as_ptr(),
        ElementsKind::RAB_GSAB_UINT32_ELEMENTS => c"RAB_GSAB_UINT32ELEMENTS".as_ptr(),
        ElementsKind::RAB_GSAB_INT32_ELEMENTS => c"RAB_GSAB_INT32ELEMENTS".as_ptr(),
        ElementsKind::RAB_GSAB_BIGUINT64_ELEMENTS => c"RAB_GSAB_BIGUINT64ELEMENTS".as_ptr(),
        ElementsKind::RAB_GSAB_BIGINT64_ELEMENTS => c"RAB_GSAB_BIGINT64ELEMENTS".as_ptr(),
        ElementsKind::RAB_GSAB_UINT8_CLAMPED_ELEMENTS => c"RAB_GSAB_UINT8_CLAMPEDELEMENTS".as_ptr(),
        ElementsKind::RAB_GSAB_FLOAT32_ELEMENTS => c"RAB_GSAB_FLOAT32ELEMENTS".as_ptr(),
        ElementsKind::RAB_GSAB_FLOAT64_ELEMENTS => c"RAB_GSAB_FLOAT64ELEMENTS".as_ptr(),
        ElementsKind::RAB_GSAB_FLOAT16_ELEMENTS => c"RAB_GSAB_FLOAT16ELEMENTS".as_ptr(),
        ElementsKind::WASM_ARRAY_ELEMENTS => c"WASM_ARRAY_ELEMENTS".as_ptr(),
        ElementsKind::NO_ELEMENTS => c"NO_ELEMENTS".as_ptr(),
    }
}

pub static FAST_ELEMENTS_KIND_SEQUENCE: rt::Const<[ElementsKind; FAST_ELEMENTS_KIND_COUNT as usize]> =
    rt::Const::new([
        ElementsKind::PACKED_SMI_ELEMENTS,
        ElementsKind::HOLEY_SMI_ELEMENTS,
        ElementsKind::PACKED_DOUBLE_ELEMENTS,
        ElementsKind::HOLEY_DOUBLE_ELEMENTS,
        ElementsKind::PACKED_ELEMENTS,
        ElementsKind::HOLEY_ELEMENTS,
    ]);

const _: () = assert!(ElementsKind::PACKED_SMI_ELEMENTS as i32 == ElementsKind::FIRST_FAST_ELEMENTS_KIND as i32);

// DCHECK(sequence_number >= 0 && sequence_number < FAST_ELEMENTS_KIND_COUNT);
pub unsafe fn get_fast_elements_kind_from_sequence_index(sequence_number: i32) -> ElementsKind {
    *(FAST_ELEMENTS_KIND_SEQUENCE.p() as *const ElementsKind).offset(sequence_number as isize)
}

pub unsafe fn get_sequence_index_from_fast_elements_kind(elements_kind: ElementsKind) -> i32 {
    for i in 0..FAST_ELEMENTS_KIND_COUNT {
        if *(FAST_ELEMENTS_KIND_SEQUENCE.p() as *const ElementsKind).offset(i as isize) == elements_kind {
            return i;
        }
    }
    unreachable!()
}

pub unsafe fn get_next_transition_elements_kind(kind: ElementsKind) -> ElementsKind {
    let index = get_sequence_index_from_fast_elements_kind(kind);
    get_fast_elements_kind_from_sequence_index(index.wrapping_add(1))
}

#[inline]
pub unsafe fn is_fast_transition_target(elements_kind: ElementsKind) -> bool {
    is_fast_elements_kind(elements_kind) || matches!(elements_kind, ElementsKind::DICTIONARY_ELEMENTS)
}

pub unsafe fn is_more_general_elements_kind_transition(from_kind: ElementsKind, to_kind: ElementsKind) -> bool {
    if !is_fast_elements_kind(from_kind) {
        return false;
    }
    if !is_fast_transition_target(to_kind) {
        return false;
    }
    rt::dcheck!(!is_typed_array_or_rab_gsab_typed_array_elements_kind(from_kind));
    rt::dcheck!(!is_typed_array_or_rab_gsab_typed_array_elements_kind(to_kind));
    match from_kind {
        ElementsKind::PACKED_SMI_ELEMENTS => !matches!(to_kind, ElementsKind::PACKED_SMI_ELEMENTS),
        ElementsKind::HOLEY_SMI_ELEMENTS => {
            !matches!(to_kind, ElementsKind::PACKED_SMI_ELEMENTS | ElementsKind::HOLEY_SMI_ELEMENTS)
        }
        ElementsKind::PACKED_DOUBLE_ELEMENTS => !matches!(
            to_kind,
            ElementsKind::PACKED_SMI_ELEMENTS | ElementsKind::HOLEY_SMI_ELEMENTS | ElementsKind::PACKED_DOUBLE_ELEMENTS
        ),
        ElementsKind::HOLEY_DOUBLE_ELEMENTS => {
            matches!(to_kind, ElementsKind::PACKED_ELEMENTS | ElementsKind::HOLEY_ELEMENTS)
        }
        ElementsKind::PACKED_ELEMENTS => matches!(to_kind, ElementsKind::HOLEY_ELEMENTS),
        ElementsKind::HOLEY_ELEMENTS => false,
        _ => false,
    }
}

pub unsafe fn union_elements_kind_upto_size(a_out: *mut ElementsKind, b: ElementsKind) -> bool {
    // Assert that the union of two ElementKinds can be computed via std::max.
    const {
        assert!(
            (ElementsKind::PACKED_SMI_ELEMENTS as i32) < ElementsKind::HOLEY_SMI_ELEMENTS as i32,
            "ElementsKind union not computable via std::max."
        )
    };
    const {
        assert!(
            (ElementsKind::HOLEY_SMI_ELEMENTS as i32) < ElementsKind::PACKED_ELEMENTS as i32,
            "ElementsKind union not computable via std::max."
        )
    };
    const {
        assert!(
            (ElementsKind::PACKED_ELEMENTS as i32) < ElementsKind::HOLEY_ELEMENTS as i32,
            "ElementsKind union not computable via std::max."
        )
    };
    const {
        assert!(
            (ElementsKind::PACKED_DOUBLE_ELEMENTS as i32) < ElementsKind::HOLEY_DOUBLE_ELEMENTS as i32,
            "ElementsKind union not computable via std::max."
        )
    };
    let a = *a_out;
    match a {
        ElementsKind::PACKED_SMI_ELEMENTS => match b {
            ElementsKind::PACKED_SMI_ELEMENTS
            | ElementsKind::HOLEY_SMI_ELEMENTS
            | ElementsKind::PACKED_ELEMENTS
            | ElementsKind::HOLEY_ELEMENTS => {
                *a_out = b;
                return true;
            }
            _ => return false,
        },
        ElementsKind::HOLEY_SMI_ELEMENTS => match b {
            ElementsKind::PACKED_SMI_ELEMENTS | ElementsKind::HOLEY_SMI_ELEMENTS => {
                *a_out = ElementsKind::HOLEY_SMI_ELEMENTS;
                return true;
            }
            ElementsKind::PACKED_ELEMENTS | ElementsKind::HOLEY_ELEMENTS => {
                *a_out = ElementsKind::HOLEY_ELEMENTS;
                return true;
            }
            _ => return false,
        },
        ElementsKind::PACKED_ELEMENTS => match b {
            ElementsKind::PACKED_SMI_ELEMENTS | ElementsKind::PACKED_ELEMENTS => {
                *a_out = ElementsKind::PACKED_ELEMENTS;
                return true;
            }
            ElementsKind::HOLEY_SMI_ELEMENTS | ElementsKind::HOLEY_ELEMENTS => {
                *a_out = ElementsKind::HOLEY_ELEMENTS;
                return true;
            }
            _ => return false,
        },
        ElementsKind::HOLEY_ELEMENTS => match b {
            ElementsKind::PACKED_SMI_ELEMENTS
            | ElementsKind::HOLEY_SMI_ELEMENTS
            | ElementsKind::PACKED_ELEMENTS
            | ElementsKind::HOLEY_ELEMENTS => {
                *a_out = ElementsKind::HOLEY_ELEMENTS;
                return true;
            }
            _ => return false,
        },
        ElementsKind::PACKED_DOUBLE_ELEMENTS => match b {
            ElementsKind::PACKED_DOUBLE_ELEMENTS | ElementsKind::HOLEY_DOUBLE_ELEMENTS => {
                *a_out = b;
                return true;
            }
            _ => return false,
        },
        ElementsKind::HOLEY_DOUBLE_ELEMENTS => match b {
            ElementsKind::PACKED_DOUBLE_ELEMENTS | ElementsKind::HOLEY_DOUBLE_ELEMENTS => {
                *a_out = ElementsKind::HOLEY_DOUBLE_ELEMENTS;
                return true;
            }
            _ => return false,
        },
        _ => {}
    }
    false
}

pub unsafe fn print_elements_kind(os: *mut ostream, kind: ElementsKind) -> *mut ostream {
    print_str(os, elements_kind_to_string(kind))
}

rt::forward!(*mut ostream as OpShl<ElementsKind>: op_shl(os: Self, kind: ElementsKind) -> Self = print_elements_kind);
