// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-node-type.cc, src/maglev/maglev-node-type.h

use crate::instance_types;
use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::src::base::logging::V8_Fatal;
use crate::src::compiler::heap_refs::{HeapObjectRef, MapRef, ObjectRef, hole_type};
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::copies::base::bits::{ClearLsb_u32, CountTrailingZerosNonZero_u32_32};

pub unsafe fn StaticTypeForMap(map: MapRef, broker: *mut JSHeapBroker) -> NodeType {
    if MapRef::IsHeapNumberMap(&raw const map) {
        return node_type::kHeapNumber;
    }
    if MapRef::IsStringMap(&raw const map) {
        if MapRef::IsInternalizedStringMap(&raw const map) {
            return node_type::kInternalizedString;
        }
        return node_type::kString;
    }
    if MapRef::IsStringWrapperMap(&raw const map) {
        return node_type::kStringWrapper;
    }
    if MapRef::IsSymbolMap(&raw const map) {
        return node_type::kSymbol;
    }
    if MapRef::IsBigIntMap(&raw const map) {
        return node_type::kBigInt;
    }
    if MapRef::IsBooleanMap(&raw const map, broker) {
        return node_type::kBoolean;
    }
    if MapRef::IsNullMap(&raw const map, broker) {
        return node_type::kNull;
    }
    if MapRef::IsUndefinedMap(&raw const map, broker) {
        return node_type::kUndefined;
    }
    if MapRef::IsContextMap(&raw const map) {
        return node_type::kContext;
    }
    if MapRef::IsJSArrayMap(&raw const map) {
        return node_type::kJSArray;
    }
    if MapRef::IsJSFunctionMap(&raw const map) {
        return node_type::kJSFunction;
    }
    if MapRef::is_callable(&raw const map) {
        return node_type::kCallable;
    }
    if MapRef::IsJSDataViewMap(&raw const map) {
        return node_type::kJSDataView;
    }
    if MapRef::instance_type(&raw const map) == instance_types::JS_GENERATOR_OBJECT_TYPE {
        return node_type::kJSGeneratorObject;
    }
    if MapRef::IsJSReceiverMap(&raw const map) {
        // JSReceiver but not any of the above.
        return node_type::kOtherJSReceiver;
    }
    node_type::kOtherHeapObject
}

pub unsafe fn StaticTypeForConstant(broker: *mut JSHeapBroker, ref_: ObjectRef) -> NodeType {
    if ObjectRef::IsSmi(&raw const ref_) {
        return node_type::kSmi;
    }
    if ObjectRef::HoleType(&raw const ref_) != hole_type::kNone {
        return node_type::kOtherHeapObject;
    }
    let type_ = StaticTypeForMap(HeapObjectRef::map(&ObjectRef::AsHeapObject(&raw const ref_), broker), broker);
    type_
}

pub unsafe fn IsInstanceOfLeafNodeType(map: MapRef, type_: NodeType, broker: *mut JSHeapBroker) -> bool {
    match type_ {
        node_type::kSmi => false,
        node_type::kHeapNumber => MapRef::IsHeapNumberMap(&raw const map),
        node_type::kNull => MapRef::IsNullMap(&raw const map, broker),
        node_type::kUndefined => MapRef::IsUndefinedMap(&raw const map, broker),
        node_type::kBoolean => MapRef::IsBooleanMap(&raw const map, broker),
        node_type::kSymbol => MapRef::IsSymbolMap(&raw const map),
        node_type::kBigInt => MapRef::IsBigIntMap(&raw const map),
        node_type::kInternalizedString => MapRef::IsInternalizedStringMap(&raw const map),
        node_type::kOtherString => {
            // This doesn't exclude other string leaf types, which means one should
            // never test for this node type alone.
            MapRef::IsStringMap(&raw const map)
        }
        node_type::kStringWrapper => MapRef::IsStringWrapperMap(&raw const map),
        node_type::kContext => MapRef::IsContextMap(&raw const map),
        node_type::kJSArray => MapRef::IsJSArrayMap(&raw const map),
        node_type::kJSFunction => MapRef::IsJSFunctionMap(&raw const map),
        node_type::kCallable => MapRef::is_callable(&raw const map),
        node_type::kOtherCallable => MapRef::is_callable(&raw const map) && !MapRef::IsJSFunctionMap(&raw const map),
        node_type::kJSDataView => MapRef::IsJSDataViewMap(&raw const map),
        node_type::kJSGeneratorObject => {
            MapRef::instance_type(&raw const map) == instance_types::JS_GENERATOR_OBJECT_TYPE
        }
        node_type::kOtherJSReceiver => {
            MapRef::IsJSReceiverMap(&raw const map)
                && !MapRef::IsJSArrayMap(&raw const map)
                && !MapRef::is_callable(&raw const map)
                && !MapRef::IsStringWrapperMap(&raw const map)
                && !MapRef::IsJSDataViewMap(&raw const map)
                && MapRef::instance_type(&raw const map) != instance_types::JS_GENERATOR_OBJECT_TYPE
        }
        node_type::kOtherHeapObject => {
            !MapRef::IsHeapNumberMap(&raw const map)
                && !MapRef::IsOddballMap(&raw const map)
                && !MapRef::IsContextMap(&raw const map)
                && !MapRef::IsSymbolMap(&raw const map)
                && !MapRef::IsStringMap(&raw const map)
                && !MapRef::IsJSReceiverMap(&raw const map)
                && !MapRef::IsBigIntMap(&raw const map)
        }
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    }
}

