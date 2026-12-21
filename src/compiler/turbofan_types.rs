// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turbofan-types.cc, src/compiler/turbofan-types.h

use crate::instance_types;
use crate::include::v8_internal::smi_values_are31_bits;
use crate::lib::ios::ios_base;
use crate::lib::math::isnan_f64;
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::string::string;
use crate::src::base::bits::signed_add_overflow32;
use crate::src::base::hashing::HashValueWithId;
use crate::src::base::logging::{check, unreachable};
use crate::src::common::globals::AllocationType;
use crate::src::compiler::heap_refs::{
    HeapObjectRef, HeapObjectType, HoleType, MapRef, ObjectRef, OddballType, print_object_ref,
};
use crate::src::compiler::js_heap_broker::{JSHeapBroker, make_ref_assume_memory_fence_handle_object};
use crate::src::compiler::operator::OpShl;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2};
use crate::src::heap::factory::Factory;
use crate::src::numbers::conversions::{is_int32_double, is_minus_zero, is_uint32_double};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use crate::src::objects::turbofan_types::TurbofanType;
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::wasm::wasm_subtyping::{TypeInModule, is_subtype_of_value_type_with_super_module};
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

// -----------------------------------------------------------------------------
// Bitset types (internal).

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitsetType {
    pub _empty: u8,
}

pub type BitsetTypeEnum = usize;
impl BitsetType {
    pub const OTHER_UNSIGNED31: BitsetTypeEnum = 1 << 1;
    pub const OTHER_UNSIGNED32: BitsetTypeEnum = 1 << 2;
    pub const OTHER_SIGNED32: BitsetTypeEnum = 1 << 3;
    pub const OTHER_NUMBER: BitsetTypeEnum = 1 << 4;
    pub const OTHER_STRING: BitsetTypeEnum = 1 << 5;
    pub const NONE: BitsetTypeEnum = 0;
    pub const NEGATIVE31: BitsetTypeEnum = 1 << 6;
    pub const NULL: BitsetTypeEnum = 1 << 7;
    pub const UNDEFINED: BitsetTypeEnum = 1 << 8;
    pub const BOOLEAN: BitsetTypeEnum = 1 << 9;
    pub const UNSIGNED30: BitsetTypeEnum = 1 << 10;
    pub const MINUS_ZERO: BitsetTypeEnum = 1 << 11;
    pub const NAN: BitsetTypeEnum = 1 << 12;
    pub const SYMBOL: BitsetTypeEnum = 1 << 13;
    pub const INTERNALIZED_STRING: BitsetTypeEnum = 1 << 14;
    pub const OTHER_CALLABLE: BitsetTypeEnum = 1 << 15;
    pub const OTHER_OBJECT: BitsetTypeEnum = 1 << 16;
    pub const OTHER_UNDETECTABLE: BitsetTypeEnum = 1 << 17;
    pub const CALLABLE_PROXY: BitsetTypeEnum = 1 << 18;
    pub const OTHER_PROXY: BitsetTypeEnum = 1 << 19;
    pub const CALLABLE_FUNCTION: BitsetTypeEnum = 1 << 20;
    pub const CLASS_CONSTRUCTOR: BitsetTypeEnum = 1 << 21;
    pub const BOUND_FUNCTION: BitsetTypeEnum = 1 << 22;
    pub const OTHER_INTERNAL: BitsetTypeEnum = 1 << 23;
    pub const EXTERNAL_POINTER: BitsetTypeEnum = 1 << 24;
    pub const ARRAY: BitsetTypeEnum = 1 << 25;
    pub const UNSIGNED_BIGINT63: BitsetTypeEnum = 1 << 26;
    pub const OTHER_UNSIGNED_BIGINT64: BitsetTypeEnum = 1 << 27;
    pub const NEGATIVE_BIGINT63: BitsetTypeEnum = 1 << 28;
    pub const OTHER_BIGINT: BitsetTypeEnum = 1 << 29;
    pub const WASM_OBJECT: BitsetTypeEnum = 1 << 30;
    pub const SANDBOXED_POINTER: BitsetTypeEnum = 1 << 31;
    pub const MACHINE: BitsetTypeEnum = 1 << 32;
    pub const HOLE: BitsetTypeEnum = 1 << 33;
    pub const STRING_WRAPPER: BitsetTypeEnum = 1 << 34;
    pub const TYPED_ARRAY: BitsetTypeEnum = 1 << 35;
    pub const SIGNED31: BitsetTypeEnum = Self::UNSIGNED30 | Self::NEGATIVE31;
    pub const SIGNED32: BitsetTypeEnum = Self::SIGNED31 | Self::OTHER_UNSIGNED31 | Self::OTHER_SIGNED32;
    pub const SIGNED32_OR_MINUS_ZERO: BitsetTypeEnum = Self::SIGNED32 | Self::MINUS_ZERO;
    pub const SIGNED32_OR_MINUS_ZERO_OR_NAN: BitsetTypeEnum = Self::SIGNED32 | Self::MINUS_ZERO | Self::NAN;
    pub const NEGATIVE32: BitsetTypeEnum = Self::NEGATIVE31 | Self::OTHER_SIGNED32;
    pub const UNSIGNED31: BitsetTypeEnum = Self::UNSIGNED30 | Self::OTHER_UNSIGNED31;
    pub const UNSIGNED32: BitsetTypeEnum = Self::UNSIGNED30 | Self::OTHER_UNSIGNED31 | Self::OTHER_UNSIGNED32;
    pub const UNSIGNED32_OR_MINUS_ZERO: BitsetTypeEnum = Self::UNSIGNED32 | Self::MINUS_ZERO;
    pub const UNSIGNED32_OR_MINUS_ZERO_OR_NAN: BitsetTypeEnum = Self::UNSIGNED32 | Self::MINUS_ZERO | Self::NAN;
    pub const INTEGRAL32: BitsetTypeEnum = Self::SIGNED32 | Self::UNSIGNED32;
    pub const INTEGRAL32_OR_MINUS_ZERO: BitsetTypeEnum = Self::INTEGRAL32 | Self::MINUS_ZERO;
    pub const INTEGRAL32_OR_MINUS_ZERO_OR_NAN: BitsetTypeEnum = Self::INTEGRAL32_OR_MINUS_ZERO | Self::NAN;
    pub const PLAIN_NUMBER: BitsetTypeEnum = Self::INTEGRAL32 | Self::OTHER_NUMBER;
    pub const ORDERED_NUMBER: BitsetTypeEnum = Self::PLAIN_NUMBER | Self::MINUS_ZERO;
    pub const MINUS_ZERO_OR_NAN: BitsetTypeEnum = Self::MINUS_ZERO | Self::NAN;
    pub const NUMBER: BitsetTypeEnum = Self::ORDERED_NUMBER | Self::NAN;
    pub const SIGNED_BIGINT64: BitsetTypeEnum = Self::UNSIGNED_BIGINT63 | Self::NEGATIVE_BIGINT63;
    pub const UNSIGNED_BIGINT64: BitsetTypeEnum = Self::UNSIGNED_BIGINT63 | Self::OTHER_UNSIGNED_BIGINT64;
    pub const BIGINT: BitsetTypeEnum = Self::SIGNED_BIGINT64 | Self::OTHER_UNSIGNED_BIGINT64 | Self::OTHER_BIGINT;
    pub const NUMERIC: BitsetTypeEnum = Self::NUMBER | Self::BIGINT;
    pub const STRING: BitsetTypeEnum = Self::INTERNALIZED_STRING | Self::OTHER_STRING;
    pub const STRING_OR_STRING_WRAPPER: BitsetTypeEnum = Self::STRING | Self::STRING_WRAPPER;
    pub const UNIQUE_NAME: BitsetTypeEnum = Self::SYMBOL | Self::INTERNALIZED_STRING;
    pub const NAME: BitsetTypeEnum = Self::SYMBOL | Self::STRING;
    pub const INTERNALIZED_STRING_OR_NULL: BitsetTypeEnum = Self::INTERNALIZED_STRING | Self::NULL;
    pub const BOOLEAN_OR_NUMBER: BitsetTypeEnum = Self::BOOLEAN | Self::NUMBER;
    pub const BOOLEAN_OR_NULL_OR_NUMBER: BitsetTypeEnum = Self::BOOLEAN_OR_NUMBER | Self::NULL;
    pub const BOOLEAN_OR_NULL_OR_UNDEFINED: BitsetTypeEnum = Self::BOOLEAN | Self::NULL | Self::UNDEFINED;
    pub const NULL_OR_NUMBER: BitsetTypeEnum = Self::NULL | Self::NUMBER;
    pub const NULL_OR_UNDEFINED: BitsetTypeEnum = Self::NULL | Self::UNDEFINED;
    pub const UNDETECTABLE: BitsetTypeEnum = Self::NULL_OR_UNDEFINED | Self::OTHER_UNDETECTABLE;
    pub const NUMBER_OR_HOLE: BitsetTypeEnum = Self::NUMBER | Self::HOLE;
    pub const NUMBER_OR_ODDBALL: BitsetTypeEnum = Self::NUMBER | Self::BOOLEAN_OR_NULL_OR_UNDEFINED;
    pub const NUMBER_OR_ODDBALL_OR_HOLE: BitsetTypeEnum = Self::NUMBER_OR_ODDBALL | Self::HOLE;
    pub const NUMERIC_OR_STRING: BitsetTypeEnum = Self::NUMERIC | Self::STRING;
    pub const NUMBER_OR_UNDEFINED: BitsetTypeEnum = Self::NUMBER | Self::UNDEFINED;
    pub const NUMBER_OR_UNDEFINED_OR_HOLE: BitsetTypeEnum = Self::NUMBER_OR_UNDEFINED | Self::HOLE;
    pub const PLAIN_PRIMITIVE: BitsetTypeEnum = Self::NUMBER | Self::STRING | Self::BOOLEAN | Self::NULL_OR_UNDEFINED;
    pub const NON_BIGINT_PRIMITIVE: BitsetTypeEnum = Self::SYMBOL | Self::PLAIN_PRIMITIVE;
    pub const PRIMITIVE: BitsetTypeEnum = Self::BIGINT | Self::NON_BIGINT_PRIMITIVE;
    pub const OTHER_UNDETECTABLE_OR_UNDEFINED: BitsetTypeEnum = Self::OTHER_UNDETECTABLE | Self::UNDEFINED;
    pub const PROXY: BitsetTypeEnum = Self::CALLABLE_PROXY | Self::OTHER_PROXY;
    pub const ARRAY_OR_OTHER_OBJECT: BitsetTypeEnum = Self::ARRAY | Self::OTHER_OBJECT;
    pub const ARRAY_OR_PROXY: BitsetTypeEnum = Self::ARRAY | Self::PROXY;
    pub const STRING_WRAPPER_OR_OTHER_OBJECT: BitsetTypeEnum = Self::STRING_WRAPPER | Self::OTHER_OBJECT;
    pub const FUNCTION: BitsetTypeEnum = Self::CALLABLE_FUNCTION | Self::CLASS_CONSTRUCTOR;
    pub const DETECTABLE_CALLABLE: BitsetTypeEnum =
        Self::FUNCTION | Self::BOUND_FUNCTION | Self::OTHER_CALLABLE | Self::CALLABLE_PROXY;
    pub const CALLABLE: BitsetTypeEnum = Self::DETECTABLE_CALLABLE | Self::OTHER_UNDETECTABLE;
    pub const NON_CALLABLE: BitsetTypeEnum = Self::ARRAY
        | Self::STRING_WRAPPER
        | Self::TYPED_ARRAY
        | Self::OTHER_OBJECT
        | Self::OTHER_PROXY
        | Self::WASM_OBJECT;
    pub const NON_CALLABLE_OR_NULL: BitsetTypeEnum = Self::NON_CALLABLE | Self::NULL;
    pub const DETECTABLE_OBJECT: BitsetTypeEnum = Self::ARRAY
        | Self::FUNCTION
        | Self::BOUND_FUNCTION
        | Self::STRING_WRAPPER
        | Self::TYPED_ARRAY
        | Self::OTHER_CALLABLE
        | Self::OTHER_OBJECT;
    pub const DETECTABLE_RECEIVER: BitsetTypeEnum = Self::DETECTABLE_OBJECT | Self::PROXY | Self::WASM_OBJECT;
    pub const DETECTABLE_RECEIVER_OR_NULL: BitsetTypeEnum = Self::DETECTABLE_RECEIVER | Self::NULL;
    pub const OBJECT: BitsetTypeEnum = Self::DETECTABLE_OBJECT | Self::OTHER_UNDETECTABLE;
    pub const RECEIVER: BitsetTypeEnum = Self::OBJECT | Self::PROXY | Self::WASM_OBJECT;
    pub const RECEIVER_OR_UNDEFINED: BitsetTypeEnum = Self::RECEIVER | Self::UNDEFINED;
    pub const RECEIVER_OR_NULL: BitsetTypeEnum = Self::RECEIVER | Self::NULL;
    pub const RECEIVER_OR_NULL_OR_UNDEFINED: BitsetTypeEnum = Self::RECEIVER | Self::NULL | Self::UNDEFINED;
    pub const SYMBOL_OR_RECEIVER: BitsetTypeEnum = Self::SYMBOL | Self::RECEIVER;
    pub const STRING_OR_RECEIVER: BitsetTypeEnum = Self::STRING | Self::RECEIVER;
    pub const UNIQUE: BitsetTypeEnum =
        Self::BOOLEAN | Self::UNIQUE_NAME | Self::NULL | Self::UNDEFINED | Self::HOLE | Self::RECEIVER;
    pub const INTERNAL: BitsetTypeEnum =
        Self::HOLE | Self::EXTERNAL_POINTER | Self::SANDBOXED_POINTER | Self::OTHER_INTERNAL;
    pub const NON_INTERNAL: BitsetTypeEnum = Self::PRIMITIVE | Self::RECEIVER;
    pub const NON_BIGINT: BitsetTypeEnum = Self::NON_BIGINT_PRIMITIVE | Self::RECEIVER;
    pub const NON_NUMBER: BitsetTypeEnum = Self::BIGINT | Self::UNIQUE | Self::STRING | Self::INTERNAL;
    pub const STRING_OR_ODDBALL: BitsetTypeEnum = Self::STRING | Self::BOOLEAN_OR_NULL_OR_UNDEFINED;
    pub const ANY: BitsetTypeEnum = 0xfffffffffffffffe;
    pub const UNUSED_EOL: BitsetTypeEnum = 0;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitsetTypeBoundary {
    pub internal: usize,
    pub external: usize,
    pub min: f64,
}

impl BitsetType {
    #[inline]
    pub unsafe fn is_none(bits: usize) -> bool { bits == Self::NONE }

