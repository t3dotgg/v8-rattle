// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turbofan-types.cc, src/compiler/turbofan-types.h

use crate::instance_types;
use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::include::v8_internal::SmiValuesAre31Bits;
use crate::lib::__math::traits::isnan_f64;
use crate::lib::ios::ios_base;
use crate::lib::string::string;
use crate::src::base::bits::SignedAddOverflow32;
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::allocation_type;
use crate::src::compiler::heap_refs::{
    HeapObjectRef, HeapObjectType, JSPrimitiveWrapperRef, MapRef, ObjectRef, hole_type, oddball_type,
};
use crate::src::compiler::js_heap_broker::{JSHeapBroker, MakeRefAssumeMemoryFence_Object};
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::factory::Factory;
use crate::src::numbers::conversions::{IsInt32Double, IsMinusZero, IsUint32Double};
use crate::src::objects::elements_kind::{FAST_STRING_WRAPPER_ELEMENTS, SLOW_STRING_WRAPPER_ELEMENTS};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use crate::src::objects::turbofan_types::{
    TurbofanBitsetType, TurbofanHeapConstantType, TurbofanOtherNumberConstantType, TurbofanRangeType, TurbofanType,
    TurbofanUnionType,
};
use crate::src::wasm::value_type::{ValueType, ValueTypeBase};
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::wasm::wasm_subtyping::{IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p, TypeInModule};
use crate::src::zone::zone::Zone;

impl RangeType_Limits {
    // -----------------------------------------------------------------------------
    // Range-related helper functions.

    pub unsafe fn IsEmpty(this: *mut Self) -> bool { (*this).min > (*this).max }

    pub unsafe fn Intersect(lhs: Self, rhs: Self) -> Self {
        let mut result = lhs;
        if lhs.min < rhs.min {
            result.min = rhs.min;
        }
        if lhs.max > rhs.max {
            result.max = rhs.max;
        }
        result
    }

    pub unsafe fn Union(mut lhs: Self, mut rhs: Self) -> Self {
        if Self::IsEmpty(&raw mut lhs) {
            return rhs;
        }
        if Self::IsEmpty(&raw mut rhs) {
            return lhs;
        }
        let mut result = lhs;
        if lhs.min > rhs.min {
            result.min = rhs.min;
        }
        if lhs.max < rhs.max {
            result.max = rhs.max;
        }
        result
    }
}

impl Type {
    pub unsafe fn Overlap(lhs: *const RangeType, rhs: *const RangeType) -> bool {
        !RangeType_Limits::IsEmpty(&mut RangeType_Limits::Intersect(
            RangeType_Limits::new(lhs),
            RangeType_Limits::new(rhs),
        ))
    }

    pub unsafe fn Contains(lhs: *const RangeType, rhs: *const RangeType) -> bool {
        RangeType::Min(lhs) <= RangeType::Min(rhs) && RangeType::Max(rhs) <= RangeType::Max(lhs)
    }

    // -----------------------------------------------------------------------------
    // Min and Max computation.

    /// Minimum and maximum of a numeric type.
    /// These functions do not distinguish between -0 and +0.  NaN is ignored.
    /// Only call them on subtypes of Number whose intersection with OrderedNumber
    /// is not empty.
    pub unsafe fn Min(this: *const Self) -> f64 {
        if (*this).IsBitset() {
            return BitsetType::Min((*this).AsBitset());
        }
        if (*this).IsUnion() {
            let mut min: f64 = f64::INFINITY;
            let mut i: i32 = 1;
            let n = (*Self::AsUnion(this)).base.Length();
            while i < n {
                min = rt::min(min, Self::Min(&(*Self::AsUnion(this)).base.Get(i)));
                i = i.wrapping_add(1);
            }
            let bitset = (*Self::AsUnion(this)).base.Get(0);
            if !Self::Is(&raw const bitset, Self::NaN()) {
                min = rt::min(min, Self::Min(&raw const bitset));
            }
            return min;
        }
        if (*this).IsRange() {
            return RangeType::Min(Self::AsRange(this));
        }
        (*Self::AsOtherNumberConstant(this)).Value()
    }

    pub unsafe fn Max(this: *const Self) -> f64 {
        if (*this).IsBitset() {
            return BitsetType::Max((*this).AsBitset());
        }
        if (*this).IsUnion() {
            let mut max: f64 = -f64::INFINITY;
            let mut i: i32 = 1;
            let n = (*Self::AsUnion(this)).base.Length();
            while i < n {
                max = rt::max(max, Self::Max(&(*Self::AsUnion(this)).base.Get(i)));
                i = i.wrapping_add(1);
            }
            let bitset = (*Self::AsUnion(this)).base.Get(0);
            if !Self::Is(&raw const bitset, Self::NaN()) {
                max = rt::max(max, Self::Max(&raw const bitset));
            }
            return max;
        }
        if (*this).IsRange() {
            return RangeType::Max(Self::AsRange(this));
        }
        (*Self::AsOtherNumberConstant(this)).Value()
    }

    // -----------------------------------------------------------------------------
    // Glb and lub computation.

    /// greatest lower bound that's a bitset
    /// The largest bitset subsumed by this type.
    pub unsafe fn BitsetGlb(this: *const Self) -> usize {
        // Fast case.
        if (*this).IsBitset() {
            (*this).AsBitset()
        } else if (*this).IsUnion() {
            // Shortcut.
            Self::BitsetGlb(&(*Self::AsUnion(this)).base.Get(0)) | Self::BitsetGlb(&(*Self::AsUnion(this)).base.Get(1))
        } else if (*this).IsRange() {
            let glb = BitsetType::Glb(RangeType::Min(Self::AsRange(this)), RangeType::Max(Self::AsRange(this)));
            glb
        } else {
            BitsetType::kNone
        }
    }

