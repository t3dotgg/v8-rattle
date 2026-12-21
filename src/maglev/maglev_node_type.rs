// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-node-type.cc, src/maglev/maglev-node-type.h

use crate::instance_types;
use crate::lib::ostream::{ostream, print_str};
use crate::src::base::logging::unreachable;
use crate::src::compiler::heap_refs::{HoleType, MapRef, ObjectRef};
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::operator::OpShl;
use crate::src::copies::base::bits::{clear_lsb, count_trailing_zeros_non_zero_u32};
use rt::{Place as _, Ptr, Text as _};

pub type NodeType = u32;
pub mod node_type {
    pub const SMI: u32 = 1 << 0;
    pub const HEAP_NUMBER: u32 = 1 << 1;
    pub const NULL: u32 = 1 << 2;
    pub const UNDEFINED: u32 = 1 << 3;
    pub const BOOLEAN: u32 = 1 << 4;
    pub const SYMBOL: u32 = 1 << 5;
    pub const INTERNALIZED_STRING: u32 = 1 << 6;
    pub const OTHER_STRING: u32 = 1 << 7;
    pub const CONTEXT: u32 = 1 << 8;
    pub const STRING_WRAPPER: u32 = 1 << 9;
    pub const JS_ARRAY: u32 = 1 << 10;
    pub const JS_FUNCTION: u32 = 1 << 11;
    pub const OTHER_CALLABLE: u32 = 1 << 12;
    pub const JS_DATA_VIEW: u32 = 1 << 13;
    pub const JS_GENERATOR_OBJECT: u32 = 1 << 14;
    pub const OTHER_HEAP_OBJECT: u32 = 1 << 15;
    pub const OTHER_JS_RECEIVER: u32 = 1 << 16;
    pub const BIGINT: u32 = 1 << 17;
    pub const UNKNOWN: u32 = 0x3ffff;
    pub const NONE: u32 = 0;
    pub const CALLABLE: u32 = JS_FUNCTION | OTHER_CALLABLE;
    pub const NULL_OR_UNDEFINED: u32 = NULL | UNDEFINED;
    pub const ODDBALL: u32 = NULL_OR_UNDEFINED | BOOLEAN;
    pub const NUMBER: u32 = SMI | HEAP_NUMBER;
    pub const NUMERIC: u32 = NUMBER | BIGINT;
    pub const NUMBER_OR_BOOLEAN: u32 = NUMBER | BOOLEAN;
    pub const NUMBER_OR_UNDEFINED: u32 = NUMBER | UNDEFINED;
    pub const NUMBER_OR_ODDBALL: u32 = NUMBER | ODDBALL;
    pub const STRING: u32 = INTERNALIZED_STRING | OTHER_STRING;
    pub const STRING_OR_STRING_WRAPPER: u32 = STRING | STRING_WRAPPER;
    pub const STRING_OR_ODDBALL: u32 = STRING | ODDBALL;
    pub const NAME: u32 = STRING | SYMBOL;
    pub const JS_PRIMITIVE: u32 = NUMBER | STRING | BOOLEAN | NULL_OR_UNDEFINED | SYMBOL | BIGINT;
    pub const JS_RECEIVER: u32 =
        JS_ARRAY | CALLABLE | STRING_WRAPPER | JS_DATA_VIEW | JS_GENERATOR_OBJECT | OTHER_JS_RECEIVER;
    pub const JS_RECEIVER_OR_NULL: u32 = JS_RECEIVER | NULL;
    pub const JS_RECEIVER_OR_NULL_OR_UNDEFINED: u32 = JS_RECEIVER | NULL_OR_UNDEFINED;
    pub const NOT_UNDETECTABLE: u32 = NUMERIC | NAME | BOOLEAN;
    pub const ANY_HEAP_OBJECT: u32 = UNKNOWN - SMI;
}

/// Some leaf node types only exist to complement other leaf node types in a
/// combined type. We never expect to see these as standalone types.
#[inline]
pub unsafe fn node_type_is_never_standalone(type_: NodeType) -> bool {
    match type_ {
        // "Other" string types should be considered internal and never appear as
        // standalone leaf types.
        node_type::OTHER_CALLABLE | node_type::OTHER_STRING => true,
        _ => false,
    }
}

#[inline]
pub unsafe fn empty_node_type() -> NodeType { 0 }

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NodeTypeIsVariant {
    Default,
    /// Allows the lhs of `node_type_is` to be kNone, in which case the result is
    /// always true. Usually this is unexpected and caused by dead code.
    AllowNone,
}

#[inline]
// DCHECK(!node_type_is_never_standalone(left));
// DCHECK(!node_type_is_never_standalone(right));
pub unsafe fn intersect_type(left: NodeType, right: NodeType) -> NodeType { left & right }