    #[inline]
    pub unsafe fn is(bits1: usize, bits2: usize) -> bool { (bits1 | bits2) == bits2 }

    #[inline]
    pub unsafe fn lub_heap_object_type(type_: HeapObjectType, broker: Ptr<JSHeapBroker>) -> usize {
        Self::lub_map_heap_object_type(type_, broker)
    }

    #[inline]
    pub unsafe fn lub_map_ref(map: MapRef, broker: Ptr<JSHeapBroker>) -> usize { Self::lub_map_map_ref(map, broker) }
}

/// -----------------------------------------------------------------------------
/// Superclass for non-bitset types (internal).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeBase {
    pub kind: TypeBaseKind,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TypeBaseKind {
    HeapConstant,
    OtherNumberConstant,
    Tuple,
    Union,
    Range,
    Wasm,
}

impl TypeBase {
    #[inline]
    pub unsafe fn kind(self) -> TypeBaseKind { self.kind }

    #[inline]
    pub unsafe fn new(kind: TypeBaseKind) -> Self { Self { kind } }
}

// -----------------------------------------------------------------------------
// Range types.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RangeType {
    pub base: TypeBase,
    pub bitset: usize,
    pub limits: RangeTypeLimits,
}

rt::derives!(RangeType, base: TypeBase);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RangeTypeLimits {
    pub min: f64,
    pub max: f64,
}

impl RangeTypeLimits {
    #[inline]
    pub unsafe fn with_min(min: f64, max: f64) -> Self { Self { min, max } }

    #[inline]
    pub unsafe fn new(range: Ptr<RangeType>) -> Self { Self { min: range.min(), max: range.max() } }

    #[inline]
    pub unsafe fn empty() -> Self { Self::with_min(1.0, 0.0) }
}

impl RangeType {
    #[inline]
    pub unsafe fn min(&self) -> f64 { self.limits.min }

    #[inline]
    pub unsafe fn max(&self) -> f64 { self.limits.max }

    #[inline]
    pub unsafe fn is_integer(x: f64) -> bool {
        // Allows for infinities.
        rt::math::nearbyint(x) == x && !is_minus_zero(x)
    }

    #[inline]
    pub unsafe fn make_f64(min: f64, max: f64, zone: Ptr<Zone>) -> Ptr<Self> {
        Self::make(RangeTypeLimits::with_min(min, max), zone)
    }

    #[inline]
    pub unsafe fn make(lim: RangeTypeLimits, zone: Ptr<Zone>) -> Ptr<Self> {
        rt::dcheck!(Self::is_integer(lim.min) && Self::is_integer(lim.max));
        rt::dcheck!(lim.min <= lim.max);
        let bits = BitsetType::lub_with_max(lim.min, lim.max);
        zone.make(Self::new(bits, lim))
    }

    #[inline]
    pub unsafe fn new(bitset: usize, limits: RangeTypeLimits) -> Self {
        Self { base: TypeBase::new(TypeBaseKind::Range), bitset, limits }
    }

    #[inline]
    pub unsafe fn lub(&self) -> usize { self.bitset }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmType {
    pub base: TypeBase,
    pub value_type: ValueType,
    pub module: Ptr<WasmModule>,
}

rt::derives!(WasmType, base: TypeBase);

impl WasmType {
    #[inline]
    pub unsafe fn make(value_type: ValueType, module: Ptr<WasmModule>, zone: Ptr<Zone>) -> Ptr<Self> {
        zone.make(Self::new(value_type, module))
    }

    #[inline]
    pub unsafe fn value_type(self) -> ValueType { self.value_type }

    #[inline]
    pub unsafe fn module(self) -> Ptr<WasmModule> { self.module }

    #[inline]
    pub unsafe fn new(value_type: ValueType, module: Ptr<WasmModule>) -> Self {
        Self { base: TypeBase::new(TypeBaseKind::Wasm), value_type, module }
    }

    #[inline]
    pub unsafe fn lub(self) -> usize {
        // TODO(manoskouk): Specify more concrete types.
        BitsetType::ANY
    }
}

// -----------------------------------------------------------------------------
// The actual type.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Type {
    /// If LSB is set, the payload is a bitset; if LSB is clear, the payload is
    /// a pointer to a subtype of the TypeBase class.
    pub payload: usize,
}

impl Type {
    #[inline]
    pub unsafe fn any() -> Self { Self::new_bitset(BitsetType::ANY) }

    #[inline]
    pub unsafe fn array() -> Self { Self::new_bitset(BitsetType::ARRAY) }

    #[inline]
    pub unsafe fn array_or_other_object() -> Self { Self::new_bitset(BitsetType::ARRAY_OR_OTHER_OBJECT) }

    #[inline]
    pub unsafe fn array_or_proxy() -> Self { Self::new_bitset(BitsetType::ARRAY_OR_PROXY) }

    #[inline]
    pub unsafe fn bigint() -> Self { Self::new_bitset(BitsetType::BIGINT) }

    #[inline]
    pub unsafe fn boolean() -> Self { Self::new_bitset(BitsetType::BOOLEAN) }

    #[inline]
    pub unsafe fn boolean_or_null_or_number() -> Self { Self::new_bitset(BitsetType::BOOLEAN_OR_NULL_OR_NUMBER) }

    #[inline]
    pub unsafe fn boolean_or_null_or_undefined() -> Self { Self::new_bitset(BitsetType::BOOLEAN_OR_NULL_OR_UNDEFINED) }

    #[inline]
    pub unsafe fn boolean_or_number() -> Self { Self::new_bitset(BitsetType::BOOLEAN_OR_NUMBER) }

    #[inline]
    pub unsafe fn bound_function() -> Self { Self::new_bitset(BitsetType::BOUND_FUNCTION) }

    #[inline]
    pub unsafe fn callable() -> Self { Self::new_bitset(BitsetType::CALLABLE) }

    #[inline]
    pub unsafe fn callable_function() -> Self { Self::new_bitset(BitsetType::CALLABLE_FUNCTION) }

    #[inline]
    pub unsafe fn callable_proxy() -> Self { Self::new_bitset(BitsetType::CALLABLE_PROXY) }

    #[inline]
    pub unsafe fn class_constructor() -> Self { Self::new_bitset(BitsetType::CLASS_CONSTRUCTOR) }

    #[inline]
    pub unsafe fn detectable_callable() -> Self { Self::new_bitset(BitsetType::DETECTABLE_CALLABLE) }

    #[inline]
    pub unsafe fn detectable_object() -> Self { Self::new_bitset(BitsetType::DETECTABLE_OBJECT) }

    #[inline]
    pub unsafe fn detectable_receiver() -> Self { Self::new_bitset(BitsetType::DETECTABLE_RECEIVER) }

    #[inline]
    pub unsafe fn detectable_receiver_or_null() -> Self { Self::new_bitset(BitsetType::DETECTABLE_RECEIVER_OR_NULL) }

    #[inline]
    pub unsafe fn external_pointer() -> Self { Self::new_bitset(BitsetType::EXTERNAL_POINTER) }

    #[inline]
    pub unsafe fn function() -> Self { Self::new_bitset(BitsetType::FUNCTION) }

    #[inline]
    pub unsafe fn hole() -> Self { Self::new_bitset(BitsetType::HOLE) }

    #[inline]
    pub unsafe fn integral32() -> Self { Self::new_bitset(BitsetType::INTEGRAL32) }

    #[inline]
    pub unsafe fn integral32_or_minus_zero() -> Self { Self::new_bitset(BitsetType::INTEGRAL32_OR_MINUS_ZERO) }

    #[inline]
    pub unsafe fn integral32_or_minus_zero_or_nan() -> Self {
        Self::new_bitset(BitsetType::INTEGRAL32_OR_MINUS_ZERO_OR_NAN)
    }

    #[inline]
    pub unsafe fn internal() -> Self { Self::new_bitset(BitsetType::INTERNAL) }

    #[inline]
    pub unsafe fn internalized_string() -> Self { Self::new_bitset(BitsetType::INTERNALIZED_STRING) }

    #[inline]
    pub unsafe fn internalized_string_or_null() -> Self { Self::new_bitset(BitsetType::INTERNALIZED_STRING_OR_NULL) }

    #[inline]
    pub unsafe fn machine() -> Self { Self::new_bitset(BitsetType::MACHINE) }

    #[inline]
    pub unsafe fn minus_zero() -> Self { Self::new_bitset(BitsetType::MINUS_ZERO) }

    #[inline]
    pub unsafe fn minus_zero_or_nan() -> Self { Self::new_bitset(BitsetType::MINUS_ZERO_OR_NAN) }

    #[inline]
    pub unsafe fn nan() -> Self { Self::new_bitset(BitsetType::NAN) }

    #[inline]
    pub unsafe fn name() -> Self { Self::new_bitset(BitsetType::NAME) }

    #[inline]
    pub unsafe fn negative31() -> Self { Self::new_bitset(BitsetType::NEGATIVE31) }

    #[inline]
    pub unsafe fn negative32() -> Self { Self::new_bitset(BitsetType::NEGATIVE32) }

    #[inline]
    pub unsafe fn negative_bigint63() -> Self { Self::new_bitset(BitsetType::NEGATIVE_BIGINT63) }

    #[inline]
    pub unsafe fn non_bigint() -> Self { Self::new_bitset(BitsetType::NON_BIGINT) }

    #[inline]
    pub unsafe fn non_bigint_primitive() -> Self { Self::new_bitset(BitsetType::NON_BIGINT_PRIMITIVE) }

    #[inline]
    pub unsafe fn non_callable() -> Self { Self::new_bitset(BitsetType::NON_CALLABLE) }

    #[inline]
    pub unsafe fn non_callable_or_null() -> Self { Self::new_bitset(BitsetType::NON_CALLABLE_OR_NULL) }

    #[inline]
    pub unsafe fn non_internal() -> Self { Self::new_bitset(BitsetType::NON_INTERNAL) }

    #[inline]
    pub unsafe fn non_number() -> Self { Self::new_bitset(BitsetType::NON_NUMBER) }

    #[inline]
    pub unsafe fn none() -> Self { Self::new_bitset(BitsetType::NONE) }

    #[inline]
    pub unsafe fn null() -> Self { Self::new_bitset(BitsetType::NULL) }

    #[inline]
    pub unsafe fn null_or_number() -> Self { Self::new_bitset(BitsetType::NULL_OR_NUMBER) }

    #[inline]
    pub unsafe fn null_or_undefined() -> Self { Self::new_bitset(BitsetType::NULL_OR_UNDEFINED) }

    #[inline]
    pub unsafe fn number() -> Self { Self::new_bitset(BitsetType::NUMBER) }

