// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/layout-loader.cc

use crate::copies::lib::istream::basic_istream;
use crate::experimental::redline::commands::minimize_command;
use crate::lib::map;
use crate::lib::algorithm::{UnwrapIterImplStringPtrWrapIter_2, none_of_wrap_iter, sort};
use crate::lib::ctype::isalnum;
use crate::lib::fstream::basic_ifstream;
use crate::lib::initializer_list::initializer_list;
use crate::lib::ios::{basic_ios, ios_base};
use crate::lib::iterator::{__wrap_iter, istreambuf_iterator};
use crate::lib::map::{
    MapBitFieldStructDeclaration, MapClassType, MapJsonObject, MapJsonValue, MapSourceId, MapSourcePosition,
    MapStringBasicStringString, MapStringMapSourcePosition, __map_const_iterator, __map_iterator,
    eq_tree_const_iterator, ne, ne_tree_const_iterator,
};
use crate::lib::memory::{
    UniquePtrStringValueTypeTreeNodeBitFieldStructDeclaration, UniquePtrStringValueTypeTreeNodeJsonObject,
    UniquePtrStringValueTypeTreeNodeSourceId, UniquePtrStringValueTypeTreeNodeStringBasicString,
    UniquePtrStringValueTypeTreeNodeStringMapSourcePosition, allocator,
};
use crate::lib::optional::{
    NULLOPT, OptionalMoveBaseTorqueMessage, OptionalStorageBaseClassFieldIndexInfo, OptionalStorageBaseTorqueMessage,
    OptionalStringBasicString, optional, optional_2,
};
use crate::lib::ostream::{basic_ostream, print_str, print_string};
use crate::lib::sstream::basic_stringstream;
use crate::lib::stdlib::atoi;
use crate::lib::string::{
    CharTraitsI8, add_move, add_move_move, add_move_str, add_str_move, add_str_string, basic_string, eq, eq_str,
};
use crate::lib::string_view::basic_string_view;
use crate::lib::tree::{
    TreeConstIteratorStringValueTypeJsonObject, TreeConstIteratorStringValueTypeJsonValue,
    TreeIteratorBitFieldStructDeclaration, TreeIteratorClassType, TreeIteratorJsonObject, TreeIteratorSourceIdString,
    TreeIteratorSourcePosition, TreeIteratorStringBasicStringConst, TreeIteratorStringMapSourcePosition, __tree_node,
};
use crate::lib::tuple::{TupleStringBasicStringUsize, get_move};
use crate::lib::utility::{
    PairStringBasicStringConstBitFieldStructDeclaration, PairStringBasicStringConstClassType,
    PairStringBasicStringConstJsonObject, PairStringBasicStringConstJsonValue, PairStringBasicStringConstSourceId,
    PairStringBasicStringConstSourcePosition, PairStringBasicStringConstStringMapSourcePosition,
    PairStringValueTypeTreeIteratorMapIteratorJsonObject, PairStringValueTypeTreeIteratorMapIteratorString,
};
use crate::lib::vector::{
    VectorBitField, VectorBitFieldDeclaration, VectorClassFieldExpression, VectorClassType,
    VectorConditionalAnnotation, VectorDeclarationPtrAllocator, VectorExpressionPtrAllocator_2, VectorField,
    VectorJsonObject, VectorJsonValue_2, VectorSourcePositionAllocator, VectorStringAllocator, VectorTypeExpression,
};
use crate::opaque::{
    ValueTypeBitFieldStructDeclaration, ValueTypeClassType, ValueTypeJsonObject, ValueTypeJsonValue, ValueTypeSourceId,
    ValueTypeSourcePosition, ValueTypeStringMapSourcePosition,
};
use crate::src::base::contextual::{ContextualVariable, ContextualVariableScope};
use crate::src::base::flags::{Flags, bitand_4};
use crate::src::numbers::integer_literal::IntegerLiteral;
use crate::src::torque::ast::{
    Ast, AstNode, BasicTypeExpression, BitFieldDeclaration, BitFieldStructDeclaration, CallExpression,
    ClassDeclaration, ClassFieldExpression, ClassFieldIndexInfo, ConditionalExpression, CurrentAst, Declaration,
    Expression, FieldAccessExpression, Identifier, IdentifierExpression, IntegerLiteralExpression,
    NameAndTypeExpression, NamespaceDeclaration, TypeExpression, UnionTypeExpression, make_node, make_node_identifier,
    make_node_identifier_str, make_node_identifier_string, make_node_integer_literal_expression,
    make_node_union_type_expression_type_expression_type_expression,
};
use crate::src::torque::constants::{ClassFlag, FieldSynchronization};
use crate::src::torque::copies::lib::string_view;
use crate::src::torque::copies::lib::ostream::print_string_view;
use crate::src::torque::global_context::TargetArchitecture;
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::ls::json_parser::{JsonParserResult, parse_json};
use crate::src::torque::source_positions::{CurrentSourcePosition, LineAndColumn, SourceFileMap, SourceId, SourcePosition};
use crate::src::torque::torque_parser::{parse_torque_expression, parse_torque_type_expression};
use crate::src::torque::type_oracle::TypeOracle;
use crate::src::torque::types::{AggregateType, BitField, BitFieldStructType, ClassType, Field, Type, TypeBase, TypeVtable};
use crate::src::torque::utils::{
    MessageBuilder, ResidueClass, TorqueMessage, camelify_string, error_2, error_3, error_4, error_i8_2, error_i8_3,
    error_i8_6, error_ref, error_string, error_string_view, error_usize, report_error, report_error_2, report_error_3,
    report_error_4, report_error_i8_2, report_error_i8_4, report_error_i8_5, report_error_string, report_error_usize,
    snakeify_string,
};
use crate::third_party::libc__::src::src::string::{to_string, to_string_isize, to_string_usize};
use rt::offset_of;

pub const SUPPORTED_SCHEMA_VERSION: i32 = 1;

pub static SUPPORTED_SCHEMA_VERSION_STATIC: rt::Const<i32> = rt::Const::new(SUPPORTED_SCHEMA_VERSION);

pub unsafe fn lookup(object: *const MapJsonValue, key: *const basic_string<i8>) -> *const JsonValue {
    let it: __map_const_iterator<TreeConstIteratorStringValueTypeJsonValue> =
        MapJsonValue::find_const_string(object, key);
    if eq_tree_const_iterator::<
        basic_string<i8>,
        JsonValue,
        __tree_node<ValueTypeJsonValue, PairStringBasicStringConstJsonValue>,
    >(it, MapJsonValue::end_const(object))
    {
        std::ptr::null::<JsonValue>()
    } else {
        &raw const (*__map_const_iterator::<TreeConstIteratorStringValueTypeJsonValue>::arrow(&raw const it)).second
    }
}

/// A malformed layout JSON aborts compilation instead of diagnosing one class.
pub unsafe fn require(
    object: *const MapJsonValue,
    key: *const basic_string<i8>,
    context: *const basic_string<i8>,
) -> *const JsonValue {
    let value: *const JsonValue = lookup(object, key);
    if value.is_null() {
        {
            report_error_i8_2::<
                14,
                *const basic_string<i8>,
                16,
                *const basic_string<i8>,
                2,
                *const basic_string<i8>,
                *const basic_string<i8>,
            >(
                rt::literal(b"layout JSON: \0"), context, rt::literal(b": missing key \"\0"), key, rt::literal(b"\"\0")
            );
            return rt::nothing();
        };
    }
    value
}

pub unsafe fn require_size(
    object: *const MapJsonValue,
    key: *const basic_string<i8>,
    context: *const basic_string<i8>,
) -> usize {
    let value: *const JsonValue = rt::ok!(require(object, key, context));
    // JSON numbers above 2^53 are not exact. Casting a value outside size_t's
    // range is undefined, including in 32-bit Torque builds.
    let bound: f64 = 9007199254740992.0;
    if !JsonValue::is_number(value)
        || JsonValue::to_number(value) < 0.0
        || JsonValue::to_number(value) > bound
        || JsonValue::to_number(value) != rt::math::trunc(JsonValue::to_number(value))
    {
        {
            report_error_i8_2::<
                14,
                *const basic_string<i8>,
                8,
                *const basic_string<i8>,
                32,
                *const basic_string<i8>,
                *const basic_string<i8>,
            >(
                rt::literal(b"layout JSON: \0"),
                context,
                rt::literal(b": key \"\0"),
                key,
                rt::literal(b"\" is not a non-negative integer\0"),
            );
            return rt::nothing();
        };
    }
    rt::f64_to_usize(JsonValue::to_number(value))
}

pub unsafe fn require_string(
    object: *const MapJsonValue,
    key: *const basic_string<i8>,
    context: *const basic_string<i8>,
) -> *const basic_string<i8> {
    let value: *const JsonValue = rt::ok!(require(object, key, context));
    if !JsonValue::is_string(value) {
        {
            report_error_i8_2::<
                14,
                *const basic_string<i8>,
                8,
                *const basic_string<i8>,
                18,
                *const basic_string<i8>,
                *const basic_string<i8>,
            >(
                rt::literal(b"layout JSON: \0"),
                context,
                rt::literal(b": key \"\0"),
                key,
                rt::literal(b"\" is not a string\0"),
            );
            return rt::nothing();
        };
    }
    JsonValue::to_string(value)
}

pub unsafe fn torque_class_name_from_cpp_name(
    ret: *mut basic_string<i8>,
    cpp_name: *const basic_string<i8>,
    context: *const basic_string<i8>,
) {
    let separator: usize = <basic_string<i8>>::rfind_str(cpp_name, c"::".as_ptr(), usize::MAX);
    if separator == usize::MAX || separator.wrapping_add(2) == <basic_string<i8>>::size(cpp_name) {
        {
            report_error_i8_2::<
                14,
                *const basic_string<i8>,
                19,
                *const basic_string<i8>,
                25,
                *const basic_string<i8>,
                *const basic_string<i8>,
            >(
                rt::literal(b"layout JSON: \0"),
                context,
                rt::literal(b": C++ class name \"\0"),
                cpp_name,
                rt::literal(b"\" is not fully qualified\0"),
            );
            return rt::nothing();
        };
    }
    <basic_string<i8>>::substr(ret, cpp_name, separator.wrapping_add(2), usize::MAX);
}

/// Torque has no nested types: the C++ type Foo::bar is FooBar in Torque.
pub unsafe fn torque_name_from_class_scoped_name(ret: *mut basic_string<i8>, name: *mut basic_string<i8>) {
    let mut pos: usize = 0;
    while {
        pos = <basic_string<i8>>::find_str(name, c"::".as_ptr(), 0);
        pos
    } != usize::MAX
    {
        <basic_string<i8>>::erase_usize(name, pos, 2);
    }
    <basic_string<i8>>::construct_move(ret, name);
}

pub unsafe fn torque_bit_field_struct_name(
    ret: *mut basic_string<i8>,
    storage: *const MapJsonValue,
    context: *const basic_string<i8>,
) {
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        torque_name_from_class_scoped_name(ret, {
            <basic_string<i8>>::construct_copy(
                t_2.p(),
                rt::ok!(require_string(
                    storage,
                    {
                        <basic_string<i8>>::construct_with_s(t.p(), c"name".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                    context
                )),
            );
            t_2.live()
        });
    }
}

/// Map primitive C++ types to their Torque representation. Torque already knows
/// all other class, struct, and namespace-scope alias names.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrimitiveTypeName {
    pub cpp: *const i8,
    pub torque: *const i8,
}

pub static PRIMITIVE_TYPE_NAMES: rt::Const<[PrimitiveTypeName; 15]> = rt::Const::new([
    PrimitiveTypeName { cpp: c"double".as_ptr(), torque: c"float64".as_ptr() },
    PrimitiveTypeName { cpp: c"float".as_ptr(), torque: c"float32".as_ptr() },
    PrimitiveTypeName { cpp: c"intptr_t".as_ptr(), torque: c"intptr".as_ptr() },
    PrimitiveTypeName { cpp: c"ptrdiff_t".as_ptr(), torque: c"intptr".as_ptr() },
    PrimitiveTypeName { cpp: c"uintptr_t".as_ptr(), torque: c"uintptr".as_ptr() },
    PrimitiveTypeName { cpp: c"size_t".as_ptr(), torque: c"uintptr".as_ptr() },
    PrimitiveTypeName { cpp: c"int8_t".as_ptr(), torque: c"int8".as_ptr() },
    PrimitiveTypeName { cpp: c"uint8_t".as_ptr(), torque: c"uint8".as_ptr() },
    PrimitiveTypeName { cpp: c"int16_t".as_ptr(), torque: c"int16".as_ptr() },
    PrimitiveTypeName { cpp: c"uint16_t".as_ptr(), torque: c"uint16".as_ptr() },
    PrimitiveTypeName { cpp: c"int32_t".as_ptr(), torque: c"int32".as_ptr() },
    PrimitiveTypeName { cpp: c"uint32_t".as_ptr(), torque: c"uint32".as_ptr() },
    PrimitiveTypeName { cpp: c"int64_t".as_ptr(), torque: c"int64".as_ptr() },
    PrimitiveTypeName { cpp: c"uint64_t".as_ptr(), torque: c"uint64".as_ptr() },
    PrimitiveTypeName { cpp: c"Address".as_ptr(), torque: c"RawPtr".as_ptr() },
]);

/// Class templates the layout JSON may name a tagged slot by, mapped to the
/// Torque type of their instantiations. Torque has no generic class types, so
/// the mapping targets the common base class: every CppGCManaged<T> is a
/// CppGCManagedBase, and T is a C++ payload type rather than a heap object.
/// Must be kept in sync with _CLASS_TEMPLATE_ARGUMENTS in
/// tools/metagen/layout_extract.py; both sides error on an unknown name.
pub static CLASS_TEMPLATE_NAMES: rt::Const<[PrimitiveTypeName; 1]> =
    rt::Const::new([PrimitiveTypeName { cpp: c"CppGCManaged".as_ptr(), torque: c"CppGCManagedBase".as_ptr() }]);

/// Instantiations Torque refines past that base class, keyed by the
/// fully-qualified payload. An instantiation with no entry here falls back to
/// CLASS_TEMPLATE_NAMES.
pub static CLASS_TEMPLATE_INSTANTIATIONS: rt::Const<[PrimitiveTypeName; 2]> = rt::Const::new([
    PrimitiveTypeName {
        cpp: c"CppGCManaged<v8::internal::wasm::NativeModule>".as_ptr(),
        torque: c"ManagedWasmNativeModule".as_ptr(),
    },
    PrimitiveTypeName {
        cpp: c"CppGCManaged<v8::internal::BackingStore>".as_ptr(),
        torque: c"ManagedBackingStore".as_ptr(),
    },
]);

/// Tagged types the two languages agree on but spell differently. The Torque
/// spelling may be namespace-qualified.
///
/// JSCallable is the widest C++ approximation of Torque's Callable: C++ cannot
/// say "a JSProxy or JSObject with the callable bit set", so it names JSProxy
/// and JSObject outright. A slot typed JSCallable holds a Callable.
/// TODO(jgruber): Give C++ a precise Callable type (with the appropriate
/// subtyping and cast helpers) so this entry can go away.
///
/// IteratorRecord is nested in its owning class because the CSA struct already
/// claims v8::internal::IteratorRecord.
/// TODO(jgruber): Resolve the name clash with the CSA struct so the C++ and
/// Torque IteratorRecord can share a name and this entry can go away.
pub static TAGGED_TYPE_NAMES: rt::Const<[PrimitiveTypeName; 2]> = rt::Const::new([
    PrimitiveTypeName { cpp: c"JSCallable".as_ptr(), torque: c"Callable".as_ptr() },
    PrimitiveTypeName { cpp: c"IteratorRecord".as_ptr(), torque: c"iterator::IteratorRecord".as_ptr() },
]);

/// Convert a base::BitField alias name to a Torque field name.
///
/// Torque derives the C++ alias name from the Torque field name: camelify_string
/// plus "Bit" for a single bit and "Bits" for more (see
/// ImplementationVisitor::generate_bit_fields). The layout JSON records the C++
/// name, so reverse that conversion and check that converting back produces
/// the original C++ name (e.g. "IsJSObjectBit" fails this check).
pub unsafe fn torque_bit_field_name(
    ret: *mut basic_string<i8>,
    cpp_name: *const basic_string<i8>,
    mut num_bits: usize,
    context: *const basic_string<i8>,
) {
    rt::local!(suffix, basic_string<i8>);
    <basic_string<i8>>::construct_with_s(
        suffix,
        if num_bits == 1 { c"Bit".as_ptr() } else { c"Bits".as_ptr() },
        rt::zeroed!(allocator<i8>),
    );
    let _suffix = rt::guard(suffix);
    if <basic_string<i8>>::size(cpp_name) <= <basic_string<i8>>::size(suffix)
        || <basic_string<i8>>::compare_usize(
            cpp_name,
            <basic_string<i8>>::size(cpp_name).wrapping_sub(<basic_string<i8>>::size(suffix)),
            <basic_string<i8>>::size(suffix),
            suffix,
        ) != 0
    {
        {
            report_error_usize::<14, 14, basic_string<i8>, 6, 26, basic_string<i8>, 2>(
                rt::literal(b"layout JSON: \0"),
                context,
                rt::literal(b": bit field \"\0"),
                cpp_name,
                rt::literal(b"\" of \0"),
                &raw mut num_bits,
                rt::literal(b" bit(s) does not end in \"\0"),
                suffix,
                rt::literal(b"\"\0"),
            );
            return rt::nothing();
        };
    }
    {
        rt::temp!(t, basic_string<i8>);
        snakeify_string(ret, {
            <basic_string<i8>>::substr(
                t.p(),
                cpp_name,
                0,
                <basic_string<i8>>::size(cpp_name).wrapping_sub(<basic_string<i8>>::size(suffix)),
            );
            t.live()
        });
    }
    let _name = rt::guard(ret);
    if {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        !eq(
            {
                add_move(
                    t_2.p(),
                    {
                        camelify_string(t.p(), ret);
                        t.live()
                    },
                    suffix,
                );
                t_2.live()
            },
            cpp_name,
        )
    } {
        {
            rt::temp!(t, basic_string<i8>);
            {
                report_error_string(
                    rt::literal(b"layout JSON: \0"),
                    context,
                    rt::literal(b": bit field \"\0"),
                    cpp_name,
                    rt::literal(b"\" cannot be derived from a Torque field name; \"\0"),
                    ret,
                    rt::literal(b"\" would be written \"\0"),
                    {
                        camelify_string(t.p(), ret);
                        t.live()
                    },
                    suffix,
                    rt::literal(b"\"\0"),
                );
                return rt::nothing();
            }
        }
    }
    core::mem::forget(_name);
}

pub unsafe fn torque_type_name(ret: *mut basic_string<i8>, cpp_name: *const basic_string<i8>) {
    for entry in rt::each_in(PRIMITIVE_TYPE_NAMES.p()) {
        if eq_str(cpp_name, (*entry).cpp) {
            <basic_string<i8>>::construct_with_s(ret, (*entry).torque, rt::zeroed!(allocator<i8>));
            return;
        }
    }
    for entry in rt::each_in(CLASS_TEMPLATE_NAMES.p()) {
        if eq_str(cpp_name, (*entry).cpp) {
            <basic_string<i8>>::construct_with_s(ret, (*entry).torque, rt::zeroed!(allocator<i8>));
            return;
        }
    }
    for entry in rt::each_in(TAGGED_TYPE_NAMES.p()) {
        if eq_str(cpp_name, (*entry).cpp) {
            <basic_string<i8>>::construct_with_s(ret, (*entry).torque, rt::zeroed!(allocator<i8>));
            return;
        }
    }
    <basic_string<i8>>::construct_copy(ret, cpp_name);
}

/// Split a possibly namespace-qualified Torque type name into its qualification
/// and its identifier.
pub unsafe fn split_qualification(ret: *mut VectorStringAllocator, name: *mut basic_string<i8>) {
    *ret = VectorStringAllocator::new();
    let _namespaces = rt::guard(ret);
    let mut start: usize = 0;
    let mut sep: usize = <basic_string<i8>>::find_str(name, c"::".as_ptr(), 0);
    while sep != usize::MAX {
        {
            rt::temp!(t, basic_string<i8>);
            VectorStringAllocator::push_back_move_move_8(ret, {
                <basic_string<i8>>::substr(t.p(), name, start, sep.wrapping_sub(start));
                t.live()
            });
        }
        start = sep.wrapping_add(2);
        sep = <basic_string<i8>>::find_str(name, c"::".as_ptr(), start);
    }
    if !VectorStringAllocator::empty(ret) {
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::assign_move(name, {
                <basic_string<i8>>::substr(t.p(), name, start, usize::MAX);
                t.live()
            });
        }
    }
    core::mem::forget(_namespaces);
}

/// Metagen preserves V8_TQ_* annotations without interpreting them. Define their
/// syntax and valid locations here.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AnnotationOn {
    Field,
    Tail,
    Class,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnnotationSpec {
    pub name: *const i8,
    pub takes_argument: bool,
    pub on: AnnotationOn,
}

pub static ANNOTATIONS: rt::Const<[AnnotationSpec; 9]> = rt::Const::new([
    AnnotationSpec { name: c"V8_TQ_CONST".as_ptr(), takes_argument: false, on: AnnotationOn::Field },
    AnnotationSpec { name: c"V8_TQ_RELAXED".as_ptr(), takes_argument: false, on: AnnotationOn::Field },
    AnnotationSpec { name: c"V8_TQ_ACQ_REL".as_ptr(), takes_argument: false, on: AnnotationOn::Field },
    AnnotationSpec { name: c"V8_TQ_CUSTOM_WEAK".as_ptr(), takes_argument: false, on: AnnotationOn::Field },
    AnnotationSpec { name: c"V8_TQ_NAME".as_ptr(), takes_argument: true, on: AnnotationOn::Field },
    AnnotationSpec { name: c"V8_TQ_EXTENT_NAME".as_ptr(), takes_argument: true, on: AnnotationOn::Field },
    AnnotationSpec { name: c"V8_TQ_TYPE".as_ptr(), takes_argument: true, on: AnnotationOn::Field },
    AnnotationSpec { name: c"V8_TQ_TAIL_LENGTH".as_ptr(), takes_argument: true, on: AnnotationOn::Class },
    AnnotationSpec { name: c"V8_TQ_NO_TAIL".as_ptr(), takes_argument: false, on: AnnotationOn::Class },
]);

/// Tails accept field annotations except fixed-array extents.
pub unsafe fn annotation_allowed_on(spec_: AnnotationSpec, on: AnnotationOn) -> bool {
    if spec_.on == on {
        return true;
    }
    matches!(on, AnnotationOn::Tail)
        && matches!(spec_.on, AnnotationOn::Field)
        && !string_view::eq(
            basic_string_view::<i8, CharTraitsI8>::from_s_i8(spec_.name),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"V8_TQ_EXTENT_NAME".as_ptr(),
                __size: 17,
                _of: std::marker::PhantomData,
            },
        )
}