pub unsafe fn IsInstanceOfNodeType(map: MapRef, type_: NodeType, broker: *mut JSHeapBroker) -> bool {
    // Early return for any heap object.
    if NodeTypeIs(node_type::kAnyHeapObject, type_, node_type_is_variant::kAllowNone) {
        // Unknown types will be handled here too.
        return true;
    }
    // Iterate over each leaf type bit in the type bitmask, and check if the map
    // matches it.
    let mut type_bits = type_;
    while type_bits != 0 {
        let current_bit = 1i32.wrapping_shl(CountTrailingZerosNonZero_u32_32(type_bits)) as u32;
        let leaf_type = current_bit;
        if IsInstanceOfLeafNodeType(map, leaf_type, broker) {
            return true;
        }
        type_bits = ClearLsb_u32(type_bits) as u32;
    }
    false
}

pub unsafe fn op_shl(out: *mut ostream, type_: *const NodeType) -> *mut ostream {
    if IsEmptyNodeType(*type_) {
        op_shl_char_traits_i8_i8_ptr(out, c"Empty".as_ptr());
        return out;
    }
    match *type_ {
        node_type::kSmi => {
            op_shl_char_traits_i8_i8_ptr(out, c"Smi".as_ptr());
        }
        node_type::kHeapNumber => {
            op_shl_char_traits_i8_i8_ptr(out, c"HeapNumber".as_ptr());
        }
        node_type::kNull => {
            op_shl_char_traits_i8_i8_ptr(out, c"Null".as_ptr());
        }
        node_type::kUndefined => {
            op_shl_char_traits_i8_i8_ptr(out, c"Undefined".as_ptr());
        }
        node_type::kBoolean => {
            op_shl_char_traits_i8_i8_ptr(out, c"Boolean".as_ptr());
        }
        node_type::kSymbol => {
            op_shl_char_traits_i8_i8_ptr(out, c"Symbol".as_ptr());
        }
        node_type::kInternalizedString => {
            op_shl_char_traits_i8_i8_ptr(out, c"InternalizedString".as_ptr());
        }
        node_type::kOtherString => {
            op_shl_char_traits_i8_i8_ptr(out, c"OtherString".as_ptr());
        }
        node_type::kContext => {
            op_shl_char_traits_i8_i8_ptr(out, c"Context".as_ptr());
        }
        node_type::kStringWrapper => {
            op_shl_char_traits_i8_i8_ptr(out, c"StringWrapper".as_ptr());
        }
        node_type::kJSArray => {
            op_shl_char_traits_i8_i8_ptr(out, c"JSArray".as_ptr());
        }
        node_type::kJSFunction => {
            op_shl_char_traits_i8_i8_ptr(out, c"JSFunction".as_ptr());
        }
        node_type::kOtherCallable => {
            op_shl_char_traits_i8_i8_ptr(out, c"OtherCallable".as_ptr());
        }
        node_type::kJSDataView => {
            op_shl_char_traits_i8_i8_ptr(out, c"JSDataView".as_ptr());
        }
        node_type::kJSGeneratorObject => {
            op_shl_char_traits_i8_i8_ptr(out, c"JSGeneratorObject".as_ptr());
        }
        node_type::kOtherHeapObject => {
            op_shl_char_traits_i8_i8_ptr(out, c"OtherHeapObject".as_ptr());
        }
        node_type::kOtherJSReceiver => {
            op_shl_char_traits_i8_i8_ptr(out, c"OtherJSReceiver".as_ptr());
        }
        node_type::kBigInt => {
            op_shl_char_traits_i8_i8_ptr(out, c"BigInt".as_ptr());
        }
        node_type::kUnknown => {
            op_shl_char_traits_i8_i8_ptr(out, c"Unknown".as_ptr());
        }
        node_type::kNone => {
            op_shl_char_traits_i8_i8_ptr(out, c"None".as_ptr());
        }
        node_type::kCallable => {
            op_shl_char_traits_i8_i8_ptr(out, c"Callable".as_ptr());
        }
        node_type::kNullOrUndefined => {
            op_shl_char_traits_i8_i8_ptr(out, c"NullOrUndefined".as_ptr());
        }
        node_type::kOddball => {
            op_shl_char_traits_i8_i8_ptr(out, c"Oddball".as_ptr());
        }
        node_type::kNumber => {
            op_shl_char_traits_i8_i8_ptr(out, c"Number".as_ptr());
        }
        node_type::kNumeric => {
            op_shl_char_traits_i8_i8_ptr(out, c"Numeric".as_ptr());
        }
        node_type::kNumberOrBoolean => {
            op_shl_char_traits_i8_i8_ptr(out, c"NumberOrBoolean".as_ptr());
        }
        node_type::kNumberOrUndefined => {
            op_shl_char_traits_i8_i8_ptr(out, c"NumberOrUndefined".as_ptr());
        }
        node_type::kNumberOrOddball => {
            op_shl_char_traits_i8_i8_ptr(out, c"NumberOrOddball".as_ptr());
        }
        node_type::kString => {
            op_shl_char_traits_i8_i8_ptr(out, c"String".as_ptr());
        }
        node_type::kStringOrStringWrapper => {
            op_shl_char_traits_i8_i8_ptr(out, c"StringOrStringWrapper".as_ptr());
        }
        node_type::kStringOrOddball => {
            op_shl_char_traits_i8_i8_ptr(out, c"StringOrOddball".as_ptr());
        }
        node_type::kName => {
            op_shl_char_traits_i8_i8_ptr(out, c"Name".as_ptr());
        }
        node_type::kJSPrimitive => {
            op_shl_char_traits_i8_i8_ptr(out, c"JSPrimitive".as_ptr());
        }
        node_type::kJSReceiver => {
            op_shl_char_traits_i8_i8_ptr(out, c"JSReceiver".as_ptr());
        }
        node_type::kJSReceiverOrNull => {
            op_shl_char_traits_i8_i8_ptr(out, c"JSReceiverOrNull".as_ptr());
        }
        node_type::kJSReceiverOrNullOrUndefined => {
            op_shl_char_traits_i8_i8_ptr(out, c"JSReceiverOrNullOrUndefined".as_ptr());
        }
        node_type::kNotUndetectable => {
            op_shl_char_traits_i8_i8_ptr(out, c"NotUndetectable".as_ptr());
        }
        node_type::kAnyHeapObject => {
            op_shl_char_traits_i8_i8_ptr(out, c"AnyHeapObject".as_ptr());
        }
        _ => {
            if NodeTypeCanBeForPrinting(*type_, node_type::kSmi) {
                op_shl_char_traits_i8_i8_ptr(out, c"Smi|".as_ptr());
            }
            if NodeTypeCanBeForPrinting(*type_, node_type::kHeapNumber) {
                op_shl_char_traits_i8_i8_ptr(out, c"HeapNumber|".as_ptr());
            }
            if NodeTypeCanBeForPrinting(*type_, node_type::kNull) {
                op_shl_char_traits_i8_i8_ptr(out, c"Null|".as_ptr());
            }
            if NodeTypeCanBeForPrinting(*type_, node_type::kUndefined) {
                op_shl_char_traits_i8_i8_ptr(out, c"Undefined|".as_ptr());
            }
            if NodeTypeCanBeForPrinting(*type_, node_type::kBoolean) {
                op_shl_char_traits_i8_i8_ptr(out, c"Boolean|".as_ptr());
            }
            if NodeTypeCanBeForPrinting(*type_, node_type::kSymbol) {
                op_shl_char_traits_i8_i8_ptr(out, c"Symbol|".as_ptr());
            }
            if NodeTypeCanBeForPrinting(*type_, node_type::kInternalizedString) {
                op_shl_char_traits_i8_i8_ptr(out, c"InternalizedString|".as_ptr());
            }
            if NodeTypeCanBeForPrinting(*type_, node_type::kOtherString) {
                op_shl_char_traits_i8_i8_ptr(out, c"OtherString|".as_ptr());
            }
            if NodeTypeCanBeForPrinting(*type_, node_type::kContext) {
                op_shl_char_traits_i8_i8_ptr(out, c"Context|".as_ptr());
            }
            if NodeTypeCanBeForPrinting(*type_, node_type::kStringWrapper) {
                op_shl_char_traits_i8_i8_ptr(out, c"StringWrapper|".as_ptr());
            }
            if NodeTypeCanBeForPrinting(*type_, node_type::kJSArray) {
                op_shl_char_traits_i8_i8_ptr(out, c"JSArray|".as_ptr());
            }
            if NodeTypeCanBeForPrinting(*type_, node_type::kJSFunction) {
                op_shl_char_traits_i8_i8_ptr(out, c"JSFunction|".as_ptr());
            }
            if NodeTypeCanBeForPrinting(*type_, node_type::kOtherCallable) {
                op_shl_char_traits_i8_i8_ptr(out, c"OtherCallable|".as_ptr());
            }
            if NodeTypeCanBeForPrinting(*type_, node_type::kJSDataView) {
                op_shl_char_traits_i8_i8_ptr(out, c"JSDataView|".as_ptr());
            }
            if NodeTypeCanBeForPrinting(*type_, node_type::kJSGeneratorObject) {
                op_shl_char_traits_i8_i8_ptr(out, c"JSGeneratorObject|".as_ptr());
            }
            if NodeTypeCanBeForPrinting(*type_, node_type::kOtherHeapObject) {
                op_shl_char_traits_i8_i8_ptr(out, c"OtherHeapObject|".as_ptr());
            }
            if NodeTypeCanBeForPrinting(*type_, node_type::kOtherJSReceiver) {
                op_shl_char_traits_i8_i8_ptr(out, c"OtherJSReceiver|".as_ptr());
            }
            if NodeTypeCanBeForPrinting(*type_, node_type::kBigInt) {
                op_shl_char_traits_i8_i8_ptr(out, c"BigInt|".as_ptr());
            }
        }
    }
    out
}