    #[inline]
    pub unsafe fn number_or_hole() -> Self { Self::new_bitset(BitsetType::NUMBER_OR_HOLE) }

    #[inline]
    pub unsafe fn number_or_oddball() -> Self { Self::new_bitset(BitsetType::NUMBER_OR_ODDBALL) }

    #[inline]
    pub unsafe fn number_or_oddball_or_hole() -> Self { Self::new_bitset(BitsetType::NUMBER_OR_ODDBALL_OR_HOLE) }

    #[inline]
    pub unsafe fn number_or_undefined() -> Self { Self::new_bitset(BitsetType::NUMBER_OR_UNDEFINED) }

    #[inline]
    pub unsafe fn number_or_undefined_or_hole() -> Self { Self::new_bitset(BitsetType::NUMBER_OR_UNDEFINED_OR_HOLE) }

    #[inline]
    pub unsafe fn numeric() -> Self { Self::new_bitset(BitsetType::NUMERIC) }

    #[inline]
    pub unsafe fn numeric_or_string() -> Self { Self::new_bitset(BitsetType::NUMERIC_OR_STRING) }

    #[inline]
    pub unsafe fn object() -> Self { Self::new_bitset(BitsetType::OBJECT) }

    #[inline]
    pub unsafe fn ordered_number() -> Self { Self::new_bitset(BitsetType::ORDERED_NUMBER) }

    #[inline]
    pub unsafe fn other_bigint() -> Self { Self::new_bitset(BitsetType::OTHER_BIGINT) }

    #[inline]
    pub unsafe fn other_callable() -> Self { Self::new_bitset(BitsetType::OTHER_CALLABLE) }

    #[inline]
    pub unsafe fn other_internal() -> Self { Self::new_bitset(BitsetType::OTHER_INTERNAL) }

    #[inline]
    pub unsafe fn other_object() -> Self { Self::new_bitset(BitsetType::OTHER_OBJECT) }

    #[inline]
    pub unsafe fn other_proxy() -> Self { Self::new_bitset(BitsetType::OTHER_PROXY) }

    #[inline]
    pub unsafe fn other_undetectable() -> Self { Self::new_bitset(BitsetType::OTHER_UNDETECTABLE) }

    #[inline]
    pub unsafe fn other_undetectable_or_undefined() -> Self {
        Self::new_bitset(BitsetType::OTHER_UNDETECTABLE_OR_UNDEFINED)
    }

    #[inline]
    pub unsafe fn other_unsigned_bigint64() -> Self { Self::new_bitset(BitsetType::OTHER_UNSIGNED_BIGINT64) }

    #[inline]
    pub unsafe fn plain_number() -> Self { Self::new_bitset(BitsetType::PLAIN_NUMBER) }

    #[inline]
    pub unsafe fn plain_primitive() -> Self { Self::new_bitset(BitsetType::PLAIN_PRIMITIVE) }

    #[inline]
    pub unsafe fn primitive() -> Self { Self::new_bitset(BitsetType::PRIMITIVE) }

    #[inline]
    pub unsafe fn proxy() -> Self { Self::new_bitset(BitsetType::PROXY) }

    #[inline]
    pub unsafe fn receiver() -> Self { Self::new_bitset(BitsetType::RECEIVER) }

    #[inline]
    pub unsafe fn receiver_or_null() -> Self { Self::new_bitset(BitsetType::RECEIVER_OR_NULL) }

    #[inline]
    pub unsafe fn receiver_or_null_or_undefined() -> Self {
        Self::new_bitset(BitsetType::RECEIVER_OR_NULL_OR_UNDEFINED)
    }

    #[inline]
    pub unsafe fn receiver_or_undefined() -> Self { Self::new_bitset(BitsetType::RECEIVER_OR_UNDEFINED) }

    #[inline]
    pub unsafe fn sandboxed_pointer() -> Self { Self::new_bitset(BitsetType::SANDBOXED_POINTER) }

    #[inline]
    pub unsafe fn signed31() -> Self { Self::new_bitset(BitsetType::SIGNED31) }

    #[inline]
    pub unsafe fn signed32() -> Self { Self::new_bitset(BitsetType::SIGNED32) }

    #[inline]
    pub unsafe fn signed32_or_minus_zero() -> Self { Self::new_bitset(BitsetType::SIGNED32_OR_MINUS_ZERO) }

    #[inline]
    pub unsafe fn signed32_or_minus_zero_or_nan() -> Self {
        Self::new_bitset(BitsetType::SIGNED32_OR_MINUS_ZERO_OR_NAN)
    }

    #[inline]
    pub unsafe fn signed_bigint64() -> Self { Self::new_bitset(BitsetType::SIGNED_BIGINT64) }

    #[inline]
    pub unsafe fn string() -> Self { Self::new_bitset(BitsetType::STRING) }

    #[inline]
    pub unsafe fn string_or_oddball() -> Self { Self::new_bitset(BitsetType::STRING_OR_ODDBALL) }

    #[inline]
    pub unsafe fn string_or_receiver() -> Self { Self::new_bitset(BitsetType::STRING_OR_RECEIVER) }

    #[inline]
    pub unsafe fn string_or_string_wrapper() -> Self { Self::new_bitset(BitsetType::STRING_OR_STRING_WRAPPER) }

    #[inline]
    pub unsafe fn string_wrapper() -> Self { Self::new_bitset(BitsetType::STRING_WRAPPER) }

    #[inline]
    pub unsafe fn string_wrapper_or_other_object() -> Self {
        Self::new_bitset(BitsetType::STRING_WRAPPER_OR_OTHER_OBJECT)
    }

    #[inline]
    pub unsafe fn symbol() -> Self { Self::new_bitset(BitsetType::SYMBOL) }

    #[inline]
    pub unsafe fn symbol_or_receiver() -> Self { Self::new_bitset(BitsetType::SYMBOL_OR_RECEIVER) }

    #[inline]
    pub unsafe fn typed_array() -> Self { Self::new_bitset(BitsetType::TYPED_ARRAY) }

    #[inline]
    pub unsafe fn undefined() -> Self { Self::new_bitset(BitsetType::UNDEFINED) }

    #[inline]
    pub unsafe fn undetectable() -> Self { Self::new_bitset(BitsetType::UNDETECTABLE) }

    #[inline]
    pub unsafe fn unique() -> Self { Self::new_bitset(BitsetType::UNIQUE) }

    #[inline]
    pub unsafe fn unique_name() -> Self { Self::new_bitset(BitsetType::UNIQUE_NAME) }

    #[inline]
    pub unsafe fn unsigned30() -> Self { Self::new_bitset(BitsetType::UNSIGNED30) }

    #[inline]
    pub unsafe fn unsigned31() -> Self { Self::new_bitset(BitsetType::UNSIGNED31) }

    #[inline]
    pub unsafe fn unsigned32() -> Self { Self::new_bitset(BitsetType::UNSIGNED32) }

    #[inline]
    pub unsafe fn unsigned32_or_minus_zero() -> Self { Self::new_bitset(BitsetType::UNSIGNED32_OR_MINUS_ZERO) }

    #[inline]
    pub unsafe fn unsigned32_or_minus_zero_or_nan() -> Self {
        Self::new_bitset(BitsetType::UNSIGNED32_OR_MINUS_ZERO_OR_NAN)
    }

    #[inline]
    pub unsafe fn unsigned_bigint63() -> Self { Self::new_bitset(BitsetType::UNSIGNED_BIGINT63) }

    #[inline]
    pub unsafe fn unsigned_bigint64() -> Self { Self::new_bitset(BitsetType::UNSIGNED_BIGINT64) }

    #[inline]
    pub unsafe fn wasm_object() -> Self { Self::new_bitset(BitsetType::WASM_OBJECT) }

    #[inline]
    pub unsafe fn new() -> Self { Self { payload: 0 } }

    #[inline]
    pub unsafe fn signed_small() -> Self { Self::new_bitset(BitsetType::signed_small()) }

    #[inline]
    pub unsafe fn unsigned_small() -> Self { Self::new_bitset(BitsetType::unsigned_small()) }

    #[inline]
    pub unsafe fn for_(type_: MapRef, broker: Ptr<JSHeapBroker>) -> Self {
        Self::new_bitset(BitsetType::expand_internals(BitsetType::lub_map_ref(type_, broker)))
    }

    /// Predicates.
    #[inline]
    pub unsafe fn is_none(self) -> bool { self.payload == Self::none().payload }

    #[inline]
    pub unsafe fn is_invalid(self) -> bool { self.payload == 0 }

    #[inline]
    pub unsafe fn is(&self, that: Self) -> bool { self.payload == that.payload || self.slow_is(that) }

    #[inline]
    pub unsafe fn equals(&self, that: Self) -> bool { self.is(that) && that.is(*self) }

    /// Inspection.
    #[inline]
    pub unsafe fn is_bitset(self) -> bool { (self.payload & 1) != 0 }

    #[inline]
    pub unsafe fn is_range(self) -> bool { self.is_kind(TypeBaseKind::Range) }

    #[inline]
    pub unsafe fn is_heap_constant(self) -> bool { self.is_kind(TypeBaseKind::HeapConstant) }

    #[inline]
    pub unsafe fn is_other_number_constant(self) -> bool { self.is_kind(TypeBaseKind::OtherNumberConstant) }

    #[inline]
    pub unsafe fn is_tuple(self) -> bool { self.is_kind(TypeBaseKind::Tuple) }

    #[inline]
    pub unsafe fn is_wasm(self) -> bool { self.is_kind(TypeBaseKind::Wasm) }

    #[inline]
    pub unsafe fn is_singleton(&self) -> bool {
        if self.is_none() {
            return false;
        }
        self.is(Self::null())
            || self.is(Self::undefined())
            || self.is(Self::minus_zero())
            || self.is(Self::nan())
            || self.is_heap_constant()
            || (self.is(Self::plain_number()) && self.min() == self.max())
    }

    #[inline]
    pub unsafe fn can_be_asserted(&self) -> bool { self.is(Self::non_internal()) }

    #[inline]
    pub unsafe fn invalid() -> Self { Self::new() }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.payload == other.payload }

    #[inline]
    pub unsafe fn ne(self, other: Self) -> bool { self.payload != other.payload }

    /// Helpers for testing.
    #[inline]
    pub unsafe fn is_union_for_testing(&self) -> bool { self.is_union() }

    #[inline]
    pub unsafe fn as_bitset_for_testing(&self) -> usize { self.as_bitset() }

    #[inline]
    pub unsafe fn as_union_for_testing(&self) -> Ptr<UnionType> { self.as_union() }

    #[inline]
    pub unsafe fn bitset_glb_for_testing(&self) -> Self { Self::new_bitset(self.bitset_glb()) }

    #[inline]
    pub unsafe fn bitset_lub_for_testing(&self) -> Self { Self::new_bitset(self.bitset_lub()) }

    #[inline]
    pub unsafe fn with_bits(bits: usize) -> Self { Self { payload: bits | 1 } }

    #[inline]
    pub unsafe fn from_type_base_(type_base: Ptr<TypeBase>) -> Self { Self { payload: type_base.raw() as usize } }

    /// Internal inspection.
    #[inline]
    pub unsafe fn is_kind(self, kind: TypeBaseKind) -> bool {
        if self.is_bitset() {
            return false;
        }
        let base = self.to_type_base();
        base.kind() == kind
    }

    #[inline]
    pub unsafe fn to_type_base(self) -> Ptr<TypeBase> { Ptr::new(self.payload as *mut TypeBase) }

    #[inline]
    pub unsafe fn from_type_base(type_: Ptr<TypeBase>) -> Self { Self::from_type_base_(type_) }

    #[inline]
    pub unsafe fn is_any(self) -> bool { self.payload == Self::any().payload }

    #[inline]
    pub unsafe fn is_union(self) -> bool { self.is_kind(TypeBaseKind::Union) }

    #[inline]
    // DCHECK(is_bitset());
    pub unsafe fn as_bitset(self) -> usize { self.payload ^ 1 }

    #[inline]
    pub unsafe fn new_bitset(bits: usize) -> Self { Self::with_bits(bits) }
}

#[inline]
pub unsafe fn hash_value(type_: Type) -> usize { type_.payload }

rt::forward!(Type as HashValueWithId: hash_value(type_: Self) -> usize = hash_value);

// -----------------------------------------------------------------------------
// Constant types.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OtherNumberConstantType {
    pub base: TypeBase,
    pub value: f64,
}

rt::derives!(OtherNumberConstantType, base: TypeBase);

impl OtherNumberConstantType {
    #[inline]
    pub unsafe fn value(self) -> f64 { self.value }

