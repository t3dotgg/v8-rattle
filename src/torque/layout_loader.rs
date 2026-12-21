// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/layout-loader.cc

use crate::lib::map;
use crate::lib::algorithm::none_of_2;
use crate::lib::ctype::isalnum;
use crate::lib::fstream::ifstream;
use crate::lib::initializer_list::initializer_list;
use crate::lib::ios::{ios, ios_base};
use crate::lib::iterator::{__wrap_iter, istreambuf_iterator};
use crate::lib::map::{
    JsonObject, MapBitFieldStructDeclaration, MapClassType, MapConstIteratorJsonObject, MapConstIteratorJsonValue,
    MapIteratorBitFieldStructDeclaration, MapIteratorClassType, MapIteratorJsonObject, MapIteratorSourceId,
    MapIteratorSourcePosition, MapIteratorStringMap, MapJsonObject, MapSourceId, MapSourcePosition,
    MapStringBasicStringString, MapStringMapSourcePosition, eq_tree_const_iterator, ne, ne_tree_const_iterator,
};
use crate::lib::memory::allocator;
use crate::lib::optional::{
    NULLOPT, OptionalStringBasicString, __optional_destruct_base, __optional_storage_base, optional_2, optional_3,
};
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::sstream::stringstream;
use crate::lib::stdlib::atoi;
use crate::lib::string::{
    add_str, add_string, add_string_copy, add_string_string, add_string_string_copy, eq, eq_str, string,
};
use crate::lib::utility::pair;
use crate::lib::vector::{JsonArray, vector};
use crate::src::base::contextual::{ContextualVariable, ContextualVariableScope};
use crate::src::base::flags::{ClassFlags, bitand_4};
use crate::src::numbers::integer_literal::IntegerLiteral;
use crate::src::torque::ast::{
    Ast, BasicTypeExpression, BitFieldDeclaration, BitFieldStructDeclaration, CallExpression, ClassDeclaration,
    ClassFieldExpression, ClassFieldIndexInfo, ConditionalAnnotation, ConditionalExpression, CurrentAst, Declaration,
    Expression, FieldAccessExpression, Identifier, IdentifierExpression, IntegerLiteralExpression,
    NameAndTypeExpression, NamespaceDeclaration, TypeExpression, UnionTypeExpression, make_node, make_node_identifier,
    make_node_identifier_str, make_node_identifier_string, make_node_integer_literal_expression,
    make_node_union_type_expression_type_expression_type_expression,
};
use crate::src::torque::constants::{ClassFlag, FieldSynchronization};
use crate::src::torque::copies::lib::string_view;
use crate::src::torque::copies::lib::algorithm::sort;
use crate::src::torque::copies::lib::ostream::print_string_view;
use crate::src::torque::copies::lib::tuple::{TupleUsizeString, get};
use crate::src::torque::global_context::TargetArchitecture;
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::ls::json_parser::{JsonParserResult, parse_json};
use crate::src::torque::source_positions::{CurrentSourcePosition, LineAndColumn, SourceFileMap, SourceId, SourcePosition};
use crate::src::torque::torque_parser::{parse_torque_expression, parse_torque_type_expression};
use crate::src::torque::type_oracle::TypeOracle;
use crate::src::torque::types::{BitField, BitFieldStructType, ClassType, Field, Type};
use crate::src::torque::utils::{
    MessageBuilder, TorqueMessage, camelify_string, error, error_3, error_i8_2, error_i8_4, error_ref, error_type_2,
    error_usize, error_usize_string, error_with_4_args, error_with_6_args, error_with_8_args, report_error,
    report_error_3, report_error_4, report_error_i32, report_error_i8, report_error_string, report_error_usize,
    report_error_with_6_args, report_error_with_8_args, report_error_with_arg, snakeify_string,
};
use crate::third_party::libc__::src::src::string::{to_string, to_string_isize, to_string_usize};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

pub const SUPPORTED_SCHEMA_VERSION: i32 = 1;

pub static SUPPORTED_SCHEMA_VERSION_STATIC: rt::Const<i32> = rt::Const::new(SUPPORTED_SCHEMA_VERSION);

pub unsafe fn lookup(object: Ptr<JsonObject>, key: Ptr<string>) -> Ptr<JsonValue> {
    let it: MapConstIteratorJsonValue = object.find_string(key);
    if eq_tree_const_iterator(it, object.end()) { Ptr::null() } else { it.arrow().second.p() }
}

/// A malformed layout JSON aborts compilation instead of diagnosing one class.
pub unsafe fn require(object: Ptr<JsonObject>, key: Ptr<string>, context: Ptr<string>) -> Ptr<JsonValue> {
    let value: Ptr<JsonValue> = lookup(object, key);
    if value.is_null() {
        {
            report_error_i8::<Ptr<string>, Ptr<string>, 14, _, 16, _, 2>(
                Ptr::new(rt::literal(b"layout JSON: \0")),
                context,
                Ptr::new(rt::literal(b": missing key \"\0")),
                key,
                Ptr::new(rt::literal(b"\"\0")),
            );
            return rt::nothing();
        };
    }
    value
}

pub unsafe fn require_size(object: Ptr<JsonObject>, key: Ptr<string>, context: Ptr<string>) -> usize {
    let value: Ptr<JsonValue> = rt::ok!(require(object, key, context));
    // JSON numbers above 2^53 are not exact. Casting a value outside size_t's
    // range is undefined, including in 32-bit Torque builds.
    let bound: f64 = 9007199254740992.0;
    if !value.is_number()
        || value.to_number() < 0.0
        || value.to_number() > bound
        || value.to_number() != rt::math::trunc(value.to_number())
    {
        {
            report_error_i8::<Ptr<string>, Ptr<string>, 14, _, 8, _, 32>(
                Ptr::new(rt::literal(b"layout JSON: \0")),
                context,
                Ptr::new(rt::literal(b": key \"\0")),
                key,
                Ptr::new(rt::literal(b"\" is not a non-negative integer\0")),
            );
            return rt::nothing();
        };
    }
    rt::f64_to_usize(value.to_number())
}

pub unsafe fn require_string(object: Ptr<JsonObject>, key: Ptr<string>, context: Ptr<string>) -> Ptr<string> {
    let value: Ptr<JsonValue> = rt::ok!(require(object, key, context));
    if !value.is_string() {
        {
            report_error_i8::<Ptr<string>, Ptr<string>, 14, _, 8, _, 18>(
                Ptr::new(rt::literal(b"layout JSON: \0")),
                context,
                Ptr::new(rt::literal(b": key \"\0")),
                key,
                Ptr::new(rt::literal(b"\" is not a string\0")),
            );
            return rt::nothing();
        };
    }
    value.to_string()
}

pub unsafe fn torque_class_name_from_cpp_name(ret: Ptr<string>, cpp_name: Ptr<string>, context: Ptr<string>) {
    let separator: usize = cpp_name.rfind_str(c"::".p(), usize::MAX);
    if separator == usize::MAX || separator.wrapping_add(2) == cpp_name.size() {
        {
            report_error_i8::<Ptr<string>, Ptr<string>, 14, _, 19, _, 25>(
                Ptr::new(rt::literal(b"layout JSON: \0")),
                context,
                Ptr::new(rt::literal(b": C++ class name \"\0")),
                cpp_name,
                Ptr::new(rt::literal(b"\" is not fully qualified\0")),
            );
            return rt::nothing();
        };
    }
    cpp_name.substr(ret, separator.wrapping_add(2), usize::MAX);
}

/// Torque has no nested types: the C++ type Foo::bar is FooBar in Torque.
pub unsafe fn torque_name_from_class_scoped_name(ret: Ptr<string>, name: Ptr<string>) {
    let mut pos: usize = 0;
    while {
        pos = name.find_str(c"::".p(), 0);
        pos
    } != usize::MAX
    {
        name.erase_usize(pos, 2);
    }
    *ret.m() = string::new_move(name);
}

pub unsafe fn torque_bit_field_struct_name(ret: Ptr<string>, storage: Ptr<JsonObject>, context: Ptr<string>) {
    torque_name_from_class_scoped_name(
        ret,
        Ptr::to(
            &mut rt::scoped(string::new_copy(rt::ok!(require_string(
                storage,
                Ptr::to(&mut rt::scoped(string::with_value(c"name".p(), rt::zeroed!(allocator<i8>))).0),
                context
            ))))
            .0,
        ),
    );
}

/// Map primitive C++ types to their Torque representation. Torque already knows
/// all other class, struct, and namespace-scope alias names.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrimitiveTypeName {
    pub cpp: Ptr<i8>,
    pub torque: Ptr<i8>,
}

pub static PRIMITIVE_TYPE_NAMES: rt::Const<[PrimitiveTypeName; 15]> = rt::Const::new([
    PrimitiveTypeName { cpp: Ptr::new(c"double".as_ptr()), torque: Ptr::new(c"float64".as_ptr()) },
    PrimitiveTypeName { cpp: Ptr::new(c"float".as_ptr()), torque: Ptr::new(c"float32".as_ptr()) },
    PrimitiveTypeName { cpp: Ptr::new(c"intptr_t".as_ptr()), torque: Ptr::new(c"intptr".as_ptr()) },
    PrimitiveTypeName { cpp: Ptr::new(c"ptrdiff_t".as_ptr()), torque: Ptr::new(c"intptr".as_ptr()) },
    PrimitiveTypeName { cpp: Ptr::new(c"uintptr_t".as_ptr()), torque: Ptr::new(c"uintptr".as_ptr()) },
    PrimitiveTypeName { cpp: Ptr::new(c"size_t".as_ptr()), torque: Ptr::new(c"uintptr".as_ptr()) },
    PrimitiveTypeName { cpp: Ptr::new(c"int8_t".as_ptr()), torque: Ptr::new(c"int8".as_ptr()) },
    PrimitiveTypeName { cpp: Ptr::new(c"uint8_t".as_ptr()), torque: Ptr::new(c"uint8".as_ptr()) },
    PrimitiveTypeName { cpp: Ptr::new(c"int16_t".as_ptr()), torque: Ptr::new(c"int16".as_ptr()) },
    PrimitiveTypeName { cpp: Ptr::new(c"uint16_t".as_ptr()), torque: Ptr::new(c"uint16".as_ptr()) },
    PrimitiveTypeName { cpp: Ptr::new(c"int32_t".as_ptr()), torque: Ptr::new(c"int32".as_ptr()) },
    PrimitiveTypeName { cpp: Ptr::new(c"uint32_t".as_ptr()), torque: Ptr::new(c"uint32".as_ptr()) },
    PrimitiveTypeName { cpp: Ptr::new(c"int64_t".as_ptr()), torque: Ptr::new(c"int64".as_ptr()) },
    PrimitiveTypeName { cpp: Ptr::new(c"uint64_t".as_ptr()), torque: Ptr::new(c"uint64".as_ptr()) },
    PrimitiveTypeName { cpp: Ptr::new(c"Address".as_ptr()), torque: Ptr::new(c"RawPtr".as_ptr()) },
]);

/// Class templates the layout JSON may name a tagged slot by, mapped to the
/// Torque type of their instantiations. Torque has no generic class types, so
/// the mapping targets the common base class: every CppGCManaged<T> is a
/// CppGCManagedBase, and T is a C++ payload type rather than a heap object.
/// Must be kept in sync with _CLASS_TEMPLATE_ARGUMENTS in
/// tools/metagen/layout_extract.py; both sides error on an unknown name.
pub static CLASS_TEMPLATE_NAMES: rt::Const<[PrimitiveTypeName; 1]> = rt::Const::new([PrimitiveTypeName {
    cpp: Ptr::new(c"CppGCManaged".as_ptr()),
    torque: Ptr::new(c"CppGCManagedBase".as_ptr()),
}]);