#[inline]
// DCHECK(!node_type_is_never_standalone(left));
// DCHECK(!node_type_is_never_standalone(right));
pub unsafe fn union_type(left: NodeType, right: NodeType) -> NodeType { left | right }

/// TODO(jgruber): Switch the default value back to kDefault once
/// BranchResult/BuildBranchIfFoo can signal an Abort.
#[inline]
pub unsafe fn node_type_is(type_: NodeType, to_check: NodeType, variant: NodeTypeIsVariant) -> bool {
    rt::dcheck!(!node_type_is_never_standalone(type_));
    rt::dcheck!(!node_type_is_never_standalone(to_check));
    let right = to_check;
    (type_ & !right) == 0
}

/// TODO(dmercadier): similarly to node_type_is, try to disallow kNone here because
/// it can lead to confusing results.
#[inline]
pub unsafe fn node_type_can_be(type_: NodeType, to_check: NodeType) -> bool {
    rt::dcheck!(!node_type_is_never_standalone(type_));
    rt::dcheck!(!node_type_is_never_standalone(to_check));
    let right = to_check;
    (type_ & right) != 0
}

#[inline]
pub unsafe fn node_type_can_be_for_printing(type_: NodeType, to_check: NodeType) -> bool {
    // Like node_type_can_be, but without the DCHECKs, since non-standalone types can
    // be part of larger types and we still need to print them individually, which
    // will trigger the DCHECKs of node_type_can_be.
    let right = to_check;
    (type_ & right) != 0
}

#[inline]
pub unsafe fn is_empty_node_type(type_: NodeType) -> bool {
    // No bits are set.
    type_ == 0
}

#[inline]
pub unsafe fn node_type_is_smi(type_: NodeType, variant: NodeTypeIsVariant) -> bool {
    node_type_is(type_, node_type::SMI, variant)
}

#[inline]
pub unsafe fn node_type_may_be_null_or_undefined(type_: NodeType) -> bool {
    (type_ & node_type::NULL_OR_UNDEFINED) != 0
}

pub unsafe fn static_type_for_map(map: MapRef, broker: Ptr<JSHeapBroker>) -> NodeType {
    if map.is_heap_number_map() {
        return node_type::HEAP_NUMBER;
    }
    // The box of a double field in an object literal. It becomes a HeapNumber
    // when the field gets its value, and a type has to hold as long as an object
    // lives.
    if map.equals(broker.uninitialized_heap_number_map().base.base) {
        return node_type::ANY_HEAP_OBJECT;
    }
    if map.is_string_map() {
        if map.is_internalized_string_map() {
            return node_type::INTERNALIZED_STRING;
        }
        return node_type::STRING;
    }
    if map.is_string_wrapper_map() {
        return node_type::STRING_WRAPPER;
    }
    if map.is_symbol_map() {
        return node_type::SYMBOL;
    }
    if map.is_bigint_map() {
        return node_type::BIGINT;
    }
    if map.is_boolean_map(broker) {
        return node_type::BOOLEAN;
    }
    if map.is_null_map(broker) {
        return node_type::NULL;
    }
    if map.is_undefined_map(broker) {
        return node_type::UNDEFINED;
    }
    rt::dcheck!(!map.is_oddball_map());
    if map.is_context_map() {
        return node_type::CONTEXT;
    }
    if map.is_js_array_map() {
        return node_type::JS_ARRAY;
    }
    if map.is_js_function_map() {
        return node_type::JS_FUNCTION;
    }
    if map.is_callable() {
        return node_type::CALLABLE;
    }
    if map.is_js_data_view_map() {
        return node_type::JS_DATA_VIEW;
    }
    if map.instance_type() == instance_types::JS_GENERATOR_OBJECT_TYPE {
        return node_type::JS_GENERATOR_OBJECT;
    }
    if map.is_js_receiver_map() {
        // JSReceiver but not any of the above.
        return node_type::OTHER_JS_RECEIVER;
    }
    node_type::OTHER_HEAP_OBJECT
}

pub unsafe fn static_type_for_constant(broker: Ptr<JSHeapBroker>, ref_: ObjectRef) -> NodeType {
    if ref_.is_smi() {
        return node_type::SMI;
    }
    if !matches!(ref_.hole_type(), HoleType::None) {
        return node_type::OTHER_HEAP_OBJECT;
    }
    let type_ = static_type_for_map(ref_.as_heap_object().map(broker), broker);
    rt::dcheck!(!is_empty_node_type(type_));
    type_
}