    #[inline]
    pub unsafe fn make(value: f64, zone: Ptr<Zone>) -> Ptr<Self> { zone.make(Self::new(value)) }

    #[inline]
    pub unsafe fn new(value: f64) -> Self {
        let this = Self { base: TypeBase::new(TypeBaseKind::OtherNumberConstant), value };
        check!(Self::is_other_number_constant(value), c"IsOtherNumberConstant(value)");
        this
    }

    #[inline]
    pub unsafe fn lub(self) -> usize { BitsetType::OTHER_NUMBER }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapConstantType {
    pub base: TypeBase,
    pub bitset: usize,
    pub heap_ref: HeapObjectRef,
}

rt::derives!(HeapConstantType, base: TypeBase);

impl HeapConstantType {
    #[inline]
    pub unsafe fn ref_(&self) -> HeapObjectRef { self.heap_ref }

    #[inline]
    pub unsafe fn make(heap_ref: HeapObjectRef, bitset: usize, zone: Ptr<Zone>) -> Ptr<Self> {
        zone.make_heap_constant_type(bitset, heap_ref)
    }

    #[inline]
    pub unsafe fn lub(&self) -> usize { self.bitset }
}

/// -----------------------------------------------------------------------------
/// Superclass for types with variable number of type fields.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructuralType {
    pub base: TypeBase,
    pub length: i32,
    pub elements: Ptr<Type>,
}

rt::derives!(StructuralType, base: TypeBase);

impl StructuralType {
    #[inline]
    pub unsafe fn length_for_testing(self) -> i32 { self.length() }

    #[inline]
    pub unsafe fn length(self) -> i32 { self.length }

    #[inline]
    // DCHECK(0 <= i && i < this->Length());
    pub unsafe fn get(self, i: i32) -> Type { *self.elements.offset(i as isize) }

    #[inline]
    pub unsafe fn set(&self, i: i32, type_: Type) {
        rt::dcheck!(0 <= i && i < self.length());
        *self.elements.offset(i as isize).m() = type_;
    }

    #[inline]
    pub unsafe fn shrink(&self, length: i32) {
        rt::dcheck!(2 <= length && length <= self.length());
        self.m().length = length;
    }

    #[inline]
    pub unsafe fn new(kind: TypeBaseKind, length: i32, zone: Ptr<Zone>) -> Self {
        Self { base: TypeBase::new(kind), length, elements: zone.allocate_array::<Type>(length as usize) }
    }
}

// -----------------------------------------------------------------------------
// Tuple types.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleType {
    pub base: StructuralType,
}

rt::derives!(TupleType, base: StructuralType);

impl TupleType {
    #[inline]
    pub unsafe fn arity(self) -> i32 { self.length() }

    #[inline]
    pub unsafe fn element(self, i: i32) -> Type { self.get(i) }

    #[inline]
    pub unsafe fn init_element(&self, i: i32, type_: Type) { self.set(i, type_); }

    #[inline]
    pub unsafe fn new(length: i32, zone: Ptr<Zone>) -> Self {
        Self { base: StructuralType::new(TypeBaseKind::Tuple, length, zone) }
    }

    #[inline]
    pub unsafe fn make(length: i32, zone: Ptr<Zone>) -> Ptr<Self> { zone.make(Self::new(length, zone)) }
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

rt::derives!(UnionType, base: StructuralType);

impl UnionType {
    #[inline]
    pub unsafe fn new(length: i32, zone: Ptr<Zone>) -> Self {
        Self { base: StructuralType::new(TypeBaseKind::Union, length, zone) }
    }

    #[inline]
    pub unsafe fn make(length: i32, zone: Ptr<Zone>) -> Ptr<Self> { zone.make(Self::new(length, zone)) }
}

impl RangeTypeLimits {
    // -----------------------------------------------------------------------------
    // Range-related helper functions.

    pub unsafe fn is_empty(&self) -> bool { self.min > self.max }

    pub unsafe fn intersect(lhs: Self, rhs: Self) -> Self {
        let mut result = lhs;
        if lhs.min < rhs.min {
            result.min = rhs.min;
        }
        if lhs.max > rhs.max {
            result.max = rhs.max;
        }
        result
    }

    pub unsafe fn union_(lhs: Self, rhs: Self) -> Self {
        if lhs.is_empty() {
            return rhs;
        }
        if rhs.is_empty() {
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
    pub unsafe fn overlap(lhs: Ptr<RangeType>, rhs: Ptr<RangeType>) -> bool {
        !Ptr::to(&mut RangeTypeLimits::intersect(RangeTypeLimits::new(lhs), RangeTypeLimits::new(rhs))).is_empty()
    }

    pub unsafe fn contains(lhs: Ptr<RangeType>, rhs: Ptr<RangeType>) -> bool {
        lhs.min() <= rhs.min() && rhs.max() <= lhs.max()
    }

    // -----------------------------------------------------------------------------
    // Min and Max computation.

    /// Minimum and maximum of a numeric type.
    /// These functions do not distinguish between -0 and +0.  NaN is ignored.
    /// Only call them on subtypes of Number whose intersection with OrderedNumber
    /// is not empty.
    pub unsafe fn min(&self) -> f64 {
        rt::dcheck!(self.is(Self::number()));
        rt::dcheck!(!self.is(Self::nan()));
        if self.is_bitset() {
            return BitsetType::min(self.as_bitset());
        }
        if self.is_union() {
            let mut min: f64 = f64::INFINITY;
            let mut i: i32 = 1;
            let n = self.as_union().length();
            while i < n {
                min = rt::min(min, self.as_union().get(i).min());
                i += 1;
            }
            let bitset = self.as_union().get(0);
            if !bitset.is(Self::nan()) {
                min = rt::min(min, bitset.min());
            }
            return min;
        }
        if self.is_range() {
            return self.as_range().min();
        }
        rt::dcheck!(self.is_other_number_constant());
        self.as_other_number_constant().value()
    }

    pub unsafe fn max(&self) -> f64 {
        rt::dcheck!(self.is(Self::number()));
        rt::dcheck!(!self.is(Self::nan()));
        if self.is_bitset() {
            return BitsetType::max(self.as_bitset());
        }
        if self.is_union() {
            let mut max: f64 = -f64::INFINITY;
            let mut i: i32 = 1;
            let n = self.as_union().length();
            while i < n {
                max = rt::max(max, self.as_union().get(i).max());
                i += 1;
            }
            let bitset = self.as_union().get(0);
            if !bitset.is(Self::nan()) {
                max = rt::max(max, bitset.max());
            }
            return max;
        }
        if self.is_range() {
            return self.as_range().max();
        }
        rt::dcheck!(self.is_other_number_constant());
        self.as_other_number_constant().value()
    }

    // -----------------------------------------------------------------------------
    // Glb and lub computation.

    /// greatest lower bound that's a bitset
    /// The largest bitset subsumed by this type.
    pub unsafe fn bitset_glb(&self) -> usize {
        // Fast case.
        if self.is_bitset() {
            self.as_bitset()
        } else if self.is_union() {
            // Shortcut.
            self.as_union().get(0).bitset_glb() | self.as_union().get(1).bitset_glb()
        } else if self.is_range() {
            let glb = BitsetType::glb(self.as_range().min(), self.as_range().max());
            glb
        } else {
            BitsetType::NONE
        }
    }

    /// least upper bound that's a bitset
    /// The smallest bitset subsuming this type, possibly not a proper one.
    pub unsafe fn bitset_lub(&self) -> usize {
        if self.is_bitset() {
            return self.as_bitset();
        }
        if self.is_union() {
            // Take the representation from the first element, which is always
            // a bitset.
            let mut lub = self.as_union().get(0).bitset_lub();
            let mut i: i32 = 0;
            let n = self.as_union().length();
            while i < n {
                // Other elements only contribute their semantic part.
                lub |= self.as_union().get(i).bitset_lub();
                i += 1;
            }
            return lub;
        }
        if self.is_heap_constant() {
            return self.as_heap_constant().lub();
        }
        if self.is_other_number_constant() {
            return self.as_other_number_constant().lub();
        }
        if self.is_range() {
            return self.as_range().lub();
        }
        if self.is_tuple() {
            return BitsetType::OTHER_INTERNAL;
        }
        if self.is_wasm() {
            return self.to_type_base().cast::<WasmType>().lub();
        }
        unreachable!()
    }
}

impl BitsetType {
    /// TODO(neis): Once the broker mode kDisabled is gone, change the input type to
    /// MapRef and get rid of the HeapObjectType class.
    pub unsafe fn lub_map_heap_object_type(map: HeapObjectType, broker: Ptr<JSHeapBroker>) -> usize {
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
            | instance_types::SHARED_UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE => Self::STRING,
            instance_types::EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE
            | instance_types::EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE
            | instance_types::UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE
            | instance_types::UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE
            | instance_types::INTERNALIZED_TWO_BYTE_STRING_TYPE
            | instance_types::INTERNALIZED_ONE_BYTE_STRING_TYPE => Self::INTERNALIZED_STRING,
            instance_types::SYMBOL_TYPE => Self::SYMBOL,
            instance_types::BIGINT_TYPE => Self::BIGINT,
            instance_types::ODDBALL_TYPE => {
                match map.oddball_type_with_broker(broker) {
                    OddballType::None => {}
                    OddballType::Boolean => return Self::BOOLEAN,
                    OddballType::Null => return Self::NULL,
                    OddballType::Undefined => return Self::UNDEFINED,
                }
                unreachable!()
            }
            instance_types::HOLE_TYPE => {
                // Holes have a single map and we should have distinguished them earlier
                // by pointer comparison on the value.
                unreachable!()
            }
            instance_types::HEAP_NUMBER_TYPE => Self::NUMBER,
            instance_types::UNINITIALIZED_HEAP_NUMBER_TYPE => Self::OTHER_INTERNAL,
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
                if map.is_undetectable() {
                    // Currently we assume that every undetectable receiver is also
                    // callable, which is what we need to support document.all.  We
                    // could add another Type bit to support other use cases in the
                    // future if necessary.
                    // DCHECK(map.is_callable());
                    return Self::OTHER_UNDETECTABLE;
                }
                if map.is_callable() {
                    return Self::OTHER_CALLABLE;
                }
                Self::OTHER_OBJECT
            }
            instance_types::JS_ARRAY_TYPE => Self::ARRAY,
            instance_types::JS_PRIMITIVE_WRAPPER_TYPE => {
                // DCHECK(!map.is_callable());
                // DCHECK(!map.is_undetectable());
                let elements_kind = map.elements_kind();
                if matches!(
                    elements_kind,
                    ElementsKind::FAST_STRING_WRAPPER_ELEMENTS | ElementsKind::SLOW_STRING_WRAPPER_ELEMENTS
                ) {
                    return Self::STRING_WRAPPER;
                }
                Self::OTHER_OBJECT
            }
            // DCHECK(!map.is_callable());
            // DCHECK(!map.is_undetectable());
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
            | instance_types::WEAK_CELL_TYPE => Self::OTHER_OBJECT,
            instance_types::WASM_STRUCT_TYPE | instance_types::WASM_ARRAY_TYPE => Self::WASM_OBJECT,
            instance_types::JS_BOUND_FUNCTION_TYPE => Self::BOUND_FUNCTION,
            instance_types::JS_WRAPPED_FUNCTION_TYPE => Self::OTHER_CALLABLE,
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
            | instance_types::FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE => Self::CALLABLE_FUNCTION,
            instance_types::JS_DETACHED_TYPED_ARRAY_TYPE | instance_types::JS_TYPED_ARRAY_TYPE => Self::TYPED_ARRAY,
            instance_types::JS_CLASS_CONSTRUCTOR_TYPE => Self::CLASS_CONSTRUCTOR,
            instance_types::JS_PROXY_TYPE => {
                // DCHECK(!map.is_undetectable());
                if map.is_callable() {
                    return Self::CALLABLE_PROXY;
                }
                Self::OTHER_PROXY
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
            | instance_types::WASM_TYPE_INFO_TYPE => Self::OTHER_INTERNAL,
            // Remaining instance types are unsupported for now. If any of them do
            // require bit set types, they should get OTHER_INTERNAL.
            _ => unreachable!(),
        }
    }

    pub unsafe fn lub_map_map_ref(map: MapRef, broker: Ptr<JSHeapBroker>) -> usize {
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
            | instance_types::SHARED_UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE => Self::STRING,
            instance_types::EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE
            | instance_types::EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE
            | instance_types::UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE
            | instance_types::UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE
            | instance_types::INTERNALIZED_TWO_BYTE_STRING_TYPE
            | instance_types::INTERNALIZED_ONE_BYTE_STRING_TYPE => Self::INTERNALIZED_STRING,
            instance_types::SYMBOL_TYPE => Self::SYMBOL,
            instance_types::BIGINT_TYPE => Self::BIGINT,
            instance_types::ODDBALL_TYPE => {
                match map.oddball_type(broker) {
                    OddballType::None => {}
                    OddballType::Boolean => return Self::BOOLEAN,
                    OddballType::Null => return Self::NULL,
                    OddballType::Undefined => return Self::UNDEFINED,
                }
                unreachable!()
            }
            instance_types::HOLE_TYPE => {
                // Holes have a single map and we should have distinguished them earlier
                // by pointer comparison on the value.
                unreachable!()
            }
            instance_types::HEAP_NUMBER_TYPE => Self::NUMBER,
            instance_types::UNINITIALIZED_HEAP_NUMBER_TYPE => Self::OTHER_INTERNAL,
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
                if map.is_undetectable() {
                    // Currently we assume that every undetectable receiver is also
                    // callable, which is what we need to support document.all.  We
                    // could add another Type bit to support other use cases in the
                    // future if necessary.
                    // DCHECK(map.is_callable());
                    return Self::OTHER_UNDETECTABLE;
                }
                if map.is_callable() {
                    return Self::OTHER_CALLABLE;
                }
                Self::OTHER_OBJECT
            }
            instance_types::JS_ARRAY_TYPE => Self::ARRAY,
            instance_types::JS_PRIMITIVE_WRAPPER_TYPE => {
                // DCHECK(!map.is_callable());
                // DCHECK(!map.is_undetectable());
                let elements_kind = map.elements_kind();
                if matches!(
                    elements_kind,
                    ElementsKind::FAST_STRING_WRAPPER_ELEMENTS | ElementsKind::SLOW_STRING_WRAPPER_ELEMENTS
                ) {
                    return Self::STRING_WRAPPER;
                }
                Self::OTHER_OBJECT
            }
            // DCHECK(!map.is_callable());
            // DCHECK(!map.is_undetectable());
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
            | instance_types::WEAK_CELL_TYPE => Self::OTHER_OBJECT,
            instance_types::WASM_STRUCT_TYPE | instance_types::WASM_ARRAY_TYPE => Self::WASM_OBJECT,
            instance_types::JS_BOUND_FUNCTION_TYPE => Self::BOUND_FUNCTION,
            instance_types::JS_WRAPPED_FUNCTION_TYPE => Self::OTHER_CALLABLE,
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
            | instance_types::FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE => Self::CALLABLE_FUNCTION,
            instance_types::JS_DETACHED_TYPED_ARRAY_TYPE | instance_types::JS_TYPED_ARRAY_TYPE => Self::TYPED_ARRAY,
            instance_types::JS_CLASS_CONSTRUCTOR_TYPE => Self::CLASS_CONSTRUCTOR,
            instance_types::JS_PROXY_TYPE => {
                // DCHECK(!map.is_undetectable());
                if map.is_callable() {
                    return Self::CALLABLE_PROXY;
                }
                Self::OTHER_PROXY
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
            | instance_types::WASM_TYPE_INFO_TYPE => Self::OTHER_INTERNAL,
            // Remaining instance types are unsupported for now. If any of them do
            // require bit set types, they should get OTHER_INTERNAL.
            _ => unreachable!(),
        }
    }