/// Instantiations Torque refines past that base class, keyed by the
/// fully-qualified payload. An instantiation with no entry here falls back to
/// CLASS_TEMPLATE_NAMES.
pub static CLASS_TEMPLATE_INSTANTIATIONS: rt::Const<[PrimitiveTypeName; 2]> = rt::Const::new([
    PrimitiveTypeName {
        cpp: Ptr::new(c"CppGCManaged<v8::internal::wasm::NativeModule>".as_ptr()),
        torque: Ptr::new(c"ManagedWasmNativeModule".as_ptr()),
    },
    PrimitiveTypeName {
        cpp: Ptr::new(c"CppGCManaged<v8::internal::BackingStore>".as_ptr()),
        torque: Ptr::new(c"ManagedBackingStore".as_ptr()),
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
    PrimitiveTypeName { cpp: Ptr::new(c"JSCallable".as_ptr()), torque: Ptr::new(c"Callable".as_ptr()) },
    PrimitiveTypeName {
        cpp: Ptr::new(c"IteratorRecord".as_ptr()),
        torque: Ptr::new(c"iterator::IteratorRecord".as_ptr()),
    },
]);

/// Convert a base::BitField alias name to a Torque field name.
///
/// Torque derives the C++ alias name from the Torque field name: camelify_string
/// plus "Bit" for a single bit and "Bits" for more (see
/// ImplementationVisitor::generate_bit_fields). The layout JSON records the C++
/// name, so reverse that conversion and check that converting back produces
/// the original C++ name (e.g. "IsJSObjectBit" fails this check).
pub unsafe fn torque_bit_field_name(
    ret: Ptr<string>,
    cpp_name: Ptr<string>,
    mut num_bits: usize,
    context: Ptr<string>,
) {
    rt::scoped!(
        string,
        suffix = string::with_value(if num_bits == 1 { c"Bit".p() } else { c"Bits".p() }, rt::zeroed!(allocator<i8>))
    );
    if cpp_name.size() <= suffix.size()
        || cpp_name.compare_usize(cpp_name.size().wrapping_sub(suffix.size()), suffix.size(), suffix.p()) != 0
    {
        {
            report_error_usize::<14, 14, _, 6, 26, _, 2>(
                Ptr::new(rt::literal(b"layout JSON: \0")),
                context,
                Ptr::new(rt::literal(b": bit field \"\0")),
                cpp_name,
                Ptr::new(rt::literal(b"\" of \0")),
                num_bits.p(),
                Ptr::new(rt::literal(b" bit(s) does not end in \"\0")),
                suffix.p(),
                Ptr::new(rt::literal(b"\"\0")),
            );
            return rt::nothing();
        };
    }
    {
        rt::temp!(t, string);
        snakeify_string(ret, {
            cpp_name.substr(t.p(), 0, cpp_name.size().wrapping_sub(suffix.size()));
            t.live()
        });
    }
    let _name = rt::guard(ret);
    if {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        !eq(
            {
                add_string_string_copy(
                    t_2.p(),
                    {
                        camelify_string(t.p(), ret);
                        t.live()
                    },
                    suffix.p(),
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
                    Ptr::new(rt::literal(b"layout JSON: \0")),
                    context,
                    Ptr::new(rt::literal(b": bit field \"\0")),
                    cpp_name,
                    Ptr::new(rt::literal(b"\" cannot be derived from a Torque field name; \"\0")),
                    ret,
                    Ptr::new(rt::literal(b"\" would be written \"\0")),
                    {
                        camelify_string(t.p(), ret);
                        t.live()
                    },
                    suffix.p(),
                    Ptr::new(rt::literal(b"\"\0")),
                );
                return rt::nothing();
            }
        }
    }
    core::mem::forget(_name);
}

pub unsafe fn torque_type_name(ret: Ptr<string>, cpp_name: Ptr<string>) {
    for entry in rt::each_in(PRIMITIVE_TYPE_NAMES.p()) {
        if eq_str(cpp_name, entry.cpp) {
            *ret.m() = string::with_value(entry.torque, rt::zeroed!(allocator<i8>));
            return;
        }
    }
    for entry in rt::each_in(CLASS_TEMPLATE_NAMES.p()) {
        if eq_str(cpp_name, entry.cpp) {
            *ret.m() = string::with_value(entry.torque, rt::zeroed!(allocator<i8>));
            return;
        }
    }
    for entry in rt::each_in(TAGGED_TYPE_NAMES.p()) {
        if eq_str(cpp_name, entry.cpp) {
            *ret.m() = string::with_value(entry.torque, rt::zeroed!(allocator<i8>));
            return;
        }
    }
    *ret.m() = string::new_copy(cpp_name);
}

/// Split a possibly namespace-qualified Torque type name into its qualification
/// and its identifier.
pub unsafe fn split_qualification(ret: Ptr<vector<string, allocator<string>>>, name: Ptr<string>) {
    *ret.m() = vector::new();
    let _namespaces = rt::guard(ret);
    let mut start: usize = 0;
    let mut sep: usize = name.find_str(c"::".p(), 0);
    while sep != usize::MAX {
        {
            rt::temp!(t, string);
            ret.push_back_move_3({
                name.substr(t.p(), start, sep.wrapping_sub(start));
                t.live()
            });
        }
        start = sep.wrapping_add(2);
        sep = name.find_str(c"::".p(), start);
    }
    if !ret.empty() {
        {
            rt::temp!(t, string);
            name.assign_move({
                name.substr(t.p(), start, usize::MAX);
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
    pub name: Ptr<i8>,
    pub takes_argument: bool,
    pub on: AnnotationOn,
}

pub static ANNOTATIONS: rt::Const<[AnnotationSpec; 9]> = rt::Const::new([
    AnnotationSpec { name: Ptr::new(c"V8_TQ_CONST".as_ptr()), takes_argument: false, on: AnnotationOn::Field },
    AnnotationSpec { name: Ptr::new(c"V8_TQ_RELAXED".as_ptr()), takes_argument: false, on: AnnotationOn::Field },
    AnnotationSpec { name: Ptr::new(c"V8_TQ_ACQ_REL".as_ptr()), takes_argument: false, on: AnnotationOn::Field },
    AnnotationSpec { name: Ptr::new(c"V8_TQ_CUSTOM_WEAK".as_ptr()), takes_argument: false, on: AnnotationOn::Field },
    AnnotationSpec { name: Ptr::new(c"V8_TQ_NAME".as_ptr()), takes_argument: true, on: AnnotationOn::Field },
    AnnotationSpec { name: Ptr::new(c"V8_TQ_EXTENT_NAME".as_ptr()), takes_argument: true, on: AnnotationOn::Field },
    AnnotationSpec { name: Ptr::new(c"V8_TQ_TYPE".as_ptr()), takes_argument: true, on: AnnotationOn::Field },
    AnnotationSpec { name: Ptr::new(c"V8_TQ_TAIL_LENGTH".as_ptr()), takes_argument: true, on: AnnotationOn::Class },
    AnnotationSpec { name: Ptr::new(c"V8_TQ_NO_TAIL".as_ptr()), takes_argument: false, on: AnnotationOn::Class },
]);

/// Tails accept field annotations except fixed-array extents.
pub unsafe fn annotation_allowed_on(spec_: AnnotationSpec, on: AnnotationOn) -> bool {
    if spec_.on == on {
        return true;
    }
    matches!(on, AnnotationOn::Tail)
        && matches!(spec_.on, AnnotationOn::Field)
        && !string_view::eq(
            crate::lib::string_view::string_view::from_value_i8(spec_.name),
            crate::lib::string_view::string_view::of(c"V8_TQ_EXTENT_NAME"),
        )
}

pub unsafe fn find_annotation(
    record: Ptr<JsonObject>,
    name: crate::lib::string_view::string_view,
    context: Ptr<string>,
) -> Ptr<JsonObject> {
    let list: Ptr<JsonValue> =
        lookup(record, Ptr::to(&mut rt::scoped(string::with_value(c"annotations".p(), rt::zeroed!(allocator<i8>))).0));
    if list.is_null() {
        return Ptr::null();
    }
    if !list.is_array() {
        {
            report_error::<Ptr<string>, 14, _, 32>(
                Ptr::new(rt::literal(b"layout JSON: \0")),
                context,
                Ptr::new(rt::literal(b": \"annotations\" is not an array\0")),
            );
            return rt::nothing();
        };
    }
    let range: Ptr<JsonArray> = list.to_array();
    for entry in rt::each(range.begin().__i, range.end().__i) {
        if !entry.is_object() {
            {
                report_error::<Ptr<string>, 14, _, 30>(
                    Ptr::new(rt::literal(b"layout JSON: \0")),
                    context,
                    Ptr::new(rt::literal(b": annotation is not an object\0")),
                );
                return rt::nothing();
            };
        }
        let annotation: Ptr<JsonObject> = entry.to_object();
        if string_view::eq(
            name,
            rt::ok!(require_string(
                annotation,
                Ptr::to(&mut rt::scoped(string::with_value(c"name".p(), rt::zeroed!(allocator<i8>))).0),
                context
            ))
            .to_basic_string_view(),
        ) {
            return annotation;
        }
    }
    Ptr::null()
}

pub unsafe fn has_annotation(
    record: Ptr<JsonObject>,
    name: crate::lib::string_view::string_view,
    context: Ptr<string>,
) -> bool {
    !rt::ok!(find_annotation(record, name, context)).is_null()
}

pub unsafe fn annotation_argument(
    record: Ptr<JsonObject>,
    name: crate::lib::string_view::string_view,
    context: Ptr<string>,
) -> Ptr<string> {
    let annotation: Ptr<JsonObject> = rt::ok!(find_annotation(record, name, context));
    if annotation.is_null() {
        return Ptr::null();
    }
    rt::ok!(require_string(
        annotation,
        Ptr::to(&mut rt::scoped(string::with_value(c"arg".p(), rt::zeroed!(allocator<i8>))).0),
        context
    ))
}

/// Reject unknown and misplaced annotations instead of silently dropping them.
pub unsafe fn validate_annotations(record: Ptr<JsonObject>, on: AnnotationOn, context: Ptr<string>) {
    let list: Ptr<JsonValue> =
        lookup(record, Ptr::to(&mut rt::scoped(string::with_value(c"annotations".p(), rt::zeroed!(allocator<i8>))).0));
    if list.is_null() {
        return;
    }
    if !list.is_array() {
        {
            report_error::<Ptr<string>, 14, _, 32>(
                Ptr::new(rt::literal(b"layout JSON: \0")),
                context,
                Ptr::new(rt::literal(b": \"annotations\" is not an array\0")),
            );
            return rt::nothing();
        };
    }
    let range: Ptr<JsonArray> = list.to_array();
    for entry in rt::each(range.begin().__i, range.end().__i) {
        if !entry.is_object() {
            {
                report_error::<Ptr<string>, 14, _, 30>(
                    Ptr::new(rt::literal(b"layout JSON: \0")),
                    context,
                    Ptr::new(rt::literal(b": annotation is not an object\0")),
                );
                return rt::nothing();
            };
        }
        let annotation: Ptr<JsonObject> = entry.to_object();
        let name: Ptr<string> = rt::ok!(require_string(
            annotation,
            Ptr::to(&mut rt::scoped(string::with_value(c"name".p(), rt::zeroed!(allocator<i8>))).0),
            context
        ));
        let mut spec_: Ptr<AnnotationSpec> = Ptr::null();
        for candidate in rt::each_in(ANNOTATIONS.p()) {
            if eq_str(name, candidate.name) {
                spec_ = candidate;
                break;
            }
        }
        if spec_.is_null() {
            {
                report_error_3::<Ptr<string>, 14, _, 22, _>(
                    Ptr::new(rt::literal(b"layout JSON: \0")),
                    context,
                    Ptr::new(rt::literal(b": unknown annotation \0")),
                    name,
                );
                return rt::nothing();
            };
        }
        if !annotation_allowed_on(*spec_, on) {
            {
                report_error_i8::<Ptr<string>, Ptr<string>, 14, _, 3, _, 21>(
                    Ptr::new(rt::literal(b"layout JSON: \0")),
                    context,
                    Ptr::new(rt::literal(b": \0")),
                    name,
                    Ptr::new(rt::literal(b" is not allowed here\0")),
                );
                return rt::nothing();
            };
        }
        let has_argument =
            !lookup(annotation, Ptr::to(&mut rt::scoped(string::with_value(c"arg".p(), rt::zeroed!(allocator<i8>))).0))
                .is_null();
        if has_argument != spec_.takes_argument {
            {
                report_error_i8::<Ptr<string>, Ptr<string>, 14, _, 3, _, 19>(
                    Ptr::new(rt::literal(b"layout JSON: \0")),
                    context,
                    Ptr::new(rt::literal(b": \0")),
                    name,
                    if spec_.takes_argument {
                        Ptr::new(rt::literal(b" needs an argument\0"))
                    } else {
                        Ptr::new(rt::literal(b" takes no argument\0"))
                    },
                );
                return rt::nothing();
            };
        }
    }
}

pub unsafe fn torque_class_name(ret: Ptr<string>, record: Ptr<JsonObject>) {
    let cpp_name: Ptr<string> = rt::ok!(require_string(
        record,
        Ptr::to(&mut rt::scoped(string::with_value(c"cpp_name".p(), rt::zeroed!(allocator<i8>))).0),
        Ptr::to(&mut rt::scoped(string::with_value(c"class".p(), rt::zeroed!(allocator<i8>))).0)
    ));
    rt::ok!(torque_class_name_from_cpp_name(ret, cpp_name, cpp_name));
}

pub unsafe fn torque_field_name(ret: Ptr<string>, record: Ptr<JsonObject>, context: Ptr<string>) {
    let override_: Ptr<string> =
        rt::ok!(annotation_argument(record, crate::lib::string_view::string_view::of(c"V8_TQ_NAME"), context));
    if !override_.is_null() {
        if override_.empty() {
            {
                report_error::<Ptr<string>, 14, _, 22>(
                    Ptr::new(rt::literal(b"layout JSON: \0")),
                    context,
                    Ptr::new(rt::literal(b": V8_TQ_NAME is empty\0")),
                );
                return rt::nothing();
            };
        }
        *ret.m() = string::new_copy(override_);
        return;
    }
    *ret.m() = {
        string::new_copy(rt::ok!(require_string(
            record,
            Ptr::to(&mut rt::scoped(string::with_value(c"cpp_name".p(), rt::zeroed!(allocator<i8>))).0),
            context
        )))
    };
    let _name = rt::guard(ret);
    while !ret.empty() && *ret.back_mut() as u8 == b'_' {
        ret.pop_back();
    }
    if ret.empty() {
        {
            report_error::<Ptr<string>, 14, _, 46>(
                Ptr::new(rt::literal(b"layout JSON: \0")),
                context,
                Ptr::new(rt::literal(b": C++ field name maps to an empty Torque name\0")),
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

pub unsafe fn is_bit_field_kind(kind: Ptr<string>) -> bool {
    eq_str(kind, c"bitfield".p()) || eq_str(kind, c"smi_bitfield".p())
}

pub unsafe fn category_of_storage_kind(kind: Ptr<string>) -> optional_2<StorageCategory> {
    if eq_str(kind, c"tagged".p()) || eq_str(kind, c"smi_bitfield".p()) {
        return optional_2::from_value(StorageCategory::Tagged);
    }
    if eq_str(kind, c"protected_tagged".p()) {
        return optional_2::from_value(StorageCategory::ProtectedTagged);
    }
    if eq_str(kind, c"trusted_pointer".p()) {
        return optional_2::from_value(StorageCategory::TrustedPointer);
    }
    if eq_str(kind, c"external_pointer".p()) {
        return optional_2::from_value(StorageCategory::ExternalPointer);
    }
    if eq_str(kind, c"cpp_heap_pointer".p()) {
        return optional_2::from_value(StorageCategory::CppHeapPointer);
    }
    if eq_str(kind, c"int".p())
        || eq_str(kind, c"enum".p())
        || eq_str(kind, c"bool".p())
        || eq_str(kind, c"unaligned".p())
        || eq_str(kind, c"struct".p())
        || eq_str(kind, c"bitfield".p())
        || eq_str(kind, c"js_dispatch_handle".p())
    {
        return optional_2::from_value(StorageCategory::Scalar);
    }
    optional_2::from_nullopt_t(NULLOPT)
}

pub unsafe fn category_of_torque_type(type_: Ptr<Type>) -> StorageCategory {
    // Check specific pointer types before the general tagged category.
    if type_.dyn_is_subtype_of(rt::ok!(TypeOracle::get_protected_pointer_type())) {
        return StorageCategory::ProtectedTagged;
    }
    if type_.dyn_is_subtype_of(rt::ok!(TypeOracle::get_trusted_pointer_type())) {
        return StorageCategory::TrustedPointer;
    }
    if type_.dyn_is_subtype_of(rt::ok!(TypeOracle::get_external_pointer_type())) {
        return StorageCategory::ExternalPointer;
    }
    if type_.dyn_is_subtype_of(rt::ok!(TypeOracle::get_cpp_heap_pointer_type())) {
        return StorageCategory::CppHeapPointer;
    }
    if type_.dyn_is_subtype_of(rt::ok!(TypeOracle::get_tagged_type())) {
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

pub unsafe fn constant_index_extent(field: Ptr<Field>) -> optional_2<usize> {
    if !field.index.to_bool_2() || !field.index_is_constant {
        return optional_2::from_nullopt_t(NULLOPT);
    }
    let literal: Ptr<IntegerLiteralExpression> =
        IntegerLiteralExpression::dynamic_cast(field.index.arrow().expr.cast());
    if literal.is_null() {
        return optional_2::from_nullopt_t(NULLOPT);
    }
    literal.value.try_to::<usize>()
}

pub unsafe fn type_expression_key(ret: Ptr<string>, type_: Ptr<TypeExpression>) {
    {
        let basic: Ptr<BasicTypeExpression> = BasicTypeExpression::dynamic_cast(type_.cast());
        if !basic.is_null() {
            rt::local!(s, stringstream);
            s.construct();
            let _s = rt::guard(s);
            {
                for ns in
                    rt::each(basic.namespace_qualification.begin_mut().__i, basic.namespace_qualification.end_mut().__i)
                {
                    print_str(
                        print_string(s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), ns),
                        c"::".p(),
                    );
                }
            }
            print_string(s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), basic.name.value.p());
            if !basic.generic_arguments.empty() {
                print_str(s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"<".p());
                let mut first = true;
                {
                    for argument in
                        rt::values(basic.generic_arguments.begin_mut().__i, basic.generic_arguments.end_mut().__i)
                    {
                        if !first {
                            print_str(s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c",".p());
                        }
                        first = false;
                        {
                            rt::temp!(t, string);
                            print_string(s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), {
                                rt::ok!(type_expression_key(t.p(), argument));
                                t.live()
                            });
                        }
                    }
                }
                print_str(s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c">".p());
            }
            s.str(ret);
            return;
        }
    }
    if !UnionTypeExpression::dynamic_cast(type_.cast()).is_null() {
        rt::scoped!(vector<string, allocator<string>>, members = vector::<string, allocator<string>>::new());
        rt::ok!(flatten_union(type_, members.p()));
        sort(members.begin_mut(), members.end_mut());
        rt::local!(s, stringstream);
        s.construct();
        let _s = rt::guard(s);
        let mut i: usize = 0;
        while i < members.size() {
            if i > 0 {
                print_str(s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"|".p());
            }
            print_string(s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), members.index_mut(i));
            i += 1;
        }
        s.str(ret);
        return;
    }
    {
        report_error_with_arg::<Ptr<[i8; 109]>, [i8; 109]>(Ptr::new(rt::literal(b"layout JSON: field type uses an expression form TypeExpressionKey does not support, so it cannot be compared\0")));
        return rt::nothing();
    }
}

/// Build comparison keys from type syntax without resolving aliases. Sort union
/// members because .tq unions and C++ UnionOf may use different orders.
pub unsafe fn flatten_union(type_: Ptr<TypeExpression>, members: Ptr<vector<string, allocator<string>>>) {
    let u: Ptr<UnionTypeExpression> = UnionTypeExpression::dynamic_cast(type_.cast());
    if !u.is_null() {
        rt::ok!(flatten_union(u.a, members));
        rt::ok!(flatten_union(u.b, members));
        return;
    }
    {
        rt::temp!(t, string);
        members.push_back_move_3({
            rt::ok!(type_expression_key(t.p(), type_));
            t.live()
        });
    }
}

/// Build comparison keys for array extent expressions. Reject unsupported
/// forms so two unreadable extents cannot compare equal.
pub unsafe fn expression_key(ret: Ptr<string>, expr: Ptr<Expression>) {
    {
        let literal: Ptr<IntegerLiteralExpression> = IntegerLiteralExpression::dynamic_cast(expr.cast());
        if !literal.is_null() {
            rt::local!(s, stringstream);
            s.construct();
            let _s = rt::guard(s);
            // Extents are non-negative; IntegerLiteral::ToString is not linked
            // into torque.
            if literal.value.is_negative() {
                print_str(s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"-".p());
            }
            s.cast::<u8>()
                .add(offset_of!(stringstream, vptr_16))
                .cast::<ostream>()
                .shl_usize(literal.value.absolute_value());
            s.str(ret);
            return;
        }
    }
    let identifier: Ptr<IdentifierExpression> = IdentifierExpression::dynamic_cast(expr.cast());
    if !identifier.is_null() {
        rt::local!(s, stringstream);
        s.construct();
        let _s = rt::guard(s);
        {
            for ns in rt::each(
                identifier.namespace_qualification.begin_mut().__i,
                identifier.namespace_qualification.end_mut().__i,
            ) {
                print_str(print_string(s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), ns), c"::".p());
            }
        }
        print_string(s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), identifier.name.value.p());
        if !identifier.generic_arguments.empty() {
            print_str(s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"<".p());
            let mut first = true;
            {
                for argument in
                    rt::values(identifier.generic_arguments.begin_mut().__i, identifier.generic_arguments.end_mut().__i)
                {
                    if !first {
                        print_str(s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c",".p());
                    }
                    first = false;
                    {
                        rt::temp!(t, string);
                        print_string(s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), {
                            rt::ok!(type_expression_key(t.p(), argument));
                            t.live()
                        });
                    }
                }
            }
            print_str(s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c">".p());
        }
        s.str(ret);
        return;
    }
    {
        let access: Ptr<FieldAccessExpression> = FieldAccessExpression::dynamic_cast(expr.cast());
        if !access.is_null() {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                add_string_string_copy(
                    ret,
                    {
                        add_string(
                            t_2.p(),
                            {
                                rt::ok!(expression_key(t.p(), access.object));
                                t.live()
                            },
                            c".".p(),
                        );
                        t_2.live()
                    },
                    access.field.value.p(),
                );
            }
            return;
        }
    }
    let call: Ptr<CallExpression> = CallExpression::dynamic_cast(expr.cast());
    if !call.is_null() {
        rt::local!(s, stringstream);
        s.construct();
        let _s = rt::guard(s);
        // Render binary operators, which parse as calls, in their source form.
        let callee = call.callee.name.value.p();
        if call.arguments.size() == 2
            && call.callee.namespace_qualification.empty()
            && call.callee.generic_arguments.empty()
            && none_of_2::<_, i8, _>(callee.begin(), callee.end(), ExpressionKeyClosure { _empty: 0 })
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
                                            s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                            c"(".p(),
                                        ),
                                        {
                                            rt::ok!(expression_key(t.p(), *call.arguments.index_mut(0)));
                                            t.live()
                                        },
                                    ),
                                    c" ".p(),
                                ),
                                callee,
                            ),
                            c" ".p(),
                        ),
                        {
                            rt::ok!(expression_key(t_2.p(), *call.arguments.index_mut(1)));
                            t_2.live()
                        },
                    ),
                    c")".p(),
                );
            }
            s.str(ret);
            return;
        }
        {
            rt::temp!(t, string);
            print_str(
                print_string(s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), {
                    rt::ok!(expression_key(t.p(), call.callee.cast()));
                    t.live()
                }),
                c"(".p(),
            );
        }
        let mut first = true;
        {
            for argument in rt::values(call.arguments.begin_mut().__i, call.arguments.end_mut().__i) {
                if !first {
                    print_str(s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c",".p());
                }
                first = false;
                {
                    rt::temp!(t, string);
                    print_string(s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), {
                        rt::ok!(expression_key(t.p(), argument));
                        t.live()
                    });
                }
            }
        }
        print_str(s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c")".p());
        s.str(ret);
        return;
    }
    let conditional: Ptr<ConditionalExpression> = ConditionalExpression::dynamic_cast(expr.cast());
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
            add_string(
                ret,
                {
                    add_string_string(
                        t_8.p(),
                        {
                            add_string(
                                t_6.p(),
                                {
                                    add_string_string(
                                        t_5.p(),
                                        {
                                            add_string(
                                                t_3.p(),
                                                {
                                                    add_str(t_2.p(), c"(".p(), {
                                                        rt::ok!(expression_key(t.p(), conditional.condition));
                                                        t.live()
                                                    });
                                                    t_2.live()
                                                },
                                                c" ? ".p(),
                                            );
                                            t_3.live()
                                        },
                                        {
                                            rt::ok!(expression_key(t_4.p(), conditional.if_true));
                                            t_4.live()
                                        },
                                    );
                                    t_5.live()
                                },
                                c" : ".p(),
                            );
                            t_6.live()
                        },
                        {
                            rt::ok!(expression_key(t_7.p(), conditional.if_false));
                            t_7.live()
                        },
                    );
                    t_8.live()
                },
                c")".p(),
            );
        }
        return;
    }
    {
        report_error_with_arg::<Ptr<[i8; 107]>, [i8; 107]>(Ptr::new(rt::literal(b"layout JSON: array extent uses an expression form ExpressionKey does not support, so it cannot be compared\0")));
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
    pub unsafe fn call(&self, c: i8) -> bool { c as u8 == b'_' || isalnum(c as u8 as i32) != 0 }
}

pub unsafe fn index_key(ret: Ptr<string>, index: Ptr<ClassFieldIndexInfo>) {
    rt::ok!(expression_key(ret, index.expr));
    let _result = rt::guard(ret);
    if index.optional {
        ret.add_assign_i8(b'?' as i8);
    }
    core::mem::forget(_result);
}

/// Non-named super types cannot identify a layout-record boundary.
pub unsafe fn torque_super_name(ret: Ptr<string>, super_: Ptr<TypeExpression>) {
    let basic: Ptr<BasicTypeExpression> = BasicTypeExpression::dynamic_cast(super_.cast());
    *ret.m() = if basic.is_null() {
        string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>))
    } else {
        string::new_copy(basic.name.value.p())
    };
}

pub unsafe fn field_key(ret: Ptr<string>, field: Ptr<ClassFieldExpression>) {
    rt::local!(s, stringstream);
    s.construct();
    let _s = rt::guard(s);
    print_string(s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), field.name_and_type.name.value.p());
    if field.index.base.has_value_2() {
        {
            rt::temp!(t, string);
            print_str(
                print_string(print_str(s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"[".p()), {
                    rt::ok!(index_key(t.p(), field.index.deref_2()));
                    t.live()
                }),
                c"]".p(),
            );
        }
    }
    {
        rt::temp!(t, string);
        print_string(print_str(s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c": ".p()), {
            rt::ok!(type_expression_key(t.p(), field.name_and_type.type_));
            t.live()
        });
    }
    if field.const_qualified {
        print_str(s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c" const".p());
    }
    if !matches!(field.synchronization, FieldSynchronization::None) {
        print_string_view(
            print_str(s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c" ".p()),
            synchronization_name(field.synchronization),
        );
    }
    if field.custom_weak_marking {
        print_str(s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c" customWeak".p());
    }
    s.str(ret);
}