pub unsafe fn is_instance_of_leaf_node_type(map: MapRef, type_: NodeType, broker: Ptr<JSHeapBroker>) -> bool {
    match type_ {
        node_type::SMI => false,
        node_type::HEAP_NUMBER => map.is_heap_number_map(),
        node_type::NULL => map.is_null_map(broker),
        node_type::UNDEFINED => map.is_undefined_map(broker),
        node_type::BOOLEAN => map.is_boolean_map(broker),
        node_type::SYMBOL => map.is_symbol_map(),
        node_type::BIGINT => map.is_bigint_map(),
        node_type::INTERNALIZED_STRING => map.is_internalized_string_map(),
        node_type::OTHER_STRING => {
            // This doesn't exclude other string leaf types, which means one should
            // never test for this node type alone.
            map.is_string_map()
        }
        node_type::STRING_WRAPPER => map.is_string_wrapper_map(),
        node_type::CONTEXT => map.is_context_map(),
        node_type::JS_ARRAY => map.is_js_array_map(),
        node_type::JS_FUNCTION => map.is_js_function_map(),
        node_type::CALLABLE => map.is_callable(),
        node_type::OTHER_CALLABLE => map.is_callable() && !map.is_js_function_map(),
        node_type::JS_DATA_VIEW => map.is_js_data_view_map(),
        node_type::JS_GENERATOR_OBJECT => map.instance_type() == instance_types::JS_GENERATOR_OBJECT_TYPE,
        node_type::OTHER_JS_RECEIVER => {
            map.is_js_receiver_map()
                && !map.is_js_array_map()
                && !map.is_callable()
                && !map.is_string_wrapper_map()
                && !map.is_js_data_view_map()
                && map.instance_type() != instance_types::JS_GENERATOR_OBJECT_TYPE
        }
        node_type::OTHER_HEAP_OBJECT => {
            !map.is_heap_number_map()
                && !map.is_oddball_map()
                && !map.is_context_map()
                && !map.is_symbol_map()
                && !map.is_string_map()
                && !map.is_js_receiver_map()
                && !map.is_bigint_map()
        }
        _ => unreachable!(),
    }
}

pub unsafe fn is_instance_of_node_type(map: MapRef, type_: NodeType, broker: Ptr<JSHeapBroker>) -> bool {
    rt::dcheck!(!node_type_is_never_standalone(type_));
    // Early return for any heap object.
    if node_type_is(node_type::ANY_HEAP_OBJECT, type_, NodeTypeIsVariant::AllowNone) {
        // Unknown types will be handled here too.
        return true;
    }
    // Iterate over each leaf type bit in the type bitmask, and check if the map
    // matches it.
    let mut type_bits = type_;
    while type_bits != 0 {
        let current_bit = 1i32.wrapping_shl(count_trailing_zeros_non_zero_u32(type_bits)) as u32;
        let leaf_type = current_bit;
        if is_instance_of_leaf_node_type(map, leaf_type, broker) {
            return true;
        }
        type_bits = clear_lsb(type_bits) as u32;
    }
    false
}