    pub unsafe fn lub(value: f64) -> usize {
        if is_minus_zero(value) {
            return Self::MINUS_ZERO;
        }
        if isnan_f64(value) {
            return Self::NAN;
        }
        if is_uint32_double(value) || is_int32_double(value) {
            return Self::lub_with_max(value, value);
        }
        Self::OTHER_NUMBER
    }
}

/// Minimum values of plain numeric bitsets.
pub static BOUNDARIES_ARRAY: rt::Const<[BitsetTypeBoundary; 7]> = rt::Const::new([
    BitsetTypeBoundary {
        internal: BitsetType::OTHER_NUMBER,
        external: BitsetType::PLAIN_NUMBER,
        min: f64::NEG_INFINITY,
    },
    BitsetTypeBoundary { internal: BitsetType::OTHER_SIGNED32, external: BitsetType::NEGATIVE32, min: -2147483648.0 },
    BitsetTypeBoundary { internal: BitsetType::NEGATIVE31, external: BitsetType::NEGATIVE31, min: -1073741824.0 },
    BitsetTypeBoundary { internal: BitsetType::UNSIGNED30, external: BitsetType::UNSIGNED30, min: 0.0 },
    BitsetTypeBoundary { internal: BitsetType::OTHER_UNSIGNED31, external: BitsetType::UNSIGNED31, min: 1073741824.0 },
    BitsetTypeBoundary { internal: BitsetType::OTHER_UNSIGNED32, external: BitsetType::UNSIGNED32, min: 2147483648.0 },
    BitsetTypeBoundary { internal: BitsetType::OTHER_NUMBER, external: BitsetType::PLAIN_NUMBER, min: 4294967296.0 },
]);

impl BitsetType {
    #[inline]
    pub unsafe fn boundaries() -> Ptr<BitsetTypeBoundary> { BOUNDARIES_ARRAY.p().cast() }

    #[inline]
    pub unsafe fn boundaries_size() -> usize {
        // Windows doesn't like arraysize here.
        // return arraysize(BoundariesArray);
        7
    }

    pub unsafe fn expand_internals(mut bits: usize) -> usize {
        rt::dcheck!((bits & Self::OTHER_STRING) == 0 || (bits & Self::STRING) == Self::STRING);
        if (bits & Self::PLAIN_NUMBER) == 0 {
            // Shortcut.
            return bits;
        }
        let boundaries = Self::boundaries();
        let mut i: usize = 0;
        while i < Self::boundaries_size() {
            rt::dcheck!(Self::is(boundaries.add(i).internal, boundaries.add(i).external));
            if (bits & boundaries.add(i).internal) != 0 {
                bits |= boundaries.add(i).external;
            }
            i += 1;
        }
        bits
    }

    pub unsafe fn lub_with_max(min: f64, max: f64) -> usize {
        let mut lub = Self::NONE;
        let mins = Self::boundaries();
        let mut i: usize = 1;
        while i < Self::boundaries_size() {
            if min < mins.add(i).min {
                lub |= mins.add(i.wrapping_sub(1)).internal;
                if max < mins.add(i).min {
                    return lub;
                }
            }
            i += 1;
        }
        lub | mins.add(Self::boundaries_size().wrapping_sub(1)).internal
    }

    pub unsafe fn number_bits(bits: usize) -> usize { bits & Self::PLAIN_NUMBER }

    pub unsafe fn glb(min: f64, max: f64) -> usize {
        let mut glb = Self::NONE;
        let mins = Self::boundaries();
        // If the range does not touch 0, the bound is empty.
        if max < -1.0 || min > 0.0 {
            return glb;
        }
        let mut i: usize = 1;
        while i.wrapping_add(1) < Self::boundaries_size() {
            if min <= mins.add(i).min {
                if max + 1.0 < mins.add(i.wrapping_add(1)).min {
                    break;
                }
                glb |= mins.add(i).external;
            }
            i = i.wrapping_add(1);
        }
        // OtherNumber also contains float numbers, so it can never be
        // in the greatest lower bound.
        glb & !Self::OTHER_NUMBER
    }

    pub unsafe fn min(bits: usize) -> f64 {
        rt::dcheck!(Self::is(bits, Self::NUMBER));
        rt::dcheck!(!Self::is(bits, Self::NAN));
        let mins = Self::boundaries();
        let mz = (bits & Self::MINUS_ZERO) != 0;
        let mut i: usize = 0;
        while i < Self::boundaries_size() {
            if Self::is(mins.add(i).internal, bits) {
                return if mz { rt::min(0.0f64, mins.add(i).min) } else { mins.add(i).min };
            }
            i += 1;
        }
        rt::dcheck!(mz);
        0.0
    }

    pub unsafe fn max(bits: usize) -> f64 {
        rt::dcheck!(Self::is(bits, Self::NUMBER));
        rt::dcheck!(!Self::is(bits, Self::NAN));
        let mins = Self::boundaries();
        let mz = (bits & Self::MINUS_ZERO) != 0;
        if Self::is(mins.add(Self::boundaries_size().wrapping_sub(1)).internal, bits) {
            return f64::INFINITY;
        }
        let mut i = Self::boundaries_size().wrapping_sub(1);
        while {
            let v = i;
            i = v.wrapping_sub(1);
            v
        } > 0
        {
            if Self::is(mins.add(i).internal, bits) {
                return if mz {
                    rt::max(0.0f64, mins.add(i.wrapping_add(1)).min - 1.0)
                } else {
                    mins.add(i.wrapping_add(1)).min - 1.0
                };
            }
        }
        rt::dcheck!(mz);
        0.0
    }
}

impl OtherNumberConstantType {
    pub unsafe fn is_other_number_constant(value: f64) -> bool {
        // Not an integer, not NaN, and not -0.
        !isnan_f64(value) && !RangeType::is_integer(value) && !is_minus_zero(value)
    }
}

impl HeapConstantType {
    pub unsafe fn construct(&self, bitset: usize, heap_ref: HeapObjectRef) {
        *self.p().cast::<TypeBase>().m() = TypeBase::new(TypeBaseKind::HeapConstant);
        self.m().bitset = bitset;
        self.m().heap_ref = heap_ref;
    }

    pub unsafe fn value(&self) -> Handle_2<HeapObject> { self.heap_ref.object() }
}

impl Type {
    // -----------------------------------------------------------------------------
    // Predicates.

    pub unsafe fn simply_equals(&self, that: Self) -> bool {
        if self.is_heap_constant() {
            return that.is_heap_constant()
                && self.as_heap_constant().value().base.address() == that.as_heap_constant().value().base.address();
        }
        if self.is_other_number_constant() {
            return that.is_other_number_constant()
                && self.as_other_number_constant().value() == that.as_other_number_constant().value();
        }
        if self.is_range() {
            if that.is_heap_constant() || that.is_other_number_constant() {
                return false;
            }
        }
        if self.is_tuple() {
            if !that.is_tuple() {
                return false;
            }
            let this_tuple = self.as_tuple();
            let that_tuple = that.as_tuple();
            if this_tuple.arity() != that_tuple.arity() {
                return false;
            }
            let mut i: i32 = 0;
            let n = this_tuple.arity();
            while i < n {
                if !this_tuple.element(i).equals(that_tuple.element(i)) {
                    return false;
                }
                i += 1;
            }
            return true;
        }
        unreachable!()
    }

    /// Check if [this] <= [that].
    pub unsafe fn slow_is(&self, that: Self) -> bool {
        // Fast bitset cases
        if that.is_bitset() {
            return BitsetType::is(self.bitset_lub(), that.as_bitset());
        }
        if self.is_bitset() {
            return BitsetType::is(self.as_bitset(), that.bitset_glb());
        }
        // (T1 \/ ... \/ Tn) <= T  if  (T1 <= T) /\ ... /\ (Tn <= T)
        if self.is_union() {
            let mut i: i32 = 0;
            let n = self.as_union().length();
            while i < n {
                if !self.as_union().get(i).is(that) {
                    return false;
                }
                i += 1;
            }
            return true;
        }
        // T <= (T1 \/ ... \/ Tn)  if  (T <= T1) \/ ... \/ (T <= Tn)
        if that.is_union() {
            let mut i: i32 = 0;
            let n = that.as_union().length();
            while i < n {
                if self.is(that.as_union().get(i)) {
                    return true;
                }
                if i > 1 && self.is_range() {
                    // Shortcut.
                    return false;
                }
                i += 1;
            }
            return false;
        }
        if that.is_range() {
            return self.is_range() && Self::contains(that.as_range(), self.as_range());
        }
        if self.is_range() {
            return false;
        }
        if self.is_wasm() {
            if !that.is_wasm() {
                return false;
            }
            let this_type = self.as_wasm();
            let that_type = that.as_wasm();
            return is_subtype_of_value_type_with_super_module(
                this_type.type_,
                that_type.type_,
                this_type.module,
                that_type.module,
            );
        }
        self.simply_equals(that)
    }