    /// least upper bound that's a bitset
    /// The smallest bitset subsuming this type, possibly not a proper one.
    pub unsafe fn BitsetLub(this: *const Self) -> usize {
        if (*this).IsBitset() {
            return (*this).AsBitset();
        }
        if (*this).IsUnion() {
            // Take the representation from the first element, which is always
            // a bitset.
            let mut lub = Self::BitsetLub(&(*Self::AsUnion(this)).base.Get(0));
            let mut i: i32 = 0;
            let n = (*Self::AsUnion(this)).base.Length();
            while i < n {
                // Other elements only contribute their semantic part.
                lub |= Self::BitsetLub(&(*Self::AsUnion(this)).base.Get(i));
                i = i.wrapping_add(1);
            }
            return lub;
        }
        if (*this).IsHeapConstant() {
            return HeapConstantType::Lub(Self::AsHeapConstant(this));
        }
        if (*this).IsOtherNumberConstant() {
            return (*Self::AsOtherNumberConstant(this)).Lub();
        }
        if (*this).IsRange() {
            return RangeType::Lub(Self::AsRange(this));
        }
        if (*this).IsTuple() {
            return BitsetType::kOtherInternal;
        }
        if (*this).IsWasm() {
            return (*((*this).ToTypeBase() as *const WasmType)).Lub();
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl BitsetType {
    /// TODO(neis): Once the broker mode kDisabled is gone, change the input type to
    /// MapRef and get rid of the HeapObjectType class.
    pub unsafe fn Lub_HeapObjectType(map: HeapObjectType, broker: *mut JSHeapBroker) -> usize {
        // LINT.IfChange(bitset_type_lub)
        match map.instance_type() {
            instance_types::CONS_TWO_BYTE_STRING_TYPE
            | instance_types::CONS_ONE_BYTE_STRING_TYPE
            | instance_types::THIN_TWO_BYTE_STRING_TYPE
            | instance_types::THIN_ONE_BYTE_STRING_TYPE
            | instance_types::SLICED_TWO_BYTE_STRING_TYPE
            | instance_types::SLICED_ONE_BYTE_STRING_TYPE
            | instance_types::EXTERNAL_TWO_BYTE_STRING_TYPE
            | instance_types::EXTERNAL_ONE_BYTE_STRING_TYPE
            | instance_types::UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE
            | instance_types::UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE
            | instance_types::SEQ_TWO_BYTE_STRING_TYPE
            | instance_types::SEQ_ONE_BYTE_STRING_TYPE
            | instance_types::SHARED_SEQ_TWO_BYTE_STRING_TYPE
            | instance_types::SHARED_SEQ_ONE_BYTE_STRING_TYPE
            | instance_types::SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE
            | instance_types::SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE
            | instance_types::SHARED_UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE
            | instance_types::SHARED_UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE => Self::kString,
            instance_types::EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE
            | instance_types::EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE
            | instance_types::UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE
            | instance_types::UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE
            | instance_types::INTERNALIZED_TWO_BYTE_STRING_TYPE
            | instance_types::INTERNALIZED_ONE_BYTE_STRING_TYPE => Self::kInternalizedString,
            instance_types::SYMBOL_TYPE => Self::kSymbol,
            instance_types::BIGINT_TYPE => Self::kBigInt,
            instance_types::ODDBALL_TYPE => {
                match map.oddball_type_JSHeapBroker_ptr(broker) {
                    oddball_type::kNone => {}
                    oddball_type::kBoolean => return Self::kBoolean,
                    oddball_type::kNull => return Self::kNull,
                    oddball_type::kUndefined => return Self::kUndefined,
                    _ => {}
                }
                rt::fatal!(V8_Fatal, c"unreachable code")
            }
            instance_types::HOLE_TYPE => {
                // Holes have a single map and we should have distinguished them earlier
                // by pointer comparison on the value.
                rt::fatal!(V8_Fatal, c"unreachable code")
            }
            instance_types::HEAP_NUMBER_TYPE => Self::kNumber,
            instance_types::UNINITIALIZED_HEAP_NUMBER_TYPE => Self::kOtherInternal,
            instance_types::CPP_HEAP_EXTERNAL_OBJECT_TYPE
            | instance_types::CPP_GCMANAGED_BASE_TYPE
            | instance_types::JS_ARRAY_ITERATOR_PROTOTYPE_TYPE
            | instance_types::JS_ITERATOR_PROTOTYPE_TYPE
            | instance_types::JS_MAP_ITERATOR_PROTOTYPE_TYPE
            | instance_types::JS_OBJECT_PROTOTYPE_TYPE
            | instance_types::JS_OBJECT_TYPE
            | instance_types::JS_PROMISE_PROTOTYPE_TYPE
            | instance_types::JS_REG_EXP_PROTOTYPE_TYPE
            | instance_types::JS_SET_ITERATOR_PROTOTYPE_TYPE
            | instance_types::JS_SET_PROTOTYPE_TYPE
            | instance_types::JS_STRING_ITERATOR_PROTOTYPE_TYPE
            | instance_types::JS_ARGUMENTS_OBJECT_TYPE
            | instance_types::JS_ERROR_TYPE
            | instance_types::JS_EXTERNAL_OBJECT_TYPE
            | instance_types::JS_GLOBAL_OBJECT_TYPE
            | instance_types::JS_GLOBAL_PROXY_TYPE
            | instance_types::JS_API_OBJECT_TYPE
            | instance_types::JS_SPECIAL_API_OBJECT_TYPE
            | instance_types::JS_TYPED_ARRAY_PROTOTYPE_TYPE => {
                if HeapObjectType::is_undetectable(&raw const map) {
                    // Currently we assume that every undetectable receiver is also
                    // callable, which is what we need to support document.all.  We
                    // could add another Type bit to support other use cases in the
                    // future if necessary.
                    return Self::kOtherUndetectable;
                }
                if HeapObjectType::is_callable(&raw const map) {
                    return Self::kOtherCallable;
                }
                Self::kOtherObject
            }
            instance_types::JS_ARRAY_TYPE => Self::kArray,
            instance_types::JS_PRIMITIVE_WRAPPER_TYPE => {
                let elements_kind = map.elements_kind();
                if elements_kind == FAST_STRING_WRAPPER_ELEMENTS || elements_kind == SLOW_STRING_WRAPPER_ELEMENTS {
                    return Self::kStringWrapper;
                }
                Self::kOtherObject
            }
            instance_types::JS_MESSAGE_OBJECT_TYPE
            | instance_types::JS_DATE_TYPE
            | instance_types::JS_V8_BREAK_ITERATOR_TYPE
            | instance_types::JS_COLLATOR_TYPE
            | instance_types::JS_DATE_TIME_FORMAT_TYPE
            | instance_types::JS_DISPLAY_NAMES_TYPE
            | instance_types::JS_DURATION_FORMAT_TYPE
            | instance_types::JS_LIST_FORMAT_TYPE
            | instance_types::JS_LOCALE_TYPE
            | instance_types::JS_NUMBER_FORMAT_TYPE
            | instance_types::JS_PLURAL_RULES_TYPE
            | instance_types::JS_RELATIVE_TIME_FORMAT_TYPE
            | instance_types::JS_SEGMENT_ITERATOR_TYPE
            | instance_types::JS_SEGMENTER_TYPE
            | instance_types::JS_SEGMENTS_TYPE
            | instance_types::JS_CONTEXT_EXTENSION_OBJECT_TYPE
            | instance_types::JS_DISPOSABLE_STACK_BASE_TYPE
            | instance_types::JS_ASYNC_DISPOSABLE_STACK_TYPE
            | instance_types::JS_SYNC_DISPOSABLE_STACK_TYPE
            | instance_types::JS_GENERATOR_OBJECT_TYPE
            | instance_types::JS_ASYNC_FUNCTION_OBJECT_TYPE
            | instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE
            | instance_types::JS_MODULE_NAMESPACE_TYPE
            | instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE
            | instance_types::JS_ARRAY_BUFFER_TYPE
            | instance_types::JS_ARRAY_ITERATOR_TYPE
            | instance_types::JS_REG_EXP_TYPE
            | instance_types::JS_REG_EXP_STRING_ITERATOR_TYPE
            | instance_types::JS_DATA_VIEW_TYPE
            | instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE
            | instance_types::JS_SET_TYPE
            | instance_types::JS_MAP_TYPE
            | instance_types::JS_SET_KEY_VALUE_ITERATOR_TYPE
            | instance_types::JS_SET_VALUE_ITERATOR_TYPE
            | instance_types::JS_MAP_KEY_ITERATOR_TYPE
            | instance_types::JS_MAP_KEY_VALUE_ITERATOR_TYPE
            | instance_types::JS_MAP_VALUE_ITERATOR_TYPE
            | instance_types::JS_STRING_ITERATOR_TYPE
            | instance_types::JS_ASYNC_FROM_SYNC_ITERATOR_TYPE
            | instance_types::JS_ITERATOR_MAP_HELPER_TYPE
            | instance_types::JS_ITERATOR_FILTER_HELPER_TYPE
            | instance_types::JS_ITERATOR_TAKE_HELPER_TYPE
            | instance_types::JS_ITERATOR_DROP_HELPER_TYPE
            | instance_types::JS_ITERATOR_FLAT_MAP_HELPER_TYPE
            | instance_types::JS_ITERATOR_CONCAT_HELPER_TYPE
            | instance_types::JS_ITERATOR_ZIP_HELPER_TYPE
            | instance_types::JS_ITERATOR_ZIP_KEYED_HELPER_TYPE
            | instance_types::JS_VALID_ITERATOR_WRAPPER_TYPE
            | instance_types::JS_FINALIZATION_REGISTRY_TYPE
            | instance_types::JS_WEAK_MAP_TYPE
            | instance_types::JS_WEAK_REF_TYPE
            | instance_types::JS_WEAK_SET_TYPE
            | instance_types::JS_PROMISE_TYPE
            | instance_types::JS_SHADOW_REALM_TYPE
            | instance_types::JS_TEMPORAL_DURATION_TYPE
            | instance_types::JS_TEMPORAL_INSTANT_TYPE
            | instance_types::JS_TEMPORAL_PLAIN_DATE_TYPE
            | instance_types::JS_TEMPORAL_PLAIN_DATE_TIME_TYPE
            | instance_types::JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE
            | instance_types::JS_TEMPORAL_PLAIN_TIME_TYPE
            | instance_types::JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE
            | instance_types::JS_TEMPORAL_ZONED_DATE_TIME_TYPE
            | instance_types::JS_RAW_JSON_TYPE
            | instance_types::WASM_CUSTOM_MAP_TYPE
            | instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE
            | instance_types::WASM_GLOBAL_OBJECT_TYPE
            | instance_types::WASM_INSTANCE_OBJECT_TYPE
            | instance_types::WASM_MEMORY_OBJECT_TYPE
            | instance_types::WASM_MODULE_OBJECT_TYPE
            | instance_types::WASM_STACK_OBJECT_TYPE
            | instance_types::WASM_SUSPENDER_OBJECT_TYPE
            | instance_types::WASM_SUSPENDING_OBJECT_TYPE
            | instance_types::WASM_TABLE_OBJECT_TYPE
            | instance_types::WASM_TAG_OBJECT_TYPE
            | instance_types::WASM_EXCEPTION_PACKAGE_TYPE
            | instance_types::WASM_VALUE_OBJECT_TYPE
            | instance_types::WEAK_CELL_TYPE => Self::kOtherObject,
            instance_types::WASM_STRUCT_TYPE | instance_types::WASM_ARRAY_TYPE => Self::kWasmObject,
            instance_types::JS_BOUND_FUNCTION_TYPE => Self::kBoundFunction,
            instance_types::JS_WRAPPED_FUNCTION_TYPE => Self::kOtherCallable,
            instance_types::JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE
            | instance_types::JS_FUNCTION_TYPE
            | instance_types::JS_PROMISE_CONSTRUCTOR_TYPE
            | instance_types::JS_REG_EXP_CONSTRUCTOR_TYPE
            | instance_types::JS_ARRAY_CONSTRUCTOR_TYPE
            | instance_types::UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE
            | instance_types::INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE
            | instance_types::UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE
            | instance_types::INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE
            | instance_types::UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE
            | instance_types::INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE
            | instance_types::BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE
            | instance_types::BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE
            | instance_types::UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE
            | instance_types::FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE
            | instance_types::FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE
            | instance_types::FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE => Self::kCallableFunction,
            instance_types::JS_DETACHED_TYPED_ARRAY_TYPE | instance_types::JS_TYPED_ARRAY_TYPE => Self::kTypedArray,
            instance_types::JS_CLASS_CONSTRUCTOR_TYPE => Self::kClassConstructor,
            instance_types::JS_PROXY_TYPE => {
                if HeapObjectType::is_callable(&raw const map) {
                    return Self::kCallableProxy;
                }
                Self::kOtherProxy
            }
            instance_types::MAP_TYPE
            | instance_types::ALLOCATION_SITE_TYPE
            | instance_types::ACCESSOR_INFO_TYPE
            | instance_types::SHARED_FUNCTION_INFO_TYPE
            | instance_types::FUNCTION_TEMPLATE_INFO_TYPE
            | instance_types::FUNCTION_TEMPLATE_RARE_DATA_TYPE
            | instance_types::ACCESSOR_PAIR_TYPE
            | instance_types::EMBEDDER_DATA_ARRAY_TYPE
            | instance_types::FIXED_ARRAY_TYPE
            | instance_types::CLASS_BOILERPLATE_TYPE
            | instance_types::PROPERTY_DESCRIPTOR_OBJECT_TYPE
            | instance_types::HASH_TABLE_TYPE
            | instance_types::ORDERED_HASH_MAP_TYPE
            | instance_types::ORDERED_HASH_SET_TYPE
            | instance_types::ORDERED_NAME_DICTIONARY_TYPE
            | instance_types::NAME_DICTIONARY_TYPE
            | instance_types::GLOBAL_DICTIONARY_TYPE
            | instance_types::NUMBER_DICTIONARY_TYPE
            | instance_types::SIMPLE_NUMBER_DICTIONARY_TYPE
            | instance_types::EPHEMERON_HASH_TABLE_TYPE
            | instance_types::WEAK_FIXED_ARRAY_TYPE
            | instance_types::WEAK_ARRAY_LIST_TYPE
            | instance_types::FIXED_DOUBLE_ARRAY_TYPE
            | instance_types::FEEDBACK_METADATA_TYPE
            | instance_types::BYTE_ARRAY_TYPE
            | instance_types::BYTECODE_ARRAY_TYPE
            | instance_types::OBJECT_BOILERPLATE_DESCRIPTION_TYPE
            | instance_types::ARRAY_BOILERPLATE_DESCRIPTION_TYPE
            | instance_types::REG_EXP_BOILERPLATE_DESCRIPTION_TYPE
            | instance_types::TRANSITION_ARRAY_TYPE
            | instance_types::FEEDBACK_CELL_TYPE
            | instance_types::CLOSURE_FEEDBACK_CELL_ARRAY_TYPE
            | instance_types::FEEDBACK_VECTOR_TYPE
            | instance_types::PROPERTY_ARRAY_TYPE
            | instance_types::FOREIGN_TYPE
            | instance_types::SCOPE_INFO_TYPE
            | instance_types::SCRIPT_CONTEXT_TABLE_TYPE
            | instance_types::AWAIT_CONTEXT_TYPE
            | instance_types::BLOCK_CONTEXT_TYPE
            | instance_types::CATCH_CONTEXT_TYPE
            | instance_types::DEBUG_EVALUATE_CONTEXT_TYPE
            | instance_types::EVAL_CONTEXT_TYPE
            | instance_types::FUNCTION_CONTEXT_TYPE
            | instance_types::MODULE_CONTEXT_TYPE
            | instance_types::MODULE_REQUEST_TYPE
            | instance_types::NATIVE_CONTEXT_TYPE
            | instance_types::SCRIPT_CONTEXT_TYPE
            | instance_types::WITH_CONTEXT_TYPE
            | instance_types::SCRIPT_TYPE
            | instance_types::INSTRUCTION_STREAM_TYPE
            | instance_types::CODE_TYPE
            | instance_types::PROPERTY_CELL_TYPE
            | instance_types::SOURCE_TEXT_MODULE_TYPE
            | instance_types::SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE
            | instance_types::SYNTHETIC_MODULE_TYPE
            | instance_types::CELL_TYPE
            | instance_types::PREPARSE_DATA_TYPE
            | instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE
            | instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE
            | instance_types::COVERAGE_INFO_TYPE
            | instance_types::REG_EXP_DATA_TYPE
            | instance_types::ATOM_REG_EXP_DATA_TYPE
            | instance_types::IR_REG_EXP_DATA_TYPE
            | instance_types::CONTEXT_CELL_TYPE
            | instance_types::WASM_TYPE_INFO_TYPE => Self::kOtherInternal,
            // Remaining instance types are unsupported for now. If any of them do
            // require bit set types, they should get kOtherInternal.
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    pub unsafe fn Lub_MapRef_MapRef_JSHeapBroker_ptr_148(map: MapRef, broker: *mut JSHeapBroker) -> usize {
        // LINT.IfChange(bitset_type_lub)
        match MapRef::instance_type(&raw const map) {
            instance_types::CONS_TWO_BYTE_STRING_TYPE
            | instance_types::CONS_ONE_BYTE_STRING_TYPE
            | instance_types::THIN_TWO_BYTE_STRING_TYPE
            | instance_types::THIN_ONE_BYTE_STRING_TYPE
            | instance_types::SLICED_TWO_BYTE_STRING_TYPE
            | instance_types::SLICED_ONE_BYTE_STRING_TYPE
            | instance_types::EXTERNAL_TWO_BYTE_STRING_TYPE
            | instance_types::EXTERNAL_ONE_BYTE_STRING_TYPE
            | instance_types::UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE
            | instance_types::UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE
            | instance_types::SEQ_TWO_BYTE_STRING_TYPE
            | instance_types::SEQ_ONE_BYTE_STRING_TYPE
            | instance_types::SHARED_SEQ_TWO_BYTE_STRING_TYPE
            | instance_types::SHARED_SEQ_ONE_BYTE_STRING_TYPE
            | instance_types::SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE
            | instance_types::SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE
            | instance_types::SHARED_UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE
            | instance_types::SHARED_UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE => Self::kString,
            instance_types::EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE
            | instance_types::EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE
            | instance_types::UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE
            | instance_types::UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE
            | instance_types::INTERNALIZED_TWO_BYTE_STRING_TYPE
            | instance_types::INTERNALIZED_ONE_BYTE_STRING_TYPE => Self::kInternalizedString,
            instance_types::SYMBOL_TYPE => Self::kSymbol,
            instance_types::BIGINT_TYPE => Self::kBigInt,
            instance_types::ODDBALL_TYPE => {
                match MapRef::oddball_type(&raw const map, broker) {
                    oddball_type::kNone => {}
                    oddball_type::kBoolean => return Self::kBoolean,
                    oddball_type::kNull => return Self::kNull,
                    oddball_type::kUndefined => return Self::kUndefined,
                    _ => {}
                }
                rt::fatal!(V8_Fatal, c"unreachable code")
            }
            instance_types::HOLE_TYPE => {
                // Holes have a single map and we should have distinguished them earlier
                // by pointer comparison on the value.
                rt::fatal!(V8_Fatal, c"unreachable code")
            }
            instance_types::HEAP_NUMBER_TYPE => Self::kNumber,
            instance_types::UNINITIALIZED_HEAP_NUMBER_TYPE => Self::kOtherInternal,
            instance_types::CPP_HEAP_EXTERNAL_OBJECT_TYPE
            | instance_types::CPP_GCMANAGED_BASE_TYPE
            | instance_types::JS_ARRAY_ITERATOR_PROTOTYPE_TYPE
            | instance_types::JS_ITERATOR_PROTOTYPE_TYPE
            | instance_types::JS_MAP_ITERATOR_PROTOTYPE_TYPE
            | instance_types::JS_OBJECT_PROTOTYPE_TYPE
            | instance_types::JS_OBJECT_TYPE
            | instance_types::JS_PROMISE_PROTOTYPE_TYPE
            | instance_types::JS_REG_EXP_PROTOTYPE_TYPE
            | instance_types::JS_SET_ITERATOR_PROTOTYPE_TYPE
            | instance_types::JS_SET_PROTOTYPE_TYPE
            | instance_types::JS_STRING_ITERATOR_PROTOTYPE_TYPE
            | instance_types::JS_ARGUMENTS_OBJECT_TYPE
            | instance_types::JS_ERROR_TYPE
            | instance_types::JS_EXTERNAL_OBJECT_TYPE
            | instance_types::JS_GLOBAL_OBJECT_TYPE
            | instance_types::JS_GLOBAL_PROXY_TYPE
            | instance_types::JS_API_OBJECT_TYPE
            | instance_types::JS_SPECIAL_API_OBJECT_TYPE
            | instance_types::JS_TYPED_ARRAY_PROTOTYPE_TYPE => {
                if MapRef::is_undetectable(&raw const map) {
                    // Currently we assume that every undetectable receiver is also
                    // callable, which is what we need to support document.all.  We
                    // could add another Type bit to support other use cases in the
                    // future if necessary.
                    return Self::kOtherUndetectable;
                }
                if MapRef::is_callable(&raw const map) {
                    return Self::kOtherCallable;
                }
                Self::kOtherObject
            }
            instance_types::JS_ARRAY_TYPE => Self::kArray,
            instance_types::JS_PRIMITIVE_WRAPPER_TYPE => {
                let elements_kind = MapRef::elements_kind(&raw const map);
                if elements_kind == FAST_STRING_WRAPPER_ELEMENTS || elements_kind == SLOW_STRING_WRAPPER_ELEMENTS {
                    return Self::kStringWrapper;
                }
                Self::kOtherObject
            }
            instance_types::JS_MESSAGE_OBJECT_TYPE
            | instance_types::JS_DATE_TYPE
            | instance_types::JS_V8_BREAK_ITERATOR_TYPE
            | instance_types::JS_COLLATOR_TYPE
            | instance_types::JS_DATE_TIME_FORMAT_TYPE
            | instance_types::JS_DISPLAY_NAMES_TYPE
            | instance_types::JS_DURATION_FORMAT_TYPE
            | instance_types::JS_LIST_FORMAT_TYPE
            | instance_types::JS_LOCALE_TYPE
            | instance_types::JS_NUMBER_FORMAT_TYPE
            | instance_types::JS_PLURAL_RULES_TYPE
            | instance_types::JS_RELATIVE_TIME_FORMAT_TYPE
            | instance_types::JS_SEGMENT_ITERATOR_TYPE
            | instance_types::JS_SEGMENTER_TYPE
            | instance_types::JS_SEGMENTS_TYPE
            | instance_types::JS_CONTEXT_EXTENSION_OBJECT_TYPE
            | instance_types::JS_DISPOSABLE_STACK_BASE_TYPE
            | instance_types::JS_ASYNC_DISPOSABLE_STACK_TYPE
            | instance_types::JS_SYNC_DISPOSABLE_STACK_TYPE
            | instance_types::JS_GENERATOR_OBJECT_TYPE
            | instance_types::JS_ASYNC_FUNCTION_OBJECT_TYPE
            | instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE
            | instance_types::JS_MODULE_NAMESPACE_TYPE
            | instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE
            | instance_types::JS_ARRAY_BUFFER_TYPE
            | instance_types::JS_ARRAY_ITERATOR_TYPE
            | instance_types::JS_REG_EXP_TYPE
            | instance_types::JS_REG_EXP_STRING_ITERATOR_TYPE
            | instance_types::JS_DATA_VIEW_TYPE
            | instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE
            | instance_types::JS_SET_TYPE
            | instance_types::JS_MAP_TYPE
            | instance_types::JS_SET_KEY_VALUE_ITERATOR_TYPE
            | instance_types::JS_SET_VALUE_ITERATOR_TYPE
            | instance_types::JS_MAP_KEY_ITERATOR_TYPE
            | instance_types::JS_MAP_KEY_VALUE_ITERATOR_TYPE
            | instance_types::JS_MAP_VALUE_ITERATOR_TYPE
            | instance_types::JS_STRING_ITERATOR_TYPE
            | instance_types::JS_ASYNC_FROM_SYNC_ITERATOR_TYPE
            | instance_types::JS_ITERATOR_MAP_HELPER_TYPE
            | instance_types::JS_ITERATOR_FILTER_HELPER_TYPE
            | instance_types::JS_ITERATOR_TAKE_HELPER_TYPE
            | instance_types::JS_ITERATOR_DROP_HELPER_TYPE
            | instance_types::JS_ITERATOR_FLAT_MAP_HELPER_TYPE
            | instance_types::JS_ITERATOR_CONCAT_HELPER_TYPE
            | instance_types::JS_ITERATOR_ZIP_HELPER_TYPE
            | instance_types::JS_ITERATOR_ZIP_KEYED_HELPER_TYPE
            | instance_types::JS_VALID_ITERATOR_WRAPPER_TYPE
            | instance_types::JS_FINALIZATION_REGISTRY_TYPE
            | instance_types::JS_WEAK_MAP_TYPE
            | instance_types::JS_WEAK_REF_TYPE
            | instance_types::JS_WEAK_SET_TYPE
            | instance_types::JS_PROMISE_TYPE
            | instance_types::JS_SHADOW_REALM_TYPE
            | instance_types::JS_TEMPORAL_DURATION_TYPE
            | instance_types::JS_TEMPORAL_INSTANT_TYPE
            | instance_types::JS_TEMPORAL_PLAIN_DATE_TYPE
            | instance_types::JS_TEMPORAL_PLAIN_DATE_TIME_TYPE
            | instance_types::JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE
            | instance_types::JS_TEMPORAL_PLAIN_TIME_TYPE
            | instance_types::JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE
            | instance_types::JS_TEMPORAL_ZONED_DATE_TIME_TYPE
            | instance_types::JS_RAW_JSON_TYPE
            | instance_types::WASM_CUSTOM_MAP_TYPE
            | instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE
            | instance_types::WASM_GLOBAL_OBJECT_TYPE
            | instance_types::WASM_INSTANCE_OBJECT_TYPE
            | instance_types::WASM_MEMORY_OBJECT_TYPE
            | instance_types::WASM_MODULE_OBJECT_TYPE
            | instance_types::WASM_STACK_OBJECT_TYPE
            | instance_types::WASM_SUSPENDER_OBJECT_TYPE
            | instance_types::WASM_SUSPENDING_OBJECT_TYPE
            | instance_types::WASM_TABLE_OBJECT_TYPE
            | instance_types::WASM_TAG_OBJECT_TYPE
            | instance_types::WASM_EXCEPTION_PACKAGE_TYPE
            | instance_types::WASM_VALUE_OBJECT_TYPE
            | instance_types::WEAK_CELL_TYPE => Self::kOtherObject,
            instance_types::WASM_STRUCT_TYPE | instance_types::WASM_ARRAY_TYPE => Self::kWasmObject,
            instance_types::JS_BOUND_FUNCTION_TYPE => Self::kBoundFunction,
            instance_types::JS_WRAPPED_FUNCTION_TYPE => Self::kOtherCallable,
            instance_types::JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE
            | instance_types::JS_FUNCTION_TYPE
            | instance_types::JS_PROMISE_CONSTRUCTOR_TYPE
            | instance_types::JS_REG_EXP_CONSTRUCTOR_TYPE
            | instance_types::JS_ARRAY_CONSTRUCTOR_TYPE
            | instance_types::UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE
            | instance_types::INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE
            | instance_types::UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE
            | instance_types::INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE
            | instance_types::UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE
            | instance_types::INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE
            | instance_types::BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE
            | instance_types::BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE
            | instance_types::UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE
            | instance_types::FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE
            | instance_types::FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE
            | instance_types::FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE => Self::kCallableFunction,
            instance_types::JS_DETACHED_TYPED_ARRAY_TYPE | instance_types::JS_TYPED_ARRAY_TYPE => Self::kTypedArray,
            instance_types::JS_CLASS_CONSTRUCTOR_TYPE => Self::kClassConstructor,
            instance_types::JS_PROXY_TYPE => {
                if MapRef::is_callable(&raw const map) {
                    return Self::kCallableProxy;
                }
                Self::kOtherProxy
            }
            instance_types::MAP_TYPE
            | instance_types::ALLOCATION_SITE_TYPE
            | instance_types::ACCESSOR_INFO_TYPE
            | instance_types::SHARED_FUNCTION_INFO_TYPE
            | instance_types::FUNCTION_TEMPLATE_INFO_TYPE
            | instance_types::FUNCTION_TEMPLATE_RARE_DATA_TYPE
            | instance_types::ACCESSOR_PAIR_TYPE
            | instance_types::EMBEDDER_DATA_ARRAY_TYPE
            | instance_types::FIXED_ARRAY_TYPE
            | instance_types::CLASS_BOILERPLATE_TYPE
            | instance_types::PROPERTY_DESCRIPTOR_OBJECT_TYPE
            | instance_types::HASH_TABLE_TYPE
            | instance_types::ORDERED_HASH_MAP_TYPE
            | instance_types::ORDERED_HASH_SET_TYPE
            | instance_types::ORDERED_NAME_DICTIONARY_TYPE
            | instance_types::NAME_DICTIONARY_TYPE
            | instance_types::GLOBAL_DICTIONARY_TYPE
            | instance_types::NUMBER_DICTIONARY_TYPE
            | instance_types::SIMPLE_NUMBER_DICTIONARY_TYPE
            | instance_types::EPHEMERON_HASH_TABLE_TYPE
            | instance_types::WEAK_FIXED_ARRAY_TYPE
            | instance_types::WEAK_ARRAY_LIST_TYPE
            | instance_types::FIXED_DOUBLE_ARRAY_TYPE
            | instance_types::FEEDBACK_METADATA_TYPE
            | instance_types::BYTE_ARRAY_TYPE
            | instance_types::BYTECODE_ARRAY_TYPE
            | instance_types::OBJECT_BOILERPLATE_DESCRIPTION_TYPE
            | instance_types::ARRAY_BOILERPLATE_DESCRIPTION_TYPE
            | instance_types::REG_EXP_BOILERPLATE_DESCRIPTION_TYPE
            | instance_types::TRANSITION_ARRAY_TYPE
            | instance_types::FEEDBACK_CELL_TYPE
            | instance_types::CLOSURE_FEEDBACK_CELL_ARRAY_TYPE
            | instance_types::FEEDBACK_VECTOR_TYPE
            | instance_types::PROPERTY_ARRAY_TYPE
            | instance_types::FOREIGN_TYPE
            | instance_types::SCOPE_INFO_TYPE
            | instance_types::SCRIPT_CONTEXT_TABLE_TYPE
            | instance_types::AWAIT_CONTEXT_TYPE
            | instance_types::BLOCK_CONTEXT_TYPE
            | instance_types::CATCH_CONTEXT_TYPE
            | instance_types::DEBUG_EVALUATE_CONTEXT_TYPE
            | instance_types::EVAL_CONTEXT_TYPE
            | instance_types::FUNCTION_CONTEXT_TYPE
            | instance_types::MODULE_CONTEXT_TYPE
            | instance_types::MODULE_REQUEST_TYPE
            | instance_types::NATIVE_CONTEXT_TYPE
            | instance_types::SCRIPT_CONTEXT_TYPE
            | instance_types::WITH_CONTEXT_TYPE
            | instance_types::SCRIPT_TYPE
            | instance_types::INSTRUCTION_STREAM_TYPE
            | instance_types::CODE_TYPE
            | instance_types::PROPERTY_CELL_TYPE
            | instance_types::SOURCE_TEXT_MODULE_TYPE
            | instance_types::SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE
            | instance_types::SYNTHETIC_MODULE_TYPE
            | instance_types::CELL_TYPE
            | instance_types::PREPARSE_DATA_TYPE
            | instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE
            | instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE
            | instance_types::COVERAGE_INFO_TYPE
            | instance_types::REG_EXP_DATA_TYPE
            | instance_types::ATOM_REG_EXP_DATA_TYPE
            | instance_types::IR_REG_EXP_DATA_TYPE
            | instance_types::CONTEXT_CELL_TYPE
            | instance_types::WASM_TYPE_INFO_TYPE => Self::kOtherInternal,
            // Remaining instance types are unsupported for now. If any of them do
            // require bit set types, they should get kOtherInternal.
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    pub unsafe fn Lub(value: f64) -> usize {
        if IsMinusZero(value) {
            return Self::kMinusZero;
        }
        if isnan_f64(value) {
            return Self::kNaN;
        }
        if IsUint32Double(value) || IsInt32Double(value) {
            return Self::Lub_f64(value, value);
        }
        Self::kOtherNumber
    }
}

/// Minimum values of plain numeric bitsets.
pub static BitsetType_BoundariesArray: rt::Const<[BitsetType_Boundary; 7]> = rt::Const::new([
    BitsetType_Boundary {
        internal: BitsetType::kOtherNumber,
        external: BitsetType::kPlainNumber,
        min: f64::NEG_INFINITY,
    },
    BitsetType_Boundary { internal: BitsetType::kOtherSigned32, external: BitsetType::kNegative32, min: -2147483648.0 },
    BitsetType_Boundary { internal: BitsetType::kNegative31, external: BitsetType::kNegative31, min: -1073741824.0 },
    BitsetType_Boundary { internal: BitsetType::kUnsigned30, external: BitsetType::kUnsigned30, min: 0.0 },
    BitsetType_Boundary {
        internal: BitsetType::kOtherUnsigned31,
        external: BitsetType::kUnsigned31,
        min: 1073741824.0,
    },
    BitsetType_Boundary {
        internal: BitsetType::kOtherUnsigned32,
        external: BitsetType::kUnsigned32,
        min: 2147483648.0,
    },
    BitsetType_Boundary { internal: BitsetType::kOtherNumber, external: BitsetType::kPlainNumber, min: 4294967296.0 },
]);

impl BitsetType {
    #[inline]
    pub unsafe fn Boundaries() -> *const BitsetType_Boundary {
        BitsetType_BoundariesArray.p() as *const BitsetType_Boundary
    }

    #[inline]
    pub unsafe fn BoundariesSize() -> usize {
        // Windows doesn't like arraysize here.
        // return arraysize(BoundariesArray);
        7
    }

    pub unsafe fn ExpandInternals(mut bits: usize) -> usize {
        if (bits & Self::kPlainNumber) == 0 {
            // Shortcut.
            return bits;
        }
        let boundaries = Self::Boundaries();
        let mut i: usize = 0;
        while i < Self::BoundariesSize() {
            if (bits & (*boundaries.add(i)).internal) != 0 {
                bits |= (*boundaries.add(i)).external;
            }
            i = i.wrapping_add(1);
        }
        bits
    }

    pub unsafe fn Lub_f64(min: f64, max: f64) -> usize {
        let mut lub = Self::kNone;
        let mins = Self::Boundaries();
        let mut i: usize = 1;
        while i < Self::BoundariesSize() {
            if min < (*mins.add(i)).min {
                lub |= (*mins.add(i.wrapping_sub(1))).internal;
                if max < (*mins.add(i)).min {
                    return lub;
                }
            }
            i = i.wrapping_add(1);
        }
        lub | (*mins.add(Self::BoundariesSize().wrapping_sub(1))).internal
    }

    pub unsafe fn NumberBits(bits: usize) -> usize { bits & Self::kPlainNumber }

    pub unsafe fn Glb(min: f64, max: f64) -> usize {
        let mut glb = Self::kNone;
        let mins = Self::Boundaries();
        // If the range does not touch 0, the bound is empty.
        if max < -1.0 || min > 0.0 {
            return glb;
        }
        let mut i: usize = 1;
        while i.wrapping_add(1) < Self::BoundariesSize() {
            if min <= (*mins.add(i)).min {
                if max + 1.0 < (*mins.add(i.wrapping_add(1))).min {
                    break;
                }
                glb |= (*mins.add(i)).external;
            }
            i = i.wrapping_add(1);
        }
        // OtherNumber also contains float numbers, so it can never be
        // in the greatest lower bound.
        glb & !Self::kOtherNumber
    }

    pub unsafe fn Min(bits: usize) -> f64 {
        let mins = Self::Boundaries();
        let mz = (bits & Self::kMinusZero) != 0;
        let mut i: usize = 0;
        while i < Self::BoundariesSize() {
            if Self::Is((*mins.add(i)).internal, bits) {
                return if mz { rt::min(0.0f64, (*mins.add(i)).min) } else { (*mins.add(i)).min };
            }
            i = i.wrapping_add(1);
        }
        0.0
    }

    pub unsafe fn Max(bits: usize) -> f64 {
        let mins = Self::Boundaries();
        let mz = (bits & Self::kMinusZero) != 0;
        if Self::Is((*mins.add(Self::BoundariesSize().wrapping_sub(1))).internal, bits) {
            return f64::INFINITY;
        }
        let mut i = Self::BoundariesSize().wrapping_sub(1);
        while {
            let v_1 = i;
            i = v_1.wrapping_sub(1);
            v_1
        } > 0
        {
            if Self::Is((*mins.add(i)).internal, bits) {
                return if mz {
                    rt::max(0.0f64, (*mins.add(i.wrapping_add(1))).min - 1.0)
                } else {
                    (*mins.add(i.wrapping_add(1))).min - 1.0
                };
            }
        }
        0.0
    }
}

impl OtherNumberConstantType {
    pub unsafe fn IsOtherNumberConstant(value: f64) -> bool {
        // Not an integer, not NaN, and not -0.
        !isnan_f64(value) && !RangeType::IsInteger(value) && !IsMinusZero(value)
    }
}

impl HeapConstantType {
    pub unsafe fn ctor(this: *mut Self, bitset: usize, heap_ref: HeapObjectRef) {
        *(this as *mut TypeBase) = TypeBase::new(TypeBase::kHeapConstant);
        (*this).bitset_ = bitset;
        (*this).heap_ref_ = heap_ref;
    }

    pub unsafe fn Value(this: *const Self) -> Handle<HeapObject> { HeapObjectRef::object(&raw const (*this).heap_ref_) }
}

impl Type {
    // -----------------------------------------------------------------------------
    // Predicates.

    pub unsafe fn SimplyEquals(this: *const Self, that: Self) -> bool {
        if (*this).IsHeapConstant() {
            return that.IsHeapConstant()
                && HeapConstantType::Value(Self::AsHeapConstant(this)).base.address()
                    == HeapConstantType::Value(Self::AsHeapConstant(&raw const that)).base.address();
        }
        if (*this).IsOtherNumberConstant() {
            return that.IsOtherNumberConstant()
                && (*Self::AsOtherNumberConstant(this)).Value()
                    == (*Self::AsOtherNumberConstant(&raw const that)).Value();
        }
        if (*this).IsRange() {
            if that.IsHeapConstant() || that.IsOtherNumberConstant() {
                return false;
            }
        }
        if (*this).IsTuple() {
            if !that.IsTuple() {
                return false;
            }
            let this_tuple = Self::AsTuple(this);
            let that_tuple = Self::AsTuple(&raw const that);
            if (*this_tuple).Arity() != (*that_tuple).Arity() {
                return false;
            }
            let mut i: i32 = 0;
            let n = (*this_tuple).Arity();
            while i < n {
                if !Self::Equals(&(*this_tuple).Element(i), (*that_tuple).Element(i)) {
                    return false;
                }
                i = i.wrapping_add(1);
            }
            return true;
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    /// Check if [this] <= [that].
    pub unsafe fn SlowIs(this: *const Self, that: Self) -> bool {
        // Fast bitset cases
        if that.IsBitset() {
            return BitsetType::Is(Self::BitsetLub(this), that.AsBitset());
        }
        if (*this).IsBitset() {
            return BitsetType::Is((*this).AsBitset(), Self::BitsetGlb(&raw const that));
        }
        // (T1 \/ ... \/ Tn) <= T  if  (T1 <= T) /\ ... /\ (Tn <= T)
        if (*this).IsUnion() {
            let mut i: i32 = 0;
            let n = (*Self::AsUnion(this)).base.Length();
            while i < n {
                if !Self::Is(&(*Self::AsUnion(this)).base.Get(i), that) {
                    return false;
                }
                i = i.wrapping_add(1);
            }
            return true;
        }
        // T <= (T1 \/ ... \/ Tn)  if  (T <= T1) \/ ... \/ (T <= Tn)
        if that.IsUnion() {
            let mut i: i32 = 0;
            let n = (*Self::AsUnion(&raw const that)).base.Length();
            while i < n {
                if Self::Is(this, (*Self::AsUnion(&raw const that)).base.Get(i)) {
                    return true;
                }
                if i > 1 && (*this).IsRange() {
                    // Shortcut.
                    return false;
                }
                i = i.wrapping_add(1);
            }
            return false;
        }
        if that.IsRange() {
            return (*this).IsRange() && Self::Contains(Self::AsRange(&raw const that), Self::AsRange(this));
        }
        if (*this).IsRange() {
            return false;
        }
        if (*this).IsWasm() {
            if !that.IsWasm() {
                return false;
            }
            let this_type = Self::AsWasm(this);
            let that_type = Self::AsWasm(&raw const that);
            return IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(
                this_type.type_,
                that_type.type_,
                this_type.module,
                that_type.module,
            );
        }
        Self::SimplyEquals(this, that)
    }

    /// Check if [this] and [that] overlap.
    pub unsafe fn Maybe(this: *const Self, that: Self) -> bool {
        if BitsetType::IsNone(Self::BitsetLub(this) & Self::BitsetLub(&raw const that)) {
            return false;
        }
        // (T1 \/ ... \/ Tn) overlaps T  if  (T1 overlaps T) \/ ... \/ (Tn overlaps T)
        if (*this).IsUnion() {
            let mut i: i32 = 0;
            let n = (*Self::AsUnion(this)).base.Length();
            while i < n {
                if Self::Maybe(&(*Self::AsUnion(this)).base.Get(i), that) {
                    return true;
                }
                i = i.wrapping_add(1);
            }
            return false;
        }
        // T overlaps (T1 \/ ... \/ Tn)  if  (T overlaps T1) \/ ... \/ (T overlaps Tn)
        if that.IsUnion() {
            let mut i: i32 = 0;
            let n = (*Self::AsUnion(&raw const that)).base.Length();
            while i < n {
                if Self::Maybe(this, (*Self::AsUnion(&raw const that)).base.Get(i)) {
                    return true;
                }
                i = i.wrapping_add(1);
            }
            return false;
        }
        if (*this).IsBitset() && that.IsBitset() {
            return true;
        }
        if (*this).IsRange() {
            if that.IsRange() {
                return Self::Overlap(Self::AsRange(this), Self::AsRange(&raw const that));
            }
            if that.IsBitset() {
                let number_bits = BitsetType::NumberBits(that.AsBitset());
                if number_bits == BitsetType::kNone {
                    return false;
                }
                let min: f64 = rt::max(BitsetType::Min(number_bits), Self::Min(this));
                let max: f64 = rt::min(BitsetType::Max(number_bits), Self::Max(this));
                return min <= max;
            }
        }
        if that.IsRange() {
            // This case is handled above.
            return Self::Maybe(&raw const that, *this);
        }
        if (*this).IsBitset() || that.IsBitset() {
            return true;
        }
        Self::SimplyEquals(this, that)
    }

    /// Extracts a range from the type: if the type is a range or a union
    /// containing a range, that range is returned; otherwise, nullptr is returned.
    /// Return the range in [this], or [nullptr].
    pub unsafe fn GetRange(this: *const Self) -> Self {
        if (*this).IsRange() {
            return *this;
        }
        if (*this).IsUnion() && (*Self::AsUnion(this)).base.Get(1).IsRange() {
            return (*Self::AsUnion(this)).base.Get(1);
        }
        Self::new_TypeBase_ptr(std::ptr::null_mut::<TypeBase>())
    }
}

impl UnionType {
    pub unsafe fn Wellformed(this: *const Self) -> bool {
        // This checks the invariants of the union representation:
        // 1. There are at least two elements.
        // 2. The first element is a bitset, no other element is a bitset.
        // 3. At most one element is a range, and it must be the second one.
        // 4. No element is itself a union.
        // 5. No element (except the bitset) is a subtype of any other.
        // 6. If there is a range, then the bitset type does not contain
        //    plain number bits.
        true
    }
}

impl Type {
    // -----------------------------------------------------------------------------
    // Union and intersection

    pub unsafe fn Intersect(mut type1: Self, mut type2: Self, zone: *mut Zone) -> Self {
        // Fast case: bit sets.
        if type1.IsBitset() && type2.IsBitset() {
            return Self::NewBitset(type1.AsBitset() & type2.AsBitset());
        }
        // Fast case: top or bottom types.
        if type1.IsNone() || type2.IsAny() {
            // Shortcut.
            return type1;
        }
        if type2.IsNone() || type1.IsAny() {
            // Shortcut.
            return type2;
        }
        // Semi-fast case.
        if Self::Is(&raw const type1, type2) {
            return type1;
        }
        if Self::Is(&raw const type2, type1) {
            return type2;
        }
        // Slow case: create union.

        // Semantic subtyping check - this is needed for consistency with the
        // semi-fast case above.
        if Self::Is(&raw const type1, type2) {
            type2 = Self::Any();
        } else if Self::Is(&raw const type2, type1) {
            type1 = Self::Any();
        }
        let mut bits = Self::BitsetGlb(&raw const type1) & Self::BitsetGlb(&raw const type2);
        let size1: i32 = if type1.IsUnion() { (*Self::AsUnion(&raw const type1)).base.Length() } else { 1 };
        let size2: i32 = if type2.IsUnion() { (*Self::AsUnion(&raw const type2)).base.Length() } else { 1 };
        let mut size: i32 = 0;
        if SignedAddOverflow32(size1, size2, &raw mut size) {
            return Self::Any();
        }
        if SignedAddOverflow32(size, 2, &raw mut size) {
            return Self::Any();
        }
        let result = UnionType::New(size, zone);
        size = 0;
        // Deal with bitsets.
        let v_1 = size;
        size = v_1.wrapping_add(1);
        StructuralType::Set(result as *mut StructuralType, v_1, Self::NewBitset(bits));
        let mut lims = RangeType_Limits::Empty();
        size = Self::IntersectAux(type1, type2, result, size, &raw mut lims, zone);
        // If the range is not empty, then insert it into the union and
        // remove the number bits from the bitset.
        if !RangeType_Limits::IsEmpty(&raw mut lims) {
            size = Self::UpdateRange(Self::Range(lims, zone), result, size, zone);
            // Remove the number bits.
            let number_bits = BitsetType::NumberBits(bits);
            bits &= !number_bits;
            StructuralType::Set(result as *mut StructuralType, 0, Self::NewBitset(bits));
        }
        Self::NormalizeUnion(result, size, zone)
    }

    pub unsafe fn UpdateRange(range: Self, result: *mut UnionType, mut size: i32, zone: *mut Zone) -> i32 {
        if size == 1 {
            StructuralType::Set(result as *mut StructuralType, size, range);
            size = size.wrapping_add(1);
        } else {
            // Make space for the range.
            StructuralType::Set(result as *mut StructuralType, size, (*result).base.Get(1));
            size = size.wrapping_add(1);
            StructuralType::Set(result as *mut StructuralType, 1, range);
        }
        // Remove any components that just got subsumed.
        let mut i: i32 = 2;
        while i < size {
            if Self::Is(&(*result).base.Get(i), range) {
                size = size.wrapping_sub(1);
                StructuralType::Set(result as *mut StructuralType, i, (*result).base.Get(size));
            } else {
                i = i.wrapping_add(1);
            }
        }
        size
    }

    pub unsafe fn ToLimits(bits: usize, zone: *mut Zone) -> RangeType_Limits {
        let number_bits = BitsetType::NumberBits(bits);
        if number_bits == BitsetType::kNone {
            return RangeType_Limits::Empty();
        }
        RangeType_Limits::new_f64(BitsetType::Min(number_bits), BitsetType::Max(number_bits))
    }

    pub unsafe fn IntersectRangeAndBitset(range: Self, bitset: Self, zone: *mut Zone) -> RangeType_Limits {
        let range_lims = RangeType_Limits::new(Self::AsRange(&raw const range));
        let bitset_lims = Self::ToLimits(bitset.AsBitset(), zone);
        RangeType_Limits::Intersect(range_lims, bitset_lims)
    }

    pub unsafe fn IntersectAux(
        mut lhs: Self,
        mut rhs: Self,
        result: *mut UnionType,
        mut size: i32,
        lims: *mut RangeType_Limits,
        zone: *mut Zone,
    ) -> i32 {
        if lhs.IsUnion() {
            let mut i: i32 = 0;
            let n = (*Self::AsUnion(&raw const lhs)).base.Length();
            while i < n {
                size = Self::IntersectAux((*Self::AsUnion(&raw const lhs)).base.Get(i), rhs, result, size, lims, zone);
                i = i.wrapping_add(1);
            }
            return size;
        }
        if rhs.IsUnion() {
            let mut i: i32 = 0;
            let n = (*Self::AsUnion(&raw const rhs)).base.Length();
            while i < n {
                size = Self::IntersectAux(lhs, (*Self::AsUnion(&raw const rhs)).base.Get(i), result, size, lims, zone);
                i = i.wrapping_add(1);
            }
            return size;
        }
        if BitsetType::IsNone(Self::BitsetLub(&raw const lhs) & Self::BitsetLub(&raw const rhs)) {
            return size;
        }
        if lhs.IsRange() {
            if rhs.IsBitset() {
                let mut lim = Self::IntersectRangeAndBitset(lhs, rhs, zone);
                if !RangeType_Limits::IsEmpty(&raw mut lim) {
                    *lims = RangeType_Limits::Union(lim, *lims);
                }
                return size;
            }
            if rhs.IsRange() {
                let mut lim = RangeType_Limits::Intersect(
                    RangeType_Limits::new(Self::AsRange(&raw const lhs)),
                    RangeType_Limits::new(Self::AsRange(&raw const rhs)),
                );
                if !RangeType_Limits::IsEmpty(&raw mut lim) {
                    *lims = RangeType_Limits::Union(lim, *lims);
                }
            }
            return size;
        }
        if rhs.IsRange() {
            // This case is handled symmetrically above.
            return Self::IntersectAux(rhs, lhs, result, size, lims, zone);
        }
        if lhs.IsBitset() || rhs.IsBitset() {
            return Self::AddToUnion(*if lhs.IsBitset() { &raw mut rhs } else { &raw mut lhs }, result, size, zone);
        }
        if Self::SimplyEquals(&raw const lhs, rhs) {
            return Self::AddToUnion(lhs, result, size, zone);
        }
        size
    }

    /// Make sure that we produce a well-formed range and bitset:
    /// If the range is non-empty, the number bits in the bitset should be
    /// clear. Moreover, if we have a canonical range (such as Signed32),
    /// we want to produce a bitset rather than a range.
    pub unsafe fn NormalizeRangeAndBitset(range: Self, bits: *mut usize, zone: *mut Zone) -> Self {
        // Fast path: If the bitset does not mention numbers, we can just keep the
        // range.
        let number_bits = BitsetType::NumberBits(*bits);
        if number_bits == 0 {
            return range;
        }
        // If the range is semantically contained within the bitset, return None and
        // leave the bitset untouched.
        let range_lub = Self::BitsetLub(&raw const range);
        if BitsetType::Is(range_lub, *bits) {
            return Self::None_();
        }
        // Slow path: reconcile the bitset range and the range.
        let bitset_min = BitsetType::Min(number_bits);
        let bitset_max = BitsetType::Max(number_bits);
        let mut range_min = Self::Min(&raw const range);
        let mut range_max = Self::Max(&raw const range);
        // Remove the number bits from the bitset, they would just confuse us now.
        // NOTE: bits contains OtherNumber iff bits contains PlainNumber, in which
        // case we already returned after the subtype check above.
        *bits &= !number_bits;
        if range_min <= bitset_min && range_max >= bitset_max {
            // Bitset is contained within the range, just return the range.
            return range;
        }
        if bitset_min < range_min {
            range_min = bitset_min;
        }
        if bitset_max > range_max {
            range_max = bitset_max;
        }
        Self::Range_f64(range_min, range_max, zone)
    }

    pub unsafe fn Constant(value: f64, zone: *mut Zone) -> Self {
        if RangeType::IsInteger(value) {
            return Self::Range_f64(value, value, zone);
        } else if IsMinusZero(value) {
            return Self::MinusZero();
        } else if isnan_f64(value) {
            return Self::NaN();
        }
        Self::OtherNumberConstant(value, zone)
    }

    pub unsafe fn Constant_JSHeapBroker_ptr_Handle_Object_Zone_ptr(
        broker: *mut JSHeapBroker,
        value: Handle<Object>,
        zone: *mut Zone,
    ) -> Self {
        // TODO(jgruber,chromium:1209798): Using kAssumeMemoryFence works around
        // the fact that the graph stores handles (and not refs). The assumption is
        // that any handle inserted into the graph is safe to read; but we don't
        // preserve the reason why it is safe to read. Thus we must over-approximate
        // here and assume the existence of a memory fence. In the future, we should
        // consider having the graph store ObjectRefs or ObjectData pointer instead,
        // which would make new ref construction here unnecessary.
        let ref_ = MakeRefAssumeMemoryFence_Object(broker, value);
        Self::Constant_JSHeapBroker_ptr_ObjectRef_Zone_ptr(broker, ref_, zone)
    }

    pub unsafe fn Constant_JSHeapBroker_ptr_ObjectRef_Zone_ptr(
        broker: *mut JSHeapBroker,
        ref_: ObjectRef,
        zone: *mut Zone,
    ) -> Self {
        if ObjectRef::IsSmi(&raw const ref_) {
            return Self::Constant(ObjectRef::AsSmi(&raw const ref_) as f64, zone);
        }
        if ObjectRef::IsString(&raw const ref_) && !ObjectRef::IsInternalizedString(&raw const ref_) {
            return Self::String_();
        }
        if ObjectRef::IsJSPrimitiveWrapper(&raw const ref_)
            && JSPrimitiveWrapperRef::IsStringWrapper(&ObjectRef::AsJSPrimitiveWrapper(&raw const ref_), broker)
        {
            return Self::StringWrapper();
        }
        if ObjectRef::HoleType(&raw const ref_) != hole_type::kNone {
            return Self::Hole();
        }
        if ObjectRef::IsJSTypedArray(&raw const ref_) {
            return Self::TypedArray();
        }
        // If we see a HeapNumber wrapped in a Constant node,
        // then it should be a mutable HeapNumber, and it should be
        // treated as HeapConstants. Any other number, should
        // use Type::Constant(double, Zone*).
        Self::HeapConstant(ObjectRef::AsHeapObject(&raw const ref_), broker, zone)
    }

    pub unsafe fn Union(type1: Self, type2: Self, zone: *mut Zone) -> Self {
        // Fast case: bit sets.
        if type1.IsBitset() && type2.IsBitset() {
            return Self::NewBitset(type1.AsBitset() | type2.AsBitset());
        }
        // Fast case: top or bottom types.
        if type1.IsAny() || type2.IsNone() {
            return type1;
        }
        if type2.IsAny() || type1.IsNone() {
            return type2;
        }
        // Semi-fast case.
        if Self::Is(&raw const type1, type2) {
            return type2;
        }
        if Self::Is(&raw const type2, type1) {
            return type1;
        }
        // Slow case: create union.
        let size1: i32 = if type1.IsUnion() { (*Self::AsUnion(&raw const type1)).base.Length() } else { 1 };
        let size2: i32 = if type2.IsUnion() { (*Self::AsUnion(&raw const type2)).base.Length() } else { 1 };
        let mut size: i32 = 0;
        if SignedAddOverflow32(size1, size2, &raw mut size) {
            return Self::Any();
        }
        if SignedAddOverflow32(size, 2, &raw mut size) {
            return Self::Any();
        }
        let result = UnionType::New(size, zone);
        size = 0;
        // Compute the new bitset.
        let mut new_bitset = Self::BitsetGlb(&raw const type1) | Self::BitsetGlb(&raw const type2);
        // Deal with ranges.
        let mut range = Self::None_();
        let range1 = Self::GetRange(&raw const type1);
        let range2 = Self::GetRange(&raw const type2);
        if range1.op_ne(Self::new_TypeBase_ptr(std::ptr::null_mut::<TypeBase>()))
            && range2.op_ne(Self::new_TypeBase_ptr(std::ptr::null_mut::<TypeBase>()))
        {
            let lims = RangeType_Limits::Union(
                RangeType_Limits::new(Self::AsRange(&raw const range1)),
                RangeType_Limits::new(Self::AsRange(&raw const range2)),
            );
            let union_range = Self::Range(lims, zone);
            range = Self::NormalizeRangeAndBitset(union_range, &raw mut new_bitset, zone);
        } else if range1.op_ne(Self::new_TypeBase_ptr(std::ptr::null_mut::<TypeBase>())) {
            range = Self::NormalizeRangeAndBitset(range1, &raw mut new_bitset, zone);
        } else if range2.op_ne(Self::new_TypeBase_ptr(std::ptr::null_mut::<TypeBase>())) {
            range = Self::NormalizeRangeAndBitset(range2, &raw mut new_bitset, zone);
        }
        let bits = Self::NewBitset(new_bitset);
        let v_1 = size;
        size = v_1.wrapping_add(1);
        StructuralType::Set(result as *mut StructuralType, v_1, bits);
        if !range.IsNone() {
            let v_2 = size;
            size = v_2.wrapping_add(1);
            StructuralType::Set(result as *mut StructuralType, v_2, range);
        }
        size = Self::AddToUnion(type1, result, size, zone);
        size = Self::AddToUnion(type2, result, size, zone);
        Self::NormalizeUnion(result, size, zone)
    }

    /// Add [type] to [result] unless [type] is bitset, range, or already subsumed.
    /// Return new size of [result].
    pub unsafe fn AddToUnion(type_: Self, result: *mut UnionType, mut size: i32, zone: *mut Zone) -> i32 {
        if type_.IsBitset() || type_.IsRange() {
            return size;
        }
        if type_.IsUnion() {
            let mut i: i32 = 0;
            let n = (*Self::AsUnion(&raw const type_)).base.Length();
            while i < n {
                size = Self::AddToUnion((*Self::AsUnion(&raw const type_)).base.Get(i), result, size, zone);
                i = i.wrapping_add(1);
            }
            return size;
        }
        for i in 0..size {
            if Self::Is(&raw const type_, (*result).base.Get(i)) {
                return size;
            }
        }
        StructuralType::Set(result as *mut StructuralType, size, type_);
        size = size.wrapping_add(1);
        size
    }

    pub unsafe fn NormalizeUnion(unioned: *mut UnionType, size: i32, zone: *mut Zone) -> Self {
        // If the union has just one element, return it.
        if size == 1 {
            return (*unioned).base.Get(0);
        }
        let bits = (*unioned).base.Get(0).AsBitset();
        // If the union only consists of a range, we can get rid of the union.
        if size == 2 && bits == BitsetType::kNone {
            if (*unioned).base.Get(1).IsRange() {
                return Self::Range_f64(
                    RangeType::Min(Self::AsRange(&(*unioned).base.Get(1))),
                    RangeType::Max(Self::AsRange(&(*unioned).base.Get(1))),
                    zone,
                );
            }
        }
        StructuralType::Shrink(unioned as *mut StructuralType, size);
        Self::new_TypeBase_ptr(&raw mut (*unioned).base.base)
    }

    pub unsafe fn NumConstants(this: *const Self) -> i32 {
        if (*this).IsHeapConstant() || (*this).IsOtherNumberConstant() {
            1
        } else if (*this).IsUnion() {
            let mut result: i32 = 0;
            let mut i: i32 = 0;
            let n = (*Self::AsUnion(this)).base.Length();
            while i < n {
                if (*Self::AsUnion(this)).base.Get(i).IsHeapConstant() {
                    result = result.wrapping_add(1);
                }
                i = i.wrapping_add(1);
            }
            result
        } else {
            0
        }
    }
}

impl BitsetType {
    // -----------------------------------------------------------------------------
    // Printing.

    pub unsafe fn Name(bits: usize) -> *const i8 {
        match bits {
            Self::kNone => c"None".as_ptr(),
            Self::kNegative31 => c"Negative31".as_ptr(),
            Self::kNull => c"Null".as_ptr(),
            Self::kUndefined => c"Undefined".as_ptr(),
            Self::kBoolean => c"Boolean".as_ptr(),
            Self::kUnsigned30 => c"Unsigned30".as_ptr(),
            Self::kMinusZero => c"MinusZero".as_ptr(),
            Self::kNaN => c"NaN".as_ptr(),
            Self::kSymbol => c"Symbol".as_ptr(),
            Self::kInternalizedString => c"InternalizedString".as_ptr(),
            Self::kOtherCallable => c"OtherCallable".as_ptr(),
            Self::kOtherObject => c"OtherObject".as_ptr(),
            Self::kOtherUndetectable => c"OtherUndetectable".as_ptr(),
            Self::kCallableProxy => c"CallableProxy".as_ptr(),
            Self::kOtherProxy => c"OtherProxy".as_ptr(),
            Self::kCallableFunction => c"CallableFunction".as_ptr(),
            Self::kClassConstructor => c"ClassConstructor".as_ptr(),
            Self::kBoundFunction => c"BoundFunction".as_ptr(),
            Self::kOtherInternal => c"OtherInternal".as_ptr(),
            Self::kExternalPointer => c"ExternalPointer".as_ptr(),
            Self::kArray => c"Array".as_ptr(),
            Self::kUnsignedBigInt63 => c"UnsignedBigInt63".as_ptr(),
            Self::kOtherUnsignedBigInt64 => c"OtherUnsignedBigInt64".as_ptr(),
            Self::kNegativeBigInt63 => c"NegativeBigInt63".as_ptr(),
            Self::kOtherBigInt => c"OtherBigInt".as_ptr(),
            Self::kWasmObject => c"WasmObject".as_ptr(),
            Self::kSandboxedPointer => c"SandboxedPointer".as_ptr(),
            Self::kMachine => c"Machine".as_ptr(),
            Self::kHole => c"Hole".as_ptr(),
            Self::kStringWrapper => c"StringWrapper".as_ptr(),
            Self::kTypedArray => c"TypedArray".as_ptr(),
            Self::kSigned31 => c"Signed31".as_ptr(),
            Self::kSigned32 => c"Signed32".as_ptr(),
            Self::kSigned32OrMinusZero => c"Signed32OrMinusZero".as_ptr(),
            Self::kSigned32OrMinusZeroOrNaN => c"Signed32OrMinusZeroOrNaN".as_ptr(),
            Self::kNegative32 => c"Negative32".as_ptr(),
            Self::kUnsigned31 => c"Unsigned31".as_ptr(),
            Self::kUnsigned32 => c"Unsigned32".as_ptr(),
            Self::kUnsigned32OrMinusZero => c"Unsigned32OrMinusZero".as_ptr(),
            Self::kUnsigned32OrMinusZeroOrNaN => c"Unsigned32OrMinusZeroOrNaN".as_ptr(),
            Self::kIntegral32 => c"Integral32".as_ptr(),
            Self::kIntegral32OrMinusZero => c"Integral32OrMinusZero".as_ptr(),
            Self::kIntegral32OrMinusZeroOrNaN => c"Integral32OrMinusZeroOrNaN".as_ptr(),
            Self::kPlainNumber => c"PlainNumber".as_ptr(),
            Self::kOrderedNumber => c"OrderedNumber".as_ptr(),
            Self::kMinusZeroOrNaN => c"MinusZeroOrNaN".as_ptr(),
            Self::kNumber => c"Number".as_ptr(),
            Self::kSignedBigInt64 => c"SignedBigInt64".as_ptr(),
            Self::kUnsignedBigInt64 => c"UnsignedBigInt64".as_ptr(),
            Self::kBigInt => c"BigInt".as_ptr(),
            Self::kNumeric => c"Numeric".as_ptr(),
            Self::kString => c"String".as_ptr(),
            Self::kStringOrStringWrapper => c"StringOrStringWrapper".as_ptr(),
            Self::kUniqueName => c"UniqueName".as_ptr(),
            Self::kName => c"Name".as_ptr(),
            Self::kInternalizedStringOrNull => c"InternalizedStringOrNull".as_ptr(),
            Self::kBooleanOrNumber => c"BooleanOrNumber".as_ptr(),
            Self::kBooleanOrNullOrNumber => c"BooleanOrNullOrNumber".as_ptr(),
            Self::kBooleanOrNullOrUndefined => c"BooleanOrNullOrUndefined".as_ptr(),
            Self::kNullOrNumber => c"NullOrNumber".as_ptr(),
            Self::kNullOrUndefined => c"NullOrUndefined".as_ptr(),
            Self::kUndetectable => c"Undetectable".as_ptr(),
            Self::kNumberOrHole => c"NumberOrHole".as_ptr(),
            Self::kNumberOrOddball => c"NumberOrOddball".as_ptr(),
            Self::kNumberOrOddballOrHole => c"NumberOrOddballOrHole".as_ptr(),
            Self::kNumericOrString => c"NumericOrString".as_ptr(),
            Self::kNumberOrUndefined => c"NumberOrUndefined".as_ptr(),
            Self::kNumberOrUndefinedOrHole => c"NumberOrUndefinedOrHole".as_ptr(),
            Self::kPlainPrimitive => c"PlainPrimitive".as_ptr(),
            Self::kNonBigIntPrimitive => c"NonBigIntPrimitive".as_ptr(),
            Self::kPrimitive => c"Primitive".as_ptr(),
            Self::kOtherUndetectableOrUndefined => c"OtherUndetectableOrUndefined".as_ptr(),
            Self::kProxy => c"Proxy".as_ptr(),
            Self::kArrayOrOtherObject => c"ArrayOrOtherObject".as_ptr(),
            Self::kArrayOrProxy => c"ArrayOrProxy".as_ptr(),
            Self::kStringWrapperOrOtherObject => c"StringWrapperOrOtherObject".as_ptr(),
            Self::kFunction => c"Function".as_ptr(),
            Self::kDetectableCallable => c"DetectableCallable".as_ptr(),
            Self::kCallable => c"Callable".as_ptr(),
            Self::kNonCallable => c"NonCallable".as_ptr(),
            Self::kNonCallableOrNull => c"NonCallableOrNull".as_ptr(),
            Self::kDetectableObject => c"DetectableObject".as_ptr(),
            Self::kDetectableReceiver => c"DetectableReceiver".as_ptr(),
            Self::kDetectableReceiverOrNull => c"DetectableReceiverOrNull".as_ptr(),
            Self::kObject => c"Object".as_ptr(),
            Self::kReceiver => c"Receiver".as_ptr(),
            Self::kReceiverOrUndefined => c"ReceiverOrUndefined".as_ptr(),
            Self::kReceiverOrNull => c"ReceiverOrNull".as_ptr(),
            Self::kReceiverOrNullOrUndefined => c"ReceiverOrNullOrUndefined".as_ptr(),
            Self::kSymbolOrReceiver => c"SymbolOrReceiver".as_ptr(),
            Self::kStringOrReceiver => c"StringOrReceiver".as_ptr(),
            Self::kUnique => c"Unique".as_ptr(),
            Self::kInternal => c"Internal".as_ptr(),
            Self::kNonInternal => c"NonInternal".as_ptr(),
            Self::kNonBigInt => c"NonBigInt".as_ptr(),
            Self::kNonNumber => c"NonNumber".as_ptr(),
            Self::kStringOrOddball => c"StringOrOddball".as_ptr(),
            Self::kAny => c"Any".as_ptr(),
            Self::kOtherUnsigned31 => c"OtherUnsigned31".as_ptr(),
            Self::kOtherUnsigned32 => c"OtherUnsigned32".as_ptr(),
            Self::kOtherSigned32 => c"OtherSigned32".as_ptr(),
            Self::kOtherNumber => c"OtherNumber".as_ptr(),
            Self::kOtherString => c"OtherString".as_ptr(),
            _ => std::ptr::null::<i8>(),
        }
    }

    pub unsafe fn Print(os: *mut ostream, mut bits: usize) {
        let name = Self::Name(bits);
        if !name.is_null() {
            op_shl_char_traits_i8_i8_ptr(os, name);
            return;
        }
        // clang-format off
        // clang-format on

        let mut is_first = true;
        op_shl_char_traits_i8_i8_ptr(os, c"(".as_ptr());
        let mut i = (rt::len(BitsetType_Print_named_bitsets.p()) - 1) as i32;
        while bits != 0 && i >= 0 {
            let subset = *(BitsetType_Print_named_bitsets.p() as *const usize).offset(i as isize);
            if (bits & subset) == subset {
                if !is_first {
                    op_shl_char_traits_i8_i8_ptr(os, c" | ".as_ptr());
                }
                is_first = false;
                op_shl_char_traits_i8_i8_ptr(os, Self::Name(subset));
                bits = bits.wrapping_sub(subset);
            }
            i = i.wrapping_sub(1);
        }
        op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    }
}

/// clang-format off
pub static BitsetType_Print_named_bitsets: rt::Const<[usize; 103]> = rt::Const::new([
    BitsetType::kOtherUnsigned31,
    BitsetType::kOtherUnsigned32,
    BitsetType::kOtherSigned32,
    BitsetType::kOtherNumber,
    BitsetType::kOtherString,
    BitsetType::kNone,
    BitsetType::kNegative31,
    BitsetType::kNull,
    BitsetType::kUndefined,
    BitsetType::kBoolean,
    BitsetType::kUnsigned30,
    BitsetType::kMinusZero,
    BitsetType::kNaN,
    BitsetType::kSymbol,
    BitsetType::kInternalizedString,
    BitsetType::kOtherCallable,
    BitsetType::kOtherObject,
    BitsetType::kOtherUndetectable,
    BitsetType::kCallableProxy,
    BitsetType::kOtherProxy,
    BitsetType::kCallableFunction,
    BitsetType::kClassConstructor,
    BitsetType::kBoundFunction,
    BitsetType::kOtherInternal,
    BitsetType::kExternalPointer,
    BitsetType::kArray,
    BitsetType::kUnsignedBigInt63,
    BitsetType::kOtherUnsignedBigInt64,
    BitsetType::kNegativeBigInt63,
    BitsetType::kOtherBigInt,
    BitsetType::kWasmObject,
    BitsetType::kSandboxedPointer,
    BitsetType::kMachine,
    BitsetType::kHole,
    BitsetType::kStringWrapper,
    BitsetType::kTypedArray,
    BitsetType::kSigned31,
    BitsetType::kSigned32,
    BitsetType::kSigned32OrMinusZero,
    BitsetType::kSigned32OrMinusZeroOrNaN,
    BitsetType::kNegative32,
    BitsetType::kUnsigned31,
    BitsetType::kUnsigned32,
    BitsetType::kUnsigned32OrMinusZero,
    BitsetType::kUnsigned32OrMinusZeroOrNaN,
    BitsetType::kIntegral32,
    BitsetType::kIntegral32OrMinusZero,
    BitsetType::kIntegral32OrMinusZeroOrNaN,
    BitsetType::kPlainNumber,
    BitsetType::kOrderedNumber,
    BitsetType::kMinusZeroOrNaN,
    BitsetType::kNumber,
    BitsetType::kSignedBigInt64,
    BitsetType::kUnsignedBigInt64,
    BitsetType::kBigInt,
    BitsetType::kNumeric,
    BitsetType::kString,
    BitsetType::kStringOrStringWrapper,
    BitsetType::kUniqueName,
    BitsetType::kName,
    BitsetType::kInternalizedStringOrNull,
    BitsetType::kBooleanOrNumber,
    BitsetType::kBooleanOrNullOrNumber,
    BitsetType::kBooleanOrNullOrUndefined,
    BitsetType::kNullOrNumber,
    BitsetType::kNullOrUndefined,
    BitsetType::kUndetectable,
    BitsetType::kNumberOrHole,
    BitsetType::kNumberOrOddball,
    BitsetType::kNumberOrOddballOrHole,
    BitsetType::kNumericOrString,
    BitsetType::kNumberOrUndefined,
    BitsetType::kNumberOrUndefinedOrHole,
    BitsetType::kPlainPrimitive,
    BitsetType::kNonBigIntPrimitive,
    BitsetType::kPrimitive,
    BitsetType::kOtherUndetectableOrUndefined,
    BitsetType::kProxy,
    BitsetType::kArrayOrOtherObject,
    BitsetType::kArrayOrProxy,
    BitsetType::kStringWrapperOrOtherObject,
    BitsetType::kFunction,
    BitsetType::kDetectableCallable,
    BitsetType::kCallable,
    BitsetType::kNonCallable,
    BitsetType::kNonCallableOrNull,
    BitsetType::kDetectableObject,
    BitsetType::kDetectableReceiver,
    BitsetType::kDetectableReceiverOrNull,
    BitsetType::kObject,
    BitsetType::kReceiver,
    BitsetType::kReceiverOrUndefined,
    BitsetType::kReceiverOrNull,
    BitsetType::kReceiverOrNullOrUndefined,
    BitsetType::kSymbolOrReceiver,
    BitsetType::kStringOrReceiver,
    BitsetType::kUnique,
    BitsetType::kInternal,
    BitsetType::kNonInternal,
    BitsetType::kNonBigInt,
    BitsetType::kNonNumber,
    BitsetType::kStringOrOddball,
    BitsetType::kAny,
]);

impl Type {
    // Printing.

    pub unsafe fn PrintTo(this: *const Self, os: *mut ostream) {
        if (*this).IsBitset() {
            BitsetType::Print(os, (*this).AsBitset());
        } else if (*this).IsHeapConstant() {
            op_shl_char_traits_i8_i8_ptr(
                crate::src::compiler::heap_refs::op_shl(
                    op_shl_char_traits_i8_i8_ptr(os, c"HeapConstant(".as_ptr()),
                    HeapConstantType::Ref(Self::AsHeapConstant(this)).base,
                ),
                c")".as_ptr(),
            );
        } else if (*this).IsOtherNumberConstant() {
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_f64(
                    op_shl_char_traits_i8_i8_ptr(os, c"OtherNumberConstant(".as_ptr()),
                    (*Self::AsOtherNumberConstant(this)).Value(),
                ),
                c")".as_ptr(),
            );
        } else if (*this).IsRange() {
            let saved_flags = ios_base::setf(rt::virtual_base::<ostream, ios_base>(os, -3), ios_base::fixed);
            let saved_precision = ios_base::precision_isize(rt::virtual_base::<ostream, ios_base>(os, -3), 0);
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_f64(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_f64(
                            op_shl_char_traits_i8_i8_ptr(os, c"Range(".as_ptr()),
                            RangeType::Min(Self::AsRange(this)),
                        ),
                        c", ".as_ptr(),
                    ),
                    RangeType::Max(Self::AsRange(this)),
                ),
                c")".as_ptr(),
            );
            ios_base::flags(rt::virtual_base::<ostream, ios_base>(os, -3), saved_flags);
            ios_base::precision_isize(rt::virtual_base::<ostream, ios_base>(os, -3), saved_precision);
        } else if (*this).IsUnion() {
            op_shl_char_traits_i8_i8_ptr(os, c"(".as_ptr());
            let mut i: i32 = 0;
            let n = (*Self::AsUnion(this)).base.Length();
            while i < n {
                let type_i = (*Self::AsUnion(this)).base.Get(i);
                if i > 0 {
                    op_shl_char_traits_i8_i8_ptr(os, c" | ".as_ptr());
                }
                op_shl(os, type_i);
                i = i.wrapping_add(1);
            }
            op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
        } else if (*this).IsTuple() {
            op_shl_char_traits_i8_i8_ptr(os, c"<".as_ptr());
            let mut i: i32 = 0;
            let n = (*Self::AsTuple(this)).Arity();
            while i < n {
                let type_i = (*Self::AsTuple(this)).Element(i);
                if i > 0 {
                    op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
                }
                op_shl(os, type_i);
                i = i.wrapping_add(1);
            }
            op_shl_char_traits_i8_i8_ptr(os, c">".as_ptr());
        } else if (*this).IsWasm() {
            {
                let mut t_2 = rt::room!(TypeInModule);
                rt::temp!(t_1, string);
                op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(os, c"Wasm:".as_ptr()), {
                    ValueTypeBase::name(t_1.p(), {
                        t_2 = Self::AsWasm(this);
                        &raw const t_2.type_.base
                    });
                    t_1.live()
                });
            }
        } else {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
    }
}

impl BitsetType {
    pub unsafe fn SignedSmall() -> usize { if SmiValuesAre31Bits() { Self::kSigned31 } else { Self::kSigned32 } }

    pub unsafe fn UnsignedSmall() -> usize { if SmiValuesAre31Bits() { Self::kUnsigned30 } else { Self::kUnsigned31 } }
}

impl Type {
    pub unsafe fn Tuple_Type(first: Self, second: Self, third: Self, zone: *mut Zone) -> Self {
        let tuple = TupleType::New(3, zone);
        TupleType::InitElement(tuple, 0, first);
        TupleType::InitElement(tuple, 1, second);
        TupleType::InitElement(tuple, 2, third);
        Self::FromTypeBase(&raw mut (*tuple).base.base)
    }

    pub unsafe fn Tuple(first: Self, second: Self, zone: *mut Zone) -> Self {
        let tuple = TupleType::New(2, zone);
        TupleType::InitElement(tuple, 0, first);
        TupleType::InitElement(tuple, 1, second);
        Self::FromTypeBase(&raw mut (*tuple).base.base)
    }

    pub unsafe fn OtherNumberConstant(value: f64, zone: *mut Zone) -> Self {
        Self::FromTypeBase(OtherNumberConstantType::New(value, zone) as *mut TypeBase)
    }

    pub unsafe fn HeapConstant(value: HeapObjectRef, broker: *mut JSHeapBroker, zone: *mut Zone) -> Self {
        let bitset =
            BitsetType::Lub_HeapObjectType_ref(HeapObjectRef::GetHeapObjectType(&raw const value, broker), broker);
        if Self::IsSingleton(&Self::new_usize(bitset)) {
            return Self::new_usize(bitset);
        }
        Self::new_TypeBase_ptr(HeapConstantType::New(value, bitset, zone) as *mut TypeBase)
    }

    pub unsafe fn Range_f64(min: f64, max: f64, zone: *mut Zone) -> Self {
        Self::FromTypeBase(RangeType::New_f64(min, max, zone) as *mut TypeBase)
    }

    pub unsafe fn Range(lims: RangeType_Limits, zone: *mut Zone) -> Self {
        Self::FromTypeBase(RangeType::New(lims, zone) as *mut TypeBase)
    }

    pub unsafe fn AsHeapConstant(this: *const Self) -> *const HeapConstantType {
        (*this).ToTypeBase() as *const HeapConstantType
    }

    pub unsafe fn AsOtherNumberConstant(this: *const Self) -> *const OtherNumberConstantType {
        (*this).ToTypeBase() as *const OtherNumberConstantType
    }

    pub unsafe fn AsRange(this: *const Self) -> *const RangeType { (*this).ToTypeBase() as *const RangeType }

    pub unsafe fn AsTuple(this: *const Self) -> *const TupleType { (*this).ToTypeBase() as *const TupleType }

    pub unsafe fn AsUnion(this: *const Self) -> *const UnionType { (*this).ToTypeBase() as *const UnionType }

    pub unsafe fn Wasm_ValueType(value_type: ValueType, module: *const WasmModule, zone: *mut Zone) -> Self {
        Self::FromTypeBase(WasmType::New(value_type, module, zone) as *mut TypeBase)
    }

    pub unsafe fn Wasm(type_in_module: TypeInModule, zone: *mut Zone) -> Self {
        Self::Wasm_ValueType(type_in_module.type_, type_in_module.module, zone)
    }

    pub unsafe fn AsWasm(this: *const Self) -> TypeInModule {
        let wasm_type = (*this).ToTypeBase() as *const WasmType;
        TypeInModule::new_ValueType((*wasm_type).value_type(), (*wasm_type).module())
    }
}

pub unsafe fn op_shl(os: *mut ostream, type_: Type) -> *mut ostream {
    Type::PrintTo(&raw const type_, os);
    os
}

impl Type {
    pub unsafe fn AllocateOnHeap(this: *mut Self, factory: *mut Factory) -> Handle<TurbofanType> {
        if (*this).IsBitset() {
            let bits = (*this).AsBitset();
            let low = (bits & 0xffffffff) as u32;
            let high = ((bits >> 32) & 0xffffffff) as u32;
            Handle::<TurbofanType>::new_T_172::<TurbofanBitsetType>(Factory::NewTurbofanBitsetType(
                factory,
                low,
                high,
                allocation_type::kYoung,
            ))
        } else if (*this).IsUnion() {
            let union_type = Self::AsUnion(this);
            let mut result = Self::AllocateOnHeap(&mut (*union_type).base.Get(0), factory);
            let mut i: i32 = 1;
            while i < (*union_type).base.Length() {
                result = Handle::<TurbofanType>::new_T_172::<TurbofanUnionType>(Factory::NewTurbofanUnionType(
                    factory,
                    DirectHandle::<TurbofanType>::internal_new_T_674_f08ef(result),
                    DirectHandle::<TurbofanType>::internal_new_T_674_f08ef(Self::AllocateOnHeap(
                        &mut (*union_type).base.Get(i),
                        factory,
                    )),
                    allocation_type::kYoung,
                ));
                i = i.wrapping_add(1);
            }
            result
        } else if (*this).IsHeapConstant() {
            Handle::<TurbofanType>::new_T_172::<TurbofanHeapConstantType>(Factory::NewTurbofanHeapConstantType(
                factory,
                DirectHandle::<HeapObject>::internal_new_T_674_f08ef(HeapConstantType::Value(Self::AsHeapConstant(
                    this,
                ))),
                allocation_type::kYoung,
            ))
        } else if (*this).IsOtherNumberConstant() {
            Handle::<TurbofanType>::new_T_172::<TurbofanOtherNumberConstantType>(
                Factory::NewTurbofanOtherNumberConstantType(
                    factory,
                    (*Self::AsOtherNumberConstant(this)).Value(),
                    allocation_type::kYoung,
                ),
            )
        } else if (*this).IsRange() {
            Handle::<TurbofanType>::new_T_172::<TurbofanRangeType>(Factory::NewTurbofanRangeType(
                factory,
                RangeType::Min(Self::AsRange(this)),
                RangeType::Max(Self::AsRange(this)),
                allocation_type::kYoung,
            ))
        } else {
            // Other types are not supported for type assertions.
            rt::fatal!(V8_Fatal, c"unreachable code")
        }
    }
}

// -----------------------------------------------------------------------------
// Bitset types (internal).

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitsetType {
    pub _empty: u8,
}

pub type BitsetType_Enum = usize;
impl BitsetType {
    pub const kOtherUnsigned31: BitsetType_Enum = 1 << 1;
    pub const kOtherUnsigned32: BitsetType_Enum = 1 << 2;
    pub const kOtherSigned32: BitsetType_Enum = 1 << 3;
    pub const kOtherNumber: BitsetType_Enum = 1 << 4;
    pub const kOtherString: BitsetType_Enum = 1 << 5;
    pub const kNone: BitsetType_Enum = 0;
    pub const kNegative31: BitsetType_Enum = 1 << 6;
    pub const kNull: BitsetType_Enum = 1 << 7;
    pub const kUndefined: BitsetType_Enum = 1 << 8;
    pub const kBoolean: BitsetType_Enum = 1 << 9;
    pub const kUnsigned30: BitsetType_Enum = 1 << 10;
    pub const kMinusZero: BitsetType_Enum = 1 << 11;
    pub const kNaN: BitsetType_Enum = 1 << 12;
    pub const kSymbol: BitsetType_Enum = 1 << 13;
    pub const kInternalizedString: BitsetType_Enum = 1 << 14;
    pub const kOtherCallable: BitsetType_Enum = 1 << 15;
    pub const kOtherObject: BitsetType_Enum = 1 << 16;
    pub const kOtherUndetectable: BitsetType_Enum = 1 << 17;
    pub const kCallableProxy: BitsetType_Enum = 1 << 18;
    pub const kOtherProxy: BitsetType_Enum = 1 << 19;
    pub const kCallableFunction: BitsetType_Enum = 1 << 20;
    pub const kClassConstructor: BitsetType_Enum = 1 << 21;
    pub const kBoundFunction: BitsetType_Enum = 1 << 22;
    pub const kOtherInternal: BitsetType_Enum = 1 << 23;
    pub const kExternalPointer: BitsetType_Enum = 1 << 24;
    pub const kArray: BitsetType_Enum = 1 << 25;
    pub const kUnsignedBigInt63: BitsetType_Enum = 1 << 26;
    pub const kOtherUnsignedBigInt64: BitsetType_Enum = 1 << 27;
    pub const kNegativeBigInt63: BitsetType_Enum = 1 << 28;
    pub const kOtherBigInt: BitsetType_Enum = 1 << 29;
    pub const kWasmObject: BitsetType_Enum = 1 << 30;
    pub const kSandboxedPointer: BitsetType_Enum = 1 << 31;
    pub const kMachine: BitsetType_Enum = 1 << 32;
    pub const kHole: BitsetType_Enum = 1 << 33;
    pub const kStringWrapper: BitsetType_Enum = 1 << 34;
    pub const kTypedArray: BitsetType_Enum = 1 << 35;
    pub const kSigned31: BitsetType_Enum = BitsetType::kUnsigned30 | BitsetType::kNegative31;
    pub const kSigned32: BitsetType_Enum =
        BitsetType::kSigned31 | BitsetType::kOtherUnsigned31 | BitsetType::kOtherSigned32;
    pub const kSigned32OrMinusZero: BitsetType_Enum = BitsetType::kSigned32 | BitsetType::kMinusZero;
    pub const kSigned32OrMinusZeroOrNaN: BitsetType_Enum =
        BitsetType::kSigned32 | BitsetType::kMinusZero | BitsetType::kNaN;
    pub const kNegative32: BitsetType_Enum = BitsetType::kNegative31 | BitsetType::kOtherSigned32;
    pub const kUnsigned31: BitsetType_Enum = BitsetType::kUnsigned30 | BitsetType::kOtherUnsigned31;
    pub const kUnsigned32: BitsetType_Enum =
        BitsetType::kUnsigned30 | BitsetType::kOtherUnsigned31 | BitsetType::kOtherUnsigned32;
    pub const kUnsigned32OrMinusZero: BitsetType_Enum = BitsetType::kUnsigned32 | BitsetType::kMinusZero;
    pub const kUnsigned32OrMinusZeroOrNaN: BitsetType_Enum =
        BitsetType::kUnsigned32 | BitsetType::kMinusZero | BitsetType::kNaN;
    pub const kIntegral32: BitsetType_Enum = BitsetType::kSigned32 | BitsetType::kUnsigned32;
    pub const kIntegral32OrMinusZero: BitsetType_Enum = BitsetType::kIntegral32 | BitsetType::kMinusZero;
    pub const kIntegral32OrMinusZeroOrNaN: BitsetType_Enum = BitsetType::kIntegral32OrMinusZero | BitsetType::kNaN;
    pub const kPlainNumber: BitsetType_Enum = BitsetType::kIntegral32 | BitsetType::kOtherNumber;
    pub const kOrderedNumber: BitsetType_Enum = BitsetType::kPlainNumber | BitsetType::kMinusZero;
    pub const kMinusZeroOrNaN: BitsetType_Enum = BitsetType::kMinusZero | BitsetType::kNaN;
    pub const kNumber: BitsetType_Enum = BitsetType::kOrderedNumber | BitsetType::kNaN;
    pub const kSignedBigInt64: BitsetType_Enum = BitsetType::kUnsignedBigInt63 | BitsetType::kNegativeBigInt63;
    pub const kUnsignedBigInt64: BitsetType_Enum = BitsetType::kUnsignedBigInt63 | BitsetType::kOtherUnsignedBigInt64;
    pub const kBigInt: BitsetType_Enum =
        BitsetType::kSignedBigInt64 | BitsetType::kOtherUnsignedBigInt64 | BitsetType::kOtherBigInt;
    pub const kNumeric: BitsetType_Enum = BitsetType::kNumber | BitsetType::kBigInt;
    pub const kString: BitsetType_Enum = BitsetType::kInternalizedString | BitsetType::kOtherString;
    pub const kStringOrStringWrapper: BitsetType_Enum = BitsetType::kString | BitsetType::kStringWrapper;
    pub const kUniqueName: BitsetType_Enum = BitsetType::kSymbol | BitsetType::kInternalizedString;
    pub const kName: BitsetType_Enum = BitsetType::kSymbol | BitsetType::kString;
    pub const kInternalizedStringOrNull: BitsetType_Enum = BitsetType::kInternalizedString | BitsetType::kNull;
    pub const kBooleanOrNumber: BitsetType_Enum = BitsetType::kBoolean | BitsetType::kNumber;
    pub const kBooleanOrNullOrNumber: BitsetType_Enum = BitsetType::kBooleanOrNumber | BitsetType::kNull;
    pub const kBooleanOrNullOrUndefined: BitsetType_Enum =
        BitsetType::kBoolean | BitsetType::kNull | BitsetType::kUndefined;
    pub const kNullOrNumber: BitsetType_Enum = BitsetType::kNull | BitsetType::kNumber;
    pub const kNullOrUndefined: BitsetType_Enum = BitsetType::kNull | BitsetType::kUndefined;
    pub const kUndetectable: BitsetType_Enum = BitsetType::kNullOrUndefined | BitsetType::kOtherUndetectable;
    pub const kNumberOrHole: BitsetType_Enum = BitsetType::kNumber | BitsetType::kHole;
    pub const kNumberOrOddball: BitsetType_Enum = BitsetType::kNumber | BitsetType::kBooleanOrNullOrUndefined;
    pub const kNumberOrOddballOrHole: BitsetType_Enum = BitsetType::kNumberOrOddball | BitsetType::kHole;
    pub const kNumericOrString: BitsetType_Enum = BitsetType::kNumeric | BitsetType::kString;
    pub const kNumberOrUndefined: BitsetType_Enum = BitsetType::kNumber | BitsetType::kUndefined;
    pub const kNumberOrUndefinedOrHole: BitsetType_Enum = BitsetType::kNumberOrUndefined | BitsetType::kHole;
    pub const kPlainPrimitive: BitsetType_Enum =
        BitsetType::kNumber | BitsetType::kString | BitsetType::kBoolean | BitsetType::kNullOrUndefined;
    pub const kNonBigIntPrimitive: BitsetType_Enum = BitsetType::kSymbol | BitsetType::kPlainPrimitive;
    pub const kPrimitive: BitsetType_Enum = BitsetType::kBigInt | BitsetType::kNonBigIntPrimitive;
    pub const kOtherUndetectableOrUndefined: BitsetType_Enum = BitsetType::kOtherUndetectable | BitsetType::kUndefined;
    pub const kProxy: BitsetType_Enum = BitsetType::kCallableProxy | BitsetType::kOtherProxy;
    pub const kArrayOrOtherObject: BitsetType_Enum = BitsetType::kArray | BitsetType::kOtherObject;
    pub const kArrayOrProxy: BitsetType_Enum = BitsetType::kArray | BitsetType::kProxy;
    pub const kStringWrapperOrOtherObject: BitsetType_Enum = BitsetType::kStringWrapper | BitsetType::kOtherObject;
    pub const kFunction: BitsetType_Enum = BitsetType::kCallableFunction | BitsetType::kClassConstructor;
    pub const kDetectableCallable: BitsetType_Enum =
        BitsetType::kFunction | BitsetType::kBoundFunction | BitsetType::kOtherCallable | BitsetType::kCallableProxy;
    pub const kCallable: BitsetType_Enum = BitsetType::kDetectableCallable | BitsetType::kOtherUndetectable;
    pub const kNonCallable: BitsetType_Enum = BitsetType::kArray
        | BitsetType::kStringWrapper
        | BitsetType::kTypedArray
        | BitsetType::kOtherObject
        | BitsetType::kOtherProxy
        | BitsetType::kWasmObject;
    pub const kNonCallableOrNull: BitsetType_Enum = BitsetType::kNonCallable | BitsetType::kNull;
    pub const kDetectableObject: BitsetType_Enum = BitsetType::kArray
        | BitsetType::kFunction
        | BitsetType::kBoundFunction
        | BitsetType::kStringWrapper
        | BitsetType::kTypedArray
        | BitsetType::kOtherCallable
        | BitsetType::kOtherObject;
    pub const kDetectableReceiver: BitsetType_Enum =
        BitsetType::kDetectableObject | BitsetType::kProxy | BitsetType::kWasmObject;
    pub const kDetectableReceiverOrNull: BitsetType_Enum = BitsetType::kDetectableReceiver | BitsetType::kNull;
    pub const kObject: BitsetType_Enum = BitsetType::kDetectableObject | BitsetType::kOtherUndetectable;
    pub const kReceiver: BitsetType_Enum = BitsetType::kObject | BitsetType::kProxy | BitsetType::kWasmObject;
    pub const kReceiverOrUndefined: BitsetType_Enum = BitsetType::kReceiver | BitsetType::kUndefined;
    pub const kReceiverOrNull: BitsetType_Enum = BitsetType::kReceiver | BitsetType::kNull;
    pub const kReceiverOrNullOrUndefined: BitsetType_Enum =
        BitsetType::kReceiver | BitsetType::kNull | BitsetType::kUndefined;
    pub const kSymbolOrReceiver: BitsetType_Enum = BitsetType::kSymbol | BitsetType::kReceiver;
    pub const kStringOrReceiver: BitsetType_Enum = BitsetType::kString | BitsetType::kReceiver;
    pub const kUnique: BitsetType_Enum = BitsetType::kBoolean
        | BitsetType::kUniqueName
        | BitsetType::kNull
        | BitsetType::kUndefined
        | BitsetType::kHole
        | BitsetType::kReceiver;
    pub const kInternal: BitsetType_Enum =
        BitsetType::kHole | BitsetType::kExternalPointer | BitsetType::kSandboxedPointer | BitsetType::kOtherInternal;
    pub const kNonInternal: BitsetType_Enum = BitsetType::kPrimitive | BitsetType::kReceiver;
    pub const kNonBigInt: BitsetType_Enum = BitsetType::kNonBigIntPrimitive | BitsetType::kReceiver;
    pub const kNonNumber: BitsetType_Enum =
        BitsetType::kBigInt | BitsetType::kUnique | BitsetType::kString | BitsetType::kInternal;
    pub const kStringOrOddball: BitsetType_Enum = BitsetType::kString | BitsetType::kBooleanOrNullOrUndefined;
    pub const kAny: BitsetType_Enum = 0xfffffffffffffffe;
    pub const kUnusedEOL: BitsetType_Enum = 0;

    #[inline]
    pub unsafe fn IsNone(bits: usize) -> bool { bits == Self::kNone }

    #[inline]
    pub unsafe fn Is(bits1: usize, bits2: usize) -> bool { (bits1 | bits2) == bits2 }

    #[inline]
    pub unsafe fn Lub_HeapObjectType_ref(type_: HeapObjectType, broker: *mut JSHeapBroker) -> usize {
        Self::Lub_HeapObjectType(type_, broker)
    }

    #[inline]
    pub unsafe fn Lub_MapRef_JSHeapBroker_ptr(map: MapRef, broker: *mut JSHeapBroker) -> usize {
        Self::Lub_MapRef_MapRef_JSHeapBroker_ptr_148(map, broker)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitsetType_Boundary {
    pub internal: usize,
    pub external: usize,
    pub min: f64,
}

/// -----------------------------------------------------------------------------
/// Superclass for non-bitset types (internal).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeBase {
    pub kind_: TypeBase_Kind,
}

pub type TypeBase_Kind = u32;
impl TypeBase {
    pub const kHeapConstant: TypeBase_Kind = 0;
    pub const kOtherNumberConstant: TypeBase_Kind = 1;
    pub const kTuple: TypeBase_Kind = 2;
    pub const kUnion: TypeBase_Kind = 3;
    pub const kRange: TypeBase_Kind = 4;
    pub const kWasm: TypeBase_Kind = 5;

    #[inline]
    pub unsafe fn kind(self) -> TypeBase_Kind { self.kind_ }

    #[inline]
    pub unsafe fn new(kind: TypeBase_Kind) -> Self { Self { kind_: kind } }
}

// -----------------------------------------------------------------------------
// Range types.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RangeType {
    pub base: TypeBase,
    pub bitset_: usize,
    pub limits_: RangeType_Limits,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RangeType_Limits {
    pub min: f64,
    pub max: f64,
}

impl RangeType_Limits {
    #[inline]
    pub unsafe fn new_f64(min: f64, max: f64) -> Self { Self { min, max } }

    #[inline]
    pub unsafe fn new(range: *const RangeType) -> Self {
        Self { min: RangeType::Min(range), max: RangeType::Max(range) }
    }

    #[inline]
    pub unsafe fn Empty() -> Self { Self::new_f64(1.0, 0.0) }
}

impl RangeType {
    #[inline]
    pub unsafe fn Min(this: *const Self) -> f64 { (*this).limits_.min }

    #[inline]
    pub unsafe fn Max(this: *const Self) -> f64 { (*this).limits_.max }

    #[inline]
    pub unsafe fn IsInteger(x: f64) -> bool {
        // Allows for infinities.
        rt::math::nearbyint(x) == x && !IsMinusZero(x)
    }

    #[inline]
    pub unsafe fn New_f64(min: f64, max: f64, zone: *mut Zone) -> *mut Self {
        Self::New(RangeType_Limits::new_f64(min, max), zone)
    }

    #[inline]
    pub unsafe fn New(lim: RangeType_Limits, zone: *mut Zone) -> *mut Self {
        let bits = BitsetType::Lub_f64(lim.min, lim.max);
        Zone::internal_New_T_102_41a51::<Self>(zone, Self::new(bits, lim))
    }

    #[inline]
    pub unsafe fn new(bitset: usize, limits: RangeType_Limits) -> Self {
        Self { base: TypeBase::new(TypeBase::kRange), bitset_: bitset, limits_: limits }
    }

    #[inline]
    pub unsafe fn Lub(this: *const Self) -> usize { (*this).bitset_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmType {
    pub base: TypeBase,
    pub value_type_: ValueType,
    pub module_: *const WasmModule,
}

impl WasmType {
    #[inline]
    pub unsafe fn New(value_type: ValueType, module: *const WasmModule, zone: *mut Zone) -> *mut Self {
        Zone::internal_New_T_102_41a51::<Self>(zone, Self::new(value_type, module))
    }

    #[inline]
    pub unsafe fn value_type(self) -> ValueType { self.value_type_ }

    #[inline]
    pub unsafe fn module(self) -> *const WasmModule { self.module_ }

    #[inline]
    pub unsafe fn new(value_type: ValueType, module: *const WasmModule) -> Self {
        Self { base: TypeBase::new(TypeBase::kWasm), value_type_: value_type, module_: module }
    }

    #[inline]
    pub unsafe fn Lub(self) -> usize {
        // TODO(manoskouk): Specify more concrete types.
        BitsetType::kAny
    }
}

// -----------------------------------------------------------------------------
// The actual type.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Type {
    /// If LSB is set, the payload is a bitset; if LSB is clear, the payload is
    /// a pointer to a subtype of the TypeBase class.
    pub payload_: usize,
}

impl Type {
    #[inline]
    pub unsafe fn Any() -> Self { Self::NewBitset(BitsetType::kAny) }

    #[inline]
    pub unsafe fn Array() -> Self { Self::NewBitset(BitsetType::kArray) }

    #[inline]
    pub unsafe fn ArrayOrOtherObject() -> Self { Self::NewBitset(BitsetType::kArrayOrOtherObject) }

    #[inline]
    pub unsafe fn ArrayOrProxy() -> Self { Self::NewBitset(BitsetType::kArrayOrProxy) }

    #[inline]
    pub unsafe fn BigInt() -> Self { Self::NewBitset(BitsetType::kBigInt) }

    #[inline]
    pub unsafe fn Boolean() -> Self { Self::NewBitset(BitsetType::kBoolean) }

    #[inline]
    pub unsafe fn BooleanOrNullOrNumber() -> Self { Self::NewBitset(BitsetType::kBooleanOrNullOrNumber) }

    #[inline]
    pub unsafe fn BooleanOrNullOrUndefined() -> Self { Self::NewBitset(BitsetType::kBooleanOrNullOrUndefined) }

    #[inline]
    pub unsafe fn BooleanOrNumber() -> Self { Self::NewBitset(BitsetType::kBooleanOrNumber) }

    #[inline]
    pub unsafe fn BoundFunction() -> Self { Self::NewBitset(BitsetType::kBoundFunction) }

    #[inline]
    pub unsafe fn Callable() -> Self { Self::NewBitset(BitsetType::kCallable) }

    #[inline]
    pub unsafe fn CallableFunction() -> Self { Self::NewBitset(BitsetType::kCallableFunction) }

    #[inline]
    pub unsafe fn CallableProxy() -> Self { Self::NewBitset(BitsetType::kCallableProxy) }

    #[inline]
    pub unsafe fn ClassConstructor() -> Self { Self::NewBitset(BitsetType::kClassConstructor) }

    #[inline]
    pub unsafe fn DetectableCallable() -> Self { Self::NewBitset(BitsetType::kDetectableCallable) }

    #[inline]
    pub unsafe fn DetectableObject() -> Self { Self::NewBitset(BitsetType::kDetectableObject) }

    #[inline]
    pub unsafe fn DetectableReceiver() -> Self { Self::NewBitset(BitsetType::kDetectableReceiver) }

    #[inline]
    pub unsafe fn DetectableReceiverOrNull() -> Self { Self::NewBitset(BitsetType::kDetectableReceiverOrNull) }

    #[inline]
    pub unsafe fn ExternalPointer() -> Self { Self::NewBitset(BitsetType::kExternalPointer) }

    #[inline]
    pub unsafe fn Function() -> Self { Self::NewBitset(BitsetType::kFunction) }

    #[inline]
    pub unsafe fn Hole() -> Self { Self::NewBitset(BitsetType::kHole) }

    #[inline]
    pub unsafe fn Integral32() -> Self { Self::NewBitset(BitsetType::kIntegral32) }

    #[inline]
    pub unsafe fn Integral32OrMinusZero() -> Self { Self::NewBitset(BitsetType::kIntegral32OrMinusZero) }

    #[inline]
    pub unsafe fn Integral32OrMinusZeroOrNaN() -> Self { Self::NewBitset(BitsetType::kIntegral32OrMinusZeroOrNaN) }

    #[inline]
    pub unsafe fn Internal() -> Self { Self::NewBitset(BitsetType::kInternal) }

    #[inline]
    pub unsafe fn InternalizedString() -> Self { Self::NewBitset(BitsetType::kInternalizedString) }

    #[inline]
    pub unsafe fn InternalizedStringOrNull() -> Self { Self::NewBitset(BitsetType::kInternalizedStringOrNull) }

    #[inline]
    pub unsafe fn Machine() -> Self { Self::NewBitset(BitsetType::kMachine) }

    #[inline]
    pub unsafe fn MinusZero() -> Self { Self::NewBitset(BitsetType::kMinusZero) }

    #[inline]
    pub unsafe fn MinusZeroOrNaN() -> Self { Self::NewBitset(BitsetType::kMinusZeroOrNaN) }

    #[inline]
    pub unsafe fn NaN() -> Self { Self::NewBitset(BitsetType::kNaN) }

    #[inline]
    pub unsafe fn Name() -> Self { Self::NewBitset(BitsetType::kName) }

    #[inline]
    pub unsafe fn Negative31() -> Self { Self::NewBitset(BitsetType::kNegative31) }

    #[inline]
    pub unsafe fn Negative32() -> Self { Self::NewBitset(BitsetType::kNegative32) }

    #[inline]
    pub unsafe fn NegativeBigInt63() -> Self { Self::NewBitset(BitsetType::kNegativeBigInt63) }

    #[inline]
    pub unsafe fn NonBigInt() -> Self { Self::NewBitset(BitsetType::kNonBigInt) }

    #[inline]
    pub unsafe fn NonBigIntPrimitive() -> Self { Self::NewBitset(BitsetType::kNonBigIntPrimitive) }

    #[inline]
    pub unsafe fn NonCallable() -> Self { Self::NewBitset(BitsetType::kNonCallable) }

    #[inline]
    pub unsafe fn NonCallableOrNull() -> Self { Self::NewBitset(BitsetType::kNonCallableOrNull) }

    #[inline]
    pub unsafe fn NonInternal() -> Self { Self::NewBitset(BitsetType::kNonInternal) }

    #[inline]
    pub unsafe fn NonNumber() -> Self { Self::NewBitset(BitsetType::kNonNumber) }

    #[inline]
    pub unsafe fn None_() -> Self { Self::NewBitset(BitsetType::kNone) }

    #[inline]
    pub unsafe fn Null() -> Self { Self::NewBitset(BitsetType::kNull) }

    #[inline]
    pub unsafe fn NullOrNumber() -> Self { Self::NewBitset(BitsetType::kNullOrNumber) }

    #[inline]
    pub unsafe fn NullOrUndefined() -> Self { Self::NewBitset(BitsetType::kNullOrUndefined) }

    #[inline]
    pub unsafe fn Number() -> Self { Self::NewBitset(BitsetType::kNumber) }

    #[inline]
    pub unsafe fn NumberOrHole() -> Self { Self::NewBitset(BitsetType::kNumberOrHole) }

    #[inline]
    pub unsafe fn NumberOrOddball() -> Self { Self::NewBitset(BitsetType::kNumberOrOddball) }

    #[inline]
    pub unsafe fn NumberOrOddballOrHole() -> Self { Self::NewBitset(BitsetType::kNumberOrOddballOrHole) }

    #[inline]
    pub unsafe fn NumberOrUndefined() -> Self { Self::NewBitset(BitsetType::kNumberOrUndefined) }

    #[inline]
    pub unsafe fn NumberOrUndefinedOrHole() -> Self { Self::NewBitset(BitsetType::kNumberOrUndefinedOrHole) }

    #[inline]
    pub unsafe fn Numeric() -> Self { Self::NewBitset(BitsetType::kNumeric) }

    #[inline]
    pub unsafe fn NumericOrString() -> Self { Self::NewBitset(BitsetType::kNumericOrString) }

    #[inline]
    pub unsafe fn Object() -> Self { Self::NewBitset(BitsetType::kObject) }

    #[inline]
    pub unsafe fn OrderedNumber() -> Self { Self::NewBitset(BitsetType::kOrderedNumber) }

    #[inline]
    pub unsafe fn OtherBigInt() -> Self { Self::NewBitset(BitsetType::kOtherBigInt) }

    #[inline]
    pub unsafe fn OtherCallable() -> Self { Self::NewBitset(BitsetType::kOtherCallable) }

    #[inline]
    pub unsafe fn OtherInternal() -> Self { Self::NewBitset(BitsetType::kOtherInternal) }

    #[inline]
    pub unsafe fn OtherObject() -> Self { Self::NewBitset(BitsetType::kOtherObject) }

    #[inline]
    pub unsafe fn OtherProxy() -> Self { Self::NewBitset(BitsetType::kOtherProxy) }

    #[inline]
    pub unsafe fn OtherUndetectable() -> Self { Self::NewBitset(BitsetType::kOtherUndetectable) }

    #[inline]
    pub unsafe fn OtherUndetectableOrUndefined() -> Self { Self::NewBitset(BitsetType::kOtherUndetectableOrUndefined) }

    #[inline]
    pub unsafe fn OtherUnsignedBigInt64() -> Self { Self::NewBitset(BitsetType::kOtherUnsignedBigInt64) }

    #[inline]
    pub unsafe fn PlainNumber() -> Self { Self::NewBitset(BitsetType::kPlainNumber) }

    #[inline]
    pub unsafe fn PlainPrimitive() -> Self { Self::NewBitset(BitsetType::kPlainPrimitive) }

    #[inline]
    pub unsafe fn Primitive() -> Self { Self::NewBitset(BitsetType::kPrimitive) }

    #[inline]
    pub unsafe fn Proxy() -> Self { Self::NewBitset(BitsetType::kProxy) }

    #[inline]
    pub unsafe fn Receiver() -> Self { Self::NewBitset(BitsetType::kReceiver) }

    #[inline]
    pub unsafe fn ReceiverOrNull() -> Self { Self::NewBitset(BitsetType::kReceiverOrNull) }

    #[inline]
    pub unsafe fn ReceiverOrNullOrUndefined() -> Self { Self::NewBitset(BitsetType::kReceiverOrNullOrUndefined) }

    #[inline]
    pub unsafe fn ReceiverOrUndefined() -> Self { Self::NewBitset(BitsetType::kReceiverOrUndefined) }

    #[inline]
    pub unsafe fn SandboxedPointer() -> Self { Self::NewBitset(BitsetType::kSandboxedPointer) }

    #[inline]
    pub unsafe fn Signed31() -> Self { Self::NewBitset(BitsetType::kSigned31) }

    #[inline]
    pub unsafe fn Signed32() -> Self { Self::NewBitset(BitsetType::kSigned32) }

    #[inline]
    pub unsafe fn Signed32OrMinusZero() -> Self { Self::NewBitset(BitsetType::kSigned32OrMinusZero) }

    #[inline]
    pub unsafe fn Signed32OrMinusZeroOrNaN() -> Self { Self::NewBitset(BitsetType::kSigned32OrMinusZeroOrNaN) }

    #[inline]
    pub unsafe fn SignedBigInt64() -> Self { Self::NewBitset(BitsetType::kSignedBigInt64) }

    #[inline]
    pub unsafe fn String_() -> Self { Self::NewBitset(BitsetType::kString) }

    #[inline]
    pub unsafe fn StringOrOddball() -> Self { Self::NewBitset(BitsetType::kStringOrOddball) }

    #[inline]
    pub unsafe fn StringOrReceiver() -> Self { Self::NewBitset(BitsetType::kStringOrReceiver) }

    #[inline]
    pub unsafe fn StringOrStringWrapper() -> Self { Self::NewBitset(BitsetType::kStringOrStringWrapper) }

    #[inline]
    pub unsafe fn StringWrapper() -> Self { Self::NewBitset(BitsetType::kStringWrapper) }

    #[inline]
    pub unsafe fn StringWrapperOrOtherObject() -> Self { Self::NewBitset(BitsetType::kStringWrapperOrOtherObject) }

    #[inline]
    pub unsafe fn Symbol() -> Self { Self::NewBitset(BitsetType::kSymbol) }

    #[inline]
    pub unsafe fn SymbolOrReceiver() -> Self { Self::NewBitset(BitsetType::kSymbolOrReceiver) }

    #[inline]
    pub unsafe fn TypedArray() -> Self { Self::NewBitset(BitsetType::kTypedArray) }

    #[inline]
    pub unsafe fn Undefined() -> Self { Self::NewBitset(BitsetType::kUndefined) }

    #[inline]
    pub unsafe fn Undetectable() -> Self { Self::NewBitset(BitsetType::kUndetectable) }

    #[inline]
    pub unsafe fn Unique() -> Self { Self::NewBitset(BitsetType::kUnique) }

    #[inline]
    pub unsafe fn UniqueName() -> Self { Self::NewBitset(BitsetType::kUniqueName) }

    #[inline]
    pub unsafe fn Unsigned30() -> Self { Self::NewBitset(BitsetType::kUnsigned30) }

    #[inline]
    pub unsafe fn Unsigned31() -> Self { Self::NewBitset(BitsetType::kUnsigned31) }

    #[inline]
    pub unsafe fn Unsigned32() -> Self { Self::NewBitset(BitsetType::kUnsigned32) }

    #[inline]
    pub unsafe fn Unsigned32OrMinusZero() -> Self { Self::NewBitset(BitsetType::kUnsigned32OrMinusZero) }

    #[inline]
    pub unsafe fn Unsigned32OrMinusZeroOrNaN() -> Self { Self::NewBitset(BitsetType::kUnsigned32OrMinusZeroOrNaN) }

    #[inline]
    pub unsafe fn UnsignedBigInt63() -> Self { Self::NewBitset(BitsetType::kUnsignedBigInt63) }

    #[inline]
    pub unsafe fn UnsignedBigInt64() -> Self { Self::NewBitset(BitsetType::kUnsignedBigInt64) }

    #[inline]
    pub unsafe fn WasmObject() -> Self { Self::NewBitset(BitsetType::kWasmObject) }

    #[inline]
    pub unsafe fn new() -> Self { Self { payload_: 0 } }

    #[inline]
    pub unsafe fn SignedSmall() -> Self { Self::NewBitset(BitsetType::SignedSmall()) }

    #[inline]
    pub unsafe fn UnsignedSmall() -> Self { Self::NewBitset(BitsetType::UnsignedSmall()) }

    #[inline]
    pub unsafe fn For(type_: MapRef, broker: *mut JSHeapBroker) -> Self {
        Self::NewBitset(BitsetType::ExpandInternals(BitsetType::Lub_MapRef_JSHeapBroker_ptr(type_, broker)))
    }

    /// Predicates.
    #[inline]
    pub unsafe fn IsNone(self) -> bool { self.payload_ == Self::None_().payload_ }

    #[inline]
    pub unsafe fn IsInvalid(self) -> bool { self.payload_ == 0 }

    #[inline]
    pub unsafe fn Is(this: *const Self, that: Self) -> bool {
        (*this).payload_ == that.payload_ || Self::SlowIs(this, that)
    }

    #[inline]
    pub unsafe fn Equals(this: *const Self, that: Self) -> bool {
        Self::Is(this, that) && Self::Is(&raw const that, *this)
    }

    /// Inspection.
    #[inline]
    pub unsafe fn IsBitset(self) -> bool { (self.payload_ & 1) != 0 }

    #[inline]
    pub unsafe fn IsRange(self) -> bool { self.IsKind(TypeBase::kRange) }

    #[inline]
    pub unsafe fn IsHeapConstant(self) -> bool { self.IsKind(TypeBase::kHeapConstant) }

    #[inline]
    pub unsafe fn IsOtherNumberConstant(self) -> bool { self.IsKind(TypeBase::kOtherNumberConstant) }

    #[inline]
    pub unsafe fn IsTuple(self) -> bool { self.IsKind(TypeBase::kTuple) }

    #[inline]
    pub unsafe fn IsWasm(self) -> bool { self.IsKind(TypeBase::kWasm) }

    #[inline]
    pub unsafe fn IsSingleton(this: *const Self) -> bool {
        if (*this).IsNone() {
            return false;
        }
        Self::Is(this, Self::Null())
            || Self::Is(this, Self::Undefined())
            || Self::Is(this, Self::MinusZero())
            || Self::Is(this, Self::NaN())
            || (*this).IsHeapConstant()
            || (Self::Is(this, Self::PlainNumber()) && Self::Min(this) == Self::Max(this))
    }

    #[inline]
    pub unsafe fn CanBeAsserted(this: *const Self) -> bool { Self::Is(this, Self::NonInternal()) }

    #[inline]
    pub unsafe fn Invalid() -> Self { Self::new() }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.payload_ == other.payload_ }

    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.payload_ != other.payload_ }

    /// Helpers for testing.
    #[inline]
    pub unsafe fn IsUnionForTesting(this: *mut Self) -> bool { (*this).IsUnion() }

    #[inline]
    pub unsafe fn AsBitsetForTesting(this: *mut Self) -> usize { (*this).AsBitset() }

    #[inline]
    pub unsafe fn AsUnionForTesting(this: *mut Self) -> *const UnionType { Self::AsUnion(this) }

    #[inline]
    pub unsafe fn BitsetGlbForTesting(this: *mut Self) -> Self { Self::NewBitset(Self::BitsetGlb(this)) }

    #[inline]
    pub unsafe fn BitsetLubForTesting(this: *mut Self) -> Self { Self::NewBitset(Self::BitsetLub(this)) }

    #[inline]
    pub unsafe fn new_usize(bits: usize) -> Self { Self { payload_: bits | 1 } }

    #[inline]
    pub unsafe fn new_TypeBase_ptr(type_base: *mut TypeBase) -> Self { Self { payload_: type_base as usize } }

    /// Internal inspection.
    #[inline]
    pub unsafe fn IsKind(self, kind: TypeBase_Kind) -> bool {
        if self.IsBitset() {
            return false;
        }
        let base = self.ToTypeBase();
        (*base).kind() == kind
    }

    #[inline]
    pub unsafe fn ToTypeBase(self) -> *const TypeBase { self.payload_ as *mut TypeBase }

    #[inline]
    pub unsafe fn FromTypeBase(type_: *mut TypeBase) -> Self { Self::new_TypeBase_ptr(type_) }

    #[inline]
    pub unsafe fn IsAny(self) -> bool { self.payload_ == Self::Any().payload_ }

    #[inline]
    pub unsafe fn IsUnion(self) -> bool { self.IsKind(TypeBase::kUnion) }

    #[inline]
    pub unsafe fn AsBitset(self) -> usize { self.payload_ ^ 1 }

    #[inline]
    pub unsafe fn NewBitset(bits: usize) -> Self { Self::new_usize(bits) }
}

#[inline]
pub unsafe fn hash_value(type_: Type) -> usize { type_.payload_ }

// -----------------------------------------------------------------------------
// Constant types.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OtherNumberConstantType {
    pub base: TypeBase,
    pub value_: f64,
}

impl OtherNumberConstantType {
    #[inline]
    pub unsafe fn Value(self) -> f64 { self.value_ }

    #[inline]
    pub unsafe fn New(value: f64, zone: *mut Zone) -> *mut Self {
        Zone::internal_New_T_102_41a51::<Self>(zone, Self::new(value))
    }

    #[inline]
    pub unsafe fn new(value: f64) -> Self {
        let this = Self { base: TypeBase::new(TypeBase::kOtherNumberConstant), value_: value };
        rt::check!(Self::IsOtherNumberConstant(value), V8_Fatal, c"IsOtherNumberConstant(value)");
        this
    }

    #[inline]
    pub unsafe fn Lub(self) -> usize { BitsetType::kOtherNumber }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapConstantType {
    pub base: TypeBase,
    pub bitset_: usize,
    pub heap_ref_: HeapObjectRef,
}

impl HeapConstantType {
    #[inline]
    pub unsafe fn Ref(this: *const Self) -> HeapObjectRef { (*this).heap_ref_ }

    #[inline]
    pub unsafe fn New(heap_ref: HeapObjectRef, bitset: usize, zone: *mut Zone) -> *mut Self {
        Zone::New_HeapConstantType(zone, bitset, heap_ref)
    }

    #[inline]
    pub unsafe fn Lub(this: *const Self) -> usize { (*this).bitset_ }
}

/// -----------------------------------------------------------------------------
/// Superclass for types with variable number of type fields.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructuralType {
    pub base: TypeBase,
    pub length_: i32,
    pub elements_: *mut Type,
}

impl StructuralType {
    #[inline]
    pub unsafe fn LengthForTesting(self) -> i32 { self.Length() }

    #[inline]
    pub unsafe fn Length(self) -> i32 { self.length_ }

    #[inline]
    pub unsafe fn Get(self, i: i32) -> Type { *self.elements_.offset(i as isize) }

    #[inline]
    pub unsafe fn Set(this: *mut Self, i: i32, type_: Type) { *(*this).elements_.offset(i as isize) = type_; }

    #[inline]
    pub unsafe fn Shrink(this: *mut Self, length: i32) { (*this).length_ = length; }

    #[inline]
    pub unsafe fn new(kind: TypeBase_Kind, length: i32, zone: *mut Zone) -> Self {
        Self {
            base: TypeBase::new(kind),
            length_: length,
            elements_: Zone::AllocateArray::<Type>(zone, length as usize),
        }
    }
}

// -----------------------------------------------------------------------------
// Tuple types.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleType {
    pub base: StructuralType,
}

impl TupleType {
    #[inline]
    pub unsafe fn Arity(self) -> i32 { self.base.Length() }

    #[inline]
    pub unsafe fn Element(self, i: i32) -> Type { self.base.Get(i) }

    #[inline]
    pub unsafe fn InitElement(this: *mut Self, i: i32, type_: Type) {
        StructuralType::Set(this as *mut StructuralType, i, type_);
    }

    #[inline]
    pub unsafe fn new(length: i32, zone: *mut Zone) -> Self {
        Self { base: StructuralType::new(TypeBase::kTuple, length, zone) }
    }

    #[inline]
    pub unsafe fn New(length: i32, zone: *mut Zone) -> *mut Self {
        Zone::internal_New_T_102_41a51::<Self>(zone, Self::new(length, zone))
    }
}

/// -----------------------------------------------------------------------------
/// Union types (internal).
/// A union is a structured type with the following invariants:
/// - its length is at least 2
/// - at most one field is a bitset, and it must go into index 0
/// - no field is a union
/// - no field is a subtype of any other field
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionType {
    pub base: StructuralType,
}

impl UnionType {
    #[inline]
    pub unsafe fn new(length: i32, zone: *mut Zone) -> Self {
        Self { base: StructuralType::new(TypeBase::kUnion, length, zone) }
    }

    #[inline]
    pub unsafe fn New(length: i32, zone: *mut Zone) -> *mut Self {
        Zone::internal_New_T_102_41a51::<Self>(zone, Self::new(length, zone))
    }
}