pub unsafe fn load_layout_document(ret: Ptr<JsonValue>, layout_json_path: Ptr<string>) {
    rt::local!(stream, ifstream);
    stream.construct_with_value_string(layout_json_path, ios_base::IN);
    let _stream = rt::guard(stream);
    if !rt::virtual_base::<ifstream, ios>(stream, -3).good() {
        {
            report_error_4::<Ptr<string>, 26, _>(
                Ptr::new(rt::literal(b"cannot open layout JSON: \0")),
                layout_json_path,
            );
            return rt::nothing();
        };
    }
    rt::scoped!(
        string,
        content = string::with_first::<istreambuf_iterator>(
            istreambuf_iterator::from_istream(stream.cast()),
            istreambuf_iterator::new(),
            rt::zeroed!(allocator<i8>)
        )
    );
    rt::local!(parse_result, JsonParserResult);
    rt::ok!(parse_json(parse_result, content.p()));
    let _parse_result = rt::guard(parse_result);
    if __optional_storage_base::<TorqueMessage, __optional_destruct_base<TorqueMessage>>::has_value(
        &parse_result.error.base,
    ) {
        {
            report_error_3::<Ptr<string>, 13, _, 21, _>(
                Ptr::new(rt::literal(b"layout JSON \0")),
                layout_json_path,
                Ptr::new(rt::literal(b" is not valid JSON: \0")),
                parse_result.error.arrow_mut().message.p(),
            );
            return rt::nothing();
        };
    }
    if !parse_result.value.is_object() {
        {
            report_error::<Ptr<string>, 13, _, 21>(
                Ptr::new(rt::literal(b"layout JSON \0")),
                layout_json_path,
                Ptr::new(rt::literal(b": expected an object\0")),
            );
            return rt::nothing();
        };
    }
    let document: Ptr<JsonObject> = parse_result.value.to_object_mut();
    let version: Ptr<JsonValue> = rt::ok!(require(
        document,
        Ptr::to(&mut rt::scoped(string::with_value(c"schema_version".p(), rt::zeroed!(allocator<i8>))).0),
        Ptr::to(&mut rt::scoped(string::with_value(c"document".p(), rt::zeroed!(allocator<i8>))).0)
    ));
    if !version.is_number() || version.to_number() != SUPPORTED_SCHEMA_VERSION as f64 {
        {
            report_error_i32(
                Ptr::new(rt::literal(b"layout JSON \0")),
                layout_json_path,
                Ptr::new(rt::literal(b": unsupported schema version (expected \0")),
                SUPPORTED_SCHEMA_VERSION_STATIC.p(),
                Ptr::new(rt::literal(b")\0")),
            );
            return rt::nothing();
        };
    }
    *ret.m() = JsonValue::new_move(parse_result.value.p());
}