pub type NodeType = u32;
pub mod node_type {
    pub const kSmi: u32 = 1 << 0;
    pub const kHeapNumber: u32 = 1 << 1;
    pub const kNull: u32 = 1 << 2;
    pub const kUndefined: u32 = 1 << 3;
    pub const kBoolean: u32 = 1 << 4;
    pub const kSymbol: u32 = 1 << 5;
    pub const kInternalizedString: u32 = 1 << 6;
    pub const kOtherString: u32 = 1 << 7;
    pub const kContext: u32 = 1 << 8;
    pub const kStringWrapper: u32 = 1 << 9;
    pub const kJSArray: u32 = 1 << 10;
    pub const kJSFunction: u32 = 1 << 11;
    pub const kOtherCallable: u32 = 1 << 12;
    pub const kJSDataView: u32 = 1 << 13;
    pub const kJSGeneratorObject: u32 = 1 << 14;
    pub const kOtherHeapObject: u32 = 1 << 15;
    pub const kOtherJSReceiver: u32 = 1 << 16;
    pub const kBigInt: u32 = 1 << 17;
    pub const kUnknown: u32 = 0x3ffff;
    pub const kNone: u32 = 0;
    pub const kCallable: u32 = kJSFunction | kOtherCallable;
    pub const kNullOrUndefined: u32 = kNull | kUndefined;
    pub const kOddball: u32 = kNullOrUndefined | kBoolean;
    pub const kNumber: u32 = kSmi | kHeapNumber;
    pub const kNumeric: u32 = kNumber | kBigInt;
    pub const kNumberOrBoolean: u32 = kNumber | kBoolean;
    pub const kNumberOrUndefined: u32 = kNumber | kUndefined;
    pub const kNumberOrOddball: u32 = kNumber | kOddball;
    pub const kString: u32 = kInternalizedString | kOtherString;
    pub const kStringOrStringWrapper: u32 = kString | kStringWrapper;
    pub const kStringOrOddball: u32 = kString | kOddball;
    pub const kName: u32 = kString | kSymbol;
    pub const kJSPrimitive: u32 = kNumber | kString | kBoolean | kNullOrUndefined | kSymbol | kBigInt;
    pub const kJSReceiver: u32 =
        kJSArray | kCallable | kStringWrapper | kJSDataView | kJSGeneratorObject | kOtherJSReceiver;
    pub const kJSReceiverOrNull: u32 = kJSReceiver | kNull;
    pub const kJSReceiverOrNullOrUndefined: u32 = kJSReceiver | kNullOrUndefined;
    pub const kNotUndetectable: u32 = kNumeric | kName | kBoolean;
    pub const kAnyHeapObject: u32 = kUnknown - kSmi;
}