    /// Check if [this] and [that] overlap.
    pub unsafe fn maybe(&self, that: Self) -> bool {
        if BitsetType::is_none(self.bitset_lub() & that.bitset_lub()) {
            return false;
        }
        // (T1 \/ ... \/ Tn) overlaps T  if  (T1 overlaps T) \/ ... \/ (Tn overlaps T)
        if self.is_union() {
            let mut i: i32 = 0;
            let n = self.as_union().length();
            while i < n {
                if self.as_union().get(i).maybe(that) {
                    return true;
                }
                i += 1;
            }
            return false;
        }
        // T overlaps (T1 \/ ... \/ Tn)  if  (T overlaps T1) \/ ... \/ (T overlaps Tn)
        if that.is_union() {
            let mut i: i32 = 0;
            let n = that.as_union().length();
            while i < n {
                if self.maybe(that.as_union().get(i)) {
                    return true;
                }
                i += 1;
            }
            return false;
        }
        if self.is_bitset() && that.is_bitset() {
            return true;
        }
        if self.is_range() {
            if that.is_range() {
                return Self::overlap(self.as_range(), that.as_range());
            }
            if that.is_bitset() {
                let number_bits = BitsetType::number_bits(that.as_bitset());
                if number_bits == BitsetType::NONE {
                    return false;
                }
                let min: f64 = rt::max(BitsetType::min(number_bits), self.min());
                let max: f64 = rt::min(BitsetType::max(number_bits), self.max());
                return min <= max;
            }
        }
        if that.is_range() {
            // This case is handled above.
            return that.maybe(*self);
        }
        if self.is_bitset() || that.is_bitset() {
            return true;
        }
        self.simply_equals(that)
    }

    /// Extracts a range from the type: if the type is a range or a union
    /// containing a range, that range is returned; otherwise, nullptr is returned.
    /// Return the range in [this], or [nullptr].
    pub unsafe fn get_range(&self) -> Self {
        if self.is_range() {
            return *self;
        }
        if self.is_union() && self.as_union().get(1).is_range() {
            return self.as_union().get(1);
        }
        Self::from_type_base_(Ptr::null())
    }
}

impl UnionType {
    pub unsafe fn wellformed(&self) -> bool {
        // This checks the invariants of the union representation:
        // 1. There are at least two elements.
        // 2. The first element is a bitset, no other element is a bitset.
        // 3. At most one element is a range, and it must be the second one.
        // 4. No element is itself a union.
        // 5. No element (except the bitset) is a subtype of any other.
        // 6. If there is a range, then the bitset type does not contain
        //    plain number bits.
        rt::dcheck!(2 <= self.base.length()); // (1)
        rt::dcheck!(self.base.get(0).is_bitset()); // (2a)
        rt::dcheck!(
            !self.base.get(1).is_range() || BitsetType::number_bits(self.base.get(0).as_bitset()) == BitsetType::NONE
        ); // (6)
        true
    }
}

impl Type {
    // -----------------------------------------------------------------------------
    // Union and intersection

    pub unsafe fn intersect(mut type1: Self, mut type2: Self, zone: Ptr<Zone>) -> Self {
        // Fast case: bit sets.
        if type1.is_bitset() && type2.is_bitset() {
            return Self::new_bitset(type1.as_bitset() & type2.as_bitset());
        }
        // Fast case: top or bottom types.
        if type1.is_none() || type2.is_any() {
            // Shortcut.
            return type1;
        }
        if type2.is_none() || type1.is_any() {
            // Shortcut.
            return type2;
        }
        // Semi-fast case.
        if type1.is(type2) {
            return type1;
        }
        if type2.is(type1) {
            return type2;
        }
        // Slow case: create union.

        // Semantic subtyping check - this is needed for consistency with the
        // semi-fast case above.
        if type1.is(type2) {
            type2 = Self::any();
        } else if type2.is(type1) {
            type1 = Self::any();
        }
        let mut bits = type1.bitset_glb() & type2.bitset_glb();
        let size1: i32 = if type1.is_union() { type1.as_union().length() } else { 1 };
        let size2: i32 = if type2.is_union() { type2.as_union().length() } else { 1 };
        let mut size: i32 = 0;
        if signed_add_overflow32(size1, size2, size.p()) {
            return Self::any();
        }
        if signed_add_overflow32(size, 2, size.p()) {
            return Self::any();
        }
        let result = UnionType::make(size, zone);
        size = 0;
        // Deal with bitsets.
        result.set(
            {
                let v = size;
                size = v.wrapping_add(1);
                v
            },
            Self::new_bitset(bits),
        );
        let mut lims = RangeTypeLimits::empty();
        size = Self::intersect_aux(type1, type2, result, size, lims.p(), zone);
        // If the range is not empty, then insert it into the union and
        // remove the number bits from the bitset.
        if !lims.is_empty() {
            size = Self::update_range(Self::range(lims, zone), result, size, zone);
            // Remove the number bits.
            let number_bits = BitsetType::number_bits(bits);
            bits &= !number_bits;
            result.set(0, Self::new_bitset(bits));
        }
        Self::normalize_union(result, size, zone)
    }

    pub unsafe fn update_range(range: Self, result: Ptr<UnionType>, mut size: i32, zone: Ptr<Zone>) -> i32 {
        if size == 1 {
            result.set(size, range);
            size += 1;
        } else {
            // Make space for the range.
            result.set(size, result.get(1));
            size = size.wrapping_add(1);
            result.set(1, range);
        }
        // Remove any components that just got subsumed.
        let mut i: i32 = 2;
        while i < size {
            if result.get(i).is(range) {
                size -= 1;
                result.set(i, result.get(size));
            } else {
                i += 1;
            }
        }
        size
    }

    pub unsafe fn to_limits(bits: usize, zone: Ptr<Zone>) -> RangeTypeLimits {
        let number_bits = BitsetType::number_bits(bits);
        if number_bits == BitsetType::NONE {
            return RangeTypeLimits::empty();
        }
        RangeTypeLimits::with_min(BitsetType::min(number_bits), BitsetType::max(number_bits))
    }

    pub unsafe fn intersect_range_and_bitset(range: Self, bitset: Self, zone: Ptr<Zone>) -> RangeTypeLimits {
        let range_lims = RangeTypeLimits::new(range.as_range());
        let bitset_lims = Self::to_limits(bitset.as_bitset(), zone);
        RangeTypeLimits::intersect(range_lims, bitset_lims)
    }

    pub unsafe fn intersect_aux(
        mut lhs: Self,
        mut rhs: Self,
        result: Ptr<UnionType>,
        mut size: i32,
        lims: Ptr<RangeTypeLimits>,
        zone: Ptr<Zone>,
    ) -> i32 {
        if lhs.is_union() {
            let mut i: i32 = 0;
            let n = lhs.as_union().length();
            while i < n {
                size = Self::intersect_aux(lhs.as_union().get(i), rhs, result, size, lims, zone);
                i += 1;
            }
            return size;
        }
        if rhs.is_union() {
            let mut i: i32 = 0;
            let n = rhs.as_union().length();
            while i < n {
                size = Self::intersect_aux(lhs, rhs.as_union().get(i), result, size, lims, zone);
                i += 1;
            }
            return size;
        }
        if BitsetType::is_none(lhs.bitset_lub() & rhs.bitset_lub()) {
            return size;
        }
        if lhs.is_range() {
            if rhs.is_bitset() {
                let lim = Self::intersect_range_and_bitset(lhs, rhs, zone);
                if !lim.is_empty() {
                    *lims.m() = RangeTypeLimits::union_(lim, *lims);
                }
                return size;
            }
            if rhs.is_range() {
                let lim = RangeTypeLimits::intersect(
                    RangeTypeLimits::new(lhs.as_range()),
                    RangeTypeLimits::new(rhs.as_range()),
                );
                if !lim.is_empty() {
                    *lims.m() = RangeTypeLimits::union_(lim, *lims);
                }
            }
            return size;
        }
        if rhs.is_range() {
            // This case is handled symmetrically above.
            return Self::intersect_aux(rhs, lhs, result, size, lims, zone);
        }
        if lhs.is_bitset() || rhs.is_bitset() {
            return Self::add_to_union(*if lhs.is_bitset() { rhs.p() } else { lhs.p() }, result, size, zone);
        }
        if lhs.simply_equals(rhs) {
            return Self::add_to_union(lhs, result, size, zone);
        }
        size
    }

    /// Make sure that we produce a well-formed range and bitset:
    /// If the range is non-empty, the number bits in the bitset should be
    /// clear. Moreover, if we have a canonical range (such as Signed32),
    /// we want to produce a bitset rather than a range.
    pub unsafe fn normalize_range_and_bitset(range: Self, bits: Ptr<usize>, zone: Ptr<Zone>) -> Self {
        // Fast path: If the bitset does not mention numbers, we can just keep the
        // range.
        let number_bits = BitsetType::number_bits(*bits);
        if number_bits == 0 {
            return range;
        }
        // If the range is semantically contained within the bitset, return None and
        // leave the bitset untouched.
        let range_lub = range.bitset_lub();
        if BitsetType::is(range_lub, *bits) {
            return Self::none();
        }
        // Slow path: reconcile the bitset range and the range.
        let bitset_min = BitsetType::min(number_bits);
        let bitset_max = BitsetType::max(number_bits);
        let mut range_min = range.min();
        let mut range_max = range.max();
        // Remove the number bits from the bitset, they would just confuse us now.
        // NOTE: bits contains OtherNumber iff bits contains plain_number, in which
        // case we already returned after the subtype check above.
        *bits.m() &= !number_bits;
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
        Self::range_f64(range_min, range_max, zone)
    }

    pub unsafe fn constant(value: f64, zone: Ptr<Zone>) -> Self {
        if RangeType::is_integer(value) {
            return Self::range_f64(value, value, zone);
        } else if is_minus_zero(value) {
            return Self::minus_zero();
        } else if isnan_f64(value) {
            return Self::nan();
        }
        rt::dcheck!(OtherNumberConstantType::is_other_number_constant(value));
        Self::other_number_constant(value, zone)
    }

    pub unsafe fn constant_js_heap_broker(broker: Ptr<JSHeapBroker>, value: Handle<Object>, zone: Ptr<Zone>) -> Self {
        // TODO(jgruber,chromium:1209798): Using ASSUME_MEMORY_FENCE works around
        // the fact that the graph stores handles (and not refs). The assumption is
        // that any handle inserted into the graph is safe to read; but we don't
        // preserve the reason why it is safe to read. Thus we must over-approximate
        // here and assume the existence of a memory fence. In the future, we should
        // consider having the graph store ObjectRefs or ObjectData pointer instead,
        // which would make new ref construction here unnecessary.
        let ref_ = make_ref_assume_memory_fence_handle_object(broker, value);
        Self::constant_js_heap_broker_object_ref(broker, ref_, zone)
    }

    pub unsafe fn constant_js_heap_broker_object_ref(
        broker: Ptr<JSHeapBroker>,
        ref_: ObjectRef,
        zone: Ptr<Zone>,
    ) -> Self {
        if ref_.is_smi() {
            return Self::constant(ref_.as_smi() as f64, zone);
        }
        if ref_.is_string() && !ref_.is_internalized_string() {
            return Self::string();
        }
        if ref_.is_js_primitive_wrapper() && ref_.as_js_primitive_wrapper().is_string_wrapper(broker) {
            return Self::string_wrapper();
        }
        if !matches!(ref_.hole_type(), HoleType::None) {
            return Self::hole();
        }
        if ref_.is_js_typed_array() {
            return Self::typed_array();
        }
        // If we see a HeapNumber wrapped in a Constant node,
        // then it should be a mutable HeapNumber, and it should be
        // treated as HeapConstants. Any other number, should
        // use Type::Constant(double, Zone*).
        Self::heap_constant(ref_.as_heap_object(), broker, zone)
    }

    pub unsafe fn union_(type1: Self, type2: Self, zone: Ptr<Zone>) -> Self {
        // Fast case: bit sets.
        if type1.is_bitset() && type2.is_bitset() {
            return Self::new_bitset(type1.as_bitset() | type2.as_bitset());
        }
        // Fast case: top or bottom types.
        if type1.is_any() || type2.is_none() {
            return type1;
        }
        if type2.is_any() || type1.is_none() {
            return type2;
        }
        // Semi-fast case.
        if type1.is(type2) {
            return type2;
        }
        if type2.is(type1) {
            return type1;
        }
        // Slow case: create union.
        let size1: i32 = if type1.is_union() { type1.as_union().length() } else { 1 };
        let size2: i32 = if type2.is_union() { type2.as_union().length() } else { 1 };
        let mut size: i32 = 0;
        if signed_add_overflow32(size1, size2, size.p()) {
            return Self::any();
        }
        if signed_add_overflow32(size, 2, size.p()) {
            return Self::any();
        }
        let result = UnionType::make(size, zone);
        size = 0;
        // Compute the new bitset.
        let mut new_bitset = type1.bitset_glb() | type2.bitset_glb();
        // Deal with ranges.
        let mut range = Self::none();
        let range1 = type1.get_range();
        let range2 = type2.get_range();
        if range1.ne(Self::from_type_base_(Ptr::null())) && range2.ne(Self::from_type_base_(Ptr::null())) {
            let lims = RangeTypeLimits::union_(
                RangeTypeLimits::new(range1.as_range()),
                RangeTypeLimits::new(range2.as_range()),
            );
            let union_range = Self::range(lims, zone);
            range = Self::normalize_range_and_bitset(union_range, new_bitset.p(), zone);
        } else if range1.ne(Self::from_type_base_(Ptr::null())) {
            range = Self::normalize_range_and_bitset(range1, new_bitset.p(), zone);
        } else if range2.ne(Self::from_type_base_(Ptr::null())) {
            range = Self::normalize_range_and_bitset(range2, new_bitset.p(), zone);
        }
        let bits = Self::new_bitset(new_bitset);
        result.set(
            {
                let v = size;
                size = v.wrapping_add(1);
                v
            },
            bits,
        );
        if !range.is_none() {
            result.set(
                {
                    let v = size;
                    size = v.wrapping_add(1);
                    v
                },
                range,
            );
        }
        size = Self::add_to_union(type1, result, size, zone);
        size = Self::add_to_union(type2, result, size, zone);
        Self::normalize_union(result, size, zone)
    }