pub unsafe fn print_node_type(out: Ptr<ostream>, type_: Ptr<NodeType>) -> Ptr<ostream> {
    if is_empty_node_type(*type_) {
        print_str(out, c"Empty".p());
        return out;
    }
    match *type_ {
        node_type::SMI => {
            print_str(out, c"Smi".p());
        }
        node_type::HEAP_NUMBER => {
            print_str(out, c"HeapNumber".p());
        }
        node_type::NULL => {
            print_str(out, c"Null".p());
        }
        node_type::UNDEFINED => {
            print_str(out, c"Undefined".p());
        }
        node_type::BOOLEAN => {
            print_str(out, c"Boolean".p());
        }
        node_type::SYMBOL => {
            print_str(out, c"Symbol".p());
        }
        node_type::INTERNALIZED_STRING => {
            print_str(out, c"InternalizedString".p());
        }
        node_type::OTHER_STRING => {
            print_str(out, c"OtherString".p());
        }
        node_type::CONTEXT => {
            print_str(out, c"Context".p());
        }
        node_type::STRING_WRAPPER => {
            print_str(out, c"StringWrapper".p());
        }
        node_type::JS_ARRAY => {
            print_str(out, c"JSArray".p());
        }
        node_type::JS_FUNCTION => {
            print_str(out, c"JSFunction".p());
        }
        node_type::OTHER_CALLABLE => {
            print_str(out, c"OtherCallable".p());
        }
        node_type::JS_DATA_VIEW => {
            print_str(out, c"JSDataView".p());
        }
        node_type::JS_GENERATOR_OBJECT => {
            print_str(out, c"JSGeneratorObject".p());
        }
        node_type::OTHER_HEAP_OBJECT => {
            print_str(out, c"OtherHeapObject".p());
        }
        node_type::OTHER_JS_RECEIVER => {
            print_str(out, c"OtherJSReceiver".p());
        }
        node_type::BIGINT => {
            print_str(out, c"BigInt".p());
        }
        node_type::UNKNOWN => {
            print_str(out, c"Unknown".p());
        }
        node_type::NONE => {
            print_str(out, c"None".p());
        }
        node_type::CALLABLE => {
            print_str(out, c"Callable".p());
        }
        node_type::NULL_OR_UNDEFINED => {
            print_str(out, c"NullOrUndefined".p());
        }
        node_type::ODDBALL => {
            print_str(out, c"Oddball".p());
        }
        node_type::NUMBER => {
            print_str(out, c"Number".p());
        }
        node_type::NUMERIC => {
            print_str(out, c"Numeric".p());
        }
        node_type::NUMBER_OR_BOOLEAN => {
            print_str(out, c"NumberOrBoolean".p());
        }
        node_type::NUMBER_OR_UNDEFINED => {
            print_str(out, c"NumberOrUndefined".p());
        }
        node_type::NUMBER_OR_ODDBALL => {
            print_str(out, c"NumberOrOddball".p());
        }
        node_type::STRING => {
            print_str(out, c"String".p());
        }
        node_type::STRING_OR_STRING_WRAPPER => {
            print_str(out, c"StringOrStringWrapper".p());
        }
        node_type::STRING_OR_ODDBALL => {
            print_str(out, c"StringOrOddball".p());
        }
        node_type::NAME => {
            print_str(out, c"Name".p());
        }
        node_type::JS_PRIMITIVE => {
            print_str(out, c"JSPrimitive".p());
        }
        node_type::JS_RECEIVER => {
            print_str(out, c"JSReceiver".p());
        }
        node_type::JS_RECEIVER_OR_NULL => {
            print_str(out, c"JSReceiverOrNull".p());
        }
        node_type::JS_RECEIVER_OR_NULL_OR_UNDEFINED => {
            print_str(out, c"JSReceiverOrNullOrUndefined".p());
        }
        node_type::NOT_UNDETECTABLE => {
            print_str(out, c"NotUndetectable".p());
        }
        node_type::ANY_HEAP_OBJECT => {
            print_str(out, c"AnyHeapObject".p());
        }
        _ => {
            if node_type_can_be_for_printing(*type_, node_type::SMI) {
                print_str(out, c"Smi|".p());
            }
            if node_type_can_be_for_printing(*type_, node_type::HEAP_NUMBER) {
                print_str(out, c"HeapNumber|".p());
            }
            if node_type_can_be_for_printing(*type_, node_type::NULL) {
                print_str(out, c"Null|".p());
            }
            if node_type_can_be_for_printing(*type_, node_type::UNDEFINED) {
                print_str(out, c"Undefined|".p());
            }
            if node_type_can_be_for_printing(*type_, node_type::BOOLEAN) {
                print_str(out, c"Boolean|".p());
            }
            if node_type_can_be_for_printing(*type_, node_type::SYMBOL) {
                print_str(out, c"Symbol|".p());
            }
            if node_type_can_be_for_printing(*type_, node_type::INTERNALIZED_STRING) {
                print_str(out, c"InternalizedString|".p());
            }
            if node_type_can_be_for_printing(*type_, node_type::OTHER_STRING) {
                print_str(out, c"OtherString|".p());
            }
            if node_type_can_be_for_printing(*type_, node_type::CONTEXT) {
                print_str(out, c"Context|".p());
            }
            if node_type_can_be_for_printing(*type_, node_type::STRING_WRAPPER) {
                print_str(out, c"StringWrapper|".p());
            }
            if node_type_can_be_for_printing(*type_, node_type::JS_ARRAY) {
                print_str(out, c"JSArray|".p());
            }
            if node_type_can_be_for_printing(*type_, node_type::JS_FUNCTION) {
                print_str(out, c"JSFunction|".p());
            }
            if node_type_can_be_for_printing(*type_, node_type::OTHER_CALLABLE) {
                print_str(out, c"OtherCallable|".p());
            }
            if node_type_can_be_for_printing(*type_, node_type::JS_DATA_VIEW) {
                print_str(out, c"JSDataView|".p());
            }
            if node_type_can_be_for_printing(*type_, node_type::JS_GENERATOR_OBJECT) {
                print_str(out, c"JSGeneratorObject|".p());
            }
            if node_type_can_be_for_printing(*type_, node_type::OTHER_HEAP_OBJECT) {
                print_str(out, c"OtherHeapObject|".p());
            }
            if node_type_can_be_for_printing(*type_, node_type::OTHER_JS_RECEIVER) {
                print_str(out, c"OtherJSReceiver|".p());
            }
            if node_type_can_be_for_printing(*type_, node_type::BIGINT) {
                print_str(out, c"BigInt|".p());
            }
        }
    }
    out
}

rt::forward!(Ptr<ostream> as OpShl<Ptr<NodeType>>: op_shl(out: Self, type_: Ptr<NodeType>) -> Self = print_node_type);