/// Some leaf node types only exist to complement other leaf node types in a
/// combined type. We never expect to see these as standalone types.
#[inline]
pub unsafe fn NodeTypeIsNeverStandalone(type_: NodeType) -> bool {
    match type_ {
        // "Other" string types should be considered internal and never appear as
        // standalone leaf types.
        node_type::kOtherCallable | node_type::kOtherString => true,
        _ => false,
    }
}

#[inline]
pub unsafe fn EmptyNodeType() -> NodeType { 0 }

pub type NodeTypeIsVariant = i32;
pub mod node_type_is_variant {
    pub const kDefault: i32 = 0;
    /// Allows the lhs of `NodeTypeIs` to be kNone, in which case the result is
    /// always true. Usually this is unexpected and caused by dead code.
    pub const kAllowNone: i32 = 1;
}

#[inline]
pub unsafe fn IntersectType(left: NodeType, right: NodeType) -> NodeType { left & right }

#[inline]
pub unsafe fn UnionType(left: NodeType, right: NodeType) -> NodeType { left | right }

/// TODO(jgruber): Switch the default value back to kDefault once
/// BranchResult/BuildBranchIfFoo can signal an Abort.
#[inline]
pub unsafe fn NodeTypeIs(type_: NodeType, to_check: NodeType, variant: NodeTypeIsVariant) -> bool {
    let right = to_check;
    (type_ & !right) == 0
}

/// TODO(dmercadier): similarly to NodeTypeIs, try to disallow kNone here because
/// it can lead to confusing results.
#[inline]
pub unsafe fn NodeTypeCanBe(type_: NodeType, to_check: NodeType) -> bool {
    let right = to_check;
    (type_ & right) != 0
}

#[inline]
pub unsafe fn NodeTypeCanBeForPrinting(type_: NodeType, to_check: NodeType) -> bool {
    // Like NodeTypeCanBe, but without the DCHECKs, since non-standalone types can
    // be part of larger types and we still need to print them individually, which
    // will trigger the DCHECKs of NodeTypeCanBe.
    let right = to_check;
    (type_ & right) != 0
}

#[inline]
pub unsafe fn IsEmptyNodeType(type_: NodeType) -> bool {
    // No bits are set.
    type_ == 0
}

#[inline]
pub unsafe fn NodeTypeIsSmi(type_: NodeType, variant: NodeTypeIsVariant) -> bool {
    NodeTypeIs(type_, node_type::kSmi, variant)
}

#[inline]
pub unsafe fn NodeTypeMayBeNullOrUndefined(type_: NodeType) -> bool { (type_ & node_type::kNullOrUndefined) != 0 }