pub unsafe fn find_annotation(
    record: *const MapJsonValue,
    name: basic_string_view<i8, CharTraitsI8>,
    context: *const basic_string<i8>,
) -> *const MapJsonValue {
    let list: *const JsonValue = {
        rt::temp!(t, basic_string<i8>);
        lookup(record, {
            <basic_string<i8>>::construct_with_s(t.p(), c"annotations".as_ptr(), rt::zeroed!(allocator<i8>));
            t.live()
        })
    };
    if list.is_null() {
        return std::ptr::null::<MapJsonValue>();
    }
    if !JsonValue::is_array(list) {
        {
            report_error_i8_5::<14, *const basic_string<i8>, 32, *const basic_string<i8>>(
                rt::literal(b"layout JSON: \0"),
                context,
                rt::literal(b": \"annotations\" is not an array\0"),
            );
            return rt::nothing();
        };
    }
    let range: *const VectorJsonValue_2 = JsonValue::to_array(list);
    for entry in rt::each(VectorJsonValue_2::begin_const(range).__i, VectorJsonValue_2::end_const(range).__i) {
        if !JsonValue::is_object(entry) {
            {
                report_error_i8_5::<14, *const basic_string<i8>, 30, *const basic_string<i8>>(
                    rt::literal(b"layout JSON: \0"),
                    context,
                    rt::literal(b": annotation is not an object\0"),
                );
                return rt::nothing();
            };
        }
        let annotation: *const MapJsonValue = JsonValue::to_object(entry);
        if {
            rt::temp!(t, basic_string<i8>);
            string_view::eq(
                name,
                <basic_string<i8>>::to_string_view(rt::ok!(require_string(
                    annotation,
                    {
                        <basic_string<i8>>::construct_with_s(t.p(), c"name".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                    context
                ))),
            )
        } {
            return annotation;
        }
    }
    std::ptr::null::<MapJsonValue>()
}

pub unsafe fn has_annotation(
    record: *const MapJsonValue,
    name: basic_string_view<i8, CharTraitsI8>,
    context: *const basic_string<i8>,
) -> bool {
    !rt::ok!(find_annotation(record, name, context)).is_null()
}

pub unsafe fn annotation_argument(
    record: *const MapJsonValue,
    name: basic_string_view<i8, CharTraitsI8>,
    context: *const basic_string<i8>,
) -> *const basic_string<i8> {
    let annotation: *const MapJsonValue = rt::ok!(find_annotation(record, name, context));
    if annotation.is_null() {
        return std::ptr::null::<basic_string<i8>>();
    }
    {
        rt::temp!(t, basic_string<i8>);
        rt::ok!(require_string(
            annotation,
            {
                <basic_string<i8>>::construct_with_s(t.p(), c"arg".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            },
            context
        ))
    }
}

/// Reject unknown and misplaced annotations instead of silently dropping them.
pub unsafe fn validate_annotations(record: *const MapJsonValue, on: AnnotationOn, context: *const basic_string<i8>) {
    let list: *const JsonValue = {
        rt::temp!(t, basic_string<i8>);
        lookup(record, {
            <basic_string<i8>>::construct_with_s(t.p(), c"annotations".as_ptr(), rt::zeroed!(allocator<i8>));
            t.live()
        })
    };
    if list.is_null() {
        return;
    }
    if !JsonValue::is_array(list) {
        {
            report_error_i8_5::<14, *const basic_string<i8>, 32, *const basic_string<i8>>(
                rt::literal(b"layout JSON: \0"),
                context,
                rt::literal(b": \"annotations\" is not an array\0"),
            );
            return rt::nothing();
        };
    }
    let range: *const VectorJsonValue_2 = JsonValue::to_array(list);
    for entry in rt::each(VectorJsonValue_2::begin_const(range).__i, VectorJsonValue_2::end_const(range).__i) {
        if !JsonValue::is_object(entry) {
            {
                report_error_i8_5::<14, *const basic_string<i8>, 30, *const basic_string<i8>>(
                    rt::literal(b"layout JSON: \0"),
                    context,
                    rt::literal(b": annotation is not an object\0"),
                );
                return rt::nothing();
            };
        }
        let annotation: *const MapJsonValue = JsonValue::to_object(entry);
        let name: *const basic_string<i8> = {
            rt::temp!(t, basic_string<i8>);
            rt::ok!(require_string(
                annotation,
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"name".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                context
            ))
        };
        let mut spec_: *const AnnotationSpec = std::ptr::null::<AnnotationSpec>();
        for candidate in rt::each_in(ANNOTATIONS.p()) {
            if eq_str(name, (*candidate).name) {
                spec_ = candidate;
                break;
            }
        }
        if spec_.is_null() {
            {
                report_error_4::<14, *const basic_string<i8>, 22, *const basic_string<i8>, *const basic_string<i8>>(
                    rt::literal(b"layout JSON: \0"),
                    context,
                    rt::literal(b": unknown annotation \0"),
                    name,
                );
                return rt::nothing();
            };
        }
        if !annotation_allowed_on(*spec_, on) {
            {
                report_error_i8_2::<
                    14,
                    *const basic_string<i8>,
                    3,
                    *const basic_string<i8>,
                    21,
                    *const basic_string<i8>,
                    *const basic_string<i8>,
                >(
                    rt::literal(b"layout JSON: \0"),
                    context,
                    rt::literal(b": \0"),
                    name,
                    rt::literal(b" is not allowed here\0"),
                );
                return rt::nothing();
            };
        }
        let has_argument: bool = {
            rt::temp!(t, basic_string<i8>);
            !lookup(annotation, {
                <basic_string<i8>>::construct_with_s(t.p(), c"arg".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            })
            .is_null()
        };
        if has_argument != (*spec_).takes_argument {
            {
                report_error_i8_2::<
                    14,
                    *const basic_string<i8>,
                    3,
                    *const basic_string<i8>,
                    19,
                    *const basic_string<i8>,
                    *const basic_string<i8>,
                >(
                    rt::literal(b"layout JSON: \0"),
                    context,
                    rt::literal(b": \0"),
                    name,
                    if (*spec_).takes_argument {
                        rt::literal(b" needs an argument\0")
                    } else {
                        rt::literal(b" takes no argument\0")
                    },
                );
                return rt::nothing();
            };
        }
    }
}

pub unsafe fn torque_class_name(ret: *mut basic_string<i8>, record: *const MapJsonValue) {
    let cpp_name: *const basic_string<i8> = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::ok!(require_string(
            record,
            {
                <basic_string<i8>>::construct_with_s(t.p(), c"cpp_name".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            },
            {
                <basic_string<i8>>::construct_with_s(t_2.p(), c"class".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            }
        ))
    };
    rt::ok!(torque_class_name_from_cpp_name(ret, cpp_name, cpp_name));
}

pub unsafe fn torque_field_name(
    ret: *mut basic_string<i8>,
    record: *const MapJsonValue,
    context: *const basic_string<i8>,
) {
    let override_: *const basic_string<i8> = rt::ok!(annotation_argument(
        record,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"V8_TQ_NAME".as_ptr(),
            __size: 10,
            _of: std::marker::PhantomData
        },
        context
    ));
    if !override_.is_null() {
        if <basic_string<i8>>::empty(override_) {
            {
                report_error_i8_5::<14, *const basic_string<i8>, 22, *const basic_string<i8>>(
                    rt::literal(b"layout JSON: \0"),
                    context,
                    rt::literal(b": V8_TQ_NAME is empty\0"),
                );
                return rt::nothing();
            };
        }
        <basic_string<i8>>::construct_copy(ret, override_);
        return;
    }
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_copy(
            ret,
            rt::ok!(require_string(
                record,
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"cpp_name".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                context
            )),
        );
    }
    let _name = rt::guard(ret);
    while !<basic_string<i8>>::empty(ret) && *<basic_string<i8>>::back(ret) as u8 == b'_' {
        <basic_string<i8>>::pop_back(ret);
    }
    if <basic_string<i8>>::empty(ret) {
        {
            report_error_i8_5::<14, *const basic_string<i8>, 46, *const basic_string<i8>>(
                rt::literal(b"layout JSON: \0"),
                context,
                rt::literal(b": C++ field name maps to an empty Torque name\0"),
            );
            return rt::nothing();
        };
    }
    core::mem::forget(_name);
}

/// Compare C++ storage and Torque field types by representation category.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StorageCategory {
    Tagged,
    ProtectedTagged,
    TrustedPointer,
    ExternalPointer,
    CppHeapPointer,
    Scalar,
}

pub unsafe fn category_name(category: StorageCategory) -> basic_string_view<i8, CharTraitsI8> {
    match category {
        StorageCategory::Tagged => basic_string_view::<i8, CharTraitsI8> {
            __data: c"tagged".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        StorageCategory::ProtectedTagged => basic_string_view::<i8, CharTraitsI8> {
            __data: c"protected tagged".as_ptr(),
            __size: 16,
            _of: std::marker::PhantomData,
        },
        StorageCategory::TrustedPointer => basic_string_view::<i8, CharTraitsI8> {
            __data: c"trusted pointer".as_ptr(),
            __size: 15,
            _of: std::marker::PhantomData,
        },
        StorageCategory::ExternalPointer => basic_string_view::<i8, CharTraitsI8> {
            __data: c"external pointer".as_ptr(),
            __size: 16,
            _of: std::marker::PhantomData,
        },
        StorageCategory::CppHeapPointer => basic_string_view::<i8, CharTraitsI8> {
            __data: c"cpp-heap pointer".as_ptr(),
            __size: 16,
            _of: std::marker::PhantomData,
        },
        StorageCategory::Scalar => basic_string_view::<i8, CharTraitsI8> {
            __data: c"scalar".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
    }
}

pub unsafe fn is_bit_field_kind(kind: *const basic_string<i8>) -> bool {
    eq_str(kind, c"bitfield".as_ptr()) || eq_str(kind, c"smi_bitfield".as_ptr())
}

pub unsafe fn category_of_storage_kind(kind: *const basic_string<i8>) -> optional<StorageCategory> {
    if eq_str(kind, c"tagged".as_ptr()) || eq_str(kind, c"smi_bitfield".as_ptr()) {
        return optional::from_v(StorageCategory::Tagged);
    }
    if eq_str(kind, c"protected_tagged".as_ptr()) {
        return optional::from_v(StorageCategory::ProtectedTagged);
    }
    if eq_str(kind, c"trusted_pointer".as_ptr()) {
        return optional::from_v(StorageCategory::TrustedPointer);
    }
    if eq_str(kind, c"external_pointer".as_ptr()) {
        return optional::from_v(StorageCategory::ExternalPointer);
    }
    if eq_str(kind, c"cpp_heap_pointer".as_ptr()) {
        return optional::from_v(StorageCategory::CppHeapPointer);
    }
    if eq_str(kind, c"int".as_ptr())
        || eq_str(kind, c"enum".as_ptr())
        || eq_str(kind, c"bool".as_ptr())
        || eq_str(kind, c"unaligned".as_ptr())
        || eq_str(kind, c"struct".as_ptr())
        || eq_str(kind, c"bitfield".as_ptr())
        || eq_str(kind, c"js_dispatch_handle".as_ptr())
    {
        return optional::from_v(StorageCategory::Scalar);
    }
    optional::<StorageCategory>::from_nullopt_t_storage_category(NULLOPT)
}

pub unsafe fn category_of_torque_type(type_: *const Type) -> StorageCategory {
    // Check specific pointer types before the general tagged category.
    if ((**(type_ as *const *const TypeVtable)).is_subtype_of)(type_, rt::ok!(TypeOracle::get_protected_pointer_type()))
    {
        return StorageCategory::ProtectedTagged;
    }
    if ((**(type_ as *const *const TypeVtable)).is_subtype_of)(type_, rt::ok!(TypeOracle::get_trusted_pointer_type())) {
        return StorageCategory::TrustedPointer;
    }
    if ((**(type_ as *const *const TypeVtable)).is_subtype_of)(type_, rt::ok!(TypeOracle::get_external_pointer_type()))
    {
        return StorageCategory::ExternalPointer;
    }
    if ((**(type_ as *const *const TypeVtable)).is_subtype_of)(type_, rt::ok!(TypeOracle::get_cpp_heap_pointer_type()))
    {
        return StorageCategory::CppHeapPointer;
    }
    if ((**(type_ as *const *const TypeVtable)).is_subtype_of)(type_, rt::ok!(TypeOracle::get_tagged_type())) {
        return StorageCategory::Tagged;
    }
    StorageCategory::Scalar
}

pub unsafe fn synchronization_name(synchronization: FieldSynchronization) -> basic_string_view<i8, CharTraitsI8> {
    match synchronization {
        FieldSynchronization::None => {
            basic_string_view::<i8, CharTraitsI8> { __data: c"none".as_ptr(), __size: 4, _of: std::marker::PhantomData }
        }
        FieldSynchronization::Relaxed => basic_string_view::<i8, CharTraitsI8> {
            __data: c"relaxed".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        FieldSynchronization::AcquireRelease => basic_string_view::<i8, CharTraitsI8> {
            __data: c"acquire_release".as_ptr(),
            __size: 15,
            _of: std::marker::PhantomData,
        },
    }
}

pub unsafe fn constant_index_extent(field: *const Field) -> optional<usize> {
    if !optional::<ClassFieldIndexInfo>::to_bool_2(&raw const (*field).index) || !(*field).index_is_constant {
        return optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT);
    }
    let literal: *mut IntegerLiteralExpression = IntegerLiteralExpression::dynamic_cast(
        (*optional::<ClassFieldIndexInfo>::arrow(&raw const (*field).index)).expr as *mut AstNode,
    );
    if literal.is_null() {
        return optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT);
    }
    (*literal).value.try_to_usize()
}

pub unsafe fn type_expression_key(ret: *mut basic_string<i8>, type_: *mut TypeExpression) {
    {
        let basic: *mut BasicTypeExpression = BasicTypeExpression::dynamic_cast(type_ as *mut AstNode);
        if !basic.is_null() {
            rt::local!(s, basic_stringstream);
            basic_stringstream::construct(s);
            let _s = rt::guard(s);
            {
                for ns in rt::each(
                    VectorStringAllocator::begin(&raw mut (*basic).namespace_qualification).__i,
                    VectorStringAllocator::end(&raw mut (*basic).namespace_qualification).__i,
                ) {
                    print_str(
                        print_string(
                            (s as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            ns,
                        ),
                        c"::".as_ptr(),
                    );
                }
            }
            print_string(
                (s as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                &raw const (*(*basic).name).value,
            );
            if !VectorTypeExpression::empty(&raw const (*basic).generic_arguments) {
                print_str(
                    (s as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    c"<".as_ptr(),
                );
                let mut first = true;
                {
                    for argument in rt::values(
                        VectorTypeExpression::begin(&raw mut (*basic).generic_arguments).__i,
                        VectorTypeExpression::end(&raw mut (*basic).generic_arguments).__i,
                    ) {
                        if !first {
                            print_str(
                                (s as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                                c",".as_ptr(),
                            );
                        }
                        first = false;
                        {
                            rt::temp!(t, basic_string<i8>);
                            print_string(
                                (s as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                                {
                                    rt::ok!(type_expression_key(t.p(), argument));
                                    t.live()
                                },
                            );
                        }
                    }
                }
                print_str(
                    (s as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    c">".as_ptr(),
                );
            }
            basic_stringstream::str(ret, s);
            return;
        }
    }
    if !UnionTypeExpression::dynamic_cast(type_ as *mut AstNode).is_null() {
        rt::scoped!(VectorStringAllocator, members = VectorStringAllocator::new());
        rt::ok!(flatten_union(type_, &raw mut members));
        sort::<__wrap_iter<*mut basic_string<i8>>, *mut basic_string<i8>, UnwrapIterImplStringPtrWrapIter_2>(
            VectorStringAllocator::begin(&raw mut members),
            VectorStringAllocator::end(&raw mut members),
        );
        rt::local!(s, basic_stringstream);
        basic_stringstream::construct(s);
        let _s = rt::guard(s);
        let mut i: usize = 0;
        while i < VectorStringAllocator::size(&raw const members) {
            if i > 0 {
                print_str(
                    (s as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    c"|".as_ptr(),
                );
            }
            print_string(
                (s as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                VectorStringAllocator::index(&raw mut members, i),
            );
            i += 1;
        }
        basic_stringstream::str(ret, s);
        return;
    }
    {
        report_error::<*const [i8; 109], *const [i8; 109]>(rt::literal(b"layout JSON: field type uses an expression form TypeExpressionKey does not support, so it cannot be compared\0"));
        return rt::nothing();
    }
}

/// Build comparison keys from type syntax without resolving aliases. Sort union
/// members because .tq unions and C++ UnionOf may use different orders.
pub unsafe fn flatten_union(type_: *mut TypeExpression, members: *mut VectorStringAllocator) {
    let u: *mut UnionTypeExpression = UnionTypeExpression::dynamic_cast(type_ as *mut AstNode);
    if !u.is_null() {
        rt::ok!(flatten_union((*u).a, members));
        rt::ok!(flatten_union((*u).b, members));
        return;
    }
    {
        rt::temp!(t, basic_string<i8>);
        VectorStringAllocator::push_back_move_move_8(members, {
            rt::ok!(type_expression_key(t.p(), type_));
            t.live()
        });
    }
}

/// Build comparison keys for array extent expressions. Reject unsupported
/// forms so two unreadable extents cannot compare equal.
pub unsafe fn expression_key(ret: *mut basic_string<i8>, expr: *mut Expression) {
    {
        let literal: *mut IntegerLiteralExpression = IntegerLiteralExpression::dynamic_cast(expr as *mut AstNode);
        if !literal.is_null() {
            rt::local!(s, basic_stringstream);
            basic_stringstream::construct(s);
            let _s = rt::guard(s);
            // Extents are non-negative; IntegerLiteral::ToString is not linked
            // into torque.
            if (*literal).value.is_negative() {
                print_str(
                    (s as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    c"-".as_ptr(),
                );
            }
            basic_ostream::shl_usize(
                (s as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                (*literal).value.absolute_value(),
            );
            basic_stringstream::str(ret, s);
            return;
        }
    }
    let identifier: *mut IdentifierExpression = IdentifierExpression::dynamic_cast(expr as *mut AstNode);
    if !identifier.is_null() {
        rt::local!(s, basic_stringstream);
        basic_stringstream::construct(s);
        let _s = rt::guard(s);
        {
            for ns in rt::each(
                VectorStringAllocator::begin(&raw mut (*identifier).namespace_qualification).__i,
                VectorStringAllocator::end(&raw mut (*identifier).namespace_qualification).__i,
            ) {
                print_str(
                    print_string((s as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream, ns),
                    c"::".as_ptr(),
                );
            }
        }
        print_string(
            (s as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            &raw const (*(*identifier).name).value,
        );
        if !VectorTypeExpression::empty(&raw const (*identifier).generic_arguments) {
            print_str((s as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream, c"<".as_ptr());
            let mut first = true;
            {
                for argument in rt::values(
                    VectorTypeExpression::begin(&raw mut (*identifier).generic_arguments).__i,
                    VectorTypeExpression::end(&raw mut (*identifier).generic_arguments).__i,
                ) {
                    if !first {
                        print_str(
                            (s as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c",".as_ptr(),
                        );
                    }
                    first = false;
                    {
                        rt::temp!(t, basic_string<i8>);
                        print_string(
                            (s as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            {
                                rt::ok!(type_expression_key(t.p(), argument));
                                t.live()
                            },
                        );
                    }
                }
            }
            print_str((s as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream, c">".as_ptr());
        }
        basic_stringstream::str(ret, s);
        return;
    }
    {
        let access: *mut FieldAccessExpression = FieldAccessExpression::dynamic_cast(expr as *mut AstNode);
        if !access.is_null() {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                add_move(
                    ret,
                    {
                        add_move_str(
                            t_2.p(),
                            {
                                rt::ok!(expression_key(t.p(), (*access).object));
                                t.live()
                            },
                            c".".as_ptr(),
                        );
                        t_2.live()
                    },
                    &raw const (*(*access).field).value,
                );
            }
            return;
        }
    }
    let call: *mut CallExpression = CallExpression::dynamic_cast(expr as *mut AstNode);
    if !call.is_null() {
        rt::local!(s, basic_stringstream);
        basic_stringstream::construct(s);
        let _s = rt::guard(s);
        // Render binary operators, which parse as calls, in their source form.
        let callee = &raw const (*(*(*call).callee).name).value;
        if VectorExpressionPtrAllocator_2::size(&raw const (*call).arguments) == 2
            && VectorStringAllocator::empty(&raw const (*(*call).callee).namespace_qualification)
            && VectorTypeExpression::empty(&raw const (*(*call).callee).generic_arguments)
            && none_of_wrap_iter::<*const i8, ExpressionKeyClosure>(
                <basic_string<i8>>::begin_const(callee),
                <basic_string<i8>>::end_const(callee),
                ExpressionKeyClosure { _empty: 0 },
            )
        {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                print_str(
                    print_string(
                        print_str(
                            print_string(
                                print_str(
                                    print_string(
                                        print_str(
                                            (s as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                                as *mut basic_ostream,
                                            c"(".as_ptr(),
                                        ),
                                        {
                                            rt::ok!(expression_key(
                                                t.p(),
                                                *VectorExpressionPtrAllocator_2::index(&raw mut (*call).arguments, 0)
                                            ));
                                            t.live()
                                        },
                                    ),
                                    c" ".as_ptr(),
                                ),
                                callee,
                            ),
                            c" ".as_ptr(),
                        ),
                        {
                            rt::ok!(expression_key(
                                t_2.p(),
                                *VectorExpressionPtrAllocator_2::index(&raw mut (*call).arguments, 1)
                            ));
                            t_2.live()
                        },
                    ),
                    c")".as_ptr(),
                );
            }
            basic_stringstream::str(ret, s);
            return;
        }
        {
            rt::temp!(t, basic_string<i8>);
            print_str(
                print_string((s as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream, {
                    rt::ok!(expression_key(t.p(), (*call).callee as *mut Expression));
                    t.live()
                }),
                c"(".as_ptr(),
            );
        }
        let mut first = true;
        {
            for argument in rt::values(
                VectorExpressionPtrAllocator_2::begin(&raw mut (*call).arguments).__i,
                VectorExpressionPtrAllocator_2::end(&raw mut (*call).arguments).__i,
            ) {
                if !first {
                    print_str(
                        (s as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                        c",".as_ptr(),
                    );
                }
                first = false;
                {
                    rt::temp!(t, basic_string<i8>);
                    print_string((s as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream, {
                        rt::ok!(expression_key(t.p(), argument));
                        t.live()
                    });
                }
            }
        }
        print_str((s as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream, c")".as_ptr());
        basic_stringstream::str(ret, s);
        return;
    }
    let conditional: *mut ConditionalExpression = ConditionalExpression::dynamic_cast(expr as *mut AstNode);
    if !conditional.is_null() {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            add_move_str(
                ret,
                {
                    add_move_move(
                        t_8.p(),
                        {
                            add_move_str(
                                t_6.p(),
                                {
                                    add_move_move(
                                        t_5.p(),
                                        {
                                            add_move_str(
                                                t_3.p(),
                                                {
                                                    add_str_move(t_2.p(), c"(".as_ptr(), {
                                                        rt::ok!(expression_key(t.p(), (*conditional).condition));
                                                        t.live()
                                                    });
                                                    t_2.live()
                                                },
                                                c" ? ".as_ptr(),
                                            );
                                            t_3.live()
                                        },
                                        {
                                            rt::ok!(expression_key(t_4.p(), (*conditional).if_true));
                                            t_4.live()
                                        },
                                    );
                                    t_5.live()
                                },
                                c" : ".as_ptr(),
                            );
                            t_6.live()
                        },
                        {
                            rt::ok!(expression_key(t_7.p(), (*conditional).if_false));
                            t_7.live()
                        },
                    );
                    t_8.live()
                },
                c")".as_ptr(),
            );
        }
        return;
    }
    {
        report_error::<*const [i8; 107], *const [i8; 107]>(rt::literal(b"layout JSON: array extent uses an expression form ExpressionKey does not support, so it cannot be compared\0"));
        return rt::nothing();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionKeyClosure {
    pub _empty: u8,
}

impl ExpressionKeyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, c: i8) -> bool { c as u8 == b'_' || isalnum(c as u8 as i32) != 0 }
}

impl minimize_command::Call<i8, bool, 0, (), 0> for ExpressionKeyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, c: i8) -> bool { ExpressionKeyClosure::call(this, c) }
}

pub unsafe fn index_key(ret: *mut basic_string<i8>, index: *const ClassFieldIndexInfo) {
    rt::ok!(expression_key(ret, (*index).expr));
    let _result = rt::guard(ret);
    if (*index).optional {
        <basic_string<i8>>::add_assign_i8(ret, b'?' as i8);
    }
    core::mem::forget(_result);
}

/// Non-named super types cannot identify a layout-record boundary.
pub unsafe fn torque_super_name(ret: *mut basic_string<i8>, super_: *mut TypeExpression) {
    let basic: *mut BasicTypeExpression = BasicTypeExpression::dynamic_cast(super_ as *mut AstNode);
    if basic.is_null() {
        <basic_string<i8>>::construct_with_s(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
    } else {
        <basic_string<i8>>::construct_copy(ret, &raw const (*(*basic).name).value);
    }
}

pub unsafe fn field_key(ret: *mut basic_string<i8>, field: *const ClassFieldExpression) {
    rt::local!(s, basic_stringstream);
    basic_stringstream::construct(s);
    let _s = rt::guard(s);
    print_string(
        (s as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        &raw const (*(*field).name_and_type.name).value,
    );
    if OptionalStorageBaseClassFieldIndexInfo::has_value_3(&raw const (*field).index.base.base.base.base.base) {
        {
            rt::temp!(t, basic_string<i8>);
            print_str(
                print_string(
                    print_str(
                        (s as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                        c"[".as_ptr(),
                    ),
                    {
                        rt::ok!(index_key(t.p(), optional::<ClassFieldIndexInfo>::deref_2(&raw const (*field).index)));
                        t.live()
                    },
                ),
                c"]".as_ptr(),
            );
        }
    }
    {
        rt::temp!(t, basic_string<i8>);
        print_string(
            print_str(
                (s as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c": ".as_ptr(),
            ),
            {
                rt::ok!(type_expression_key(t.p(), (*field).name_and_type.type_));
                t.live()
            },
        );
    }
    if (*field).const_qualified {
        print_str(
            (s as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            c" const".as_ptr(),
        );
    }
    if !matches!((*field).synchronization, FieldSynchronization::None) {
        print_string_view(
            print_str((s as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream, c" ".as_ptr()),
            synchronization_name((*field).synchronization),
        );
    }
    if (*field).custom_weak_marking {
        print_str(
            (s as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            c" customWeak".as_ptr(),
        );
    }
    basic_stringstream::str(ret, s);
}

pub unsafe fn load_layout_document(ret: *mut JsonValue, layout_json_path: *const basic_string<i8>) {
    rt::local!(stream, basic_ifstream);
    basic_ifstream::construct_with_s_string(stream, layout_json_path, ios_base::IN);
    let _stream = rt::guard(stream);
    if !basic_ios::good(rt::virtual_base_const::<basic_ifstream, basic_ios>(stream, -3)) {
        {
            report_error_i8_4::<26, *const basic_string<i8>, *const basic_string<i8>>(
                rt::literal(b"cannot open layout JSON: \0"),
                layout_json_path,
            );
            return rt::nothing();
        };
    }
    rt::local!(content, basic_string<i8>);
    <basic_string<i8>>::construct_with_first_i8_2(
        content,
        istreambuf_iterator::from_istream(stream as *mut basic_istream),
        istreambuf_iterator::new(),
        rt::zeroed!(allocator<i8>),
    );
    let _content = rt::guard(content);
    rt::local!(parse_result, JsonParserResult);
    rt::ok!(parse_json(parse_result, content));
    let _parse_result = rt::guard(parse_result);
    if OptionalStorageBaseTorqueMessage::has_value_2(&raw const (*parse_result).error.base.base.base.base.base) {
        {
            report_error_4::<13, *const basic_string<i8>, 21, *mut basic_string<i8>, *mut basic_string<i8>>(
                rt::literal(b"layout JSON \0"),
                layout_json_path,
                rt::literal(b" is not valid JSON: \0"),
                &raw mut (*optional_2::<TorqueMessage, OptionalMoveBaseTorqueMessage>::arrow_mut(
                    &raw mut (*parse_result).error,
                ))
                .message,
            );
            return rt::nothing();
        };
    }
    if !JsonValue::is_object(&raw const (*parse_result).value) {
        {
            report_error_i8_5::<13, *const basic_string<i8>, 21, *const basic_string<i8>>(
                rt::literal(b"layout JSON \0"),
                layout_json_path,
                rt::literal(b": expected an object\0"),
            );
            return rt::nothing();
        };
    }
    let document = JsonValue::to_object_mut(&raw mut (*parse_result).value) as *const MapJsonValue;
    let version: *const JsonValue = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::ok!(require(
            document,
            {
                <basic_string<i8>>::construct_with_s(t.p(), c"schema_version".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            },
            {
                <basic_string<i8>>::construct_with_s(t_2.p(), c"document".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            }
        ))
    };
    if !JsonValue::is_number(version) || JsonValue::to_number(version) != SUPPORTED_SCHEMA_VERSION as f64 {
        {
            report_error_i8_2::<13, *const basic_string<i8>, 40, *const i32, 2, *const basic_string<i8>, *const i32>(
                rt::literal(b"layout JSON \0"),
                layout_json_path,
                rt::literal(b": unsupported schema version (expected \0"),
                SUPPORTED_SCHEMA_VERSION_STATIC.p(),
                rt::literal(b")\0"),
            );
            return rt::nothing();
        };
    }
    JsonValue::construct_move(ret, &raw mut (*parse_result).value);
}

/// Offsets and sizes are valid only for the target configuration that produced
/// them. Check it explicitly because a class without a .tq body has no fields
/// that could catch a mismatch indirectly.
pub unsafe fn verify_config(document_value: *const JsonValue, layout_json_path: *const basic_string<i8>) {
    let config_value: *const JsonValue = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::ok!(require(
            JsonValue::to_object(document_value),
            {
                <basic_string<i8>>::construct_with_s(t.p(), c"config".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            },
            {
                <basic_string<i8>>::construct_with_s(t_2.p(), c"document".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            }
        ))
    };
    if !JsonValue::is_object(config_value) {
        {
            report_error_i8_5::<13, *const basic_string<i8>, 28, *const basic_string<i8>>(
                rt::literal(b"layout JSON \0"),
                layout_json_path,
                rt::literal(b": \"config\" is not an object\0"),
            );
            return rt::nothing();
        };
    }
    let config: *const MapJsonValue = JsonValue::to_object(config_value);
    let expectations: [VerifyConfigExpectation; 5] = [
        VerifyConfigExpectation { key: c"tagged_size".as_ptr(), expected: TargetArchitecture::tagged_size() },
        VerifyConfigExpectation { key: c"pointer_size".as_ptr(), expected: TargetArchitecture::raw_ptr_size() },
        VerifyConfigExpectation {
            key: c"external_pointer_size".as_ptr(),
            expected: TargetArchitecture::external_pointer_size(),
        },
        VerifyConfigExpectation {
            key: c"cpp_heap_pointer_size".as_ptr(),
            expected: TargetArchitecture::cpp_heap_pointer_size(),
        },
        VerifyConfigExpectation {
            key: c"trusted_pointer_size".as_ptr(),
            expected: TargetArchitecture::trusted_pointer_size(),
        },
    ];
    for expectation in rt::each_in(&raw const expectations) {
        let mut actual: usize = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::ok!(require_size(
                config,
                {
                    <basic_string<i8>>::construct_with_s(t.p(), (*expectation).key, rt::zeroed!(allocator<i8>));
                    t.live()
                },
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"config".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                }
            ))
        };
        if actual != (*expectation).expected {
            {
                report_error_usize::<13, 21, *const i8, 2, 22, usize, 58>(
                    rt::literal(b"layout JSON \0"),
                    layout_json_path,
                    rt::literal(b" was harvested with \0"),
                    &raw const (*expectation).key,
                    rt::literal(b" \0"),
                    &raw mut actual,
                    rt::literal(b", but Torque targets \0"),
                    &raw const (*expectation).expected,
                    rt::literal(b": the layout JSON does not match this build configuration\0"),
                );
                return rt::nothing();
            };
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VerifyConfigExpectation {
    pub key: *const i8,
    pub expected: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecordIndexes {
    pub by_cpp_name: MapJsonObject,
    pub by_torque_name: MapJsonObject,
}

impl RecordIndexes {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MapJsonObject::construct(&raw mut (*this).by_cpp_name);
        MapJsonObject::construct(&raw mut (*this).by_torque_name);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MapJsonObject::destroy_9(&raw mut (*this).by_torque_name);
        MapJsonObject::destroy_9(&raw mut (*this).by_cpp_name);
    }
}

impl rt::Destroy for RecordIndexes {
    #[inline(always)]
    unsafe fn destroy(this: *mut RecordIndexes) { RecordIndexes::destroy(this) }
}

pub unsafe fn index_records(ret: *mut RecordIndexes, document_value: *const JsonValue) {
    let document: *const MapJsonValue = JsonValue::to_object(document_value);
    let classes: *const JsonValue = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::ok!(require(
            document,
            {
                <basic_string<i8>>::construct_with_s(t.p(), c"classes".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            },
            {
                <basic_string<i8>>::construct_with_s(t_2.p(), c"document".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            }
        ))
    };
    if !JsonValue::is_array(classes) {
        {
            report_error::<*const [i8; 39], *const [i8; 39]>(rt::literal(
                b"layout JSON: \"classes\" is not an array\0",
            ));
            return rt::nothing();
        };
    }
    RecordIndexes::construct(ret);
    let _records = rt::guard(ret);
    let range: *const VectorJsonValue_2 = JsonValue::to_array(classes);
    for record in rt::each(VectorJsonValue_2::begin_const(range).__i, VectorJsonValue_2::end_const(range).__i) {
        if !JsonValue::is_object(record) {
            {
                report_error::<*const [i8; 43], *const [i8; 43]>(rt::literal(
                    b"layout JSON: class record is not an object\0",
                ));
                return rt::nothing();
            };
        }
        let object: *const MapJsonValue = JsonValue::to_object(record);
        let cpp_name: *const basic_string<i8> = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::ok!(require_string(
                object,
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"cpp_name".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"class".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                }
            ))
        };
        if !MapJsonObject::emplace_string::<*const MapJsonValue>(&raw mut (*ret).by_cpp_name, cpp_name, &mut { object })
            .second
        {
            {
                report_error_i8_5::<42, *const basic_string<i8>, 2, *const basic_string<i8>>(
                    rt::literal(b"layout JSON: duplicate C++ class record \"\0"),
                    cpp_name,
                    rt::literal(b"\"\0"),
                );
                return rt::nothing();
            };
        }
        rt::ok!(validate_annotations(object, AnnotationOn::Class, cpp_name));
        let fields: *const JsonValue = {
            rt::temp!(t, basic_string<i8>);
            lookup(object, {
                <basic_string<i8>>::construct_with_s(t.p(), c"fields".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            })
        };
        if !fields.is_null() && JsonValue::is_array(fields) {
            let range_2: *const VectorJsonValue_2 = JsonValue::to_array(fields);
            for field in
                rt::each(VectorJsonValue_2::begin_const(range_2).__i, VectorJsonValue_2::end_const(range_2).__i)
            {
                if !JsonValue::is_object(field) {
                    continue;
                }
                rt::ok!(validate_annotations(JsonValue::to_object(field), AnnotationOn::Field, cpp_name));
            }
        }
        let tail: *const JsonValue = {
            rt::temp!(t, basic_string<i8>);
            lookup(object, {
                <basic_string<i8>>::construct_with_s(t.p(), c"tail".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            })
        };
        if !tail.is_null() && JsonValue::is_object(tail) {
            rt::ok!(validate_annotations(JsonValue::to_object(tail), AnnotationOn::Tail, cpp_name));
        }
        rt::local!(torque_name, basic_string<i8>);
        rt::ok!(torque_class_name(torque_name, object));
        let _torque_name = rt::guard(torque_name);
        let PairStringValueTypeTreeIteratorMapIteratorJsonObject { first: torque_it, second: torque_inserted } =
            MapJsonObject::emplace_string_ref::<
                *mut *const MapJsonValue,
                *const MapJsonValue,
                UniquePtrStringValueTypeTreeNodeJsonObject,
            >(&raw mut (*ret).by_torque_name, torque_name, &mut { object });
        if !torque_inserted {
            {
                rt::temp!(t_2, basic_string<i8>);
                {
                    report_error_3::<
                        *const [i8; 26],
                        *const basic_string<i8>,
                        [i8; 6],
                        basic_string<i8>,
                        *const [i8; 27],
                        *mut basic_string<i8>,
                        *mut basic_string<i8>,
                    >(
                        rt::literal(b"layout JSON: C++ classes \0"),
                        rt::ok!(require_string(
                            (*__map_iterator::<TreeIteratorJsonObject>::arrow(&raw const torque_it)).second,
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t_2.p(),
                                    c"cpp_name".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_2.live()
                            },
                            torque_name
                        )),
                        rt::literal(b" and \0"),
                        cpp_name,
                        rt::literal(b" both map to Torque class \0"),
                        torque_name,
                    );
                    return rt::nothing();
                }
            }
        }
    }
    core::mem::forget(_records);
}

pub unsafe fn optional_bool(
    record: *const MapJsonValue,
    key: *const basic_string<i8>,
    context: *const basic_string<i8>,
) -> bool {
    let value: *const JsonValue = lookup(record, key);
    if value.is_null() {
        return false;
    }
    if !JsonValue::is_bool(value) {
        {
            report_error_i8_2::<
                14,
                *const basic_string<i8>,
                8,
                *const basic_string<i8>,
                19,
                *const basic_string<i8>,
                *const basic_string<i8>,
            >(
                rt::literal(b"layout JSON: \0"),
                context,
                rt::literal(b": key \"\0"),
                key,
                rt::literal(b"\" is not a boolean\0"),
            );
            return rt::nothing();
        };
    }
    JsonValue::to_bool(value)
}

pub unsafe fn read_synchronization(
    record: *const MapJsonValue,
    context: *const basic_string<i8>,
) -> FieldSynchronization {
    let relaxed: bool = rt::ok!(has_annotation(
        record,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"V8_TQ_RELAXED".as_ptr(),
            __size: 13,
            _of: std::marker::PhantomData
        },
        context
    ));
    let acq_rel: bool = rt::ok!(has_annotation(
        record,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"V8_TQ_ACQ_REL".as_ptr(),
            __size: 13,
            _of: std::marker::PhantomData
        },
        context
    ));
    if relaxed && acq_rel {
        {
            report_error_i8_5::<14, *const basic_string<i8>, 53, *const basic_string<i8>>(
                rt::literal(b"layout JSON: \0"),
                context,
                rt::literal(b": V8_TQ_RELAXED and V8_TQ_ACQ_REL on the same member\0"),
            );
            return rt::nothing();
        };
    }
    if relaxed {
        return FieldSynchronization::Relaxed;
    }
    if acq_rel {
        return FieldSynchronization::AcquireRelease;
    }
    FieldSynchronization::None
}

pub unsafe fn lookup_tail(record: *const MapJsonValue, name: *const basic_string<i8>) -> *const MapJsonValue {
    let tail: *const JsonValue = {
        rt::temp!(t, basic_string<i8>);
        lookup(record, {
            <basic_string<i8>>::construct_with_s(t.p(), c"tail".as_ptr(), rt::zeroed!(allocator<i8>));
            t.live()
        })
    };
    if tail.is_null() {
        return std::ptr::null::<MapJsonValue>();
    }
    if !JsonValue::is_object(tail) {
        {
            report_error_i8_5::<14, *const basic_string<i8>, 26, *const basic_string<i8>>(
                rt::literal(b"layout JSON: \0"),
                name,
                rt::literal(b": \"tail\" is not an object\0"),
            );
            return rt::nothing();
        };
    }
    JsonValue::to_object(tail)
}

/// How Torque represents the flexible tail, as specified by class annotations.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TailRepresentation {
    /// Torque fields end at the fixed header.
    None,
    /// The tail is one indexed Torque field.
    IndexedField,
    /// No length expression: the tail cannot become a Torque field.
    Unspecified,
}

pub unsafe fn get_tail_representation(
    class_record: *const MapJsonValue,
    tail_record: *const MapJsonValue,
    context: *const basic_string<i8>,
) -> TailRepresentation {
    let has_length: bool = rt::ok!(has_annotation(
        class_record,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"V8_TQ_TAIL_LENGTH".as_ptr(),
            __size: 17,
            _of: std::marker::PhantomData
        },
        context
    ));
    let no_tail: bool = rt::ok!(has_annotation(
        class_record,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"V8_TQ_NO_TAIL".as_ptr(),
            __size: 13,
            _of: std::marker::PhantomData
        },
        context
    ));
    if has_length && no_tail {
        {
            report_error_i8_5::<14, *const basic_string<i8>, 52, *const basic_string<i8>>(
                rt::literal(b"layout JSON: \0"),
                context,
                rt::literal(b": V8_TQ_TAIL_LENGTH and V8_TQ_NO_TAIL are exclusive\0"),
            );
            return rt::nothing();
        };
    }
    if tail_record.is_null() {
        if has_length || no_tail {
            {
                report_error_i8_2::<
                    14,
                    *const basic_string<i8>,
                    3,
                    *mut *const i8,
                    33,
                    *const basic_string<i8>,
                    *const i8,
                >(
                    rt::literal(b"layout JSON: \0"),
                    context,
                    rt::literal(b": \0"),
                    &mut if has_length { c"V8_TQ_TAIL_LENGTH".as_ptr() } else { c"V8_TQ_NO_TAIL".as_ptr() },
                    rt::literal(b" without a flexible array member\0"),
                );
                return rt::nothing();
            };
        }
        return TailRepresentation::None;
    }
    if has_length {
        return TailRepresentation::IndexedField;
    }
    if no_tail { TailRepresentation::None } else { TailRepresentation::Unspecified }
}

/// Fold C++-only intermediate bases into the first derived class Torque knows.
/// Return contributing records from the outermost base to the derived class.
pub unsafe fn collapse_cpp_only_bases<BoundaryPredicate: Copy>(
    ret: *mut VectorJsonObject,
    record: *const MapJsonValue,
    name: *const basic_string<i8>,
    records_by_cpp_name: *const MapJsonObject,
    is_boundary: BoundaryPredicate,
) where
    BoundaryPredicate: Call,
{
    VectorJsonObject::construct_from_initializer_list_ptr_initializer_list(
        ret,
        initializer_list::<*const MapJsonValue> {
            __begin: &[record] as *const [*const MapJsonValue; 1] as *const *const MapJsonValue,
            __size: 1,
        },
    );
    let _groups = rt::guard(ret);
    let mut outermost = record;
    loop {
        let base: *const JsonValue = {
            rt::temp!(t, basic_string<i8>);
            rt::ok!(require(
                outermost,
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"base".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                name
            ))
        };
        if (*base).tag == JsonValue::IS_NULL {
            break;
        }
        if !JsonValue::is_string(base) {
            {
                report_error_i8_5::<14, *const basic_string<i8>, 25, *const basic_string<i8>>(
                    rt::literal(b"layout JSON: \0"),
                    name,
                    rt::literal(b": \"base\" is not a string\0"),
                );
                return rt::nothing();
            };
        }
        if {
            rt::temp!(t, basic_string<i8>);
            <BoundaryPredicate as Call>::call(&raw const is_boundary, {
                rt::ok!(torque_class_name_from_cpp_name(t.p(), JsonValue::to_string(base), name));
                t.live()
            })
        } {
            break;
        }
        let parent_it: __map_const_iterator<TreeConstIteratorStringValueTypeJsonObject> =
            MapJsonObject::find_const_string(records_by_cpp_name, JsonValue::to_string(base));
        if eq_tree_const_iterator::<
            basic_string<i8>,
            *const MapJsonValue,
            __tree_node<ValueTypeJsonObject, PairStringBasicStringConstJsonObject>,
        >(parent_it, MapJsonObject::end_const(records_by_cpp_name))
        {
            {
                report_error_i8_2::<
                    14,
                    *const basic_string<i8>,
                    12,
                    *const basic_string<i8>,
                    22,
                    *const basic_string<i8>,
                    *const basic_string<i8>,
                >(
                    rt::literal(b"layout JSON: \0"),
                    name,
                    rt::literal(b": C++ base \0"),
                    JsonValue::to_string(base),
                    rt::literal(b" has no layout record\0"),
                );
                return rt::nothing();
            };
        }
        outermost =
            (*__map_const_iterator::<TreeConstIteratorStringValueTypeJsonObject>::arrow(&raw const parent_it)).second;
        if {
            rt::temp!(t, basic_string<i8>);
            !lookup(outermost, {
                <basic_string<i8>>::construct_with_s(t.p(), c"tail".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            })
            .is_null()
        } {
            {
                report_error_i8_2::<
                    14,
                    *const basic_string<i8>,
                    12,
                    *const basic_string<i8>,
                    21,
                    *const basic_string<i8>,
                    *const basic_string<i8>,
                >(
                    rt::literal(b"layout JSON: \0"),
                    name,
                    rt::literal(b": C++ base \0"),
                    JsonValue::to_string(base),
                    rt::literal(b" has a flexible tail\0"),
                );
                return rt::nothing();
            };
        }
        VectorJsonObject::insert_json_object(
            ret,
            __wrap_iter::<*const *const MapJsonValue>::from_ptr(VectorJsonObject::begin(ret)),
            &raw const outermost,
        );
    }
    core::mem::forget(_groups);
}

pub unsafe fn require_fields(group: *const MapJsonValue, name: *const basic_string<i8>) -> *const VectorJsonValue_2 {
    let fields_value: *const JsonValue = {
        rt::temp!(t, basic_string<i8>);
        rt::ok!(require(
            group,
            {
                <basic_string<i8>>::construct_with_s(t.p(), c"fields".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            },
            name
        ))
    };
    if !JsonValue::is_array(fields_value) {
        {
            report_error_i8_5::<14, *const basic_string<i8>, 27, *const basic_string<i8>>(
                rt::literal(b"layout JSON: \0"),
                name,
                rt::literal(b": \"fields\" is not an array\0"),
            );
            return rt::nothing();
        };
    }
    JsonValue::to_array(fields_value)
}

pub unsafe fn require_field_object(field: *const JsonValue, name: *const basic_string<i8>) -> *const MapJsonValue {
    if !JsonValue::is_object(field) {
        {
            report_error_i8_5::<14, *const basic_string<i8>, 25, *const basic_string<i8>>(
                rt::literal(b"layout JSON: \0"),
                name,
                rt::literal(b": field is not an object\0"),
            );
            return rt::nothing();
        };
    }
    JsonValue::to_object(field)
}

pub unsafe fn collect_fields(
    ret: *mut VectorJsonObject,
    groups: *const VectorJsonObject,
    name: *const basic_string<i8>,
) {
    *ret = VectorJsonObject::new();
    let _fields = rt::guard(ret);
    for group in rt::values(VectorJsonObject::begin_const(groups).__i, VectorJsonObject::end_const(groups).__i) {
        let range: *const VectorJsonValue_2 = rt::ok!(require_fields(group, name));
        for field in rt::each(VectorJsonValue_2::begin_const(range).__i, VectorJsonValue_2::end_const(range).__i) {
            VectorJsonObject::push_back_move_move_5(ret, rt::ok!(require_field_object(field, name)));
        }
    }
    core::mem::forget(_fields);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LayoutVerifier {
    pub classes_by_name: MapClassType,
    pub records_by_cpp_name: MapJsonObject,
}

impl LayoutVerifier {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MapClassType::construct(&raw mut (*this).classes_by_name);
        MapJsonObject::construct(&raw mut (*this).records_by_cpp_name);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MapJsonObject::destroy_9(&raw mut (*this).records_by_cpp_name);
        MapClassType::destroy_9(&raw mut (*this).classes_by_name);
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, layout_json_path: *const basic_string<i8>) {
        {
            rt::local!(range, VectorClassType);
            TypeOracle::get_classes(range);
            let _range = rt::guard(range);
            for type_ in rt::values(VectorClassType::begin(range).__i, VectorClassType::end(range).__i) {
                *MapClassType::index_string(
                    &raw mut (*this).classes_by_name,
                    AggregateType::name(type_ as *const AggregateType),
                ) = type_;
            }
        }
        rt::local!(document, JsonValue);
        rt::ok!(load_layout_document(document, layout_json_path));
        let _document = rt::guard(document);
        rt::ok!(verify_config(document, layout_json_path));
        rt::local!(records, RecordIndexes);
        rt::ok!(index_records(records, document));
        let _records = rt::guard(records);
        MapJsonObject::assign_move_string(&raw mut (*this).records_by_cpp_name, &raw mut (*records).by_cpp_name);
        let mut begin: __map_iterator<TreeIteratorJsonObject> =
            MapJsonObject::begin(&raw mut (*this).records_by_cpp_name);
        let end: __map_iterator<TreeIteratorJsonObject> = MapJsonObject::end(&raw mut (*this).records_by_cpp_name);
        while ne::<
            basic_string<i8>,
            *const MapJsonValue,
            __tree_node<ValueTypeJsonObject, PairStringBasicStringConstJsonObject>,
        >(begin, end)
        {
            let entry = __map_iterator::<TreeIteratorJsonObject>::deref(&raw const begin)
                as *const PairStringBasicStringConstJsonObject;
            rt::ok!(Self::verify_class(this, (*entry).second));
            __map_iterator::<TreeIteratorJsonObject>::inc(&raw mut begin);
        }
    }

    #[inline]
    pub unsafe fn verify_class(this: *mut Self, record: *const MapJsonValue) {
        rt::local!(name, basic_string<i8>);
        rt::ok!(torque_class_name(name, record));
        let _name = rt::guard(name);
        // The layout JSON also contains classes Torque does not know.
        let it: __map_iterator<TreeIteratorClassType> =
            MapClassType::find_string(&raw mut (*this).classes_by_name, name);
        if map::eq::<
            basic_string<i8>,
            *const ClassType,
            __tree_node<ValueTypeClassType, PairStringBasicStringConstClassType>,
        >(it, MapClassType::end(&raw mut (*this).classes_by_name))
        {
            return;
        }
        let type_ = (*__map_iterator::<TreeIteratorClassType>::arrow(&raw const it)).second;
        if !ClassType::is_layout_defined_in_cpp(type_) {
            return;
        }
        // Classes without a .tq body, such as BigIntBase and Code, have no fields.
        if ClassType::has_undefined_layout(type_) {
            return;
        }
        // Skip C++-only bases to find the base declared in Torque.
        let mut groups = rt::room!(VectorJsonObject);
        rt::ok!(collapse_cpp_only_bases::<VerifyClassClosure>(
            &raw mut groups,
            record,
            name,
            &raw const (*this).records_by_cpp_name,
            VerifyClassClosure { this_: this }
        ));
        let _groups = rt::guard(&raw mut groups);
        rt::ok!(Self::verify_base(this, type_, *VectorJsonObject::front(&raw mut groups), name));
        rt::ok!(Self::verify_fields(this, type_, &raw const groups, record, name));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VerifyClassClosure {
    pub this_: *mut LayoutVerifier,
}

impl VerifyClassClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, base: *const basic_string<i8>) -> bool {
        MapClassType::count_class_type(&raw const (*(*this).this_).classes_by_name, base) > 0
    }
}

impl LayoutVerifier {
    #[inline]
    pub unsafe fn verify_base(
        this: *mut Self,
        type_: *const ClassType,
        record: *const MapJsonValue,
        name: *const basic_string<i8>,
    ) {
        let super_: *const ClassType = ClassType::get_super_class(type_);
        let base: *const JsonValue = {
            rt::temp!(t, basic_string<i8>);
            rt::ok!(require(
                record,
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"base".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                name
            ))
        };
        if (*base).tag == JsonValue::IS_NULL {
            if !super_.is_null() {
                {
                    rt::temp!(t, MessageBuilder);
                    MessageBuilder::position(
                        {
                            error_4::<
                                *const [i8; 7],
                                *const basic_string<i8>,
                                *const [i8; 42],
                                *const basic_string<i8>,
                                *const basic_string<i8>,
                            >(
                                t.p(),
                                rt::literal(b"class \0"),
                                name,
                                rt::literal(b": C++ layout has no base, Torque extends \0"),
                                AggregateType::name(super_ as *const AggregateType),
                            );
                            t.live()
                        },
                        ClassType::get_position(type_),
                    );
                }
            }
            return;
        }
        if !JsonValue::is_string(base) {
            {
                report_error_i8_5::<14, *const basic_string<i8>, 25, *const basic_string<i8>>(
                    rt::literal(b"layout JSON: \0"),
                    name,
                    rt::literal(b": \"base\" is not a string\0"),
                );
                return rt::nothing();
            };
        }
        if super_.is_null() {
            {
                rt::temp!(t, MessageBuilder);
                MessageBuilder::position(
                    {
                        error_i8_3::<
                            7,
                            *const basic_string<i8>,
                            23,
                            *const basic_string<i8>,
                            18,
                            *const basic_string<i8>,
                            *const basic_string<i8>,
                        >(
                            t.p(),
                            rt::literal(b"class \0"),
                            name,
                            rt::literal(b": C++ layout has base \0"),
                            JsonValue::to_string(base),
                            rt::literal(b", Torque has none\0"),
                        );
                        t.live()
                    },
                    ClassType::get_position(type_),
                );
            }
            return;
        }
        rt::local!(torque_base, basic_string<i8>);
        rt::ok!(torque_class_name_from_cpp_name(torque_base, JsonValue::to_string(base), name));
        let _torque_base = rt::guard(torque_base);
        if !eq(AggregateType::name(super_ as *const AggregateType), torque_base) {
            {
                rt::temp!(t, MessageBuilder);
                MessageBuilder::position(
                    {
                        error_3::<
                            *const [i8; 7],
                            *const basic_string<i8>,
                            [i8; 22],
                            *const basic_string<i8>,
                            *const [i8; 18],
                            *const basic_string<i8>,
                            *const basic_string<i8>,
                            *const basic_string<i8>,
                        >(
                            t.p(),
                            rt::literal(b"class \0"),
                            name,
                            rt::literal(b": C++ layout base is \0"),
                            JsonValue::to_string(base),
                            rt::literal(b", Torque extends \0"),
                            AggregateType::name(super_ as *const AggregateType),
                        );
                        t.live()
                    },
                    ClassType::get_position(type_),
                );
            }
            return;
        }
        let mut base_size: usize = {
            rt::temp!(t, basic_string<i8>);
            rt::ok!(require_size(
                record,
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"base_size".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                name
            ))
        };
        let mut super_size: optional<usize> = ResidueClass::single_value(&rt::ok!(ClassType::size(super_)));
        if !super_size.base.base.base.base.base.has_value()
            || *optional::<usize>::deref_mut(&raw mut super_size) != base_size
        {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, MessageBuilder);
                MessageBuilder::position(
                    {
                        error_usize::<7, 10, basic_string<i8>, 6, 10, *mut basic_string<i8>, 11, basic_string<i8>>(
                            t_2.p(),
                            rt::literal(b"class \0"),
                            name,
                            rt::literal(b": sizeof(\0"),
                            JsonValue::to_string(base),
                            rt::literal(b") is \0"),
                            &raw mut base_size,
                            rt::literal(b" in C++, \0"),
                            {
                                if super_size.base.base.base.base.base.has_value() {
                                    to_string_usize(t.p(), *optional::<usize>::deref_mut(&raw mut super_size));
                                } else {
                                    <basic_string<i8>>::construct_with_s(
                                        t.p(),
                                        c"dynamic".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                }
                                t.live()
                            },
                            rt::literal(b" in Torque\0"),
                        );
                        t_2.live()
                    },
                    ClassType::get_position(type_),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn verify_fields(
        this: *mut Self,
        type_: *const ClassType,
        groups: *const VectorJsonObject,
        record: *const MapJsonValue,
        name: *const basic_string<i8>,
    ) {
        rt::local!(json_fields, VectorJsonObject);
        rt::ok!(collect_fields(json_fields, groups, name));
        let _json_fields = rt::guard(json_fields);
        let tail_record: *const MapJsonValue = rt::ok!(lookup_tail(record, name));
        // For an unspecified tail representation, verify the fixed header and
        // require indexed fields after it.
        let tail_representation: TailRepresentation = rt::ok!(get_tail_representation(record, tail_record, name));
        let tail_is_indexed_field = matches!(tail_representation, TailRepresentation::IndexedField);
        let torque_fields: *const VectorField = rt::ok!(AggregateType::fields(type_ as *const AggregateType));
        if matches!(tail_representation, TailRepresentation::None | TailRepresentation::IndexedField) {
            let mut expected_count: usize = VectorJsonObject::size(json_fields)
                .wrapping_add(if tail_is_indexed_field { 1i32 } else { 0i32 } as usize);
            if VectorField::size(torque_fields) != expected_count {
                {
                    let mut t = rt::room!(usize);
                    rt::temp!(t_2, MessageBuilder);
                    MessageBuilder::position(
                        {
                            error_3::<
                                *const [i8; 7],
                                *const basic_string<i8>,
                                [i8; 18],
                                *mut usize,
                                *const [i8; 23],
                                *mut usize,
                                *mut usize,
                                usize,
                            >(
                                t_2.p(),
                                rt::literal(b"class \0"),
                                name,
                                rt::literal(b": C++ layout has \0"),
                                &raw mut expected_count,
                                rt::literal(b" field(s), Torque has \0"),
                                {
                                    t = VectorField::size(torque_fields);
                                    &raw mut t
                                },
                            );
                            t_2.live()
                        },
                        ClassType::get_position(type_),
                    );
                }
                return;
            }
        } else {
            if VectorField::size(torque_fields) < VectorJsonObject::size(json_fields) {
                {
                    let mut t = rt::room!(usize);
                    let mut t_2 = rt::room!(usize);
                    rt::temp!(t_3, MessageBuilder);
                    MessageBuilder::position(
                        {
                            error_i8_2::<7, *const basic_string<i8>, 18, usize, 50, *mut usize, 10, usize, usize>(
                                t_3.p(),
                                rt::literal(b"class \0"),
                                name,
                                rt::literal(b": C++ layout has \0"),
                                {
                                    t = VectorJsonObject::size(json_fields);
                                    &raw mut t
                                },
                                rt::literal(b" fixed field(s) before the tail, Torque has only \0"),
                                {
                                    t_2 = VectorField::size(torque_fields);
                                    &raw mut t_2
                                },
                                rt::literal(b" field(s)\0"),
                            );
                            t_3.live()
                        },
                        ClassType::get_position(type_),
                    );
                }
                return;
            }
            let mut i: usize = VectorJsonObject::size(json_fields);
            while i < VectorField::size(torque_fields) {
                if !OptionalStorageBaseClassFieldIndexInfo::has_value_3(
                    &raw const (*VectorField::index_const(torque_fields, i)).index.base.base.base.base.base,
                ) {
                    {
                        rt::temp!(t, MessageBuilder);
                        MessageBuilder::position(
                            {
                                error_i8_3::<
                                    7,
                                    *const basic_string<i8>,
                                    16,
                                    *const basic_string<i8>,
                                    50,
                                    *const basic_string<i8>,
                                    *const basic_string<i8>,
                                >(
                                    t.p(),
                                    rt::literal(b"class \0"),
                                    name,
                                    rt::literal(b": Torque field \0"),
                                    &raw const (*VectorField::index_const(torque_fields, i)).name_and_type.name,
                                    rt::literal(b" is not indexed but lies in the C++ flexible tail\0"),
                                );
                                t.live()
                            },
                            (*VectorField::index_const(torque_fields, i)).pos,
                        );
                    }
                    return;
                }
                i += 1;
            }
        }
        let mut i: usize = 0;
        while i < VectorJsonObject::size(json_fields) {
            rt::ok!(Self::verify_field(
                this,
                name,
                VectorField::index_const(torque_fields, i),
                *VectorJsonObject::index(json_fields, i)
            ));
            i += 1;
        }
        if tail_is_indexed_field {
            rt::ok!(Self::verify_tail(this, name, VectorField::back_const(torque_fields), record, tail_record));
        }
        let mut size: usize = {
            rt::temp!(t, basic_string<i8>);
            rt::ok!(require_size(
                record,
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"size".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                name
            ))
        };
        let mut torque_size: optional<usize> = ResidueClass::single_value(&rt::ok!(ClassType::size(type_)));
        if !tail_record.is_null() {
            // verify_tail checks the flexible portion separately.
            if rt::ok!(ClassType::header_size(type_)) != size {
                {
                    let mut t = rt::room!(usize);
                    rt::temp!(t_2, MessageBuilder);
                    MessageBuilder::position(
                        {
                            error_3::<
                                *const [i8; 7],
                                *const basic_string<i8>,
                                [i8; 21],
                                *mut usize,
                                *const [i8; 25],
                                *mut usize,
                                *mut usize,
                                usize,
                            >(
                                t_2.p(),
                                rt::literal(b"class \0"),
                                name,
                                rt::literal(b": C++ fixed size is \0"),
                                &raw mut size,
                                rt::literal(b", Torque header size is \0"),
                                {
                                    t = rt::ok!(ClassType::header_size(type_));
                                    &raw mut t
                                },
                            );
                            t_2.live()
                        },
                        ClassType::get_position(type_),
                    );
                }
            }
        } else if torque_size.base.base.base.base.base.has_value() {
            if *optional::<usize>::deref_mut(&raw mut torque_size) != size
                || rt::ok!(ClassType::header_size(type_)) != size
            {
                {
                    rt::temp!(t, MessageBuilder);
                    MessageBuilder::position(
                        {
                            error_i8_2::<
                                7,
                                *const basic_string<i8>,
                                13,
                                usize,
                                10,
                                *mut usize,
                                11,
                                *mut usize,
                                *mut usize,
                            >(
                                t.p(),
                                rt::literal(b"class \0"),
                                name,
                                rt::literal(b": sizeof is \0"),
                                &raw mut size,
                                rt::literal(b" in C++, \0"),
                                optional::<usize>::deref_mut(&raw mut torque_size),
                                rt::literal(b" in Torque\0"),
                            );
                            t.live()
                        },
                        ClassType::get_position(type_),
                    );
                }
            }
        } else {
            // A named array extent can leave a fixed C++ layout dynamic in Torque.
            // Its element, offset, and total class size still constrain the field.
            let last_is_named_const_array = !VectorField::empty(torque_fields)
                && OptionalStorageBaseClassFieldIndexInfo::has_value_3(
                    &raw const (*VectorField::back_const(torque_fields)).index.base.base.base.base.base,
                )
                && (*VectorField::back_const(torque_fields)).index_is_constant
                && !constant_index_extent(VectorField::back_const(torque_fields)).base.base.base.base.base.has_value();
            let last_json: *const MapJsonValue = if VectorJsonObject::empty(json_fields) {
                std::ptr::null::<MapJsonValue>()
            } else {
                *VectorJsonObject::back(json_fields)
            };
            if !last_is_named_const_array || last_json.is_null() {
                {
                    rt::temp!(t, MessageBuilder);
                    MessageBuilder::position(
                        {
                            error_i8_6::<7, *const basic_string<i8>, 58, *const basic_string<i8>>(
                                t.p(),
                                rt::literal(b"class \0"),
                                name,
                                rt::literal(b": C++ layout is fixed-size but the Torque size is dynamic\0"),
                            );
                            t.live()
                        },
                        ClassType::get_position(type_),
                    );
                }
            } else {
                let mut last_offset: usize = {
                    rt::temp!(t, basic_string<i8>);
                    rt::ok!(require_size(
                        last_json,
                        {
                            <basic_string<i8>>::construct_with_s(t.p(), c"offset".as_ptr(), rt::zeroed!(allocator<i8>));
                            t.live()
                        },
                        name
                    ))
                };
                let last_size: usize = {
                    rt::temp!(t, basic_string<i8>);
                    rt::ok!(require_size(
                        last_json,
                        {
                            <basic_string<i8>>::construct_with_s(t.p(), c"size".as_ptr(), rt::zeroed!(allocator<i8>));
                            t.live()
                        },
                        name
                    ))
                };
                if rt::ok!(ClassType::header_size(type_)) != last_offset || last_offset.wrapping_add(last_size) != size
                {
                    {
                        let mut t = rt::room!(usize);
                        let mut t_2 = rt::room!(usize);
                        rt::temp!(t_3, MessageBuilder);
                        MessageBuilder::position(
                            {
                                error_ref::<
                                    7,
                                    65,
                                    *mut usize,
                                    5,
                                    usize,
                                    13,
                                    [i8; 5],
                                    *mut usize,
                                    usize,
                                    *mut usize,
                                    usize,
                                >(
                                    t_3.p(),
                                    rt::literal(b"class \0"),
                                    name,
                                    rt::literal(b": the named-constant-extent array must span the C++ layout from \0"),
                                    {
                                        t = rt::ok!(ClassType::header_size(type_));
                                        &raw mut t
                                    },
                                    rt::literal(b" to \0"),
                                    &raw mut size,
                                    rt::literal(b", but spans \0"),
                                    &raw mut last_offset,
                                    rt::literal(b" to \0"),
                                    {
                                        t_2 = last_offset.wrapping_add(last_size);
                                        &raw mut t_2
                                    },
                                );
                                t_3.live()
                            },
                            ClassType::get_position(type_),
                        );
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn verify_field(
        this: *mut Self,
        class_name: *const basic_string<i8>,
        field: *const Field,
        record: *const MapJsonValue,
    ) {
        rt::local!(name, basic_string<i8>);
        rt::ok!(torque_field_name(name, record, class_name));
        let _name = rt::guard(name);
        let mut context = rt::room!(basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            add_move_str(
                &raw mut context,
                {
                    add_move(
                        t_5.p(),
                        {
                            add_move_str(
                                t_2.p(),
                                {
                                    add_move(
                                        t_3.p(),
                                        {
                                            add_str_string(t.p(), class_name, c".".as_ptr());
                                            t.live()
                                        },
                                        name,
                                    );
                                    t_3.live()
                                },
                                c" (member ".as_ptr(),
                            );
                            t_2.live()
                        },
                        rt::ok!(require_string(
                            record,
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t_4.p(),
                                    c"cpp_name".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_4.live()
                            },
                            name
                        )),
                    );
                    t_5.live()
                },
                c")".as_ptr(),
            );
        }
        let _context = rt::guard(&raw mut context);
        if !eq(&raw const (*field).name_and_type.name, name) {
            {
                rt::temp!(t, MessageBuilder);
                MessageBuilder::position(
                    {
                        error_i8_3::<
                            7,
                            *mut basic_string<i8>,
                            19,
                            *const basic_string<i8>,
                            6,
                            *mut basic_string<i8>,
                            *const basic_string<i8>,
                        >(
                            t.p(),
                            rt::literal(b"field \0"),
                            &raw mut context,
                            rt::literal(b": Torque declares \0"),
                            &raw const (*field).name_and_type.name,
                            rt::literal(b" here\0"),
                        );
                        t.live()
                    },
                    (*field).pos,
                );
            }
            return;
        }
        if OptionalStorageBaseClassFieldIndexInfo::has_value_3(&raw const (*field).index.base.base.base.base.base)
            && !(*field).index_is_constant
        {
            {
                rt::temp!(t, MessageBuilder);
                MessageBuilder::position(
                    {
                        error_i8_6::<7, *mut basic_string<i8>, 52, *mut basic_string<i8>>(
                            t.p(),
                            rt::literal(b"field \0"),
                            &raw mut context,
                            rt::literal(b": indexed in Torque but a fixed-offset field in C++\0"),
                        );
                        t.live()
                    },
                    (*field).pos,
                );
            }
            return;
        }
        let mut offset: usize = {
            rt::temp!(t, basic_string<i8>);
            rt::ok!(require_size(
                record,
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"offset".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                &raw const context
            ))
        };
        if !(*field).offset.base.base.base.base.base.has_value()
            || *optional::<usize>::deref(&raw const (*field).offset) != offset
        {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, MessageBuilder);
                MessageBuilder::position(
                    {
                        error_i8_2::<
                            7,
                            *mut basic_string<i8>,
                            13,
                            usize,
                            10,
                            *mut basic_string<i8>,
                            11,
                            *mut usize,
                            basic_string<i8>,
                        >(
                            t_2.p(),
                            rt::literal(b"field \0"),
                            &raw mut context,
                            rt::literal(b": offset is \0"),
                            &raw mut offset,
                            rt::literal(b" in C++, \0"),
                            {
                                if (*field).offset.base.base.base.base.base.has_value() {
                                    to_string_usize(t.p(), *optional::<usize>::deref(&raw const (*field).offset));
                                } else {
                                    <basic_string<i8>>::construct_with_s(
                                        t.p(),
                                        c"dynamic".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                }
                                t.live()
                            },
                            rt::literal(b" in Torque\0"),
                        );
                        t_2.live()
                    },
                    (*field).pos,
                );
            }
        }
        let mut size: usize = {
            rt::temp!(t, basic_string<i8>);
            rt::ok!(require_size(
                record,
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"size".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                &raw const context
            ))
        };
        let mut extent: usize = 1;
        if {
            rt::temp!(t, basic_string<i8>);
            !lookup(record, {
                <basic_string<i8>>::construct_with_s(t.p(), c"array_extent".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            })
            .is_null()
        } {
            {
                rt::temp!(t, basic_string<i8>);
                extent = rt::ok!(require_size(
                    record,
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"array_extent".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    &raw const context
                ));
            }
            if !OptionalStorageBaseClassFieldIndexInfo::has_value_3(&raw const (*field).index.base.base.base.base.base)
                || !(*field).index_is_constant
            {
                {
                    rt::temp!(t, MessageBuilder);
                    MessageBuilder::position(
                        {
                            error_i8_3::<7, *mut basic_string<i8>, 6, *mut usize, 33, *mut basic_string<i8>, *mut usize>(
                                t.p(),
                                rt::literal(b"field \0"),
                                &raw mut context,
                                rt::literal(b": a [\0"),
                                &raw mut extent,
                                rt::literal(b"] array in C++ but not in Torque\0"),
                            );
                            t.live()
                        },
                        (*field).pos,
                    );
                }
            } else {
                let mut torque_extent: optional<usize> = constant_index_extent(field);
                if torque_extent.base.base.base.base.base.has_value()
                    && *optional::<usize>::deref_mut(&raw mut torque_extent) != extent
                {
                    // Torque does not expose the value of a named constant in this AST.
                    {
                        rt::temp!(t, MessageBuilder);
                        MessageBuilder::position(
                            {
                                error_i8_2::<
                                    7,
                                    *mut basic_string<i8>,
                                    6,
                                    usize,
                                    18,
                                    *mut usize,
                                    12,
                                    *mut usize,
                                    *mut usize,
                                >(
                                    t.p(),
                                    rt::literal(b"field \0"),
                                    &raw mut context,
                                    rt::literal(b": a [\0"),
                                    &raw mut extent,
                                    rt::literal(b"] array in C++, [\0"),
                                    optional::<usize>::deref_mut(&raw mut torque_extent),
                                    rt::literal(b"] in Torque\0"),
                                );
                                t.live()
                            },
                            (*field).pos,
                        );
                    }
                }
            }
        } else if OptionalStorageBaseClassFieldIndexInfo::has_value_3(
            &raw const (*field).index.base.base.base.base.base,
        ) {
            {
                rt::temp!(t, MessageBuilder);
                MessageBuilder::position(
                    {
                        error_i8_6::<7, *mut basic_string<i8>, 38, *mut basic_string<i8>>(
                            t.p(),
                            rt::literal(b"field \0"),
                            &raw mut context,
                            rt::literal(b": indexed in Torque but scalar in C++\0"),
                        );
                        t.live()
                    },
                    (*field).pos,
                );
            }
        }
        let element_size: usize = {
            rt::temp!(t, TupleStringBasicStringUsize);
            *get_move::<usize, basic_string<i8>>({
                rt::ok!(Field::get_field_size_information(t.p(), field));
                t.live()
            })
        };
        if element_size.wrapping_mul(extent) != size {
            {
                let mut t = rt::room!(usize);
                rt::temp!(t_2, MessageBuilder);
                MessageBuilder::position(
                    {
                        error_i8_2::<7, *mut basic_string<i8>, 3, usize, 18, *mut usize, 11, *mut usize, usize>(
                            t_2.p(),
                            rt::literal(b"field \0"),
                            &raw mut context,
                            rt::literal(b": \0"),
                            &raw mut size,
                            rt::literal(b" byte(s) in C++, \0"),
                            {
                                t = element_size.wrapping_mul(extent);
                                &raw mut t
                            },
                            rt::literal(b" in Torque\0"),
                        );
                        t_2.live()
                    },
                    (*field).pos,
                );
            }
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::ok!(Self::verify_category(this, &raw const context, field, record, {
                <basic_string<i8>>::construct_with_s(t.p(), c"storage".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            }));
        }
        rt::ok!(Self::verify_bit_fields(this, &raw const context, field, record));
        rt::ok!(Self::verify_flags(this, &raw const context, field, record));
    }

    /// Check the individual bit fields, not just the member holding them. The
    /// @cppScope asserts already compare the .tq declaration against the
    /// C++ BitField aliases, but nothing else checks that the layout JSON agrees
    /// with both.
    #[inline]
    pub unsafe fn verify_bit_fields(
        this: *mut Self,
        context: *const basic_string<i8>,
        field: *const Field,
        record: *const MapJsonValue,
    ) {
        let storage: *const JsonValue = {
            rt::temp!(t, basic_string<i8>);
            lookup(record, {
                <basic_string<i8>>::construct_with_s(t.p(), c"storage".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            })
        };
        if storage.is_null() || !JsonValue::is_object(storage) {
            return;
        }
        let s: *const MapJsonValue = JsonValue::to_object(storage);
        let kind: *const JsonValue = {
            rt::temp!(t, basic_string<i8>);
            lookup(s, {
                <basic_string<i8>>::construct_with_s(t.p(), c"kind".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            })
        };
        if kind.is_null() || !JsonValue::is_string(kind) || !is_bit_field_kind(JsonValue::to_string(kind)) {
            return;
        }
        let smi: bool = eq_str(JsonValue::to_string(kind), c"smi_bitfield".as_ptr());
        // Groups stored as Smis have type SmiTagged<Struct> in Torque.
        let mut struct_type = (*field).name_and_type.type_;
        if smi {
            let unwrapped: optional<*const Type> =
                Type::match_unary_generic(struct_type, rt::ok!(TypeOracle::get_smi_tagged_generic()));
            struct_type =
                optional::<*const Type>::value_or_type(&raw const unwrapped, &mut std::ptr::null_mut::<rt::c_void>());
        }
        let type_: *const BitFieldStructType = BitFieldStructType::dynamic_cast(struct_type as *const TypeBase);
        if type_.is_null() {
            {
                let mut t = rt::room!(*const i8);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, MessageBuilder);
                MessageBuilder::position(
                    {
                        error_i8_2::<
                            7,
                            *const basic_string<i8>,
                            21,
                            *const i8,
                            9,
                            *mut basic_string<i8>,
                            11,
                            *const i8,
                            basic_string<i8>,
                        >(
                            t_3.p(),
                            rt::literal(b"field \0"),
                            context,
                            rt::literal(b": a bit field group \0"),
                            {
                                t = if smi { c"in a Smi ".as_ptr() } else { rt::EMPTY.as_ptr() };
                                &raw mut t
                            },
                            rt::literal(b"in C++, \0"),
                            {
                                rt::ok!(Type::to_string(t_2.p(), (*field).name_and_type.type_));
                                t_2.live()
                            },
                            rt::literal(b" in Torque\0"),
                        );
                        t_3.live()
                    },
                    (*field).pos,
                );
            }
            return;
        }
        rt::local!(struct_name, basic_string<i8>);
        rt::ok!(torque_bit_field_struct_name(struct_name, s, context));
        let _struct_name = rt::guard(struct_name);
        if !eq(BitFieldStructType::name(type_), struct_name) {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, MessageBuilder);
                MessageBuilder::position(
                    {
                        error_3::<
                            *const [i8; 7],
                            *const basic_string<i8>,
                            [i8; 30],
                            *const basic_string<i8>,
                            *const [i8; 15],
                            *const basic_string<i8>,
                            *const basic_string<i8>,
                            *const basic_string<i8>,
                        >(
                            t_2.p(),
                            rt::literal(b"field \0"),
                            context,
                            rt::literal(b": the C++ bit field group is \0"),
                            rt::ok!(require_string(
                                s,
                                {
                                    <basic_string<i8>>::construct_with_s(
                                        t.p(),
                                        c"name".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t.live()
                                },
                                context
                            )),
                            rt::literal(b", Torque uses \0"),
                            BitFieldStructType::name(type_),
                        );
                        t_2.live()
                    },
                    (*field).pos,
                );
            }
            return;
        }
        let bits: *const JsonValue = {
            rt::temp!(t, basic_string<i8>);
            rt::ok!(require(
                s,
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"bits".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                context
            ))
        };
        if !JsonValue::is_array(bits) {
            {
                report_error_i8_5::<14, *const basic_string<i8>, 25, *const basic_string<i8>>(
                    rt::literal(b"layout JSON: \0"),
                    context,
                    rt::literal(b": \"bits\" is not an array\0"),
                );
                return rt::nothing();
            };
        }
        let torque_bits: *const VectorBitField = BitFieldStructType::fields(type_);
        if VectorJsonValue_2::size(JsonValue::to_array(bits)) != VectorBitField::size(torque_bits) {
            {
                let mut t = rt::room!(usize);
                let mut t_2 = rt::room!(usize);
                rt::temp!(t_3, MessageBuilder);
                MessageBuilder::position(
                    {
                        error_3::<
                            *const [i8; 7],
                            *const basic_string<i8>,
                            [i8; 16],
                            *mut usize,
                            *const [i8; 27],
                            *mut usize,
                            usize,
                            usize,
                        >(
                            t_3.p(),
                            rt::literal(b"field \0"),
                            context,
                            rt::literal(b": C++ declares \0"),
                            {
                                t = VectorJsonValue_2::size(JsonValue::to_array(bits));
                                &raw mut t
                            },
                            rt::literal(b" bit field(s), Torque has \0"),
                            {
                                t_2 = VectorBitField::size(torque_bits);
                                &raw mut t_2
                            },
                        );
                        t_3.live()
                    },
                    BitFieldStructType::get_position(type_),
                );
            }
            return;
        }
        let mut i: usize = 0;
        while i < VectorBitField::size(torque_bits) {
            'next: {
                let bit: *const JsonValue = VectorJsonValue_2::index_const(JsonValue::to_array(bits), i);
                if !JsonValue::is_object(bit) {
                    {
                        report_error_i8_5::<14, *const basic_string<i8>, 29, *const basic_string<i8>>(
                            rt::literal(b"layout JSON: \0"),
                            context,
                            rt::literal(b": bit field is not an object\0"),
                        );
                        return rt::nothing();
                    };
                }
                let b: *const MapJsonValue = JsonValue::to_object(bit);
                let mut num_bits: usize = {
                    rt::temp!(t, basic_string<i8>);
                    rt::ok!(require_size(
                        b,
                        {
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
                                c"num_bits".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        },
                        context
                    ))
                };
                rt::local!(name, basic_string<i8>);
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::ok!(torque_bit_field_name(
                        name,
                        rt::ok!(require_string(
                            b,
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t.p(),
                                    c"cpp_name".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            },
                            context
                        )),
                        num_bits,
                        context
                    ));
                }
                let _name = rt::guard(name);
                let torque_bit: *const BitField = VectorBitField::index_const(torque_bits, i);
                if !eq(&raw const (*torque_bit).name_and_type.name, name) {
                    {
                        rt::temp!(t, MessageBuilder);
                        MessageBuilder::position(
                            {
                                error_2::<
                                    *const [i8; 7],
                                    *const basic_string<i8>,
                                    [i8; 17],
                                    *mut usize,
                                    [i8; 5],
                                    *mut basic_string<i8>,
                                    [i8; 19],
                                    *const basic_string<i8>,
                                >(
                                    t.p(),
                                    rt::literal(b"field \0"),
                                    context,
                                    rt::literal(b": C++ bit field \0"),
                                    &raw mut i,
                                    rt::literal(b" is \0"),
                                    name,
                                    rt::literal(b", Torque declares \0"),
                                    &raw const (*torque_bit).name_and_type.name,
                                );
                                t.live()
                            },
                            (*torque_bit).pos,
                        );
                    }
                    break 'next;
                }
                let mut offset: usize = {
                    rt::temp!(t, basic_string<i8>);
                    rt::ok!(require_size(
                        b,
                        {
                            <basic_string<i8>>::construct_with_s(t.p(), c"offset".as_ptr(), rt::zeroed!(allocator<i8>));
                            t.live()
                        },
                        context
                    ))
                };
                if (*torque_bit).offset as usize != offset || (*torque_bit).num_bits as usize != num_bits {
                    {
                        rt::temp!(t, MessageBuilder);
                        MessageBuilder::position(
                            {
                                error_string(
                                    t.p(),
                                    rt::literal(b"bit field \0"),
                                    context,
                                    rt::literal(b".\0"),
                                    name,
                                    rt::literal(b": \0"),
                                    &raw mut num_bits,
                                    rt::literal(b" bit(s) at \0"),
                                    &raw mut offset,
                                    rt::literal(b" in C++, \0"),
                                    &raw const (*torque_bit).num_bits,
                                    rt::literal(b" at \0"),
                                    &raw const (*torque_bit).offset,
                                    rt::literal(b" in Torque\0"),
                                );
                                t.live()
                            },
                            (*torque_bit).pos,
                        );
                    }
                }
            }
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn verify_tail(
        this: *mut Self,
        class_name: *const basic_string<i8>,
        field: *const Field,
        class_record: *const MapJsonValue,
        record: *const MapJsonValue,
    ) {
        rt::local!(name, basic_string<i8>);
        rt::ok!(torque_field_name(name, record, class_name));
        let _name = rt::guard(name);
        let mut context = rt::room!(basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            add_move_str(
                &raw mut context,
                {
                    add_move(
                        t_5.p(),
                        {
                            add_move_str(
                                t_2.p(),
                                {
                                    add_move(
                                        t_3.p(),
                                        {
                                            add_str_string(t.p(), class_name, c".".as_ptr());
                                            t.live()
                                        },
                                        name,
                                    );
                                    t_3.live()
                                },
                                c" (member ".as_ptr(),
                            );
                            t_2.live()
                        },
                        rt::ok!(require_string(
                            record,
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t_4.p(),
                                    c"cpp_name".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_4.live()
                            },
                            name
                        )),
                    );
                    t_5.live()
                },
                c")".as_ptr(),
            );
        }
        let _context = rt::guard(&raw mut context);
        if !eq(&raw const (*field).name_and_type.name, name) {
            {
                rt::temp!(t, MessageBuilder);
                MessageBuilder::position(
                    {
                        error_i8_3::<
                            6,
                            *mut basic_string<i8>,
                            19,
                            *const basic_string<i8>,
                            6,
                            *mut basic_string<i8>,
                            *const basic_string<i8>,
                        >(
                            t.p(),
                            rt::literal(b"tail \0"),
                            &raw mut context,
                            rt::literal(b": Torque declares \0"),
                            &raw const (*field).name_and_type.name,
                            rt::literal(b" here\0"),
                        );
                        t.live()
                    },
                    (*field).pos,
                );
            }
            return;
        }
        if !OptionalStorageBaseClassFieldIndexInfo::has_value_3(&raw const (*field).index.base.base.base.base.base)
            || (*field).index_is_constant
        {
            {
                rt::temp!(t, MessageBuilder);
                MessageBuilder::position(
                    {
                        error_i8_6::<6, *mut basic_string<i8>, 60, *mut basic_string<i8>>(
                            t.p(),
                            rt::literal(b"tail \0"),
                            &raw mut context,
                            rt::literal(b": a flexible tail in C++ but not an indexed field in Torque\0"),
                        );
                        t.live()
                    },
                    (*field).pos,
                );
            }
            return;
        }
        let mut offset: usize = {
            rt::temp!(t, basic_string<i8>);
            rt::ok!(require_size(
                record,
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"offset".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                &raw const context
            ))
        };
        if !(*field).offset.base.base.base.base.base.has_value()
            || *optional::<usize>::deref(&raw const (*field).offset) != offset
        {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, MessageBuilder);
                MessageBuilder::position(
                    {
                        error_i8_2::<
                            6,
                            *mut basic_string<i8>,
                            13,
                            usize,
                            10,
                            *mut basic_string<i8>,
                            11,
                            *mut usize,
                            basic_string<i8>,
                        >(
                            t_2.p(),
                            rt::literal(b"tail \0"),
                            &raw mut context,
                            rt::literal(b": starts at \0"),
                            &raw mut offset,
                            rt::literal(b" in C++, \0"),
                            {
                                if (*field).offset.base.base.base.base.base.has_value() {
                                    to_string_usize(t.p(), *optional::<usize>::deref(&raw const (*field).offset));
                                } else {
                                    <basic_string<i8>>::construct_with_s(
                                        t.p(),
                                        c"dynamic offset".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                }
                                t.live()
                            },
                            rt::literal(b" in Torque\0"),
                        );
                        t_2.live()
                    },
                    (*field).pos,
                );
            }
        }
        let mut element_size: usize = {
            rt::temp!(t, basic_string<i8>);
            rt::ok!(require_size(
                record,
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"element_size".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                &raw const context
            ))
        };
        let mut torque_element_size: usize = {
            rt::temp!(t, TupleStringBasicStringUsize);
            *get_move::<usize, basic_string<i8>>({
                rt::ok!(Field::get_field_size_information(t.p(), field));
                t.live()
            })
        };
        if torque_element_size != element_size {
            {
                rt::temp!(t, MessageBuilder);
                MessageBuilder::position(
                    {
                        error_i8_2::<6, *mut basic_string<i8>, 19, usize, 10, *mut usize, 11, *mut usize, *mut usize>(
                            t.p(),
                            rt::literal(b"tail \0"),
                            &raw mut context,
                            rt::literal(b": element size is \0"),
                            &raw mut element_size,
                            rt::literal(b" in C++, \0"),
                            &raw mut torque_element_size,
                            rt::literal(b" in Torque\0"),
                        );
                        t.live()
                    },
                    (*field).pos,
                );
            }
        }
        let length: *const basic_string<i8> = rt::ok!(annotation_argument(
            class_record,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"V8_TQ_TAIL_LENGTH".as_ptr(),
                __size: 17,
                _of: std::marker::PhantomData
            },
            &raw const context
        ));
        // Parsed nodes and parse errors take the Torque field's position.
        rt::local!(position_scope, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
        ContextualVariableScope::<CurrentSourcePosition, SourcePosition>::construct_from_source_position(
            position_scope,
            &raw const (*field).pos,
        );
        let _position_scope = rt::guard(position_scope);
        rt::local!(expected_key, basic_string<i8>);
        rt::ok!(expression_key(expected_key, rt::ok!(parse_torque_expression(length))));
        let _expected_key = rt::guard(expected_key);
        rt::local!(torque_key, basic_string<i8>);
        rt::ok!(expression_key(torque_key, (*optional::<ClassFieldIndexInfo>::arrow(&raw const (*field).index)).expr));
        let _torque_key = rt::guard(torque_key);
        if !eq(torque_key, expected_key) {
            {
                rt::temp!(t, MessageBuilder);
                MessageBuilder::position(
                    {
                        error_i8_3::<
                            6,
                            *mut basic_string<i8>,
                            14,
                            *const basic_string<i8>,
                            54,
                            *mut basic_string<i8>,
                            *const basic_string<i8>,
                        >(
                            t.p(),
                            rt::literal(b"tail \0"),
                            &raw mut context,
                            rt::literal(b": indexed by \0"),
                            length,
                            rt::literal(b" in C++, but Torque uses a different index expression\0"),
                        );
                        t.live()
                    },
                    (*field).pos,
                );
            }
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::ok!(Self::verify_category(this, &raw const context, field, record, {
                <basic_string<i8>>::construct_with_s(t.p(), c"element_storage".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            }));
        }
    }

    #[inline]
    pub unsafe fn verify_category(
        this: *mut Self,
        context: *const basic_string<i8>,
        field: *const Field,
        record: *const MapJsonValue,
        key: *const basic_string<i8>,
    ) {
        let storage_value: *const JsonValue = rt::ok!(require(record, key, context));
        if !JsonValue::is_object(storage_value) {
            {
                report_error_i8_2::<
                    14,
                    *const basic_string<i8>,
                    4,
                    *const basic_string<i8>,
                    19,
                    *const basic_string<i8>,
                    *const basic_string<i8>,
                >(
                    rt::literal(b"layout JSON: \0"),
                    context,
                    rt::literal(b": \"\0"),
                    key,
                    rt::literal(b"\" is not an object\0"),
                );
                return rt::nothing();
            };
        }
        let storage: *const MapJsonValue = JsonValue::to_object(storage_value);
        let kind: *const basic_string<i8> = {
            rt::temp!(t, basic_string<i8>);
            rt::ok!(require_string(
                storage,
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"kind".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                context
            ))
        };
        let mut expected: optional<StorageCategory> = category_of_storage_kind(kind);
        if !expected.base.base.base.base.base.has_value() {
            {
                report_error_i8_2::<
                    14,
                    *const basic_string<i8>,
                    25,
                    *const basic_string<i8>,
                    2,
                    *const basic_string<i8>,
                    *const basic_string<i8>,
                >(
                    rt::literal(b"layout JSON: \0"),
                    context,
                    rt::literal(b": unknown storage kind \"\0"),
                    kind,
                    rt::literal(b"\"\0"),
                );
                return rt::nothing();
            };
        }
        let actual: StorageCategory = rt::ok!(category_of_torque_type((*field).name_and_type.type_));
        if actual != *optional::<StorageCategory>::deref_mut(&raw mut expected) {
            {
                let mut t = rt::room!(basic_string_view<i8, CharTraitsI8>);
                let mut t_3 = rt::room!(basic_string_view<i8, CharTraitsI8>);
                rt::temp!(t_2, MessageBuilder);
                MessageBuilder::position(
                    {
                        rt::ok!(error_string_view(
                            t_2.p(),
                            rt::literal(b"field \0"),
                            context,
                            rt::literal(b": \0"),
                            {
                                t = category_name(*optional::<StorageCategory>::deref_mut(&raw mut expected));
                                &raw mut t
                            },
                            rt::literal(b" storage in C++, but the Torque type \0"),
                            (*field).name_and_type.type_,
                            rt::literal(b" is \0"),
                            {
                                t_3 = category_name(actual);
                                &raw mut t_3
                            }
                        ));
                        t_2.live()
                    },
                    (*field).pos,
                );
            }
        }
    }

    #[inline]
    pub unsafe fn verify_flags(
        this: *mut Self,
        context: *const basic_string<i8>,
        field: *const Field,
        record: *const MapJsonValue,
    ) {
        let is_const: bool = rt::ok!(has_annotation(
            record,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"V8_TQ_CONST".as_ptr(),
                __size: 11,
                _of: std::marker::PhantomData
            },
            context
        ));
        if (*field).const_qualified != is_const {
            {
                let mut t = rt::room!(*const i8);
                let mut t_2 = rt::room!(*const i8);
                rt::temp!(t_3, MessageBuilder);
                MessageBuilder::position(
                    {
                        error_i8_2::<
                            7,
                            *const basic_string<i8>,
                            3,
                            *const i8,
                            10,
                            *mut *const i8,
                            11,
                            *const i8,
                            *const i8,
                        >(
                            t_3.p(),
                            rt::literal(b"field \0"),
                            context,
                            rt::literal(b": \0"),
                            {
                                t = if is_const { c"const".as_ptr() } else { c"not const".as_ptr() };
                                &raw mut t
                            },
                            rt::literal(b" in C++, \0"),
                            {
                                t_2 = if (*field).const_qualified { c"const".as_ptr() } else { c"not const".as_ptr() };
                                &raw mut t_2
                            },
                            rt::literal(b" in Torque\0"),
                        );
                        t_3.live()
                    },
                    (*field).pos,
                );
            }
        }
        let synchronization: FieldSynchronization = rt::ok!(read_synchronization(record, context));
        if (*field).synchronization != synchronization {
            {
                let mut t = rt::room!(basic_string_view<i8, CharTraitsI8>);
                let mut t_2 = rt::room!(basic_string_view<i8, CharTraitsI8>);
                rt::temp!(t_3, MessageBuilder);
                MessageBuilder::position(
                    {
                        error_i8_2::<
                            7,
                            *const basic_string<i8>,
                            22,
                            basic_string_view<i8, CharTraitsI8>,
                            10,
                            *mut basic_string_view<i8, CharTraitsI8>,
                            11,
                            basic_string_view<i8, CharTraitsI8>,
                            basic_string_view<i8, CharTraitsI8>,
                        >(
                            t_3.p(),
                            rt::literal(b"field \0"),
                            context,
                            rt::literal(b": synchronization is \0"),
                            {
                                t = synchronization_name(synchronization);
                                &raw mut t
                            },
                            rt::literal(b" in C++, \0"),
                            {
                                t_2 = synchronization_name((*field).synchronization);
                                &raw mut t_2
                            },
                            rt::literal(b" in Torque\0"),
                        );
                        t_3.live()
                    },
                    (*field).pos,
                );
            }
        }
        let mut custom_weak: bool = rt::ok!(has_annotation(
            record,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"V8_TQ_CUSTOM_WEAK".as_ptr(),
                __size: 17,
                _of: std::marker::PhantomData
            },
            context
        ));
        if (*field).custom_weak_marking != custom_weak {
            {
                rt::temp!(t, MessageBuilder);
                MessageBuilder::position(
                    {
                        error_i8_2::<7, *const basic_string<i8>, 43, bool, 15, *const bool, 2, *mut bool, *const bool>(
                            t.p(),
                            rt::literal(b"field \0"),
                            context,
                            rt::literal(b": @customWeakMarking differs between C++ (\0"),
                            &raw mut custom_weak,
                            rt::literal(b") and Torque (\0"),
                            &raw const (*field).custom_weak_marking,
                            rt::literal(b")\0"),
                        );
                        t.live()
                    },
                    (*field).pos,
                );
            }
        }
    }
}

impl rt::Destroy for LayoutVerifier {
    #[inline(always)]
    unsafe fn destroy(this: *mut LayoutVerifier) { LayoutVerifier::destroy(this) }
}

pub trait Call: Sized {
    unsafe fn call(this: *const Self, base: *const basic_string<i8>) -> bool;
}

impl Call for VerifyClassClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, base: *const basic_string<i8>) -> bool { VerifyClassClosure::call(this, base) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LayoutImporter {
    pub records_by_cpp_name: MapJsonObject,
    pub records_by_torque_name: MapJsonObject,
    pub positions: MapStringMapSourcePosition,
    /// Bitfield structs declared in .tq or imported from JSON, indexed by name.
    pub bit_field_structs: MapBitFieldStructDeclaration,
    pub new_bit_field_structs: VectorDeclarationPtrAllocator,
    pub source_ids: MapSourceId,
}

impl LayoutImporter {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MapJsonObject::construct(&raw mut (*this).records_by_cpp_name);
        MapJsonObject::construct(&raw mut (*this).records_by_torque_name);
        MapStringMapSourcePosition::construct(&raw mut (*this).positions);
        MapBitFieldStructDeclaration::construct(&raw mut (*this).bit_field_structs);
        (*this).new_bit_field_structs = VectorDeclarationPtrAllocator::new();
        MapSourceId::construct(&raw mut (*this).source_ids);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MapSourceId::destroy_9(&raw mut (*this).source_ids);
        VectorDeclarationPtrAllocator::destroy_3(&raw mut (*this).new_bit_field_structs);
        MapBitFieldStructDeclaration::destroy_9(&raw mut (*this).bit_field_structs);
        MapStringMapSourcePosition::destroy_string(&raw mut (*this).positions);
        MapJsonObject::destroy_9(&raw mut (*this).records_by_torque_name);
        MapJsonObject::destroy_9(&raw mut (*this).records_by_cpp_name);
    }

    #[inline]
    pub unsafe fn run(
        this: *mut Self,
        layout_json_path: *const basic_string<i8>,
        positions_path: *const basic_string<i8>,
    ) {
        rt::local!(document, JsonValue);
        rt::ok!(load_layout_document(document, layout_json_path));
        let _document = rt::guard(document);
        rt::ok!(verify_config(document, layout_json_path));
        rt::local!(records, RecordIndexes);
        rt::ok!(index_records(records, document));
        let _records = rt::guard(records);
        MapJsonObject::assign_move_string(&raw mut (*this).records_by_cpp_name, &raw mut (*records).by_cpp_name);
        MapJsonObject::assign_move_string(&raw mut (*this).records_by_torque_name, &raw mut (*records).by_torque_name);
        if !<basic_string<i8>>::empty(positions_path) {
            rt::ok!(Self::load_positions(this, positions_path));
        }
        Self::collect_bit_field_structs(this, Ast::declarations(ContextualVariable::<CurrentAst, Ast>::get()));
        rt::ok!(Self::import(this, Ast::declarations(ContextualVariable::<CurrentAst, Ast>::get())));
        // Appended after the walk: import() iterates the same declaration vector.
        let declarations: *mut VectorDeclarationPtrAllocator =
            Ast::declarations(ContextualVariable::<CurrentAst, Ast>::get());
        VectorDeclarationPtrAllocator::insert_with_last_declaration(
            declarations,
            __wrap_iter::<*const *mut Declaration>::from_ptr(VectorDeclarationPtrAllocator::end(declarations)),
            VectorDeclarationPtrAllocator::begin(&raw mut (*this).new_bit_field_structs),
            VectorDeclarationPtrAllocator::end(&raw mut (*this).new_bit_field_structs),
        );
        VectorDeclarationPtrAllocator::clear(&raw mut (*this).new_bit_field_structs);
    }

    /// Collect existing bitfield structs before importing the JSON declarations.
    /// Keep the .tq declarations for builds with v8_use_metagen_layouts=false;
    /// when importing, check that they match the JSON before replacing them.
    #[inline]
    pub unsafe fn collect_bit_field_structs(this: *mut Self, declarations: *const VectorDeclarationPtrAllocator) {
        for declaration in rt::values(
            VectorDeclarationPtrAllocator::begin_const(declarations).__i,
            VectorDeclarationPtrAllocator::end_const(declarations).__i,
        ) {
            let ns: *mut NamespaceDeclaration = NamespaceDeclaration::dynamic_cast(declaration as *mut AstNode);
            if !ns.is_null() {
                Self::collect_bit_field_structs(this, &raw const (*ns).declarations);
                continue;
            }
            let mut decl: *mut BitFieldStructDeclaration =
                BitFieldStructDeclaration::dynamic_cast(declaration as *mut AstNode);
            if !decl.is_null() {
                MapBitFieldStructDeclaration::emplace_string_ref::<
                    *mut *mut BitFieldStructDeclaration,
                    *mut *mut BitFieldStructDeclaration,
                    UniquePtrStringValueTypeTreeNodeBitFieldStructDeclaration,
                >(
                    &raw mut (*this).bit_field_structs, &raw mut (*(*decl).base.name).value, &raw mut decl
                );
            }
        }
    }

    #[inline]
    pub unsafe fn import_bit_field_structs(
        this: *mut Self,
        record: *const MapJsonValue,
        cpp_name: *const basic_string<i8>,
        fallback: SourcePosition,
    ) {
        let fields: *const JsonValue = {
            rt::temp!(t, basic_string<i8>);
            lookup(record, {
                <basic_string<i8>>::construct_with_s(t.p(), c"fields".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            })
        };
        if fields.is_null() || !JsonValue::is_array(fields) {
            return;
        }
        let range: *const VectorJsonValue_2 = JsonValue::to_array(fields);
        for field in rt::each(VectorJsonValue_2::begin_const(range).__i, VectorJsonValue_2::end_const(range).__i) {
            if !JsonValue::is_object(field) {
                continue;
            }
            let storage: *const JsonValue = {
                rt::temp!(t, basic_string<i8>);
                lookup(JsonValue::to_object(field), {
                    <basic_string<i8>>::construct_with_s(t.p(), c"storage".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                })
            };
            if storage.is_null() || !JsonValue::is_object(storage) {
                continue;
            }
            let s: *const MapJsonValue = JsonValue::to_object(storage);
            let kind: *const JsonValue = {
                rt::temp!(t, basic_string<i8>);
                lookup(s, {
                    <basic_string<i8>>::construct_with_s(t.p(), c"kind".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                })
            };
            if kind.is_null() || !JsonValue::is_string(kind) || !is_bit_field_kind(JsonValue::to_string(kind)) {
                continue;
            }
            rt::local!(name, basic_string<i8>);
            rt::ok!(torque_bit_field_struct_name(name, s, cpp_name));
            let _name = rt::guard(name);
            let mut position: SourcePosition = {
                rt::temp!(t, basic_string<i8>);
                Self::member_position(
                    this,
                    cpp_name,
                    rt::ok!(require_string(
                        JsonValue::to_object(field),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
                                c"cpp_name".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        },
                        cpp_name
                    )),
                    fallback,
                )
            };
            let it: __map_iterator<TreeIteratorBitFieldStructDeclaration> =
                MapBitFieldStructDeclaration::find_string(&raw mut (*this).bit_field_structs, name);
            if map::eq::<
                basic_string<i8>,
                *mut BitFieldStructDeclaration,
                __tree_node<ValueTypeBitFieldStructDeclaration, PairStringBasicStringConstBitFieldStructDeclaration>,
            >(it, MapBitFieldStructDeclaration::end(&raw mut (*this).bit_field_structs))
            {
                rt::local!(position_scope, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
                ContextualVariableScope::<CurrentSourcePosition, SourcePosition>::construct(
                    position_scope,
                    &raw mut position,
                );
                let _position_scope = rt::guard(position_scope);
                let mut decl: *mut BitFieldStructDeclaration = {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, VectorBitFieldDeclaration);
                    rt::temp!(t_3, OptionalStringBasicString);
                    make_node::<
                        *mut Identifier,
                        *mut TypeExpression,
                        *mut VectorBitFieldDeclaration,
                        *mut OptionalStringBasicString,
                        BitFieldStructDeclaration,
                        VectorBitFieldDeclaration,
                        OptionalStringBasicString,
                    >(
                        make_node_identifier_string({
                            <basic_string<i8>>::construct_copy(t.p(), name);
                            t.live()
                        }),
                        rt::ok!(Self::bit_field_parent(this, cpp_name, s)),
                        {
                            rt::ok!(Self::bit_field_entries(
                                t_2.p(),
                                this,
                                cpp_name,
                                s,
                                std::ptr::null::<VectorSourcePositionAllocator>()
                            ));
                            t_2.live()
                        },
                        {
                            *t_3.p() = OptionalStringBasicString::new();
                            t_3.live()
                        },
                    )
                };
                MapBitFieldStructDeclaration::emplace_string::<*mut *mut BitFieldStructDeclaration>(
                    &raw mut (*this).bit_field_structs,
                    name,
                    &raw mut decl,
                );
                VectorDeclarationPtrAllocator::push_back_move_move_5(
                    &raw mut (*this).new_bit_field_structs,
                    decl as *mut Declaration,
                );
                continue;
            }
            // Declared in .tq, or already imported for another member: build at
            // the C++ position for diagnostics and compare, then rebuild at the
            // Torque position and replace the declaration.
            let mut decl = (*__map_iterator::<TreeIteratorBitFieldStructDeclaration>::arrow(&raw const it)).second;
            rt::scoped!(VectorBitFieldDeclaration, entries = VectorBitFieldDeclaration::new());
            let parent: *mut TypeExpression;
            {
                rt::local!(position_scope, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
                ContextualVariableScope::<CurrentSourcePosition, SourcePosition>::construct(
                    position_scope,
                    &raw mut position,
                );
                let _position_scope = rt::guard(position_scope);
                parent = rt::ok!(Self::bit_field_parent(this, cpp_name, s));
                {
                    rt::temp!(t, VectorBitFieldDeclaration);
                    VectorBitFieldDeclaration::assign_move_vector_move(&raw mut entries, {
                        rt::ok!(Self::bit_field_entries(
                            t.p(),
                            this,
                            cpp_name,
                            s,
                            std::ptr::null::<VectorSourcePositionAllocator>()
                        ));
                        t.live()
                    });
                }
            }
            if !rt::ok!(Self::bit_field_structs_equivalent(this, decl, parent, &raw const entries)) {
                continue;
            }
            rt::scoped!(VectorSourcePositionAllocator, torque_positions = VectorSourcePositionAllocator::new());
            for f in rt::each(
                VectorBitFieldDeclaration::begin(&raw mut (*decl).fields).__i,
                VectorBitFieldDeclaration::end(&raw mut (*decl).fields).__i,
            ) {
                VectorSourcePositionAllocator::push_back_source_position(
                    &raw mut torque_positions,
                    &raw const (*(*f).name_and_type.name).base.pos,
                );
            }
            rt::local!(position_scope, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
            ContextualVariableScope::<CurrentSourcePosition, SourcePosition>::construct(
                position_scope,
                &raw mut (*(decl as *mut AstNode)).pos,
            );
            let _position_scope = rt::guard(position_scope);
            (*decl).parent = rt::ok!(Self::bit_field_parent(this, cpp_name, s));
            {
                rt::temp!(t, VectorBitFieldDeclaration);
                VectorBitFieldDeclaration::assign_move_vector_move(&raw mut (*decl).fields, {
                    rt::ok!(Self::bit_field_entries(t.p(), this, cpp_name, s, &raw const torque_positions));
                    t.live()
                });
            }
        }
    }

    #[inline]
    pub unsafe fn bit_field_structs_equivalent(
        this: *mut Self,
        decl: *const BitFieldStructDeclaration,
        parent: *mut TypeExpression,
        built: *const VectorBitFieldDeclaration,
    ) -> bool {
        rt::local!(position_scope, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
        ContextualVariableScope::<CurrentSourcePosition, SourcePosition>::construct_from_source_position(
            position_scope,
            &raw const (*(decl as *const AstNode)).pos,
        );
        let _position_scope = rt::guard(position_scope);
        let name = &raw const (*(*decl).base.name).value;
        if {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            !eq(
                {
                    rt::ok!(type_expression_key(t.p(), (*decl).parent));
                    t.live()
                },
                {
                    rt::ok!(type_expression_key(t_2.p(), parent));
                    t_2.live()
                },
            )
        } {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, MessageBuilder);
                MessageBuilder::position(
                    {
                        error_3::<
                            *const [i8; 17],
                            *const basic_string<i8>,
                            [i8; 15],
                            *mut basic_string<i8>,
                            *const [i8; 7],
                            *mut basic_string<i8>,
                            basic_string<i8>,
                            basic_string<i8>,
                        >(
                            t_3.p(),
                            rt::literal(b"bitfield struct \0"),
                            name,
                            rt::literal(b": .tq extends \0"),
                            {
                                rt::ok!(type_expression_key(t.p(), (*decl).parent));
                                t.live()
                            },
                            rt::literal(b", C++ \0"),
                            {
                                rt::ok!(type_expression_key(t_2.p(), parent));
                                t_2.live()
                            },
                        );
                        t_3.live()
                    },
                    (*(decl as *const AstNode)).pos,
                );
            }
            return false;
        }
        if VectorBitFieldDeclaration::size(&raw const (*decl).fields) != VectorBitFieldDeclaration::size(built) {
            {
                let mut t = rt::room!(usize);
                let mut t_2 = rt::room!(usize);
                rt::temp!(t_3, MessageBuilder);
                MessageBuilder::position(
                    {
                        error_3::<
                            *const [i8; 17],
                            *const basic_string<i8>,
                            [i8; 16],
                            *mut usize,
                            *const [i8; 16],
                            *mut usize,
                            usize,
                            usize,
                        >(
                            t_3.p(),
                            rt::literal(b"bitfield struct \0"),
                            name,
                            rt::literal(b": .tq declares \0"),
                            {
                                t = VectorBitFieldDeclaration::size(&raw const (*decl).fields);
                                &raw mut t
                            },
                            rt::literal(b" field(s), C++ \0"),
                            {
                                t_2 = VectorBitFieldDeclaration::size(built);
                                &raw mut t_2
                            },
                        );
                        t_3.live()
                    },
                    (*(decl as *const AstNode)).pos,
                );
            }
            return false;
        }
        let mut equivalent = true;
        let mut offset: isize = 0;
        let mut i: usize = 0;
        while i < VectorBitFieldDeclaration::size(built) {
            {
                offset = if (*VectorBitFieldDeclaration::index_const(&raw const (*decl).fields, i)).offset.to_bool() {
                    *optional::<i32>::deref(
                        &raw const (*VectorBitFieldDeclaration::index_const(&raw const (*decl).fields, i)).offset,
                    ) as isize
                } else {
                    offset
                };
                let mut a = rt::room!(basic_string<i8>);
                rt::ok!(Self::bit_field_key(
                    &raw mut a,
                    VectorBitFieldDeclaration::index_const(&raw const (*decl).fields, i),
                    offset
                ));
                let _a = rt::guard(&raw mut a);
                let mut b = rt::room!(basic_string<i8>);
                rt::ok!(Self::bit_field_key(
                    &raw mut b,
                    VectorBitFieldDeclaration::index_const(built, i),
                    *optional::<i32>::deref(&raw const (*VectorBitFieldDeclaration::index_const(built, i)).offset)
                        as isize
                ));
                let _b = rt::guard(&raw mut b);
                offset = offset.wrapping_add(
                    (*VectorBitFieldDeclaration::index_const(&raw const (*decl).fields, i)).num_bits as isize,
                );
                if !eq(&raw const a, &raw const b) {
                    {
                        rt::temp!(t, MessageBuilder);
                        MessageBuilder::position(
                            {
                                error_i8_2::<
                                    17,
                                    *const basic_string<i8>,
                                    14,
                                    basic_string<i8>,
                                    27,
                                    *mut basic_string<i8>,
                                    2,
                                    *mut basic_string<i8>,
                                    *mut basic_string<i8>,
                                >(
                                    t.p(),
                                    rt::literal(b"bitfield struct \0"),
                                    name,
                                    rt::literal(b": .tq field \"\0"),
                                    &raw mut a,
                                    rt::literal(b"\" differs from C++ field \"\0"),
                                    &raw mut b,
                                    rt::literal(b"\"\0"),
                                );
                                t.live()
                            },
                            (*(*VectorBitFieldDeclaration::index_const(&raw const (*decl).fields, i))
                                .name_and_type
                                .name)
                                .base
                                .pos,
                        );
                    }
                    equivalent = false;
                }
            }
            i += 1;
        }
        equivalent
    }

    #[inline]
    pub unsafe fn bit_field_key(ret: *mut basic_string<i8>, field: *const BitFieldDeclaration, offset: isize) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            add_move_move(
                ret,
                {
                    add_move_str(
                        t_7.p(),
                        {
                            add_move_move(
                                t_2.p(),
                                {
                                    add_move_str(
                                        t_3.p(),
                                        {
                                            add_move_move(
                                                t_4.p(),
                                                {
                                                    add_str_string(
                                                        t.p(),
                                                        &raw const (*(*field).name_and_type.name).value,
                                                        c": ".as_ptr(),
                                                    );
                                                    t.live()
                                                },
                                                {
                                                    rt::ok!(type_expression_key(t_5.p(), (*field).name_and_type.type_));
                                                    t_5.live()
                                                },
                                            );
                                            t_4.live()
                                        },
                                        c": ".as_ptr(),
                                    );
                                    t_3.live()
                                },
                                {
                                    to_string(t_6.p(), (*field).num_bits);
                                    t_6.live()
                                },
                            );
                            t_2.live()
                        },
                        c" bit at ".as_ptr(),
                    );
                    t_7.live()
                },
                {
                    to_string_isize(t_8.p(), offset);
                    t_8.live()
                },
            );
        }
    }

    /// Groups stored as Smis use uint31; other groups use their storage width.
    #[inline]
    pub unsafe fn bit_field_parent(
        this: *mut Self,
        context: *const basic_string<i8>,
        storage: *const MapJsonValue,
    ) -> *mut TypeExpression {
        if {
            rt::temp!(t, basic_string<i8>);
            eq_str(
                rt::ok!(require_string(
                    storage,
                    {
                        <basic_string<i8>>::construct_with_s(t.p(), c"kind".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                    context
                )),
                c"smi_bitfield".as_ptr(),
            )
        } {
            return {
                rt::temp!(t, basic_string<i8>);
                Self::named_type(
                    this,
                    {
                        <basic_string<i8>>::construct_with_s(t.p(), c"uint31".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                    std::ptr::null_mut::<TypeExpression>(),
                )
            };
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            Self::named_type(
                this,
                {
                    add_str_move(t_3.p(), c"uint".as_ptr(), {
                        to_string_usize(
                            t_2.p(),
                            rt::ok!(require_size(
                                storage,
                                {
                                    <basic_string<i8>>::construct_with_s(
                                        t.p(),
                                        c"width".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t.live()
                                },
                                context
                            ))
                            .wrapping_mul(8),
                        );
                        t_2.live()
                    });
                    t_3.live()
                },
                std::ptr::null_mut::<TypeExpression>(),
            )
        }
    }

    /// Build the fields at the current position, or at `positions` (one per
    /// field) when replacing a .tq declaration.
    #[inline]
    pub unsafe fn bit_field_entries(
        ret: *mut VectorBitFieldDeclaration,
        this: *mut Self,
        context: *const basic_string<i8>,
        storage: *const MapJsonValue,
        positions: *const VectorSourcePositionAllocator,
    ) {
        let bits: *const JsonValue = {
            rt::temp!(t, basic_string<i8>);
            rt::ok!(require(
                storage,
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"bits".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                context
            ))
        };
        if !JsonValue::is_array(bits) || VectorJsonValue_2::empty(JsonValue::to_array(bits)) {
            {
                report_error_i8_5::<14, *const basic_string<i8>, 26, *const basic_string<i8>>(
                    rt::literal(b"layout JSON: \0"),
                    context,
                    rt::literal(b": bitfield without fields\0"),
                );
                return rt::nothing();
            };
        }
        *ret = VectorBitFieldDeclaration::new();
        let _fields = rt::guard(ret);
        let range: *const VectorJsonValue_2 = JsonValue::to_array(bits);
        for bit in rt::each(VectorJsonValue_2::begin_const(range).__i, VectorJsonValue_2::end_const(range).__i) {
            if !JsonValue::is_object(bit) {
                {
                    report_error_i8_5::<14, *const basic_string<i8>, 29, *const basic_string<i8>>(
                        rt::literal(b"layout JSON: \0"),
                        context,
                        rt::literal(b": bit field is not an object\0"),
                    );
                    return rt::nothing();
                };
            }
            let b: *const MapJsonValue = JsonValue::to_object(bit);
            let cpp_name: *const basic_string<i8> = {
                rt::temp!(t, basic_string<i8>);
                rt::ok!(require_string(
                    b,
                    {
                        <basic_string<i8>>::construct_with_s(t.p(), c"cpp_name".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                    context
                ))
            };
            let num_bits: usize = {
                rt::temp!(t, basic_string<i8>);
                rt::ok!(require_size(
                    b,
                    {
                        <basic_string<i8>>::construct_with_s(t.p(), c"num_bits".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                    context
                ))
            };
            let offset: usize = {
                rt::temp!(t, basic_string<i8>);
                rt::ok!(require_size(
                    b,
                    {
                        <basic_string<i8>>::construct_with_s(t.p(), c"offset".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                    context
                ))
            };
            if offset > 64 || num_bits > 64 {
                {
                    report_error_i8_5::<14, *const basic_string<i8>, 28, *const basic_string<i8>>(
                        rt::literal(b"layout JSON: \0"),
                        context,
                        rt::literal(b": bit field exceeds 64 bits\0"),
                    );
                    return rt::nothing();
                };
            }
            rt::local!(position_scope, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
            ContextualVariableScope::<CurrentSourcePosition, SourcePosition>::construct_from_source_position(
                position_scope,
                if !positions.is_null() {
                    VectorSourcePositionAllocator::at_const_2(positions, VectorBitFieldDeclaration::size(ret))
                } else {
                    ContextualVariable::<CurrentSourcePosition, SourcePosition>::get()
                },
            );
            let _position_scope = rt::guard(position_scope);
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_5, basic_string<i8>);
                VectorBitFieldDeclaration::push_back_move_move_11(
                    ret,
                    &mut BitFieldDeclaration {
                        name_and_type: NameAndTypeExpression {
                            name: make_node_identifier_string({
                                rt::ok!(torque_bit_field_name(t.p(), cpp_name, num_bits, context));
                                t.live()
                            }),
                            type_: Self::named_type(
                                this,
                                {
                                    torque_type_name(t_5.p(), {
                                        torque_name_from_class_scoped_name(t_4.p(), {
                                            <basic_string<i8>>::construct_copy(
                                                t_3.p(),
                                                rt::ok!(require_string(
                                                    b,
                                                    {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_2.p(),
                                                            c"type".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_2.live()
                                                    },
                                                    context
                                                )),
                                            );
                                            t_3.live()
                                        });
                                        t_4.live()
                                    });
                                    t_5.live()
                                },
                                std::ptr::null_mut::<TypeExpression>(),
                            ),
                        },
                        num_bits: num_bits as i32,
                        offset: optional::<i32>::from_v(offset as i32),
                    },
                );
            }
        }
        core::mem::forget(_fields);
    }

    /// Fall back to the .tq declaration when the positions JSON has no entry.
    #[inline]
    pub unsafe fn load_positions(this: *mut Self, path: *const basic_string<i8>) {
        rt::local!(document_value, JsonValue);
        rt::ok!(load_layout_document(document_value, path));
        let _document_value = rt::guard(document_value);
        let classes: *const JsonValue = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::ok!(require(
                JsonValue::to_object_mut(document_value),
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"classes".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"positions".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                }
            ))
        };
        if !JsonValue::is_array(classes) {
            {
                report_error::<*const [i8; 49], *const [i8; 49]>(rt::literal(
                    b"layout JSON: positions \"classes\" is not an array\0",
                ));
                return rt::nothing();
            };
        }
        let range: *const VectorJsonValue_2 = JsonValue::to_array(classes);
        for entry in rt::each(VectorJsonValue_2::begin_const(range).__i, VectorJsonValue_2::end_const(range).__i) {
            if !JsonValue::is_object(entry) {
                {
                    report_error::<*const [i8; 46], *const [i8; 46]>(rt::literal(
                        b"layout JSON: positions entry is not an object\0",
                    ));
                    return rt::nothing();
                };
            }
            let object: *const MapJsonValue = JsonValue::to_object(entry);
            let cpp_name: *const basic_string<i8> = {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::ok!(require_string(
                    object,
                    {
                        <basic_string<i8>>::construct_with_s(t.p(), c"cpp_name".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_2.p(),
                            c"positions".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_2.live()
                    }
                ))
            };
            let members: *const JsonValue = {
                rt::temp!(t, basic_string<i8>);
                rt::ok!(require(
                    object,
                    {
                        <basic_string<i8>>::construct_with_s(t.p(), c"members".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                    cpp_name
                ))
            };
            if !JsonValue::is_object(members) {
                {
                    report_error_i8_5::<14, *const basic_string<i8>, 29, *const basic_string<i8>>(
                        rt::literal(b"layout JSON: \0"),
                        cpp_name,
                        rt::literal(b": \"members\" is not an object\0"),
                    );
                    return rt::nothing();
                };
            }
            let class_positions: *mut MapSourcePosition = MapStringMapSourcePosition::index_string_2::<
                UniquePtrStringValueTypeTreeNodeStringMapSourcePosition,
            >(&raw mut (*this).positions, cpp_name);
            let range_2: *const MapJsonValue = JsonValue::to_object(members);
            let mut begin: __map_const_iterator<TreeConstIteratorStringValueTypeJsonValue> =
                MapJsonValue::begin_const(range_2);
            let end: __map_const_iterator<TreeConstIteratorStringValueTypeJsonValue> = MapJsonValue::end_const(range_2);
            while ne_tree_const_iterator::<
                basic_string<i8>,
                JsonValue,
                __tree_node<ValueTypeJsonValue, PairStringBasicStringConstJsonValue>,
            >(begin, end)
            {
                let parts: *const PairStringBasicStringConstJsonValue =
                    __map_const_iterator::<TreeConstIteratorStringValueTypeJsonValue>::deref(&raw const begin);
                let member = &raw const (*parts).first;
                let value = &raw const (*parts).second;
                if !JsonValue::is_string(value) {
                    {
                        report_error_i8_2::<
                            14,
                            *const basic_string<i8>,
                            2,
                            *const basic_string<i8>,
                            27,
                            *const basic_string<i8>,
                            *const basic_string<i8>,
                        >(
                            rt::literal(b"layout JSON: \0"),
                            cpp_name,
                            rt::literal(b".\0"),
                            member,
                            rt::literal(b": position is not a string\0"),
                        );
                        return rt::nothing();
                    };
                }
                MapSourcePosition::emplace_string::<SourcePosition>(
                    class_positions,
                    member,
                    &mut rt::ok!(Self::parse_position(this, JsonValue::to_string(value))),
                );
                __map_const_iterator::<TreeConstIteratorStringValueTypeJsonValue>::inc(&raw mut begin);
            }
        }
    }

    #[inline]
    pub unsafe fn member_position(
        this: *mut Self,
        class_cpp_name: *const basic_string<i8>,
        member_cpp_name: *const basic_string<i8>,
        fallback: SourcePosition,
    ) -> SourcePosition {
        let class_it: __map_iterator<TreeIteratorStringMapSourcePosition> =
            MapStringMapSourcePosition::find_string(&raw mut (*this).positions, class_cpp_name);
        if map::eq::<
            basic_string<i8>,
            MapSourcePosition,
            __tree_node<ValueTypeStringMapSourcePosition, PairStringBasicStringConstStringMapSourcePosition>,
        >(class_it, MapStringMapSourcePosition::end(&raw mut (*this).positions))
        {
            return fallback;
        }
        let member_it: __map_iterator<TreeIteratorSourcePosition> = MapSourcePosition::find_string(
            &raw mut (*__map_iterator::<TreeIteratorStringMapSourcePosition>::arrow(&raw const class_it)).second,
            member_cpp_name,
        );
        if map::eq::<
            basic_string<i8>,
            SourcePosition,
            __tree_node<ValueTypeSourcePosition, PairStringBasicStringConstSourcePosition>,
        >(
            member_it,
            MapSourcePosition::end(
                &raw mut (*__map_iterator::<TreeIteratorStringMapSourcePosition>::arrow(&raw const class_it)).second,
            ),
        ) {
            return fallback;
        }
        (*__map_iterator::<TreeIteratorSourcePosition>::arrow(&raw const member_it)).second
    }

    #[inline]
    pub unsafe fn import(this: *mut Self, declarations: *const VectorDeclarationPtrAllocator) {
        for declaration in rt::values(
            VectorDeclarationPtrAllocator::begin_const(declarations).__i,
            VectorDeclarationPtrAllocator::end_const(declarations).__i,
        ) {
            let ns: *mut NamespaceDeclaration = NamespaceDeclaration::dynamic_cast(declaration as *mut AstNode);
            if !ns.is_null() {
                rt::ok!(Self::import(this, &raw const (*ns).declarations));
                continue;
            }
            let decl: *mut ClassDeclaration = ClassDeclaration::dynamic_cast(declaration as *mut AstNode);
            if decl.is_null() {
                continue;
            }
            if bitand_4::<ClassFlag, i32>((*decl).flags, ClassFlag::CppObjectLayoutDefinition).not_2() {
                continue;
            }
            rt::ok!(Self::import_class(this, decl));
        }
    }

    #[inline]
    pub unsafe fn import_class(this: *mut Self, decl: *mut ClassDeclaration) {
        let name = &raw const (*(*decl).base.name).value;
        let body_less = bitand_4::<ClassFlag, i32>((*decl).flags, ClassFlag::UndefinedLayout).to_i32() != 0;
        let it: __map_iterator<TreeIteratorJsonObject> =
            MapJsonObject::find_string(&raw mut (*this).records_by_torque_name, name);
        if map::eq::<
            basic_string<i8>,
            *const MapJsonValue,
            __tree_node<ValueTypeJsonObject, PairStringBasicStringConstJsonObject>,
        >(it, MapJsonObject::end(&raw mut (*this).records_by_torque_name))
        {
            // Classes without a record, such as templates, keep their .tq fields.
            if body_less {
                {
                    rt::temp!(t, MessageBuilder);
                    MessageBuilder::position(
                        {
                            error_i8_6::<7, *const basic_string<i8>, 115, *const basic_string<i8>>(t.p(), rt::literal(b"class \0"), name, rt::literal(b" has no layout record; a @cppObjectLayoutDefinition class without a .tq body takes its fields from the layout JSON\0"));
                            t.live()
                        },
                        (*(decl as *mut AstNode)).pos,
                    );
                }
            }
            return;
        }
        let record = (*__map_iterator::<TreeIteratorJsonObject>::arrow(&raw const it)).second;
        rt::local!(torque_base, basic_string<i8>);
        torque_super_name(torque_base, (*decl).super_);
        let _torque_base = rt::guard(torque_base);
        let mut groups = rt::room!(VectorJsonObject);
        rt::ok!(collapse_cpp_only_bases::<ImportClassClosure>(
            &raw mut groups,
            record,
            name,
            &raw const (*this).records_by_cpp_name,
            ImportClassClosure { torque_base: torque_base }
        ));
        let _groups = rt::guard(&raw mut groups);
        // Members of C++-only bases belong to this class, including any bit field
        // groups among them.
        for group in
            rt::values(VectorJsonObject::begin(&raw mut groups).__i, VectorJsonObject::end(&raw mut groups).__i)
        {
            {
                rt::temp!(t, basic_string<i8>);
                rt::ok!(Self::import_bit_field_structs(
                    this,
                    group,
                    rt::ok!(require_string(
                        group,
                        {
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
                                c"cpp_name".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        },
                        name
                    )),
                    (*(decl as *mut AstNode)).pos
                ));
            }
        }
        let mut tail_record: *const MapJsonValue = rt::ok!(lookup_tail(record, name));
        // Keep the .tq fields when the tail has no length. An omitted tail
        // contributes no field, but its fixed header still does.
        let tail_representation: TailRepresentation = rt::ok!(get_tail_representation(record, tail_record, name));
        if matches!(tail_representation, TailRepresentation::Unspecified) {
            return;
        }
        if matches!(tail_representation, TailRepresentation::None) {
            tail_record = std::ptr::null::<MapJsonValue>();
        }
        // Use C++ positions for diagnostics and strict comparison first.
        let mut fields = rt::room!(VectorClassFieldExpression);
        rt::ok!(Self::build_fields(
            &raw mut fields,
            this,
            name,
            record,
            &raw const groups,
            tail_record,
            tail_representation,
            (*(decl as *mut AstNode)).pos,
            std::ptr::null::<VectorSourcePositionAllocator>()
        ));
        let _fields = rt::guard(&raw mut fields);
        // Replace a .tq field block only if the built fields are equivalent.
        if !body_less && !rt::ok!(Self::fields_equivalent(this, name, &raw const (*decl).fields, &raw const fields)) {
            return;
        }
        // Rebuild accepted fields at Torque positions so generated accessors stay
        // in the same compilation units as on the legacy path.
        rt::scoped!(VectorSourcePositionAllocator, torque_positions = VectorSourcePositionAllocator::new());
        VectorSourcePositionAllocator::reserve_4(
            &raw mut torque_positions,
            VectorClassFieldExpression::size(&raw const fields),
        );
        if body_less {
            VectorSourcePositionAllocator::resize_with_x_source_position(
                &raw mut torque_positions,
                VectorClassFieldExpression::size(&raw const fields),
                &raw const (*(decl as *mut AstNode)).pos,
            );
        } else {
            for field in rt::each(
                VectorClassFieldExpression::begin(&raw mut (*decl).fields).__i,
                VectorClassFieldExpression::end(&raw mut (*decl).fields).__i,
            ) {
                VectorSourcePositionAllocator::push_back_source_position(
                    &raw mut torque_positions,
                    &raw const (*(*field).name_and_type.name).base.pos,
                );
            }
        }
        {
            rt::temp!(t, VectorClassFieldExpression);
            VectorClassFieldExpression::assign_move_vector_move_2(&raw mut fields, {
                rt::ok!(Self::build_fields(
                    t.p(),
                    this,
                    name,
                    record,
                    &raw const groups,
                    tail_record,
                    tail_representation,
                    (*(decl as *mut AstNode)).pos,
                    &raw const torque_positions
                ));
                t.live()
            });
        }
        VectorClassFieldExpression::assign_move_vector_move_2(&raw mut (*decl).fields, &raw mut fields);
        <Flags<ClassFlag, i32>>::bitand_assign_flags_3(
            &raw mut (*decl).flags,
            <Flags<ClassFlag, i32>>::from_flag_class_flag(ClassFlag::UndefinedLayout).bitnot_3(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImportClassClosure {
    pub torque_base: *const basic_string<i8>,
}

impl ImportClassClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, base: *const basic_string<i8>) -> bool { eq(base, (*this).torque_base) }
}

impl LayoutImporter {
    #[inline]
    pub unsafe fn build_fields(
        ret: *mut VectorClassFieldExpression,
        this: *mut Self,
        class_name: *const basic_string<i8>,
        class_record: *const MapJsonValue,
        groups: *const VectorJsonObject,
        tail_record: *const MapJsonValue,
        tail_representation: TailRepresentation,
        mut default_position: SourcePosition,
        mut positions: *const VectorSourcePositionAllocator,
    ) {
        *ret = VectorClassFieldExpression::new();
        let _fields = rt::guard(ret);
        rt::local!(cpp_names_by_torque_name, MapStringBasicStringString);
        MapStringBasicStringString::construct(cpp_names_by_torque_name);
        let _cpp_names_by_torque_name = rt::guard(cpp_names_by_torque_name);
        let build = BuildFieldsClosure {
            class_name,
            cpp_names_by_torque_name,
            positions: &raw mut positions,
            fields: ret,
            this_: this,
            default_position: &raw mut default_position,
            class_record,
        };
        for group in rt::values(VectorJsonObject::begin_const(groups).__i, VectorJsonObject::end_const(groups).__i) {
            let owner: *const basic_string<i8> = {
                rt::temp!(t, basic_string<i8>);
                rt::ok!(require_string(
                    group,
                    {
                        <basic_string<i8>>::construct_with_s(t.p(), c"cpp_name".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                    class_name
                ))
            };
            let range: *const VectorJsonValue_2 = rt::ok!(require_fields(group, class_name));
            for field in rt::each(VectorJsonValue_2::begin_const(range).__i, VectorJsonValue_2::end_const(range).__i) {
                rt::ok!(BuildFieldsClosure::call(
                    &raw const build,
                    rt::ok!(require_field_object(field, class_name)),
                    owner,
                    /* is_tail= */ false
                ));
            }
        }
        if matches!(tail_representation, TailRepresentation::IndexedField) {
            {
                rt::temp!(t, basic_string<i8>);
                rt::ok!(BuildFieldsClosure::call(
                    &raw const build,
                    tail_record,
                    rt::ok!(require_string(
                        *VectorJsonObject::back_const(groups),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
                                c"cpp_name".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        },
                        class_name
                    )),
                    /* is_tail= */ true
                ));
            }
        }
        core::mem::forget(_fields);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuildFieldsClosure {
    pub class_name: *const basic_string<i8>,
    pub cpp_names_by_torque_name: *mut MapStringBasicStringString,
    pub positions: *mut *const VectorSourcePositionAllocator,
    pub fields: *mut VectorClassFieldExpression,
    pub this_: *mut LayoutImporter,
    pub default_position: *mut SourcePosition,
    pub class_record: *const MapJsonValue,
}

impl BuildFieldsClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        field_record: *const MapJsonValue,
        owner_cpp_name: *const basic_string<i8>,
        is_tail: bool,
    ) {
        rt::local!(torque_name, basic_string<i8>);
        rt::ok!(torque_field_name(torque_name, field_record, (*this).class_name));
        let _torque_name = rt::guard(torque_name);
        let cpp_name: *const basic_string<i8> = {
            rt::temp!(t, basic_string<i8>);
            rt::ok!(require_string(
                field_record,
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"cpp_name".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                (*this).class_name
            ))
        };
        let PairStringValueTypeTreeIteratorMapIteratorString { first: name_it, second: inserted } =
            MapStringBasicStringString::emplace_string_ref::<
                *const basic_string<i8>,
                *const basic_string<i8>,
                UniquePtrStringValueTypeTreeNodeStringBasicString,
            >((*this).cpp_names_by_torque_name, torque_name, cpp_name);
        if !inserted {
            {
                report_error_2::<
                    *const [i8; 25],
                    *mut basic_string<i8>,
                    [i8; 6],
                    basic_string<i8>,
                    [i8; 11],
                    basic_string<i8>,
                    [i8; 27],
                    *mut basic_string<i8>,
                >(
                    rt::literal(b"layout JSON: C++ fields \0"),
                    &raw mut (*__map_iterator::<TreeIteratorStringBasicStringConst>::arrow(&raw const name_it)).second,
                    rt::literal(b" and \0"),
                    cpp_name,
                    rt::literal(b" in class \0"),
                    (*this).class_name,
                    rt::literal(b" both map to Torque field \0"),
                    torque_name,
                );
                return rt::nothing();
            };
        }
        let position: SourcePosition = if !(*(*this).positions).is_null() {
            *VectorSourcePositionAllocator::at_const_2(
                *(*this).positions,
                VectorClassFieldExpression::size((*this).fields),
            )
        } else {
            LayoutImporter::member_position((*this).this_, owner_cpp_name, cpp_name, *(*this).default_position)
        };
        {
            rt::temp!(t_2, ClassFieldExpression);
            VectorClassFieldExpression::push_back_move_move_12((*this).fields, {
                if is_tail {
                    rt::ok!(LayoutImporter::build_tail(
                        t_2.p(),
                        (*this).this_,
                        (*this).class_name,
                        (*this).class_record,
                        field_record,
                        position
                    ));
                } else {
                    rt::ok!(LayoutImporter::build_field(
                        t_2.p(),
                        (*this).this_,
                        (*this).class_name,
                        field_record,
                        position
                    ));
                }
                t_2.live()
            });
        }
    }
}

impl LayoutImporter {
    #[inline]
    pub unsafe fn fields_equivalent(
        this: *mut Self,
        class_name: *const basic_string<i8>,
        declared: *const VectorClassFieldExpression,
        built: *const VectorClassFieldExpression,
    ) -> bool {
        if VectorClassFieldExpression::size(declared) != VectorClassFieldExpression::size(built) {
            {
                let mut t = rt::room!(usize);
                let mut t_2 = rt::room!(usize);
                rt::temp!(t_3, MessageBuilder);
                MessageBuilder::position(
                    {
                        error_3::<
                            *const [i8; 7],
                            *const basic_string<i8>,
                            [i8; 16],
                            *mut usize,
                            *const [i8; 16],
                            *mut usize,
                            usize,
                            usize,
                        >(
                            t_3.p(),
                            rt::literal(b"class \0"),
                            class_name,
                            rt::literal(b": .tq declares \0"),
                            {
                                t = VectorClassFieldExpression::size(declared);
                                &raw mut t
                            },
                            rt::literal(b" field(s), C++ \0"),
                            {
                                t_2 = VectorClassFieldExpression::size(built);
                                &raw mut t_2
                            },
                        );
                        t_3.live()
                    },
                    *if VectorClassFieldExpression::empty(declared) {
                        ContextualVariable::<CurrentSourcePosition, SourcePosition>::get()
                    } else {
                        &raw mut (*(*VectorClassFieldExpression::front_const(declared)).name_and_type.name).base.pos
                    },
                );
            }
            return false;
        }
        let mut equivalent = true;
        let mut i: usize = 0;
        while i < VectorClassFieldExpression::size(declared) {
            {
                // Errors building comparison keys should point at this field.
                rt::local!(position_scope, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
                ContextualVariableScope::<CurrentSourcePosition, SourcePosition>::construct(
                    position_scope,
                    &raw mut (*(*VectorClassFieldExpression::index_const(declared, i)).name_and_type.name).base.pos,
                );
                let _position_scope = rt::guard(position_scope);
                rt::local!(a, basic_string<i8>);
                rt::ok!(field_key(a, VectorClassFieldExpression::index_const(declared, i)));
                let _a = rt::guard(a);
                rt::local!(b, basic_string<i8>);
                rt::ok!(field_key(b, VectorClassFieldExpression::index_const(built, i)));
                let _b = rt::guard(b);
                if !eq(a, b) {
                    {
                        rt::temp!(t, MessageBuilder);
                        MessageBuilder::position(
                            {
                                error_i8_2::<
                                    7,
                                    *const basic_string<i8>,
                                    14,
                                    basic_string<i8>,
                                    27,
                                    *mut basic_string<i8>,
                                    2,
                                    *mut basic_string<i8>,
                                    *mut basic_string<i8>,
                                >(
                                    t.p(),
                                    rt::literal(b"class \0"),
                                    class_name,
                                    rt::literal(b": .tq field \"\0"),
                                    a,
                                    rt::literal(b"\" differs from C++ field \"\0"),
                                    b,
                                    rt::literal(b"\"\0"),
                                );
                                t.live()
                            },
                            (*(*VectorClassFieldExpression::index_const(declared, i)).name_and_type.name).base.pos,
                        );
                    }
                    equivalent = false;
                }
            }
            i += 1;
        }
        equivalent
    }

    #[inline]
    pub unsafe fn build_field(
        ret: *mut ClassFieldExpression,
        this: *mut Self,
        class_name: *const basic_string<i8>,
        record: *const MapJsonValue,
        mut position: SourcePosition,
    ) {
        rt::local!(name, basic_string<i8>);
        rt::ok!(torque_field_name(name, record, class_name));
        let _name = rt::guard(name);
        let mut context = rt::room!(basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            add_move(
                &raw mut context,
                {
                    add_str_string(t.p(), class_name, c".".as_ptr());
                    t.live()
                },
                name,
            );
        }
        let _context = rt::guard(&raw mut context);
        rt::local!(position_scope, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
        ContextualVariableScope::<CurrentSourcePosition, SourcePosition>::construct(position_scope, &raw mut position);
        let _position_scope = rt::guard(position_scope);
        let mut index: optional<ClassFieldIndexInfo> = optional::<ClassFieldIndexInfo>::new();
        if {
            rt::temp!(t, basic_string<i8>);
            !lookup(record, {
                <basic_string<i8>>::construct_with_s(t.p(), c"array_extent".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            })
            .is_null()
        } {
            let extent: usize = {
                rt::temp!(t, basic_string<i8>);
                rt::ok!(require_size(
                    record,
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"array_extent".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    &raw const context
                ))
            };
            let extent_name: *const basic_string<i8> = rt::ok!(annotation_argument(
                record,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"V8_TQ_EXTENT_NAME".as_ptr(),
                    __size: 17,
                    _of: std::marker::PhantomData
                },
                &raw const context
            ));
            let extent_expr: *mut Expression = if !extent_name.is_null() {
                // The size checks verify the V8_TQ_EXTENT_NAME expression.
                rt::ok!(parse_torque_expression(extent_name))
            } else {
                make_node_integer_literal_expression(IntegerLiteral::with_negative(false, extent)) as *mut Expression
            };
            optional::<ClassFieldIndexInfo>::assign_v_class_field_index_info(
                &raw mut index,
                ClassFieldIndexInfo { expr: extent_expr, optional: false },
            );
        }
        let type_: *mut TypeExpression = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            if rt::ok!(require_size(
                record,
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"size".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                &raw const context
            )) == 0
            {
                Self::named_type(
                    this,
                    {
                        <basic_string<i8>>::construct_with_s(t_2.p(), c"void".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                    std::ptr::null_mut::<TypeExpression>(),
                )
            } else {
                rt::ok!(Self::build_field_type(this, &raw const context, record, {
                    <basic_string<i8>>::construct_with_s(t_3.p(), c"storage".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                }))
            }
        };
        *ret = {
            rt::temp!(t, basic_string<i8>);
            {
                let part = NameAndTypeExpression {
                    name: make_node_identifier_string({
                        <basic_string<i8>>::construct_copy(t.p(), name);
                        t.live()
                    }),
                    type_,
                };
                let part_2 = index;
                let part_3 = rt::scoped(VectorConditionalAnnotation::new());
                let part_4: bool = rt::ok!(has_annotation(
                    record,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"V8_TQ_CUSTOM_WEAK".as_ptr(),
                        __size: 17,
                        _of: std::marker::PhantomData
                    },
                    &raw const context
                ));
                let part_5: bool = rt::ok!(has_annotation(
                    record,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"V8_TQ_CONST".as_ptr(),
                        __size: 11,
                        _of: std::marker::PhantomData
                    },
                    &raw const context
                ));
                ClassFieldExpression {
                    name_and_type: part,
                    index: part_2,
                    conditions: rt::take(part_3),
                    custom_weak_marking: part_4,
                    const_qualified: part_5,
                    synchronization: rt::ok!(read_synchronization(record, &raw const context)),
                }
            }
        };
    }

    #[inline]
    pub unsafe fn build_tail(
        ret: *mut ClassFieldExpression,
        this: *mut Self,
        class_name: *const basic_string<i8>,
        class_record: *const MapJsonValue,
        record: *const MapJsonValue,
        mut position: SourcePosition,
    ) {
        rt::local!(name, basic_string<i8>);
        rt::ok!(torque_field_name(name, record, class_name));
        let _name = rt::guard(name);
        let mut context = rt::room!(basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            add_move(
                &raw mut context,
                {
                    add_str_string(t.p(), class_name, c".".as_ptr());
                    t.live()
                },
                name,
            );
        }
        let _context = rt::guard(&raw mut context);
        rt::local!(position_scope, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
        ContextualVariableScope::<CurrentSourcePosition, SourcePosition>::construct(position_scope, &raw mut position);
        let _position_scope = rt::guard(position_scope);
        let length: *const basic_string<i8> = rt::ok!(annotation_argument(
            class_record,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"V8_TQ_TAIL_LENGTH".as_ptr(),
                __size: 17,
                _of: std::marker::PhantomData
            },
            &raw const context
        ));
        let index = ClassFieldIndexInfo { expr: rt::ok!(parse_torque_expression(length)), optional: false };
        *ret = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            {
                let part = NameAndTypeExpression {
                    name: make_node_identifier_string({
                        <basic_string<i8>>::construct_copy(t.p(), name);
                        t.live()
                    }),
                    type_: rt::ok!(Self::build_field_type(this, &raw const context, record, {
                        <basic_string<i8>>::construct_with_s(
                            t_2.p(),
                            c"element_storage".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_2.live()
                    })),
                };
                let part_2: optional<ClassFieldIndexInfo> = optional::<ClassFieldIndexInfo>::from_v(index);
                let part_3 = rt::scoped(VectorConditionalAnnotation::new());
                let part_4: bool = rt::ok!(has_annotation(
                    record,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"V8_TQ_CUSTOM_WEAK".as_ptr(),
                        __size: 17,
                        _of: std::marker::PhantomData
                    },
                    &raw const context
                ));
                let part_5: bool = rt::ok!(has_annotation(
                    record,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"V8_TQ_CONST".as_ptr(),
                        __size: 11,
                        _of: std::marker::PhantomData
                    },
                    &raw const context
                ));
                ClassFieldExpression {
                    name_and_type: part,
                    index: part_2,
                    conditions: rt::take(part_3),
                    custom_weak_marking: part_4,
                    const_qualified: part_5,
                    synchronization: rt::ok!(read_synchronization(record, &raw const context)),
                }
            }
        };
    }

    #[inline]
    pub unsafe fn build_type(
        this: *mut Self,
        context: *const basic_string<i8>,
        record: *const MapJsonValue,
        key: *const basic_string<i8>,
    ) -> *mut TypeExpression {
        let value: *const JsonValue = rt::ok!(require(record, key, context));
        if !JsonValue::is_object(value) {
            {
                report_error_i8_2::<
                    14,
                    *const basic_string<i8>,
                    4,
                    *const basic_string<i8>,
                    19,
                    *const basic_string<i8>,
                    *const basic_string<i8>,
                >(
                    rt::literal(b"layout JSON: \0"),
                    context,
                    rt::literal(b": \"\0"),
                    key,
                    rt::literal(b"\" is not an object\0"),
                );
                return rt::nothing();
            };
        }
        rt::ok!(Self::build_type_expression(this, context, JsonValue::to_object(value)))
    }

    #[inline]
    pub unsafe fn named_type(
        this: *mut Self,
        name: *const basic_string<i8>,
        argument: *mut TypeExpression,
    ) -> *mut TypeExpression {
        rt::scoped!(VectorTypeExpression, arguments = VectorTypeExpression::new());
        if !argument.is_null() {
            VectorTypeExpression::push_back_4(&raw mut arguments, argument);
        }
        rt::local!(identifier, basic_string<i8>);
        <basic_string<i8>>::construct_copy(identifier, name);
        let _identifier = rt::guard(identifier);
        rt::local!(namespaces, VectorStringAllocator);
        split_qualification(namespaces, identifier);
        let _namespaces = rt::guard(namespaces);
        {
            rt::temp!(t, VectorStringAllocator);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, VectorTypeExpression);
            make_node_identifier::<BasicTypeExpression>(
                {
                    *t.p() = VectorStringAllocator::new_move(namespaces);
                    t.live()
                },
                make_node_identifier_string({
                    <basic_string<i8>>::construct_copy(t_2.p(), identifier);
                    t_2.live()
                }),
                {
                    *t_3.p() = VectorTypeExpression::new_move(&raw mut arguments);
                    t_3.live()
                },
            ) as *mut TypeExpression
        }
    }

    /// Map C++ storage to the Torque field type.
    #[inline]
    pub unsafe fn derive_type(
        this: *mut Self,
        context: *const basic_string<i8>,
        storage: *const MapJsonValue,
    ) -> *mut TypeExpression {
        let kind: *const basic_string<i8> = {
            rt::temp!(t, basic_string<i8>);
            rt::ok!(require_string(
                storage,
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"kind".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                context
            ))
        };
        if eq_str(kind, c"tagged".as_ptr()) || eq_str(kind, c"unaligned".as_ptr()) {
            return {
                rt::temp!(t, basic_string<i8>);
                rt::ok!(Self::build_type(this, context, storage, {
                    <basic_string<i8>>::construct_with_s(t.p(), c"arg".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                }))
            };
        }
        if eq_str(kind, c"protected_tagged".as_ptr()) {
            return {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                Self::named_type(
                    this,
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"ProtectedPointer".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    rt::ok!(Self::build_type(this, context, storage, {
                        <basic_string<i8>>::construct_with_s(t_2.p(), c"arg".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    })),
                )
            };
        }
        if eq_str(kind, c"trusted_pointer".as_ptr()) {
            // An object's own pointer-table entry has no pointee type.
            return {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_4, basic_string<i8>);
                if lookup(storage, {
                    <basic_string<i8>>::construct_with_s(t.p(), c"arg".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                })
                .is_null()
                {
                    Self::named_type(
                        this,
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_2.p(),
                                c"TrustedPointer".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_2.live()
                        },
                        std::ptr::null_mut::<TypeExpression>(),
                    )
                } else {
                    Self::named_type(
                        this,
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"TrustedPointer".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        rt::ok!(Self::build_type(this, context, storage, {
                            <basic_string<i8>>::construct_with_s(t_4.p(), c"arg".as_ptr(), rt::zeroed!(allocator<i8>));
                            t_4.live()
                        })),
                    )
                }
            };
        }
        if eq_str(kind, c"external_pointer".as_ptr()) {
            return {
                rt::temp!(t, basic_string<i8>);
                Self::named_type(
                    this,
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"ExternalPointer".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    std::ptr::null_mut::<TypeExpression>(),
                )
            };
        }
        if eq_str(kind, c"cpp_heap_pointer".as_ptr()) {
            return {
                rt::temp!(t, basic_string<i8>);
                Self::named_type(
                    this,
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"CppHeapPointer".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    std::ptr::null_mut::<TypeExpression>(),
                )
            };
        }
        // Dispatch handles are typed int32 (see js-function.tq).
        if eq_str(kind, c"js_dispatch_handle".as_ptr()) {
            return {
                rt::temp!(t, basic_string<i8>);
                Self::named_type(
                    this,
                    {
                        <basic_string<i8>>::construct_with_s(t.p(), c"int32".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                    std::ptr::null_mut::<TypeExpression>(),
                )
            };
        }
        if eq_str(kind, c"bool".as_ptr()) {
            return {
                rt::temp!(t, basic_string<i8>);
                Self::named_type(
                    this,
                    {
                        <basic_string<i8>>::construct_with_s(t.p(), c"bool".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                    std::ptr::null_mut::<TypeExpression>(),
                )
            };
        }
        if eq_str(kind, c"bitfield".as_ptr()) {
            return {
                rt::temp!(t, basic_string<i8>);
                Self::named_type(
                    this,
                    {
                        rt::ok!(torque_bit_field_struct_name(t.p(), storage, context));
                        t.live()
                    },
                    std::ptr::null_mut::<TypeExpression>(),
                )
            };
        }
        if eq_str(kind, c"enum".as_ptr()) || eq_str(kind, c"struct".as_ptr()) {
            return {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                Self::named_type(
                    this,
                    {
                        torque_type_name(
                            t_2.p(),
                            rt::ok!(require_string(
                                storage,
                                {
                                    <basic_string<i8>>::construct_with_s(
                                        t.p(),
                                        c"name".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t.live()
                                },
                                context
                            )),
                        );
                        t_2.live()
                    },
                    std::ptr::null_mut::<TypeExpression>(),
                )
            };
        }
        if eq_str(kind, c"smi_bitfield".as_ptr()) {
            return {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                Self::named_type(
                    this,
                    {
                        <basic_string<i8>>::construct_with_s(t.p(), c"SmiTagged".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                    Self::named_type(
                        this,
                        {
                            rt::ok!(torque_bit_field_struct_name(t_2.p(), storage, context));
                            t_2.live()
                        },
                        std::ptr::null_mut::<TypeExpression>(),
                    ),
                )
            };
        }
        if eq_str(kind, c"int".as_ptr()) {
            let alias: *const JsonValue = {
                rt::temp!(t, basic_string<i8>);
                lookup(storage, {
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"pointer_width_alias".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                })
            };
            if !alias.is_null() {
                if !JsonValue::is_string(alias) {
                    {
                        report_error_i8_5::<14, *const basic_string<i8>, 40, *const basic_string<i8>>(
                            rt::literal(b"layout JSON: \0"),
                            context,
                            rt::literal(b": \"pointer_width_alias\" is not a string\0"),
                        );
                        return rt::nothing();
                    };
                }
                return {
                    rt::temp!(t, basic_string<i8>);
                    Self::named_type(
                        this,
                        {
                            torque_type_name(t.p(), JsonValue::to_string(alias));
                            t.live()
                        },
                        std::ptr::null_mut::<TypeExpression>(),
                    )
                };
            }
            let is_signed: bool = {
                rt::temp!(t, basic_string<i8>);
                rt::ok!(optional_bool(
                    storage,
                    {
                        <basic_string<i8>>::construct_with_s(t.p(), c"signed".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                    context
                ))
            };
            let bits: usize = {
                rt::temp!(t, basic_string<i8>);
                rt::ok!(require_size(
                    storage,
                    {
                        <basic_string<i8>>::construct_with_s(t.p(), c"width".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                    context
                ))
                .wrapping_mul(8)
            };
            return {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                Self::named_type(
                    this,
                    {
                        add_str_move(t_2.p(), if is_signed { c"int".as_ptr() } else { c"uint".as_ptr() }, {
                            to_string_usize(t.p(), bits);
                            t.live()
                        });
                        t_2.live()
                    },
                    std::ptr::null_mut::<TypeExpression>(),
                )
            };
        }
        {
            report_error_i8_2::<
                14,
                *const basic_string<i8>,
                25,
                *const basic_string<i8>,
                2,
                *const basic_string<i8>,
                *const basic_string<i8>,
            >(
                rt::literal(b"layout JSON: \0"),
                context,
                rt::literal(b": unknown storage kind \"\0"),
                kind,
                rt::literal(b"\"\0"),
            );
            return rt::nothing();
        }
    }

    #[inline]
    pub unsafe fn build_field_type(
        this: *mut Self,
        context: *const basic_string<i8>,
        record: *const MapJsonValue,
        storage_key: *const basic_string<i8>,
    ) -> *mut TypeExpression {
        let override_: *const basic_string<i8> = rt::ok!(annotation_argument(
            record,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"V8_TQ_TYPE".as_ptr(),
                __size: 10,
                _of: std::marker::PhantomData
            },
            context
        ));
        if !override_.is_null() {
            return rt::ok!(parse_torque_type_expression(override_));
        }
        let storage: *const JsonValue = rt::ok!(require(record, storage_key, context));
        if !JsonValue::is_object(storage) {
            {
                report_error_i8_2::<
                    14,
                    *const basic_string<i8>,
                    4,
                    *const basic_string<i8>,
                    19,
                    *const basic_string<i8>,
                    *const basic_string<i8>,
                >(
                    rt::literal(b"layout JSON: \0"),
                    context,
                    rt::literal(b": \"\0"),
                    storage_key,
                    rt::literal(b"\" is not an object\0"),
                );
                return rt::nothing();
            };
        }
        rt::ok!(Self::derive_type(this, context, JsonValue::to_object(storage)))
    }

    /// Map a supported C++ class template to a Torque type. Torque has no generic
    /// class types, so known instantiations get specific names. For example,
    /// CppGCManaged<BackingStore> becomes ManagedBackingStore. Other
    /// instantiations use the template's Torque base type. Return nullptr if the
    /// template is not supported.
    #[inline]
    pub unsafe fn class_template_torque_name(
        this: *mut Self,
        name: *const basic_string<i8>,
        type_: *const MapJsonValue,
    ) -> *const i8 {
        let mut base_name: *const i8 = std::ptr::null::<i8>();
        for entry in rt::each_in(CLASS_TEMPLATE_NAMES.p()) {
            if eq_str(name, (*entry).cpp) {
                base_name = (*entry).torque;
            }
        }
        if base_name.is_null() {
            return std::ptr::null::<i8>();
        }
        let args: *const JsonValue = {
            rt::temp!(t, basic_string<i8>);
            lookup(type_, {
                <basic_string<i8>>::construct_with_s(t.p(), c"args".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            })
        };
        if args.is_null()
            || !JsonValue::is_array(args)
            || VectorJsonValue_2::size(JsonValue::to_array(args)) != 1
            || !JsonValue::is_object(VectorJsonValue_2::index_const(JsonValue::to_array(args), 0))
        {
            return base_name;
        }
        let payload: *const MapJsonValue =
            JsonValue::to_object(VectorJsonValue_2::index_const(JsonValue::to_array(args), 0));
        let payload_name: *const JsonValue = {
            rt::temp!(t, basic_string<i8>);
            lookup(payload, {
                <basic_string<i8>>::construct_with_s(t.p(), c"name".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            })
        };
        if payload_name.is_null() || !JsonValue::is_string(payload_name) {
            return base_name;
        }
        let mut key = rt::room!(basic_string<i8>);
        add_str_string(&raw mut key, name, c"<".as_ptr());
        let _key = rt::guard(&raw mut key);
        let namespaces: *const JsonValue = {
            rt::temp!(t, basic_string<i8>);
            lookup(payload, {
                <basic_string<i8>>::construct_with_s(t.p(), c"namespaces".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            })
        };
        if !namespaces.is_null() {
            if JsonValue::is_array(namespaces) {
                let range: *const VectorJsonValue_2 = JsonValue::to_array(namespaces);
                for part in rt::each(VectorJsonValue_2::begin_const(range).__i, VectorJsonValue_2::end_const(range).__i)
                {
                    if JsonValue::is_string(part) {
                        {
                            rt::temp!(t, basic_string<i8>);
                            <basic_string<i8>>::add_assign(&raw mut key, {
                                add_str_string(t.p(), JsonValue::to_string(part), c"::".as_ptr());
                                t.live()
                            });
                        }
                    }
                }
            }
        }
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::add_assign(&raw mut key, {
                add_str_string(t.p(), JsonValue::to_string(payload_name), c">".as_ptr());
                t.live()
            });
        }
        for entry in rt::each_in(CLASS_TEMPLATE_INSTANTIATIONS.p()) {
            if eq_str(&raw const key, (*entry).cpp) {
                return (*entry).torque;
            }
        }
        base_name
    }

    #[inline]
    pub unsafe fn build_type_expression(
        this: *mut Self,
        context: *const basic_string<i8>,
        type_: *const MapJsonValue,
    ) -> *mut TypeExpression {
        let kind: *const basic_string<i8> = {
            rt::temp!(t, basic_string<i8>);
            rt::ok!(require_string(
                type_,
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"kind".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                context
            ))
        };
        if eq_str(kind, c"name".as_ptr()) {
            let torque: *const i8 = {
                rt::temp!(t, basic_string<i8>);
                Self::class_template_torque_name(
                    this,
                    rt::ok!(require_string(
                        type_,
                        {
                            <basic_string<i8>>::construct_with_s(t.p(), c"name".as_ptr(), rt::zeroed!(allocator<i8>));
                            t.live()
                        },
                        context
                    )),
                    type_,
                )
            };
            if !torque.is_null() {
                return make_node_identifier::<BasicTypeExpression>(
                    &mut rt::scoped(VectorStringAllocator::new()).0,
                    make_node_identifier_str(torque),
                    &mut rt::scoped(VectorTypeExpression::new()).0,
                ) as *mut TypeExpression;
            }
            rt::scoped!(VectorTypeExpression, args = VectorTypeExpression::new());
            let args_value: *const JsonValue = {
                rt::temp!(t, basic_string<i8>);
                lookup(type_, {
                    <basic_string<i8>>::construct_with_s(t.p(), c"args".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                })
            };
            if !args_value.is_null() {
                if !JsonValue::is_array(args_value) {
                    {
                        report_error_i8_5::<14, *const basic_string<i8>, 30, *const basic_string<i8>>(
                            rt::literal(b"layout JSON: \0"),
                            context,
                            rt::literal(b": type \"args\" is not an array\0"),
                        );
                        return rt::nothing();
                    };
                }
                let range: *const VectorJsonValue_2 = JsonValue::to_array(args_value);
                for arg in rt::each(VectorJsonValue_2::begin_const(range).__i, VectorJsonValue_2::end_const(range).__i)
                {
                    if !JsonValue::is_object(arg) {
                        {
                            report_error_i8_5::<14, *const basic_string<i8>, 33, *const basic_string<i8>>(
                                rt::literal(b"layout JSON: \0"),
                                context,
                                rt::literal(b": type argument is not an object\0"),
                            );
                            return rt::nothing();
                        };
                    }
                    VectorTypeExpression::push_back_move_move_5(
                        &raw mut args,
                        rt::ok!(Self::build_type_expression(this, context, JsonValue::to_object(arg))),
                    );
                }
            }
            rt::scoped!(VectorStringAllocator, namespaces = VectorStringAllocator::new());
            let namespaces_value: *const JsonValue = {
                rt::temp!(t, basic_string<i8>);
                lookup(type_, {
                    <basic_string<i8>>::construct_with_s(t.p(), c"namespaces".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                })
            };
            if !namespaces_value.is_null() {
                if !JsonValue::is_array(namespaces_value) {
                    {
                        report_error_i8_5::<14, *const basic_string<i8>, 36, *const basic_string<i8>>(
                            rt::literal(b"layout JSON: \0"),
                            context,
                            rt::literal(b": type \"namespaces\" is not an array\0"),
                        );
                        return rt::nothing();
                    };
                }
                let range: *const VectorJsonValue_2 = JsonValue::to_array(namespaces_value);
                for part in rt::each(VectorJsonValue_2::begin_const(range).__i, VectorJsonValue_2::end_const(range).__i)
                {
                    if !JsonValue::is_string(part) {
                        {
                            report_error_i8_5::<14, *const basic_string<i8>, 33, *const basic_string<i8>>(
                                rt::literal(b"layout JSON: \0"),
                                context,
                                rt::literal(b": type namespace is not a string\0"),
                            );
                            return rt::nothing();
                        };
                    }
                    VectorStringAllocator::push_back_string_basic_string(
                        &raw mut namespaces,
                        JsonValue::to_string(part),
                    );
                }
            }
            rt::local!(identifier, basic_string<i8>);
            {
                rt::temp!(t, basic_string<i8>);
                torque_type_name(
                    identifier,
                    rt::ok!(require_string(
                        type_,
                        {
                            <basic_string<i8>>::construct_with_s(t.p(), c"name".as_ptr(), rt::zeroed!(allocator<i8>));
                            t.live()
                        },
                        context
                    )),
                );
            }
            let _identifier = rt::guard(identifier);
            {
                rt::local!(range, VectorStringAllocator);
                split_qualification(range, identifier);
                let _range = rt::guard(range);
                for part in rt::each(VectorStringAllocator::begin(range).__i, VectorStringAllocator::end(range).__i) {
                    VectorStringAllocator::push_back_move_move_8(&raw mut namespaces, part);
                }
            }
            return {
                rt::temp!(t, VectorStringAllocator);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, VectorTypeExpression);
                make_node_identifier::<BasicTypeExpression>(
                    {
                        *t.p() = VectorStringAllocator::new_move(&raw mut namespaces);
                        t.live()
                    },
                    make_node_identifier_string({
                        <basic_string<i8>>::construct_copy(t_2.p(), identifier);
                        t_2.live()
                    }),
                    {
                        *t_3.p() = VectorTypeExpression::new_move(&raw mut args);
                        t_3.live()
                    },
                ) as *mut TypeExpression
            };
        }
        if eq_str(kind, c"union".as_ptr()) {
            let members: *const JsonValue = {
                rt::temp!(t, basic_string<i8>);
                rt::ok!(require(
                    type_,
                    {
                        <basic_string<i8>>::construct_with_s(t.p(), c"members".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                    context
                ))
            };
            if !JsonValue::is_array(members) || VectorJsonValue_2::size(JsonValue::to_array(members)) < 2 {
                {
                    report_error_i8_5::<14, *const basic_string<i8>, 23, *const basic_string<i8>>(
                        rt::literal(b"layout JSON: \0"),
                        context,
                        rt::literal(b": malformed union type\0"),
                    );
                    return rt::nothing();
                };
            }
            let mut result: *mut TypeExpression = std::ptr::null_mut::<TypeExpression>();
            let range: *const VectorJsonValue_2 = JsonValue::to_array(members);
            for member in rt::each(VectorJsonValue_2::begin_const(range).__i, VectorJsonValue_2::end_const(range).__i) {
                if !JsonValue::is_object(member) {
                    {
                        report_error_i8_5::<14, *const basic_string<i8>, 32, *const basic_string<i8>>(
                            rt::literal(b"layout JSON: \0"),
                            context,
                            rt::literal(b": union member is not an object\0"),
                        );
                        return rt::nothing();
                    };
                }
                let next: *mut TypeExpression =
                    rt::ok!(Self::build_type_expression(this, context, JsonValue::to_object(member)));
                result = if result.is_null() {
                    next
                } else {
                    make_node_union_type_expression_type_expression_type_expression(result, next) as *mut TypeExpression
                };
            }
            return result;
        }
        {
            report_error_i8_2::<
                14,
                *const basic_string<i8>,
                22,
                *const basic_string<i8>,
                2,
                *const basic_string<i8>,
                *const basic_string<i8>,
            >(
                rt::literal(b"layout JSON: \0"),
                context,
                rt::literal(b": unknown type kind \"\0"),
                kind,
                rt::literal(b"\"\0"),
            );
            return rt::nothing();
        }
    }

    /// Parse a 1-based "path:line:column" C++ source position.
    #[inline]
    pub unsafe fn parse_position(this: *mut Self, position: *const basic_string<i8>) -> SourcePosition {
        let column_sep: usize = <basic_string<i8>>::rfind_2(position, b':' as i8, usize::MAX);
        let line_sep: usize = if column_sep == usize::MAX {
            usize::MAX
        } else {
            <basic_string<i8>>::rfind_2(position, b':' as i8, column_sep.wrapping_sub(1))
        };
        if line_sep == usize::MAX {
            {
                report_error_i8_5::<34, *const basic_string<i8>, 2, *const basic_string<i8>>(
                    rt::literal(b"layout JSON: malformed position \"\0"),
                    position,
                    rt::literal(b"\"\0"),
                );
                return rt::nothing();
            };
        }
        let mut path = rt::room!(basic_string<i8>);
        <basic_string<i8>>::substr(&raw mut path, position, 0, line_sep);
        let _path = rt::guard(&raw mut path);
        let line: i32 = {
            rt::temp!(t, basic_string<i8>);
            atoi(<basic_string<i8>>::c_str({
                <basic_string<i8>>::substr(t.p(), position, line_sep + 1, usize::MAX);
                t.live()
            }))
        };
        let column: i32 = {
            rt::temp!(t, basic_string<i8>);
            atoi(<basic_string<i8>>::c_str({
                <basic_string<i8>>::substr(t.p(), position, column_sep.wrapping_add(1), usize::MAX);
                t.live()
            }))
        };
        if line <= 0 || column <= 0 {
            {
                report_error_i8_5::<34, *const basic_string<i8>, 2, *const basic_string<i8>>(
                    rt::literal(b"layout JSON: malformed position \"\0"),
                    position,
                    rt::literal(b"\"\0"),
                );
                return rt::nothing();
            };
        }
        let mut it: __map_iterator<TreeIteratorSourceIdString> =
            MapSourceId::find_string(&raw mut (*this).source_ids, &raw const path);
        if map::eq::<basic_string<i8>, SourceId, __tree_node<ValueTypeSourceId, PairStringBasicStringConstSourceId>>(
            it,
            MapSourceId::end(&raw mut (*this).source_ids),
        ) {
            {
                rt::temp!(t, basic_string<i8>);
                it = MapSourceId::emplace_string_ref::<*mut SourceId, SourceId, UniquePtrStringValueTypeTreeNodeSourceId>(&raw mut (*this).source_ids, &raw mut path, &mut SourceFileMap::add_source({
                    <basic_string<i8>>::construct_copy(t.p(), &raw const path);
                    t.live()
                })).first;
            }
        }
        // Torque positions are 0-based; the JSON's are 1-based.
        let start: LineAndColumn = LineAndColumn::with_unknown_offset(line - 1, column - 1);
        SourcePosition {
            source: (*__map_iterator::<TreeIteratorSourceIdString>::arrow(&raw const it)).second,
            start,
            end: start,
        }
    }
}

impl rt::Destroy for LayoutImporter {
    #[inline(always)]
    unsafe fn destroy(this: *mut LayoutImporter) { LayoutImporter::destroy(this) }
}

impl Call for ImportClassClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, base: *const basic_string<i8>) -> bool { ImportClassClosure::call(this, base) }
}

/// Loads the metagen layout JSON (schema in tools/metagen/layout_ir.py)
/// and verifies every record for a @cppObjectLayoutDefinition class
/// against the finalized Torque class type: base, base size, header
/// size, and every field's name, offset, element size, storage
/// category, constness, synchronization, and array shape must match.
///
/// A mismatch is a Torque error at the field's position. A malformed
/// file (unreadable, invalid JSON, wrong schema version) aborts
/// compilation. The JSON contains every layout defined in C++, so
/// records without a Torque class are skipped.
///
/// Must run after TypeOracle::finalize_aggregate_types().
pub unsafe fn verify_cpp_layouts(layout_json_path: *const basic_string<i8>) {
    {
        rt::temp!(t, LayoutVerifier);
        rt::ok!(LayoutVerifier::run(
            {
                *t.p() = rt::zeroed!(LayoutVerifier);
                LayoutVerifier::construct(t.p());
                t.live()
            },
            layout_json_path
        ));
    }
}

/// Populates @cppObjectLayoutDefinition classes in CurrentAst with fields
/// built from the layout JSON. Classes can omit their .tq field declarations
/// entirely, making the C++ layout authoritative. During migration, a class
/// with a .tq body must declare equivalent fields; a mismatch is a Torque error.
/// A class without a record keeps its .tq fields; without a .tq body,
/// a missing record is an error. A class with an unannotated tail keeps
/// its .tq fields or undefined layout (BigIntBase).
/// Must run after parsing, before compile_current_ast.
///
/// `positions_path` optionally names the positions JSON (per-member C++
/// source positions). With it, diagnostics for the built fields and for
/// annotation arguments point at the C++ member; without it they point at
/// the .tq class declaration.
pub unsafe fn import_cpp_layouts(layout_json_path: *const basic_string<i8>, positions_path: *const basic_string<i8>) {
    {
        rt::temp!(t, LayoutImporter);
        rt::ok!(LayoutImporter::run(
            {
                *t.p() = rt::zeroed!(LayoutImporter);
                LayoutImporter::construct(t.p());
                t.live()
            },
            layout_json_path,
            positions_path
        ));
    }
}