    /// Add [type] to [result] unless [type] is bitset, range, or already subsumed.
    /// Return new size of [result].
    pub unsafe fn add_to_union(type_: Self, result: Ptr<UnionType>, mut size: i32, zone: Ptr<Zone>) -> i32 {
        if type_.is_bitset() || type_.is_range() {
            return size;
        }
        if type_.is_union() {
            let mut i: i32 = 0;
            let n = type_.as_union().length();
            while i < n {
                size = Self::add_to_union(type_.as_union().get(i), result, size, zone);
                i += 1;
            }
            return size;
        }
        for i in 0..size {
            if type_.is(result.get(i)) {
                return size;
            }
        }
        result.set(size, type_);
        size = size.wrapping_add(1);
        size
    }

    pub unsafe fn normalize_union(unioned: Ptr<UnionType>, size: i32, zone: Ptr<Zone>) -> Self {
        rt::dcheck!(1 <= size);
        rt::dcheck!(unioned.base.get(0).is_bitset());
        // If the union has just one element, return it.
        if size == 1 {
            return unioned.get(0);
        }
        let bits = unioned.get(0).as_bitset();
        // If the union only consists of a range, we can get rid of the union.
        if size == 2 && bits == BitsetType::NONE {
            if unioned.get(1).is_range() {
                return Self::range_f64(unioned.get(1).as_range().min(), unioned.get(1).as_range().max(), zone);
            }
        }
        unioned.shrink(size);
        Self::from_type_base_(unioned.base.base.p())
    }

