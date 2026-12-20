// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/layout-loader.cc

use crate::copies::lib::istream::istream;
use crate::lib::map;
use crate::lib::algorithm::{__unwrap_iter_impl, none_of_wrap_iter, sort};
use crate::lib::ctype::isalnum;
use crate::lib::fstream::ifstream;
use crate::lib::initializer_list::initializer_list;
use crate::lib::ios::{ios, ios_base};
use crate::lib::iterator::{__wrap_iter, istreambuf_iterator};
use crate::lib::map::{
    JsonObject, MapBitFieldStructDeclaration, MapClassType, MapConstIteratorJsonObject, MapConstIteratorJsonValue,
    MapIteratorBitFieldStructDeclaration, MapIteratorClassType, MapIteratorJsonObject, MapIteratorSourceId,
    MapIteratorSourcePosition, MapIteratorStringConst, MapIteratorStringMap, MapJsonObject, MapSourceId,
    MapSourcePosition, MapStringBasicStringString, MapStringMapSourcePosition, eq_tree_const_iterator, ne,
    ne_tree_const_iterator,
};
use crate::lib::memory::{UniquePtrStringValueTypeString, allocator, unique_ptr_2};
use crate::lib::optional::{
    NULLOPT, OptionalDestructBaseTrue, OptionalStringBasicString, OptionalTorqueMessage, __optional_destruct_base,
    __optional_storage_base, optional,
};
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::sstream::stringstream;
use crate::lib::stdlib::atoi;
use crate::lib::string::{add, add_copy, add_copy_copy_str, add_str, add_str_string, eq, eq_str, string};
use crate::lib::tree::{
    TreeNodeBitFieldStructDeclaration, TreeNodeClassType, TreeNodeJsonObject, TreeNodeJsonValue,
    TreeNodeSourceIdString, TreeNodeSourcePosition, TreeNodeStringConst, TreeNodeStringMapSourcePosition,
    __tree_node_destructor,
};
use crate::lib::type_traits::CallWithSeed;
use crate::lib::utility::pair;
use crate::lib::vector::{JsonArray, vector};
use crate::src::base::contextual::{ContextualVariable, ContextualVariableScope};
use crate::src::base::flags::{ClassFlags, bitand_4};
use crate::src::numbers::integer_literal::IntegerLiteral;
use crate::src::torque::ast::{
    Ast, AstNode, BasicTypeExpression, BitFieldDeclaration, BitFieldStructDeclaration, CallExpression,
    ClassDeclaration, ClassFieldExpression, ClassFieldIndexInfo, ConditionalAnnotation, ConditionalExpression,
    CurrentAst, Declaration, Expression, FieldAccessExpression, Identifier, IdentifierExpression,
    IntegerLiteralExpression, NameAndTypeExpression, NamespaceDeclaration, TypeExpression, UnionTypeExpression,
    make_node, make_node_identifier, make_node_identifier_str, make_node_identifier_string,
    make_node_integer_literal_expression, make_node_union_type_expression_type_expression_type_expression,
};
use crate::src::torque::constants::{ClassFlag, FieldSynchronization};
use crate::src::torque::copies::lib::string_view;
use crate::src::torque::copies::lib::ostream::print_string_view;
use crate::src::torque::copies::lib::tuple::{TupleUsizeString, get_usize};
use crate::src::torque::global_context::TargetArchitecture;
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::ls::json_parser::{JsonParserResult, parse_json};
use crate::src::torque::source_positions::{CurrentSourcePosition, LineAndColumn, SourceFileMap, SourceId, SourcePosition};
use crate::src::torque::torque_parser::{parse_torque_expression, parse_torque_type_expression};
use crate::src::torque::type_oracle::TypeOracle;
use crate::src::torque::types::{AggregateType, BitField, BitFieldStructType, ClassType, Field, Type, TypeBase};
use crate::src::torque::utils::{
    MessageBuilder, ResidueClass, TorqueMessage, camelify_string, error_2, error_3, error_4, error_i8, error_i8_3,
    error_i8_6, error_ref, error_string, error_string_view, error_usize, report_error, report_error_2, report_error_3,
    report_error_4, report_error_i8_2, report_error_i8_4, report_error_i8_5, report_error_string, report_error_usize,
    snakeify_string,
};
use crate::third_party::libc__::src::src::string::{to_string, to_string_isize, to_string_usize};
use rt::offset_of;

pub const SUPPORTED_SCHEMA_VERSION: i32 = 1;

pub static SUPPORTED_SCHEMA_VERSION_STATIC: rt::Const<i32> = rt::Const::new(SUPPORTED_SCHEMA_VERSION);

pub unsafe fn lookup(object: *const JsonObject, key: *const string) -> *const JsonValue {
    let it: MapConstIteratorJsonValue = JsonObject::find_string(object, key);
    if eq_tree_const_iterator::<string, JsonValue, TreeNodeJsonValue>(it, JsonObject::end(object)) {
        std::ptr::null::<JsonValue>()
    } else {
        &raw const (*MapConstIteratorJsonValue::arrow(&raw const it)).second
    }
}

/// A malformed layout JSON aborts compilation instead of diagnosing one class.
pub unsafe fn require(object: *const JsonObject, key: *const string, context: *const string) -> *const JsonValue {
    let value: *const JsonValue = lookup(object, key);
    if value.is_null() {
        {
            report_error_i8_2::<14, *const string, 16, *const string, 2, *const string, *const string>(
                rt::literal(b"layout JSON: \0"),
                context,
                rt::literal(b": missing key \"\0"),
                key,
                rt::literal(b"\"\0"),
            );
            return rt::nothing();
        };
    }
    value
}