/// Offsets and sizes are valid only for the target configuration that produced
/// them. Check it explicitly because a class without a .tq body has no fields
/// that could catch a mismatch indirectly.
pub unsafe fn verify_config(document_value: Ptr<JsonValue>, layout_json_path: Ptr<string>) {
    let config_value: Ptr<JsonValue> = rt::ok!(require(
        document_value.to_object(),
        Ptr::to(&mut rt::scoped(string::with_value(c"config".p(), rt::zeroed!(allocator<i8>))).0),
        Ptr::to(&mut rt::scoped(string::with_value(c"document".p(), rt::zeroed!(allocator<i8>))).0)
    ));
    if !config_value.is_object() {
        {
            report_error::<Ptr<string>, 13, _, 28>(
                Ptr::new(rt::literal(b"layout JSON \0")),
                layout_json_path,
                Ptr::new(rt::literal(b": \"config\" is not an object\0")),
            );
            return rt::nothing();
        };
    }
    let config: Ptr<JsonObject> = config_value.to_object();
    let expectations: [VerifyConfigExpectation; 5] = [
        VerifyConfigExpectation { key: c"tagged_size".p(), expected: TargetArchitecture::tagged_size() },
        VerifyConfigExpectation { key: c"pointer_size".p(), expected: TargetArchitecture::raw_ptr_size() },
        VerifyConfigExpectation {
            key: c"external_pointer_size".p(),
            expected: TargetArchitecture::external_pointer_size(),
        },
        VerifyConfigExpectation {
            key: c"cpp_heap_pointer_size".p(),
            expected: TargetArchitecture::cpp_heap_pointer_size(),
        },
        VerifyConfigExpectation {
            key: c"trusted_pointer_size".p(),
            expected: TargetArchitecture::trusted_pointer_size(),
        },
    ];
    for expectation in rt::each_in(expectations.p()) {
        let mut actual: usize = rt::ok!(require_size(
            config,
            Ptr::to(&mut rt::scoped(string::with_value(expectation.key, rt::zeroed!(allocator<i8>))).0),
            Ptr::to(&mut rt::scoped(string::with_value(c"config".p(), rt::zeroed!(allocator<i8>))).0)
        ));
        if actual != expectation.expected {
            {
                report_error_usize::<13, 21, _, 2, 22, _, 58>(
                    Ptr::new(rt::literal(b"layout JSON \0")),
                    layout_json_path,
                    Ptr::new(rt::literal(b" was harvested with \0")),
                    expectation.key.p(),
                    Ptr::new(rt::literal(b" \0")),
                    actual.p(),
                    Ptr::new(rt::literal(b", but Torque targets \0")),
                    expectation.expected.p(),
                    Ptr::new(rt::literal(b": the layout JSON does not match this build configuration\0")),
                );
                return rt::nothing();
            };
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VerifyConfigExpectation {
    pub key: Ptr<i8>,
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
    pub unsafe fn construct(&self) {
        self.by_cpp_name.construct();
        self.by_torque_name.construct();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.by_torque_name.destroy_2();
        self.by_cpp_name.destroy_2();
    }
}

impl rt::Destroy for RecordIndexes {
    #[inline(always)]
    unsafe fn destroy(this: *mut RecordIndexes) { RecordIndexes::destroy(&*this) }
}

pub unsafe fn index_records(ret: Ptr<RecordIndexes>, document_value: Ptr<JsonValue>) {
    let document: Ptr<JsonObject> = document_value.to_object();
    let classes: Ptr<JsonValue> = rt::ok!(require(
        document,
        Ptr::to(&mut rt::scoped(string::with_value(c"classes".p(), rt::zeroed!(allocator<i8>))).0),
        Ptr::to(&mut rt::scoped(string::with_value(c"document".p(), rt::zeroed!(allocator<i8>))).0)
    ));
    if !classes.is_array() {
        {
            report_error_with_arg::<Ptr<[i8; 39]>, [i8; 39]>(Ptr::new(rt::literal(
                b"layout JSON: \"classes\" is not an array\0",
            )));
            return rt::nothing();
        };
    }
    ret.construct();
    let _records = rt::guard(ret);
    let range: Ptr<JsonArray> = classes.to_array();
    for record in rt::each(range.begin().__i, range.end().__i) {
        if !record.is_object() {
            {
                report_error_with_arg::<Ptr<[i8; 43]>, [i8; 43]>(Ptr::new(rt::literal(
                    b"layout JSON: class record is not an object\0",
                )));
                return rt::nothing();
            };
        }
        let object: Ptr<JsonObject> = record.to_object();
        let cpp_name: Ptr<string> = rt::ok!(require_string(
            object,
            Ptr::to(&mut rt::scoped(string::with_value(c"cpp_name".p(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(&mut rt::scoped(string::with_value(c"class".p(), rt::zeroed!(allocator<i8>))).0)
        ));
        if !ret.by_cpp_name.emplace_2::<Ptr<JsonObject>>(cpp_name, Ptr::to(&mut { object })).second {
            {
                report_error::<Ptr<string>, 42, _, 2>(
                    Ptr::new(rt::literal(b"layout JSON: duplicate C++ class record \"\0")),
                    cpp_name,
                    Ptr::new(rt::literal(b"\"\0")),
                );
                return rt::nothing();
            };
        }
        rt::ok!(validate_annotations(object, AnnotationOn::Class, cpp_name));
        let fields: Ptr<JsonValue> =
            lookup(object, Ptr::to(&mut rt::scoped(string::with_value(c"fields".p(), rt::zeroed!(allocator<i8>))).0));
        if !fields.is_null() && fields.is_array() {
            let range_2: Ptr<JsonArray> = fields.to_array();
            for field in rt::each(range_2.begin().__i, range_2.end().__i) {
                if !field.is_object() {
                    continue;
                }
                rt::ok!(validate_annotations(field.to_object(), AnnotationOn::Field, cpp_name));
            }
        }
        let tail: Ptr<JsonValue> =
            lookup(object, Ptr::to(&mut rt::scoped(string::with_value(c"tail".p(), rt::zeroed!(allocator<i8>))).0));
        if !tail.is_null() && tail.is_object() {
            rt::ok!(validate_annotations(tail.to_object(), AnnotationOn::Tail, cpp_name));
        }
        rt::local!(torque_name, string);
        rt::ok!(torque_class_name(torque_name, object));
        let _torque_name = rt::guard(torque_name);
        let pair { first: torque_it, second: torque_inserted } =
            ret.by_torque_name.emplace_2::<Ptr<JsonObject>>(torque_name, Ptr::to(&mut { object }));
        if !torque_inserted {
            {
                report_error_with_6_args::<Ptr<string>, [i8; 26], string, [i8; 6], _, [i8; 27], _>(
                    Ptr::new(rt::literal(b"layout JSON: C++ classes \0")),
                    rt::ok!(require_string(
                        torque_it.arrow().second,
                        Ptr::to(&mut rt::scoped(string::with_value(c"cpp_name".p(), rt::zeroed!(allocator<i8>))).0),
                        torque_name
                    )),
                    Ptr::new(rt::literal(b" and \0")),
                    cpp_name,
                    Ptr::new(rt::literal(b" both map to Torque class \0")),
                    torque_name,
                );
                return rt::nothing();
            };
        }
    }
    core::mem::forget(_records);
}

pub unsafe fn optional_bool(record: Ptr<JsonObject>, key: Ptr<string>, context: Ptr<string>) -> bool {
    let value: Ptr<JsonValue> = lookup(record, key);
    if value.is_null() {
        return false;
    }
    if !value.is_bool() {
        {
            report_error_i8::<Ptr<string>, Ptr<string>, 14, _, 8, _, 19>(
                Ptr::new(rt::literal(b"layout JSON: \0")),
                context,
                Ptr::new(rt::literal(b": key \"\0")),
                key,
                Ptr::new(rt::literal(b"\" is not a boolean\0")),
            );
            return rt::nothing();
        };
    }
    value.to_bool()
}

pub unsafe fn read_synchronization(record: Ptr<JsonObject>, context: Ptr<string>) -> FieldSynchronization {
    let relaxed: bool =
        rt::ok!(has_annotation(record, crate::lib::string_view::string_view::of(c"V8_TQ_RELAXED"), context));
    let acq_rel: bool =
        rt::ok!(has_annotation(record, crate::lib::string_view::string_view::of(c"V8_TQ_ACQ_REL"), context));
    if relaxed && acq_rel {
        {
            report_error::<Ptr<string>, 14, _, 53>(
                Ptr::new(rt::literal(b"layout JSON: \0")),
                context,
                Ptr::new(rt::literal(b": V8_TQ_RELAXED and V8_TQ_ACQ_REL on the same member\0")),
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

pub unsafe fn lookup_tail(record: Ptr<JsonObject>, name: Ptr<string>) -> Ptr<JsonObject> {
    let tail: Ptr<JsonValue> =
        lookup(record, Ptr::to(&mut rt::scoped(string::with_value(c"tail".p(), rt::zeroed!(allocator<i8>))).0));
    if tail.is_null() {
        return Ptr::null();
    }
    if !tail.is_object() {
        {
            report_error::<Ptr<string>, 14, _, 26>(
                Ptr::new(rt::literal(b"layout JSON: \0")),
                name,
                Ptr::new(rt::literal(b": \"tail\" is not an object\0")),
            );
            return rt::nothing();
        };
    }
    tail.to_object()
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
    class_record: Ptr<JsonObject>,
    tail_record: Ptr<JsonObject>,
    context: Ptr<string>,
) -> TailRepresentation {
    let has_length: bool =
        rt::ok!(has_annotation(class_record, crate::lib::string_view::string_view::of(c"V8_TQ_TAIL_LENGTH"), context));
    let no_tail: bool =
        rt::ok!(has_annotation(class_record, crate::lib::string_view::string_view::of(c"V8_TQ_NO_TAIL"), context));
    if has_length && no_tail {
        {
            report_error::<Ptr<string>, 14, _, 52>(
                Ptr::new(rt::literal(b"layout JSON: \0")),
                context,
                Ptr::new(rt::literal(b": V8_TQ_TAIL_LENGTH and V8_TQ_NO_TAIL are exclusive\0")),
            );
            return rt::nothing();
        };
    }
    if tail_record.is_null() {
        if has_length || no_tail {
            {
                report_error_i8::<Ptr<string>, Ptr<i8>, 14, _, 3, Ptr<i8>, 33>(
                    Ptr::new(rt::literal(b"layout JSON: \0")),
                    context,
                    Ptr::new(rt::literal(b": \0")),
                    Ptr::to(&mut if has_length { c"V8_TQ_TAIL_LENGTH".p() } else { c"V8_TQ_NO_TAIL".p() }),
                    Ptr::new(rt::literal(b" without a flexible array member\0")),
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
pub unsafe fn collapse_cpp_only_bases_import_class_closure(
    ret: Ptr<vector<Ptr<JsonObject>, allocator<Ptr<JsonObject>>>>,
    record: Ptr<JsonObject>,
    name: Ptr<string>,
    records_by_cpp_name: Ptr<MapJsonObject>,
    is_boundary: ImportClassClosure,
) {
    *ret.m() = vector::from_initializer_list_ptr(initializer_list::of(&[record]));
    let _groups = rt::guard(ret);
    let mut outermost = record;
    loop {
        let base: Ptr<JsonValue> = rt::ok!(require(
            outermost,
            Ptr::to(&mut rt::scoped(string::with_value(c"base".p(), rt::zeroed!(allocator<i8>))).0),
            name
        ));
        if base.tag == JsonValue::IS_NULL {
            break;
        }
        if !base.is_string() {
            {
                report_error::<Ptr<string>, 14, _, 25>(
                    Ptr::new(rt::literal(b"layout JSON: \0")),
                    name,
                    Ptr::new(rt::literal(b": \"base\" is not a string\0")),
                );
                return rt::nothing();
            };
        }
        if {
            rt::temp!(t, string);
            is_boundary.call({
                rt::ok!(torque_class_name_from_cpp_name(t.p(), base.to_string(), name));
                t.live()
            })
        } {
            break;
        }
        let parent_it: MapConstIteratorJsonObject = records_by_cpp_name.find_string(base.to_string());
        if eq_tree_const_iterator(parent_it, records_by_cpp_name.end()) {
            {
                report_error_i8::<Ptr<string>, Ptr<string>, 14, _, 12, string, 22>(
                    Ptr::new(rt::literal(b"layout JSON: \0")),
                    name,
                    Ptr::new(rt::literal(b": C++ base \0")),
                    base.to_string(),
                    Ptr::new(rt::literal(b" has no layout record\0")),
                );
                return rt::nothing();
            };
        }
        outermost = parent_it.arrow().second;
        if !lookup(outermost, Ptr::to(&mut rt::scoped(string::with_value(c"tail".p(), rt::zeroed!(allocator<i8>))).0))
            .is_null()
        {
            {
                report_error_i8::<Ptr<string>, Ptr<string>, 14, _, 12, string, 21>(
                    Ptr::new(rt::literal(b"layout JSON: \0")),
                    name,
                    Ptr::new(rt::literal(b": C++ base \0")),
                    base.to_string(),
                    Ptr::new(rt::literal(b" has a flexible tail\0")),
                );
                return rt::nothing();
            };
        }
        ret.insert_copy(__wrap_iter::<Ptr<Ptr<JsonObject>>>::from_ptr(ret.begin_mut()), outermost.p());
    }
    core::mem::forget(_groups);
}

pub unsafe fn collapse_cpp_only_bases_verify_class_closure(
    ret: Ptr<vector<Ptr<JsonObject>, allocator<Ptr<JsonObject>>>>,
    record: Ptr<JsonObject>,
    name: Ptr<string>,
    records_by_cpp_name: Ptr<MapJsonObject>,
    is_boundary: VerifyClassClosure,
) {
    *ret.m() = vector::from_initializer_list_ptr(initializer_list::of(&[record]));
    let _groups = rt::guard(ret);
    let mut outermost = record;
    loop {
        let base: Ptr<JsonValue> = rt::ok!(require(
            outermost,
            Ptr::to(&mut rt::scoped(string::with_value(c"base".p(), rt::zeroed!(allocator<i8>))).0),
            name
        ));
        if base.tag == JsonValue::IS_NULL {
            break;
        }
        if !base.is_string() {
            {
                report_error::<Ptr<string>, 14, _, 25>(
                    Ptr::new(rt::literal(b"layout JSON: \0")),
                    name,
                    Ptr::new(rt::literal(b": \"base\" is not a string\0")),
                );
                return rt::nothing();
            };
        }
        if {
            rt::temp!(t, string);
            is_boundary.call({
                rt::ok!(torque_class_name_from_cpp_name(t.p(), base.to_string(), name));
                t.live()
            })
        } {
            break;
        }
        let parent_it: MapConstIteratorJsonObject = records_by_cpp_name.find_string(base.to_string());
        if eq_tree_const_iterator(parent_it, records_by_cpp_name.end()) {
            {
                report_error_i8::<Ptr<string>, Ptr<string>, 14, _, 12, string, 22>(
                    Ptr::new(rt::literal(b"layout JSON: \0")),
                    name,
                    Ptr::new(rt::literal(b": C++ base \0")),
                    base.to_string(),
                    Ptr::new(rt::literal(b" has no layout record\0")),
                );
                return rt::nothing();
            };
        }
        outermost = parent_it.arrow().second;
        if !lookup(outermost, Ptr::to(&mut rt::scoped(string::with_value(c"tail".p(), rt::zeroed!(allocator<i8>))).0))
            .is_null()
        {
            {
                report_error_i8::<Ptr<string>, Ptr<string>, 14, _, 12, string, 21>(
                    Ptr::new(rt::literal(b"layout JSON: \0")),
                    name,
                    Ptr::new(rt::literal(b": C++ base \0")),
                    base.to_string(),
                    Ptr::new(rt::literal(b" has a flexible tail\0")),
                );
                return rt::nothing();
            };
        }
        ret.insert_copy(__wrap_iter::<Ptr<Ptr<JsonObject>>>::from_ptr(ret.begin_mut()), outermost.p());
    }
    core::mem::forget(_groups);
}

pub unsafe fn require_fields(group: Ptr<JsonObject>, name: Ptr<string>) -> Ptr<JsonArray> {
    let fields_value: Ptr<JsonValue> = rt::ok!(require(
        group,
        Ptr::to(&mut rt::scoped(string::with_value(c"fields".p(), rt::zeroed!(allocator<i8>))).0),
        name
    ));
    if !fields_value.is_array() {
        {
            report_error::<Ptr<string>, 14, _, 27>(
                Ptr::new(rt::literal(b"layout JSON: \0")),
                name,
                Ptr::new(rt::literal(b": \"fields\" is not an array\0")),
            );
            return rt::nothing();
        };
    }
    fields_value.to_array()
}

pub unsafe fn require_field_object(field: Ptr<JsonValue>, name: Ptr<string>) -> Ptr<JsonObject> {
    if !field.is_object() {
        {
            report_error::<Ptr<string>, 14, _, 25>(
                Ptr::new(rt::literal(b"layout JSON: \0")),
                name,
                Ptr::new(rt::literal(b": field is not an object\0")),
            );
            return rt::nothing();
        };
    }
    field.to_object()
}

pub unsafe fn collect_fields(
    ret: Ptr<vector<Ptr<JsonObject>, allocator<Ptr<JsonObject>>>>,
    groups: Ptr<vector<Ptr<JsonObject>, allocator<Ptr<JsonObject>>>>,
    name: Ptr<string>,
) {
    *ret.m() = vector::new();
    let _fields = rt::guard(ret);
    for group in rt::values(groups.begin().__i, groups.end().__i) {
        let range: Ptr<JsonArray> = rt::ok!(require_fields(group, name));
        for field in rt::each(range.begin().__i, range.end().__i) {
            ret.push_back_move_4(rt::ok!(require_field_object(field, name)));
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
    pub unsafe fn construct(&self) {
        self.classes_by_name.construct();
        self.records_by_cpp_name.construct();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.records_by_cpp_name.destroy_2();
        self.classes_by_name.destroy_2();
    }

    #[inline]
    pub unsafe fn run(&self, layout_json_path: Ptr<string>) {
        {
            rt::local!(range, vector<Ptr<ClassType>, allocator<Ptr<ClassType>>>);
            TypeOracle::get_classes(range);
            let _range = rt::guard(range);
            for type_ in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                *self.classes_by_name.index_copy_string(type_.name()).m() = type_;
            }
        }
        rt::local!(document, JsonValue);
        rt::ok!(load_layout_document(document, layout_json_path));
        let _document = rt::guard(document);
        rt::ok!(verify_config(document, layout_json_path));
        rt::local!(records, RecordIndexes);
        rt::ok!(index_records(records, document));
        let _records = rt::guard(records);
        self.records_by_cpp_name.assign_move::<()>(records.by_cpp_name.p());
        let begin: MapIteratorJsonObject = self.records_by_cpp_name.begin_mut();
        let end: MapIteratorJsonObject = self.records_by_cpp_name.end_mut();
        while ne(begin, end) {
            let entry: Ptr<pair<string, Ptr<JsonObject>>> = begin.deref();
            rt::ok!(self.verify_class(entry.second));
            begin.inc();
        }
    }

    #[inline]
    pub unsafe fn verify_class(&self, record: Ptr<JsonObject>) {
        rt::local!(name, string);
        rt::ok!(torque_class_name(name, record));
        let _name = rt::guard(name);
        // The layout JSON also contains classes Torque does not know.
        let it: MapIteratorClassType = self.classes_by_name.find_mut_string(name);
        if map::eq(it, self.classes_by_name.end_mut()) {
            return;
        }
        let type_ = it.arrow().second;
        if !type_.is_layout_defined_in_cpp() {
            return;
        }
        // Classes without a .tq body, such as BigIntBase and Code, have no fields.
        if type_.has_undefined_layout() {
            return;
        }
        // Skip C++-only bases to find the base declared in Torque.
        let mut groups = rt::room!(vector<Ptr<JsonObject>, allocator<Ptr<JsonObject>>>);
        rt::ok!(collapse_cpp_only_bases_verify_class_closure(
            groups.p(),
            record,
            name,
            self.records_by_cpp_name.p(),
            VerifyClassClosure { this_: self.p() }
        ));
        let _groups = rt::guard(groups.p());
        rt::ok!(self.verify_base(type_, *groups.front_mut(), name));
        rt::ok!(self.verify_fields(type_, groups.p(), record, name));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VerifyClassClosure {
    pub this_: Ptr<LayoutVerifier>,
}

impl VerifyClassClosure {
    #[inline]
    pub unsafe fn call(&self, base: Ptr<string>) -> bool { self.this_.classes_by_name.count_string(base) > 0 }
}

impl LayoutVerifier {
    #[inline]
    pub unsafe fn verify_base(&self, type_: Ptr<ClassType>, record: Ptr<JsonObject>, name: Ptr<string>) {
        let super_: Ptr<ClassType> = type_.get_super_class();
        let base: Ptr<JsonValue> = rt::ok!(require(
            record,
            Ptr::to(&mut rt::scoped(string::with_value(c"base".p(), rt::zeroed!(allocator<i8>))).0),
            name
        ));
        if base.tag == JsonValue::IS_NULL {
            if !super_.is_null() {
                {
                    rt::temp!(t, MessageBuilder);
                    ({
                        error_with_4_args::<Ptr<string>, [i8; 7], _, [i8; 42], string>(
                            t.p(),
                            Ptr::new(rt::literal(b"class \0")),
                            name,
                            Ptr::new(rt::literal(b": C++ layout has no base, Torque extends \0")),
                            super_.name(),
                        );
                        t.live()
                    })
                    .position(type_.get_position());
                }
            }
            return;
        }
        if !base.is_string() {
            {
                report_error::<Ptr<string>, 14, _, 25>(
                    Ptr::new(rt::literal(b"layout JSON: \0")),
                    name,
                    Ptr::new(rt::literal(b": \"base\" is not a string\0")),
                );
                return rt::nothing();
            };
        }
        if super_.is_null() {
            {
                rt::temp!(t, MessageBuilder);
                ({
                    error_i8_2::<Ptr<string>, Ptr<string>, 7, _, 23, string, 18>(
                        t.p(),
                        Ptr::new(rt::literal(b"class \0")),
                        name,
                        Ptr::new(rt::literal(b": C++ layout has base \0")),
                        base.to_string(),
                        Ptr::new(rt::literal(b", Torque has none\0")),
                    );
                    t.live()
                })
                .position(type_.get_position());
            }
            return;
        }
        rt::local!(torque_base, string);
        rt::ok!(torque_class_name_from_cpp_name(torque_base, base.to_string(), name));
        let _torque_base = rt::guard(torque_base);
        if !eq(super_.name(), torque_base) {
            {
                rt::temp!(t, MessageBuilder);
                ({
                    error_with_6_args::<Ptr<string>, Ptr<string>, [i8; 7], _, [i8; 22], string, [i8; 18], string>(
                        t.p(),
                        Ptr::new(rt::literal(b"class \0")),
                        name,
                        Ptr::new(rt::literal(b": C++ layout base is \0")),
                        base.to_string(),
                        Ptr::new(rt::literal(b", Torque extends \0")),
                        super_.name(),
                    );
                    t.live()
                })
                .position(type_.get_position());
            }
            return;
        }
        let mut base_size: usize = rt::ok!(require_size(
            record,
            Ptr::to(&mut rt::scoped(string::with_value(c"base_size".p(), rt::zeroed!(allocator<i8>))).0),
            name
        ));
        let super_size: optional_2<usize> = rt::ok!(super_.size()).single_value();
        if !super_size.has_value() || *super_size.deref_mut() != base_size {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, MessageBuilder);
                ({
                    error_usize::<string, 7, 10, string, 6, 10, string, 11>(
                        t_2.p(),
                        Ptr::new(rt::literal(b"class \0")),
                        name,
                        Ptr::new(rt::literal(b": sizeof(\0")),
                        base.to_string(),
                        Ptr::new(rt::literal(b") is \0")),
                        base_size.p(),
                        Ptr::new(rt::literal(b" in C++, \0")),
                        {
                            if super_size.has_value() {
                                to_string_usize(t.p().raw(), *super_size.deref_mut());
                            } else {
                                *t.p().m() = string::with_value(c"dynamic".p(), rt::zeroed!(allocator<i8>));
                            }
                            t.live()
                        },
                        Ptr::new(rt::literal(b" in Torque\0")),
                    );
                    t_2.live()
                })
                .position(type_.get_position());
            }
        }
    }

    #[inline]
    pub unsafe fn verify_fields(
        &self,
        type_: Ptr<ClassType>,
        groups: Ptr<vector<Ptr<JsonObject>, allocator<Ptr<JsonObject>>>>,
        record: Ptr<JsonObject>,
        name: Ptr<string>,
    ) {
        rt::local!(json_fields, vector<Ptr<JsonObject>, allocator<Ptr<JsonObject>>>);
        rt::ok!(collect_fields(json_fields, groups, name));
        let _json_fields = rt::guard(json_fields);
        let tail_record: Ptr<JsonObject> = rt::ok!(lookup_tail(record, name));
        // For an unspecified tail representation, verify the fixed header and
        // require indexed fields after it.
        let tail_representation: TailRepresentation = rt::ok!(get_tail_representation(record, tail_record, name));
        let tail_is_indexed_field = matches!(tail_representation, TailRepresentation::IndexedField);
        let torque_fields: Ptr<vector<Field, allocator<Field>>> = rt::ok!(type_.fields());
        if matches!(tail_representation, TailRepresentation::None | TailRepresentation::IndexedField) {
            let mut expected_count: usize =
                json_fields.size().wrapping_add(if tail_is_indexed_field { 1i32 } else { 0i32 } as usize);
            if torque_fields.size() != expected_count {
                {
                    let mut t = rt::room!(usize);
                    rt::temp!(t_2, MessageBuilder);
                    ({
                        error_with_6_args::<Ptr<usize>, usize, [i8; 7], _, [i8; 18], _, [i8; 23], usize>(
                            t_2.p(),
                            Ptr::new(rt::literal(b"class \0")),
                            name,
                            Ptr::new(rt::literal(b": C++ layout has \0")),
                            expected_count.p(),
                            Ptr::new(rt::literal(b" field(s), Torque has \0")),
                            {
                                t = torque_fields.size();
                                t.p()
                            },
                        );
                        t_2.live()
                    })
                    .position(type_.get_position());
                }
                return;
            }
        } else {
            if torque_fields.size() < json_fields.size() {
                {
                    let mut t = rt::room!(usize);
                    let mut t_2 = rt::room!(usize);
                    rt::temp!(t_3, MessageBuilder);
                    ({
                        error_3::<usize, usize, 7, 18, usize, 50, usize, 10>(
                            t_3.p(),
                            Ptr::new(rt::literal(b"class \0")),
                            name,
                            Ptr::new(rt::literal(b": C++ layout has \0")),
                            {
                                t = json_fields.size();
                                t.p()
                            },
                            Ptr::new(rt::literal(b" fixed field(s) before the tail, Torque has only \0")),
                            {
                                t_2 = torque_fields.size();
                                t_2.p()
                            },
                            Ptr::new(rt::literal(b" field(s)\0")),
                        );
                        t_3.live()
                    })
                    .position(type_.get_position());
                }
                return;
            }
            let mut i: usize = json_fields.size();
            while i < torque_fields.size() {
                if !torque_fields.index(i).index.base.has_value_2() {
                    {
                        rt::temp!(t, MessageBuilder);
                        ({
                            error_i8_2::<Ptr<string>, Ptr<string>, 7, _, 16, _, 50>(
                                t.p(),
                                Ptr::new(rt::literal(b"class \0")),
                                name,
                                Ptr::new(rt::literal(b": Torque field \0")),
                                torque_fields.index(i).name_and_type.name.p(),
                                Ptr::new(rt::literal(b" is not indexed but lies in the C++ flexible tail\0")),
                            );
                            t.live()
                        })
                        .position(torque_fields.index(i).pos);
                    }
                    return;
                }
                i += 1;
            }
        }
        let mut i: usize = 0;
        while i < json_fields.size() {
            rt::ok!(self.verify_field(name, torque_fields.index(i), *json_fields.index_mut(i)));
            i += 1;
        }
        if tail_is_indexed_field {
            rt::ok!(self.verify_tail(name, torque_fields.back(), record, tail_record));
        }
        let mut size: usize = rt::ok!(require_size(
            record,
            Ptr::to(&mut rt::scoped(string::with_value(c"size".p(), rt::zeroed!(allocator<i8>))).0),
            name
        ));
        let torque_size: optional_2<usize> = rt::ok!(type_.size()).single_value();
        if !tail_record.is_null() {
            // verify_tail checks the flexible portion separately.
            if rt::ok!(type_.header_size()) != size {
                {
                    let mut t = rt::room!(usize);
                    rt::temp!(t_2, MessageBuilder);
                    ({
                        error_with_6_args::<Ptr<usize>, usize, [i8; 7], _, [i8; 21], _, [i8; 25], usize>(
                            t_2.p(),
                            Ptr::new(rt::literal(b"class \0")),
                            name,
                            Ptr::new(rt::literal(b": C++ fixed size is \0")),
                            size.p(),
                            Ptr::new(rt::literal(b", Torque header size is \0")),
                            {
                                t = rt::ok!(type_.header_size());
                                t.p()
                            },
                        );
                        t_2.live()
                    })
                    .position(type_.get_position());
                }
            }
        } else if torque_size.has_value() {
            if *torque_size.deref_mut() != size || rt::ok!(type_.header_size()) != size {
                {
                    rt::temp!(t, MessageBuilder);
                    ({
                        error_3::<Ptr<usize>, Ptr<usize>, 7, 13, _, 10, usize, 11>(
                            t.p(),
                            Ptr::new(rt::literal(b"class \0")),
                            name,
                            Ptr::new(rt::literal(b": sizeof is \0")),
                            size.p(),
                            Ptr::new(rt::literal(b" in C++, \0")),
                            torque_size.deref_mut(),
                            Ptr::new(rt::literal(b" in Torque\0")),
                        );
                        t.live()
                    })
                    .position(type_.get_position());
                }
            }
        } else {
            // A named array extent can leave a fixed C++ layout dynamic in Torque.
            // Its element, offset, and total class size still constrain the field.
            let last_is_named_const_array = !torque_fields.empty()
                && torque_fields.back().index.base.has_value_2()
                && torque_fields.back().index_is_constant
                && !constant_index_extent(torque_fields.back()).has_value();
            let last_json: Ptr<JsonObject> = if json_fields.empty() { Ptr::null() } else { *json_fields.back_mut() };
            if !last_is_named_const_array || last_json.is_null() {
                {
                    rt::temp!(t, MessageBuilder);
                    ({
                        error::<Ptr<string>, 7, _, 58>(
                            t.p(),
                            Ptr::new(rt::literal(b"class \0")),
                            name,
                            Ptr::new(rt::literal(b": C++ layout is fixed-size but the Torque size is dynamic\0")),
                        );
                        t.live()
                    })
                    .position(type_.get_position());
                }
            } else {
                let mut last_offset: usize = rt::ok!(require_size(
                    last_json,
                    Ptr::to(&mut rt::scoped(string::with_value(c"offset".p(), rt::zeroed!(allocator<i8>))).0),
                    name
                ));
                let last_size: usize = rt::ok!(require_size(
                    last_json,
                    Ptr::to(&mut rt::scoped(string::with_value(c"size".p(), rt::zeroed!(allocator<i8>))).0),
                    name
                ));
                if rt::ok!(type_.header_size()) != last_offset || last_offset.wrapping_add(last_size) != size {
                    {
                        let mut t = rt::room!(usize);
                        let mut t_2 = rt::room!(usize);
                        rt::temp!(t_3, MessageBuilder);
                        ({
                            error_ref::<usize, Ptr<usize>, usize, 7, 65, _, 5, 13, [i8; 5], usize>(
                                t_3.p(),
                                Ptr::new(rt::literal(b"class \0")),
                                name,
                                Ptr::new(rt::literal(
                                    b": the named-constant-extent array must span the C++ layout from \0",
                                )),
                                {
                                    t = rt::ok!(type_.header_size());
                                    t.p()
                                },
                                Ptr::new(rt::literal(b" to \0")),
                                size.p(),
                                Ptr::new(rt::literal(b", but spans \0")),
                                last_offset.p(),
                                Ptr::new(rt::literal(b" to \0")),
                                {
                                    t_2 = last_offset.wrapping_add(last_size);
                                    t_2.p()
                                },
                            );
                            t_3.live()
                        })
                        .position(type_.get_position());
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn verify_field(&self, class_name: Ptr<string>, field: Ptr<Field>, record: Ptr<JsonObject>) {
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
            add_string(
                context.p(),
                {
                    add_string_string_copy(
                        t_5.p(),
                        {
                            add_string(
                                t_2.p(),
                                {
                                    add_string_string_copy(
                                        t_3.p(),
                                        {
                                            add_string_copy(t.p(), class_name, c".".p());
                                            t.live()
                                        },
                                        name,
                                    );
                                    t_3.live()
                                },
                                c" (member ".p(),
                            );
                            t_2.live()
                        },
                        rt::ok!(require_string(
                            record,
                            {
                                *t_4.p().m() = string::with_value(c"cpp_name".p(), rt::zeroed!(allocator<i8>));
                                t_4.live()
                            },
                            name
                        )),
                    );
                    t_5.live()
                },
                c")".p(),
            );
        }
        let _context = rt::guard(context.p());
        if !eq(field.name_and_type.name.p(), name) {
            {
                rt::temp!(t, MessageBuilder);
                ({
                    error_i8_2::<Ptr<string>, Ptr<string>, 7, _, 19, _, 6>(
                        t.p(),
                        Ptr::new(rt::literal(b"field \0")),
                        context.p(),
                        Ptr::new(rt::literal(b": Torque declares \0")),
                        field.name_and_type.name.p(),
                        Ptr::new(rt::literal(b" here\0")),
                    );
                    t.live()
                })
                .position(field.pos);
            }
            return;
        }
        if field.index.base.has_value_2() && !field.index_is_constant {
            {
                rt::temp!(t, MessageBuilder);
                ({
                    error::<Ptr<string>, 7, _, 52>(
                        t.p(),
                        Ptr::new(rt::literal(b"field \0")),
                        context.p(),
                        Ptr::new(rt::literal(b": indexed in Torque but a fixed-offset field in C++\0")),
                    );
                    t.live()
                })
                .position(field.pos);
            }
            return;
        }
        let mut offset: usize = rt::ok!(require_size(
            record,
            Ptr::to(&mut rt::scoped(string::with_value(c"offset".p(), rt::zeroed!(allocator<i8>))).0),
            context.p()
        ));
        if !field.offset.has_value() || *field.offset.deref() != offset {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, MessageBuilder);
                ({
                    error_3::<Ptr<usize>, string, 7, 13, _, 10, string, 11>(
                        t_2.p(),
                        Ptr::new(rt::literal(b"field \0")),
                        context.p(),
                        Ptr::new(rt::literal(b": offset is \0")),
                        offset.p(),
                        Ptr::new(rt::literal(b" in C++, \0")),
                        {
                            if field.offset.has_value() {
                                to_string_usize(t.p().raw(), *field.offset.deref());
                            } else {
                                *t.p().m() = string::with_value(c"dynamic".p(), rt::zeroed!(allocator<i8>));
                            }
                            t.live()
                        },
                        Ptr::new(rt::literal(b" in Torque\0")),
                    );
                    t_2.live()
                })
                .position(field.pos);
            }
        }
        let mut size: usize = rt::ok!(require_size(
            record,
            Ptr::to(&mut rt::scoped(string::with_value(c"size".p(), rt::zeroed!(allocator<i8>))).0),
            context.p()
        ));
        let mut extent: usize = 1;
        if !lookup(
            record,
            Ptr::to(&mut rt::scoped(string::with_value(c"array_extent".p(), rt::zeroed!(allocator<i8>))).0),
        )
        .is_null()
        {
            extent = rt::ok!(require_size(
                record,
                Ptr::to(&mut rt::scoped(string::with_value(c"array_extent".p(), rt::zeroed!(allocator<i8>))).0),
                context.p()
            ));
            if !field.index.base.has_value_2() || !field.index_is_constant {
                {
                    rt::temp!(t, MessageBuilder);
                    ({
                        error_i8_4::<7, 6, _, 33>(
                            t.p(),
                            Ptr::new(rt::literal(b"field \0")),
                            context.p(),
                            Ptr::new(rt::literal(b": a [\0")),
                            extent.p(),
                            Ptr::new(rt::literal(b"] array in C++ but not in Torque\0")),
                        );
                        t.live()
                    })
                    .position(field.pos);
                }
            } else {
                let torque_extent: optional_2<usize> = constant_index_extent(field);
                if torque_extent.has_value() && *torque_extent.deref_mut() != extent {
                    // Torque does not expose the value of a named constant in this AST.
                    {
                        rt::temp!(t, MessageBuilder);
                        ({
                            error_3::<Ptr<usize>, Ptr<usize>, 7, 6, _, 18, usize, 12>(
                                t.p(),
                                Ptr::new(rt::literal(b"field \0")),
                                context.p(),
                                Ptr::new(rt::literal(b": a [\0")),
                                extent.p(),
                                Ptr::new(rt::literal(b"] array in C++, [\0")),
                                torque_extent.deref_mut(),
                                Ptr::new(rt::literal(b"] in Torque\0")),
                            );
                            t.live()
                        })
                        .position(field.pos);
                    }
                }
            }
        } else if field.index.base.has_value_2() {
            {
                rt::temp!(t, MessageBuilder);
                ({
                    error::<Ptr<string>, 7, _, 38>(
                        t.p(),
                        Ptr::new(rt::literal(b"field \0")),
                        context.p(),
                        Ptr::new(rt::literal(b": indexed in Torque but scalar in C++\0")),
                    );
                    t.live()
                })
                .position(field.pos);
            }
        }
        let element_size: usize = {
            rt::temp!(t, TupleUsizeString);
            *get({
                rt::ok!(field.get_field_size_information(t.p()));
                t.live()
            })
        };
        if element_size.wrapping_mul(extent) != size {
            {
                let mut t = rt::room!(usize);
                rt::temp!(t_2, MessageBuilder);
                ({
                    error_3::<Ptr<usize>, usize, 7, 3, _, 18, usize, 11>(
                        t_2.p(),
                        Ptr::new(rt::literal(b"field \0")),
                        context.p(),
                        Ptr::new(rt::literal(b": \0")),
                        size.p(),
                        Ptr::new(rt::literal(b" byte(s) in C++, \0")),
                        {
                            t = element_size.wrapping_mul(extent);
                            t.p()
                        },
                        Ptr::new(rt::literal(b" in Torque\0")),
                    );
                    t_2.live()
                })
                .position(field.pos);
            }
        }
        rt::ok!(self.verify_category(
            context.p(),
            field,
            record,
            Ptr::to(&mut rt::scoped(string::with_value(c"storage".p(), rt::zeroed!(allocator<i8>))).0)
        ));
        rt::ok!(self.verify_bit_fields(context.p(), field, record));
        rt::ok!(self.verify_flags(context.p(), field, record));
    }

    /// Check the individual bit fields, not just the member holding them. The
    /// @cppScope asserts already compare the .tq declaration against the
    /// C++ BitField aliases, but nothing else checks that the layout JSON agrees
    /// with both.
    #[inline]
    pub unsafe fn verify_bit_fields(&self, context: Ptr<string>, field: Ptr<Field>, record: Ptr<JsonObject>) {
        let storage: Ptr<JsonValue> =
            lookup(record, Ptr::to(&mut rt::scoped(string::with_value(c"storage".p(), rt::zeroed!(allocator<i8>))).0));
        if storage.is_null() || !storage.is_object() {
            return;
        }
        let s: Ptr<JsonObject> = storage.to_object();
        let kind: Ptr<JsonValue> =
            lookup(s, Ptr::to(&mut rt::scoped(string::with_value(c"kind".p(), rt::zeroed!(allocator<i8>))).0));
        if kind.is_null() || !kind.is_string() || !is_bit_field_kind(kind.to_string()) {
            return;
        }
        let smi: bool = eq_str(kind.to_string(), c"smi_bitfield".p());
        // Groups stored as Smis have type SmiTagged<Struct> in Torque.
        let mut struct_type = field.name_and_type.type_;
        if smi {
            let unwrapped: optional_2<Ptr<Type>> =
                Type::match_unary_generic(struct_type, rt::ok!(TypeOracle::get_smi_tagged_generic()));
            struct_type = unwrapped.value_or_ptrrtcvoid(Ptr::to(&mut Ptr::null()));
        }
        let type_: Ptr<BitFieldStructType> = BitFieldStructType::dynamic_cast(struct_type.cast());
        if type_.is_null() {
            {
                let mut t = rt::room!(Ptr<i8>);
                rt::temp!(t_2, string);
                rt::temp!(t_3, MessageBuilder);
                ({
                    error_3::<Ptr<i8>, string, 7, 21, Ptr<i8>, 9, string, 11>(
                        t_3.p(),
                        Ptr::new(rt::literal(b"field \0")),
                        context,
                        Ptr::new(rt::literal(b": a bit field group \0")),
                        {
                            t = if smi { c"in a Smi ".p() } else { Ptr::new(rt::EMPTY.as_ptr()) };
                            t.p()
                        },
                        Ptr::new(rt::literal(b"in C++, \0")),
                        {
                            rt::ok!(field.name_and_type.type_.to_string(t_2.p()));
                            t_2.live()
                        },
                        Ptr::new(rt::literal(b" in Torque\0")),
                    );
                    t_3.live()
                })
                .position(field.pos);
            }
            return;
        }
        rt::local!(struct_name, string);
        rt::ok!(torque_bit_field_struct_name(struct_name, s, context));
        let _struct_name = rt::guard(struct_name);
        if !eq(type_.name(), struct_name) {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, MessageBuilder);
                ({
                    error_with_6_args::<Ptr<string>, Ptr<string>, [i8; 7], _, [i8; 30], string, [i8; 15], string>(
                        t_2.p(),
                        Ptr::new(rt::literal(b"field \0")),
                        context,
                        Ptr::new(rt::literal(b": the C++ bit field group is \0")),
                        rt::ok!(require_string(
                            s,
                            {
                                *t.p().m() = string::with_value(c"name".p(), rt::zeroed!(allocator<i8>));
                                t.live()
                            },
                            context
                        )),
                        Ptr::new(rt::literal(b", Torque uses \0")),
                        type_.name(),
                    );
                    t_2.live()
                })
                .position(field.pos);
            }
            return;
        }
        let bits: Ptr<JsonValue> = rt::ok!(require(
            s,
            Ptr::to(&mut rt::scoped(string::with_value(c"bits".p(), rt::zeroed!(allocator<i8>))).0),
            context
        ));
        if !bits.is_array() {
            {
                report_error::<Ptr<string>, 14, _, 25>(
                    Ptr::new(rt::literal(b"layout JSON: \0")),
                    context,
                    Ptr::new(rt::literal(b": \"bits\" is not an array\0")),
                );
                return rt::nothing();
            };
        }
        let torque_bits: Ptr<vector<BitField, allocator<BitField>>> = type_.fields();
        if bits.to_array().size() != torque_bits.size() {
            {
                let mut t = rt::room!(usize);
                let mut t_2 = rt::room!(usize);
                rt::temp!(t_3, MessageBuilder);
                ({
                    error_with_6_args::<usize, usize, [i8; 7], _, [i8; 16], usize, [i8; 27], usize>(
                        t_3.p(),
                        Ptr::new(rt::literal(b"field \0")),
                        context,
                        Ptr::new(rt::literal(b": C++ declares \0")),
                        {
                            t = bits.to_array().size();
                            t.p()
                        },
                        Ptr::new(rt::literal(b" bit field(s), Torque has \0")),
                        {
                            t_2 = torque_bits.size();
                            t_2.p()
                        },
                    );
                    t_3.live()
                })
                .position(type_.get_position());
            }
            return;
        }
        let mut i: usize = 0;
        while i < torque_bits.size() {
            'next: {
                let bit: Ptr<JsonValue> = bits.to_array().index(i);
                if !bit.is_object() {
                    {
                        report_error::<Ptr<string>, 14, _, 29>(
                            Ptr::new(rt::literal(b"layout JSON: \0")),
                            context,
                            Ptr::new(rt::literal(b": bit field is not an object\0")),
                        );
                        return rt::nothing();
                    };
                }
                let b: Ptr<JsonObject> = bit.to_object();
                let mut num_bits: usize = rt::ok!(require_size(
                    b,
                    Ptr::to(&mut rt::scoped(string::with_value(c"num_bits".p(), rt::zeroed!(allocator<i8>))).0),
                    context
                ));
                rt::local!(name, string);
                rt::ok!(torque_bit_field_name(
                    name,
                    rt::ok!(require_string(
                        b,
                        Ptr::to(&mut rt::scoped(string::with_value(c"cpp_name".p(), rt::zeroed!(allocator<i8>))).0),
                        context
                    )),
                    num_bits,
                    context
                ));
                let _name = rt::guard(name);
                let torque_bit: Ptr<BitField> = torque_bits.index(i);
                if !eq(torque_bit.name_and_type.name.p(), name) {
                    {
                        rt::temp!(t, MessageBuilder);
                        ({
                            error_with_8_args::<[i8; 7], _, [i8; 17], _, [i8; 5], _, [i8; 19], _>(
                                t.p(),
                                Ptr::new(rt::literal(b"field \0")),
                                context,
                                Ptr::new(rt::literal(b": C++ bit field \0")),
                                i.p(),
                                Ptr::new(rt::literal(b" is \0")),
                                name,
                                Ptr::new(rt::literal(b", Torque declares \0")),
                                torque_bit.name_and_type.name.p(),
                            );
                            t.live()
                        })
                        .position(torque_bit.pos);
                    }
                    break 'next;
                }
                let mut offset: usize = rt::ok!(require_size(
                    b,
                    Ptr::to(&mut rt::scoped(string::with_value(c"offset".p(), rt::zeroed!(allocator<i8>))).0),
                    context
                ));
                if torque_bit.offset as usize != offset || torque_bit.num_bits as usize != num_bits {
                    {
                        rt::temp!(t, MessageBuilder);
                        ({
                            error_usize_string(
                                t.p(),
                                Ptr::new(rt::literal(b"bit field \0")),
                                context,
                                Ptr::new(rt::literal(b".\0")),
                                name,
                                Ptr::new(rt::literal(b": \0")),
                                num_bits.p(),
                                Ptr::new(rt::literal(b" bit(s) at \0")),
                                offset.p(),
                                Ptr::new(rt::literal(b" in C++, \0")),
                                torque_bit.num_bits.p(),
                                Ptr::new(rt::literal(b" at \0")),
                                torque_bit.offset.p(),
                                Ptr::new(rt::literal(b" in Torque\0")),
                            );
                            t.live()
                        })
                        .position(torque_bit.pos);
                    }
                }
            }
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn verify_tail(
        &self,
        class_name: Ptr<string>,
        field: Ptr<Field>,
        class_record: Ptr<JsonObject>,
        record: Ptr<JsonObject>,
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
            add_string(
                context.p(),
                {
                    add_string_string_copy(
                        t_5.p(),
                        {
                            add_string(
                                t_2.p(),
                                {
                                    add_string_string_copy(
                                        t_3.p(),
                                        {
                                            add_string_copy(t.p(), class_name, c".".p());
                                            t.live()
                                        },
                                        name,
                                    );
                                    t_3.live()
                                },
                                c" (member ".p(),
                            );
                            t_2.live()
                        },
                        rt::ok!(require_string(
                            record,
                            {
                                *t_4.p().m() = string::with_value(c"cpp_name".p(), rt::zeroed!(allocator<i8>));
                                t_4.live()
                            },
                            name
                        )),
                    );
                    t_5.live()
                },
                c")".p(),
            );
        }
        let _context = rt::guard(context.p());
        if !eq(field.name_and_type.name.p(), name) {
            {
                rt::temp!(t, MessageBuilder);
                ({
                    error_i8_2::<Ptr<string>, Ptr<string>, 6, _, 19, _, 6>(
                        t.p(),
                        Ptr::new(rt::literal(b"tail \0")),
                        context.p(),
                        Ptr::new(rt::literal(b": Torque declares \0")),
                        field.name_and_type.name.p(),
                        Ptr::new(rt::literal(b" here\0")),
                    );
                    t.live()
                })
                .position(field.pos);
            }
            return;
        }
        if !field.index.base.has_value_2() || field.index_is_constant {
            {
                rt::temp!(t, MessageBuilder);
                ({
                    error::<Ptr<string>, 6, _, 60>(
                        t.p(),
                        Ptr::new(rt::literal(b"tail \0")),
                        context.p(),
                        Ptr::new(rt::literal(b": a flexible tail in C++ but not an indexed field in Torque\0")),
                    );
                    t.live()
                })
                .position(field.pos);
            }
            return;
        }
        let mut offset: usize = rt::ok!(require_size(
            record,
            Ptr::to(&mut rt::scoped(string::with_value(c"offset".p(), rt::zeroed!(allocator<i8>))).0),
            context.p()
        ));
        if !field.offset.has_value() || *field.offset.deref() != offset {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, MessageBuilder);
                ({
                    error_3::<Ptr<usize>, string, 6, 13, _, 10, string, 11>(
                        t_2.p(),
                        Ptr::new(rt::literal(b"tail \0")),
                        context.p(),
                        Ptr::new(rt::literal(b": starts at \0")),
                        offset.p(),
                        Ptr::new(rt::literal(b" in C++, \0")),
                        {
                            if field.offset.has_value() {
                                to_string_usize(t.p().raw(), *field.offset.deref());
                            } else {
                                *t.p().m() = string::with_value(c"dynamic offset".p(), rt::zeroed!(allocator<i8>));
                            }
                            t.live()
                        },
                        Ptr::new(rt::literal(b" in Torque\0")),
                    );
                    t_2.live()
                })
                .position(field.pos);
            }
        }
        let mut element_size: usize = rt::ok!(require_size(
            record,
            Ptr::to(&mut rt::scoped(string::with_value(c"element_size".p(), rt::zeroed!(allocator<i8>))).0),
            context.p()
        ));
        let mut torque_element_size: usize = {
            rt::temp!(t, TupleUsizeString);
            *get({
                rt::ok!(field.get_field_size_information(t.p()));
                t.live()
            })
        };
        if torque_element_size != element_size {
            {
                rt::temp!(t, MessageBuilder);
                ({
                    error_3::<Ptr<usize>, Ptr<usize>, 6, 19, _, 10, _, 11>(
                        t.p(),
                        Ptr::new(rt::literal(b"tail \0")),
                        context.p(),
                        Ptr::new(rt::literal(b": element size is \0")),
                        element_size.p(),
                        Ptr::new(rt::literal(b" in C++, \0")),
                        torque_element_size.p(),
                        Ptr::new(rt::literal(b" in Torque\0")),
                    );
                    t.live()
                })
                .position(field.pos);
            }
        }
        let length: Ptr<string> = rt::ok!(annotation_argument(
            class_record,
            crate::lib::string_view::string_view::of(c"V8_TQ_TAIL_LENGTH"),
            context.p()
        ));
        // Parsed nodes and parse errors take the Torque field's position.
        rt::local!(position_scope, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
        position_scope.construct(field.pos.p());
        let _position_scope = rt::guard(position_scope);
        rt::local!(expected_key, string);
        rt::ok!(expression_key(expected_key, rt::ok!(parse_torque_expression(length))));
        let _expected_key = rt::guard(expected_key);
        rt::local!(torque_key, string);
        rt::ok!(expression_key(torque_key, field.index.arrow().expr));
        let _torque_key = rt::guard(torque_key);
        if !eq(torque_key, expected_key) {
            {
                rt::temp!(t, MessageBuilder);
                ({
                    error_i8_2::<Ptr<string>, Ptr<string>, 6, _, 14, _, 54>(
                        t.p(),
                        Ptr::new(rt::literal(b"tail \0")),
                        context.p(),
                        Ptr::new(rt::literal(b": indexed by \0")),
                        length,
                        Ptr::new(rt::literal(b" in C++, but Torque uses a different index expression\0")),
                    );
                    t.live()
                })
                .position(field.pos);
            }
        }
        rt::ok!(self.verify_category(
            context.p(),
            field,
            record,
            Ptr::to(&mut rt::scoped(string::with_value(c"element_storage".p(), rt::zeroed!(allocator<i8>))).0)
        ));
    }

    #[inline]
    pub unsafe fn verify_category(
        &self,
        context: Ptr<string>,
        field: Ptr<Field>,
        record: Ptr<JsonObject>,
        key: Ptr<string>,
    ) {
        let storage_value: Ptr<JsonValue> = rt::ok!(require(record, key, context));
        if !storage_value.is_object() {
            {
                report_error_i8::<Ptr<string>, Ptr<string>, 14, _, 4, _, 19>(
                    Ptr::new(rt::literal(b"layout JSON: \0")),
                    context,
                    Ptr::new(rt::literal(b": \"\0")),
                    key,
                    Ptr::new(rt::literal(b"\" is not an object\0")),
                );
                return rt::nothing();
            };
        }
        let storage: Ptr<JsonObject> = storage_value.to_object();
        let kind: Ptr<string> = rt::ok!(require_string(
            storage,
            Ptr::to(&mut rt::scoped(string::with_value(c"kind".p(), rt::zeroed!(allocator<i8>))).0),
            context
        ));
        let expected: optional_2<StorageCategory> = category_of_storage_kind(kind);
        if !expected.has_value() {
            {
                report_error_i8::<Ptr<string>, Ptr<string>, 14, _, 25, _, 2>(
                    Ptr::new(rt::literal(b"layout JSON: \0")),
                    context,
                    Ptr::new(rt::literal(b": unknown storage kind \"\0")),
                    kind,
                    Ptr::new(rt::literal(b"\"\0")),
                );
                return rt::nothing();
            };
        }
        let actual: StorageCategory = rt::ok!(category_of_torque_type(field.name_and_type.type_));
        if actual != *expected.deref_mut() {
            {
                let mut t = rt::room!(crate::lib::string_view::string_view);
                let mut t_2 = rt::room!(crate::lib::string_view::string_view);
                rt::temp!(t_3, MessageBuilder);
                ({
                    rt::ok!(error_type_2(
                        t_3.p(),
                        Ptr::new(rt::literal(b"field \0")),
                        context,
                        Ptr::new(rt::literal(b": \0")),
                        {
                            t = category_name(*expected.deref_mut());
                            t.p()
                        },
                        Ptr::new(rt::literal(b" storage in C++, but the Torque type \0")),
                        field.name_and_type.type_,
                        Ptr::new(rt::literal(b" is \0")),
                        {
                            t_2 = category_name(actual);
                            t_2.p()
                        }
                    ));
                    t_3.live()
                })
                .position(field.pos);
            }
        }
    }

    #[inline]
    pub unsafe fn verify_flags(&self, context: Ptr<string>, field: Ptr<Field>, record: Ptr<JsonObject>) {
        let is_const: bool =
            rt::ok!(has_annotation(record, crate::lib::string_view::string_view::of(c"V8_TQ_CONST"), context));
        if field.const_qualified != is_const {
            {
                let mut t = rt::room!(Ptr<i8>);
                let mut t_2 = rt::room!(Ptr<i8>);
                rt::temp!(t_3, MessageBuilder);
                ({
                    error_3::<Ptr<i8>, Ptr<i8>, 7, 3, Ptr<i8>, 10, Ptr<i8>, 11>(
                        t_3.p(),
                        Ptr::new(rt::literal(b"field \0")),
                        context,
                        Ptr::new(rt::literal(b": \0")),
                        {
                            t = if is_const { c"const".p() } else { c"not const".p() };
                            t.p()
                        },
                        Ptr::new(rt::literal(b" in C++, \0")),
                        {
                            t_2 = if field.const_qualified { c"const".p() } else { c"not const".p() };
                            t_2.p()
                        },
                        Ptr::new(rt::literal(b" in Torque\0")),
                    );
                    t_3.live()
                })
                .position(field.pos);
            }
        }
        let synchronization: FieldSynchronization = rt::ok!(read_synchronization(record, context));
        if field.synchronization != synchronization {
            {
                let mut t = rt::room!(crate::lib::string_view::string_view);
                let mut t_2 = rt::room!(crate::lib::string_view::string_view);
                rt::temp!(t_3, MessageBuilder);
                ({
                    error_3::<
                        crate::lib::string_view::string_view,
                        crate::lib::string_view::string_view,
                        7,
                        22,
                        crate::lib::string_view::string_view,
                        10,
                        crate::lib::string_view::string_view,
                        11,
                    >(
                        t_3.p(),
                        Ptr::new(rt::literal(b"field \0")),
                        context,
                        Ptr::new(rt::literal(b": synchronization is \0")),
                        {
                            t = synchronization_name(synchronization);
                            t.p()
                        },
                        Ptr::new(rt::literal(b" in C++, \0")),
                        {
                            t_2 = synchronization_name(field.synchronization);
                            t_2.p()
                        },
                        Ptr::new(rt::literal(b" in Torque\0")),
                    );
                    t_3.live()
                })
                .position(field.pos);
            }
        }
        let mut custom_weak: bool =
            rt::ok!(has_annotation(record, crate::lib::string_view::string_view::of(c"V8_TQ_CUSTOM_WEAK"), context));
        if field.custom_weak_marking != custom_weak {
            {
                rt::temp!(t, MessageBuilder);
                ({
                    error_3::<Ptr<bool>, Ptr<bool>, 7, 43, _, 15, _, 2>(
                        t.p(),
                        Ptr::new(rt::literal(b"field \0")),
                        context,
                        Ptr::new(rt::literal(b": @customWeakMarking differs between C++ (\0")),
                        custom_weak.p(),
                        Ptr::new(rt::literal(b") and Torque (\0")),
                        field.custom_weak_marking.p(),
                        Ptr::new(rt::literal(b")\0")),
                    );
                    t.live()
                })
                .position(field.pos);
            }
        }
    }
}

impl rt::Destroy for LayoutVerifier {
    #[inline(always)]
    unsafe fn destroy(this: *mut LayoutVerifier) { LayoutVerifier::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LayoutImporter {
    pub records_by_cpp_name: MapJsonObject,
    pub records_by_torque_name: MapJsonObject,
    pub positions: MapStringMapSourcePosition,
    /// Bitfield structs declared in .tq or imported from JSON, indexed by name.
    pub bit_field_structs: MapBitFieldStructDeclaration,
    pub new_bit_field_structs: vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>,
    pub source_ids: MapSourceId,
}

impl LayoutImporter {
    #[inline]
    pub unsafe fn construct(&self) {
        self.records_by_cpp_name.construct();
        self.records_by_torque_name.construct();
        self.positions.construct();
        self.bit_field_structs.construct();
        self.m().new_bit_field_structs = vector::<Ptr<Declaration>, allocator<Ptr<Declaration>>>::new();
        self.source_ids.construct();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.source_ids.destroy_2();
        self.new_bit_field_structs.destroy_3();
        self.bit_field_structs.destroy_2();
        self.positions.destroy_2();
        self.records_by_torque_name.destroy_2();
        self.records_by_cpp_name.destroy_2();
    }

    #[inline]
    pub unsafe fn run(&self, layout_json_path: Ptr<string>, positions_path: Ptr<string>) {
        rt::local!(document, JsonValue);
        rt::ok!(load_layout_document(document, layout_json_path));
        let _document = rt::guard(document);
        rt::ok!(verify_config(document, layout_json_path));
        rt::local!(records, RecordIndexes);
        rt::ok!(index_records(records, document));
        let _records = rt::guard(records);
        self.records_by_cpp_name.assign_move::<()>(records.by_cpp_name.p());
        self.records_by_torque_name.assign_move::<()>(records.by_torque_name.p());
        if !positions_path.empty() {
            rt::ok!(self.load_positions(positions_path));
        }
        self.collect_bit_field_structs(ContextualVariable::<CurrentAst, Ast>::get().declarations());
        rt::ok!(self.import(ContextualVariable::<CurrentAst, Ast>::get().declarations()));
        // Appended after the walk: import() iterates the same declaration vector.
        let declarations: Ptr<vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>> =
            ContextualVariable::<CurrentAst, Ast>::get().declarations();
        declarations.insert_copy_with_last_declaration(
            __wrap_iter::from_ptr(declarations.end_mut()),
            self.new_bit_field_structs.begin_mut(),
            self.new_bit_field_structs.end_mut(),
        );
        self.new_bit_field_structs.clear();
    }

    /// Collect existing bitfield structs before importing the JSON declarations.
    /// Keep the .tq declarations for builds with v8_use_metagen_layouts=false;
    /// when importing, check that they match the JSON before replacing them.
    #[inline]
    pub unsafe fn collect_bit_field_structs(
        &self,
        declarations: Ptr<vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>>,
    ) {
        for declaration in rt::values(declarations.begin().__i, declarations.end().__i) {
            let ns: Ptr<NamespaceDeclaration> = NamespaceDeclaration::dynamic_cast(declaration.cast());
            if !ns.is_null() {
                self.collect_bit_field_structs(ns.declarations.p());
                continue;
            }
            let mut decl: Ptr<BitFieldStructDeclaration> = BitFieldStructDeclaration::dynamic_cast(declaration.cast());
            if !decl.is_null() {
                self.bit_field_structs.emplace_2::<Ptr<Ptr<BitFieldStructDeclaration>>>(decl.name.value.p(), decl.p());
            }
        }
    }

    #[inline]
    pub unsafe fn import_bit_field_structs(
        &self,
        record: Ptr<JsonObject>,
        cpp_name: Ptr<string>,
        fallback: SourcePosition,
    ) {
        let fields: Ptr<JsonValue> =
            lookup(record, Ptr::to(&mut rt::scoped(string::with_value(c"fields".p(), rt::zeroed!(allocator<i8>))).0));
        if fields.is_null() || !fields.is_array() {
            return;
        }
        let range: Ptr<JsonArray> = fields.to_array();
        for field in rt::each(range.begin().__i, range.end().__i) {
            if !field.is_object() {
                continue;
            }
            let storage: Ptr<JsonValue> = lookup(
                field.to_object(),
                Ptr::to(&mut rt::scoped(string::with_value(c"storage".p(), rt::zeroed!(allocator<i8>))).0),
            );
            if storage.is_null() || !storage.is_object() {
                continue;
            }
            let s: Ptr<JsonObject> = storage.to_object();
            let kind: Ptr<JsonValue> =
                lookup(s, Ptr::to(&mut rt::scoped(string::with_value(c"kind".p(), rt::zeroed!(allocator<i8>))).0));
            if kind.is_null() || !kind.is_string() || !is_bit_field_kind(kind.to_string()) {
                continue;
            }
            rt::local!(name, string);
            rt::ok!(torque_bit_field_struct_name(name, s, cpp_name));
            let _name = rt::guard(name);
            let mut position: SourcePosition = self.member_position(
                cpp_name,
                rt::ok!(require_string(
                    field.to_object(),
                    Ptr::to(&mut rt::scoped(string::with_value(c"cpp_name".p(), rt::zeroed!(allocator<i8>))).0),
                    cpp_name
                )),
                fallback,
            );
            let it: MapIteratorBitFieldStructDeclaration = self.bit_field_structs.find_mut_string(name);
            if map::eq(it, self.bit_field_structs.end_mut()) {
                rt::local!(position_scope, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
                position_scope.construct(position.p());
                let _position_scope = rt::guard(position_scope);
                let mut decl: Ptr<BitFieldStructDeclaration> = {
                    rt::temp!(t, string);
                    rt::temp!(t_2, vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>);
                    rt::temp!(t_3, OptionalStringBasicString);
                    make_node::<
                        BitFieldStructDeclaration,
                        Ptr<Identifier>,
                        Ptr<TypeExpression>,
                        vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>,
                        OptionalStringBasicString,
                        Ptr<vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>>,
                        Ptr<OptionalStringBasicString>,
                    >(
                        make_node_identifier_string({
                            *t.p().m() = string::new_copy(name);
                            t.live()
                        }),
                        rt::ok!(self.bit_field_parent(cpp_name, s)),
                        {
                            rt::ok!(self.bit_field_entries(t_2.p(), cpp_name, s, Ptr::null()));
                            t_2.live()
                        },
                        {
                            *t_3.p().m() = OptionalStringBasicString::new();
                            t_3.live()
                        },
                    )
                };
                self.bit_field_structs.emplace_2::<Ptr<Ptr<BitFieldStructDeclaration>>>(name, decl.p());
                self.new_bit_field_structs.push_back_move_4(decl.cast());
                continue;
            }
            // Declared in .tq, or already imported for another member: build at
            // the C++ position for diagnostics and compare, then rebuild at the
            // Torque position and replace the declaration.
            let mut decl = it.arrow().second;
            rt::scoped!(vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>, entries = vector::<BitFieldDeclaration, allocator<BitFieldDeclaration>>::new());
            let parent: Ptr<TypeExpression>;
            {
                rt::local!(position_scope, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
                position_scope.construct(position.p());
                let _position_scope = rt::guard(position_scope);
                parent = rt::ok!(self.bit_field_parent(cpp_name, s));
                {
                    rt::temp!(t, vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>);
                    entries.assign_move_move_2({
                        rt::ok!(self.bit_field_entries(t.p(), cpp_name, s, Ptr::null()));
                        t.live()
                    });
                }
            }
            if !rt::ok!(self.bit_field_structs_equivalent(decl, parent, entries.p())) {
                continue;
            }
            rt::scoped!(vector<SourcePosition, allocator<SourcePosition>>, torque_positions = vector::<SourcePosition, allocator<SourcePosition>>::new());
            for f in rt::each(decl.fields.begin_mut().__i, decl.fields.end_mut().__i) {
                torque_positions.push_back_copy_5(f.name_and_type.name.pos.p());
            }
            rt::local!(position_scope, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
            position_scope.construct(decl.pos.p());
            let _position_scope = rt::guard(position_scope);
            decl.m().parent = rt::ok!(self.bit_field_parent(cpp_name, s));
            {
                rt::temp!(t, vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>);
                decl.fields.assign_move_move_2({
                    rt::ok!(self.bit_field_entries(t.p(), cpp_name, s, torque_positions.p()));
                    t.live()
                });
            }
        }
    }

    #[inline]
    pub unsafe fn bit_field_structs_equivalent(
        &self,
        decl: Ptr<BitFieldStructDeclaration>,
        parent: Ptr<TypeExpression>,
        built: Ptr<vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>>,
    ) -> bool {
        rt::local!(position_scope, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
        position_scope.construct(decl.pos.p());
        let _position_scope = rt::guard(position_scope);
        let name = decl.name.value.p();
        if {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            !eq(
                {
                    rt::ok!(type_expression_key(t.p(), decl.parent));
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
                ({
                    error_with_6_args::<string, string, [i8; 17], _, [i8; 15], string, [i8; 7], string>(
                        t_3.p(),
                        Ptr::new(rt::literal(b"bitfield struct \0")),
                        name,
                        Ptr::new(rt::literal(b": .tq extends \0")),
                        {
                            rt::ok!(type_expression_key(t.p(), decl.parent));
                            t.live()
                        },
                        Ptr::new(rt::literal(b", C++ \0")),
                        {
                            rt::ok!(type_expression_key(t_2.p(), parent));
                            t_2.live()
                        },
                    );
                    t_3.live()
                })
                .position(decl.pos);
            }
            return false;
        }
        if decl.fields.size() != built.size() {
            {
                let mut t = rt::room!(usize);
                let mut t_2 = rt::room!(usize);
                rt::temp!(t_3, MessageBuilder);
                ({
                    error_with_6_args::<usize, usize, [i8; 17], _, [i8; 16], usize, [i8; 16], usize>(
                        t_3.p(),
                        Ptr::new(rt::literal(b"bitfield struct \0")),
                        name,
                        Ptr::new(rt::literal(b": .tq declares \0")),
                        {
                            t = decl.fields.size();
                            t.p()
                        },
                        Ptr::new(rt::literal(b" field(s), C++ \0")),
                        {
                            t_2 = built.size();
                            t_2.p()
                        },
                    );
                    t_3.live()
                })
                .position(decl.pos);
            }
            return false;
        }
        let mut equivalent = true;
        let mut offset: isize = 0;
        let mut i: usize = 0;
        while i < built.size() {
            {
                offset = if decl.fields.index(i).offset.to_bool() {
                    *decl.fields.index(i).offset.deref() as isize
                } else {
                    offset
                };
                let mut a = rt::room!(string);
                rt::ok!(Self::bit_field_key(a.p(), decl.fields.index(i), offset));
                let _a = rt::guard(a.p());
                let mut b = rt::room!(string);
                rt::ok!(Self::bit_field_key(b.p(), built.index(i), *built.index(i).offset.deref() as isize));
                let _b = rt::guard(b.p());
                offset = offset.wrapping_add(decl.fields.index(i).num_bits as isize);
                if !eq(a.p(), b.p()) {
                    {
                        rt::temp!(t, MessageBuilder);
                        ({
                            error_3::<Ptr<string>, Ptr<string>, 17, 14, _, 27, _, 2>(
                                t.p(),
                                Ptr::new(rt::literal(b"bitfield struct \0")),
                                name,
                                Ptr::new(rt::literal(b": .tq field \"\0")),
                                a.p(),
                                Ptr::new(rt::literal(b"\" differs from C++ field \"\0")),
                                b.p(),
                                Ptr::new(rt::literal(b"\"\0")),
                            );
                            t.live()
                        })
                        .position(decl.fields.index(i).name_and_type.name.pos);
                    }
                    equivalent = false;
                }
            }
            i += 1;
        }
        equivalent
    }

    #[inline]
    pub unsafe fn bit_field_key(ret: Ptr<string>, field: Ptr<BitFieldDeclaration>, offset: isize) {
        {
            rt::temp!(t, string);
            rt::temp!(t_5, string);
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_6, string);
            rt::temp!(t_2, string);
            rt::temp!(t_7, string);
            rt::temp!(t_8, string);
            add_string_string(
                ret,
                {
                    add_string(
                        t_7.p(),
                        {
                            add_string_string(
                                t_2.p(),
                                {
                                    add_string(
                                        t_3.p(),
                                        {
                                            add_string_string(
                                                t_4.p(),
                                                {
                                                    add_string_copy(
                                                        t.p(),
                                                        field.name_and_type.name.value.p(),
                                                        c": ".p(),
                                                    );
                                                    t.live()
                                                },
                                                {
                                                    rt::ok!(type_expression_key(t_5.p(), field.name_and_type.type_));
                                                    t_5.live()
                                                },
                                            );
                                            t_4.live()
                                        },
                                        c": ".p(),
                                    );
                                    t_3.live()
                                },
                                {
                                    to_string(t_6.p().raw(), field.num_bits);
                                    t_6.live()
                                },
                            );
                            t_2.live()
                        },
                        c" bit at ".p(),
                    );
                    t_7.live()
                },
                {
                    to_string_isize(t_8.p().raw(), offset);
                    t_8.live()
                },
            );
        }
    }

    /// Groups stored as Smis use uint31; other groups use their storage width.
    #[inline]
    pub unsafe fn bit_field_parent(&self, context: Ptr<string>, storage: Ptr<JsonObject>) -> Ptr<TypeExpression> {
        if eq_str(
            rt::ok!(require_string(
                storage,
                Ptr::to(&mut rt::scoped(string::with_value(c"kind".p(), rt::zeroed!(allocator<i8>))).0),
                context
            )),
            c"smi_bitfield".p(),
        ) {
            return self.named_type(
                Ptr::to(&mut rt::scoped(string::with_value(c"uint31".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::null(),
            );
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            self.named_type(
                {
                    add_str(t_3.p(), c"uint".p(), {
                        to_string_usize(
                            t_2.p().raw(),
                            rt::ok!(require_size(
                                storage,
                                {
                                    *t.p().m() = string::with_value(c"width".p(), rt::zeroed!(allocator<i8>));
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
                Ptr::null(),
            )
        }
    }

    /// Build the fields at the current position, or at `positions` (one per
    /// field) when replacing a .tq declaration.
    #[inline]
    pub unsafe fn bit_field_entries(
        &self,
        ret: Ptr<vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>>,
        context: Ptr<string>,
        storage: Ptr<JsonObject>,
        positions: Ptr<vector<SourcePosition, allocator<SourcePosition>>>,
    ) {
        let bits: Ptr<JsonValue> = rt::ok!(require(
            storage,
            Ptr::to(&mut rt::scoped(string::with_value(c"bits".p(), rt::zeroed!(allocator<i8>))).0),
            context
        ));
        if !bits.is_array() || bits.to_array().empty() {
            {
                report_error::<Ptr<string>, 14, _, 26>(
                    Ptr::new(rt::literal(b"layout JSON: \0")),
                    context,
                    Ptr::new(rt::literal(b": bitfield without fields\0")),
                );
                return rt::nothing();
            };
        }
        *ret.m() = vector::new();
        let _fields = rt::guard(ret);
        let range: Ptr<JsonArray> = bits.to_array();
        for bit in rt::each(range.begin().__i, range.end().__i) {
            if !bit.is_object() {
                {
                    report_error::<Ptr<string>, 14, _, 29>(
                        Ptr::new(rt::literal(b"layout JSON: \0")),
                        context,
                        Ptr::new(rt::literal(b": bit field is not an object\0")),
                    );
                    return rt::nothing();
                };
            }
            let b: Ptr<JsonObject> = bit.to_object();
            let cpp_name: Ptr<string> = rt::ok!(require_string(
                b,
                Ptr::to(&mut rt::scoped(string::with_value(c"cpp_name".p(), rt::zeroed!(allocator<i8>))).0),
                context
            ));
            let num_bits: usize = rt::ok!(require_size(
                b,
                Ptr::to(&mut rt::scoped(string::with_value(c"num_bits".p(), rt::zeroed!(allocator<i8>))).0),
                context
            ));
            let offset: usize = rt::ok!(require_size(
                b,
                Ptr::to(&mut rt::scoped(string::with_value(c"offset".p(), rt::zeroed!(allocator<i8>))).0),
                context
            ));
            if offset > 64 || num_bits > 64 {
                {
                    report_error::<Ptr<string>, 14, _, 28>(
                        Ptr::new(rt::literal(b"layout JSON: \0")),
                        context,
                        Ptr::new(rt::literal(b": bit field exceeds 64 bits\0")),
                    );
                    return rt::nothing();
                };
            }
            rt::local!(position_scope, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
            position_scope.construct(if !positions.is_null() {
                positions.at_2(ret.size())
            } else {
                ContextualVariable::<CurrentSourcePosition, SourcePosition>::get()
            });
            let _position_scope = rt::guard(position_scope);
            {
                rt::temp!(t, string);
                rt::temp!(t_4, string);
                rt::temp!(t_5, string);
                rt::temp!(t_3, string);
                rt::temp!(t_2, string);
                ret.push_back_move_3(Ptr::to(&mut BitFieldDeclaration {
                    name_and_type: NameAndTypeExpression {
                        name: make_node_identifier_string({
                            rt::ok!(torque_bit_field_name(t.p(), cpp_name, num_bits, context));
                            t.live()
                        }),
                        type_: self.named_type(
                            {
                                torque_type_name(t_2.p(), {
                                    torque_name_from_class_scoped_name(t_3.p(), {
                                        *t_5.p().m() = string::new_copy(rt::ok!(require_string(
                                            b,
                                            {
                                                *t_4.p().m() =
                                                    string::with_value(c"type".p(), rt::zeroed!(allocator<i8>));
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
                            Ptr::null(),
                        ),
                    },
                    num_bits: num_bits as i32,
                    offset: optional_2::from_value(offset as i32),
                }));
            }
        }
        core::mem::forget(_fields);
    }

    /// Fall back to the .tq declaration when the positions JSON has no entry.
    #[inline]
    pub unsafe fn load_positions(&self, path: Ptr<string>) {
        rt::local!(document_value, JsonValue);
        rt::ok!(load_layout_document(document_value, path));
        let _document_value = rt::guard(document_value);
        let classes: Ptr<JsonValue> = rt::ok!(require(
            document_value.to_object_mut(),
            Ptr::to(&mut rt::scoped(string::with_value(c"classes".p(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(&mut rt::scoped(string::with_value(c"positions".p(), rt::zeroed!(allocator<i8>))).0)
        ));
        if !classes.is_array() {
            {
                report_error_with_arg::<Ptr<[i8; 49]>, [i8; 49]>(Ptr::new(rt::literal(
                    b"layout JSON: positions \"classes\" is not an array\0",
                )));
                return rt::nothing();
            };
        }
        let range: Ptr<JsonArray> = classes.to_array();
        for entry in rt::each(range.begin().__i, range.end().__i) {
            if !entry.is_object() {
                {
                    report_error_with_arg::<Ptr<[i8; 46]>, [i8; 46]>(Ptr::new(rt::literal(
                        b"layout JSON: positions entry is not an object\0",
                    )));
                    return rt::nothing();
                };
            }
            let object: Ptr<JsonObject> = entry.to_object();
            let cpp_name: Ptr<string> = rt::ok!(require_string(
                object,
                Ptr::to(&mut rt::scoped(string::with_value(c"cpp_name".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(&mut rt::scoped(string::with_value(c"positions".p(), rt::zeroed!(allocator<i8>))).0)
            ));
            let members: Ptr<JsonValue> = rt::ok!(require(
                object,
                Ptr::to(&mut rt::scoped(string::with_value(c"members".p(), rt::zeroed!(allocator<i8>))).0),
                cpp_name
            ));
            if !members.is_object() {
                {
                    report_error::<Ptr<string>, 14, _, 29>(
                        Ptr::new(rt::literal(b"layout JSON: \0")),
                        cpp_name,
                        Ptr::new(rt::literal(b": \"members\" is not an object\0")),
                    );
                    return rt::nothing();
                };
            }
            let class_positions: Ptr<MapSourcePosition> = self.positions.index_copy_string(cpp_name);
            let range_2: Ptr<JsonObject> = members.to_object();
            let begin: MapConstIteratorJsonValue = range_2.begin();
            let end: MapConstIteratorJsonValue = range_2.end();
            while ne_tree_const_iterator(begin, end) {
                let parts: Ptr<pair<string, JsonValue>> = begin.deref();
                let member = parts.first.p();
                let value = parts.second.p();
                if !value.is_string() {
                    {
                        report_error_i8::<Ptr<string>, Ptr<string>, 14, _, 2, _, 27>(
                            Ptr::new(rt::literal(b"layout JSON: \0")),
                            cpp_name,
                            Ptr::new(rt::literal(b".\0")),
                            member,
                            Ptr::new(rt::literal(b": position is not a string\0")),
                        );
                        return rt::nothing();
                    };
                }
                class_positions
                    .emplace_2::<SourcePosition>(member, Ptr::to(&mut rt::ok!(self.parse_position(value.to_string()))));
                begin.inc();
            }
        }
    }

    #[inline]
    pub unsafe fn member_position(
        &self,
        class_cpp_name: Ptr<string>,
        member_cpp_name: Ptr<string>,
        fallback: SourcePosition,
    ) -> SourcePosition {
        let class_it: MapIteratorStringMap = self.positions.find_mut_string(class_cpp_name);
        if map::eq(class_it, self.positions.end_mut()) {
            return fallback;
        }
        let member_it: MapIteratorSourcePosition = class_it.arrow().second.find_mut_string(member_cpp_name);
        if map::eq(member_it, class_it.arrow().second.end_mut()) {
            return fallback;
        }
        member_it.arrow().second
    }

    #[inline]
    pub unsafe fn import(&self, declarations: Ptr<vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>>) {
        for declaration in rt::values(declarations.begin().__i, declarations.end().__i) {
            let ns: Ptr<NamespaceDeclaration> = NamespaceDeclaration::dynamic_cast(declaration.cast());
            if !ns.is_null() {
                rt::ok!(self.import(ns.declarations.p()));
                continue;
            }
            let decl: Ptr<ClassDeclaration> = ClassDeclaration::dynamic_cast(declaration.cast());
            if decl.is_null() {
                continue;
            }
            if bitand_4(decl.flags, ClassFlag::CppObjectLayoutDefinition).not() {
                continue;
            }
            rt::ok!(self.import_class(decl));
        }
    }

    #[inline]
    pub unsafe fn import_class(&self, decl: Ptr<ClassDeclaration>) {
        let name = decl.name.value.p();
        let body_less = bitand_4(decl.flags, ClassFlag::UndefinedLayout).to_mask_type() != 0;
        let it: MapIteratorJsonObject = self.records_by_torque_name.find_mut_string(name);
        if map::eq(it, self.records_by_torque_name.end_mut()) {
            // Classes without a record, such as templates, keep their .tq fields.
            if body_less {
                {
                    rt::temp!(t, MessageBuilder);
                    ({
                        error::<Ptr<string>, 7, _, 115>(t.p(), Ptr::new(rt::literal(b"class \0")), name, Ptr::new(rt::literal(b" has no layout record; a @cppObjectLayoutDefinition class without a .tq body takes its fields from the layout JSON\0")));
                        t.live()
                    }).position(decl.pos);
                }
            }
            return;
        }
        let record = it.arrow().second;
        rt::local!(torque_base, string);
        torque_super_name(torque_base, decl.super_);
        let _torque_base = rt::guard(torque_base);
        let mut groups = rt::room!(vector<Ptr<JsonObject>, allocator<Ptr<JsonObject>>>);
        rt::ok!(collapse_cpp_only_bases_import_class_closure(
            groups.p(),
            record,
            name,
            self.records_by_cpp_name.p(),
            ImportClassClosure { torque_base }
        ));
        let _groups = rt::guard(groups.p());
        // Members of C++-only bases belong to this class, including any bit field
        // groups among them.
        for group in rt::values(groups.begin_mut().__i, groups.end_mut().__i) {
            rt::ok!(self.import_bit_field_structs(
                group,
                rt::ok!(require_string(
                    group,
                    Ptr::to(&mut rt::scoped(string::with_value(c"cpp_name".p(), rt::zeroed!(allocator<i8>))).0),
                    name
                )),
                decl.pos
            ));
        }
        let mut tail_record: Ptr<JsonObject> = rt::ok!(lookup_tail(record, name));
        // Keep the .tq fields when the tail has no length. An omitted tail
        // contributes no field, but its fixed header still does.
        let tail_representation: TailRepresentation = rt::ok!(get_tail_representation(record, tail_record, name));
        if matches!(tail_representation, TailRepresentation::Unspecified) {
            return;
        }
        if matches!(tail_representation, TailRepresentation::None) {
            tail_record = Ptr::null();
        }
        // Use C++ positions for diagnostics and strict comparison first.
        let mut fields = rt::room!(vector<ClassFieldExpression, allocator<ClassFieldExpression>>);
        rt::ok!(self.build_fields(
            fields.p(),
            name,
            record,
            groups.p(),
            tail_record,
            tail_representation,
            decl.pos,
            Ptr::null()
        ));
        let _fields = rt::guard(fields.p());
        // Replace a .tq field block only if the built fields are equivalent.
        if !body_less && !rt::ok!(self.fields_equivalent(name, decl.fields.p(), fields.p())) {
            return;
        }
        // Rebuild accepted fields at Torque positions so generated accessors stay
        // in the same compilation units as on the legacy path.
        rt::scoped!(vector<SourcePosition, allocator<SourcePosition>>, torque_positions = vector::<SourcePosition, allocator<SourcePosition>>::new());
        torque_positions.reserve_3(fields.size());
        if body_less {
            torque_positions.resize_with_value_source_position(fields.size(), decl.pos.p());
        } else {
            for field in rt::each(decl.fields.begin_mut().__i, decl.fields.end_mut().__i) {
                torque_positions.push_back_copy_5(field.name_and_type.name.pos.p());
            }
        }
        {
            rt::temp!(t, vector<ClassFieldExpression, allocator<ClassFieldExpression>>);
            fields.assign_move_vector({
                rt::ok!(self.build_fields(
                    t.p(),
                    name,
                    record,
                    groups.p(),
                    tail_record,
                    tail_representation,
                    decl.pos,
                    torque_positions.p()
                ));
                t.live()
            });
        }
        decl.fields.assign_move_vector(fields.p());
        decl.flags.bitand_assign_flags(ClassFlags::from_flag_class_flag(ClassFlag::UndefinedLayout).bitnot());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImportClassClosure {
    pub torque_base: Ptr<string>,
}

impl ImportClassClosure {
    #[inline]
    pub unsafe fn call(&self, base: Ptr<string>) -> bool { eq(base, self.torque_base) }
}

impl LayoutImporter {
    #[inline]
    pub unsafe fn build_fields(
        &self,
        ret: Ptr<vector<ClassFieldExpression, allocator<ClassFieldExpression>>>,
        class_name: Ptr<string>,
        class_record: Ptr<JsonObject>,
        groups: Ptr<vector<Ptr<JsonObject>, allocator<Ptr<JsonObject>>>>,
        tail_record: Ptr<JsonObject>,
        tail_representation: TailRepresentation,
        mut default_position: SourcePosition,
        mut positions: Ptr<vector<SourcePosition, allocator<SourcePosition>>>,
    ) {
        *ret.m() = vector::new();
        let _fields = rt::guard(ret);
        rt::local!(cpp_names_by_torque_name, MapStringBasicStringString);
        cpp_names_by_torque_name.construct();
        let _cpp_names_by_torque_name = rt::guard(cpp_names_by_torque_name);
        let build = BuildFieldsClosure {
            class_name,
            cpp_names_by_torque_name,
            positions: positions.p(),
            fields: ret,
            this_: self.p(),
            default_position: default_position.p(),
            class_record,
        };
        for group in rt::values(groups.begin().__i, groups.end().__i) {
            let owner: Ptr<string> = rt::ok!(require_string(
                group,
                Ptr::to(&mut rt::scoped(string::with_value(c"cpp_name".p(), rt::zeroed!(allocator<i8>))).0),
                class_name
            ));
            let range: Ptr<JsonArray> = rt::ok!(require_fields(group, class_name));
            for field in rt::each(range.begin().__i, range.end().__i) {
                rt::ok!(build.call(rt::ok!(require_field_object(field, class_name)), owner, /* is_tail= */ false));
            }
        }
        if matches!(tail_representation, TailRepresentation::IndexedField) {
            rt::ok!(build.call(
                tail_record,
                rt::ok!(require_string(
                    *groups.back(),
                    Ptr::to(&mut rt::scoped(string::with_value(c"cpp_name".p(), rt::zeroed!(allocator<i8>))).0),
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
    pub class_name: Ptr<string>,
    pub cpp_names_by_torque_name: Ptr<MapStringBasicStringString>,
    pub positions: Ptr<Ptr<vector<SourcePosition, allocator<SourcePosition>>>>,
    pub fields: Ptr<vector<ClassFieldExpression, allocator<ClassFieldExpression>>>,
    pub this_: Ptr<LayoutImporter>,
    pub default_position: Ptr<SourcePosition>,
    pub class_record: Ptr<JsonObject>,
}

impl BuildFieldsClosure {
    #[inline]
    pub unsafe fn call(&self, field_record: Ptr<JsonObject>, owner_cpp_name: Ptr<string>, is_tail: bool) {
        rt::local!(torque_name, string);
        rt::ok!(torque_field_name(torque_name, field_record, self.class_name));
        let _torque_name = rt::guard(torque_name);
        let cpp_name: Ptr<string> = rt::ok!(require_string(
            field_record,
            Ptr::to(&mut rt::scoped(string::with_value(c"cpp_name".p(), rt::zeroed!(allocator<i8>))).0),
            self.class_name
        ));
        let pair { first: name_it, second: inserted } =
            self.cpp_names_by_torque_name.emplace_string_ref(torque_name, cpp_name);
        if !inserted {
            {
                report_error_with_8_args::<[i8; 25], _, [i8; 6], _, [i8; 11], _, [i8; 27], _>(
                    Ptr::new(rt::literal(b"layout JSON: C++ fields \0")),
                    name_it.arrow().second.p(),
                    Ptr::new(rt::literal(b" and \0")),
                    cpp_name,
                    Ptr::new(rt::literal(b" in class \0")),
                    self.class_name,
                    Ptr::new(rt::literal(b" both map to Torque field \0")),
                    torque_name,
                );
                return rt::nothing();
            };
        }
        let position: SourcePosition = if !(*self.positions).is_null() {
            *(*self.positions).at_2(self.fields.size())
        } else {
            self.this_.member_position(owner_cpp_name, cpp_name, *self.default_position)
        };
        {
            rt::temp!(t_2, ClassFieldExpression);
            self.fields.push_back_move_5({
                if is_tail {
                    rt::ok!(self.this_.build_tail(t_2.p(), self.class_name, self.class_record, field_record, position));
                } else {
                    rt::ok!(self.this_.build_field(t_2.p(), self.class_name, field_record, position));
                }
                t_2.live()
            });
        }
    }
}

impl LayoutImporter {
    #[inline]
    pub unsafe fn fields_equivalent(
        &self,
        class_name: Ptr<string>,
        declared: Ptr<vector<ClassFieldExpression, allocator<ClassFieldExpression>>>,
        built: Ptr<vector<ClassFieldExpression, allocator<ClassFieldExpression>>>,
    ) -> bool {
        if declared.size() != built.size() {
            {
                let mut t = rt::room!(usize);
                let mut t_2 = rt::room!(usize);
                rt::temp!(t_3, MessageBuilder);
                ({
                    error_with_6_args::<usize, usize, [i8; 7], _, [i8; 16], usize, [i8; 16], usize>(
                        t_3.p(),
                        Ptr::new(rt::literal(b"class \0")),
                        class_name,
                        Ptr::new(rt::literal(b": .tq declares \0")),
                        {
                            t = declared.size();
                            t.p()
                        },
                        Ptr::new(rt::literal(b" field(s), C++ \0")),
                        {
                            t_2 = built.size();
                            t_2.p()
                        },
                    );
                    t_3.live()
                })
                .position(*if declared.empty() {
                    ContextualVariable::<CurrentSourcePosition, SourcePosition>::get()
                } else {
                    declared.front().name_and_type.name.pos.p()
                });
            }
            return false;
        }
        let mut equivalent = true;
        let mut i: usize = 0;
        while i < declared.size() {
            {
                // Errors building comparison keys should point at this field.
                rt::local!(position_scope, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
                position_scope.construct(declared.index(i).name_and_type.name.pos.p());
                let _position_scope = rt::guard(position_scope);
                rt::local!(a, string);
                rt::ok!(field_key(a, declared.index(i)));
                let _a = rt::guard(a);
                rt::local!(b, string);
                rt::ok!(field_key(b, built.index(i)));
                let _b = rt::guard(b);
                if !eq(a, b) {
                    {
                        rt::temp!(t, MessageBuilder);
                        ({
                            error_3::<Ptr<string>, Ptr<string>, 7, 14, _, 27, _, 2>(
                                t.p(),
                                Ptr::new(rt::literal(b"class \0")),
                                class_name,
                                Ptr::new(rt::literal(b": .tq field \"\0")),
                                a,
                                Ptr::new(rt::literal(b"\" differs from C++ field \"\0")),
                                b,
                                Ptr::new(rt::literal(b"\"\0")),
                            );
                            t.live()
                        })
                        .position(declared.index(i).name_and_type.name.pos);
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
        &self,
        ret: Ptr<ClassFieldExpression>,
        class_name: Ptr<string>,
        record: Ptr<JsonObject>,
        mut position: SourcePosition,
    ) {
        rt::local!(name, string);
        rt::ok!(torque_field_name(name, record, class_name));
        let _name = rt::guard(name);
        let mut context = rt::room!(string);
        {
            rt::temp!(t, string);
            add_string_string_copy(
                context.p(),
                {
                    add_string_copy(t.p(), class_name, c".".p());
                    t.live()
                },
                name,
            );
        }
        let _context = rt::guard(context.p());
        rt::local!(position_scope, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
        position_scope.construct(position.p());
        let _position_scope = rt::guard(position_scope);
        let index: optional_3<ClassFieldIndexInfo> = optional_3::<ClassFieldIndexInfo>::new();
        if !lookup(
            record,
            Ptr::to(&mut rt::scoped(string::with_value(c"array_extent".p(), rt::zeroed!(allocator<i8>))).0),
        )
        .is_null()
        {
            let extent: usize = rt::ok!(require_size(
                record,
                Ptr::to(&mut rt::scoped(string::with_value(c"array_extent".p(), rt::zeroed!(allocator<i8>))).0),
                context.p()
            ));
            let extent_name: Ptr<string> = rt::ok!(annotation_argument(
                record,
                crate::lib::string_view::string_view::of(c"V8_TQ_EXTENT_NAME"),
                context.p()
            ));
            let extent_expr: Ptr<Expression> = if !extent_name.is_null() {
                // The size checks verify the V8_TQ_EXTENT_NAME expression.
                rt::ok!(parse_torque_expression(extent_name))
            } else {
                make_node_integer_literal_expression(IntegerLiteral::with_negative(false, extent)).cast()
            };
            index.assign_value_class_field_index_info(ClassFieldIndexInfo { expr: extent_expr, optional: false });
        }
        let type_: Ptr<TypeExpression> = {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            if rt::ok!(require_size(
                record,
                {
                    *t.p().m() = string::with_value(c"size".p(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                context.p()
            )) == 0
            {
                self.named_type(
                    {
                        *t_2.p().m() = string::with_value(c"void".p(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                    Ptr::null(),
                )
            } else {
                rt::ok!(self.build_field_type(context.p(), record, {
                    *t_3.p().m() = string::with_value(c"storage".p(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                }))
            }
        };
        *ret.m() = {
            {
                let part = NameAndTypeExpression {
                    name: make_node_identifier_string(Ptr::to(&mut rt::scoped(string::new_copy(name)).0)),
                    type_,
                };
                let part_2 = index;
                let part_3 = rt::scoped(vector::<ConditionalAnnotation, allocator<ConditionalAnnotation>>::new());
                let part_4: bool = rt::ok!(has_annotation(
                    record,
                    crate::lib::string_view::string_view::of(c"V8_TQ_CUSTOM_WEAK"),
                    context.p()
                ));
                let part_5: bool = rt::ok!(has_annotation(
                    record,
                    crate::lib::string_view::string_view::of(c"V8_TQ_CONST"),
                    context.p()
                ));
                let part_6: FieldSynchronization = rt::ok!(read_synchronization(record, context.p()));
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
        &self,
        ret: Ptr<ClassFieldExpression>,
        class_name: Ptr<string>,
        class_record: Ptr<JsonObject>,
        record: Ptr<JsonObject>,
        mut position: SourcePosition,
    ) {
        rt::local!(name, string);
        rt::ok!(torque_field_name(name, record, class_name));
        let _name = rt::guard(name);
        let mut context = rt::room!(string);
        {
            rt::temp!(t, string);
            add_string_string_copy(
                context.p(),
                {
                    add_string_copy(t.p(), class_name, c".".p());
                    t.live()
                },
                name,
            );
        }
        let _context = rt::guard(context.p());
        rt::local!(position_scope, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
        position_scope.construct(position.p());
        let _position_scope = rt::guard(position_scope);
        let length: Ptr<string> = rt::ok!(annotation_argument(
            class_record,
            crate::lib::string_view::string_view::of(c"V8_TQ_TAIL_LENGTH"),
            context.p()
        ));
        let index = ClassFieldIndexInfo { expr: rt::ok!(parse_torque_expression(length)), optional: false };
        *ret.m() = {
            {
                let part = NameAndTypeExpression {
                    name: make_node_identifier_string(Ptr::to(&mut rt::scoped(string::new_copy(name)).0)),
                    type_: rt::ok!(self.build_field_type(
                        context.p(),
                        record,
                        Ptr::to(
                            &mut rt::scoped(string::with_value(c"element_storage".p(), rt::zeroed!(allocator<i8>))).0
                        )
                    )),
                };
                let part_2: optional_3<ClassFieldIndexInfo> = optional_3::from_value(index);
                let part_3 = rt::scoped(vector::<ConditionalAnnotation, allocator<ConditionalAnnotation>>::new());
                let part_4: bool = rt::ok!(has_annotation(
                    record,
                    crate::lib::string_view::string_view::of(c"V8_TQ_CUSTOM_WEAK"),
                    context.p()
                ));
                let part_5: bool = rt::ok!(has_annotation(
                    record,
                    crate::lib::string_view::string_view::of(c"V8_TQ_CONST"),
                    context.p()
                ));
                let part_6: FieldSynchronization = rt::ok!(read_synchronization(record, context.p()));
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
        &self,
        context: Ptr<string>,
        record: Ptr<JsonObject>,
        key: Ptr<string>,
    ) -> Ptr<TypeExpression> {
        let value: Ptr<JsonValue> = rt::ok!(require(record, key, context));
        if !value.is_object() {
            {
                report_error_i8::<Ptr<string>, Ptr<string>, 14, _, 4, _, 19>(
                    Ptr::new(rt::literal(b"layout JSON: \0")),
                    context,
                    Ptr::new(rt::literal(b": \"\0")),
                    key,
                    Ptr::new(rt::literal(b"\" is not an object\0")),
                );
                return rt::nothing();
            };
        }
        rt::ok!(self.build_type_expression(context, value.to_object()))
    }

    #[inline]
    pub unsafe fn named_type(&self, name: Ptr<string>, argument: Ptr<TypeExpression>) -> Ptr<TypeExpression> {
        rt::scoped!(
            vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>,
            arguments = vector::<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>::new()
        );
        if !argument.is_null() {
            arguments.push_back_copy_4(argument);
        }
        rt::scoped!(string, identifier = string::new_copy(name));
        rt::local!(namespaces, vector<string, allocator<string>>);
        split_qualification(namespaces, identifier.p());
        let _namespaces = rt::guard(namespaces);
        make_node_identifier::<BasicTypeExpression>(
            Ptr::to(&mut rt::scoped(vector::new_move(namespaces)).0),
            make_node_identifier_string(Ptr::to(&mut rt::scoped(string::new_copy(identifier.p())).0)),
            Ptr::to(&mut rt::scoped(vector::new_move(arguments.p())).0),
        )
        .cast()
    }

    /// Map C++ storage to the Torque field type.
    #[inline]
    pub unsafe fn derive_type(&self, context: Ptr<string>, storage: Ptr<JsonObject>) -> Ptr<TypeExpression> {
        let kind: Ptr<string> = rt::ok!(require_string(
            storage,
            Ptr::to(&mut rt::scoped(string::with_value(c"kind".p(), rt::zeroed!(allocator<i8>))).0),
            context
        ));
        if eq_str(kind, c"tagged".p()) || eq_str(kind, c"unaligned".p()) {
            return rt::ok!(self.build_type(
                context,
                storage,
                Ptr::to(&mut rt::scoped(string::with_value(c"arg".p(), rt::zeroed!(allocator<i8>))).0)
            ));
        }
        if eq_str(kind, c"protected_tagged".p()) {
            return self.named_type(
                Ptr::to(&mut rt::scoped(string::with_value(c"ProtectedPointer".p(), rt::zeroed!(allocator<i8>))).0),
                rt::ok!(self.build_type(
                    context,
                    storage,
                    Ptr::to(&mut rt::scoped(string::with_value(c"arg".p(), rt::zeroed!(allocator<i8>))).0)
                )),
            );
        }
        if eq_str(kind, c"trusted_pointer".p()) {
            // An object's own pointer-table entry has no pointee type.
            return {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                rt::temp!(t_4, string);
                if lookup(storage, {
                    *t.p().m() = string::with_value(c"arg".p(), rt::zeroed!(allocator<i8>));
                    t.live()
                })
                .is_null()
                {
                    self.named_type(
                        {
                            *t_2.p().m() = string::with_value(c"TrustedPointer".p(), rt::zeroed!(allocator<i8>));
                            t_2.live()
                        },
                        Ptr::null(),
                    )
                } else {
                    self.named_type(
                        {
                            *t_3.p().m() = string::with_value(c"TrustedPointer".p(), rt::zeroed!(allocator<i8>));
                            t_3.live()
                        },
                        rt::ok!(self.build_type(context, storage, {
                            *t_4.p().m() = string::with_value(c"arg".p(), rt::zeroed!(allocator<i8>));
                            t_4.live()
                        })),
                    )
                }
            };
        }
        if eq_str(kind, c"external_pointer".p()) {
            return self.named_type(
                Ptr::to(&mut rt::scoped(string::with_value(c"ExternalPointer".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::null(),
            );
        }
        if eq_str(kind, c"cpp_heap_pointer".p()) {
            return self.named_type(
                Ptr::to(&mut rt::scoped(string::with_value(c"CppHeapPointer".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::null(),
            );
        }
        // Dispatch handles are typed int32 (see js-function.tq).
        if eq_str(kind, c"js_dispatch_handle".p()) {
            return self.named_type(
                Ptr::to(&mut rt::scoped(string::with_value(c"int32".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::null(),
            );
        }
        if eq_str(kind, c"bool".p()) {
            return self.named_type(
                Ptr::to(&mut rt::scoped(string::with_value(c"bool".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::null(),
            );
        }
        if eq_str(kind, c"bitfield".p()) {
            return {
                rt::temp!(t, string);
                self.named_type(
                    {
                        rt::ok!(torque_bit_field_struct_name(t.p(), storage, context));
                        t.live()
                    },
                    Ptr::null(),
                )
            };
        }
        if eq_str(kind, c"enum".p()) || eq_str(kind, c"struct".p()) {
            return {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                self.named_type(
                    {
                        torque_type_name(
                            t_2.p(),
                            rt::ok!(require_string(
                                storage,
                                {
                                    *t.p().m() = string::with_value(c"name".p(), rt::zeroed!(allocator<i8>));
                                    t.live()
                                },
                                context
                            )),
                        );
                        t_2.live()
                    },
                    Ptr::null(),
                )
            };
        }
        if eq_str(kind, c"smi_bitfield".p()) {
            return {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                self.named_type(
                    {
                        *t.p().m() = string::with_value(c"SmiTagged".p(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                    self.named_type(
                        {
                            rt::ok!(torque_bit_field_struct_name(t_2.p(), storage, context));
                            t_2.live()
                        },
                        Ptr::null(),
                    ),
                )
            };
        }
        if eq_str(kind, c"int".p()) {
            let alias: Ptr<JsonValue> = lookup(
                storage,
                Ptr::to(&mut rt::scoped(string::with_value(c"pointer_width_alias".p(), rt::zeroed!(allocator<i8>))).0),
            );
            if !alias.is_null() {
                if !alias.is_string() {
                    {
                        report_error::<Ptr<string>, 14, _, 40>(
                            Ptr::new(rt::literal(b"layout JSON: \0")),
                            context,
                            Ptr::new(rt::literal(b": \"pointer_width_alias\" is not a string\0")),
                        );
                        return rt::nothing();
                    };
                }
                return {
                    rt::temp!(t, string);
                    self.named_type(
                        {
                            torque_type_name(t.p(), alias.to_string());
                            t.live()
                        },
                        Ptr::null(),
                    )
                };
            }
            let is_signed: bool = rt::ok!(optional_bool(
                storage,
                Ptr::to(&mut rt::scoped(string::with_value(c"signed".p(), rt::zeroed!(allocator<i8>))).0),
                context
            ));
            let bits: usize = rt::ok!(require_size(
                storage,
                Ptr::to(&mut rt::scoped(string::with_value(c"width".p(), rt::zeroed!(allocator<i8>))).0),
                context
            ))
            .wrapping_mul(8);
            return {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                self.named_type(
                    {
                        add_str(t_2.p(), if is_signed { c"int".p() } else { c"uint".p() }, {
                            to_string_usize(t.p().raw(), bits);
                            t.live()
                        });
                        t_2.live()
                    },
                    Ptr::null(),
                )
            };
        }
        {
            report_error_i8::<Ptr<string>, Ptr<string>, 14, _, 25, _, 2>(
                Ptr::new(rt::literal(b"layout JSON: \0")),
                context,
                Ptr::new(rt::literal(b": unknown storage kind \"\0")),
                kind,
                Ptr::new(rt::literal(b"\"\0")),
            );
            return rt::nothing();
        }
    }

    #[inline]
    pub unsafe fn build_field_type(
        &self,
        context: Ptr<string>,
        record: Ptr<JsonObject>,
        storage_key: Ptr<string>,
    ) -> Ptr<TypeExpression> {
        let override_: Ptr<string> =
            rt::ok!(annotation_argument(record, crate::lib::string_view::string_view::of(c"V8_TQ_TYPE"), context));
        if !override_.is_null() {
            return rt::ok!(parse_torque_type_expression(override_));
        }
        let storage: Ptr<JsonValue> = rt::ok!(require(record, storage_key, context));
        if !storage.is_object() {
            {
                report_error_i8::<Ptr<string>, Ptr<string>, 14, _, 4, _, 19>(
                    Ptr::new(rt::literal(b"layout JSON: \0")),
                    context,
                    Ptr::new(rt::literal(b": \"\0")),
                    storage_key,
                    Ptr::new(rt::literal(b"\" is not an object\0")),
                );
                return rt::nothing();
            };
        }
        rt::ok!(self.derive_type(context, storage.to_object()))
    }

    /// Map a supported C++ class template to a Torque type. Torque has no generic
    /// class types, so known instantiations get specific names. For example,
    /// CppGCManaged<BackingStore> becomes ManagedBackingStore. Other
    /// instantiations use the template's Torque base type. Return nullptr if the
    /// template is not supported.
    #[inline]
    pub unsafe fn class_template_torque_name(&self, name: Ptr<string>, type_: Ptr<JsonObject>) -> Ptr<i8> {
        let mut base_name: Ptr<i8> = Ptr::null();
        for entry in rt::each_in(CLASS_TEMPLATE_NAMES.p()) {
            if eq_str(name, entry.cpp) {
                base_name = entry.torque;
            }
        }
        if base_name.is_null() {
            return Ptr::null();
        }
        let args: Ptr<JsonValue> =
            lookup(type_, Ptr::to(&mut rt::scoped(string::with_value(c"args".p(), rt::zeroed!(allocator<i8>))).0));
        if args.is_null() || !args.is_array() || args.to_array().size() != 1 || !args.to_array().index(0).is_object() {
            return base_name;
        }
        let payload: Ptr<JsonObject> = args.to_array().index(0).to_object();
        let payload_name: Ptr<JsonValue> =
            lookup(payload, Ptr::to(&mut rt::scoped(string::with_value(c"name".p(), rt::zeroed!(allocator<i8>))).0));
        if payload_name.is_null() || !payload_name.is_string() {
            return base_name;
        }
        let mut key = rt::room!(string);
        add_string_copy(key.p(), name, c"<".p());
        let _key = rt::guard(key.p());
        let namespaces: Ptr<JsonValue> = lookup(
            payload,
            Ptr::to(&mut rt::scoped(string::with_value(c"namespaces".p(), rt::zeroed!(allocator<i8>))).0),
        );
        if !namespaces.is_null() {
            if namespaces.is_array() {
                let range: Ptr<JsonArray> = namespaces.to_array();
                for part in rt::each(range.begin().__i, range.end().__i) {
                    if part.is_string() {
                        {
                            rt::temp!(t, string);
                            key.add_assign({
                                add_string_copy(t.p(), part.to_string(), c"::".p());
                                t.live()
                            });
                        }
                    }
                }
            }
        }
        {
            rt::temp!(t, string);
            key.add_assign({
                add_string_copy(t.p(), payload_name.to_string(), c">".p());
                t.live()
            });
        }
        for entry in rt::each_in(CLASS_TEMPLATE_INSTANTIATIONS.p()) {
            if eq_str(key.p(), entry.cpp) {
                return entry.torque;
            }
        }
        base_name
    }

    #[inline]
    pub unsafe fn build_type_expression(&self, context: Ptr<string>, type_: Ptr<JsonObject>) -> Ptr<TypeExpression> {
        let kind: Ptr<string> = rt::ok!(require_string(
            type_,
            Ptr::to(&mut rt::scoped(string::with_value(c"kind".p(), rt::zeroed!(allocator<i8>))).0),
            context
        ));
        if eq_str(kind, c"name".p()) {
            let torque: Ptr<i8> = self.class_template_torque_name(
                rt::ok!(require_string(
                    type_,
                    Ptr::to(&mut rt::scoped(string::with_value(c"name".p(), rt::zeroed!(allocator<i8>))).0),
                    context
                )),
                type_,
            );
            if !torque.is_null() {
                return make_node_identifier::<BasicTypeExpression>(
                    Ptr::to(&mut rt::scoped(vector::<string, allocator<string>>::new()).0),
                    make_node_identifier_str(torque),
                    Ptr::to(&mut rt::scoped(vector::<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>::new()).0),
                )
                .cast();
            }
            rt::scoped!(
                vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>,
                args = vector::<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>::new()
            );
            let args_value: Ptr<JsonValue> =
                lookup(type_, Ptr::to(&mut rt::scoped(string::with_value(c"args".p(), rt::zeroed!(allocator<i8>))).0));
            if !args_value.is_null() {
                if !args_value.is_array() {
                    {
                        report_error::<Ptr<string>, 14, _, 30>(
                            Ptr::new(rt::literal(b"layout JSON: \0")),
                            context,
                            Ptr::new(rt::literal(b": type \"args\" is not an array\0")),
                        );
                        return rt::nothing();
                    };
                }
                let range: Ptr<JsonArray> = args_value.to_array();
                for arg in rt::each(range.begin().__i, range.end().__i) {
                    if !arg.is_object() {
                        {
                            report_error::<Ptr<string>, 14, _, 33>(
                                Ptr::new(rt::literal(b"layout JSON: \0")),
                                context,
                                Ptr::new(rt::literal(b": type argument is not an object\0")),
                            );
                            return rt::nothing();
                        };
                    }
                    args.push_back_move_4(rt::ok!(self.build_type_expression(context, arg.to_object())));
                }
            }
            rt::scoped!(vector<string, allocator<string>>, namespaces = vector::<string, allocator<string>>::new());
            let namespaces_value: Ptr<JsonValue> = lookup(
                type_,
                Ptr::to(&mut rt::scoped(string::with_value(c"namespaces".p(), rt::zeroed!(allocator<i8>))).0),
            );
            if !namespaces_value.is_null() {
                if !namespaces_value.is_array() {
                    {
                        report_error::<Ptr<string>, 14, _, 36>(
                            Ptr::new(rt::literal(b"layout JSON: \0")),
                            context,
                            Ptr::new(rt::literal(b": type \"namespaces\" is not an array\0")),
                        );
                        return rt::nothing();
                    };
                }
                let range: Ptr<JsonArray> = namespaces_value.to_array();
                for part in rt::each(range.begin().__i, range.end().__i) {
                    if !part.is_string() {
                        {
                            report_error::<Ptr<string>, 14, _, 33>(
                                Ptr::new(rt::literal(b"layout JSON: \0")),
                                context,
                                Ptr::new(rt::literal(b": type namespace is not a string\0")),
                            );
                            return rt::nothing();
                        };
                    }
                    namespaces.push_back_copy_5(part.to_string());
                }
            }
            rt::local!(identifier, string);
            torque_type_name(
                identifier,
                rt::ok!(require_string(
                    type_,
                    Ptr::to(&mut rt::scoped(string::with_value(c"name".p(), rt::zeroed!(allocator<i8>))).0),
                    context
                )),
            );
            let _identifier = rt::guard(identifier);
            {
                rt::local!(range, vector<string, allocator<string>>);
                split_qualification(range, identifier);
                let _range = rt::guard(range);
                for part in rt::each(range.begin_mut().__i, range.end_mut().__i) {
                    namespaces.push_back_move_3(part);
                }
            }
            return make_node_identifier::<BasicTypeExpression>(
                Ptr::to(&mut rt::scoped(vector::new_move(namespaces.p())).0),
                make_node_identifier_string(Ptr::to(&mut rt::scoped(string::new_copy(identifier)).0)),
                Ptr::to(&mut rt::scoped(vector::new_move(args.p())).0),
            )
            .cast();
        }
        if eq_str(kind, c"union".p()) {
            let members: Ptr<JsonValue> = rt::ok!(require(
                type_,
                Ptr::to(&mut rt::scoped(string::with_value(c"members".p(), rt::zeroed!(allocator<i8>))).0),
                context
            ));
            if !members.is_array() || members.to_array().size() < 2 {
                {
                    report_error::<Ptr<string>, 14, _, 23>(
                        Ptr::new(rt::literal(b"layout JSON: \0")),
                        context,
                        Ptr::new(rt::literal(b": malformed union type\0")),
                    );
                    return rt::nothing();
                };
            }
            let mut result: Ptr<TypeExpression> = Ptr::null();
            let range: Ptr<JsonArray> = members.to_array();
            for member in rt::each(range.begin().__i, range.end().__i) {
                if !member.is_object() {
                    {
                        report_error::<Ptr<string>, 14, _, 32>(
                            Ptr::new(rt::literal(b"layout JSON: \0")),
                            context,
                            Ptr::new(rt::literal(b": union member is not an object\0")),
                        );
                        return rt::nothing();
                    };
                }
                let next: Ptr<TypeExpression> = rt::ok!(self.build_type_expression(context, member.to_object()));
                result = if result.is_null() {
                    next
                } else {
                    make_node_union_type_expression_type_expression_type_expression(result, next).cast()
                };
            }
            return result;
        }
        {
            report_error_i8::<Ptr<string>, Ptr<string>, 14, _, 22, _, 2>(
                Ptr::new(rt::literal(b"layout JSON: \0")),
                context,
                Ptr::new(rt::literal(b": unknown type kind \"\0")),
                kind,
                Ptr::new(rt::literal(b"\"\0")),
            );
            return rt::nothing();
        }
    }

    /// Parse a 1-based "path:line:column" C++ source position.
    #[inline]
    pub unsafe fn parse_position(&self, position: Ptr<string>) -> SourcePosition {
        let column_sep: usize = position.rfind_2(b':' as i8, usize::MAX);
        let line_sep: usize = if column_sep == usize::MAX {
            usize::MAX
        } else {
            position.rfind_2(b':' as i8, column_sep.wrapping_sub(1))
        };
        if line_sep == usize::MAX {
            {
                report_error::<Ptr<string>, 34, _, 2>(
                    Ptr::new(rt::literal(b"layout JSON: malformed position \"\0")),
                    position,
                    Ptr::new(rt::literal(b"\"\0")),
                );
                return rt::nothing();
            };
        }
        let mut path = rt::room!(string);
        position.substr(path.p(), 0, line_sep);
        let _path = rt::guard(path.p());
        let line: i32 = {
            rt::temp!(t, string);
            atoi(
                ({
                    position.substr(t.p(), line_sep.wrapping_add(1), usize::MAX);
                    t.live()
                })
                .c_str()
                .raw(),
            )
        };
        let column: i32 = {
            rt::temp!(t, string);
            atoi(
                ({
                    position.substr(t.p(), column_sep.wrapping_add(1), usize::MAX);
                    t.live()
                })
                .c_str()
                .raw(),
            )
        };
        if line <= 0 || column <= 0 {
            {
                report_error::<Ptr<string>, 34, _, 2>(
                    Ptr::new(rt::literal(b"layout JSON: malformed position \"\0")),
                    position,
                    Ptr::new(rt::literal(b"\"\0")),
                );
                return rt::nothing();
            };
        }
        let mut it: MapIteratorSourceId = self.source_ids.find_mut_string(path.p());
        if map::eq(it, self.source_ids.end_mut()) {
            it = self
                .source_ids
                .emplace_2::<SourceId>(
                    path.p(),
                    Ptr::to(&mut SourceFileMap::add_source(Ptr::to(&mut rt::scoped(string::new_copy(path.p())).0))),
                )
                .first;
        }
        // Torque positions are 0-based; the JSON's are 1-based.
        let start: LineAndColumn = LineAndColumn::with_unknown_offset(line - 1, column - 1);
        SourcePosition { source: it.arrow().second, start, end: start }
    }
}

impl rt::Destroy for LayoutImporter {
    #[inline(always)]
    unsafe fn destroy(this: *mut LayoutImporter) { LayoutImporter::destroy(&*this) }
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
pub unsafe fn verify_cpp_layouts(layout_json_path: Ptr<string>) {
    {
        rt::temp!(t, LayoutVerifier);
        rt::ok!(
            ({
                *t.p().m() = rt::zeroed!(LayoutVerifier);
                t.p().construct();
                t.live()
            })
            .run(layout_json_path)
        );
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
pub unsafe fn import_cpp_layouts(layout_json_path: Ptr<string>, positions_path: Ptr<string>) {
    {
        rt::temp!(t, LayoutImporter);
        rt::ok!(
            ({
                *t.p().m() = rt::zeroed!(LayoutImporter);
                t.p().construct();
                t.live()
            })
            .run(layout_json_path, positions_path)
        );
    }
}