    pub unsafe fn num_constants(&self) -> i32 {
        if self.is_heap_constant() || self.is_other_number_constant() {
            1
        } else if self.is_union() {
            let mut result: i32 = 0;
            let mut i: i32 = 0;
            let n = self.as_union().length();
            while i < n {
                if self.as_union().get(i).is_heap_constant() {
                    result = result.wrapping_add(1);
                }
                i += 1;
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

    pub unsafe fn name(bits: usize) -> Ptr<i8> {
        match bits {
            Self::NONE => c"None".p(),
            Self::NEGATIVE31 => c"Negative31".p(),
            Self::NULL => c"Null".p(),
            Self::UNDEFINED => c"Undefined".p(),
            Self::BOOLEAN => c"Boolean".p(),
            Self::UNSIGNED30 => c"Unsigned30".p(),
            Self::MINUS_ZERO => c"MinusZero".p(),
            Self::NAN => c"NaN".p(),
            Self::SYMBOL => c"Symbol".p(),
            Self::INTERNALIZED_STRING => c"InternalizedString".p(),
            Self::OTHER_CALLABLE => c"OtherCallable".p(),
            Self::OTHER_OBJECT => c"OtherObject".p(),
            Self::OTHER_UNDETECTABLE => c"OtherUndetectable".p(),
            Self::CALLABLE_PROXY => c"CallableProxy".p(),
            Self::OTHER_PROXY => c"OtherProxy".p(),
            Self::CALLABLE_FUNCTION => c"CallableFunction".p(),
            Self::CLASS_CONSTRUCTOR => c"ClassConstructor".p(),
            Self::BOUND_FUNCTION => c"BoundFunction".p(),
            Self::OTHER_INTERNAL => c"OtherInternal".p(),
            Self::EXTERNAL_POINTER => c"ExternalPointer".p(),
            Self::ARRAY => c"Array".p(),
            Self::UNSIGNED_BIGINT63 => c"UnsignedBigInt63".p(),
            Self::OTHER_UNSIGNED_BIGINT64 => c"OtherUnsignedBigInt64".p(),
            Self::NEGATIVE_BIGINT63 => c"NegativeBigInt63".p(),
            Self::OTHER_BIGINT => c"OtherBigInt".p(),
            Self::WASM_OBJECT => c"WasmObject".p(),
            Self::SANDBOXED_POINTER => c"SandboxedPointer".p(),
            Self::MACHINE => c"Machine".p(),
            Self::HOLE => c"Hole".p(),
            Self::STRING_WRAPPER => c"StringWrapper".p(),
            Self::TYPED_ARRAY => c"TypedArray".p(),
            Self::SIGNED31 => c"Signed31".p(),
            Self::SIGNED32 => c"Signed32".p(),
            Self::SIGNED32_OR_MINUS_ZERO => c"Signed32OrMinusZero".p(),
            Self::SIGNED32_OR_MINUS_ZERO_OR_NAN => c"Signed32OrMinusZeroOrNaN".p(),
            Self::NEGATIVE32 => c"Negative32".p(),
            Self::UNSIGNED31 => c"Unsigned31".p(),
            Self::UNSIGNED32 => c"Unsigned32".p(),
            Self::UNSIGNED32_OR_MINUS_ZERO => c"Unsigned32OrMinusZero".p(),
            Self::UNSIGNED32_OR_MINUS_ZERO_OR_NAN => c"Unsigned32OrMinusZeroOrNaN".p(),
            Self::INTEGRAL32 => c"Integral32".p(),
            Self::INTEGRAL32_OR_MINUS_ZERO => c"Integral32OrMinusZero".p(),
            Self::INTEGRAL32_OR_MINUS_ZERO_OR_NAN => c"Integral32OrMinusZeroOrNaN".p(),
            Self::PLAIN_NUMBER => c"PlainNumber".p(),
            Self::ORDERED_NUMBER => c"OrderedNumber".p(),
            Self::MINUS_ZERO_OR_NAN => c"MinusZeroOrNaN".p(),
            Self::NUMBER => c"Number".p(),
            Self::SIGNED_BIGINT64 => c"SignedBigInt64".p(),
            Self::UNSIGNED_BIGINT64 => c"UnsignedBigInt64".p(),
            Self::BIGINT => c"BigInt".p(),
            Self::NUMERIC => c"Numeric".p(),
            Self::STRING => c"String".p(),
            Self::STRING_OR_STRING_WRAPPER => c"StringOrStringWrapper".p(),
            Self::UNIQUE_NAME => c"UniqueName".p(),
            Self::NAME => c"Name".p(),
            Self::INTERNALIZED_STRING_OR_NULL => c"InternalizedStringOrNull".p(),
            Self::BOOLEAN_OR_NUMBER => c"BooleanOrNumber".p(),
            Self::BOOLEAN_OR_NULL_OR_NUMBER => c"BooleanOrNullOrNumber".p(),
            Self::BOOLEAN_OR_NULL_OR_UNDEFINED => c"BooleanOrNullOrUndefined".p(),
            Self::NULL_OR_NUMBER => c"NullOrNumber".p(),
            Self::NULL_OR_UNDEFINED => c"NullOrUndefined".p(),
            Self::UNDETECTABLE => c"Undetectable".p(),
            Self::NUMBER_OR_HOLE => c"NumberOrHole".p(),
            Self::NUMBER_OR_ODDBALL => c"NumberOrOddball".p(),
            Self::NUMBER_OR_ODDBALL_OR_HOLE => c"NumberOrOddballOrHole".p(),
            Self::NUMERIC_OR_STRING => c"NumericOrString".p(),
            Self::NUMBER_OR_UNDEFINED => c"NumberOrUndefined".p(),
            Self::NUMBER_OR_UNDEFINED_OR_HOLE => c"NumberOrUndefinedOrHole".p(),
            Self::PLAIN_PRIMITIVE => c"PlainPrimitive".p(),
            Self::NON_BIGINT_PRIMITIVE => c"NonBigIntPrimitive".p(),
            Self::PRIMITIVE => c"Primitive".p(),
            Self::OTHER_UNDETECTABLE_OR_UNDEFINED => c"OtherUndetectableOrUndefined".p(),
            Self::PROXY => c"Proxy".p(),
            Self::ARRAY_OR_OTHER_OBJECT => c"ArrayOrOtherObject".p(),
            Self::ARRAY_OR_PROXY => c"ArrayOrProxy".p(),
            Self::STRING_WRAPPER_OR_OTHER_OBJECT => c"StringWrapperOrOtherObject".p(),
            Self::FUNCTION => c"Function".p(),
            Self::DETECTABLE_CALLABLE => c"DetectableCallable".p(),
            Self::CALLABLE => c"Callable".p(),
            Self::NON_CALLABLE => c"NonCallable".p(),
            Self::NON_CALLABLE_OR_NULL => c"NonCallableOrNull".p(),
            Self::DETECTABLE_OBJECT => c"DetectableObject".p(),
            Self::DETECTABLE_RECEIVER => c"DetectableReceiver".p(),
            Self::DETECTABLE_RECEIVER_OR_NULL => c"DetectableReceiverOrNull".p(),
            Self::OBJECT => c"Object".p(),
            Self::RECEIVER => c"Receiver".p(),
            Self::RECEIVER_OR_UNDEFINED => c"ReceiverOrUndefined".p(),
            Self::RECEIVER_OR_NULL => c"ReceiverOrNull".p(),
            Self::RECEIVER_OR_NULL_OR_UNDEFINED => c"ReceiverOrNullOrUndefined".p(),
            Self::SYMBOL_OR_RECEIVER => c"SymbolOrReceiver".p(),
            Self::STRING_OR_RECEIVER => c"StringOrReceiver".p(),
            Self::UNIQUE => c"Unique".p(),
            Self::INTERNAL => c"Internal".p(),
            Self::NON_INTERNAL => c"NonInternal".p(),
            Self::NON_BIGINT => c"NonBigInt".p(),
            Self::NON_NUMBER => c"NonNumber".p(),
            Self::STRING_OR_ODDBALL => c"StringOrOddball".p(),
            Self::ANY => c"Any".p(),
            Self::OTHER_UNSIGNED31 => c"OtherUnsigned31".p(),
            Self::OTHER_UNSIGNED32 => c"OtherUnsigned32".p(),
            Self::OTHER_SIGNED32 => c"OtherSigned32".p(),
            Self::OTHER_NUMBER => c"OtherNumber".p(),
            Self::OTHER_STRING => c"OtherString".p(),
            _ => Ptr::null(),
        }
    }

    pub unsafe fn print(os: Ptr<ostream>, mut bits: usize) {
        let name = Self::name(bits);
        if !name.is_null() {
            print_str(os, name);
            return;
        }
        // clang-format off
        // clang-format on

        let mut is_first = true;
        print_str(os, c"(".p());
        let mut i = (rt::len(NAMED_BITSETS.p()) - 1) as i32;
        while bits != 0 && i >= 0 {
            let subset = *NAMED_BITSETS.p().cast::<usize>().offset(i as isize);
            if (bits & subset) == subset {
                if !is_first {
                    print_str(os, c" | ".p());
                }
                is_first = false;
                print_str(os, Self::name(subset));
                bits = bits.wrapping_sub(subset);
            }
            i -= 1;
        }
        rt::dcheck!(0 == bits);
        print_str(os, c")".p());
    }
}

/// clang-format off
pub static NAMED_BITSETS: rt::Const<[usize; 103]> = rt::Const::new([
    BitsetType::OTHER_UNSIGNED31,
    BitsetType::OTHER_UNSIGNED32,
    BitsetType::OTHER_SIGNED32,
    BitsetType::OTHER_NUMBER,
    BitsetType::OTHER_STRING,
    BitsetType::NONE,
    BitsetType::NEGATIVE31,
    BitsetType::NULL,
    BitsetType::UNDEFINED,
    BitsetType::BOOLEAN,
    BitsetType::UNSIGNED30,
    BitsetType::MINUS_ZERO,
    BitsetType::NAN,
    BitsetType::SYMBOL,
    BitsetType::INTERNALIZED_STRING,
    BitsetType::OTHER_CALLABLE,
    BitsetType::OTHER_OBJECT,
    BitsetType::OTHER_UNDETECTABLE,
    BitsetType::CALLABLE_PROXY,
    BitsetType::OTHER_PROXY,
    BitsetType::CALLABLE_FUNCTION,
    BitsetType::CLASS_CONSTRUCTOR,
    BitsetType::BOUND_FUNCTION,
    BitsetType::OTHER_INTERNAL,
    BitsetType::EXTERNAL_POINTER,
    BitsetType::ARRAY,
    BitsetType::UNSIGNED_BIGINT63,
    BitsetType::OTHER_UNSIGNED_BIGINT64,
    BitsetType::NEGATIVE_BIGINT63,
    BitsetType::OTHER_BIGINT,
    BitsetType::WASM_OBJECT,
    BitsetType::SANDBOXED_POINTER,
    BitsetType::MACHINE,
    BitsetType::HOLE,
    BitsetType::STRING_WRAPPER,
    BitsetType::TYPED_ARRAY,
    BitsetType::SIGNED31,
    BitsetType::SIGNED32,
    BitsetType::SIGNED32_OR_MINUS_ZERO,
    BitsetType::SIGNED32_OR_MINUS_ZERO_OR_NAN,
    BitsetType::NEGATIVE32,
    BitsetType::UNSIGNED31,
    BitsetType::UNSIGNED32,
    BitsetType::UNSIGNED32_OR_MINUS_ZERO,
    BitsetType::UNSIGNED32_OR_MINUS_ZERO_OR_NAN,
    BitsetType::INTEGRAL32,
    BitsetType::INTEGRAL32_OR_MINUS_ZERO,
    BitsetType::INTEGRAL32_OR_MINUS_ZERO_OR_NAN,
    BitsetType::PLAIN_NUMBER,
    BitsetType::ORDERED_NUMBER,
    BitsetType::MINUS_ZERO_OR_NAN,
    BitsetType::NUMBER,
    BitsetType::SIGNED_BIGINT64,
    BitsetType::UNSIGNED_BIGINT64,
    BitsetType::BIGINT,
    BitsetType::NUMERIC,
    BitsetType::STRING,
    BitsetType::STRING_OR_STRING_WRAPPER,
    BitsetType::UNIQUE_NAME,
    BitsetType::NAME,
    BitsetType::INTERNALIZED_STRING_OR_NULL,
    BitsetType::BOOLEAN_OR_NUMBER,
    BitsetType::BOOLEAN_OR_NULL_OR_NUMBER,
    BitsetType::BOOLEAN_OR_NULL_OR_UNDEFINED,
    BitsetType::NULL_OR_NUMBER,
    BitsetType::NULL_OR_UNDEFINED,
    BitsetType::UNDETECTABLE,
    BitsetType::NUMBER_OR_HOLE,
    BitsetType::NUMBER_OR_ODDBALL,
    BitsetType::NUMBER_OR_ODDBALL_OR_HOLE,
    BitsetType::NUMERIC_OR_STRING,
    BitsetType::NUMBER_OR_UNDEFINED,
    BitsetType::NUMBER_OR_UNDEFINED_OR_HOLE,
    BitsetType::PLAIN_PRIMITIVE,
    BitsetType::NON_BIGINT_PRIMITIVE,
    BitsetType::PRIMITIVE,
    BitsetType::OTHER_UNDETECTABLE_OR_UNDEFINED,
    BitsetType::PROXY,
    BitsetType::ARRAY_OR_OTHER_OBJECT,
    BitsetType::ARRAY_OR_PROXY,
    BitsetType::STRING_WRAPPER_OR_OTHER_OBJECT,
    BitsetType::FUNCTION,
    BitsetType::DETECTABLE_CALLABLE,
    BitsetType::CALLABLE,
    BitsetType::NON_CALLABLE,
    BitsetType::NON_CALLABLE_OR_NULL,
    BitsetType::DETECTABLE_OBJECT,
    BitsetType::DETECTABLE_RECEIVER,
    BitsetType::DETECTABLE_RECEIVER_OR_NULL,
    BitsetType::OBJECT,
    BitsetType::RECEIVER,
    BitsetType::RECEIVER_OR_UNDEFINED,
    BitsetType::RECEIVER_OR_NULL,
    BitsetType::RECEIVER_OR_NULL_OR_UNDEFINED,
    BitsetType::SYMBOL_OR_RECEIVER,
    BitsetType::STRING_OR_RECEIVER,
    BitsetType::UNIQUE,
    BitsetType::INTERNAL,
    BitsetType::NON_INTERNAL,
    BitsetType::NON_BIGINT,
    BitsetType::NON_NUMBER,
    BitsetType::STRING_OR_ODDBALL,
    BitsetType::ANY,
]);

impl Type {
    // Printing.

    pub unsafe fn print_to(&self, os: Ptr<ostream>) {
        if self.is_bitset() {
            BitsetType::print(os, self.as_bitset());
        } else if self.is_heap_constant() {
            print_str(
                print_object_ref(print_str(os, c"HeapConstant(".p()), self.as_heap_constant().ref_().base),
                c")".p(),
            );
        } else if self.is_other_number_constant() {
            print_str(
                print_str(os, c"OtherNumberConstant(".p()).shl_f64(self.as_other_number_constant().value()),
                c")".p(),
            );
        } else if self.is_range() {
            let saved_flags = rt::virtual_base::<ostream, ios_base>(os, -3).setf(ios_base::FIXED);
            let saved_precision = rt::virtual_base::<ostream, ios_base>(os, -3).precision_with_prec(0);
            print_str(
                print_str(print_str(os, c"Range(".p()).shl_f64(self.as_range().min()), c", ".p())
                    .shl_f64(self.as_range().max()),
                c")".p(),
            );
            rt::virtual_base::<ostream, ios_base>(os, -3).flags_with_fmtfl(saved_flags);
            rt::virtual_base::<ostream, ios_base>(os, -3).precision_with_prec(saved_precision);
        } else if self.is_union() {
            print_str(os, c"(".p());
            let mut i: i32 = 0;
            let n = self.as_union().length();
            while i < n {
                let type_i = self.as_union().get(i);
                if i > 0 {
                    print_str(os, c" | ".p());
                }
                print_type(os, type_i);
                i += 1;
            }
            print_str(os, c")".p());
        } else if self.is_tuple() {
            print_str(os, c"<".p());
            let mut i: i32 = 0;
            let n = self.as_tuple().arity();
            while i < n {
                let type_i = self.as_tuple().element(i);
                if i > 0 {
                    print_str(os, c", ".p());
                }
                print_type(os, type_i);
                i += 1;
            }
            print_str(os, c">".p());
        } else if self.is_wasm() {
            let a = print_str(os, c"Wasm:".p());
            rt::object!(string, t = self.as_wasm().type_.name());
            print_string(a, t);
        } else {
            unreachable!();
        }
    }
}

impl BitsetType {
    pub unsafe fn signed_small() -> usize { if smi_values_are31_bits() { Self::SIGNED31 } else { Self::SIGNED32 } }

    pub unsafe fn unsigned_small() -> usize {
        if smi_values_are31_bits() { Self::UNSIGNED30 } else { Self::UNSIGNED31 }
    }
}

impl Type {
    pub unsafe fn tuple_type(first: Self, second: Self, third: Self, zone: Ptr<Zone>) -> Self {
        let tuple = TupleType::make(3, zone);
        tuple.init_element(0, first);
        tuple.init_element(1, second);
        tuple.init_element(2, third);
        Self::from_type_base(tuple.base.base.p())
    }

    pub unsafe fn tuple(first: Self, second: Self, zone: Ptr<Zone>) -> Self {
        let tuple = TupleType::make(2, zone);
        tuple.init_element(0, first);
        tuple.init_element(1, second);
        Self::from_type_base(tuple.base.base.p())
    }

    pub unsafe fn other_number_constant(value: f64, zone: Ptr<Zone>) -> Self {
        Self::from_type_base(OtherNumberConstantType::make(value, zone).cast())
    }

    pub unsafe fn heap_constant(value: HeapObjectRef, broker: Ptr<JSHeapBroker>, zone: Ptr<Zone>) -> Self {
        rt::dcheck!(matches!(ObjectRef::hole_type(&value), HoleType::None));
        rt::dcheck!(!ObjectRef::is_string(&value) || ObjectRef::is_internalized_string(&value));
        let bitset = BitsetType::lub_heap_object_type(value.get_heap_object_type(broker), broker);
        if Self::with_bits(bitset).is_singleton() {
            return Self::with_bits(bitset);
        }
        Self::from_type_base_(HeapConstantType::make(value, bitset, zone).cast())
    }

    pub unsafe fn range_f64(min: f64, max: f64, zone: Ptr<Zone>) -> Self {
        Self::from_type_base(RangeType::make_f64(min, max, zone).cast())
    }

    pub unsafe fn range(lims: RangeTypeLimits, zone: Ptr<Zone>) -> Self {
        Self::from_type_base(RangeType::make(lims, zone).cast())
    }

    // DCHECK(is_kind(TypeBase::HeapConstant));
    pub unsafe fn as_heap_constant(&self) -> Ptr<HeapConstantType> { self.to_type_base().cast() }

    // DCHECK(is_kind(TypeBase::OtherNumberConstant));
    pub unsafe fn as_other_number_constant(&self) -> Ptr<OtherNumberConstantType> { self.to_type_base().cast() }

    // DCHECK(is_kind(TypeBase::Range));
    pub unsafe fn as_range(&self) -> Ptr<RangeType> { self.to_type_base().cast() }

    // DCHECK(is_kind(TypeBase::Tuple));
    pub unsafe fn as_tuple(&self) -> Ptr<TupleType> { self.to_type_base().cast() }

    // DCHECK(is_kind(TypeBase::Union));
    pub unsafe fn as_union(&self) -> Ptr<UnionType> { self.to_type_base().cast() }

    pub unsafe fn wasm_value_type(value_type: ValueType, module: Ptr<WasmModule>, zone: Ptr<Zone>) -> Self {
        Self::from_type_base(WasmType::make(value_type, module, zone).cast())
    }

    pub unsafe fn wasm(type_in_module: TypeInModule, zone: Ptr<Zone>) -> Self {
        Self::wasm_value_type(type_in_module.type_, type_in_module.module, zone)
    }

    pub unsafe fn as_wasm(&self) -> TypeInModule {
        rt::dcheck!(self.is_kind(TypeBaseKind::Wasm));
        let wasm_type = self.to_type_base().cast::<WasmType>();
        TypeInModule::with_type(wasm_type.value_type(), wasm_type.module())
    }
}

pub unsafe fn print_type(os: Ptr<ostream>, type_: Type) -> Ptr<ostream> {
    type_.print_to(os);
    os
}

rt::forward!(Ptr<ostream> as OpShl<Type>: op_shl(os: Self, type_: Type) -> Self = print_type);

impl Type {
    pub unsafe fn allocate_on_heap(&self, factory: Ptr<Factory>) -> Handle_2<TurbofanType> {
        rt::dcheck!(self.can_be_asserted());
        if self.is_bitset() {
            let bits = self.as_bitset();
            let low = (bits & 0xffffffff) as u32;
            let high = ((bits >> 32) & 0xffffffff) as u32;
            Handle_2::<TurbofanType>::from_handle(factory.new_turbofan_bitset_type(low, high, AllocationType::Young))
        } else if self.is_union() {
            let union_type = self.as_union();
            let mut result = Ptr::to(&mut union_type.get(0)).allocate_on_heap(factory);
            let mut i: i32 = 1;
            while i < union_type.length() {
                result = Handle_2::<TurbofanType>::from_handle(factory.new_turbofan_union_type(
                    DirectHandle::from_handle(result),
                    DirectHandle::from_handle(Ptr::to(&mut union_type.get(i)).allocate_on_heap(factory)),
                    AllocationType::Young,
                ));
                i += 1;
            }
            result
        } else if self.is_heap_constant() {
            Handle_2::<TurbofanType>::from_handle(factory.new_turbofan_heap_constant_type(
                DirectHandle::from_handle(self.as_heap_constant().value()),
                AllocationType::Young,
            ))
        } else if self.is_other_number_constant() {
            Handle_2::<TurbofanType>::from_handle(factory.new_turbofan_other_number_constant_type(
                self.as_other_number_constant().value(),
                AllocationType::Young,
            ))
        } else if self.is_range() {
            Handle_2::<TurbofanType>::from_handle(factory.new_turbofan_range_type(
                self.as_range().min(),
                self.as_range().max(),
                AllocationType::Young,
            ))
        } else {
            // Other types are not supported for type assertions.
            unreachable!()
        }
    }
}