pub unsafe fn require_size(object: *const JsonObject, key: *const string, context: *const string) -> usize {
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
            report_error_i8_2::<14, *const string, 8, *const string, 32, *const string, *const string>(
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

pub unsafe fn require_string(object: *const JsonObject, key: *const string, context: *const string) -> *const string {
    let value: *const JsonValue = rt::ok!(require(object, key, context));
    if !JsonValue::is_string(value) {
        {
            report_error_i8_2::<14, *const string, 8, *const string, 18, *const string, *const string>(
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

pub unsafe fn torque_class_name_from_cpp_name(ret: *mut string, cpp_name: *const string, context: *const string) {
    let separator: usize = string::rfind_str(cpp_name, c"::".as_ptr(), usize::MAX);
    if separator == usize::MAX || separator.wrapping_add(2) == string::size(cpp_name) {
        {
            report_error_i8_2::<14, *const string, 19, *const string, 25, *const string, *const string>(
                rt::literal(b"layout JSON: \0"),
                context,
                rt::literal(b": C++ class name \"\0"),
                cpp_name,
                rt::literal(b"\" is not fully qualified\0"),
            );
            return rt::nothing();
        };
    }
    string::substr(ret, cpp_name, separator.wrapping_add(2), usize::MAX);
}

/// Torque has no nested types: the C++ type Foo::bar is FooBar in Torque.
pub unsafe fn torque_name_from_class_scoped_name(ret: *mut string, name: *mut string) {
    let mut pos: usize = 0;
    while {
        pos = string::find_str(name, c"::".as_ptr(), 0);
        pos
    } != usize::MAX
    {
        string::erase_usize(name, pos, 2);
    }
    *ret = string::new_move(name);
}

pub unsafe fn torque_bit_field_struct_name(ret: *mut string, storage: *const JsonObject, context: *const string) {
    torque_name_from_class_scoped_name(
        ret,
        &mut rt::scoped(string::new_copy(rt::ok!(require_string(
            storage,
            &rt::scoped(string::with_s(c"name".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            context
        ))))
        .0,
    );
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
    ret: *mut string,
    cpp_name: *const string,
    mut num_bits: usize,
    context: *const string,
) {
    rt::scoped!(
        string,
        suffix =
            string::with_s(if num_bits == 1 { c"Bit".as_ptr() } else { c"Bits".as_ptr() }, rt::zeroed!(allocator<i8>))
    );
    if string::size(cpp_name) <= string::size(&raw const suffix)
        || string::compare_usize(
            cpp_name,
            string::size(cpp_name).wrapping_sub(string::size(&raw const suffix)),
            string::size(&raw const suffix),
            &raw const suffix,
        ) != 0
    {
        {
            report_error_usize::<14, 14, string, 6, 26, string, 2>(
                rt::literal(b"layout JSON: \0"),
                context,
                rt::literal(b": bit field \"\0"),
                cpp_name,
                rt::literal(b"\" of \0"),
                &raw mut num_bits,
                rt::literal(b" bit(s) does not end in \"\0"),
                &raw const suffix,
                rt::literal(b"\"\0"),
            );
            return rt::nothing();
        };
    }
    {
        rt::temp!(t, string);
        snakeify_string(ret, {
            string::substr(t.p(), cpp_name, 0, string::size(cpp_name).wrapping_sub(string::size(&raw const suffix)));
            t.live()
        });
    }
    let _name = rt::guard(ret);
    if {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        !eq(
            {
                add_copy(
                    t_2.p(),
                    {
                        camelify_string(t.p(), ret);
                        t.live()
                    },
                    &raw const suffix,
                );
                t_2.live()
            },
            cpp_name,
        )
    } {
        {
            rt::temp!(t, string);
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
                    &raw const suffix,
                    rt::literal(b"\"\0"),
                );
                return rt::nothing();
            }
        }
    }
    core::mem::forget(_name);
}

pub unsafe fn torque_type_name(ret: *mut string, cpp_name: *const string) {
    for entry in rt::each_in(PRIMITIVE_TYPE_NAMES.p()) {
        if eq_str(cpp_name, (*entry).cpp) {
            *ret = string::with_s((*entry).torque, rt::zeroed!(allocator<i8>));
            return;
        }
    }
    for entry in rt::each_in(CLASS_TEMPLATE_NAMES.p()) {
        if eq_str(cpp_name, (*entry).cpp) {
            *ret = string::with_s((*entry).torque, rt::zeroed!(allocator<i8>));
            return;
        }
    }
    for entry in rt::each_in(TAGGED_TYPE_NAMES.p()) {
        if eq_str(cpp_name, (*entry).cpp) {
            *ret = string::with_s((*entry).torque, rt::zeroed!(allocator<i8>));
            return;
        }
    }
    *ret = string::new_copy(cpp_name);
}

/// Split a possibly namespace-qualified Torque type name into its qualification
/// and its identifier.
pub unsafe fn split_qualification(ret: *mut vector<string, allocator<string>>, name: *mut string) {
    *ret = vector::<string, allocator<string>>::new();
    let _namespaces = rt::guard(ret);
    let mut start: usize = 0;
    let mut sep: usize = string::find_str(name, c"::".as_ptr(), 0);
    while sep != usize::MAX {
        {
            rt::temp!(t, string);
            vector::<string, allocator<string>>::push_back_move_5(ret, {
                string::substr(t.p(), name, start, sep.wrapping_sub(start));
                t.live()
            });
        }
        start = sep.wrapping_add(2);
        sep = string::find_str(name, c"::".as_ptr(), start);
    }
    if !vector::<string, allocator<string>>::empty(ret) {
        {
            rt::temp!(t, string);
            string::assign_move(name, {
                string::substr(t.p(), name, start, usize::MAX);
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
            crate::lib::string_view::string_view::from_s_i8(spec_.name),
            crate::lib::string_view::string_view::of(c"V8_TQ_EXTENT_NAME"),
        )
}

pub unsafe fn find_annotation(
    record: *const JsonObject,
    name: crate::lib::string_view::string_view,
    context: *const string,
) -> *const JsonObject {
    let list: *const JsonValue =
        lookup(record, &rt::scoped(string::with_s(c"annotations".as_ptr(), rt::zeroed!(allocator<i8>))).0);
    if list.is_null() {
        return std::ptr::null::<JsonObject>();
    }
    if !JsonValue::is_array(list) {
        {
            report_error_i8_5::<14, *const string, 32, *const string>(
                rt::literal(b"layout JSON: \0"),
                context,
                rt::literal(b": \"annotations\" is not an array\0"),
            );
            return rt::nothing();
        };
    }
    let range: *const JsonArray = JsonValue::to_array(list);
    for entry in rt::each(JsonArray::begin(range).__i, JsonArray::end(range).__i) {
        if !JsonValue::is_object(entry) {
            {
                report_error_i8_5::<14, *const string, 30, *const string>(
                    rt::literal(b"layout JSON: \0"),
                    context,
                    rt::literal(b": annotation is not an object\0"),
                );
                return rt::nothing();
            };
        }
        let annotation: *const JsonObject = JsonValue::to_object(entry);
        if string_view::eq(
            name,
            string::to_string_view(rt::ok!(require_string(
                annotation,
                &rt::scoped(string::with_s(c"name".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                context
            ))),
        ) {
            return annotation;
        }
    }
    std::ptr::null::<JsonObject>()
}

pub unsafe fn has_annotation(
    record: *const JsonObject,
    name: crate::lib::string_view::string_view,
    context: *const string,
) -> bool {
    !rt::ok!(find_annotation(record, name, context)).is_null()
}

pub unsafe fn annotation_argument(
    record: *const JsonObject,
    name: crate::lib::string_view::string_view,
    context: *const string,
) -> *const string {
    let annotation: *const JsonObject = rt::ok!(find_annotation(record, name, context));
    if annotation.is_null() {
        return std::ptr::null::<string>();
    }
    rt::ok!(require_string(
        annotation,
        &rt::scoped(string::with_s(c"arg".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        context
    ))
}

/// Reject unknown and misplaced annotations instead of silently dropping them.
pub unsafe fn validate_annotations(record: *const JsonObject, on: AnnotationOn, context: *const string) {
    let list: *const JsonValue =
        lookup(record, &rt::scoped(string::with_s(c"annotations".as_ptr(), rt::zeroed!(allocator<i8>))).0);
    if list.is_null() {
        return;
    }
    if !JsonValue::is_array(list) {
        {
            report_error_i8_5::<14, *const string, 32, *const string>(
                rt::literal(b"layout JSON: \0"),
                context,
                rt::literal(b": \"annotations\" is not an array\0"),
            );
            return rt::nothing();
        };
    }
    let range: *const JsonArray = JsonValue::to_array(list);
    for entry in rt::each(JsonArray::begin(range).__i, JsonArray::end(range).__i) {
        if !JsonValue::is_object(entry) {
            {
                report_error_i8_5::<14, *const string, 30, *const string>(
                    rt::literal(b"layout JSON: \0"),
                    context,
                    rt::literal(b": annotation is not an object\0"),
                );
                return rt::nothing();
            };
        }
        let annotation: *const JsonObject = JsonValue::to_object(entry);
        let name: *const string = rt::ok!(require_string(
            annotation,
            &rt::scoped(string::with_s(c"name".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            context
        ));
        let mut spec_: *const AnnotationSpec = std::ptr::null::<AnnotationSpec>();
        for candidate in rt::each_in(ANNOTATIONS.p()) {
            if eq_str(name, (*candidate).name) {
                spec_ = candidate;
                break;
            }
        }
        if spec_.is_null() {
            {
                report_error_4::<14, *const string, 22, *const string, *const string>(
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
                report_error_i8_2::<14, *const string, 3, *const string, 21, *const string, *const string>(
                    rt::literal(b"layout JSON: \0"),
                    context,
                    rt::literal(b": \0"),
                    name,
                    rt::literal(b" is not allowed here\0"),
                );
                return rt::nothing();
            };
        }
        let has_argument =
            !lookup(annotation, &rt::scoped(string::with_s(c"arg".as_ptr(), rt::zeroed!(allocator<i8>))).0).is_null();
        if has_argument != (*spec_).takes_argument {
            {
                report_error_i8_2::<14, *const string, 3, *const string, 19, *const string, *const string>(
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

pub unsafe fn torque_class_name(ret: *mut string, record: *const JsonObject) {
    let cpp_name: *const string = rt::ok!(require_string(
        record,
        &rt::scoped(string::with_s(c"cpp_name".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        &rt::scoped(string::with_s(c"class".as_ptr(), rt::zeroed!(allocator<i8>))).0
    ));
    rt::ok!(torque_class_name_from_cpp_name(ret, cpp_name, cpp_name));
}

pub unsafe fn torque_field_name(ret: *mut string, record: *const JsonObject, context: *const string) {
    let override_: *const string =
        rt::ok!(annotation_argument(record, crate::lib::string_view::string_view::of(c"V8_TQ_NAME"), context));
    if !override_.is_null() {
        if string::empty(override_) {
            {
                report_error_i8_5::<14, *const string, 22, *const string>(
                    rt::literal(b"layout JSON: \0"),
                    context,
                    rt::literal(b": V8_TQ_NAME is empty\0"),
                );
                return rt::nothing();
            };
        }
        *ret = string::new_copy(override_);
        return;
    }
    *ret = {
        string::new_copy(rt::ok!(require_string(
            record,
            &rt::scoped(string::with_s(c"cpp_name".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            context
        )))
    };
    let _name = rt::guard(ret);
    while !string::empty(ret) && *string::back_mut(ret) as u8 == b'_' {
        string::pop_back(ret);
    }
    if string::empty(ret) {
        {
            report_error_i8_5::<14, *const string, 46, *const string>(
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

pub unsafe fn category_name(category: StorageCategory) -> crate::lib::string_view::string_view {
    match category {
        StorageCategory::Tagged => crate::lib::string_view::string_view::of(c"tagged"),
        StorageCategory::ProtectedTagged => crate::lib::string_view::string_view::of(c"protected tagged"),
        StorageCategory::TrustedPointer => crate::lib::string_view::string_view::of(c"trusted pointer"),
        StorageCategory::ExternalPointer => crate::lib::string_view::string_view::of(c"external pointer"),
        StorageCategory::CppHeapPointer => crate::lib::string_view::string_view::of(c"cpp-heap pointer"),
        StorageCategory::Scalar => crate::lib::string_view::string_view::of(c"scalar"),
    }
}

pub unsafe fn is_bit_field_kind(kind: *const string) -> bool {
    eq_str(kind, c"bitfield".as_ptr()) || eq_str(kind, c"smi_bitfield".as_ptr())
}

pub unsafe fn category_of_storage_kind(kind: *const string) -> optional<StorageCategory> {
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
    if Type::dyn_is_subtype_of(type_, rt::ok!(TypeOracle::get_protected_pointer_type())) {
        return StorageCategory::ProtectedTagged;
    }
    if Type::dyn_is_subtype_of(type_, rt::ok!(TypeOracle::get_trusted_pointer_type())) {
        return StorageCategory::TrustedPointer;
    }
    if Type::dyn_is_subtype_of(type_, rt::ok!(TypeOracle::get_external_pointer_type())) {
        return StorageCategory::ExternalPointer;
    }
    if Type::dyn_is_subtype_of(type_, rt::ok!(TypeOracle::get_cpp_heap_pointer_type())) {
        return StorageCategory::CppHeapPointer;
    }
    if Type::dyn_is_subtype_of(type_, rt::ok!(TypeOracle::get_tagged_type())) {
        return StorageCategory::Tagged;
    }
    StorageCategory::Scalar
}

pub unsafe fn synchronization_name(synchronization: FieldSynchronization) -> crate::lib::string_view::string_view {
    match synchronization {
        FieldSynchronization::None => crate::lib::string_view::string_view::of(c"none"),
        FieldSynchronization::Relaxed => crate::lib::string_view::string_view::of(c"relaxed"),
        FieldSynchronization::AcquireRelease => crate::lib::string_view::string_view::of(c"acquire_release"),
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

pub unsafe fn type_expression_key(ret: *mut string, type_: *mut TypeExpression) {
    {
        let basic: *mut BasicTypeExpression = BasicTypeExpression::dynamic_cast(type_ as *mut AstNode);
        if !basic.is_null() {
            rt::local!(s, stringstream);
            stringstream::construct(s);
            let _s = rt::guard(s);
            {
                for ns in rt::each(
                    vector::<string, allocator<string>>::begin_mut(&raw mut (*basic).namespace_qualification).__i,
                    vector::<string, allocator<string>>::end_mut(&raw mut (*basic).namespace_qualification).__i,
                ) {
                    print_str(
                        print_string((s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, ns),
                        c"::".as_ptr(),
                    );
                }
            }
            print_string(
                (s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                &raw const (*(*basic).name).value,
            );
            if !vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::empty(
                &raw const (*basic).generic_arguments,
            ) {
                print_str((s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, c"<".as_ptr());
                let mut first = true;
                {
                    for argument in rt::values(
                        vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::begin_mut(
                            &raw mut (*basic).generic_arguments,
                        )
                        .__i,
                        vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::end_mut(
                            &raw mut (*basic).generic_arguments,
                        )
                        .__i,
                    ) {
                        if !first {
                            print_str(
                                (s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                                c",".as_ptr(),
                            );
                        }
                        first = false;
                        {
                            rt::temp!(t, string);
                            print_string((s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, {
                                rt::ok!(type_expression_key(t.p(), argument));
                                t.live()
                            });
                        }
                    }
                }
                print_str((s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, c">".as_ptr());
            }
            stringstream::str(ret, s);
            return;
        }
    }
    if !UnionTypeExpression::dynamic_cast(type_ as *mut AstNode).is_null() {
        rt::scoped!(vector<string, allocator<string>>, members = vector::<string, allocator<string>>::new());
        rt::ok!(flatten_union(type_, &raw mut members));
        sort::<__wrap_iter<*mut string>, *mut string, __unwrap_iter_impl<__wrap_iter<*mut string>>>(
            vector::<string, allocator<string>>::begin_mut(&raw mut members),
            vector::<string, allocator<string>>::end_mut(&raw mut members),
        );
        rt::local!(s, stringstream);
        stringstream::construct(s);
        let _s = rt::guard(s);
        let mut i: usize = 0;
        while i < vector::<string, allocator<string>>::size(&raw const members) {
            if i > 0 {
                print_str((s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, c"|".as_ptr());
            }
            print_string(
                (s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                vector::<string, allocator<string>>::index_mut(&raw mut members, i),
            );
            i += 1;
        }
        stringstream::str(ret, s);
        return;
    }
    {
        report_error::<*const [i8; 109], *const [i8; 109]>(rt::literal(b"layout JSON: field type uses an expression form TypeExpressionKey does not support, so it cannot be compared\0"));
        return rt::nothing();
    }
}

/// Build comparison keys from type syntax without resolving aliases. Sort union
/// members because .tq unions and C++ UnionOf may use different orders.
pub unsafe fn flatten_union(type_: *mut TypeExpression, members: *mut vector<string, allocator<string>>) {
    let u: *mut UnionTypeExpression = UnionTypeExpression::dynamic_cast(type_ as *mut AstNode);
    if !u.is_null() {
        rt::ok!(flatten_union((*u).a, members));
        rt::ok!(flatten_union((*u).b, members));
        return;
    }
    {
        rt::temp!(t, string);
        vector::<string, allocator<string>>::push_back_move_5(members, {
            rt::ok!(type_expression_key(t.p(), type_));
            t.live()
        });
    }
}

/// Build comparison keys for array extent expressions. Reject unsupported
/// forms so two unreadable extents cannot compare equal.
pub unsafe fn expression_key(ret: *mut string, expr: *mut Expression) {
    {
        let literal: *mut IntegerLiteralExpression = IntegerLiteralExpression::dynamic_cast(expr as *mut AstNode);
        if !literal.is_null() {
            rt::local!(s, stringstream);
            stringstream::construct(s);
            let _s = rt::guard(s);
            // Extents are non-negative; IntegerLiteral::ToString is not linked
            // into torque.
            if (*literal).value.is_negative() {
                print_str((s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, c"-".as_ptr());
            }
            ostream::shl_usize(
                (s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                (*literal).value.absolute_value(),
            );
            stringstream::str(ret, s);
            return;
        }
    }
    let identifier: *mut IdentifierExpression = IdentifierExpression::dynamic_cast(expr as *mut AstNode);
    if !identifier.is_null() {
        rt::local!(s, stringstream);
        stringstream::construct(s);
        let _s = rt::guard(s);
        {
            for ns in rt::each(
                vector::<string, allocator<string>>::begin_mut(&raw mut (*identifier).namespace_qualification).__i,
                vector::<string, allocator<string>>::end_mut(&raw mut (*identifier).namespace_qualification).__i,
            ) {
                print_str(
                    print_string((s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, ns),
                    c"::".as_ptr(),
                );
            }
        }
        print_string(
            (s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            &raw const (*(*identifier).name).value,
        );
        if !vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::empty(
            &raw const (*identifier).generic_arguments,
        ) {
            print_str((s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, c"<".as_ptr());
            let mut first = true;
            {
                for argument in rt::values(
                    vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::begin_mut(
                        &raw mut (*identifier).generic_arguments,
                    )
                    .__i,
                    vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::end_mut(
                        &raw mut (*identifier).generic_arguments,
                    )
                    .__i,
                ) {
                    if !first {
                        print_str((s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, c",".as_ptr());
                    }
                    first = false;
                    {
                        rt::temp!(t, string);
                        print_string((s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, {
                            rt::ok!(type_expression_key(t.p(), argument));
                            t.live()
                        });
                    }
                }
            }
            print_str((s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, c">".as_ptr());
        }
        stringstream::str(ret, s);
        return;
    }
    {
        let access: *mut FieldAccessExpression = FieldAccessExpression::dynamic_cast(expr as *mut AstNode);
        if !access.is_null() {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                add_copy(
                    ret,
                    {
                        add_str_string(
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
        rt::local!(s, stringstream);
        stringstream::construct(s);
        let _s = rt::guard(s);
        // Render binary operators, which parse as calls, in their source form.
        let callee = &raw const (*(*(*call).callee).name).value;
        if vector::<*mut Expression, allocator<*mut Expression>>::size(&raw const (*call).arguments) == 2
            && vector::<string, allocator<string>>::empty(&raw const (*(*call).callee).namespace_qualification)
            && vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::empty(
                &raw const (*(*call).callee).generic_arguments,
            )
            && none_of_wrap_iter::<*const i8, ExpressionKeyClosure>(
                string::begin(callee),
                string::end(callee),
                ExpressionKeyClosure { _empty: 0 },
            )
        {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                print_str(
                    print_string(
                        print_str(
                            print_string(
                                print_str(
                                    print_string(
                                        print_str(
                                            (s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                                            c"(".as_ptr(),
                                        ),
                                        {
                                            rt::ok!(expression_key(
                                                t.p(),
                                                *vector::<*mut Expression, allocator<*mut Expression>>::index_mut(
                                                    &raw mut (*call).arguments,
                                                    0
                                                )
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
                                *vector::<*mut Expression, allocator<*mut Expression>>::index_mut(
                                    &raw mut (*call).arguments,
                                    1
                                )
                            ));
                            t_2.live()
                        },
                    ),
                    c")".as_ptr(),
                );
            }
            stringstream::str(ret, s);
            return;
        }
        {
            rt::temp!(t, string);
            print_str(
                print_string((s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, {
                    rt::ok!(expression_key(t.p(), (*call).callee as *mut Expression));
                    t.live()
                }),
                c"(".as_ptr(),
            );
        }
        let mut first = true;
        {
            for argument in rt::values(
                vector::<*mut Expression, allocator<*mut Expression>>::begin_mut(&raw mut (*call).arguments).__i,
                vector::<*mut Expression, allocator<*mut Expression>>::end_mut(&raw mut (*call).arguments).__i,
            ) {
                if !first {
                    print_str((s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, c",".as_ptr());
                }
                first = false;
                {
                    rt::temp!(t, string);
                    print_string((s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, {
                        rt::ok!(expression_key(t.p(), argument));
                        t.live()
                    });
                }
            }
        }
        print_str((s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, c")".as_ptr());
        stringstream::str(ret, s);
        return;
    }
    let conditional: *mut ConditionalExpression = ConditionalExpression::dynamic_cast(expr as *mut AstNode);
    if !conditional.is_null() {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            rt::temp!(t_5, string);
            rt::temp!(t_6, string);
            rt::temp!(t_7, string);
            rt::temp!(t_8, string);
            add_str_string(
                ret,
                {
                    add(
                        t_8.p(),
                        {
                            add_str_string(
                                t_6.p(),
                                {
                                    add(
                                        t_5.p(),
                                        {
                                            add_str_string(
                                                t_3.p(),
                                                {
                                                    add_str(t_2.p(), c"(".as_ptr(), {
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

rt::forward!(ExpressionKeyClosure as CallWithSeed<i8, bool, 0, 0>: call(this: *const Self, c: i8) -> bool = Self::call);

pub unsafe fn index_key(ret: *mut string, index: *const ClassFieldIndexInfo) {
    rt::ok!(expression_key(ret, (*index).expr));
    let _result = rt::guard(ret);
    if (*index).optional {
        string::add_assign_i8(ret, b'?' as i8);
    }
    core::mem::forget(_result);
}

/// Non-named super types cannot identify a layout-record boundary.
pub unsafe fn torque_super_name(ret: *mut string, super_: *mut TypeExpression) {
    let basic: *mut BasicTypeExpression = BasicTypeExpression::dynamic_cast(super_ as *mut AstNode);
    *ret = if basic.is_null() {
        string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))
    } else {
        string::new_copy(&raw const (*(*basic).name).value)
    };
}

pub unsafe fn field_key(ret: *mut string, field: *const ClassFieldExpression) {
    rt::local!(s, stringstream);
    stringstream::construct(s);
    let _s = rt::guard(s);
    print_string(
        (s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        &raw const (*(*field).name_and_type.name).value,
    );
    if __optional_storage_base::<ClassFieldIndexInfo, OptionalDestructBaseTrue<ClassFieldIndexInfo>>::has_value_2(
        &raw const (*field).index.base.base.base.base.base,
    ) {
        {
            rt::temp!(t, string);
            print_str(
                print_string(
                    print_str((s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, c"[".as_ptr()),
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
        rt::temp!(t, string);
        print_string(
            print_str((s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, c": ".as_ptr()),
            {
                rt::ok!(type_expression_key(t.p(), (*field).name_and_type.type_));
                t.live()
            },
        );
    }
    if (*field).const_qualified {
        print_str((s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, c" const".as_ptr());
    }
    if !matches!((*field).synchronization, FieldSynchronization::None) {
        print_string_view(
            print_str((s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, c" ".as_ptr()),
            synchronization_name((*field).synchronization),
        );
    }
    if (*field).custom_weak_marking {
        print_str((s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, c" customWeak".as_ptr());
    }
    stringstream::str(ret, s);
}

pub unsafe fn load_layout_document(ret: *mut JsonValue, layout_json_path: *const string) {
    rt::local!(stream, ifstream);
    ifstream::construct_with_s_string(stream, layout_json_path, ios_base::IN);
    let _stream = rt::guard(stream);
    if !ios::good(rt::virtual_base_const::<ifstream, ios>(stream, -3)) {
        {
            report_error_i8_4::<26, *const string, *const string>(
                rt::literal(b"cannot open layout JSON: \0"),
                layout_json_path,
            );
            return rt::nothing();
        };
    }
    rt::scoped!(
        string,
        content = string::with_first_i8_2(
            istreambuf_iterator::from_istream(stream as *mut istream),
            istreambuf_iterator::new(),
            rt::zeroed!(allocator<i8>)
        )
    );
    rt::local!(parse_result, JsonParserResult);
    rt::ok!(parse_json(parse_result, &raw const content));
    let _parse_result = rt::guard(parse_result);
    if __optional_storage_base::<TorqueMessage, __optional_destruct_base<TorqueMessage>>::has_value(
        &raw const (*parse_result).error.base.base.base.base.base,
    ) {
        {
            report_error_4::<13, *const string, 21, *mut string, *mut string>(
                rt::literal(b"layout JSON \0"),
                layout_json_path,
                rt::literal(b" is not valid JSON: \0"),
                &raw mut (*OptionalTorqueMessage::arrow_mut(&raw mut (*parse_result).error)).message,
            );
            return rt::nothing();
        };
    }
    if !JsonValue::is_object(&raw const (*parse_result).value) {
        {
            report_error_i8_5::<13, *const string, 21, *const string>(
                rt::literal(b"layout JSON \0"),
                layout_json_path,
                rt::literal(b": expected an object\0"),
            );
            return rt::nothing();
        };
    }
    let document = JsonValue::to_object_mut(&raw mut (*parse_result).value) as *const JsonObject;
    let version: *const JsonValue = rt::ok!(require(
        document,
        &rt::scoped(string::with_s(c"schema_version".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        &rt::scoped(string::with_s(c"document".as_ptr(), rt::zeroed!(allocator<i8>))).0
    ));
    if !JsonValue::is_number(version) || JsonValue::to_number(version) != SUPPORTED_SCHEMA_VERSION as f64 {
        {
            report_error_i8_2::<13, *const string, 40, *const i32, 2, *const string, *const i32>(
                rt::literal(b"layout JSON \0"),
                layout_json_path,
                rt::literal(b": unsupported schema version (expected \0"),
                SUPPORTED_SCHEMA_VERSION_STATIC.p(),
                rt::literal(b")\0"),
            );
            return rt::nothing();
        };
    }
    *ret = JsonValue::new_move(&raw mut (*parse_result).value);
}

/// Offsets and sizes are valid only for the target configuration that produced
/// them. Check it explicitly because a class without a .tq body has no fields
/// that could catch a mismatch indirectly.
pub unsafe fn verify_config(document_value: *const JsonValue, layout_json_path: *const string) {
    let config_value: *const JsonValue = rt::ok!(require(
        JsonValue::to_object(document_value),
        &rt::scoped(string::with_s(c"config".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        &rt::scoped(string::with_s(c"document".as_ptr(), rt::zeroed!(allocator<i8>))).0
    ));
    if !JsonValue::is_object(config_value) {
        {
            report_error_i8_5::<13, *const string, 28, *const string>(
                rt::literal(b"layout JSON \0"),
                layout_json_path,
                rt::literal(b": \"config\" is not an object\0"),
            );
            return rt::nothing();
        };
    }
    let config: *const JsonObject = JsonValue::to_object(config_value);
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
        let mut actual: usize = rt::ok!(require_size(
            config,
            &rt::scoped(string::with_s((*expectation).key, rt::zeroed!(allocator<i8>))).0,
            &rt::scoped(string::with_s(c"config".as_ptr(), rt::zeroed!(allocator<i8>))).0
        ));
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
        MapJsonObject::destroy_4(&raw mut (*this).by_torque_name);
        MapJsonObject::destroy_4(&raw mut (*this).by_cpp_name);
    }
}

impl rt::Destroy for RecordIndexes {
    #[inline(always)]
    unsafe fn destroy(this: *mut RecordIndexes) { RecordIndexes::destroy(this) }
}

pub unsafe fn index_records(ret: *mut RecordIndexes, document_value: *const JsonValue) {
    let document: *const JsonObject = JsonValue::to_object(document_value);
    let classes: *const JsonValue = rt::ok!(require(
        document,
        &rt::scoped(string::with_s(c"classes".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        &rt::scoped(string::with_s(c"document".as_ptr(), rt::zeroed!(allocator<i8>))).0
    ));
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
    let range: *const JsonArray = JsonValue::to_array(classes);
    for record in rt::each(JsonArray::begin(range).__i, JsonArray::end(range).__i) {
        if !JsonValue::is_object(record) {
            {
                report_error::<*const [i8; 43], *const [i8; 43]>(rt::literal(
                    b"layout JSON: class record is not an object\0",
                ));
                return rt::nothing();
            };
        }
        let object: *const JsonObject = JsonValue::to_object(record);
        let cpp_name: *const string = rt::ok!(require_string(
            object,
            &rt::scoped(string::with_s(c"cpp_name".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            &rt::scoped(string::with_s(c"class".as_ptr(), rt::zeroed!(allocator<i8>))).0
        ));
        if !MapJsonObject::emplace::<
            *const string,
            *mut *const JsonObject,
            TreeNodeJsonObject,
            *const string,
            *const JsonObject,
            (),
        >(&raw mut (*ret).by_cpp_name, cpp_name, &mut { object })
        .second
        {
            {
                report_error_i8_5::<42, *const string, 2, *const string>(
                    rt::literal(b"layout JSON: duplicate C++ class record \"\0"),
                    cpp_name,
                    rt::literal(b"\"\0"),
                );
                return rt::nothing();
            };
        }
        rt::ok!(validate_annotations(object, AnnotationOn::Class, cpp_name));
        let fields: *const JsonValue =
            lookup(object, &rt::scoped(string::with_s(c"fields".as_ptr(), rt::zeroed!(allocator<i8>))).0);
        if !fields.is_null() && JsonValue::is_array(fields) {
            let range_2: *const JsonArray = JsonValue::to_array(fields);
            for field in rt::each(JsonArray::begin(range_2).__i, JsonArray::end(range_2).__i) {
                if !JsonValue::is_object(field) {
                    continue;
                }
                rt::ok!(validate_annotations(JsonValue::to_object(field), AnnotationOn::Field, cpp_name));
            }
        }
        let tail: *const JsonValue =
            lookup(object, &rt::scoped(string::with_s(c"tail".as_ptr(), rt::zeroed!(allocator<i8>))).0);
        if !tail.is_null() && JsonValue::is_object(tail) {
            rt::ok!(validate_annotations(JsonValue::to_object(tail), AnnotationOn::Tail, cpp_name));
        }
        rt::local!(torque_name, string);
        rt::ok!(torque_class_name(torque_name, object));
        let _torque_name = rt::guard(torque_name);
        let pair { first: torque_it, second: torque_inserted } =
            MapJsonObject::emplace::<
                *mut string,
                *mut *const JsonObject,
                TreeNodeJsonObject,
                *mut string,
                *const JsonObject,
                unique_ptr_2<TreeNodeJsonObject, __tree_node_destructor<allocator<TreeNodeJsonObject>>>,
            >(&raw mut (*ret).by_torque_name, torque_name, &mut { object });
        if !torque_inserted {
            {
                report_error_3::<
                    *const [i8; 26],
                    *const string,
                    [i8; 6],
                    string,
                    *const [i8; 27],
                    *mut string,
                    *mut string,
                >(
                    rt::literal(b"layout JSON: C++ classes \0"),
                    rt::ok!(require_string(
                        (*MapIteratorJsonObject::arrow(&raw const torque_it)).second,
                        &rt::scoped(string::with_s(c"cpp_name".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                        torque_name
                    )),
                    rt::literal(b" and \0"),
                    cpp_name,
                    rt::literal(b" both map to Torque class \0"),
                    torque_name,
                );
                return rt::nothing();
            };
        }
    }
    core::mem::forget(_records);
}

pub unsafe fn optional_bool(record: *const JsonObject, key: *const string, context: *const string) -> bool {
    let value: *const JsonValue = lookup(record, key);
    if value.is_null() {
        return false;
    }
    if !JsonValue::is_bool(value) {
        {
            report_error_i8_2::<14, *const string, 8, *const string, 19, *const string, *const string>(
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

pub unsafe fn read_synchronization(record: *const JsonObject, context: *const string) -> FieldSynchronization {
    let relaxed: bool =
        rt::ok!(has_annotation(record, crate::lib::string_view::string_view::of(c"V8_TQ_RELAXED"), context));
    let acq_rel: bool =
        rt::ok!(has_annotation(record, crate::lib::string_view::string_view::of(c"V8_TQ_ACQ_REL"), context));
    if relaxed && acq_rel {
        {
            report_error_i8_5::<14, *const string, 53, *const string>(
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

pub unsafe fn lookup_tail(record: *const JsonObject, name: *const string) -> *const JsonObject {
    let tail: *const JsonValue =
        lookup(record, &rt::scoped(string::with_s(c"tail".as_ptr(), rt::zeroed!(allocator<i8>))).0);
    if tail.is_null() {
        return std::ptr::null::<JsonObject>();
    }
    if !JsonValue::is_object(tail) {
        {
            report_error_i8_5::<14, *const string, 26, *const string>(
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
    class_record: *const JsonObject,
    tail_record: *const JsonObject,
    context: *const string,
) -> TailRepresentation {
    let has_length: bool =
        rt::ok!(has_annotation(class_record, crate::lib::string_view::string_view::of(c"V8_TQ_TAIL_LENGTH"), context));
    let no_tail: bool =
        rt::ok!(has_annotation(class_record, crate::lib::string_view::string_view::of(c"V8_TQ_NO_TAIL"), context));
    if has_length && no_tail {
        {
            report_error_i8_5::<14, *const string, 52, *const string>(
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
                report_error_i8_2::<14, *const string, 3, *mut *const i8, 33, *const string, *const i8>(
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
    ret: *mut vector<*const JsonObject, allocator<*const JsonObject>>,
    record: *const JsonObject,
    name: *const string,
    records_by_cpp_name: *const MapJsonObject,
    is_boundary: BoundaryPredicate,
) where
    BoundaryPredicate: Call,
{
    *ret =
        vector::<*const JsonObject, allocator<*const JsonObject>>::from_initializer_list_ptr(initializer_list::of(&[
            record,
        ]));
    let _groups = rt::guard(ret);
    let mut outermost = record;
    loop {
        let base: *const JsonValue = rt::ok!(require(
            outermost,
            &rt::scoped(string::with_s(c"base".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            name
        ));
        if (*base).tag == JsonValue::IS_NULL {
            break;
        }
        if !JsonValue::is_string(base) {
            {
                report_error_i8_5::<14, *const string, 25, *const string>(
                    rt::literal(b"layout JSON: \0"),
                    name,
                    rt::literal(b": \"base\" is not a string\0"),
                );
                return rt::nothing();
            };
        }
        if {
            rt::temp!(t, string);
            <BoundaryPredicate as Call>::call(&raw const is_boundary, {
                rt::ok!(torque_class_name_from_cpp_name(t.p(), JsonValue::to_string(base), name));
                t.live()
            })
        } {
            break;
        }
        let parent_it: MapConstIteratorJsonObject =
            MapJsonObject::find_string(records_by_cpp_name, JsonValue::to_string(base));
        if eq_tree_const_iterator::<string, *const JsonObject, TreeNodeJsonObject>(
            parent_it,
            MapJsonObject::end(records_by_cpp_name),
        ) {
            {
                report_error_i8_2::<14, *const string, 12, *const string, 22, *const string, *const string>(
                    rt::literal(b"layout JSON: \0"),
                    name,
                    rt::literal(b": C++ base \0"),
                    JsonValue::to_string(base),
                    rt::literal(b" has no layout record\0"),
                );
                return rt::nothing();
            };
        }
        outermost = (*MapConstIteratorJsonObject::arrow(&raw const parent_it)).second;
        if !lookup(outermost, &rt::scoped(string::with_s(c"tail".as_ptr(), rt::zeroed!(allocator<i8>))).0).is_null() {
            {
                report_error_i8_2::<14, *const string, 12, *const string, 21, *const string, *const string>(
                    rt::literal(b"layout JSON: \0"),
                    name,
                    rt::literal(b": C++ base \0"),
                    JsonValue::to_string(base),
                    rt::literal(b" has a flexible tail\0"),
                );
                return rt::nothing();
            };
        }
        vector::<*const JsonObject, allocator<*const JsonObject>>::insert_copy_json_object(
            ret,
            __wrap_iter::<*const *const JsonObject>::from_ptr(
                vector::<*const JsonObject, allocator<*const JsonObject>>::begin_mut(ret),
            ),
            &raw const outermost,
        );
    }
    core::mem::forget(_groups);
}

pub trait Call: Sized {
    unsafe fn call(this: *const Self, base: *const string) -> bool;
}

pub unsafe fn require_fields(group: *const JsonObject, name: *const string) -> *const JsonArray {
    let fields_value: *const JsonValue =
        rt::ok!(require(group, &rt::scoped(string::with_s(c"fields".as_ptr(), rt::zeroed!(allocator<i8>))).0, name));
    if !JsonValue::is_array(fields_value) {
        {
            report_error_i8_5::<14, *const string, 27, *const string>(
                rt::literal(b"layout JSON: \0"),
                name,
                rt::literal(b": \"fields\" is not an array\0"),
            );
            return rt::nothing();
        };
    }
    JsonValue::to_array(fields_value)
}

pub unsafe fn require_field_object(field: *const JsonValue, name: *const string) -> *const JsonObject {
    if !JsonValue::is_object(field) {
        {
            report_error_i8_5::<14, *const string, 25, *const string>(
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
    ret: *mut vector<*const JsonObject, allocator<*const JsonObject>>,
    groups: *const vector<*const JsonObject, allocator<*const JsonObject>>,
    name: *const string,
) {
    *ret = vector::<*const JsonObject, allocator<*const JsonObject>>::new();
    let _fields = rt::guard(ret);
    for group in rt::values(
        vector::<*const JsonObject, allocator<*const JsonObject>>::begin(groups).__i,
        vector::<*const JsonObject, allocator<*const JsonObject>>::end(groups).__i,
    ) {
        let range: *const JsonArray = rt::ok!(require_fields(group, name));
        for field in rt::each(JsonArray::begin(range).__i, JsonArray::end(range).__i) {
            vector::<*const JsonObject, allocator<*const JsonObject>>::push_back_move_7(
                ret,
                rt::ok!(require_field_object(field, name)),
            );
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
        MapJsonObject::destroy_4(&raw mut (*this).records_by_cpp_name);
        MapClassType::destroy_4(&raw mut (*this).classes_by_name);
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, layout_json_path: *const string) {
        {
            rt::local!(range, vector<*const ClassType, allocator<*const ClassType>>);
            TypeOracle::get_classes(range);
            let _range = rt::guard(range);
            for type_ in rt::values(
                vector::<*const ClassType, allocator<*const ClassType>>::begin_mut(range).__i,
                vector::<*const ClassType, allocator<*const ClassType>>::end_mut(range).__i,
            ) {
                *MapClassType::index_copy_string_2(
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
        let mut begin: MapIteratorJsonObject = MapJsonObject::begin_mut(&raw mut (*this).records_by_cpp_name);
        let end: MapIteratorJsonObject = MapJsonObject::end_mut(&raw mut (*this).records_by_cpp_name);
        while ne::<string, *const JsonObject, TreeNodeJsonObject>(begin, end) {
            let entry = MapIteratorJsonObject::deref(&raw const begin) as *const pair<string, *const JsonObject>;
            rt::ok!(Self::verify_class(this, (*entry).second));
            MapIteratorJsonObject::inc(&raw mut begin);
        }
    }

    #[inline]
    pub unsafe fn verify_class(this: *mut Self, record: *const JsonObject) {
        rt::local!(name, string);
        rt::ok!(torque_class_name(name, record));
        let _name = rt::guard(name);
        // The layout JSON also contains classes Torque does not know.
        let it: MapIteratorClassType = MapClassType::find_mut_string_2(&raw mut (*this).classes_by_name, name);
        if map::eq::<string, *const ClassType, TreeNodeClassType>(
            it,
            MapClassType::end_mut(&raw mut (*this).classes_by_name),
        ) {
            return;
        }
        let type_ = (*MapIteratorClassType::arrow(&raw const it)).second;
        if !ClassType::is_layout_defined_in_cpp(type_) {
            return;
        }
        // Classes without a .tq body, such as BigIntBase and Code, have no fields.
        if ClassType::has_undefined_layout(type_) {
            return;
        }
        // Skip C++-only bases to find the base declared in Torque.
        let mut groups = rt::room!(vector<*const JsonObject, allocator<*const JsonObject>>);
        rt::ok!(collapse_cpp_only_bases::<VerifyClassClosure>(
            &raw mut groups,
            record,
            name,
            &raw const (*this).records_by_cpp_name,
            VerifyClassClosure { this_: this }
        ));
        let _groups = rt::guard(&raw mut groups);
        rt::ok!(Self::verify_base(
            this,
            type_,
            *vector::<*const JsonObject, allocator<*const JsonObject>>::front_mut(&raw mut groups),
            name
        ));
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
    pub unsafe fn call(this: *const Self, base: *const string) -> bool {
        MapClassType::count_string(&raw const (*(*this).this_).classes_by_name, base) > 0
    }
}

impl LayoutVerifier {
    #[inline]
    pub unsafe fn verify_base(
        this: *mut Self,
        type_: *const ClassType,
        record: *const JsonObject,
        name: *const string,
    ) {
        let super_: *const ClassType = ClassType::get_super_class(type_);
        let base: *const JsonValue =
            rt::ok!(require(record, &rt::scoped(string::with_s(c"base".as_ptr(), rt::zeroed!(allocator<i8>))).0, name));
        if (*base).tag == JsonValue::IS_NULL {
            if !super_.is_null() {
                {
                    rt::temp!(t, MessageBuilder);
                    MessageBuilder::position(
                        {
                            error_4::<*const [i8; 7], *const string, *const [i8; 42], *const string, *const string>(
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
                report_error_i8_5::<14, *const string, 25, *const string>(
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
                        error_i8_3::<7, *const string, 23, *const string, 18, *const string, *const string>(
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
        rt::local!(torque_base, string);
        rt::ok!(torque_class_name_from_cpp_name(torque_base, JsonValue::to_string(base), name));
        let _torque_base = rt::guard(torque_base);
        if !eq(AggregateType::name(super_ as *const AggregateType), torque_base) {
            {
                rt::temp!(t, MessageBuilder);
                MessageBuilder::position(
                    {
                        error_3::<
                            *const [i8; 7],
                            *const string,
                            [i8; 22],
                            *const string,
                            *const [i8; 18],
                            *const string,
                            *const string,
                            *const string,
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
        let mut base_size: usize = rt::ok!(require_size(
            record,
            &rt::scoped(string::with_s(c"base_size".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            name
        ));
        let mut super_size: optional<usize> = ResidueClass::single_value(&rt::ok!(ClassType::size(super_)));
        if !super_size.base.base.base.base.base.has_value()
            || *optional::<usize>::deref_mut(&raw mut super_size) != base_size
        {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, MessageBuilder);
                MessageBuilder::position(
                    {
                        error_usize::<7, 10, string, 6, 10, *mut string, 11, string>(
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
                                    *t.p() = string::with_s(c"dynamic".as_ptr(), rt::zeroed!(allocator<i8>));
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
        groups: *const vector<*const JsonObject, allocator<*const JsonObject>>,
        record: *const JsonObject,
        name: *const string,
    ) {
        rt::local!(json_fields, vector<*const JsonObject, allocator<*const JsonObject>>);
        rt::ok!(collect_fields(json_fields, groups, name));
        let _json_fields = rt::guard(json_fields);
        let tail_record: *const JsonObject = rt::ok!(lookup_tail(record, name));
        // For an unspecified tail representation, verify the fixed header and
        // require indexed fields after it.
        let tail_representation: TailRepresentation = rt::ok!(get_tail_representation(record, tail_record, name));
        let tail_is_indexed_field = matches!(tail_representation, TailRepresentation::IndexedField);
        let torque_fields: *const vector<Field, allocator<Field>> =
            rt::ok!(AggregateType::fields(type_ as *const AggregateType));
        if matches!(tail_representation, TailRepresentation::None | TailRepresentation::IndexedField) {
            let mut expected_count: usize =
                vector::<*const JsonObject, allocator<*const JsonObject>>::size(json_fields)
                    .wrapping_add(if tail_is_indexed_field { 1i32 } else { 0i32 } as usize);
            if vector::<Field, allocator<Field>>::size(torque_fields) != expected_count {
                {
                    let mut t = rt::room!(usize);
                    rt::temp!(t_2, MessageBuilder);
                    MessageBuilder::position(
                        {
                            error_3::<
                                *const [i8; 7],
                                *const string,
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
                                    t = vector::<Field, allocator<Field>>::size(torque_fields);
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
            if vector::<Field, allocator<Field>>::size(torque_fields)
                < vector::<*const JsonObject, allocator<*const JsonObject>>::size(json_fields)
            {
                {
                    let mut t = rt::room!(usize);
                    let mut t_2 = rt::room!(usize);
                    rt::temp!(t_3, MessageBuilder);
                    MessageBuilder::position(
                        {
                            error_i8::<7, *const string, 18, usize, 50, *mut usize, 10, usize, usize>(
                                t_3.p(),
                                rt::literal(b"class \0"),
                                name,
                                rt::literal(b": C++ layout has \0"),
                                {
                                    t = vector::<*const JsonObject, allocator<*const JsonObject>>::size(json_fields);
                                    &raw mut t
                                },
                                rt::literal(b" fixed field(s) before the tail, Torque has only \0"),
                                {
                                    t_2 = vector::<Field, allocator<Field>>::size(torque_fields);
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
            let mut i: usize = vector::<*const JsonObject, allocator<*const JsonObject>>::size(json_fields);
            while i < vector::<Field, allocator<Field>>::size(torque_fields) {
                if !__optional_storage_base::<ClassFieldIndexInfo, OptionalDestructBaseTrue<ClassFieldIndexInfo>>::has_value_2(&raw const (*vector::<Field, allocator<Field>>::index(torque_fields, i)).index.base.base.base.base.base) {
                    {
                        rt::temp!(t, MessageBuilder);
                        MessageBuilder::position({
                            error_i8_3::<7, *const string, 16, *const string, 50, *const string, *const string>(t.p(), rt::literal(b"class \0"), name, rt::literal(b": Torque field \0"), &raw const (*vector::<Field, allocator<Field>>::index(torque_fields, i)).name_and_type.name, rt::literal(b" is not indexed but lies in the C++ flexible tail\0"));
                            t.live()
                        }, (*vector::<Field, allocator<Field>>::index(torque_fields, i)).pos);
                    }
                    return;
                }
                i += 1;
            }
        }
        let mut i: usize = 0;
        while i < vector::<*const JsonObject, allocator<*const JsonObject>>::size(json_fields) {
            rt::ok!(Self::verify_field(
                this,
                name,
                vector::<Field, allocator<Field>>::index(torque_fields, i),
                *vector::<*const JsonObject, allocator<*const JsonObject>>::index_mut(json_fields, i)
            ));
            i += 1;
        }
        if tail_is_indexed_field {
            rt::ok!(Self::verify_tail(
                this,
                name,
                vector::<Field, allocator<Field>>::back(torque_fields),
                record,
                tail_record
            ));
        }
        let mut size: usize = rt::ok!(require_size(
            record,
            &rt::scoped(string::with_s(c"size".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            name
        ));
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
                                *const string,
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
                            error_i8::<7, *const string, 13, usize, 10, *mut usize, 11, *mut usize, *mut usize>(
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
            let last_is_named_const_array = !vector::<Field, allocator<Field>>::empty(torque_fields) && __optional_storage_base::<ClassFieldIndexInfo, OptionalDestructBaseTrue<ClassFieldIndexInfo>>::has_value_2(&raw const (*vector::<Field, allocator<Field>>::back(torque_fields)).index.base.base.base.base.base) && (*vector::<Field, allocator<Field>>::back(torque_fields)).index_is_constant && !constant_index_extent(vector::<Field, allocator<Field>>::back(torque_fields)).base.base.base.base.base.has_value();
            let last_json: *const JsonObject =
                if vector::<*const JsonObject, allocator<*const JsonObject>>::empty(json_fields) {
                    std::ptr::null::<JsonObject>()
                } else {
                    *vector::<*const JsonObject, allocator<*const JsonObject>>::back_mut(json_fields)
                };
            if !last_is_named_const_array || last_json.is_null() {
                {
                    rt::temp!(t, MessageBuilder);
                    MessageBuilder::position(
                        {
                            error_i8_6::<7, *const string, 58, *const string>(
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
                let mut last_offset: usize = rt::ok!(require_size(
                    last_json,
                    &rt::scoped(string::with_s(c"offset".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                    name
                ));
                let last_size: usize = rt::ok!(require_size(
                    last_json,
                    &rt::scoped(string::with_s(c"size".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                    name
                ));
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
        class_name: *const string,
        field: *const Field,
        record: *const JsonObject,
    ) {
        rt::local!(name, string);
        rt::ok!(torque_field_name(name, record, class_name));
        let _name = rt::guard(name);
        let mut context = rt::room!(string);
        {
            rt::temp!(t, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_4, string);
            rt::temp!(t_5, string);
            add_str_string(
                &raw mut context,
                {
                    add_copy(
                        t_5.p(),
                        {
                            add_str_string(
                                t_2.p(),
                                {
                                    add_copy(
                                        t_3.p(),
                                        {
                                            add_copy_copy_str(t.p(), class_name, c".".as_ptr());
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
                                *t_4.p() = string::with_s(c"cpp_name".as_ptr(), rt::zeroed!(allocator<i8>));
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
                        error_i8_3::<7, *mut string, 19, *const string, 6, *mut string, *const string>(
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
        if __optional_storage_base::<ClassFieldIndexInfo, OptionalDestructBaseTrue<ClassFieldIndexInfo>>::has_value_2(
            &raw const (*field).index.base.base.base.base.base,
        ) && !(*field).index_is_constant
        {
            {
                rt::temp!(t, MessageBuilder);
                MessageBuilder::position(
                    {
                        error_i8_6::<7, *mut string, 52, *mut string>(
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
        let mut offset: usize = rt::ok!(require_size(
            record,
            &rt::scoped(string::with_s(c"offset".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            &raw const context
        ));
        if !(*field).offset.base.base.base.base.base.has_value()
            || *optional::<usize>::deref(&raw const (*field).offset) != offset
        {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, MessageBuilder);
                MessageBuilder::position(
                    {
                        error_i8::<7, *mut string, 13, usize, 10, *mut string, 11, *mut usize, string>(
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
                                    *t.p() = string::with_s(c"dynamic".as_ptr(), rt::zeroed!(allocator<i8>));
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
        let mut size: usize = rt::ok!(require_size(
            record,
            &rt::scoped(string::with_s(c"size".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            &raw const context
        ));
        let mut extent: usize = 1;
        if !lookup(record, &rt::scoped(string::with_s(c"array_extent".as_ptr(), rt::zeroed!(allocator<i8>))).0).is_null() {
            extent = rt::ok!(require_size(record, &rt::scoped(string::with_s(c"array_extent".as_ptr(), rt::zeroed!(allocator<i8>))).0, &raw const context));
            if !__optional_storage_base::<ClassFieldIndexInfo, OptionalDestructBaseTrue<ClassFieldIndexInfo>>::has_value_2(&raw const (*field).index.base.base.base.base.base) || !(*field).index_is_constant {
                {
                    rt::temp!(t, MessageBuilder);
                    MessageBuilder::position({
                        error_i8_3::<7, *mut string, 6, *mut usize, 33, *mut string, *mut usize>(t.p(), rt::literal(b"field \0"), &raw mut context, rt::literal(b": a [\0"), &raw mut extent, rt::literal(b"] array in C++ but not in Torque\0"));
                        t.live()
                    }, (*field).pos);
                }
            } else {
                let mut torque_extent: optional<usize> = constant_index_extent(field);
                if torque_extent.base.base.base.base.base.has_value() && *optional::<usize>::deref_mut(&raw mut torque_extent) != extent {
                    // Torque does not expose the value of a named constant in this AST.
                    {
                        rt::temp!(t, MessageBuilder);
                        MessageBuilder::position({
                            error_i8::<7, *mut string, 6, usize, 18, *mut usize, 12, *mut usize, *mut usize>(t.p(), rt::literal(b"field \0"), &raw mut context, rt::literal(b": a [\0"), &raw mut extent, rt::literal(b"] array in C++, [\0"), optional::<usize>::deref_mut(&raw mut torque_extent), rt::literal(b"] in Torque\0"));
                            t.live()
                        }, (*field).pos);
                    }
                }
            }
        } else if __optional_storage_base::<ClassFieldIndexInfo, OptionalDestructBaseTrue<ClassFieldIndexInfo>>::has_value_2(&raw const (*field).index.base.base.base.base.base) {
            {
                rt::temp!(t, MessageBuilder);
                MessageBuilder::position({
                    error_i8_6::<7, *mut string, 38, *mut string>(t.p(), rt::literal(b"field \0"), &raw mut context, rt::literal(b": indexed in Torque but scalar in C++\0"));
                    t.live()
                }, (*field).pos);
            }
        }
        let element_size: usize = {
            rt::temp!(t, TupleUsizeString);
            *get_usize({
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
                        error_i8::<7, *mut string, 3, usize, 18, *mut usize, 11, *mut usize, usize>(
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
        rt::ok!(Self::verify_category(
            this,
            &raw const context,
            field,
            record,
            &rt::scoped(string::with_s(c"storage".as_ptr(), rt::zeroed!(allocator<i8>))).0
        ));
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
        context: *const string,
        field: *const Field,
        record: *const JsonObject,
    ) {
        let storage: *const JsonValue =
            lookup(record, &rt::scoped(string::with_s(c"storage".as_ptr(), rt::zeroed!(allocator<i8>))).0);
        if storage.is_null() || !JsonValue::is_object(storage) {
            return;
        }
        let s: *const JsonObject = JsonValue::to_object(storage);
        let kind: *const JsonValue =
            lookup(s, &rt::scoped(string::with_s(c"kind".as_ptr(), rt::zeroed!(allocator<i8>))).0);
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
                rt::temp!(t_2, string);
                rt::temp!(t_3, MessageBuilder);
                MessageBuilder::position(
                    {
                        error_i8::<7, *const string, 21, *const i8, 9, *mut string, 11, *const i8, string>(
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
        rt::local!(struct_name, string);
        rt::ok!(torque_bit_field_struct_name(struct_name, s, context));
        let _struct_name = rt::guard(struct_name);
        if !eq(BitFieldStructType::name(type_), struct_name) {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, MessageBuilder);
                MessageBuilder::position(
                    {
                        error_3::<
                            *const [i8; 7],
                            *const string,
                            [i8; 30],
                            *const string,
                            *const [i8; 15],
                            *const string,
                            *const string,
                            *const string,
                        >(
                            t_2.p(),
                            rt::literal(b"field \0"),
                            context,
                            rt::literal(b": the C++ bit field group is \0"),
                            rt::ok!(require_string(
                                s,
                                {
                                    *t.p() = string::with_s(c"name".as_ptr(), rt::zeroed!(allocator<i8>));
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
        let bits: *const JsonValue =
            rt::ok!(require(s, &rt::scoped(string::with_s(c"bits".as_ptr(), rt::zeroed!(allocator<i8>))).0, context));
        if !JsonValue::is_array(bits) {
            {
                report_error_i8_5::<14, *const string, 25, *const string>(
                    rt::literal(b"layout JSON: \0"),
                    context,
                    rt::literal(b": \"bits\" is not an array\0"),
                );
                return rt::nothing();
            };
        }
        let torque_bits: *const vector<BitField, allocator<BitField>> = BitFieldStructType::fields(type_);
        if JsonArray::size(JsonValue::to_array(bits)) != vector::<BitField, allocator<BitField>>::size(torque_bits) {
            {
                let mut t = rt::room!(usize);
                let mut t_2 = rt::room!(usize);
                rt::temp!(t_3, MessageBuilder);
                MessageBuilder::position(
                    {
                        error_3::<
                            *const [i8; 7],
                            *const string,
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
                                t = JsonArray::size(JsonValue::to_array(bits));
                                &raw mut t
                            },
                            rt::literal(b" bit field(s), Torque has \0"),
                            {
                                t_2 = vector::<BitField, allocator<BitField>>::size(torque_bits);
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
        while i < vector::<BitField, allocator<BitField>>::size(torque_bits) {
            'next: {
                let bit: *const JsonValue = JsonArray::index(JsonValue::to_array(bits), i);
                if !JsonValue::is_object(bit) {
                    {
                        report_error_i8_5::<14, *const string, 29, *const string>(
                            rt::literal(b"layout JSON: \0"),
                            context,
                            rt::literal(b": bit field is not an object\0"),
                        );
                        return rt::nothing();
                    };
                }
                let b: *const JsonObject = JsonValue::to_object(bit);
                let mut num_bits: usize = rt::ok!(require_size(
                    b,
                    &rt::scoped(string::with_s(c"num_bits".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                    context
                ));
                rt::local!(name, string);
                rt::ok!(torque_bit_field_name(
                    name,
                    rt::ok!(require_string(
                        b,
                        &rt::scoped(string::with_s(c"cpp_name".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                        context
                    )),
                    num_bits,
                    context
                ));
                let _name = rt::guard(name);
                let torque_bit: *const BitField = vector::<BitField, allocator<BitField>>::index(torque_bits, i);
                if !eq(&raw const (*torque_bit).name_and_type.name, name) {
                    {
                        rt::temp!(t, MessageBuilder);
                        MessageBuilder::position(
                            {
                                error_2::<
                                    *const [i8; 7],
                                    *const string,
                                    [i8; 17],
                                    *mut usize,
                                    [i8; 5],
                                    *mut string,
                                    [i8; 19],
                                    *const string,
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
                let mut offset: usize = rt::ok!(require_size(
                    b,
                    &rt::scoped(string::with_s(c"offset".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                    context
                ));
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
        class_name: *const string,
        field: *const Field,
        class_record: *const JsonObject,
        record: *const JsonObject,
    ) {
        rt::local!(name, string);
        rt::ok!(torque_field_name(name, record, class_name));
        let _name = rt::guard(name);
        let mut context = rt::room!(string);
        {
            rt::temp!(t, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_4, string);
            rt::temp!(t_5, string);
            add_str_string(
                &raw mut context,
                {
                    add_copy(
                        t_5.p(),
                        {
                            add_str_string(
                                t_2.p(),
                                {
                                    add_copy(
                                        t_3.p(),
                                        {
                                            add_copy_copy_str(t.p(), class_name, c".".as_ptr());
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
                                *t_4.p() = string::with_s(c"cpp_name".as_ptr(), rt::zeroed!(allocator<i8>));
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
                        error_i8_3::<6, *mut string, 19, *const string, 6, *mut string, *const string>(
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
        if !__optional_storage_base::<ClassFieldIndexInfo, OptionalDestructBaseTrue<ClassFieldIndexInfo>>::has_value_2(
            &raw const (*field).index.base.base.base.base.base,
        ) || (*field).index_is_constant
        {
            {
                rt::temp!(t, MessageBuilder);
                MessageBuilder::position(
                    {
                        error_i8_6::<6, *mut string, 60, *mut string>(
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
        let mut offset: usize = rt::ok!(require_size(
            record,
            &rt::scoped(string::with_s(c"offset".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            &raw const context
        ));
        if !(*field).offset.base.base.base.base.base.has_value()
            || *optional::<usize>::deref(&raw const (*field).offset) != offset
        {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, MessageBuilder);
                MessageBuilder::position(
                    {
                        error_i8::<6, *mut string, 13, usize, 10, *mut string, 11, *mut usize, string>(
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
                                    *t.p() = string::with_s(c"dynamic offset".as_ptr(), rt::zeroed!(allocator<i8>));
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
        let mut element_size: usize = rt::ok!(require_size(
            record,
            &rt::scoped(string::with_s(c"element_size".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            &raw const context
        ));
        let mut torque_element_size: usize = {
            rt::temp!(t, TupleUsizeString);
            *get_usize({
                rt::ok!(Field::get_field_size_information(t.p(), field));
                t.live()
            })
        };
        if torque_element_size != element_size {
            {
                rt::temp!(t, MessageBuilder);
                MessageBuilder::position(
                    {
                        error_i8::<6, *mut string, 19, usize, 10, *mut usize, 11, *mut usize, *mut usize>(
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
        let length: *const string = rt::ok!(annotation_argument(
            class_record,
            crate::lib::string_view::string_view::of(c"V8_TQ_TAIL_LENGTH"),
            &raw const context
        ));
        // Parsed nodes and parse errors take the Torque field's position.
        rt::local!(position_scope, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
        ContextualVariableScope::<CurrentSourcePosition, SourcePosition>::construct_from_source_position(
            position_scope,
            &raw const (*field).pos,
        );
        let _position_scope = rt::guard(position_scope);
        rt::local!(expected_key, string);
        rt::ok!(expression_key(expected_key, rt::ok!(parse_torque_expression(length))));
        let _expected_key = rt::guard(expected_key);
        rt::local!(torque_key, string);
        rt::ok!(expression_key(torque_key, (*optional::<ClassFieldIndexInfo>::arrow(&raw const (*field).index)).expr));
        let _torque_key = rt::guard(torque_key);
        if !eq(torque_key, expected_key) {
            {
                rt::temp!(t, MessageBuilder);
                MessageBuilder::position(
                    {
                        error_i8_3::<6, *mut string, 14, *const string, 54, *mut string, *const string>(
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
        rt::ok!(Self::verify_category(
            this,
            &raw const context,
            field,
            record,
            &rt::scoped(string::with_s(c"element_storage".as_ptr(), rt::zeroed!(allocator<i8>))).0
        ));
    }

    #[inline]
    pub unsafe fn verify_category(
        this: *mut Self,
        context: *const string,
        field: *const Field,
        record: *const JsonObject,
        key: *const string,
    ) {
        let storage_value: *const JsonValue = rt::ok!(require(record, key, context));
        if !JsonValue::is_object(storage_value) {
            {
                report_error_i8_2::<14, *const string, 4, *const string, 19, *const string, *const string>(
                    rt::literal(b"layout JSON: \0"),
                    context,
                    rt::literal(b": \"\0"),
                    key,
                    rt::literal(b"\" is not an object\0"),
                );
                return rt::nothing();
            };
        }
        let storage: *const JsonObject = JsonValue::to_object(storage_value);
        let kind: *const string = rt::ok!(require_string(
            storage,
            &rt::scoped(string::with_s(c"kind".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            context
        ));
        let mut expected: optional<StorageCategory> = category_of_storage_kind(kind);
        if !expected.base.base.base.base.base.has_value() {
            {
                report_error_i8_2::<14, *const string, 25, *const string, 2, *const string, *const string>(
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
                let mut t = rt::room!(crate::lib::string_view::string_view);
                let mut t_2 = rt::room!(crate::lib::string_view::string_view);
                rt::temp!(t_3, MessageBuilder);
                MessageBuilder::position(
                    {
                        rt::ok!(error_string_view(
                            t_3.p(),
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
                                t_2 = category_name(actual);
                                &raw mut t_2
                            }
                        ));
                        t_3.live()
                    },
                    (*field).pos,
                );
            }
        }
    }

    #[inline]
    pub unsafe fn verify_flags(
        this: *mut Self,
        context: *const string,
        field: *const Field,
        record: *const JsonObject,
    ) {
        let is_const: bool =
            rt::ok!(has_annotation(record, crate::lib::string_view::string_view::of(c"V8_TQ_CONST"), context));
        if (*field).const_qualified != is_const {
            {
                let mut t = rt::room!(*const i8);
                let mut t_2 = rt::room!(*const i8);
                rt::temp!(t_3, MessageBuilder);
                MessageBuilder::position(
                    {
                        error_i8::<7, *const string, 3, *const i8, 10, *mut *const i8, 11, *const i8, *const i8>(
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
                let mut t = rt::room!(crate::lib::string_view::string_view);
                let mut t_2 = rt::room!(crate::lib::string_view::string_view);
                rt::temp!(t_3, MessageBuilder);
                MessageBuilder::position(
                    {
                        error_i8::<
                            7,
                            *const string,
                            22,
                            crate::lib::string_view::string_view,
                            10,
                            *mut crate::lib::string_view::string_view,
                            11,
                            crate::lib::string_view::string_view,
                            crate::lib::string_view::string_view,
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
        let mut custom_weak: bool =
            rt::ok!(has_annotation(record, crate::lib::string_view::string_view::of(c"V8_TQ_CUSTOM_WEAK"), context));
        if (*field).custom_weak_marking != custom_weak {
            {
                rt::temp!(t, MessageBuilder);
                MessageBuilder::position(
                    {
                        error_i8::<7, *const string, 43, bool, 15, *const bool, 2, *mut bool, *const bool>(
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

rt::forward!(VerifyClassClosure as Call: call(this: *const Self, base: *const string) -> bool = Self::call);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LayoutImporter {
    pub records_by_cpp_name: MapJsonObject,
    pub records_by_torque_name: MapJsonObject,
    pub positions: MapStringMapSourcePosition,
    /// Bitfield structs declared in .tq or imported from JSON, indexed by name.
    pub bit_field_structs: MapBitFieldStructDeclaration,
    pub new_bit_field_structs: vector<*mut Declaration, allocator<*mut Declaration>>,
    pub source_ids: MapSourceId,
}

impl LayoutImporter {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MapJsonObject::construct(&raw mut (*this).records_by_cpp_name);
        MapJsonObject::construct(&raw mut (*this).records_by_torque_name);
        MapStringMapSourcePosition::construct(&raw mut (*this).positions);
        MapBitFieldStructDeclaration::construct(&raw mut (*this).bit_field_structs);
        (*this).new_bit_field_structs = vector::<*mut Declaration, allocator<*mut Declaration>>::new();
        MapSourceId::construct(&raw mut (*this).source_ids);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MapSourceId::destroy_4(&raw mut (*this).source_ids);
        vector::<*mut Declaration, allocator<*mut Declaration>>::destroy_3(&raw mut (*this).new_bit_field_structs);
        MapBitFieldStructDeclaration::destroy_4(&raw mut (*this).bit_field_structs);
        MapStringMapSourcePosition::destroy_string(&raw mut (*this).positions);
        MapJsonObject::destroy_4(&raw mut (*this).records_by_torque_name);
        MapJsonObject::destroy_4(&raw mut (*this).records_by_cpp_name);
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, layout_json_path: *const string, positions_path: *const string) {
        rt::local!(document, JsonValue);
        rt::ok!(load_layout_document(document, layout_json_path));
        let _document = rt::guard(document);
        rt::ok!(verify_config(document, layout_json_path));
        rt::local!(records, RecordIndexes);
        rt::ok!(index_records(records, document));
        let _records = rt::guard(records);
        MapJsonObject::assign_move_string(&raw mut (*this).records_by_cpp_name, &raw mut (*records).by_cpp_name);
        MapJsonObject::assign_move_string(&raw mut (*this).records_by_torque_name, &raw mut (*records).by_torque_name);
        if !string::empty(positions_path) {
            rt::ok!(Self::load_positions(this, positions_path));
        }
        Self::collect_bit_field_structs(this, Ast::declarations(ContextualVariable::<CurrentAst, Ast>::get()));
        rt::ok!(Self::import(this, Ast::declarations(ContextualVariable::<CurrentAst, Ast>::get())));
        // Appended after the walk: import() iterates the same declaration vector.
        let declarations: *mut vector<*mut Declaration, allocator<*mut Declaration>> =
            Ast::declarations(ContextualVariable::<CurrentAst, Ast>::get());
        vector::<*mut Declaration, allocator<*mut Declaration>>::insert_copy_with_last_declaration(
            declarations,
            __wrap_iter::<*const *mut Declaration>::from_ptr(
                vector::<*mut Declaration, allocator<*mut Declaration>>::end_mut(declarations),
            ),
            vector::<*mut Declaration, allocator<*mut Declaration>>::begin_mut(&raw mut (*this).new_bit_field_structs),
            vector::<*mut Declaration, allocator<*mut Declaration>>::end_mut(&raw mut (*this).new_bit_field_structs),
        );
        vector::<*mut Declaration, allocator<*mut Declaration>>::clear(&raw mut (*this).new_bit_field_structs);
    }

    /// Collect existing bitfield structs before importing the JSON declarations.
    /// Keep the .tq declarations for builds with v8_use_metagen_layouts=false;
    /// when importing, check that they match the JSON before replacing them.
    #[inline]
    pub unsafe fn collect_bit_field_structs(
        this: *mut Self,
        declarations: *const vector<*mut Declaration, allocator<*mut Declaration>>,
    ) {
        for declaration in rt::values(
            vector::<*mut Declaration, allocator<*mut Declaration>>::begin(declarations).__i,
            vector::<*mut Declaration, allocator<*mut Declaration>>::end(declarations).__i,
        ) {
            let ns: *mut NamespaceDeclaration = NamespaceDeclaration::dynamic_cast(declaration as *mut AstNode);
            if !ns.is_null() {
                Self::collect_bit_field_structs(this, &raw const (*ns).declarations);
                continue;
            }
            let mut decl: *mut BitFieldStructDeclaration =
                BitFieldStructDeclaration::dynamic_cast(declaration as *mut AstNode);
            if !decl.is_null() {
                MapBitFieldStructDeclaration::emplace::<
                    *mut string,
                    *mut *mut BitFieldStructDeclaration,
                    TreeNodeBitFieldStructDeclaration,
                    *mut string,
                    *mut *mut BitFieldStructDeclaration,
                    unique_ptr_2<
                        TreeNodeBitFieldStructDeclaration,
                        __tree_node_destructor<allocator<TreeNodeBitFieldStructDeclaration>>,
                    >,
                >(
                    &raw mut (*this).bit_field_structs, &raw mut (*(*decl).base.name).value, &raw mut decl
                );
            }
        }
    }

    #[inline]
    pub unsafe fn import_bit_field_structs(
        this: *mut Self,
        record: *const JsonObject,
        cpp_name: *const string,
        fallback: SourcePosition,
    ) {
        let fields: *const JsonValue =
            lookup(record, &rt::scoped(string::with_s(c"fields".as_ptr(), rt::zeroed!(allocator<i8>))).0);
        if fields.is_null() || !JsonValue::is_array(fields) {
            return;
        }
        let range: *const JsonArray = JsonValue::to_array(fields);
        for field in rt::each(JsonArray::begin(range).__i, JsonArray::end(range).__i) {
            if !JsonValue::is_object(field) {
                continue;
            }
            let storage: *const JsonValue = lookup(
                JsonValue::to_object(field),
                &rt::scoped(string::with_s(c"storage".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
            if storage.is_null() || !JsonValue::is_object(storage) {
                continue;
            }
            let s: *const JsonObject = JsonValue::to_object(storage);
            let kind: *const JsonValue =
                lookup(s, &rt::scoped(string::with_s(c"kind".as_ptr(), rt::zeroed!(allocator<i8>))).0);
            if kind.is_null() || !JsonValue::is_string(kind) || !is_bit_field_kind(JsonValue::to_string(kind)) {
                continue;
            }
            rt::local!(name, string);
            rt::ok!(torque_bit_field_struct_name(name, s, cpp_name));
            let _name = rt::guard(name);
            let mut position: SourcePosition = Self::member_position(
                this,
                cpp_name,
                rt::ok!(require_string(
                    JsonValue::to_object(field),
                    &rt::scoped(string::with_s(c"cpp_name".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                    cpp_name
                )),
                fallback,
            );
            let it: MapIteratorBitFieldStructDeclaration =
                MapBitFieldStructDeclaration::find_mut_string_2(&raw mut (*this).bit_field_structs, name);
            if map::eq::<string, *mut BitFieldStructDeclaration, TreeNodeBitFieldStructDeclaration>(
                it,
                MapBitFieldStructDeclaration::end_mut(&raw mut (*this).bit_field_structs),
            ) {
                rt::local!(position_scope, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
                ContextualVariableScope::<CurrentSourcePosition, SourcePosition>::construct(
                    position_scope,
                    &raw mut position,
                );
                let _position_scope = rt::guard(position_scope);
                let mut decl: *mut BitFieldStructDeclaration = {
                    rt::temp!(t, string);
                    rt::temp!(t_2, vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>);
                    rt::temp!(t_3, OptionalStringBasicString);
                    make_node::<
                        *mut Identifier,
                        *mut TypeExpression,
                        *mut vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>,
                        *mut OptionalStringBasicString,
                        BitFieldStructDeclaration,
                        vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>,
                        OptionalStringBasicString,
                    >(
                        make_node_identifier_string({
                            *t.p() = string::new_copy(name);
                            t.live()
                        }),
                        rt::ok!(Self::bit_field_parent(this, cpp_name, s)),
                        {
                            rt::ok!(Self::bit_field_entries(
                                t_2.p(),
                                this,
                                cpp_name,
                                s,
                                std::ptr::null::<vector<SourcePosition, allocator<SourcePosition>>>()
                            ));
                            t_2.live()
                        },
                        {
                            *t_3.p() = OptionalStringBasicString::new();
                            t_3.live()
                        },
                    )
                };
                MapBitFieldStructDeclaration::emplace::<
                    *const string,
                    *mut *mut BitFieldStructDeclaration,
                    TreeNodeBitFieldStructDeclaration,
                    *const string,
                    *mut *mut BitFieldStructDeclaration,
                    (),
                >(&raw mut (*this).bit_field_structs, name, &raw mut decl);
                vector::<*mut Declaration, allocator<*mut Declaration>>::push_back_move_7(
                    &raw mut (*this).new_bit_field_structs,
                    decl as *mut Declaration,
                );
                continue;
            }
            // Declared in .tq, or already imported for another member: build at
            // the C++ position for diagnostics and compare, then rebuild at the
            // Torque position and replace the declaration.
            let mut decl = (*MapIteratorBitFieldStructDeclaration::arrow(&raw const it)).second;
            rt::scoped!(vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>, entries = vector::<BitFieldDeclaration, allocator<BitFieldDeclaration>>::new());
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
                    rt::temp!(t, vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>);
                    vector::<BitFieldDeclaration, allocator<BitFieldDeclaration>>::assign_move_move_2(
                        &raw mut entries,
                        {
                            rt::ok!(Self::bit_field_entries(
                                t.p(),
                                this,
                                cpp_name,
                                s,
                                std::ptr::null::<vector<SourcePosition, allocator<SourcePosition>>>()
                            ));
                            t.live()
                        },
                    );
                }
            }
            if !rt::ok!(Self::bit_field_structs_equivalent(this, decl, parent, &raw const entries)) {
                continue;
            }
            rt::scoped!(vector<SourcePosition, allocator<SourcePosition>>, torque_positions = vector::<SourcePosition, allocator<SourcePosition>>::new());
            for f in rt::each(
                vector::<BitFieldDeclaration, allocator<BitFieldDeclaration>>::begin_mut(&raw mut (*decl).fields).__i,
                vector::<BitFieldDeclaration, allocator<BitFieldDeclaration>>::end_mut(&raw mut (*decl).fields).__i,
            ) {
                vector::<SourcePosition, allocator<SourcePosition>>::push_back_copy_source_position(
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
                rt::temp!(t, vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>);
                vector::<BitFieldDeclaration, allocator<BitFieldDeclaration>>::assign_move_move_2(
                    &raw mut (*decl).fields,
                    {
                        rt::ok!(Self::bit_field_entries(t.p(), this, cpp_name, s, &raw const torque_positions));
                        t.live()
                    },
                );
            }
        }
    }

    #[inline]
    pub unsafe fn bit_field_structs_equivalent(
        this: *mut Self,
        decl: *const BitFieldStructDeclaration,
        parent: *mut TypeExpression,
        built: *const vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>,
    ) -> bool {
        rt::local!(position_scope, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
        ContextualVariableScope::<CurrentSourcePosition, SourcePosition>::construct_from_source_position(
            position_scope,
            &raw const (*(decl as *const AstNode)).pos,
        );
        let _position_scope = rt::guard(position_scope);
        let name = &raw const (*(*decl).base.name).value;
        if {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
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
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, MessageBuilder);
                MessageBuilder::position(
                    {
                        error_3::<
                            *const [i8; 17],
                            *const string,
                            [i8; 15],
                            *mut string,
                            *const [i8; 7],
                            *mut string,
                            string,
                            string,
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
        if vector::<BitFieldDeclaration, allocator<BitFieldDeclaration>>::size(&raw const (*decl).fields)
            != vector::<BitFieldDeclaration, allocator<BitFieldDeclaration>>::size(built)
        {
            {
                let mut t = rt::room!(usize);
                let mut t_2 = rt::room!(usize);
                rt::temp!(t_3, MessageBuilder);
                MessageBuilder::position(
                    {
                        error_3::<
                            *const [i8; 17],
                            *const string,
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
                                t = vector::<BitFieldDeclaration, allocator<BitFieldDeclaration>>::size(
                                    &raw const (*decl).fields,
                                );
                                &raw mut t
                            },
                            rt::literal(b" field(s), C++ \0"),
                            {
                                t_2 = vector::<BitFieldDeclaration, allocator<BitFieldDeclaration>>::size(built);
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
        while i < vector::<BitFieldDeclaration, allocator<BitFieldDeclaration>>::size(built) {
            {
                offset = if (*vector::<BitFieldDeclaration, allocator<BitFieldDeclaration>>::index(
                    &raw const (*decl).fields,
                    i,
                ))
                .offset
                .to_bool()
                {
                    *optional::<i32>::deref(
                        &raw const (*vector::<BitFieldDeclaration, allocator<BitFieldDeclaration>>::index(
                            &raw const (*decl).fields,
                            i,
                        ))
                        .offset,
                    ) as isize
                } else {
                    offset
                };
                let mut a = rt::room!(string);
                rt::ok!(Self::bit_field_key(
                    &raw mut a,
                    vector::<BitFieldDeclaration, allocator<BitFieldDeclaration>>::index(&raw const (*decl).fields, i),
                    offset
                ));
                let _a = rt::guard(&raw mut a);
                let mut b = rt::room!(string);
                rt::ok!(Self::bit_field_key(
                    &raw mut b,
                    vector::<BitFieldDeclaration, allocator<BitFieldDeclaration>>::index(built, i),
                    *optional::<i32>::deref(
                        &raw const (*vector::<BitFieldDeclaration, allocator<BitFieldDeclaration>>::index(built, i))
                            .offset
                    ) as isize
                ));
                let _b = rt::guard(&raw mut b);
                offset = offset.wrapping_add(
                    (*vector::<BitFieldDeclaration, allocator<BitFieldDeclaration>>::index(
                        &raw const (*decl).fields,
                        i,
                    ))
                    .num_bits as isize,
                );
                if !eq(&raw const a, &raw const b) {
                    {
                        rt::temp!(t, MessageBuilder);
                        MessageBuilder::position(
                            {
                                error_i8::<17, *const string, 14, string, 27, *mut string, 2, *mut string, *mut string>(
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
                            (*(*vector::<BitFieldDeclaration, allocator<BitFieldDeclaration>>::index(
                                &raw const (*decl).fields,
                                i,
                            ))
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
    pub unsafe fn bit_field_key(ret: *mut string, field: *const BitFieldDeclaration, offset: isize) {
        {
            rt::temp!(t, string);
            rt::temp!(t_5, string);
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_6, string);
            rt::temp!(t_2, string);
            rt::temp!(t_7, string);
            rt::temp!(t_8, string);
            add(
                ret,
                {
                    add_str_string(
                        t_7.p(),
                        {
                            add(
                                t_2.p(),
                                {
                                    add_str_string(
                                        t_3.p(),
                                        {
                                            add(
                                                t_4.p(),
                                                {
                                                    add_copy_copy_str(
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
        context: *const string,
        storage: *const JsonObject,
    ) -> *mut TypeExpression {
        if eq_str(
            rt::ok!(require_string(
                storage,
                &rt::scoped(string::with_s(c"kind".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                context
            )),
            c"smi_bitfield".as_ptr(),
        ) {
            return Self::named_type(
                this,
                &rt::scoped(string::with_s(c"uint31".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                std::ptr::null_mut::<TypeExpression>(),
            );
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            Self::named_type(
                this,
                {
                    add_str(t_3.p(), c"uint".as_ptr(), {
                        to_string_usize(
                            t_2.p(),
                            rt::ok!(require_size(
                                storage,
                                {
                                    *t.p() = string::with_s(c"width".as_ptr(), rt::zeroed!(allocator<i8>));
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
        ret: *mut vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>,
        this: *mut Self,
        context: *const string,
        storage: *const JsonObject,
        positions: *const vector<SourcePosition, allocator<SourcePosition>>,
    ) {
        let bits: *const JsonValue = rt::ok!(require(
            storage,
            &rt::scoped(string::with_s(c"bits".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            context
        ));
        if !JsonValue::is_array(bits) || JsonArray::empty(JsonValue::to_array(bits)) {
            {
                report_error_i8_5::<14, *const string, 26, *const string>(
                    rt::literal(b"layout JSON: \0"),
                    context,
                    rt::literal(b": bitfield without fields\0"),
                );
                return rt::nothing();
            };
        }
        *ret = vector::<BitFieldDeclaration, allocator<BitFieldDeclaration>>::new();
        let _fields = rt::guard(ret);
        let range: *const JsonArray = JsonValue::to_array(bits);
        for bit in rt::each(JsonArray::begin(range).__i, JsonArray::end(range).__i) {
            if !JsonValue::is_object(bit) {
                {
                    report_error_i8_5::<14, *const string, 29, *const string>(
                        rt::literal(b"layout JSON: \0"),
                        context,
                        rt::literal(b": bit field is not an object\0"),
                    );
                    return rt::nothing();
                };
            }
            let b: *const JsonObject = JsonValue::to_object(bit);
            let cpp_name: *const string = rt::ok!(require_string(
                b,
                &rt::scoped(string::with_s(c"cpp_name".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                context
            ));
            let num_bits: usize = rt::ok!(require_size(
                b,
                &rt::scoped(string::with_s(c"num_bits".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                context
            ));
            let offset: usize = rt::ok!(require_size(
                b,
                &rt::scoped(string::with_s(c"offset".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                context
            ));
            if offset > 64 || num_bits > 64 {
                {
                    report_error_i8_5::<14, *const string, 28, *const string>(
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
                    vector::<SourcePosition, allocator<SourcePosition>>::at_2(
                        positions,
                        vector::<BitFieldDeclaration, allocator<BitFieldDeclaration>>::size(ret),
                    )
                } else {
                    ContextualVariable::<CurrentSourcePosition, SourcePosition>::get()
                },
            );
            let _position_scope = rt::guard(position_scope);
            {
                rt::temp!(t, string);
                rt::temp!(t_4, string);
                rt::temp!(t_5, string);
                rt::temp!(t_3, string);
                rt::temp!(t_2, string);
                vector::<BitFieldDeclaration, allocator<BitFieldDeclaration>>::push_back_move_9(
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
                                    torque_type_name(t_2.p(), {
                                        torque_name_from_class_scoped_name(t_3.p(), {
                                            *t_5.p() = string::new_copy(rt::ok!(require_string(
                                                b,
                                                {
                                                    *t_4.p() =
                                                        string::with_s(c"type".as_ptr(), rt::zeroed!(allocator<i8>));
                                                    t_4.live()
                                                },
                                                context
                                            )));
                                            t_5.live()
                                        });
                                        t_3.live()
                                    });
                                    t_2.live()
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
    pub unsafe fn load_positions(this: *mut Self, path: *const string) {
        rt::local!(document_value, JsonValue);
        rt::ok!(load_layout_document(document_value, path));
        let _document_value = rt::guard(document_value);
        let classes: *const JsonValue = rt::ok!(require(
            JsonValue::to_object_mut(document_value),
            &rt::scoped(string::with_s(c"classes".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            &rt::scoped(string::with_s(c"positions".as_ptr(), rt::zeroed!(allocator<i8>))).0
        ));
        if !JsonValue::is_array(classes) {
            {
                report_error::<*const [i8; 49], *const [i8; 49]>(rt::literal(
                    b"layout JSON: positions \"classes\" is not an array\0",
                ));
                return rt::nothing();
            };
        }
        let range: *const JsonArray = JsonValue::to_array(classes);
        for entry in rt::each(JsonArray::begin(range).__i, JsonArray::end(range).__i) {
            if !JsonValue::is_object(entry) {
                {
                    report_error::<*const [i8; 46], *const [i8; 46]>(rt::literal(
                        b"layout JSON: positions entry is not an object\0",
                    ));
                    return rt::nothing();
                };
            }
            let object: *const JsonObject = JsonValue::to_object(entry);
            let cpp_name: *const string = rt::ok!(require_string(
                object,
                &rt::scoped(string::with_s(c"cpp_name".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                &rt::scoped(string::with_s(c"positions".as_ptr(), rt::zeroed!(allocator<i8>))).0
            ));
            let members: *const JsonValue = rt::ok!(require(
                object,
                &rt::scoped(string::with_s(c"members".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                cpp_name
            ));
            if !JsonValue::is_object(members) {
                {
                    report_error_i8_5::<14, *const string, 29, *const string>(
                        rt::literal(b"layout JSON: \0"),
                        cpp_name,
                        rt::literal(b": \"members\" is not an object\0"),
                    );
                    return rt::nothing();
                };
            }
            let class_positions: *mut MapSourcePosition =
                MapStringMapSourcePosition::index_copy_string_map(&raw mut (*this).positions, cpp_name);
            let range_2: *const JsonObject = JsonValue::to_object(members);
            let mut begin: MapConstIteratorJsonValue = JsonObject::begin(range_2);
            let end: MapConstIteratorJsonValue = JsonObject::end(range_2);
            while ne_tree_const_iterator::<string, JsonValue, TreeNodeJsonValue>(begin, end) {
                let parts: *const pair<string, JsonValue> = MapConstIteratorJsonValue::deref(&raw const begin);
                let member = &raw const (*parts).first;
                let value = &raw const (*parts).second;
                if !JsonValue::is_string(value) {
                    {
                        report_error_i8_2::<14, *const string, 2, *const string, 27, *const string, *const string>(
                            rt::literal(b"layout JSON: \0"),
                            cpp_name,
                            rt::literal(b".\0"),
                            member,
                            rt::literal(b": position is not a string\0"),
                        );
                        return rt::nothing();
                    };
                }
                MapSourcePosition::emplace::<
                    *const string,
                    *mut SourcePosition,
                    TreeNodeSourcePosition,
                    *const string,
                    SourcePosition,
                    (),
                >(
                    class_positions, member, &mut rt::ok!(Self::parse_position(this, JsonValue::to_string(value)))
                );
                MapConstIteratorJsonValue::inc(&raw mut begin);
            }
        }
    }

    #[inline]
    pub unsafe fn member_position(
        this: *mut Self,
        class_cpp_name: *const string,
        member_cpp_name: *const string,
        fallback: SourcePosition,
    ) -> SourcePosition {
        let class_it: MapIteratorStringMap =
            MapStringMapSourcePosition::find_mut_string_2(&raw mut (*this).positions, class_cpp_name);
        if map::eq::<string, MapSourcePosition, TreeNodeStringMapSourcePosition>(
            class_it,
            MapStringMapSourcePosition::end_mut(&raw mut (*this).positions),
        ) {
            return fallback;
        }
        let member_it: MapIteratorSourcePosition = MapSourcePosition::find_mut_string_2(
            &raw mut (*MapIteratorStringMap::arrow(&raw const class_it)).second,
            member_cpp_name,
        );
        if map::eq::<string, SourcePosition, TreeNodeSourcePosition>(
            member_it,
            MapSourcePosition::end_mut(&raw mut (*MapIteratorStringMap::arrow(&raw const class_it)).second),
        ) {
            return fallback;
        }
        (*MapIteratorSourcePosition::arrow(&raw const member_it)).second
    }

    #[inline]
    pub unsafe fn import(this: *mut Self, declarations: *const vector<*mut Declaration, allocator<*mut Declaration>>) {
        for declaration in rt::values(
            vector::<*mut Declaration, allocator<*mut Declaration>>::begin(declarations).__i,
            vector::<*mut Declaration, allocator<*mut Declaration>>::end(declarations).__i,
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
            if bitand_4::<ClassFlag, i32>((*decl).flags, ClassFlag::CppObjectLayoutDefinition).not() {
                continue;
            }
            rt::ok!(Self::import_class(this, decl));
        }
    }

    #[inline]
    pub unsafe fn import_class(this: *mut Self, decl: *mut ClassDeclaration) {
        let name = &raw const (*(*decl).base.name).value;
        let body_less = bitand_4::<ClassFlag, i32>((*decl).flags, ClassFlag::UndefinedLayout).to_i32() != 0;
        let it: MapIteratorJsonObject = MapJsonObject::find_mut_string_2(&raw mut (*this).records_by_torque_name, name);
        if map::eq::<string, *const JsonObject, TreeNodeJsonObject>(
            it,
            MapJsonObject::end_mut(&raw mut (*this).records_by_torque_name),
        ) {
            // Classes without a record, such as templates, keep their .tq fields.
            if body_less {
                {
                    rt::temp!(t, MessageBuilder);
                    MessageBuilder::position(
                        {
                            error_i8_6::<7, *const string, 115, *const string>(t.p(), rt::literal(b"class \0"), name, rt::literal(b" has no layout record; a @cppObjectLayoutDefinition class without a .tq body takes its fields from the layout JSON\0"));
                            t.live()
                        },
                        (*(decl as *mut AstNode)).pos,
                    );
                }
            }
            return;
        }
        let record = (*MapIteratorJsonObject::arrow(&raw const it)).second;
        rt::local!(torque_base, string);
        torque_super_name(torque_base, (*decl).super_);
        let _torque_base = rt::guard(torque_base);
        let mut groups = rt::room!(vector<*const JsonObject, allocator<*const JsonObject>>);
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
        for group in rt::values(
            vector::<*const JsonObject, allocator<*const JsonObject>>::begin_mut(&raw mut groups).__i,
            vector::<*const JsonObject, allocator<*const JsonObject>>::end_mut(&raw mut groups).__i,
        ) {
            rt::ok!(Self::import_bit_field_structs(
                this,
                group,
                rt::ok!(require_string(
                    group,
                    &rt::scoped(string::with_s(c"cpp_name".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                    name
                )),
                (*(decl as *mut AstNode)).pos
            ));
        }
        let mut tail_record: *const JsonObject = rt::ok!(lookup_tail(record, name));
        // Keep the .tq fields when the tail has no length. An omitted tail
        // contributes no field, but its fixed header still does.
        let tail_representation: TailRepresentation = rt::ok!(get_tail_representation(record, tail_record, name));
        if matches!(tail_representation, TailRepresentation::Unspecified) {
            return;
        }
        if matches!(tail_representation, TailRepresentation::None) {
            tail_record = std::ptr::null::<JsonObject>();
        }
        // Use C++ positions for diagnostics and strict comparison first.
        let mut fields = rt::room!(vector<ClassFieldExpression, allocator<ClassFieldExpression>>);
        rt::ok!(Self::build_fields(
            &raw mut fields,
            this,
            name,
            record,
            &raw const groups,
            tail_record,
            tail_representation,
            (*(decl as *mut AstNode)).pos,
            std::ptr::null::<vector<SourcePosition, allocator<SourcePosition>>>()
        ));
        let _fields = rt::guard(&raw mut fields);
        // Replace a .tq field block only if the built fields are equivalent.
        if !body_less && !rt::ok!(Self::fields_equivalent(this, name, &raw const (*decl).fields, &raw const fields)) {
            return;
        }
        // Rebuild accepted fields at Torque positions so generated accessors stay
        // in the same compilation units as on the legacy path.
        rt::scoped!(vector<SourcePosition, allocator<SourcePosition>>, torque_positions = vector::<SourcePosition, allocator<SourcePosition>>::new());
        vector::<SourcePosition, allocator<SourcePosition>>::reserve_5(
            &raw mut torque_positions,
            vector::<ClassFieldExpression, allocator<ClassFieldExpression>>::size(&raw const fields),
        );
        if body_less {
            vector::<SourcePosition, allocator<SourcePosition>>::resize_with_x_source_position(
                &raw mut torque_positions,
                vector::<ClassFieldExpression, allocator<ClassFieldExpression>>::size(&raw const fields),
                &raw const (*(decl as *mut AstNode)).pos,
            );
        } else {
            for field in rt::each(
                vector::<ClassFieldExpression, allocator<ClassFieldExpression>>::begin_mut(&raw mut (*decl).fields).__i,
                vector::<ClassFieldExpression, allocator<ClassFieldExpression>>::end_mut(&raw mut (*decl).fields).__i,
            ) {
                vector::<SourcePosition, allocator<SourcePosition>>::push_back_copy_source_position(
                    &raw mut torque_positions,
                    &raw const (*(*field).name_and_type.name).base.pos,
                );
            }
        }
        {
            rt::temp!(t, vector<ClassFieldExpression, allocator<ClassFieldExpression>>);
            vector::<ClassFieldExpression, allocator<ClassFieldExpression>>::assign_move_vector(&raw mut fields, {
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
        vector::<ClassFieldExpression, allocator<ClassFieldExpression>>::assign_move_vector(
            &raw mut (*decl).fields,
            &raw mut fields,
        );
        ClassFlags::bitand_assign_flags(
            &raw mut (*decl).flags,
            ClassFlags::from_flag_class_flag(ClassFlag::UndefinedLayout).bitnot(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImportClassClosure {
    pub torque_base: *const string,
}

impl ImportClassClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, base: *const string) -> bool { eq(base, (*this).torque_base) }
}

impl LayoutImporter {
    #[inline]
    pub unsafe fn build_fields(
        ret: *mut vector<ClassFieldExpression, allocator<ClassFieldExpression>>,
        this: *mut Self,
        class_name: *const string,
        class_record: *const JsonObject,
        groups: *const vector<*const JsonObject, allocator<*const JsonObject>>,
        tail_record: *const JsonObject,
        tail_representation: TailRepresentation,
        mut default_position: SourcePosition,
        mut positions: *const vector<SourcePosition, allocator<SourcePosition>>,
    ) {
        *ret = vector::<ClassFieldExpression, allocator<ClassFieldExpression>>::new();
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
        for group in rt::values(
            vector::<*const JsonObject, allocator<*const JsonObject>>::begin(groups).__i,
            vector::<*const JsonObject, allocator<*const JsonObject>>::end(groups).__i,
        ) {
            let owner: *const string = rt::ok!(require_string(
                group,
                &rt::scoped(string::with_s(c"cpp_name".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                class_name
            ));
            let range: *const JsonArray = rt::ok!(require_fields(group, class_name));
            for field in rt::each(JsonArray::begin(range).__i, JsonArray::end(range).__i) {
                rt::ok!(BuildFieldsClosure::call(
                    &raw const build,
                    rt::ok!(require_field_object(field, class_name)),
                    owner,
                    /* is_tail= */ false
                ));
            }
        }
        if matches!(tail_representation, TailRepresentation::IndexedField) {
            rt::ok!(BuildFieldsClosure::call(
                &raw const build,
                tail_record,
                rt::ok!(require_string(
                    *vector::<*const JsonObject, allocator<*const JsonObject>>::back(groups),
                    &rt::scoped(string::with_s(c"cpp_name".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                    class_name
                )),
                /* is_tail= */ true
            ));
        }
        core::mem::forget(_fields);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuildFieldsClosure {
    pub class_name: *const string,
    pub cpp_names_by_torque_name: *mut MapStringBasicStringString,
    pub positions: *mut *const vector<SourcePosition, allocator<SourcePosition>>,
    pub fields: *mut vector<ClassFieldExpression, allocator<ClassFieldExpression>>,
    pub this_: *mut LayoutImporter,
    pub default_position: *mut SourcePosition,
    pub class_record: *const JsonObject,
}

impl BuildFieldsClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        field_record: *const JsonObject,
        owner_cpp_name: *const string,
        is_tail: bool,
    ) {
        rt::local!(torque_name, string);
        rt::ok!(torque_field_name(torque_name, field_record, (*this).class_name));
        let _torque_name = rt::guard(torque_name);
        let cpp_name: *const string = rt::ok!(require_string(
            field_record,
            &rt::scoped(string::with_s(c"cpp_name".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            (*this).class_name
        ));
        let pair { first: name_it, second: inserted } =
            MapStringBasicStringString::emplace::<
                *mut string,
                *const string,
                TreeNodeStringConst,
                *mut string,
                *const string,
                UniquePtrStringValueTypeString,
            >((*this).cpp_names_by_torque_name, torque_name, cpp_name);
        if !inserted {
            {
                report_error_2::<*const [i8; 25], *mut string, [i8; 6], string, [i8; 11], string, [i8; 27], *mut string>(
                    rt::literal(b"layout JSON: C++ fields \0"),
                    &raw mut (*MapIteratorStringConst::arrow(&raw const name_it)).second,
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
            *vector::<SourcePosition, allocator<SourcePosition>>::at_2(
                *(*this).positions,
                vector::<ClassFieldExpression, allocator<ClassFieldExpression>>::size((*this).fields),
            )
        } else {
            LayoutImporter::member_position((*this).this_, owner_cpp_name, cpp_name, *(*this).default_position)
        };
        {
            rt::temp!(t_2, ClassFieldExpression);
            vector::<ClassFieldExpression, allocator<ClassFieldExpression>>::push_back_move_8((*this).fields, {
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
        class_name: *const string,
        declared: *const vector<ClassFieldExpression, allocator<ClassFieldExpression>>,
        built: *const vector<ClassFieldExpression, allocator<ClassFieldExpression>>,
    ) -> bool {
        if vector::<ClassFieldExpression, allocator<ClassFieldExpression>>::size(declared)
            != vector::<ClassFieldExpression, allocator<ClassFieldExpression>>::size(built)
        {
            {
                let mut t = rt::room!(usize);
                let mut t_2 = rt::room!(usize);
                rt::temp!(t_3, MessageBuilder);
                MessageBuilder::position(
                    {
                        error_3::<
                            *const [i8; 7],
                            *const string,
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
                                t = vector::<ClassFieldExpression, allocator<ClassFieldExpression>>::size(declared);
                                &raw mut t
                            },
                            rt::literal(b" field(s), C++ \0"),
                            {
                                t_2 = vector::<ClassFieldExpression, allocator<ClassFieldExpression>>::size(built);
                                &raw mut t_2
                            },
                        );
                        t_3.live()
                    },
                    *if vector::<ClassFieldExpression, allocator<ClassFieldExpression>>::empty(declared) {
                        ContextualVariable::<CurrentSourcePosition, SourcePosition>::get()
                    } else {
                        &raw mut (*(*vector::<ClassFieldExpression, allocator<ClassFieldExpression>>::front(declared))
                            .name_and_type
                            .name)
                            .base
                            .pos
                    },
                );
            }
            return false;
        }
        let mut equivalent = true;
        let mut i: usize = 0;
        while i < vector::<ClassFieldExpression, allocator<ClassFieldExpression>>::size(declared) {
            {
                // Errors building comparison keys should point at this field.
                rt::local!(position_scope, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
                ContextualVariableScope::<CurrentSourcePosition, SourcePosition>::construct(
                    position_scope,
                    &raw mut (*(*vector::<ClassFieldExpression, allocator<ClassFieldExpression>>::index(declared, i))
                        .name_and_type
                        .name)
                        .base
                        .pos,
                );
                let _position_scope = rt::guard(position_scope);
                rt::local!(a, string);
                rt::ok!(field_key(
                    a,
                    vector::<ClassFieldExpression, allocator<ClassFieldExpression>>::index(declared, i)
                ));
                let _a = rt::guard(a);
                rt::local!(b, string);
                rt::ok!(field_key(b, vector::<ClassFieldExpression, allocator<ClassFieldExpression>>::index(built, i)));
                let _b = rt::guard(b);
                if !eq(a, b) {
                    {
                        rt::temp!(t, MessageBuilder);
                        MessageBuilder::position(
                            {
                                error_i8::<7, *const string, 14, string, 27, *mut string, 2, *mut string, *mut string>(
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
                            (*(*vector::<ClassFieldExpression, allocator<ClassFieldExpression>>::index(declared, i))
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
    pub unsafe fn build_field(
        ret: *mut ClassFieldExpression,
        this: *mut Self,
        class_name: *const string,
        record: *const JsonObject,
        mut position: SourcePosition,
    ) {
        rt::local!(name, string);
        rt::ok!(torque_field_name(name, record, class_name));
        let _name = rt::guard(name);
        let mut context = rt::room!(string);
        {
            rt::temp!(t, string);
            add_copy(
                &raw mut context,
                {
                    add_copy_copy_str(t.p(), class_name, c".".as_ptr());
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
        if !lookup(record, &rt::scoped(string::with_s(c"array_extent".as_ptr(), rt::zeroed!(allocator<i8>))).0)
            .is_null()
        {
            let extent: usize = rt::ok!(require_size(
                record,
                &rt::scoped(string::with_s(c"array_extent".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                &raw const context
            ));
            let extent_name: *const string = rt::ok!(annotation_argument(
                record,
                crate::lib::string_view::string_view::of(c"V8_TQ_EXTENT_NAME"),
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
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            if rt::ok!(require_size(
                record,
                {
                    *t.p() = string::with_s(c"size".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                &raw const context
            )) == 0
            {
                Self::named_type(
                    this,
                    {
                        *t_2.p() = string::with_s(c"void".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                    std::ptr::null_mut::<TypeExpression>(),
                )
            } else {
                rt::ok!(Self::build_field_type(this, &raw const context, record, {
                    *t_3.p() = string::with_s(c"storage".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                }))
            }
        };
        *ret = {
            {
                let part = NameAndTypeExpression {
                    name: make_node_identifier_string(&mut rt::scoped(string::new_copy(name)).0),
                    type_,
                };
                let part_2 = index;
                let part_3 = rt::scoped(vector::<ConditionalAnnotation, allocator<ConditionalAnnotation>>::new());
                let part_4: bool = rt::ok!(has_annotation(
                    record,
                    crate::lib::string_view::string_view::of(c"V8_TQ_CUSTOM_WEAK"),
                    &raw const context
                ));
                let part_5: bool = rt::ok!(has_annotation(
                    record,
                    crate::lib::string_view::string_view::of(c"V8_TQ_CONST"),
                    &raw const context
                ));
                let part_6: FieldSynchronization = rt::ok!(read_synchronization(record, &raw const context));
                ClassFieldExpression {
                    name_and_type: part,
                    index: part_2,
                    conditions: rt::take(part_3),
                    custom_weak_marking: part_4,
                    const_qualified: part_5,
                    synchronization: part_6,
                }
            }
        };
    }

    #[inline]
    pub unsafe fn build_tail(
        ret: *mut ClassFieldExpression,
        this: *mut Self,
        class_name: *const string,
        class_record: *const JsonObject,
        record: *const JsonObject,
        mut position: SourcePosition,
    ) {
        rt::local!(name, string);
        rt::ok!(torque_field_name(name, record, class_name));
        let _name = rt::guard(name);
        let mut context = rt::room!(string);
        {
            rt::temp!(t, string);
            add_copy(
                &raw mut context,
                {
                    add_copy_copy_str(t.p(), class_name, c".".as_ptr());
                    t.live()
                },
                name,
            );
        }
        let _context = rt::guard(&raw mut context);
        rt::local!(position_scope, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
        ContextualVariableScope::<CurrentSourcePosition, SourcePosition>::construct(position_scope, &raw mut position);
        let _position_scope = rt::guard(position_scope);
        let length: *const string = rt::ok!(annotation_argument(
            class_record,
            crate::lib::string_view::string_view::of(c"V8_TQ_TAIL_LENGTH"),
            &raw const context
        ));
        let index = ClassFieldIndexInfo { expr: rt::ok!(parse_torque_expression(length)), optional: false };
        *ret = {
            {
                let part = NameAndTypeExpression {
                    name: make_node_identifier_string(&mut rt::scoped(string::new_copy(name)).0),
                    type_: rt::ok!(Self::build_field_type(
                        this,
                        &raw const context,
                        record,
                        &rt::scoped(string::with_s(c"element_storage".as_ptr(), rt::zeroed!(allocator<i8>))).0
                    )),
                };
                let part_2: optional<ClassFieldIndexInfo> = optional::<ClassFieldIndexInfo>::from_v(index);
                let part_3 = rt::scoped(vector::<ConditionalAnnotation, allocator<ConditionalAnnotation>>::new());
                let part_4: bool = rt::ok!(has_annotation(
                    record,
                    crate::lib::string_view::string_view::of(c"V8_TQ_CUSTOM_WEAK"),
                    &raw const context
                ));
                let part_5: bool = rt::ok!(has_annotation(
                    record,
                    crate::lib::string_view::string_view::of(c"V8_TQ_CONST"),
                    &raw const context
                ));
                let part_6: FieldSynchronization = rt::ok!(read_synchronization(record, &raw const context));
                ClassFieldExpression {
                    name_and_type: part,
                    index: part_2,
                    conditions: rt::take(part_3),
                    custom_weak_marking: part_4,
                    const_qualified: part_5,
                    synchronization: part_6,
                }
            }
        };
    }

    #[inline]
    pub unsafe fn build_type(
        this: *mut Self,
        context: *const string,
        record: *const JsonObject,
        key: *const string,
    ) -> *mut TypeExpression {
        let value: *const JsonValue = rt::ok!(require(record, key, context));
        if !JsonValue::is_object(value) {
            {
                report_error_i8_2::<14, *const string, 4, *const string, 19, *const string, *const string>(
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
        name: *const string,
        argument: *mut TypeExpression,
    ) -> *mut TypeExpression {
        rt::scoped!(
            vector<*mut TypeExpression, allocator<*mut TypeExpression>>,
            arguments = vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::new()
        );
        if !argument.is_null() {
            vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::push_back_copy_5(
                &raw mut arguments,
                argument,
            );
        }
        rt::scoped!(string, identifier = string::new_copy(name));
        rt::local!(namespaces, vector<string, allocator<string>>);
        split_qualification(namespaces, &raw mut identifier);
        let _namespaces = rt::guard(namespaces);
        make_node_identifier::<BasicTypeExpression>(
            &mut rt::scoped(vector::<string, allocator<string>>::new_move(namespaces)).0,
            make_node_identifier_string(&mut rt::scoped(string::new_copy(&raw const identifier)).0),
            &mut rt::scoped(vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::new_move(
                &raw mut arguments,
            ))
            .0,
        ) as *mut TypeExpression
    }

    /// Map C++ storage to the Torque field type.
    #[inline]
    pub unsafe fn derive_type(
        this: *mut Self,
        context: *const string,
        storage: *const JsonObject,
    ) -> *mut TypeExpression {
        let kind: *const string = rt::ok!(require_string(
            storage,
            &rt::scoped(string::with_s(c"kind".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            context
        ));
        if eq_str(kind, c"tagged".as_ptr()) || eq_str(kind, c"unaligned".as_ptr()) {
            return rt::ok!(Self::build_type(
                this,
                context,
                storage,
                &rt::scoped(string::with_s(c"arg".as_ptr(), rt::zeroed!(allocator<i8>))).0
            ));
        }
        if eq_str(kind, c"protected_tagged".as_ptr()) {
            return Self::named_type(
                this,
                &rt::scoped(string::with_s(c"ProtectedPointer".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                rt::ok!(Self::build_type(
                    this,
                    context,
                    storage,
                    &rt::scoped(string::with_s(c"arg".as_ptr(), rt::zeroed!(allocator<i8>))).0
                )),
            );
        }
        if eq_str(kind, c"trusted_pointer".as_ptr()) {
            // An object's own pointer-table entry has no pointee type.
            return {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                rt::temp!(t_4, string);
                if lookup(storage, {
                    *t.p() = string::with_s(c"arg".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                })
                .is_null()
                {
                    Self::named_type(
                        this,
                        {
                            *t_2.p() = string::with_s(c"TrustedPointer".as_ptr(), rt::zeroed!(allocator<i8>));
                            t_2.live()
                        },
                        std::ptr::null_mut::<TypeExpression>(),
                    )
                } else {
                    Self::named_type(
                        this,
                        {
                            *t_3.p() = string::with_s(c"TrustedPointer".as_ptr(), rt::zeroed!(allocator<i8>));
                            t_3.live()
                        },
                        rt::ok!(Self::build_type(this, context, storage, {
                            *t_4.p() = string::with_s(c"arg".as_ptr(), rt::zeroed!(allocator<i8>));
                            t_4.live()
                        })),
                    )
                }
            };
        }
        if eq_str(kind, c"external_pointer".as_ptr()) {
            return Self::named_type(
                this,
                &rt::scoped(string::with_s(c"ExternalPointer".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                std::ptr::null_mut::<TypeExpression>(),
            );
        }
        if eq_str(kind, c"cpp_heap_pointer".as_ptr()) {
            return Self::named_type(
                this,
                &rt::scoped(string::with_s(c"CppHeapPointer".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                std::ptr::null_mut::<TypeExpression>(),
            );
        }
        // Dispatch handles are typed int32 (see js-function.tq).
        if eq_str(kind, c"js_dispatch_handle".as_ptr()) {
            return Self::named_type(
                this,
                &rt::scoped(string::with_s(c"int32".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                std::ptr::null_mut::<TypeExpression>(),
            );
        }
        if eq_str(kind, c"bool".as_ptr()) {
            return Self::named_type(
                this,
                &rt::scoped(string::with_s(c"bool".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                std::ptr::null_mut::<TypeExpression>(),
            );
        }
        if eq_str(kind, c"bitfield".as_ptr()) {
            return {
                rt::temp!(t, string);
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
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                Self::named_type(
                    this,
                    {
                        torque_type_name(
                            t_2.p(),
                            rt::ok!(require_string(
                                storage,
                                {
                                    *t.p() = string::with_s(c"name".as_ptr(), rt::zeroed!(allocator<i8>));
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
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                Self::named_type(
                    this,
                    {
                        *t.p() = string::with_s(c"SmiTagged".as_ptr(), rt::zeroed!(allocator<i8>));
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
            let alias: *const JsonValue = lookup(
                storage,
                &rt::scoped(string::with_s(c"pointer_width_alias".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
            if !alias.is_null() {
                if !JsonValue::is_string(alias) {
                    {
                        report_error_i8_5::<14, *const string, 40, *const string>(
                            rt::literal(b"layout JSON: \0"),
                            context,
                            rt::literal(b": \"pointer_width_alias\" is not a string\0"),
                        );
                        return rt::nothing();
                    };
                }
                return {
                    rt::temp!(t, string);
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
            let is_signed: bool = rt::ok!(optional_bool(
                storage,
                &rt::scoped(string::with_s(c"signed".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                context
            ));
            let bits: usize = rt::ok!(require_size(
                storage,
                &rt::scoped(string::with_s(c"width".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                context
            ))
            .wrapping_mul(8);
            return {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                Self::named_type(
                    this,
                    {
                        add_str(t_2.p(), if is_signed { c"int".as_ptr() } else { c"uint".as_ptr() }, {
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
            report_error_i8_2::<14, *const string, 25, *const string, 2, *const string, *const string>(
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
        context: *const string,
        record: *const JsonObject,
        storage_key: *const string,
    ) -> *mut TypeExpression {
        let override_: *const string =
            rt::ok!(annotation_argument(record, crate::lib::string_view::string_view::of(c"V8_TQ_TYPE"), context));
        if !override_.is_null() {
            return rt::ok!(parse_torque_type_expression(override_));
        }
        let storage: *const JsonValue = rt::ok!(require(record, storage_key, context));
        if !JsonValue::is_object(storage) {
            {
                report_error_i8_2::<14, *const string, 4, *const string, 19, *const string, *const string>(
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
        name: *const string,
        type_: *const JsonObject,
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
        let args: *const JsonValue =
            lookup(type_, &rt::scoped(string::with_s(c"args".as_ptr(), rt::zeroed!(allocator<i8>))).0);
        if args.is_null()
            || !JsonValue::is_array(args)
            || JsonArray::size(JsonValue::to_array(args)) != 1
            || !JsonValue::is_object(JsonArray::index(JsonValue::to_array(args), 0))
        {
            return base_name;
        }
        let payload: *const JsonObject = JsonValue::to_object(JsonArray::index(JsonValue::to_array(args), 0));
        let payload_name: *const JsonValue =
            lookup(payload, &rt::scoped(string::with_s(c"name".as_ptr(), rt::zeroed!(allocator<i8>))).0);
        if payload_name.is_null() || !JsonValue::is_string(payload_name) {
            return base_name;
        }
        let mut key = rt::room!(string);
        add_copy_copy_str(&raw mut key, name, c"<".as_ptr());
        let _key = rt::guard(&raw mut key);
        let namespaces: *const JsonValue =
            lookup(payload, &rt::scoped(string::with_s(c"namespaces".as_ptr(), rt::zeroed!(allocator<i8>))).0);
        if !namespaces.is_null() {
            if JsonValue::is_array(namespaces) {
                let range: *const JsonArray = JsonValue::to_array(namespaces);
                for part in rt::each(JsonArray::begin(range).__i, JsonArray::end(range).__i) {
                    if JsonValue::is_string(part) {
                        {
                            rt::temp!(t, string);
                            string::add_assign(&raw mut key, {
                                add_copy_copy_str(t.p(), JsonValue::to_string(part), c"::".as_ptr());
                                t.live()
                            });
                        }
                    }
                }
            }
        }
        {
            rt::temp!(t, string);
            string::add_assign(&raw mut key, {
                add_copy_copy_str(t.p(), JsonValue::to_string(payload_name), c">".as_ptr());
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
        context: *const string,
        type_: *const JsonObject,
    ) -> *mut TypeExpression {
        let kind: *const string = rt::ok!(require_string(
            type_,
            &rt::scoped(string::with_s(c"kind".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            context
        ));
        if eq_str(kind, c"name".as_ptr()) {
            let torque: *const i8 = Self::class_template_torque_name(
                this,
                rt::ok!(require_string(
                    type_,
                    &rt::scoped(string::with_s(c"name".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                    context
                )),
                type_,
            );
            if !torque.is_null() {
                return make_node_identifier::<BasicTypeExpression>(
                    &mut rt::scoped(vector::<string, allocator<string>>::new()).0,
                    make_node_identifier_str(torque),
                    &mut rt::scoped(vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::new()).0,
                ) as *mut TypeExpression;
            }
            rt::scoped!(
                vector<*mut TypeExpression, allocator<*mut TypeExpression>>,
                args = vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::new()
            );
            let args_value: *const JsonValue =
                lookup(type_, &rt::scoped(string::with_s(c"args".as_ptr(), rt::zeroed!(allocator<i8>))).0);
            if !args_value.is_null() {
                if !JsonValue::is_array(args_value) {
                    {
                        report_error_i8_5::<14, *const string, 30, *const string>(
                            rt::literal(b"layout JSON: \0"),
                            context,
                            rt::literal(b": type \"args\" is not an array\0"),
                        );
                        return rt::nothing();
                    };
                }
                let range: *const JsonArray = JsonValue::to_array(args_value);
                for arg in rt::each(JsonArray::begin(range).__i, JsonArray::end(range).__i) {
                    if !JsonValue::is_object(arg) {
                        {
                            report_error_i8_5::<14, *const string, 33, *const string>(
                                rt::literal(b"layout JSON: \0"),
                                context,
                                rt::literal(b": type argument is not an object\0"),
                            );
                            return rt::nothing();
                        };
                    }
                    vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::push_back_move_7(
                        &raw mut args,
                        rt::ok!(Self::build_type_expression(this, context, JsonValue::to_object(arg))),
                    );
                }
            }
            rt::scoped!(vector<string, allocator<string>>, namespaces = vector::<string, allocator<string>>::new());
            let namespaces_value: *const JsonValue =
                lookup(type_, &rt::scoped(string::with_s(c"namespaces".as_ptr(), rt::zeroed!(allocator<i8>))).0);
            if !namespaces_value.is_null() {
                if !JsonValue::is_array(namespaces_value) {
                    {
                        report_error_i8_5::<14, *const string, 36, *const string>(
                            rt::literal(b"layout JSON: \0"),
                            context,
                            rt::literal(b": type \"namespaces\" is not an array\0"),
                        );
                        return rt::nothing();
                    };
                }
                let range: *const JsonArray = JsonValue::to_array(namespaces_value);
                for part in rt::each(JsonArray::begin(range).__i, JsonArray::end(range).__i) {
                    if !JsonValue::is_string(part) {
                        {
                            report_error_i8_5::<14, *const string, 33, *const string>(
                                rt::literal(b"layout JSON: \0"),
                                context,
                                rt::literal(b": type namespace is not a string\0"),
                            );
                            return rt::nothing();
                        };
                    }
                    vector::<string, allocator<string>>::push_back_copy_string_basic_string(
                        &raw mut namespaces,
                        JsonValue::to_string(part),
                    );
                }
            }
            rt::local!(identifier, string);
            torque_type_name(
                identifier,
                rt::ok!(require_string(
                    type_,
                    &rt::scoped(string::with_s(c"name".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                    context
                )),
            );
            let _identifier = rt::guard(identifier);
            {
                rt::local!(range, vector<string, allocator<string>>);
                split_qualification(range, identifier);
                let _range = rt::guard(range);
                for part in rt::each(
                    vector::<string, allocator<string>>::begin_mut(range).__i,
                    vector::<string, allocator<string>>::end_mut(range).__i,
                ) {
                    vector::<string, allocator<string>>::push_back_move_5(&raw mut namespaces, part);
                }
            }
            return make_node_identifier::<BasicTypeExpression>(
                &mut rt::scoped(vector::<string, allocator<string>>::new_move(&raw mut namespaces)).0,
                make_node_identifier_string(&mut rt::scoped(string::new_copy(identifier)).0),
                &mut rt::scoped(vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::new_move(&raw mut args))
                    .0,
            ) as *mut TypeExpression;
        }
        if eq_str(kind, c"union".as_ptr()) {
            let members: *const JsonValue = rt::ok!(require(
                type_,
                &rt::scoped(string::with_s(c"members".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                context
            ));
            if !JsonValue::is_array(members) || JsonArray::size(JsonValue::to_array(members)) < 2 {
                {
                    report_error_i8_5::<14, *const string, 23, *const string>(
                        rt::literal(b"layout JSON: \0"),
                        context,
                        rt::literal(b": malformed union type\0"),
                    );
                    return rt::nothing();
                };
            }
            let mut result: *mut TypeExpression = std::ptr::null_mut::<TypeExpression>();
            let range: *const JsonArray = JsonValue::to_array(members);
            for member in rt::each(JsonArray::begin(range).__i, JsonArray::end(range).__i) {
                if !JsonValue::is_object(member) {
                    {
                        report_error_i8_5::<14, *const string, 32, *const string>(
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
            report_error_i8_2::<14, *const string, 22, *const string, 2, *const string, *const string>(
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
    pub unsafe fn parse_position(this: *mut Self, position: *const string) -> SourcePosition {
        let column_sep: usize = string::rfind_2(position, b':' as i8, usize::MAX);
        let line_sep: usize = if column_sep == usize::MAX {
            usize::MAX
        } else {
            string::rfind_2(position, b':' as i8, column_sep.wrapping_sub(1))
        };
        if line_sep == usize::MAX {
            {
                report_error_i8_5::<34, *const string, 2, *const string>(
                    rt::literal(b"layout JSON: malformed position \"\0"),
                    position,
                    rt::literal(b"\"\0"),
                );
                return rt::nothing();
            };
        }
        let mut path = rt::room!(string);
        string::substr(&raw mut path, position, 0, line_sep);
        let _path = rt::guard(&raw mut path);
        let line: i32 = {
            rt::temp!(t, string);
            atoi(string::c_str({
                string::substr(t.p(), position, line_sep + 1, usize::MAX);
                t.live()
            }))
        };
        let column: i32 = {
            rt::temp!(t, string);
            atoi(string::c_str({
                string::substr(t.p(), position, column_sep.wrapping_add(1), usize::MAX);
                t.live()
            }))
        };
        if line <= 0 || column <= 0 {
            {
                report_error_i8_5::<34, *const string, 2, *const string>(
                    rt::literal(b"layout JSON: malformed position \"\0"),
                    position,
                    rt::literal(b"\"\0"),
                );
                return rt::nothing();
            };
        }
        let mut it: MapIteratorSourceId = MapSourceId::find_mut_string_2(&raw mut (*this).source_ids, &raw const path);
        if map::eq::<string, SourceId, TreeNodeSourceIdString>(it, MapSourceId::end_mut(&raw mut (*this).source_ids)) {
            it = MapSourceId::emplace::<
                *mut string,
                *mut SourceId,
                TreeNodeSourceIdString,
                *mut string,
                SourceId,
                unique_ptr_2<TreeNodeSourceIdString, __tree_node_destructor<allocator<TreeNodeSourceIdString>>>,
            >(
                &raw mut (*this).source_ids,
                &raw mut path,
                &mut SourceFileMap::add_source(&mut rt::scoped(string::new_copy(&raw const path)).0),
            )
            .first;
        }
        // Torque positions are 0-based; the JSON's are 1-based.
        let start: LineAndColumn = LineAndColumn::with_unknown_offset(line - 1, column - 1);
        SourcePosition { source: (*MapIteratorSourceId::arrow(&raw const it)).second, start, end: start }
    }
}

impl rt::Destroy for LayoutImporter {
    #[inline(always)]
    unsafe fn destroy(this: *mut LayoutImporter) { LayoutImporter::destroy(this) }
}

rt::forward!(ImportClassClosure as Call: call(this: *const Self, base: *const string) -> bool = Self::call);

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
pub unsafe fn verify_cpp_layouts(layout_json_path: *const string) {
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
pub unsafe fn import_cpp_layouts(layout_json_path: *const string, positions_path: *const string) {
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
