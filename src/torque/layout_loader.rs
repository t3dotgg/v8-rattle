// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/layout-loader.cc

use crate::lib::__iterator::istreambuf_iterator::istreambuf_iterator_i8;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{optional_i32, optional_string, optional_usize};
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream};
use crate::lib::__vector::vector::vector_string;
use crate::lib::ctype::isalnum;
use crate::lib::fstream::ifstream;
use crate::lib::ios::{ios, ios_base};
use crate::lib::istream::istream;
use crate::lib::map::{__map_iterator_5ad6, map_string_string};
use crate::lib::sstream::stringstream;
use crate::lib::stdlib::atoi;
use crate::lib::string::{
    op_add_i8_char_traits_i8_allocator_i8_3740, op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734, op_eq_i8_char_traits_i8_allocator_i8,
    op_eq_i8_char_traits_i8_allocator_i8_string_ref, string,
};
use crate::lib::string_view::string_view;
use crate::src::numbers::integer_literal::IntegerLiteral;
use crate::src::torque::ast::{
    Ast, AstNode, BasicTypeExpression, BitFieldDeclaration, BitFieldStructDeclaration, CallExpression,
    ClassDeclaration, ClassFieldExpression, ClassFieldIndexInfo, ConditionalExpression, Declaration, Expression,
    FieldAccessExpression, IdentifierExpression, IntegerLiteralExpression, MakeNode_0864, MakeNode_238a, MakeNode_592d,
    MakeNode_Identifier_const_i8_ptr, MakeNode_Identifier_string, MakeNode_f263, NameAndTypeExpression,
    NamespaceDeclaration, TypeExpression, UnionTypeExpression,
};
use crate::src::torque::constants::{FieldSynchronization, class_flag, field_synchronization};
use crate::src::torque::copies::lib::__algorithm::none_of::none_of___wrap_iter_const_i8_ptr_Lambda;
use crate::src::torque::copies::lib::__algorithm::sort::sort___wrap_iter_string_ptr;
use crate::src::torque::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_const_Declaration_ptr_ptr, __wrap_iter_const_JsonObject_ptr_ptr,
};
use crate::src::torque::copies::lib::__optional::optional::{
    __optional_storage_base_ClassFieldIndexInfo, __optional_storage_base_TorqueMessage, optional_ClassFieldIndexInfo,
    optional_StorageCategory, optional_TorqueMessage, optional_const_Type_ptr,
};
use crate::src::torque::copies::lib::__ostream::basic_ostream::op_shl_i8_char_traits_i8;
use crate::src::torque::copies::lib::__utility::pair::{
    get_0_5a54, get_0_8b5d, get_0_const_string_JsonValue, get_1_ce82, get_1_cedf, get_1_const_string_JsonValue,
    pair_const_string_8989, pair_const_string_JsonValue,
};
use crate::src::torque::copies::lib::__vector::vector::{
    JsonArray, vector_BitField, vector_BitFieldDeclaration, vector_ClassFieldExpression, vector_ConditionalAnnotation,
    vector_Declaration_ptr, vector_Expression_ptr, vector_Field, vector_SourcePosition, vector_TypeExpression_ptr,
    vector_const_ClassType_ptr, vector_const_JsonObject_ptr,
};
use crate::src::torque::copies::lib::initializer_list::initializer_list_const_JsonObject_ptr;
use crate::src::torque::copies::lib::map::{
    JsonObject, __map_const_iterator_52f6, __map_const_iterator_6acf, __map_iterator_0624, __map_iterator_12ae,
    __map_iterator_34e9, __map_iterator_866e, __map_iterator_a4ba, __map_iterator_e026, map_string_4467,
    map_string_SourceId, map_string_SourcePosition, map_string_const_ClassType_ptr, map_string_const_JsonObject_ptr,
    map_string_map_string_SourcePosition, op_eq, op_eq___map_const_iterator_52f6_ref,
    op_eq___map_const_iterator_6acf_ref, op_eq___map_iterator_12ae_ref, op_eq___map_iterator_34e9_ref,
    op_eq___map_iterator_866e_ref, op_eq___map_iterator_a4ba_ref, op_eq___map_iterator_e026_ref,
    op_ne___map_const_iterator_6acf_ref, op_ne___map_iterator_34e9_ref,
};
use crate::src::torque::copies::lib::string_view::op_eq_i8_char_traits_i8_1;
use crate::src::torque::copies::lib::tuple::{get_0_usize_string_1102, tuple_usize_string};
use crate::src::torque::copies::src::base::contextual::{
    ContextualVariable_CurrentAst_Ast, ContextualVariable_e4cb, ContextualVariable_e4cb_Scope,
};
use crate::src::torque::copies::src::base::flags::{ClassFlags, op_and_ClassFlags_ref_ClassFlag};
use crate::src::torque::global_context::TargetArchitecture;
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::ls::json_parser::{JsonParserResult, ParseJson};
use crate::src::torque::source_positions::{LineAndColumn, SourceFileMap, SourcePosition};
use crate::src::torque::torque_parser::{ParseTorqueExpression, ParseTorqueTypeExpression};
use crate::src::torque::type_oracle::TypeOracle;
use crate::src::torque::types::{
    AggregateType, BitField, BitFieldStructType, ClassType, Field, Type, TypeBase, Type_vtable,
};
use crate::src::torque::utils::{
    CamelifyString, Error_i8_array_ref_04a9, Error_i8_array_ref_109e, Error_i8_array_ref_1ee2, Error_i8_array_ref_23c5,
    Error_i8_array_ref_2433, Error_i8_array_ref_24b5, Error_i8_array_ref_2b81, Error_i8_array_ref_3226,
    Error_i8_array_ref_396b, Error_i8_array_ref_4133, Error_i8_array_ref_415c, Error_i8_array_ref_57c6,
    Error_i8_array_ref_5bd3, Error_i8_array_ref_5d56, Error_i8_array_ref_6268, Error_i8_array_ref_71c6,
    Error_i8_array_ref_7862, Error_i8_array_ref_8386, Error_i8_array_ref_8607, Error_i8_array_ref_8c35,
    Error_i8_array_ref_8cac, Error_i8_array_ref_9010, Error_i8_array_ref_903d, Error_i8_array_ref_a8cc,
    Error_i8_array_ref_b0cc, Error_i8_array_ref_b1d8, Error_i8_array_ref_b246, Error_i8_array_ref_b584,
    Error_i8_array_ref_ca6e, Error_i8_array_ref_ca7b, Error_i8_array_ref_ccbc, Error_i8_array_ref_cdf8,
    Error_i8_array_ref_d07a, Error_i8_array_ref_d2e9, Error_i8_array_ref_d8e5, Error_i8_array_ref_db8e,
    Error_i8_array_ref_dd9c, Error_i8_array_ref_f1b7, MessageBuilder, ReportError_i8_array_ref_0290,
    ReportError_i8_array_ref_02bb, ReportError_i8_array_ref_10d1, ReportError_i8_array_ref_1465,
    ReportError_i8_array_ref_15ac, ReportError_i8_array_ref_1a4f, ReportError_i8_array_ref_1e44,
    ReportError_i8_array_ref_2600, ReportError_i8_array_ref_2e55, ReportError_i8_array_ref_3269,
    ReportError_i8_array_ref_35ca, ReportError_i8_array_ref_3e1e, ReportError_i8_array_ref_4a30,
    ReportError_i8_array_ref_4dd3, ReportError_i8_array_ref_5c99, ReportError_i8_array_ref_5cbd,
    ReportError_i8_array_ref_763a, ReportError_i8_array_ref_7ab3, ReportError_i8_array_ref_7e6d,
    ReportError_i8_array_ref_8f2d, ReportError_i8_array_ref_9082, ReportError_i8_array_ref_938d,
    ReportError_i8_array_ref_93bd, ReportError_i8_array_ref_9a0b, ReportError_i8_array_ref_9a15,
    ReportError_i8_array_ref_9b26, ReportError_i8_array_ref_9c23, ReportError_i8_array_ref_b68d,
    ReportError_i8_array_ref_beed, ReportError_i8_array_ref_cb4a, ReportError_i8_array_ref_d1b0,
    ReportError_i8_array_ref_d68e, ReportError_i8_array_ref_dab9, ReportError_i8_array_ref_daca,
    ReportError_i8_array_ref_e669, ReportError_i8_array_ref_f54f, ReportError_i8_array_ref_fb14,
    ReportError_i8_array_ref_fb9a, ReportError_i8_array_ref_fc27, ReportError_i8_array_ref_fc6a,
    ReportError_i8_array_ref_fcc7, ResidueClass, SnakeifyString, torque_ReportError_i8_array_ref_i8_array_ref_95_6ad30,
    torque_ReportError_i8_array_ref_i8_array_ref_95_8adac, torque_ReportError_i8_array_ref_i8_array_ref_95_9b3e9,
    torque_ReportError_i8_array_ref_i8_array_ref_95_c4516, torque_ReportError_i8_array_ref_i8_array_ref_95_db34d,
    torque_ReportError_i8_array_ref_i8_array_ref_95_dd1ac,
    torque_ReportError_i8_array_ref_string_ref_i8_array_ref_string_ref_95_79859,
};
use crate::third_party::libc__::src::src::string::{to_string_i32, to_string_isize, to_string_usize};

pub const kSupportedSchemaVersion: i32 = 1;

pub static kSupportedSchemaVersion_: rt::Const<i32> = rt::Const::new(kSupportedSchemaVersion);

pub unsafe fn Lookup(object: *const JsonObject, key: *const string) -> *const JsonValue {
    let it = JsonObject::find(object, key);
    if op_eq___map_const_iterator_6acf_ref(it, JsonObject::end(object)) {
        std::ptr::null::<JsonValue>()
    } else {
        &raw const (*__map_const_iterator_6acf::op_arrow(&raw const it)).second
    }
}

// A malformed layout JSON aborts compilation instead of diagnosing one class.
pub unsafe fn Require(object: *const JsonObject, key: *const string, context: *const string) -> *const JsonValue {
    let value = Lookup(object, key);
    if value.is_null() {
        {
            ReportError_i8_array_ref_10d1(
                c"layout JSON: ".as_ptr() as *const [i8; 14],
                context,
                c": missing key \"".as_ptr() as *const [i8; 16],
                key,
                c"\"".as_ptr() as *const [i8; 2],
            );
            return rt::nothing();
        };
    }
    value
}

pub unsafe fn RequireSize(object: *const JsonObject, key: *const string, context: *const string) -> usize {
    let value: *const JsonValue = rt::ok!(Require(object, key, context));
    // JSON numbers above 2^53 are not exact. Casting a value outside size_t's
    // range is undefined, including in 32-bit Torque builds.
    let kBound: f64 = 9007199254740992.0;
    if !JsonValue::IsNumber(value)
        || JsonValue::ToNumber(value) < 0.0
        || JsonValue::ToNumber(value) > kBound
        || JsonValue::ToNumber(value) != rt::math::trunc(JsonValue::ToNumber(value))
    {
        {
            ReportError_i8_array_ref_5c99(
                c"layout JSON: ".as_ptr() as *const [i8; 14],
                context,
                c": key \"".as_ptr() as *const [i8; 8],
                key,
                c"\" is not a non-negative integer".as_ptr() as *const [i8; 32],
            );
            return rt::nothing();
        };
    }
    rt::f64_to_usize(JsonValue::ToNumber(value))
}

pub unsafe fn RequireString(object: *const JsonObject, key: *const string, context: *const string) -> *const string {
    let value: *const JsonValue = rt::ok!(Require(object, key, context));
    if !JsonValue::IsString(value) {
        {
            ReportError_i8_array_ref_9082(
                c"layout JSON: ".as_ptr() as *const [i8; 14],
                context,
                c": key \"".as_ptr() as *const [i8; 8],
                key,
                c"\" is not a string".as_ptr() as *const [i8; 18],
            );
            return rt::nothing();
        };
    }
    JsonValue::ToString(value)
}

pub unsafe fn TorqueClassNameFromCppName(ret: *mut string, cpp_name: *const string, context: *const string) {
    let separator = string::rfind_i8_ptr_usize_const(cpp_name, c"::".as_ptr(), usize::MAX);
    if separator == usize::MAX || separator.wrapping_add(2) == string::size(cpp_name) {
        {
            ReportError_i8_array_ref_d68e(
                c"layout JSON: ".as_ptr() as *const [i8; 14],
                context,
                c": C++ class name \"".as_ptr() as *const [i8; 19],
                cpp_name,
                c"\" is not fully qualified".as_ptr() as *const [i8; 25],
            );
            return rt::nothing();
        };
    }
    string::substr(ret, cpp_name, separator.wrapping_add(2), usize::MAX);
}

// Torque has no nested types: the C++ type Foo::Bar is FooBar in Torque.
pub unsafe fn TorqueNameFromClassScopedName(ret: *mut string, name: *mut string) {
    let mut pos: usize = 0;
    while {
        pos = string::find_i8_ptr_usize_const(name, c"::".as_ptr(), 0);
        pos
    } != usize::MAX
    {
        string::erase_usize(name, pos, 2);
    }
    string::__Cr_ctor_string_ref_c350e(ret, name);
}

pub unsafe fn TorqueBitFieldStructName(ret: *mut string, storage: *const JsonObject, context: *const string) {
    {
        rt::temp!(t_2, string);
        rt::temp!(t_1, string);
        TorqueNameFromClassScopedName(ret, {
            string::__Cr_ctor_string_ref_366d5(
                t_1.p(),
                rt::ok!(RequireString(
                    storage,
                    {
                        string::ctor_0(t_2.p(), c"name".as_ptr(), rt::zeroed!(allocator_i8));
                        t_2.live()
                    },
                    context
                )),
            );
            t_1.live()
        });
    }
}

// Map primitive C++ types to their Torque representation. Torque already knows
// all other class, struct, and namespace-scope alias names.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrimitiveTypeName {
    pub cpp: *const i8,
    pub torque: *const i8,
}

pub static kPrimitiveTypeNames: rt::Const<[PrimitiveTypeName; 15]> = rt::Const::new([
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

// Class templates the layout JSON may name a tagged slot by, mapped to the
// Torque type of their instantiations. Torque has no generic class types, so
// the mapping targets the common base class: every CppGCManaged<T> is a
// CppGCManagedBase, and T is a C++ payload type rather than a heap object.
// Must be kept in sync with _CLASS_TEMPLATE_ARGUMENTS in
// tools/metagen/layout_extract.py; both sides error on an unknown name.
pub static kClassTemplateNames: rt::Const<[PrimitiveTypeName; 1]> =
    rt::Const::new([PrimitiveTypeName { cpp: c"CppGCManaged".as_ptr(), torque: c"CppGCManagedBase".as_ptr() }]);

// Instantiations Torque refines past that base class, keyed by the
// fully-qualified payload. An instantiation with no entry here falls back to
// kClassTemplateNames.
pub static kClassTemplateInstantiations: rt::Const<[PrimitiveTypeName; 2]> = rt::Const::new([
    PrimitiveTypeName {
        cpp: c"CppGCManaged<v8::internal::wasm::NativeModule>".as_ptr(),
        torque: c"ManagedWasmNativeModule".as_ptr(),
    },
    PrimitiveTypeName {
        cpp: c"CppGCManaged<v8::internal::BackingStore>".as_ptr(),
        torque: c"ManagedBackingStore".as_ptr(),
    },
]);

// Tagged types the two languages agree on but spell differently. The Torque
// spelling may be namespace-qualified.
//
// JSCallable is the widest C++ approximation of Torque's Callable: C++ cannot
// say "a JSProxy or JSObject with the callable bit set", so it names JSProxy
// and JSObject outright. A slot typed JSCallable holds a Callable.
// TODO(jgruber): Give C++ a precise Callable type (with the appropriate
// subtyping and cast helpers) so this entry can go away.
//
// IteratorRecord is nested in its owning class because the CSA struct already
// claims v8::internal::IteratorRecord.
// TODO(jgruber): Resolve the name clash with the CSA struct so the C++ and
// Torque IteratorRecord can share a name and this entry can go away.
pub static kTaggedTypeNames: rt::Const<[PrimitiveTypeName; 2]> = rt::Const::new([
    PrimitiveTypeName { cpp: c"JSCallable".as_ptr(), torque: c"Callable".as_ptr() },
    PrimitiveTypeName { cpp: c"IteratorRecord".as_ptr(), torque: c"iterator::IteratorRecord".as_ptr() },
]);

// Convert a base::BitField alias name to a Torque field name.
//
// Torque derives the C++ alias name from the Torque field name: CamelifyString
// plus "Bit" for a single bit and "Bits" for more (see
// ImplementationVisitor::GenerateBitFields). The layout JSON records the C++
// name, so reverse that conversion and check that converting back produces
// the original C++ name (e.g. "IsJSObjectBit" fails this check).
pub unsafe fn TorqueBitFieldName(
    ret: *mut string,
    cpp_name: *const string,
    mut num_bits: usize,
    context: *const string,
) {
    let mut suffix = rt::room!(string);
    string::ctor_0(
        &raw mut suffix,
        if num_bits == 1 { c"Bit".as_ptr() } else { c"Bits".as_ptr() },
        rt::zeroed!(allocator_i8),
    );
    let _suffix = rt::guard(&raw mut suffix);
    if string::size(cpp_name) <= string::size(&raw const suffix)
        || string::compare_usize_usize_string_ref_const(
            cpp_name,
            string::size(cpp_name).wrapping_sub(string::size(&raw const suffix)),
            string::size(&raw const suffix),
            &raw const suffix,
        ) != 0
    {
        {
            ReportError_i8_array_ref_5cbd(
                c"layout JSON: ".as_ptr() as *const [i8; 14],
                context,
                c": bit field \"".as_ptr() as *const [i8; 14],
                cpp_name,
                c"\" of ".as_ptr() as *const [i8; 6],
                &raw mut num_bits,
                c" bit(s) does not end in \"".as_ptr() as *const [i8; 26],
                &raw const suffix,
                c"\"".as_ptr() as *const [i8; 2],
            );
            return rt::nothing();
        };
    }
    {
        rt::temp!(t_1, string);
        SnakeifyString(ret, {
            string::substr(t_1.p(), cpp_name, 0, string::size(cpp_name).wrapping_sub(string::size(&raw const suffix)));
            t_1.live()
        });
    }
    let _name = rt::guard(ret);
    if {
        rt::temp!(t_3, string);
        rt::temp!(t_2, string);
        !op_eq_i8_char_traits_i8_allocator_i8_string_ref(
            {
                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                    t_2.p(),
                    {
                        CamelifyString(t_3.p(), ret);
                        t_3.live()
                    },
                    &raw const suffix,
                );
                t_2.live()
            },
            cpp_name,
        )
    } {
        {
            rt::temp!(t_4, string);
            {
                ReportError_i8_array_ref_2e55(
                    c"layout JSON: ".as_ptr() as *const [i8; 14],
                    context,
                    c": bit field \"".as_ptr() as *const [i8; 14],
                    cpp_name,
                    c"\" cannot be derived from a Torque field name; \"".as_ptr() as *const [i8; 48],
                    ret,
                    c"\" would be written \"".as_ptr() as *const [i8; 21],
                    {
                        CamelifyString(t_4.p(), ret);
                        t_4.live()
                    },
                    &raw const suffix,
                    c"\"".as_ptr() as *const [i8; 2],
                );
                return rt::nothing();
            }
        }
    }
    _name.forget();
}

pub unsafe fn TorqueTypeName(ret: *mut string, cpp_name: *const string) {
    for entry in rt::each_in(kPrimitiveTypeNames.p()) {
        if op_eq_i8_char_traits_i8_allocator_i8(cpp_name, (*entry).cpp) {
            string::ctor_0(ret, (*entry).torque, rt::zeroed!(allocator_i8));
            return;
        }
    }
    for entry in rt::each_in(kClassTemplateNames.p()) {
        if op_eq_i8_char_traits_i8_allocator_i8(cpp_name, (*entry).cpp) {
            string::ctor_0(ret, (*entry).torque, rt::zeroed!(allocator_i8));
            return;
        }
    }
    for entry in rt::each_in(kTaggedTypeNames.p()) {
        if op_eq_i8_char_traits_i8_allocator_i8(cpp_name, (*entry).cpp) {
            string::ctor_0(ret, (*entry).torque, rt::zeroed!(allocator_i8));
            return;
        }
    }
    string::__Cr_ctor_string_ref_366d5(ret, cpp_name);
}

// Split a possibly namespace-qualified Torque type name into its qualification
// and its identifier.
pub unsafe fn SplitQualification(ret: *mut vector_string, name: *mut string) {
    *ret = vector_string::__Cr_new_47bef();
    let _namespaces = rt::guard(ret);
    let mut start: usize = 0;
    let mut sep = string::find_i8_ptr_usize_const(name, c"::".as_ptr(), 0);
    while sep != usize::MAX {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_dcb97(ret, {
                string::substr(t_1.p(), name, start, sep.wrapping_sub(start));
                t_1.live()
            });
        }
        start = sep.wrapping_add(2);
        sep = string::find_i8_ptr_usize_const(name, c"::".as_ptr(), start);
    }
    if !vector_string::__Cr_empty_const_5d452(ret) {
        {
            rt::temp!(t_2, string);
            string::__Cr_op_assign_string_ref_7549b(name, {
                string::substr(t_2.p(), name, start, usize::MAX);
                t_2.live()
            })
        };
    }
    _namespaces.forget();
}

// Metagen preserves V8_TQ_* annotations without interpreting them. Define their
// syntax and valid locations here.
pub type AnnotationOn = i32;
pub mod annotation_on {
    pub const kField: i32 = 0;
    pub const kTail: i32 = 1;
    pub const kClass: i32 = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnnotationSpec {
    pub name: *const i8,
    pub takes_argument: bool,
    pub on: AnnotationOn,
}

pub static kAnnotations: rt::Const<[AnnotationSpec; 9]> = rt::Const::new([
    AnnotationSpec { name: c"V8_TQ_CONST".as_ptr(), takes_argument: false, on: annotation_on::kField },
    AnnotationSpec { name: c"V8_TQ_RELAXED".as_ptr(), takes_argument: false, on: annotation_on::kField },
    AnnotationSpec { name: c"V8_TQ_ACQ_REL".as_ptr(), takes_argument: false, on: annotation_on::kField },
    AnnotationSpec { name: c"V8_TQ_CUSTOM_WEAK".as_ptr(), takes_argument: false, on: annotation_on::kField },
    AnnotationSpec { name: c"V8_TQ_NAME".as_ptr(), takes_argument: true, on: annotation_on::kField },
    AnnotationSpec { name: c"V8_TQ_EXTENT_NAME".as_ptr(), takes_argument: true, on: annotation_on::kField },
    AnnotationSpec { name: c"V8_TQ_TYPE".as_ptr(), takes_argument: true, on: annotation_on::kField },
    AnnotationSpec { name: c"V8_TQ_TAIL_LENGTH".as_ptr(), takes_argument: true, on: annotation_on::kClass },
    AnnotationSpec { name: c"V8_TQ_NO_TAIL".as_ptr(), takes_argument: false, on: annotation_on::kClass },
]);

// Tails accept field annotations except fixed-array extents.
pub unsafe fn AnnotationAllowedOn(spec_: AnnotationSpec, on: AnnotationOn) -> bool {
    if spec_.on == on {
        return true;
    }
    on == annotation_on::kTail
        && spec_.on == annotation_on::kField
        && !op_eq_i8_char_traits_i8_1(
            string_view::__Cr_new_i8_ptr_5b92d(spec_.name),
            string_view { __data_: c"V8_TQ_EXTENT_NAME".as_ptr(), __size_: 17 },
        )
}

pub unsafe fn FindAnnotation(
    record: *const JsonObject,
    name: string_view,
    context: *const string,
) -> *const JsonObject {
    let list: *const JsonValue = {
        rt::temp!(t_1, string);
        Lookup(record, {
            string::ctor_0(t_1.p(), c"annotations".as_ptr(), rt::zeroed!(allocator_i8));
            t_1.live()
        })
    };
    if list.is_null() {
        return std::ptr::null::<JsonObject>();
    }
    if !JsonValue::IsArray(list) {
        {
            ReportError_i8_array_ref_dab9(
                c"layout JSON: ".as_ptr() as *const [i8; 14],
                context,
                c": \"annotations\" is not an array".as_ptr() as *const [i8; 32],
            );
            return rt::nothing();
        };
    }
    let range_1: *const JsonArray = JsonValue::ToArray_const(list);
    for entry in rt::each(JsonArray::begin_const(range_1).__i_, JsonArray::end_const(range_1).__i_) {
        if !JsonValue::IsObject(entry) {
            {
                ReportError_i8_array_ref_fb9a(
                    c"layout JSON: ".as_ptr() as *const [i8; 14],
                    context,
                    c": annotation is not an object".as_ptr() as *const [i8; 30],
                );
                return rt::nothing();
            };
        }
        let annotation: *const JsonObject = JsonValue::ToObject_const(entry);
        if {
            rt::temp!(t_2, string);
            op_eq_i8_char_traits_i8_1(
                name,
                string::to_string_view(rt::ok!(RequireString(
                    annotation,
                    {
                        string::ctor_0(t_2.p(), c"name".as_ptr(), rt::zeroed!(allocator_i8));
                        t_2.live()
                    },
                    context
                ))),
            )
        } {
            return annotation;
        }
    }
    std::ptr::null::<JsonObject>()
}

pub unsafe fn HasAnnotation(record: *const JsonObject, name: string_view, context: *const string) -> bool {
    !rt::ok!(FindAnnotation(record, name, context)).is_null()
}

pub unsafe fn AnnotationArgument(
    record: *const JsonObject,
    name: string_view,
    context: *const string,
) -> *const string {
    let annotation = rt::ok!(FindAnnotation(record, name, context));
    if annotation.is_null() {
        return std::ptr::null::<string>();
    }
    {
        rt::temp!(t_1, string);
        rt::ok!(RequireString(
            annotation,
            {
                string::ctor_0(t_1.p(), c"arg".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            },
            context
        ))
    }
}

// Reject unknown and misplaced annotations instead of silently dropping them.
pub unsafe fn ValidateAnnotations(record: *const JsonObject, on: AnnotationOn, context: *const string) {
    let list: *const JsonValue = {
        rt::temp!(t_1, string);
        Lookup(record, {
            string::ctor_0(t_1.p(), c"annotations".as_ptr(), rt::zeroed!(allocator_i8));
            t_1.live()
        })
    };
    if list.is_null() {
        return;
    }
    if !JsonValue::IsArray(list) {
        {
            ReportError_i8_array_ref_dab9(
                c"layout JSON: ".as_ptr() as *const [i8; 14],
                context,
                c": \"annotations\" is not an array".as_ptr() as *const [i8; 32],
            );
            return rt::nothing();
        };
    }
    let range_1: *const JsonArray = JsonValue::ToArray_const(list);
    for entry in rt::each(JsonArray::begin_const(range_1).__i_, JsonArray::end_const(range_1).__i_) {
        if !JsonValue::IsObject(entry) {
            {
                ReportError_i8_array_ref_fb9a(
                    c"layout JSON: ".as_ptr() as *const [i8; 14],
                    context,
                    c": annotation is not an object".as_ptr() as *const [i8; 30],
                );
                return rt::nothing();
            };
        }
        let annotation: *const JsonObject = JsonValue::ToObject_const(entry);
        let name: *const string = {
            rt::temp!(t_2, string);
            rt::ok!(RequireString(
                annotation,
                {
                    string::ctor_0(t_2.p(), c"name".as_ptr(), rt::zeroed!(allocator_i8));
                    t_2.live()
                },
                context
            ))
        };
        let mut spec_: *const AnnotationSpec = std::ptr::null::<AnnotationSpec>();
        for candidate in rt::each_in(kAnnotations.p()) {
            if op_eq_i8_char_traits_i8_allocator_i8(name, (*candidate).name) {
                spec_ = candidate;
                break;
            }
        }
        if spec_.is_null() {
            {
                ReportError_i8_array_ref_4dd3(
                    c"layout JSON: ".as_ptr() as *const [i8; 14],
                    context,
                    c": unknown annotation ".as_ptr() as *const [i8; 22],
                    name,
                );
                return rt::nothing();
            };
        }
        if !AnnotationAllowedOn(*spec_, on) {
            {
                ReportError_i8_array_ref_7e6d(
                    c"layout JSON: ".as_ptr() as *const [i8; 14],
                    context,
                    c": ".as_ptr() as *const [i8; 3],
                    name,
                    c" is not allowed here".as_ptr() as *const [i8; 21],
                );
                return rt::nothing();
            };
        }
        let has_argument: bool = {
            rt::temp!(t_3, string);
            !Lookup(annotation, {
                string::ctor_0(t_3.p(), c"arg".as_ptr(), rt::zeroed!(allocator_i8));
                t_3.live()
            })
            .is_null()
        };
        if has_argument != (*spec_).takes_argument {
            {
                ReportError_i8_array_ref_0290(
                    c"layout JSON: ".as_ptr() as *const [i8; 14],
                    context,
                    c": ".as_ptr() as *const [i8; 3],
                    name,
                    if (*spec_).takes_argument {
                        c" needs an argument".as_ptr() as *const [i8; 19]
                    } else {
                        c" takes no argument".as_ptr() as *const [i8; 19]
                    },
                );
                return rt::nothing();
            };
        }
    }
}

pub unsafe fn TorqueClassName(ret: *mut string, record: *const JsonObject) {
    let cpp_name: *const string = {
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        rt::ok!(RequireString(
            record,
            {
                string::ctor_0(t_1.p(), c"cpp_name".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            },
            {
                string::ctor_0(t_2.p(), c"class".as_ptr(), rt::zeroed!(allocator_i8));
                t_2.live()
            }
        ))
    };
    rt::ok!(TorqueClassNameFromCppName(ret, cpp_name, cpp_name));
}

pub unsafe fn TorqueFieldName(ret: *mut string, record: *const JsonObject, context: *const string) {
    let override_ =
        rt::ok!(AnnotationArgument(record, string_view { __data_: c"V8_TQ_NAME".as_ptr(), __size_: 10 }, context));
    if !override_.is_null() {
        if string::empty(override_) {
            {
                ReportError_i8_array_ref_15ac(
                    c"layout JSON: ".as_ptr() as *const [i8; 14],
                    context,
                    c": V8_TQ_NAME is empty".as_ptr() as *const [i8; 22],
                );
                return rt::nothing();
            };
        }
        string::__Cr_ctor_string_ref_366d5(ret, override_);
        return;
    }
    {
        rt::temp!(t_1, string);
        string::__Cr_ctor_string_ref_366d5(
            ret,
            rt::ok!(RequireString(
                record,
                {
                    string::ctor_0(t_1.p(), c"cpp_name".as_ptr(), rt::zeroed!(allocator_i8));
                    t_1.live()
                },
                context
            )),
        );
    }
    let _name = rt::guard(ret);
    while !string::empty(ret) && *string::back(ret) as u8 == b'_' {
        string::pop_back(ret);
    }
    if string::empty(ret) {
        {
            ReportError_i8_array_ref_1e44(
                c"layout JSON: ".as_ptr() as *const [i8; 14],
                context,
                c": C++ field name maps to an empty Torque name".as_ptr() as *const [i8; 46],
            );
            return rt::nothing();
        };
    }
    _name.forget();
}

// Compare C++ storage and Torque field types by representation category.
pub type StorageCategory = i32;
pub mod storage_category {
    pub const kTagged: i32 = 0;
    pub const kProtectedTagged: i32 = 1;
    pub const kTrustedPointer: i32 = 2;
    pub const kExternalPointer: i32 = 3;
    pub const kCppHeapPointer: i32 = 4;
    pub const kScalar: i32 = 5;
}

pub unsafe fn CategoryName(category: StorageCategory) -> string_view {
    match category {
        storage_category::kTagged => return string_view { __data_: c"tagged".as_ptr(), __size_: 6 },
        storage_category::kProtectedTagged => {
            return string_view { __data_: c"protected tagged".as_ptr(), __size_: 16 };
        }
        storage_category::kTrustedPointer => return string_view { __data_: c"trusted pointer".as_ptr(), __size_: 15 },
        storage_category::kExternalPointer => {
            return string_view { __data_: c"external pointer".as_ptr(), __size_: 16 };
        }
        storage_category::kCppHeapPointer => return string_view { __data_: c"cpp-heap pointer".as_ptr(), __size_: 16 },
        storage_category::kScalar => return string_view { __data_: c"scalar".as_ptr(), __size_: 6 },
        _ => {}
    }
    rt::unreachable()
}

pub unsafe fn IsBitFieldKind(kind: *const string) -> bool {
    op_eq_i8_char_traits_i8_allocator_i8(kind, c"bitfield".as_ptr())
        || op_eq_i8_char_traits_i8_allocator_i8(kind, c"smi_bitfield".as_ptr())
}

pub unsafe fn CategoryOfStorageKind(kind: *const string) -> optional_StorageCategory {
    if op_eq_i8_char_traits_i8_allocator_i8(kind, c"tagged".as_ptr())
        || op_eq_i8_char_traits_i8_allocator_i8(kind, c"smi_bitfield".as_ptr())
    {
        return optional_StorageCategory::new_StorageCategory_0(storage_category::kTagged);
    }
    if op_eq_i8_char_traits_i8_allocator_i8(kind, c"protected_tagged".as_ptr()) {
        return optional_StorageCategory::new_StorageCategory_0(storage_category::kProtectedTagged);
    }
    if op_eq_i8_char_traits_i8_allocator_i8(kind, c"trusted_pointer".as_ptr()) {
        return optional_StorageCategory::new_StorageCategory_0(storage_category::kTrustedPointer);
    }
    if op_eq_i8_char_traits_i8_allocator_i8(kind, c"external_pointer".as_ptr()) {
        return optional_StorageCategory::new_StorageCategory_0(storage_category::kExternalPointer);
    }
    if op_eq_i8_char_traits_i8_allocator_i8(kind, c"cpp_heap_pointer".as_ptr()) {
        return optional_StorageCategory::new_StorageCategory_0(storage_category::kCppHeapPointer);
    }
    if op_eq_i8_char_traits_i8_allocator_i8(kind, c"int".as_ptr())
        || op_eq_i8_char_traits_i8_allocator_i8(kind, c"enum".as_ptr())
        || op_eq_i8_char_traits_i8_allocator_i8(kind, c"bool".as_ptr())
        || op_eq_i8_char_traits_i8_allocator_i8(kind, c"unaligned".as_ptr())
        || op_eq_i8_char_traits_i8_allocator_i8(kind, c"struct".as_ptr())
        || op_eq_i8_char_traits_i8_allocator_i8(kind, c"bitfield".as_ptr())
        || op_eq_i8_char_traits_i8_allocator_i8(kind, c"js_dispatch_handle".as_ptr())
    {
        return optional_StorageCategory::new_StorageCategory_0(storage_category::kScalar);
    }
    optional_StorageCategory::new(nullopt)
}

pub unsafe fn CategoryOfTorqueType(type_: *const Type) -> StorageCategory {
    // Check specific pointer types before the general tagged category.
    if ((**(type_ as *const *const Type_vtable)).IsSubtypeOf)(type_, rt::ok!(TypeOracle::GetProtectedPointerType())) {
        return storage_category::kProtectedTagged;
    }
    if ((**(type_ as *const *const Type_vtable)).IsSubtypeOf)(type_, rt::ok!(TypeOracle::GetTrustedPointerType())) {
        return storage_category::kTrustedPointer;
    }
    if ((**(type_ as *const *const Type_vtable)).IsSubtypeOf)(type_, rt::ok!(TypeOracle::GetExternalPointerType())) {
        return storage_category::kExternalPointer;
    }
    if ((**(type_ as *const *const Type_vtable)).IsSubtypeOf)(type_, rt::ok!(TypeOracle::GetCppHeapPointerType())) {
        return storage_category::kCppHeapPointer;
    }
    if ((**(type_ as *const *const Type_vtable)).IsSubtypeOf)(type_, rt::ok!(TypeOracle::GetTaggedType())) {
        return storage_category::kTagged;
    }
    storage_category::kScalar
}

pub unsafe fn SynchronizationName(synchronization: FieldSynchronization) -> string_view {
    match synchronization {
        field_synchronization::kNone => return string_view { __data_: c"none".as_ptr(), __size_: 4 },
        field_synchronization::kRelaxed => return string_view { __data_: c"relaxed".as_ptr(), __size_: 7 },
        field_synchronization::kAcquireRelease => {
            return string_view { __data_: c"acquire_release".as_ptr(), __size_: 15 };
        }
        _ => {}
    }
    rt::unreachable()
}

pub unsafe fn ConstantIndexExtent(field: *const Field) -> optional_usize {
    if !optional_ClassFieldIndexInfo::to_bool(&raw const (*field).index) || !(*field).index_is_constant {
        return optional_usize::__Cr_new_nullopt_t_8d86b(nullopt);
    }
    let literal = IntegerLiteralExpression::DynamicCast(
        (*optional_ClassFieldIndexInfo::op_arrow_const(&raw const (*field).index)).expr as *mut AstNode,
    );
    if literal.is_null() {
        return optional_usize::__Cr_new_nullopt_t_8d86b(nullopt);
    }
    (*literal).value.TryTo_usize()
}

pub unsafe fn TypeExpressionKey(ret: *mut string, type_: *mut TypeExpression) {
    let basic = BasicTypeExpression::DynamicCast(type_ as *mut AstNode);
    if !basic.is_null() {
        rt::large!(s, stringstream);
        stringstream::ctor(s);
        let _s = rt::guard(s);
        let range_1: *mut vector_string = &raw mut (*basic).namespace_qualification;
        for ns in rt::each(vector_string::__Cr_begin_723fd(range_1).__i_, vector_string::__Cr_end_98c2f(range_1).__i_) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8((s as *mut u8).add(16) as *mut ostream, ns),
                c"::".as_ptr(),
            );
        }
        op_shl_i8_char_traits_i8_allocator_i8(
            (s as *mut u8).add(16) as *mut ostream,
            &raw const (*(*basic).name).value,
        );
        if !vector_TypeExpression_ptr::empty(&raw const (*basic).generic_arguments) {
            op_shl_char_traits_i8_i8_ptr((s as *mut u8).add(16) as *mut ostream, c"<".as_ptr());
            let mut first: bool = true;
            let range_2: *mut vector_TypeExpression_ptr = &raw mut (*basic).generic_arguments;
            for argument in
                rt::values(vector_TypeExpression_ptr::begin(range_2).__i_, vector_TypeExpression_ptr::end(range_2).__i_)
            {
                if !first {
                    op_shl_char_traits_i8_i8_ptr((s as *mut u8).add(16) as *mut ostream, c",".as_ptr());
                }
                first = false;
                {
                    rt::temp!(t_1, string);
                    op_shl_i8_char_traits_i8_allocator_i8((s as *mut u8).add(16) as *mut ostream, {
                        rt::ok!(TypeExpressionKey(t_1.p(), argument));
                        t_1.live()
                    })
                };
            }
            op_shl_char_traits_i8_i8_ptr((s as *mut u8).add(16) as *mut ostream, c">".as_ptr());
        }
        stringstream::str__const(ret, s);
        return;
    }
    if !UnionTypeExpression::DynamicCast(type_ as *mut AstNode).is_null() {
        let mut members = vector_string::__Cr_new_47bef();
        let _members = rt::guard(&raw mut members);
        rt::ok!(FlattenUnion(type_, &raw mut members));
        sort___wrap_iter_string_ptr(
            vector_string::__Cr_begin_723fd(&raw mut members),
            vector_string::__Cr_end_98c2f(&raw mut members),
        );
        rt::large!(s, stringstream);
        stringstream::ctor(s);
        let _s_2 = rt::guard(s);
        let mut i: usize = 0;
        while i < vector_string::__Cr_size_const_63bba(&raw const members) {
            if i > 0 {
                op_shl_char_traits_i8_i8_ptr((s as *mut u8).add(16) as *mut ostream, c"|".as_ptr());
            }
            op_shl_i8_char_traits_i8_allocator_i8(
                (s as *mut u8).add(16) as *mut ostream,
                vector_string::__Cr_op_index_usize_17402(&raw mut members, i),
            );
            i = i.wrapping_add(1);
        }
        stringstream::str__const(ret, s);
        return;
    }
    {
        torque_ReportError_i8_array_ref_i8_array_ref_95_c4516(c"layout JSON: field type uses an expression form TypeExpressionKey does not support, so it cannot be compared".as_ptr() as *const [i8; 109]);
        return rt::nothing();
    }
}

pub unsafe fn FlattenUnion(type_: *mut TypeExpression, members: *mut vector_string) {
    let u = UnionTypeExpression::DynamicCast(type_ as *mut AstNode);
    if !u.is_null() {
        rt::ok!(FlattenUnion((*u).a, members));
        rt::ok!(FlattenUnion((*u).b, members));
        return;
    }
    {
        rt::temp!(t_1, string);
        vector_string::__Cr_push_back_string_ref_dcb97(members, {
            rt::ok!(TypeExpressionKey(t_1.p(), type_));
            t_1.live()
        });
    }
}

// Build comparison keys for array extent expressions. Reject unsupported
// forms so two unreadable extents cannot compare equal.
pub unsafe fn ExpressionKey(ret: *mut string, expr: *mut Expression) {
    let literal = IntegerLiteralExpression::DynamicCast(expr as *mut AstNode);
    if !literal.is_null() {
        rt::large!(s, stringstream);
        stringstream::ctor(s);
        let _s = rt::guard(s);
        // Extents are non-negative; IntegerLiteral::ToString is not linked
        // into torque.
        if (*literal).value.is_negative() {
            op_shl_char_traits_i8_i8_ptr((s as *mut u8).add(16) as *mut ostream, c"-".as_ptr());
        }
        ostream::op_shl_usize((s as *mut u8).add(16) as *mut ostream, (*literal).value.absolute_value());
        stringstream::str__const(ret, s);
        return;
    }
    let identifier = IdentifierExpression::DynamicCast(expr as *mut AstNode);
    if !identifier.is_null() {
        rt::large!(s, stringstream);
        stringstream::ctor(s);
        let _s_2 = rt::guard(s);
        let range_1: *mut vector_string = &raw mut (*identifier).namespace_qualification;
        for ns in rt::each(vector_string::__Cr_begin_723fd(range_1).__i_, vector_string::__Cr_end_98c2f(range_1).__i_) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8((s as *mut u8).add(16) as *mut ostream, ns),
                c"::".as_ptr(),
            );
        }
        op_shl_i8_char_traits_i8_allocator_i8(
            (s as *mut u8).add(16) as *mut ostream,
            &raw const (*(*identifier).name).value,
        );
        if !vector_TypeExpression_ptr::empty(&raw const (*identifier).generic_arguments) {
            op_shl_char_traits_i8_i8_ptr((s as *mut u8).add(16) as *mut ostream, c"<".as_ptr());
            let mut first: bool = true;
            let range_2: *mut vector_TypeExpression_ptr = &raw mut (*identifier).generic_arguments;
            for argument in
                rt::values(vector_TypeExpression_ptr::begin(range_2).__i_, vector_TypeExpression_ptr::end(range_2).__i_)
            {
                if !first {
                    op_shl_char_traits_i8_i8_ptr((s as *mut u8).add(16) as *mut ostream, c",".as_ptr());
                }
                first = false;
                {
                    rt::temp!(t_1, string);
                    op_shl_i8_char_traits_i8_allocator_i8((s as *mut u8).add(16) as *mut ostream, {
                        rt::ok!(TypeExpressionKey(t_1.p(), argument));
                        t_1.live()
                    })
                };
            }
            op_shl_char_traits_i8_i8_ptr((s as *mut u8).add(16) as *mut ostream, c">".as_ptr());
        }
        stringstream::str__const(ret, s);
        return;
    }
    let access = FieldAccessExpression::DynamicCast(expr as *mut AstNode);
    if !access.is_null() {
        {
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                ret,
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_2.p(),
                        {
                            rt::ok!(ExpressionKey(t_3.p(), (*access).object));
                            t_3.live()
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
    let call = CallExpression::DynamicCast(expr as *mut AstNode);
    if !call.is_null() {
        rt::large!(s, stringstream);
        stringstream::ctor(s);
        let _s_3 = rt::guard(s);
        // Render binary operators, which parse as calls, in their source form.
        let callee: *const string = &raw const (*(*(*call).callee).name).value;
        if vector_Expression_ptr::size(&raw const (*call).arguments) == 2
            && vector_string::__Cr_empty_const_5d452(&raw const (*(*call).callee).namespace_qualification)
            && vector_TypeExpression_ptr::empty(&raw const (*(*call).callee).generic_arguments)
            && none_of___wrap_iter_const_i8_ptr_Lambda(
                string::begin_const(callee),
                string::end_const(callee),
                ExpressionKey_Lambda { _empty: 0 },
            )
        {
            {
                rt::temp!(t_4, string);
                rt::temp!(t_5, string);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_i8_char_traits_i8_allocator_i8(
                                        op_shl_char_traits_i8_i8_ptr(
                                            (s as *mut u8).add(16) as *mut ostream,
                                            c"(".as_ptr(),
                                        ),
                                        {
                                            rt::ok!(ExpressionKey(
                                                t_4.p(),
                                                *vector_Expression_ptr::op_index(&raw mut (*call).arguments, 0)
                                            ));
                                            t_4.live()
                                        },
                                    ),
                                    c" ".as_ptr(),
                                ),
                                callee,
                            ),
                            c" ".as_ptr(),
                        ),
                        {
                            rt::ok!(ExpressionKey(
                                t_5.p(),
                                *vector_Expression_ptr::op_index(&raw mut (*call).arguments, 1)
                            ));
                            t_5.live()
                        },
                    ),
                    c")".as_ptr(),
                )
            };
            stringstream::str__const(ret, s);
            return;
        }
        {
            rt::temp!(t_6, string);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8((s as *mut u8).add(16) as *mut ostream, {
                    rt::ok!(ExpressionKey(t_6.p(), (*call).callee as *mut Expression));
                    t_6.live()
                }),
                c"(".as_ptr(),
            )
        };
        let mut first: bool = true;
        let range_3: *mut vector_Expression_ptr = &raw mut (*call).arguments;
        for argument in rt::values(vector_Expression_ptr::begin(range_3).__i_, vector_Expression_ptr::end(range_3).__i_)
        {
            if !first {
                op_shl_char_traits_i8_i8_ptr((s as *mut u8).add(16) as *mut ostream, c",".as_ptr());
            }
            first = false;
            {
                rt::temp!(t_7, string);
                op_shl_i8_char_traits_i8_allocator_i8((s as *mut u8).add(16) as *mut ostream, {
                    rt::ok!(ExpressionKey(t_7.p(), argument));
                    t_7.live()
                })
            };
        }
        op_shl_char_traits_i8_i8_ptr((s as *mut u8).add(16) as *mut ostream, c")".as_ptr());
        stringstream::str__const(ret, s);
        return;
    }
    let conditional = ConditionalExpression::DynamicCast(expr as *mut AstNode);
    if !conditional.is_null() {
        {
            rt::temp!(t_13, string);
            rt::temp!(t_12, string);
            rt::temp!(t_11, string);
            rt::temp!(t_14, string);
            rt::temp!(t_10, string);
            rt::temp!(t_9, string);
            rt::temp!(t_15, string);
            rt::temp!(t_8, string);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                ret,
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                        t_8.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_9.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                                        t_10.p(),
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                                t_11.p(),
                                                {
                                                    op_add_i8_char_traits_i8_allocator_i8_3740(
                                                        t_12.p(),
                                                        c"(".as_ptr(),
                                                        {
                                                            rt::ok!(ExpressionKey(t_13.p(), (*conditional).condition));
                                                            t_13.live()
                                                        },
                                                    );
                                                    t_12.live()
                                                },
                                                c" ? ".as_ptr(),
                                            );
                                            t_11.live()
                                        },
                                        {
                                            rt::ok!(ExpressionKey(t_14.p(), (*conditional).if_true));
                                            t_14.live()
                                        },
                                    );
                                    t_10.live()
                                },
                                c" : ".as_ptr(),
                            );
                            t_9.live()
                        },
                        {
                            rt::ok!(ExpressionKey(t_15.p(), (*conditional).if_false));
                            t_15.live()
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
        torque_ReportError_i8_array_ref_i8_array_ref_95_6ad30(c"layout JSON: array extent uses an expression form ExpressionKey does not support, so it cannot be compared".as_ptr() as *const [i8; 107]);
        return rt::nothing();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionKey_Lambda {
    pub _empty: u8,
}

impl ExpressionKey_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, c: i8) -> bool { c as u8 == b'_' || isalnum(c as u8 as i32) != 0 }
}

pub unsafe fn IndexKey(ret: *mut string, index: *const ClassFieldIndexInfo) {
    rt::ok!(ExpressionKey(ret, (*index).expr));
    let _result = rt::guard(ret);
    if (*index).optional {
        string::op_add_assign(ret, b'?' as i8);
    }
    _result.forget();
}

// Non-named super types cannot identify a layout-record boundary.
pub unsafe fn TorqueSuperName(ret: *mut string, super_: *mut TypeExpression) {
    let basic = BasicTypeExpression::DynamicCast(super_ as *mut AstNode);
    if basic.is_null() {
        string::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
    } else {
        string::__Cr_ctor_string_ref_366d5(ret, &raw const (*(*basic).name).value);
    }
}

pub unsafe fn FieldKey(ret: *mut string, field: *const ClassFieldExpression) {
    rt::large!(s, stringstream);
    stringstream::ctor(s);
    let _s = rt::guard(s);
    op_shl_i8_char_traits_i8_allocator_i8(
        (s as *mut u8).add(16) as *mut ostream,
        &raw const (*(*field).name_and_type.name).value,
    );
    if __optional_storage_base_ClassFieldIndexInfo::has_value(&raw const (*field).index.base.base.base.base.base) {
        {
            rt::temp!(t_1, string);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr((s as *mut u8).add(16) as *mut ostream, c"[".as_ptr()),
                    {
                        rt::ok!(IndexKey(t_1.p(), optional_ClassFieldIndexInfo::op_deref(&raw const (*field).index)));
                        t_1.live()
                    },
                ),
                c"]".as_ptr(),
            )
        };
    }
    {
        rt::temp!(t_2, string);
        op_shl_i8_char_traits_i8_allocator_i8(
            op_shl_char_traits_i8_i8_ptr((s as *mut u8).add(16) as *mut ostream, c": ".as_ptr()),
            {
                rt::ok!(TypeExpressionKey(t_2.p(), (*field).name_and_type.type_));
                t_2.live()
            },
        )
    };
    if (*field).const_qualified {
        op_shl_char_traits_i8_i8_ptr((s as *mut u8).add(16) as *mut ostream, c" const".as_ptr());
    }
    if (*field).synchronization != field_synchronization::kNone {
        op_shl_i8_char_traits_i8(
            op_shl_char_traits_i8_i8_ptr((s as *mut u8).add(16) as *mut ostream, c" ".as_ptr()),
            SynchronizationName((*field).synchronization),
        );
    }
    if (*field).custom_weak_marking {
        op_shl_char_traits_i8_i8_ptr((s as *mut u8).add(16) as *mut ostream, c" customWeak".as_ptr());
    }
    stringstream::str__const(ret, s);
}

pub unsafe fn LoadLayoutDocument(ret: *mut JsonValue, layout_json_path: *const string) {
    rt::large!(stream, ifstream);
    ifstream::ctor_string_ref(stream, layout_json_path, ios_base::in_);
    let _stream = rt::guard(stream);
    if !ios::good(rt::virtual_base_const::<ifstream, ios>(stream, -3)) {
        {
            torque_ReportError_i8_array_ref_string_ref_i8_array_ref_string_ref_95_79859(
                c"cannot open layout JSON: ".as_ptr() as *const [i8; 26],
                layout_json_path,
            );
            return rt::nothing();
        };
    }
    let mut content = rt::room!(string);
    string::ctor_istreambuf_iterator_i8_0(
        &raw mut content,
        istreambuf_iterator_i8::__Cr_new_istream_ref_b0d17(stream as *mut istream),
        istreambuf_iterator_i8::__Cr_new_c0876(),
        rt::zeroed!(allocator_i8),
    );
    let _content = rt::guard(&raw mut content);
    rt::large!(parse_result, JsonParserResult);
    rt::ok!(ParseJson(parse_result, &raw const content));
    let _parse_result = rt::guard(parse_result);
    if __optional_storage_base_TorqueMessage::__Cr_has_value_const_0aaf2(
        &raw const (*parse_result).error.base.base.base.base.base,
    ) {
        {
            ReportError_i8_array_ref_763a(
                c"layout JSON ".as_ptr() as *const [i8; 13],
                layout_json_path,
                c" is not valid JSON: ".as_ptr() as *const [i8; 21],
                &raw mut (*optional_TorqueMessage::__Cr_op_arrow_a50c7(&raw mut (*parse_result).error)).message,
            );
            return rt::nothing();
        };
    }
    if !JsonValue::IsObject(&raw const (*parse_result).value) {
        {
            ReportError_i8_array_ref_fb14(
                c"layout JSON ".as_ptr() as *const [i8; 13],
                layout_json_path,
                c": expected an object".as_ptr() as *const [i8; 21],
            );
            return rt::nothing();
        };
    }
    let document: *const JsonObject = JsonValue::ToObject(&raw mut (*parse_result).value);
    let version: *const JsonValue = {
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        rt::ok!(Require(
            document,
            {
                string::ctor_0(t_1.p(), c"schema_version".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            },
            {
                string::ctor_0(t_2.p(), c"document".as_ptr(), rt::zeroed!(allocator_i8));
                t_2.live()
            }
        ))
    };
    if !JsonValue::IsNumber(version) || JsonValue::ToNumber(version) != kSupportedSchemaVersion as f64 {
        {
            ReportError_i8_array_ref_8f2d(
                c"layout JSON ".as_ptr() as *const [i8; 13],
                layout_json_path,
                c": unsupported schema version (expected ".as_ptr() as *const [i8; 40],
                kSupportedSchemaVersion_.p(),
                c")".as_ptr() as *const [i8; 2],
            );
            return rt::nothing();
        };
    }
    JsonValue::ctor_JsonValue_ref(ret, &raw mut (*parse_result).value);
}

// Offsets and sizes are valid only for the target configuration that produced
// them. Check it explicitly because a class without a .tq body has no fields
// that could catch a mismatch indirectly.
pub unsafe fn VerifyConfig(document_value: *const JsonValue, layout_json_path: *const string) {
    let config_value: *const JsonValue = {
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        rt::ok!(Require(
            JsonValue::ToObject_const(document_value),
            {
                string::ctor_0(t_1.p(), c"config".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            },
            {
                string::ctor_0(t_2.p(), c"document".as_ptr(), rt::zeroed!(allocator_i8));
                t_2.live()
            }
        ))
    };
    if !JsonValue::IsObject(config_value) {
        {
            ReportError_i8_array_ref_2600(
                c"layout JSON ".as_ptr() as *const [i8; 13],
                layout_json_path,
                c": \"config\" is not an object".as_ptr() as *const [i8; 28],
            );
            return rt::nothing();
        };
    }
    let config: *const JsonObject = JsonValue::ToObject_const(config_value);
    let expectations: [VerifyConfig_Expectation; 5] = [
        VerifyConfig_Expectation { key: c"tagged_size".as_ptr(), expected: TargetArchitecture::TaggedSize() },
        VerifyConfig_Expectation { key: c"pointer_size".as_ptr(), expected: TargetArchitecture::RawPtrSize() },
        VerifyConfig_Expectation {
            key: c"external_pointer_size".as_ptr(),
            expected: TargetArchitecture::ExternalPointerSize(),
        },
        VerifyConfig_Expectation {
            key: c"cpp_heap_pointer_size".as_ptr(),
            expected: TargetArchitecture::CppHeapPointerSize(),
        },
        VerifyConfig_Expectation {
            key: c"trusted_pointer_size".as_ptr(),
            expected: TargetArchitecture::TrustedPointerSize(),
        },
    ];
    for expectation in rt::each_in(&raw const expectations) {
        let mut actual: usize = {
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            rt::ok!(RequireSize(
                config,
                {
                    string::ctor_0(t_3.p(), (*expectation).key, rt::zeroed!(allocator_i8));
                    t_3.live()
                },
                {
                    string::ctor_0(t_4.p(), c"config".as_ptr(), rt::zeroed!(allocator_i8));
                    t_4.live()
                }
            ))
        };
        if actual != (*expectation).expected {
            {
                ReportError_i8_array_ref_fc27(
                    c"layout JSON ".as_ptr() as *const [i8; 13],
                    layout_json_path,
                    c" was harvested with ".as_ptr() as *const [i8; 21],
                    &raw const (*expectation).key,
                    c" ".as_ptr() as *const [i8; 2],
                    &raw mut actual,
                    c", but Torque targets ".as_ptr() as *const [i8; 22],
                    &raw const (*expectation).expected,
                    c": the layout JSON does not match this build configuration".as_ptr() as *const [i8; 58],
                );
                return rt::nothing();
            };
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VerifyConfig_Expectation {
    pub key: *const i8,
    pub expected: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecordIndexes {
    pub by_cpp_name: map_string_const_JsonObject_ptr,
    pub by_torque_name: map_string_const_JsonObject_ptr,
}

impl rt::Destroy for RecordIndexes {
    #[inline(always)]
    unsafe fn destroy(this: *mut RecordIndexes) { RecordIndexes::dtor(this) }
}

impl RecordIndexes {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        map_string_const_JsonObject_ptr::ctor(&raw mut (*this).by_cpp_name);
        map_string_const_JsonObject_ptr::ctor(&raw mut (*this).by_torque_name);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        map_string_const_JsonObject_ptr::dtor(&raw mut (*this).by_torque_name);
        map_string_const_JsonObject_ptr::dtor(&raw mut (*this).by_cpp_name);
    }
}

pub unsafe fn IndexRecords(ret: *mut RecordIndexes, document_value: *const JsonValue) {
    let document: *const JsonObject = JsonValue::ToObject_const(document_value);
    let classes: *const JsonValue = {
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        rt::ok!(Require(
            document,
            {
                string::ctor_0(t_1.p(), c"classes".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            },
            {
                string::ctor_0(t_2.p(), c"document".as_ptr(), rt::zeroed!(allocator_i8));
                t_2.live()
            }
        ))
    };
    if !JsonValue::IsArray(classes) {
        {
            torque_ReportError_i8_array_ref_i8_array_ref_95_9b3e9(
                c"layout JSON: \"classes\" is not an array".as_ptr() as *const [i8; 39]
            );
            return rt::nothing();
        };
    }
    RecordIndexes::ctor(ret);
    let _records = rt::guard(ret);
    let range_1: *const JsonArray = JsonValue::ToArray_const(classes);
    for record in rt::each(JsonArray::begin_const(range_1).__i_, JsonArray::end_const(range_1).__i_) {
        if !JsonValue::IsObject(record) {
            {
                torque_ReportError_i8_array_ref_i8_array_ref_95_db34d(
                    c"layout JSON: class record is not an object".as_ptr() as *const [i8; 43],
                );
                return rt::nothing();
            };
        }
        let object: *const JsonObject = JsonValue::ToObject_const(record);
        let cpp_name: *const string = {
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            rt::ok!(RequireString(
                object,
                {
                    string::ctor_0(t_3.p(), c"cpp_name".as_ptr(), rt::zeroed!(allocator_i8));
                    t_3.live()
                },
                {
                    string::ctor_0(t_4.p(), c"class".as_ptr(), rt::zeroed!(allocator_i8));
                    t_4.live()
                }
            ))
        };
        if !map_string_const_JsonObject_ptr::__Cr_emplace_string_ref_const_JsonObject_ptr_string_ref_JsonObject_ptr_ref_1185_76250(&raw mut (*ret).by_cpp_name, cpp_name, &mut { object }).second {
            { ReportError_i8_array_ref_938d(c"layout JSON: duplicate C++ class record \"".as_ptr() as *const [i8; 42], cpp_name, c"\"".as_ptr() as *const [i8; 2]); return rt::nothing() };
        }
        rt::ok!(ValidateAnnotations(object, annotation_on::kClass, cpp_name));
        let fields: *const JsonValue = {
            rt::temp!(t_5, string);
            Lookup(object, {
                string::ctor_0(t_5.p(), c"fields".as_ptr(), rt::zeroed!(allocator_i8));
                t_5.live()
            })
        };
        if !fields.is_null() && JsonValue::IsArray(fields) {
            let range_2: *const JsonArray = JsonValue::ToArray_const(fields);
            for field in rt::each(JsonArray::begin_const(range_2).__i_, JsonArray::end_const(range_2).__i_) {
                if !JsonValue::IsObject(field) {
                    continue;
                }
                rt::ok!(ValidateAnnotations(JsonValue::ToObject_const(field), annotation_on::kField, cpp_name));
            }
        }
        let tail: *const JsonValue = {
            rt::temp!(t_6, string);
            Lookup(object, {
                string::ctor_0(t_6.p(), c"tail".as_ptr(), rt::zeroed!(allocator_i8));
                t_6.live()
            })
        };
        if !tail.is_null() && JsonValue::IsObject(tail) {
            rt::ok!(ValidateAnnotations(JsonValue::ToObject_const(tail), annotation_on::kTail, cpp_name));
        }
        let mut torque_name = rt::room!(string);
        rt::ok!(TorqueClassName(&raw mut torque_name, object));
        let _torque_name = rt::guard(&raw mut torque_name);
        let mut parts = map_string_const_JsonObject_ptr::__Cr_emplace_string_ref_const_JsonObject_ptr_string_ref_JsonObject_ptr_ref_1185_220c0(&raw mut (*ret).by_torque_name, &raw mut torque_name, &mut { object });
        let torque_it: *mut __map_iterator_34e9 = get_0_8b5d(&raw mut parts);
        let torque_inserted: *mut bool = get_1_cedf(&raw mut parts);
        if !*torque_inserted {
            {
                rt::temp!(t_7, string);
                {
                    ReportError_i8_array_ref_fcc7(
                        c"layout JSON: C++ classes ".as_ptr() as *const [i8; 26],
                        rt::ok!(RequireString(
                            (*__map_iterator_34e9::op_arrow(torque_it)).second,
                            {
                                string::ctor_0(t_7.p(), c"cpp_name".as_ptr(), rt::zeroed!(allocator_i8));
                                t_7.live()
                            },
                            &raw const torque_name
                        )),
                        c" and ".as_ptr() as *const [i8; 6],
                        cpp_name,
                        c" both map to Torque class ".as_ptr() as *const [i8; 27],
                        &raw mut torque_name,
                    );
                    return rt::nothing();
                }
            }
        }
    }
    _records.forget();
}

pub unsafe fn OptionalBool(record: *const JsonObject, key: *const string, context: *const string) -> bool {
    let value = Lookup(record, key);
    if value.is_null() {
        return false;
    }
    if !JsonValue::IsBool(value) {
        {
            ReportError_i8_array_ref_3e1e(
                c"layout JSON: ".as_ptr() as *const [i8; 14],
                context,
                c": key \"".as_ptr() as *const [i8; 8],
                key,
                c"\" is not a boolean".as_ptr() as *const [i8; 19],
            );
            return rt::nothing();
        };
    }
    JsonValue::ToBool(value)
}

pub unsafe fn ReadSynchronization(record: *const JsonObject, context: *const string) -> FieldSynchronization {
    let relaxed =
        rt::ok!(HasAnnotation(record, string_view { __data_: c"V8_TQ_RELAXED".as_ptr(), __size_: 13 }, context));
    let acq_rel =
        rt::ok!(HasAnnotation(record, string_view { __data_: c"V8_TQ_ACQ_REL".as_ptr(), __size_: 13 }, context));
    if relaxed && acq_rel {
        {
            ReportError_i8_array_ref_daca(
                c"layout JSON: ".as_ptr() as *const [i8; 14],
                context,
                c": V8_TQ_RELAXED and V8_TQ_ACQ_REL on the same member".as_ptr() as *const [i8; 53],
            );
            return rt::nothing();
        };
    }
    if relaxed {
        return field_synchronization::kRelaxed;
    }
    if acq_rel {
        return field_synchronization::kAcquireRelease;
    }
    field_synchronization::kNone
}

pub unsafe fn LookupTail(record: *const JsonObject, name: *const string) -> *const JsonObject {
    let tail: *const JsonValue = {
        rt::temp!(t_1, string);
        Lookup(record, {
            string::ctor_0(t_1.p(), c"tail".as_ptr(), rt::zeroed!(allocator_i8));
            t_1.live()
        })
    };
    if tail.is_null() {
        return std::ptr::null::<JsonObject>();
    }
    if !JsonValue::IsObject(tail) {
        {
            ReportError_i8_array_ref_1465(
                c"layout JSON: ".as_ptr() as *const [i8; 14],
                name,
                c": \"tail\" is not an object".as_ptr() as *const [i8; 26],
            );
            return rt::nothing();
        };
    }
    JsonValue::ToObject_const(tail)
}

// How Torque represents the flexible tail, as specified by class annotations.
pub type TailRepresentation = i32;
pub mod tail_representation {
    pub const kNone: i32 = 0;
    pub const kIndexedField: i32 = 1;
    pub const kUnspecified: i32 = 2;
}

pub unsafe fn GetTailRepresentation(
    class_record: *const JsonObject,
    tail_record: *const JsonObject,
    context: *const string,
) -> TailRepresentation {
    let has_length = rt::ok!(HasAnnotation(
        class_record,
        string_view { __data_: c"V8_TQ_TAIL_LENGTH".as_ptr(), __size_: 17 },
        context
    ));
    let no_tail =
        rt::ok!(HasAnnotation(class_record, string_view { __data_: c"V8_TQ_NO_TAIL".as_ptr(), __size_: 13 }, context));
    if has_length && no_tail {
        {
            ReportError_i8_array_ref_02bb(
                c"layout JSON: ".as_ptr() as *const [i8; 14],
                context,
                c": V8_TQ_TAIL_LENGTH and V8_TQ_NO_TAIL are exclusive".as_ptr() as *const [i8; 52],
            );
            return rt::nothing();
        };
    }
    if tail_record.is_null() {
        if has_length || no_tail {
            {
                ReportError_i8_array_ref_93bd(
                    c"layout JSON: ".as_ptr() as *const [i8; 14],
                    context,
                    c": ".as_ptr() as *const [i8; 3],
                    &mut if has_length { c"V8_TQ_TAIL_LENGTH".as_ptr() } else { c"V8_TQ_NO_TAIL".as_ptr() },
                    c" without a flexible array member".as_ptr() as *const [i8; 33],
                );
                return rt::nothing();
            };
        }
        return tail_representation::kNone;
    }
    if has_length {
        return tail_representation::kIndexedField;
    }
    if no_tail { tail_representation::kNone } else { tail_representation::kUnspecified }
}

// Fold C++-only intermediate bases into the first derived class Torque knows.
// Return contributing records from the outermost base to the derived class.
pub unsafe fn local_CollapseCppOnlyBases_Lambda_JsonObject_ref_string_ref_map_string_const_Json_846d8(
    ret: *mut vector_const_JsonObject_ptr,
    record: *const JsonObject,
    name: *const string,
    records_by_cpp_name: *const map_string_const_JsonObject_ptr,
    is_boundary: LayoutImporter_ImportClass_Lambda,
) {
    vector_const_JsonObject_ptr::ctor(
        ret,
        initializer_list_const_JsonObject_ptr {
            __begin_: &[record] as *const [*const JsonObject; 1] as *const *const JsonObject,
            __size_: 1,
        },
    );
    let _groups = rt::guard(ret);
    let mut outermost = record;
    loop {
        let base: *const JsonValue = {
            rt::temp!(t_1, string);
            rt::ok!(Require(
                outermost,
                {
                    string::ctor_0(t_1.p(), c"base".as_ptr(), rt::zeroed!(allocator_i8));
                    t_1.live()
                },
                name
            ))
        };
        if (*base).tag as i32 == JsonValue::IS_NULL as i32 {
            break;
        }
        if !JsonValue::IsString(base) {
            {
                ReportError_i8_array_ref_fc6a(
                    c"layout JSON: ".as_ptr() as *const [i8; 14],
                    name,
                    c": \"base\" is not a string".as_ptr() as *const [i8; 25],
                );
                return rt::nothing();
            };
        }
        if {
            rt::temp!(t_2, string);
            LayoutImporter_ImportClass_Lambda::call(&raw const is_boundary, {
                rt::ok!(TorqueClassNameFromCppName(t_2.p(), JsonValue::ToString(base), name));
                t_2.live()
            })
        } {
            break;
        }
        let parent_it = map_string_const_JsonObject_ptr::find_const(records_by_cpp_name, JsonValue::ToString(base));
        if op_eq___map_const_iterator_52f6_ref(
            parent_it,
            map_string_const_JsonObject_ptr::end_const(records_by_cpp_name),
        ) {
            {
                ReportError_i8_array_ref_d1b0(
                    c"layout JSON: ".as_ptr() as *const [i8; 14],
                    name,
                    c": C++ base ".as_ptr() as *const [i8; 12],
                    JsonValue::ToString(base),
                    c" has no layout record".as_ptr() as *const [i8; 22],
                );
                return rt::nothing();
            };
        }
        outermost = (*__map_const_iterator_52f6::op_arrow(&raw const parent_it)).second;
        if {
            rt::temp!(t_3, string);
            !Lookup(outermost, {
                string::ctor_0(t_3.p(), c"tail".as_ptr(), rt::zeroed!(allocator_i8));
                t_3.live()
            })
            .is_null()
        } {
            {
                ReportError_i8_array_ref_9b26(
                    c"layout JSON: ".as_ptr() as *const [i8; 14],
                    name,
                    c": C++ base ".as_ptr() as *const [i8; 12],
                    JsonValue::ToString(base),
                    c" has a flexible tail".as_ptr() as *const [i8; 21],
                );
                return rt::nothing();
            };
        }
        vector_const_JsonObject_ptr::insert(
            ret,
            __wrap_iter_const_JsonObject_ptr_ptr::new_JsonObject_ptr_ptr_0(vector_const_JsonObject_ptr::begin(ret)),
            &raw const outermost,
        );
    }
    _groups.forget();
}

pub unsafe fn local_CollapseCppOnlyBases_Lambda_JsonObject_ref_string_ref_map_string_const_Json_c159a(
    ret: *mut vector_const_JsonObject_ptr,
    record: *const JsonObject,
    name: *const string,
    records_by_cpp_name: *const map_string_const_JsonObject_ptr,
    is_boundary: LayoutVerifier_VerifyClass_Lambda,
) {
    vector_const_JsonObject_ptr::ctor(
        ret,
        initializer_list_const_JsonObject_ptr {
            __begin_: &[record] as *const [*const JsonObject; 1] as *const *const JsonObject,
            __size_: 1,
        },
    );
    let _groups = rt::guard(ret);
    let mut outermost = record;
    loop {
        let base: *const JsonValue = {
            rt::temp!(t_1, string);
            rt::ok!(Require(
                outermost,
                {
                    string::ctor_0(t_1.p(), c"base".as_ptr(), rt::zeroed!(allocator_i8));
                    t_1.live()
                },
                name
            ))
        };
        if (*base).tag as i32 == JsonValue::IS_NULL as i32 {
            break;
        }
        if !JsonValue::IsString(base) {
            {
                ReportError_i8_array_ref_fc6a(
                    c"layout JSON: ".as_ptr() as *const [i8; 14],
                    name,
                    c": \"base\" is not a string".as_ptr() as *const [i8; 25],
                );
                return rt::nothing();
            };
        }
        if {
            rt::temp!(t_2, string);
            LayoutVerifier_VerifyClass_Lambda::call(&raw const is_boundary, {
                rt::ok!(TorqueClassNameFromCppName(t_2.p(), JsonValue::ToString(base), name));
                t_2.live()
            })
        } {
            break;
        }
        let parent_it = map_string_const_JsonObject_ptr::find_const(records_by_cpp_name, JsonValue::ToString(base));
        if op_eq___map_const_iterator_52f6_ref(
            parent_it,
            map_string_const_JsonObject_ptr::end_const(records_by_cpp_name),
        ) {
            {
                ReportError_i8_array_ref_d1b0(
                    c"layout JSON: ".as_ptr() as *const [i8; 14],
                    name,
                    c": C++ base ".as_ptr() as *const [i8; 12],
                    JsonValue::ToString(base),
                    c" has no layout record".as_ptr() as *const [i8; 22],
                );
                return rt::nothing();
            };
        }
        outermost = (*__map_const_iterator_52f6::op_arrow(&raw const parent_it)).second;
        if {
            rt::temp!(t_3, string);
            !Lookup(outermost, {
                string::ctor_0(t_3.p(), c"tail".as_ptr(), rt::zeroed!(allocator_i8));
                t_3.live()
            })
            .is_null()
        } {
            {
                ReportError_i8_array_ref_9b26(
                    c"layout JSON: ".as_ptr() as *const [i8; 14],
                    name,
                    c": C++ base ".as_ptr() as *const [i8; 12],
                    JsonValue::ToString(base),
                    c" has a flexible tail".as_ptr() as *const [i8; 21],
                );
                return rt::nothing();
            };
        }
        vector_const_JsonObject_ptr::insert(
            ret,
            __wrap_iter_const_JsonObject_ptr_ptr::new_JsonObject_ptr_ptr_0(vector_const_JsonObject_ptr::begin(ret)),
            &raw const outermost,
        );
    }
    _groups.forget();
}

pub unsafe fn RequireFields(group: *const JsonObject, name: *const string) -> *const JsonArray {
    let fields_value: *const JsonValue = {
        rt::temp!(t_1, string);
        rt::ok!(Require(
            group,
            {
                string::ctor_0(t_1.p(), c"fields".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            },
            name
        ))
    };
    if !JsonValue::IsArray(fields_value) {
        {
            ReportError_i8_array_ref_9c23(
                c"layout JSON: ".as_ptr() as *const [i8; 14],
                name,
                c": \"fields\" is not an array".as_ptr() as *const [i8; 27],
            );
            return rt::nothing();
        };
    }
    JsonValue::ToArray_const(fields_value)
}

pub unsafe fn RequireFieldObject(field: *const JsonValue, name: *const string) -> *const JsonObject {
    if !JsonValue::IsObject(field) {
        {
            ReportError_i8_array_ref_fc6a(
                c"layout JSON: ".as_ptr() as *const [i8; 14],
                name,
                c": field is not an object".as_ptr() as *const [i8; 25],
            );
            return rt::nothing();
        };
    }
    JsonValue::ToObject_const(field)
}

pub unsafe fn CollectFields(
    ret: *mut vector_const_JsonObject_ptr,
    groups: *const vector_const_JsonObject_ptr,
    name: *const string,
) {
    *ret = vector_const_JsonObject_ptr::new();
    let _fields = rt::guard(ret);
    for group in rt::values(
        vector_const_JsonObject_ptr::begin_const(groups).__i_,
        vector_const_JsonObject_ptr::end_const(groups).__i_,
    ) {
        let range_2: *const JsonArray = rt::ok!(RequireFields(group, name));
        for field in rt::each(JsonArray::begin_const(range_2).__i_, JsonArray::end_const(range_2).__i_) {
            vector_const_JsonObject_ptr::push_back(ret, &mut rt::ok!(RequireFieldObject(field, name)));
        }
    }
    _fields.forget();
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LayoutVerifier {
    pub classes_by_name_: map_string_const_ClassType_ptr,
    pub records_by_cpp_name_: map_string_const_JsonObject_ptr,
}

impl rt::Destroy for LayoutVerifier {
    #[inline(always)]
    unsafe fn destroy(this: *mut LayoutVerifier) { LayoutVerifier::dtor(this) }
}

impl LayoutVerifier {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        map_string_const_ClassType_ptr::ctor(&raw mut (*this).classes_by_name_);
        map_string_const_JsonObject_ptr::ctor(&raw mut (*this).records_by_cpp_name_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        map_string_const_JsonObject_ptr::dtor(&raw mut (*this).records_by_cpp_name_);
        map_string_const_ClassType_ptr::dtor(&raw mut (*this).classes_by_name_);
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, layout_json_path: *const string) {
        {
            let mut range_1 = rt::room!(vector_const_ClassType_ptr);
            TypeOracle::GetClasses(&raw mut range_1);
            let ___range3 = rt::guard(&raw mut range_1);
            for type_ in rt::values(
                vector_const_ClassType_ptr::begin(&raw mut range_1).__i_,
                vector_const_ClassType_ptr::end(&raw mut range_1).__i_,
            ) {
                *map_string_const_ClassType_ptr::op_index(
                    &raw mut (*this).classes_by_name_,
                    AggregateType::name(type_ as *const AggregateType),
                ) = type_;
            }
        }
        let mut document = rt::room!(JsonValue);
        rt::ok!(LoadLayoutDocument(&raw mut document, layout_json_path));
        let _document = rt::guard(&raw mut document);
        rt::ok!(VerifyConfig(&raw const document, layout_json_path));
        let mut records = rt::room!(RecordIndexes);
        rt::ok!(IndexRecords(&raw mut records, &raw const document));
        let _records = rt::guard(&raw mut records);
        map_string_const_JsonObject_ptr::op_assign(&raw mut (*this).records_by_cpp_name_, &raw mut records.by_cpp_name);
        let mut begin_2 = map_string_const_JsonObject_ptr::begin(&raw mut (*this).records_by_cpp_name_);
        let end_2 = map_string_const_JsonObject_ptr::end(&raw mut (*this).records_by_cpp_name_);
        while op_ne___map_iterator_34e9_ref(begin_2, end_2) {
            let entry: *const pair_const_string_8989 = __map_iterator_34e9::op_deref(&raw const begin_2);
            rt::ok!(Self::VerifyClass(this, (*entry).second));
            __map_iterator_34e9::op_inc(&raw mut begin_2);
        }
    }

    #[inline]
    pub unsafe fn VerifyClass(this: *mut Self, record: *const JsonObject) {
        let mut name = rt::room!(string);
        rt::ok!(TorqueClassName(&raw mut name, record));
        let _name = rt::guard(&raw mut name);
        // The layout JSON also contains classes Torque does not know.
        let it = map_string_const_ClassType_ptr::find(&raw mut (*this).classes_by_name_, &raw const name);
        if op_eq___map_iterator_e026_ref(it, map_string_const_ClassType_ptr::end(&raw mut (*this).classes_by_name_)) {
            return;
        }
        let type_ = (*__map_iterator_e026::op_arrow(&raw const it)).second;
        if !ClassType::IsLayoutDefinedInCpp(type_) {
            return;
        }
        // Classes without a .tq body, such as BigIntBase and Code, have no fields.
        if ClassType::HasUndefinedLayout(type_) {
            return;
        }
        // Skip C++-only bases to find the base declared in Torque.
        let mut groups = rt::room!(vector_const_JsonObject_ptr);
        rt::ok!(local_CollapseCppOnlyBases_Lambda_JsonObject_ref_string_ref_map_string_const_Json_c159a(
            &raw mut groups,
            record,
            &raw const name,
            &raw const (*this).records_by_cpp_name_,
            LayoutVerifier_VerifyClass_Lambda { this_: this }
        ));
        let _groups = rt::guard(&raw mut groups);
        rt::ok!(Self::VerifyBase(this, type_, *vector_const_JsonObject_ptr::front(&raw mut groups), &raw const name));
        rt::ok!(Self::VerifyFields(this, type_, &raw const groups, record, &raw const name));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LayoutVerifier_VerifyClass_Lambda {
    pub this_: *mut LayoutVerifier,
}

impl LayoutVerifier_VerifyClass_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, base: *const string) -> bool {
        map_string_const_ClassType_ptr::count(&raw const (*(*this).this_).classes_by_name_, base) > 0
    }
}

impl LayoutVerifier {
    #[inline]
    pub unsafe fn VerifyBase(this: *mut Self, type_: *const ClassType, record: *const JsonObject, name: *const string) {
        let super_ = ClassType::GetSuperClass(type_);
        let base: *const JsonValue = {
            rt::temp!(t_1, string);
            rt::ok!(Require(
                record,
                {
                    string::ctor_0(t_1.p(), c"base".as_ptr(), rt::zeroed!(allocator_i8));
                    t_1.live()
                },
                name
            ))
        };
        if (*base).tag as i32 == JsonValue::IS_NULL as i32 {
            if !super_.is_null() {
                {
                    rt::temp!(t_2, MessageBuilder);
                    MessageBuilder::Position(
                        {
                            Error_i8_array_ref_8cac(
                                t_2.p(),
                                c"class ".as_ptr() as *const [i8; 7],
                                name,
                                c": C++ layout has no base, Torque extends ".as_ptr() as *const [i8; 42],
                                AggregateType::name(super_ as *const AggregateType),
                            );
                            t_2.live()
                        },
                        ClassType::GetPosition(type_),
                    )
                };
            }
            return;
        }
        if !JsonValue::IsString(base) {
            {
                ReportError_i8_array_ref_fc6a(
                    c"layout JSON: ".as_ptr() as *const [i8; 14],
                    name,
                    c": \"base\" is not a string".as_ptr() as *const [i8; 25],
                );
                return rt::nothing();
            };
        }
        if super_.is_null() {
            {
                rt::temp!(t_3, MessageBuilder);
                MessageBuilder::Position(
                    {
                        Error_i8_array_ref_b1d8(
                            t_3.p(),
                            c"class ".as_ptr() as *const [i8; 7],
                            name,
                            c": C++ layout has base ".as_ptr() as *const [i8; 23],
                            JsonValue::ToString(base),
                            c", Torque has none".as_ptr() as *const [i8; 18],
                        );
                        t_3.live()
                    },
                    ClassType::GetPosition(type_),
                )
            };
            return;
        }
        let mut torque_base = rt::room!(string);
        rt::ok!(TorqueClassNameFromCppName(&raw mut torque_base, JsonValue::ToString(base), name));
        let _torque_base = rt::guard(&raw mut torque_base);
        if !op_eq_i8_char_traits_i8_allocator_i8_string_ref(
            AggregateType::name(super_ as *const AggregateType),
            &raw const torque_base,
        ) {
            {
                rt::temp!(t_4, MessageBuilder);
                MessageBuilder::Position(
                    {
                        Error_i8_array_ref_db8e(
                            t_4.p(),
                            c"class ".as_ptr() as *const [i8; 7],
                            name,
                            c": C++ layout base is ".as_ptr() as *const [i8; 22],
                            JsonValue::ToString(base),
                            c", Torque extends ".as_ptr() as *const [i8; 18],
                            AggregateType::name(super_ as *const AggregateType),
                        );
                        t_4.live()
                    },
                    ClassType::GetPosition(type_),
                )
            };
            return;
        }
        let mut base_size: usize = {
            rt::temp!(t_5, string);
            rt::ok!(RequireSize(
                record,
                {
                    string::ctor_0(t_5.p(), c"base_size".as_ptr(), rt::zeroed!(allocator_i8));
                    t_5.live()
                },
                name
            ))
        };
        let mut super_size = ResidueClass::SingleValue(&rt::ok!(ClassType::size(super_)));
        if !super_size.base.base.base.base.base.__Cr_has_value_const_ae4cb()
            || *optional_usize::__Cr_op_deref_9e926(&raw mut super_size) != base_size
        {
            {
                rt::temp!(t_7, string);
                rt::temp!(t_6, MessageBuilder);
                MessageBuilder::Position(
                    {
                        Error_i8_array_ref_903d(
                            t_6.p(),
                            c"class ".as_ptr() as *const [i8; 7],
                            name,
                            c": sizeof(".as_ptr() as *const [i8; 10],
                            JsonValue::ToString(base),
                            c") is ".as_ptr() as *const [i8; 6],
                            &raw mut base_size,
                            c" in C++, ".as_ptr() as *const [i8; 10],
                            {
                                if super_size.base.base.base.base.base.__Cr_has_value_const_ae4cb() {
                                    to_string_usize(t_7.p(), *optional_usize::__Cr_op_deref_9e926(&raw mut super_size));
                                } else {
                                    string::ctor_0(t_7.p(), c"dynamic".as_ptr(), rt::zeroed!(allocator_i8));
                                }
                                t_7.live()
                            },
                            c" in Torque".as_ptr() as *const [i8; 11],
                        );
                        t_6.live()
                    },
                    ClassType::GetPosition(type_),
                )
            };
        }
    }

    #[inline]
    pub unsafe fn VerifyFields(
        this: *mut Self,
        type_: *const ClassType,
        groups: *const vector_const_JsonObject_ptr,
        record: *const JsonObject,
        name: *const string,
    ) {
        let mut json_fields = rt::room!(vector_const_JsonObject_ptr);
        rt::ok!(CollectFields(&raw mut json_fields, groups, name));
        let _json_fields = rt::guard(&raw mut json_fields);
        let tail_record = rt::ok!(LookupTail(record, name));
        // For an unspecified tail representation, verify the fixed header and
        // require indexed fields after it.
        let tail_representation = rt::ok!(GetTailRepresentation(record, tail_record, name));
        let tail_is_indexed_field: bool = tail_representation == tail_representation::kIndexedField;
        let torque_fields: *const vector_Field = rt::ok!(AggregateType::fields(type_ as *const AggregateType));
        if tail_representation == tail_representation::kNone
            || tail_representation == tail_representation::kIndexedField
        {
            let mut expected_count: usize = vector_const_JsonObject_ptr::size(&raw const json_fields)
                .wrapping_add(if tail_is_indexed_field { 1i32 } else { 0i32 } as usize);
            if vector_Field::size(torque_fields) != expected_count {
                {
                    let mut t_2 = rt::room!(usize);
                    rt::temp!(t_1, MessageBuilder);
                    MessageBuilder::Position(
                        {
                            Error_i8_array_ref_396b(
                                t_1.p(),
                                c"class ".as_ptr() as *const [i8; 7],
                                name,
                                c": C++ layout has ".as_ptr() as *const [i8; 18],
                                &raw mut expected_count,
                                c" field(s), Torque has ".as_ptr() as *const [i8; 23],
                                {
                                    t_2 = vector_Field::size(torque_fields);
                                    &raw mut t_2
                                },
                            );
                            t_1.live()
                        },
                        ClassType::GetPosition(type_),
                    )
                };
                return;
            }
        } else {
            if vector_Field::size(torque_fields) < vector_const_JsonObject_ptr::size(&raw const json_fields) {
                {
                    let mut t_4 = rt::room!(usize);
                    let mut t_5 = rt::room!(usize);
                    rt::temp!(t_3, MessageBuilder);
                    MessageBuilder::Position(
                        {
                            Error_i8_array_ref_109e(
                                t_3.p(),
                                c"class ".as_ptr() as *const [i8; 7],
                                name,
                                c": C++ layout has ".as_ptr() as *const [i8; 18],
                                {
                                    t_4 = vector_const_JsonObject_ptr::size(&raw const json_fields);
                                    &raw mut t_4
                                },
                                c" fixed field(s) before the tail, Torque has only ".as_ptr() as *const [i8; 50],
                                {
                                    t_5 = vector_Field::size(torque_fields);
                                    &raw mut t_5
                                },
                                c" field(s)".as_ptr() as *const [i8; 10],
                            );
                            t_3.live()
                        },
                        ClassType::GetPosition(type_),
                    )
                };
                return;
            }
            let mut i = vector_const_JsonObject_ptr::size(&raw const json_fields);
            while i < vector_Field::size(torque_fields) {
                if !__optional_storage_base_ClassFieldIndexInfo::has_value(
                    &raw const (*vector_Field::op_index_const(torque_fields, i)).index.base.base.base.base.base,
                ) {
                    {
                        rt::temp!(t_6, MessageBuilder);
                        MessageBuilder::Position(
                            {
                                Error_i8_array_ref_71c6(
                                    t_6.p(),
                                    c"class ".as_ptr() as *const [i8; 7],
                                    name,
                                    c": Torque field ".as_ptr() as *const [i8; 16],
                                    &raw const (*vector_Field::op_index_const(torque_fields, i)).name_and_type.name,
                                    c" is not indexed but lies in the C++ flexible tail".as_ptr() as *const [i8; 50],
                                );
                                t_6.live()
                            },
                            (*vector_Field::op_index_const(torque_fields, i)).pos,
                        )
                    };
                    return;
                }
                i = i.wrapping_add(1);
            }
        }
        let mut i: usize = 0;
        while i < vector_const_JsonObject_ptr::size(&raw const json_fields) {
            rt::ok!(Self::VerifyField(
                this,
                name,
                vector_Field::op_index_const(torque_fields, i),
                *vector_const_JsonObject_ptr::op_index(&raw mut json_fields, i)
            ));
            i = i.wrapping_add(1);
        }
        if tail_is_indexed_field {
            rt::ok!(Self::VerifyTail(this, name, vector_Field::back_const(torque_fields), record, tail_record));
        }
        let mut size: usize = {
            rt::temp!(t_7, string);
            rt::ok!(RequireSize(
                record,
                {
                    string::ctor_0(t_7.p(), c"size".as_ptr(), rt::zeroed!(allocator_i8));
                    t_7.live()
                },
                name
            ))
        };
        let mut torque_size = ResidueClass::SingleValue(&rt::ok!(ClassType::size(type_)));
        if !tail_record.is_null() {
            // VerifyTail checks the flexible portion separately.
            if rt::ok!(ClassType::header_size(type_)) != size {
                {
                    let mut t_9 = rt::room!(usize);
                    rt::temp!(t_8, MessageBuilder);
                    MessageBuilder::Position(
                        {
                            Error_i8_array_ref_2433(
                                t_8.p(),
                                c"class ".as_ptr() as *const [i8; 7],
                                name,
                                c": C++ fixed size is ".as_ptr() as *const [i8; 21],
                                &raw mut size,
                                c", Torque header size is ".as_ptr() as *const [i8; 25],
                                {
                                    t_9 = rt::ok!(ClassType::header_size(type_));
                                    &raw mut t_9
                                },
                            );
                            t_8.live()
                        },
                        ClassType::GetPosition(type_),
                    )
                };
            }
        } else if torque_size.base.base.base.base.base.__Cr_has_value_const_ae4cb() {
            if *optional_usize::__Cr_op_deref_9e926(&raw mut torque_size) != size
                || rt::ok!(ClassType::header_size(type_)) != size
            {
                {
                    rt::temp!(t_10, MessageBuilder);
                    MessageBuilder::Position(
                        {
                            Error_i8_array_ref_ccbc(
                                t_10.p(),
                                c"class ".as_ptr() as *const [i8; 7],
                                name,
                                c": sizeof is ".as_ptr() as *const [i8; 13],
                                &raw mut size,
                                c" in C++, ".as_ptr() as *const [i8; 10],
                                optional_usize::__Cr_op_deref_9e926(&raw mut torque_size),
                                c" in Torque".as_ptr() as *const [i8; 11],
                            );
                            t_10.live()
                        },
                        ClassType::GetPosition(type_),
                    )
                };
            }
        } else {
            // A named array extent can leave a fixed C++ layout dynamic in Torque.
            // Its element, offset, and total class size still constrain the field.
            let last_is_named_const_array: bool = !vector_Field::empty(torque_fields)
                && __optional_storage_base_ClassFieldIndexInfo::has_value(
                    &raw const (*vector_Field::back_const(torque_fields)).index.base.base.base.base.base,
                )
                && (*vector_Field::back_const(torque_fields)).index_is_constant
                && !ConstantIndexExtent(vector_Field::back_const(torque_fields))
                    .base
                    .base
                    .base
                    .base
                    .base
                    .__Cr_has_value_const_ae4cb();
            let last_json: *const JsonObject = if vector_const_JsonObject_ptr::empty(&raw const json_fields) {
                std::ptr::null::<JsonObject>()
            } else {
                *vector_const_JsonObject_ptr::back(&raw mut json_fields)
            };
            if !last_is_named_const_array || last_json.is_null() {
                {
                    rt::temp!(t_11, MessageBuilder);
                    MessageBuilder::Position(
                        {
                            Error_i8_array_ref_f1b7(
                                t_11.p(),
                                c"class ".as_ptr() as *const [i8; 7],
                                name,
                                c": C++ layout is fixed-size but the Torque size is dynamic".as_ptr()
                                    as *const [i8; 58],
                            );
                            t_11.live()
                        },
                        ClassType::GetPosition(type_),
                    )
                };
            } else {
                let mut last_offset: usize = {
                    rt::temp!(t_12, string);
                    rt::ok!(RequireSize(
                        last_json,
                        {
                            string::ctor_0(t_12.p(), c"offset".as_ptr(), rt::zeroed!(allocator_i8));
                            t_12.live()
                        },
                        name
                    ))
                };
                let last_size: usize = {
                    rt::temp!(t_13, string);
                    rt::ok!(RequireSize(
                        last_json,
                        {
                            string::ctor_0(t_13.p(), c"size".as_ptr(), rt::zeroed!(allocator_i8));
                            t_13.live()
                        },
                        name
                    ))
                };
                if rt::ok!(ClassType::header_size(type_)) != last_offset || last_offset.wrapping_add(last_size) != size
                {
                    {
                        let mut t_15 = rt::room!(usize);
                        let mut t_16 = rt::room!(usize);
                        rt::temp!(t_14, MessageBuilder);
                        MessageBuilder::Position(
                            {
                                Error_i8_array_ref_3226(
                                    t_14.p(),
                                    c"class ".as_ptr() as *const [i8; 7],
                                    name,
                                    c": the named-constant-extent array must span the C++ layout from ".as_ptr()
                                        as *const [i8; 65],
                                    {
                                        t_15 = rt::ok!(ClassType::header_size(type_));
                                        &raw mut t_15
                                    },
                                    c" to ".as_ptr() as *const [i8; 5],
                                    &raw mut size,
                                    c", but spans ".as_ptr() as *const [i8; 13],
                                    &raw mut last_offset,
                                    c" to ".as_ptr() as *const [i8; 5],
                                    {
                                        t_16 = last_offset.wrapping_add(last_size);
                                        &raw mut t_16
                                    },
                                );
                                t_14.live()
                            },
                            ClassType::GetPosition(type_),
                        )
                    };
                }
            }
        }
    }

    #[inline]
    pub unsafe fn VerifyField(
        this: *mut Self,
        class_name: *const string,
        field: *const Field,
        record: *const JsonObject,
    ) {
        let mut name = rt::room!(string);
        rt::ok!(TorqueFieldName(&raw mut name, record, class_name));
        let _name = rt::guard(&raw mut name);
        let mut context = rt::room!(string);
        {
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_5, string);
            rt::temp!(t_1, string);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                &raw mut context,
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                        t_1.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_2.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                        t_3.p(),
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                                                t_4.p(),
                                                class_name,
                                                c".".as_ptr(),
                                            );
                                            t_4.live()
                                        },
                                        &raw const name,
                                    );
                                    t_3.live()
                                },
                                c" (member ".as_ptr(),
                            );
                            t_2.live()
                        },
                        rt::ok!(RequireString(
                            record,
                            {
                                string::ctor_0(t_5.p(), c"cpp_name".as_ptr(), rt::zeroed!(allocator_i8));
                                t_5.live()
                            },
                            &raw const name
                        )),
                    );
                    t_1.live()
                },
                c")".as_ptr(),
            );
        }
        let _context = rt::guard(&raw mut context);
        if !op_eq_i8_char_traits_i8_allocator_i8_string_ref(&raw const (*field).name_and_type.name, &raw const name) {
            {
                rt::temp!(t_6, MessageBuilder);
                MessageBuilder::Position(
                    {
                        Error_i8_array_ref_b584(
                            t_6.p(),
                            c"field ".as_ptr() as *const [i8; 7],
                            &raw mut context,
                            c": Torque declares ".as_ptr() as *const [i8; 19],
                            &raw const (*field).name_and_type.name,
                            c" here".as_ptr() as *const [i8; 6],
                        );
                        t_6.live()
                    },
                    (*field).pos,
                )
            };
            return;
        }
        if __optional_storage_base_ClassFieldIndexInfo::has_value(&raw const (*field).index.base.base.base.base.base)
            && !(*field).index_is_constant
        {
            {
                rt::temp!(t_7, MessageBuilder);
                MessageBuilder::Position(
                    {
                        Error_i8_array_ref_57c6(
                            t_7.p(),
                            c"field ".as_ptr() as *const [i8; 7],
                            &raw mut context,
                            c": indexed in Torque but a fixed-offset field in C++".as_ptr() as *const [i8; 52],
                        );
                        t_7.live()
                    },
                    (*field).pos,
                )
            };
            return;
        }
        let mut offset: usize = {
            rt::temp!(t_8, string);
            rt::ok!(RequireSize(
                record,
                {
                    string::ctor_0(t_8.p(), c"offset".as_ptr(), rt::zeroed!(allocator_i8));
                    t_8.live()
                },
                &raw const context
            ))
        };
        if !(*field).offset.base.base.base.base.base.__Cr_has_value_const_ae4cb()
            || *optional_usize::__Cr_op_deref_const_9e2d4(&raw const (*field).offset) != offset
        {
            {
                rt::temp!(t_10, string);
                rt::temp!(t_9, MessageBuilder);
                MessageBuilder::Position(
                    {
                        Error_i8_array_ref_d07a(
                            t_9.p(),
                            c"field ".as_ptr() as *const [i8; 7],
                            &raw mut context,
                            c": offset is ".as_ptr() as *const [i8; 13],
                            &raw mut offset,
                            c" in C++, ".as_ptr() as *const [i8; 10],
                            {
                                if (*field).offset.base.base.base.base.base.__Cr_has_value_const_ae4cb() {
                                    to_string_usize(
                                        t_10.p(),
                                        *optional_usize::__Cr_op_deref_const_9e2d4(&raw const (*field).offset),
                                    );
                                } else {
                                    string::ctor_0(t_10.p(), c"dynamic".as_ptr(), rt::zeroed!(allocator_i8));
                                }
                                t_10.live()
                            },
                            c" in Torque".as_ptr() as *const [i8; 11],
                        );
                        t_9.live()
                    },
                    (*field).pos,
                )
            };
        }
        let mut size: usize = {
            rt::temp!(t_11, string);
            rt::ok!(RequireSize(
                record,
                {
                    string::ctor_0(t_11.p(), c"size".as_ptr(), rt::zeroed!(allocator_i8));
                    t_11.live()
                },
                &raw const context
            ))
        };
        let mut extent: usize = 1;
        if {
            rt::temp!(t_12, string);
            !Lookup(record, {
                string::ctor_0(t_12.p(), c"array_extent".as_ptr(), rt::zeroed!(allocator_i8));
                t_12.live()
            })
            .is_null()
        } {
            {
                rt::temp!(t_13, string);
                extent = rt::ok!(RequireSize(
                    record,
                    {
                        string::ctor_0(t_13.p(), c"array_extent".as_ptr(), rt::zeroed!(allocator_i8));
                        t_13.live()
                    },
                    &raw const context
                ));
            }
            if !__optional_storage_base_ClassFieldIndexInfo::has_value(
                &raw const (*field).index.base.base.base.base.base,
            ) || !(*field).index_is_constant
            {
                {
                    rt::temp!(t_14, MessageBuilder);
                    MessageBuilder::Position(
                        {
                            Error_i8_array_ref_ca7b(
                                t_14.p(),
                                c"field ".as_ptr() as *const [i8; 7],
                                &raw mut context,
                                c": a [".as_ptr() as *const [i8; 6],
                                &raw mut extent,
                                c"] array in C++ but not in Torque".as_ptr() as *const [i8; 33],
                            );
                            t_14.live()
                        },
                        (*field).pos,
                    )
                };
            } else {
                let mut torque_extent = ConstantIndexExtent(field);
                if torque_extent.base.base.base.base.base.__Cr_has_value_const_ae4cb()
                    && *optional_usize::__Cr_op_deref_9e926(&raw mut torque_extent) != extent
                {
                    // Torque does not expose the value of a named constant in this AST.
                    {
                        rt::temp!(t_15, MessageBuilder);
                        MessageBuilder::Position(
                            {
                                Error_i8_array_ref_24b5(
                                    t_15.p(),
                                    c"field ".as_ptr() as *const [i8; 7],
                                    &raw mut context,
                                    c": a [".as_ptr() as *const [i8; 6],
                                    &raw mut extent,
                                    c"] array in C++, [".as_ptr() as *const [i8; 18],
                                    optional_usize::__Cr_op_deref_9e926(&raw mut torque_extent),
                                    c"] in Torque".as_ptr() as *const [i8; 12],
                                );
                                t_15.live()
                            },
                            (*field).pos,
                        )
                    };
                }
            }
        } else if __optional_storage_base_ClassFieldIndexInfo::has_value(
            &raw const (*field).index.base.base.base.base.base,
        ) {
            {
                rt::temp!(t_16, MessageBuilder);
                MessageBuilder::Position(
                    {
                        Error_i8_array_ref_a8cc(
                            t_16.p(),
                            c"field ".as_ptr() as *const [i8; 7],
                            &raw mut context,
                            c": indexed in Torque but scalar in C++".as_ptr() as *const [i8; 38],
                        );
                        t_16.live()
                    },
                    (*field).pos,
                )
            };
        }
        let element_size: usize = {
            rt::temp!(t_17, tuple_usize_string);
            *get_0_usize_string_1102({
                rt::ok!(Field::GetFieldSizeInformation(t_17.p(), field));
                t_17.live()
            })
        };
        if element_size.wrapping_mul(extent) != size {
            {
                let mut t_19 = rt::room!(usize);
                rt::temp!(t_18, MessageBuilder);
                MessageBuilder::Position(
                    {
                        Error_i8_array_ref_8c35(
                            t_18.p(),
                            c"field ".as_ptr() as *const [i8; 7],
                            &raw mut context,
                            c": ".as_ptr() as *const [i8; 3],
                            &raw mut size,
                            c" byte(s) in C++, ".as_ptr() as *const [i8; 18],
                            {
                                t_19 = element_size.wrapping_mul(extent);
                                &raw mut t_19
                            },
                            c" in Torque".as_ptr() as *const [i8; 11],
                        );
                        t_18.live()
                    },
                    (*field).pos,
                )
            };
        }
        {
            rt::temp!(t_20, string);
            rt::ok!(Self::VerifyCategory(this, &raw const context, field, record, {
                string::ctor_0(t_20.p(), c"storage".as_ptr(), rt::zeroed!(allocator_i8));
                t_20.live()
            }));
        }
        rt::ok!(Self::VerifyBitFields(this, &raw const context, field, record));
        rt::ok!(Self::VerifyFlags(this, &raw const context, field, record));
    }

    // Check the individual bit fields, not just the member holding them. The
    // @cppScope asserts already compare the .tq declaration against the
    // C++ BitField aliases, but nothing else checks that the layout JSON agrees
    // with both.
    #[inline]
    pub unsafe fn VerifyBitFields(
        this: *mut Self,
        context: *const string,
        field: *const Field,
        record: *const JsonObject,
    ) {
        let storage: *const JsonValue = {
            rt::temp!(t_1, string);
            Lookup(record, {
                string::ctor_0(t_1.p(), c"storage".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            })
        };
        if storage.is_null() || !JsonValue::IsObject(storage) {
            return;
        }
        let s: *const JsonObject = JsonValue::ToObject_const(storage);
        let kind: *const JsonValue = {
            rt::temp!(t_2, string);
            Lookup(s, {
                string::ctor_0(t_2.p(), c"kind".as_ptr(), rt::zeroed!(allocator_i8));
                t_2.live()
            })
        };
        if kind.is_null() || !JsonValue::IsString(kind) || !IsBitFieldKind(JsonValue::ToString(kind)) {
            return;
        }
        let smi = op_eq_i8_char_traits_i8_allocator_i8(JsonValue::ToString(kind), c"smi_bitfield".as_ptr());
        // Groups stored as Smis have type SmiTagged<Struct> in Torque.
        let mut struct_type = (*field).name_and_type.type_;
        if smi {
            let unwrapped = Type::MatchUnaryGeneric(struct_type, rt::ok!(TypeOracle::GetSmiTaggedGeneric()));
            struct_type = optional_const_Type_ptr::value_or_mutrtcvoid(
                &raw const unwrapped,
                &mut std::ptr::null_mut::<rt::c_void>(),
            );
        }
        let type_ = BitFieldStructType::DynamicCast(struct_type as *const TypeBase);
        if type_.is_null() {
            {
                let mut t_5 = rt::room!(*const i8);
                rt::temp!(t_4, string);
                rt::temp!(t_3, MessageBuilder);
                MessageBuilder::Position(
                    {
                        Error_i8_array_ref_b0cc(
                            t_3.p(),
                            c"field ".as_ptr() as *const [i8; 7],
                            context,
                            c": a bit field group ".as_ptr() as *const [i8; 21],
                            {
                                t_5 = if smi { c"in a Smi ".as_ptr() } else { rt::EMPTY.as_ptr() };
                                &raw mut t_5
                            },
                            c"in C++, ".as_ptr() as *const [i8; 9],
                            {
                                rt::ok!(Type::ToString(t_4.p(), (*field).name_and_type.type_));
                                t_4.live()
                            },
                            c" in Torque".as_ptr() as *const [i8; 11],
                        );
                        t_3.live()
                    },
                    (*field).pos,
                )
            };
            return;
        }
        let mut struct_name = rt::room!(string);
        rt::ok!(TorqueBitFieldStructName(&raw mut struct_name, s, context));
        let _struct_name = rt::guard(&raw mut struct_name);
        if !op_eq_i8_char_traits_i8_allocator_i8_string_ref(BitFieldStructType::name(type_), &raw const struct_name) {
            {
                rt::temp!(t_7, string);
                rt::temp!(t_6, MessageBuilder);
                MessageBuilder::Position(
                    {
                        Error_i8_array_ref_1ee2(
                            t_6.p(),
                            c"field ".as_ptr() as *const [i8; 7],
                            context,
                            c": the C++ bit field group is ".as_ptr() as *const [i8; 30],
                            rt::ok!(RequireString(
                                s,
                                {
                                    string::ctor_0(t_7.p(), c"name".as_ptr(), rt::zeroed!(allocator_i8));
                                    t_7.live()
                                },
                                context
                            )),
                            c", Torque uses ".as_ptr() as *const [i8; 15],
                            BitFieldStructType::name(type_),
                        );
                        t_6.live()
                    },
                    (*field).pos,
                )
            };
            return;
        }
        let bits: *const JsonValue = {
            rt::temp!(t_8, string);
            rt::ok!(Require(
                s,
                {
                    string::ctor_0(t_8.p(), c"bits".as_ptr(), rt::zeroed!(allocator_i8));
                    t_8.live()
                },
                context
            ))
        };
        if !JsonValue::IsArray(bits) {
            {
                ReportError_i8_array_ref_fc6a(
                    c"layout JSON: ".as_ptr() as *const [i8; 14],
                    context,
                    c": \"bits\" is not an array".as_ptr() as *const [i8; 25],
                );
                return rt::nothing();
            };
        }
        let torque_bits: *const vector_BitField = BitFieldStructType::fields(type_);
        if JsonArray::__Cr_size_const_03cf1(JsonValue::ToArray_const(bits)) != vector_BitField::size(torque_bits) {
            {
                let mut t_10 = rt::room!(usize);
                let mut t_11 = rt::room!(usize);
                rt::temp!(t_9, MessageBuilder);
                MessageBuilder::Position(
                    {
                        Error_i8_array_ref_b246(
                            t_9.p(),
                            c"field ".as_ptr() as *const [i8; 7],
                            context,
                            c": C++ declares ".as_ptr() as *const [i8; 16],
                            {
                                t_10 = JsonArray::__Cr_size_const_03cf1(JsonValue::ToArray_const(bits));
                                &raw mut t_10
                            },
                            c" bit field(s), Torque has ".as_ptr() as *const [i8; 27],
                            {
                                t_11 = vector_BitField::size(torque_bits);
                                &raw mut t_11
                            },
                        );
                        t_9.live()
                    },
                    BitFieldStructType::GetPosition(type_),
                )
            };
            return;
        }
        let mut i: usize = 0;
        while i < vector_BitField::size(torque_bits) {
            'next: {
                let bit: *const JsonValue =
                    JsonArray::__Cr_op_index_usize_const_e5ebc(JsonValue::ToArray_const(bits), i);
                if !JsonValue::IsObject(bit) {
                    {
                        ReportError_i8_array_ref_9a0b(
                            c"layout JSON: ".as_ptr() as *const [i8; 14],
                            context,
                            c": bit field is not an object".as_ptr() as *const [i8; 29],
                        );
                        return rt::nothing();
                    };
                }
                let b: *const JsonObject = JsonValue::ToObject_const(bit);
                let mut num_bits: usize = {
                    rt::temp!(t_12, string);
                    rt::ok!(RequireSize(
                        b,
                        {
                            string::ctor_0(t_12.p(), c"num_bits".as_ptr(), rt::zeroed!(allocator_i8));
                            t_12.live()
                        },
                        context
                    ))
                };
                let mut name = rt::room!(string);
                {
                    rt::temp!(t_13, string);
                    rt::ok!(TorqueBitFieldName(
                        &raw mut name,
                        rt::ok!(RequireString(
                            b,
                            {
                                string::ctor_0(t_13.p(), c"cpp_name".as_ptr(), rt::zeroed!(allocator_i8));
                                t_13.live()
                            },
                            context
                        )),
                        num_bits,
                        context
                    ));
                }
                let _name = rt::guard(&raw mut name);
                let torque_bit: *const BitField = vector_BitField::op_index(torque_bits, i);
                if !op_eq_i8_char_traits_i8_allocator_i8_string_ref(
                    &raw const (*torque_bit).name_and_type.name,
                    &raw const name,
                ) {
                    {
                        rt::temp!(t_14, MessageBuilder);
                        MessageBuilder::Position(
                            {
                                Error_i8_array_ref_cdf8(
                                    t_14.p(),
                                    c"field ".as_ptr() as *const [i8; 7],
                                    context,
                                    c": C++ bit field ".as_ptr() as *const [i8; 17],
                                    &raw mut i,
                                    c" is ".as_ptr() as *const [i8; 5],
                                    &raw mut name,
                                    c", Torque declares ".as_ptr() as *const [i8; 19],
                                    &raw const (*torque_bit).name_and_type.name,
                                );
                                t_14.live()
                            },
                            (*torque_bit).pos,
                        )
                    };
                    break 'next;
                }
                let mut offset: usize = {
                    rt::temp!(t_15, string);
                    rt::ok!(RequireSize(
                        b,
                        {
                            string::ctor_0(t_15.p(), c"offset".as_ptr(), rt::zeroed!(allocator_i8));
                            t_15.live()
                        },
                        context
                    ))
                };
                if (*torque_bit).offset as usize != offset || (*torque_bit).num_bits as usize != num_bits {
                    {
                        rt::temp!(t_16, MessageBuilder);
                        MessageBuilder::Position(
                            {
                                Error_i8_array_ref_7862(
                                    t_16.p(),
                                    c"bit field ".as_ptr() as *const [i8; 11],
                                    context,
                                    c".".as_ptr() as *const [i8; 2],
                                    &raw mut name,
                                    c": ".as_ptr() as *const [i8; 3],
                                    &raw mut num_bits,
                                    c" bit(s) at ".as_ptr() as *const [i8; 12],
                                    &raw mut offset,
                                    c" in C++, ".as_ptr() as *const [i8; 10],
                                    &raw const (*torque_bit).num_bits,
                                    c" at ".as_ptr() as *const [i8; 5],
                                    &raw const (*torque_bit).offset,
                                    c" in Torque".as_ptr() as *const [i8; 11],
                                );
                                t_16.live()
                            },
                            (*torque_bit).pos,
                        )
                    };
                }
            }
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn VerifyTail(
        this: *mut Self,
        class_name: *const string,
        field: *const Field,
        class_record: *const JsonObject,
        record: *const JsonObject,
    ) {
        let mut name = rt::room!(string);
        rt::ok!(TorqueFieldName(&raw mut name, record, class_name));
        let _name = rt::guard(&raw mut name);
        let mut context = rt::room!(string);
        {
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_5, string);
            rt::temp!(t_1, string);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                &raw mut context,
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                        t_1.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_2.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                        t_3.p(),
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                                                t_4.p(),
                                                class_name,
                                                c".".as_ptr(),
                                            );
                                            t_4.live()
                                        },
                                        &raw const name,
                                    );
                                    t_3.live()
                                },
                                c" (member ".as_ptr(),
                            );
                            t_2.live()
                        },
                        rt::ok!(RequireString(
                            record,
                            {
                                string::ctor_0(t_5.p(), c"cpp_name".as_ptr(), rt::zeroed!(allocator_i8));
                                t_5.live()
                            },
                            &raw const name
                        )),
                    );
                    t_1.live()
                },
                c")".as_ptr(),
            );
        }
        let _context = rt::guard(&raw mut context);
        if !op_eq_i8_char_traits_i8_allocator_i8_string_ref(&raw const (*field).name_and_type.name, &raw const name) {
            {
                rt::temp!(t_6, MessageBuilder);
                MessageBuilder::Position(
                    {
                        Error_i8_array_ref_9010(
                            t_6.p(),
                            c"tail ".as_ptr() as *const [i8; 6],
                            &raw mut context,
                            c": Torque declares ".as_ptr() as *const [i8; 19],
                            &raw const (*field).name_and_type.name,
                            c" here".as_ptr() as *const [i8; 6],
                        );
                        t_6.live()
                    },
                    (*field).pos,
                )
            };
            return;
        }
        if !__optional_storage_base_ClassFieldIndexInfo::has_value(&raw const (*field).index.base.base.base.base.base)
            || (*field).index_is_constant
        {
            {
                rt::temp!(t_7, MessageBuilder);
                MessageBuilder::Position(
                    {
                        Error_i8_array_ref_415c(
                            t_7.p(),
                            c"tail ".as_ptr() as *const [i8; 6],
                            &raw mut context,
                            c": a flexible tail in C++ but not an indexed field in Torque".as_ptr() as *const [i8; 60],
                        );
                        t_7.live()
                    },
                    (*field).pos,
                )
            };
            return;
        }
        let mut offset: usize = {
            rt::temp!(t_8, string);
            rt::ok!(RequireSize(
                record,
                {
                    string::ctor_0(t_8.p(), c"offset".as_ptr(), rt::zeroed!(allocator_i8));
                    t_8.live()
                },
                &raw const context
            ))
        };
        if !(*field).offset.base.base.base.base.base.__Cr_has_value_const_ae4cb()
            || *optional_usize::__Cr_op_deref_const_9e2d4(&raw const (*field).offset) != offset
        {
            {
                rt::temp!(t_10, string);
                rt::temp!(t_9, MessageBuilder);
                MessageBuilder::Position(
                    {
                        Error_i8_array_ref_d8e5(
                            t_9.p(),
                            c"tail ".as_ptr() as *const [i8; 6],
                            &raw mut context,
                            c": starts at ".as_ptr() as *const [i8; 13],
                            &raw mut offset,
                            c" in C++, ".as_ptr() as *const [i8; 10],
                            {
                                if (*field).offset.base.base.base.base.base.__Cr_has_value_const_ae4cb() {
                                    to_string_usize(
                                        t_10.p(),
                                        *optional_usize::__Cr_op_deref_const_9e2d4(&raw const (*field).offset),
                                    );
                                } else {
                                    string::ctor_0(t_10.p(), c"dynamic offset".as_ptr(), rt::zeroed!(allocator_i8));
                                }
                                t_10.live()
                            },
                            c" in Torque".as_ptr() as *const [i8; 11],
                        );
                        t_9.live()
                    },
                    (*field).pos,
                )
            };
        }
        let mut element_size: usize = {
            rt::temp!(t_11, string);
            rt::ok!(RequireSize(
                record,
                {
                    string::ctor_0(t_11.p(), c"element_size".as_ptr(), rt::zeroed!(allocator_i8));
                    t_11.live()
                },
                &raw const context
            ))
        };
        let mut torque_element_size: usize = {
            rt::temp!(t_12, tuple_usize_string);
            *get_0_usize_string_1102({
                rt::ok!(Field::GetFieldSizeInformation(t_12.p(), field));
                t_12.live()
            })
        };
        if torque_element_size != element_size {
            {
                rt::temp!(t_13, MessageBuilder);
                MessageBuilder::Position(
                    {
                        Error_i8_array_ref_dd9c(
                            t_13.p(),
                            c"tail ".as_ptr() as *const [i8; 6],
                            &raw mut context,
                            c": element size is ".as_ptr() as *const [i8; 19],
                            &raw mut element_size,
                            c" in C++, ".as_ptr() as *const [i8; 10],
                            &raw mut torque_element_size,
                            c" in Torque".as_ptr() as *const [i8; 11],
                        );
                        t_13.live()
                    },
                    (*field).pos,
                )
            };
        }
        let length: *const string = rt::ok!(AnnotationArgument(
            class_record,
            string_view { __data_: c"V8_TQ_TAIL_LENGTH".as_ptr(), __size_: 17 },
            &raw const context
        ));
        // Parsed nodes and parse errors take the Torque field's position.
        let mut position_scope = rt::room!(ContextualVariable_e4cb_Scope);
        ContextualVariable_e4cb_Scope::base_ctor_SourcePosition_ref_SourcePosition_ref_39_4172b(
            &raw mut position_scope,
            &raw const (*field).pos,
        );
        let _position_scope = rt::guard(&raw mut position_scope);
        let mut expected_key = rt::room!(string);
        rt::ok!(ExpressionKey(&raw mut expected_key, rt::ok!(ParseTorqueExpression(length))));
        let _expected_key = rt::guard(&raw mut expected_key);
        let mut torque_key = rt::room!(string);
        rt::ok!(ExpressionKey(
            &raw mut torque_key,
            (*optional_ClassFieldIndexInfo::op_arrow_const(&raw const (*field).index)).expr
        ));
        let _torque_key = rt::guard(&raw mut torque_key);
        if !op_eq_i8_char_traits_i8_allocator_i8_string_ref(&raw const torque_key, &raw const expected_key) {
            {
                rt::temp!(t_14, MessageBuilder);
                MessageBuilder::Position(
                    {
                        Error_i8_array_ref_23c5(
                            t_14.p(),
                            c"tail ".as_ptr() as *const [i8; 6],
                            &raw mut context,
                            c": indexed by ".as_ptr() as *const [i8; 14],
                            length,
                            c" in C++, but Torque uses a different index expression".as_ptr() as *const [i8; 54],
                        );
                        t_14.live()
                    },
                    (*field).pos,
                )
            };
        }
        {
            rt::temp!(t_15, string);
            rt::ok!(Self::VerifyCategory(this, &raw const context, field, record, {
                string::ctor_0(t_15.p(), c"element_storage".as_ptr(), rt::zeroed!(allocator_i8));
                t_15.live()
            }));
        }
    }

    #[inline]
    pub unsafe fn VerifyCategory(
        this: *mut Self,
        context: *const string,
        field: *const Field,
        record: *const JsonObject,
        key: *const string,
    ) {
        let storage_value: *const JsonValue = rt::ok!(Require(record, key, context));
        if !JsonValue::IsObject(storage_value) {
            {
                ReportError_i8_array_ref_9a15(
                    c"layout JSON: ".as_ptr() as *const [i8; 14],
                    context,
                    c": \"".as_ptr() as *const [i8; 4],
                    key,
                    c"\" is not an object".as_ptr() as *const [i8; 19],
                );
                return rt::nothing();
            };
        }
        let storage: *const JsonObject = JsonValue::ToObject_const(storage_value);
        let kind: *const string = {
            rt::temp!(t_1, string);
            rt::ok!(RequireString(
                storage,
                {
                    string::ctor_0(t_1.p(), c"kind".as_ptr(), rt::zeroed!(allocator_i8));
                    t_1.live()
                },
                context
            ))
        };
        let mut expected = CategoryOfStorageKind(kind);
        if !expected.base.base.base.base.base.has_value() {
            {
                ReportError_i8_array_ref_35ca(
                    c"layout JSON: ".as_ptr() as *const [i8; 14],
                    context,
                    c": unknown storage kind \"".as_ptr() as *const [i8; 25],
                    kind,
                    c"\"".as_ptr() as *const [i8; 2],
                );
                return rt::nothing();
            };
        }
        let actual = rt::ok!(CategoryOfTorqueType((*field).name_and_type.type_));
        if actual != *optional_StorageCategory::op_deref(&raw mut expected) {
            {
                let mut t_3 = rt::room!(string_view);
                let mut t_4 = rt::room!(string_view);
                rt::temp!(t_2, MessageBuilder);
                MessageBuilder::Position(
                    {
                        rt::ok!(Error_i8_array_ref_6268(
                            t_2.p(),
                            c"field ".as_ptr() as *const [i8; 7],
                            context,
                            c": ".as_ptr() as *const [i8; 3],
                            {
                                t_3 = CategoryName(*optional_StorageCategory::op_deref(&raw mut expected));
                                &raw mut t_3
                            },
                            c" storage in C++, but the Torque type ".as_ptr() as *const [i8; 38],
                            (*field).name_and_type.type_,
                            c" is ".as_ptr() as *const [i8; 5],
                            {
                                t_4 = CategoryName(actual);
                                &raw mut t_4
                            }
                        ));
                        t_2.live()
                    },
                    (*field).pos,
                )
            };
        }
    }

    #[inline]
    pub unsafe fn VerifyFlags(this: *mut Self, context: *const string, field: *const Field, record: *const JsonObject) {
        let is_const =
            rt::ok!(HasAnnotation(record, string_view { __data_: c"V8_TQ_CONST".as_ptr(), __size_: 11 }, context));
        if (*field).const_qualified != is_const {
            {
                let mut t_2 = rt::room!(*const i8);
                let mut t_3 = rt::room!(*const i8);
                rt::temp!(t_1, MessageBuilder);
                MessageBuilder::Position(
                    {
                        Error_i8_array_ref_5d56(
                            t_1.p(),
                            c"field ".as_ptr() as *const [i8; 7],
                            context,
                            c": ".as_ptr() as *const [i8; 3],
                            {
                                t_2 = if is_const { c"const".as_ptr() } else { c"not const".as_ptr() };
                                &raw mut t_2
                            },
                            c" in C++, ".as_ptr() as *const [i8; 10],
                            {
                                t_3 = if (*field).const_qualified { c"const".as_ptr() } else { c"not const".as_ptr() };
                                &raw mut t_3
                            },
                            c" in Torque".as_ptr() as *const [i8; 11],
                        );
                        t_1.live()
                    },
                    (*field).pos,
                )
            };
        }
        let synchronization = rt::ok!(ReadSynchronization(record, context));
        if (*field).synchronization != synchronization {
            {
                let mut t_5 = rt::room!(string_view);
                let mut t_6 = rt::room!(string_view);
                rt::temp!(t_4, MessageBuilder);
                MessageBuilder::Position(
                    {
                        Error_i8_array_ref_4133(
                            t_4.p(),
                            c"field ".as_ptr() as *const [i8; 7],
                            context,
                            c": synchronization is ".as_ptr() as *const [i8; 22],
                            {
                                t_5 = SynchronizationName(synchronization);
                                &raw mut t_5
                            },
                            c" in C++, ".as_ptr() as *const [i8; 10],
                            {
                                t_6 = SynchronizationName((*field).synchronization);
                                &raw mut t_6
                            },
                            c" in Torque".as_ptr() as *const [i8; 11],
                        );
                        t_4.live()
                    },
                    (*field).pos,
                )
            };
        }
        let mut custom_weak = rt::ok!(HasAnnotation(
            record,
            string_view { __data_: c"V8_TQ_CUSTOM_WEAK".as_ptr(), __size_: 17 },
            context
        ));
        if (*field).custom_weak_marking != custom_weak {
            {
                rt::temp!(t_7, MessageBuilder);
                MessageBuilder::Position(
                    {
                        Error_i8_array_ref_5bd3(
                            t_7.p(),
                            c"field ".as_ptr() as *const [i8; 7],
                            context,
                            c": @customWeakMarking differs between C++ (".as_ptr() as *const [i8; 43],
                            &raw mut custom_weak,
                            c") and Torque (".as_ptr() as *const [i8; 15],
                            &raw const (*field).custom_weak_marking,
                            c")".as_ptr() as *const [i8; 2],
                        );
                        t_7.live()
                    },
                    (*field).pos,
                )
            };
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LayoutImporter {
    pub records_by_cpp_name_: map_string_const_JsonObject_ptr,
    pub records_by_torque_name_: map_string_const_JsonObject_ptr,
    pub positions_: map_string_map_string_SourcePosition,
    // Bitfield structs declared in .tq or imported from JSON, indexed by name.
    pub bit_field_structs_: map_string_4467,
    pub new_bit_field_structs_: vector_Declaration_ptr,
    pub source_ids_: map_string_SourceId,
}

impl rt::Destroy for LayoutImporter {
    #[inline(always)]
    unsafe fn destroy(this: *mut LayoutImporter) { LayoutImporter::dtor(this) }
}

impl LayoutImporter {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        map_string_const_JsonObject_ptr::ctor(&raw mut (*this).records_by_cpp_name_);
        map_string_const_JsonObject_ptr::ctor(&raw mut (*this).records_by_torque_name_);
        map_string_map_string_SourcePosition::ctor(&raw mut (*this).positions_);
        map_string_4467::ctor(&raw mut (*this).bit_field_structs_);
        (*this).new_bit_field_structs_ = vector_Declaration_ptr::new();
        map_string_SourceId::ctor(&raw mut (*this).source_ids_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        map_string_SourceId::dtor(&raw mut (*this).source_ids_);
        vector_Declaration_ptr::dtor(&raw mut (*this).new_bit_field_structs_);
        map_string_4467::dtor(&raw mut (*this).bit_field_structs_);
        map_string_map_string_SourcePosition::dtor(&raw mut (*this).positions_);
        map_string_const_JsonObject_ptr::dtor(&raw mut (*this).records_by_torque_name_);
        map_string_const_JsonObject_ptr::dtor(&raw mut (*this).records_by_cpp_name_);
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, layout_json_path: *const string, positions_path: *const string) {
        let mut document = rt::room!(JsonValue);
        rt::ok!(LoadLayoutDocument(&raw mut document, layout_json_path));
        let _document = rt::guard(&raw mut document);
        rt::ok!(VerifyConfig(&raw const document, layout_json_path));
        let mut records = rt::room!(RecordIndexes);
        rt::ok!(IndexRecords(&raw mut records, &raw const document));
        let _records = rt::guard(&raw mut records);
        map_string_const_JsonObject_ptr::op_assign(&raw mut (*this).records_by_cpp_name_, &raw mut records.by_cpp_name);
        map_string_const_JsonObject_ptr::op_assign(
            &raw mut (*this).records_by_torque_name_,
            &raw mut records.by_torque_name,
        );
        if !string::empty(positions_path) {
            rt::ok!(Self::LoadPositions(this, positions_path));
        }
        Self::CollectBitFieldStructs(this, Ast::declarations(ContextualVariable_CurrentAst_Ast::Get()));
        rt::ok!(Self::Import(this, Ast::declarations(ContextualVariable_CurrentAst_Ast::Get())));
        // Appended after the walk: Import() iterates the same declaration vector.
        let declarations: *mut vector_Declaration_ptr = Ast::declarations(ContextualVariable_CurrentAst_Ast::Get());
        vector_Declaration_ptr::insert_1614(
            declarations,
            __wrap_iter_const_Declaration_ptr_ptr::new_Declaration_ptr_ptr_0(vector_Declaration_ptr::end(declarations)),
            vector_Declaration_ptr::begin(&raw mut (*this).new_bit_field_structs_),
            vector_Declaration_ptr::end(&raw mut (*this).new_bit_field_structs_),
        );
        vector_Declaration_ptr::clear(&raw mut (*this).new_bit_field_structs_);
    }

    // Collect existing bitfield structs before importing the JSON declarations.
    // Keep the .tq declarations for builds with v8_use_metagen_layouts=false;
    // when importing, check that they match the JSON before replacing them.
    #[inline]
    pub unsafe fn CollectBitFieldStructs(this: *mut Self, declarations: *const vector_Declaration_ptr) {
        for declaration in rt::values(
            vector_Declaration_ptr::begin_const(declarations).__i_,
            vector_Declaration_ptr::end_const(declarations).__i_,
        ) {
            let ns = NamespaceDeclaration::DynamicCast(declaration as *mut AstNode);
            if !ns.is_null() {
                Self::CollectBitFieldStructs(this, &raw const (*ns).declarations);
                continue;
            }
            let mut decl = BitFieldStructDeclaration::DynamicCast(declaration as *mut AstNode);
            if !decl.is_null() {
                map_string_4467::emplace_string_ref_95aa(
                    &raw mut (*this).bit_field_structs_,
                    &raw mut (*(*decl).base.name).value,
                    &raw mut decl,
                );
            }
        }
    }

    #[inline]
    pub unsafe fn ImportBitFieldStructs(
        this: *mut Self,
        record: *const JsonObject,
        cpp_name: *const string,
        fallback: SourcePosition,
    ) {
        let fields: *const JsonValue = {
            rt::temp!(t_1, string);
            Lookup(record, {
                string::ctor_0(t_1.p(), c"fields".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            })
        };
        if fields.is_null() || !JsonValue::IsArray(fields) {
            return;
        }
        let range_1: *const JsonArray = JsonValue::ToArray_const(fields);
        for field in rt::each(JsonArray::begin_const(range_1).__i_, JsonArray::end_const(range_1).__i_) {
            if !JsonValue::IsObject(field) {
                continue;
            }
            let storage: *const JsonValue = {
                rt::temp!(t_2, string);
                Lookup(JsonValue::ToObject_const(field), {
                    string::ctor_0(t_2.p(), c"storage".as_ptr(), rt::zeroed!(allocator_i8));
                    t_2.live()
                })
            };
            if storage.is_null() || !JsonValue::IsObject(storage) {
                continue;
            }
            let s: *const JsonObject = JsonValue::ToObject_const(storage);
            let kind: *const JsonValue = {
                rt::temp!(t_3, string);
                Lookup(s, {
                    string::ctor_0(t_3.p(), c"kind".as_ptr(), rt::zeroed!(allocator_i8));
                    t_3.live()
                })
            };
            if kind.is_null() || !JsonValue::IsString(kind) || !IsBitFieldKind(JsonValue::ToString(kind)) {
                continue;
            }
            let mut name = rt::room!(string);
            rt::ok!(TorqueBitFieldStructName(&raw mut name, s, cpp_name));
            let _name = rt::guard(&raw mut name);
            let mut position: SourcePosition = {
                rt::temp!(t_4, string);
                Self::MemberPosition(
                    this,
                    cpp_name,
                    rt::ok!(RequireString(
                        JsonValue::ToObject_const(field),
                        {
                            string::ctor_0(t_4.p(), c"cpp_name".as_ptr(), rt::zeroed!(allocator_i8));
                            t_4.live()
                        },
                        cpp_name
                    )),
                    fallback,
                )
            };
            let it = map_string_4467::find(&raw mut (*this).bit_field_structs_, &raw const name);
            if op_eq___map_iterator_12ae_ref(it, map_string_4467::end(&raw mut (*this).bit_field_structs_)) {
                let mut position_scope = rt::room!(ContextualVariable_e4cb_Scope);
                ContextualVariable_e4cb_Scope::base_ctor_SourcePosition_ref_SourcePosition_ref_39_a16c4(
                    &raw mut position_scope,
                    &raw mut position,
                );
                let _position_scope = rt::guard(&raw mut position_scope);
                let mut decl: *mut BitFieldStructDeclaration = {
                    rt::temp!(t_5, string);
                    rt::temp!(t_6, vector_BitFieldDeclaration);
                    rt::temp!(t_7, optional_string);
                    MakeNode_0864(
                        MakeNode_Identifier_string({
                            string::__Cr_ctor_string_ref_366d5(t_5.p(), &raw const name);
                            t_5.live()
                        }),
                        rt::ok!(Self::BitFieldParent(this, cpp_name, s)),
                        {
                            rt::ok!(Self::BitFieldEntries(
                                t_6.p(),
                                this,
                                cpp_name,
                                s,
                                std::ptr::null::<vector_SourcePosition>()
                            ));
                            t_6.live()
                        },
                        {
                            *t_7.p() = optional_string::__Cr_new_590fe();
                            t_7.live()
                        },
                    )
                };
                map_string_4467::emplace_string_ref_8fda(
                    &raw mut (*this).bit_field_structs_,
                    &raw const name,
                    &raw mut decl,
                );
                vector_Declaration_ptr::__Cr_push_back_Declaration_ptr_ref_c03cc(
                    &raw mut (*this).new_bit_field_structs_,
                    &mut (decl as *mut Declaration),
                );
                continue;
            }
            // Declared in .tq, or already imported for another member: build at
            // the C++ position for diagnostics and compare, then rebuild at the
            // Torque position and replace the declaration.
            let mut decl = (*__map_iterator_12ae::op_arrow(&raw const it)).second;
            let mut parent = std::ptr::null_mut::<TypeExpression>();
            let mut entries = vector_BitFieldDeclaration::new();
            let _entries = rt::guard(&raw mut entries);
            {
                let mut position_scope = rt::room!(ContextualVariable_e4cb_Scope);
                ContextualVariable_e4cb_Scope::base_ctor_SourcePosition_ref_SourcePosition_ref_39_a16c4(
                    &raw mut position_scope,
                    &raw mut position,
                );
                let _position_scope_2 = rt::guard(&raw mut position_scope);
                parent = rt::ok!(Self::BitFieldParent(this, cpp_name, s));
                {
                    rt::temp!(t_8, vector_BitFieldDeclaration);
                    vector_BitFieldDeclaration::op_assign(&raw mut entries, {
                        rt::ok!(Self::BitFieldEntries(
                            t_8.p(),
                            this,
                            cpp_name,
                            s,
                            std::ptr::null::<vector_SourcePosition>()
                        ));
                        t_8.live()
                    })
                };
            }
            if !rt::ok!(Self::BitFieldStructsEquivalent(this, decl, parent, &raw const entries)) {
                continue;
            }
            let mut torque_positions = vector_SourcePosition::new();
            let _torque_positions = rt::guard(&raw mut torque_positions);
            let range_2: *mut vector_BitFieldDeclaration = &raw mut (*decl).fields;
            for f in
                rt::each(vector_BitFieldDeclaration::begin(range_2).__i_, vector_BitFieldDeclaration::end(range_2).__i_)
            {
                vector_SourcePosition::push_back(
                    &raw mut torque_positions,
                    &raw const (*(*f).name_and_type.name).base.pos,
                );
            }
            let mut position_scope = rt::room!(ContextualVariable_e4cb_Scope);
            ContextualVariable_e4cb_Scope::base_ctor_SourcePosition_ref_SourcePosition_ref_39_a16c4(
                &raw mut position_scope,
                &raw mut (*(decl as *mut AstNode)).pos,
            );
            let _position_scope_3 = rt::guard(&raw mut position_scope);
            (*decl).parent = rt::ok!(Self::BitFieldParent(this, cpp_name, s));
            {
                rt::temp!(t_9, vector_BitFieldDeclaration);
                vector_BitFieldDeclaration::op_assign(&raw mut (*decl).fields, {
                    rt::ok!(Self::BitFieldEntries(t_9.p(), this, cpp_name, s, &raw const torque_positions));
                    t_9.live()
                })
            };
        }
    }

    #[inline]
    pub unsafe fn BitFieldStructsEquivalent(
        this: *mut Self,
        decl: *const BitFieldStructDeclaration,
        parent: *mut TypeExpression,
        built: *const vector_BitFieldDeclaration,
    ) -> bool {
        let mut position_scope = rt::room!(ContextualVariable_e4cb_Scope);
        ContextualVariable_e4cb_Scope::base_ctor_SourcePosition_ref_SourcePosition_ref_39_4172b(
            &raw mut position_scope,
            &raw const (*(decl as *const AstNode)).pos,
        );
        let _position_scope = rt::guard(&raw mut position_scope);
        let name: *const string = &raw const (*(*decl).base.name).value;
        if {
            rt::temp!(t_1, string);
            rt::temp!(t_2, string);
            !op_eq_i8_char_traits_i8_allocator_i8_string_ref(
                {
                    rt::ok!(TypeExpressionKey(t_1.p(), (*decl).parent));
                    t_1.live()
                },
                {
                    rt::ok!(TypeExpressionKey(t_2.p(), parent));
                    t_2.live()
                },
            )
        } {
            {
                rt::temp!(t_4, string);
                rt::temp!(t_5, string);
                rt::temp!(t_3, MessageBuilder);
                MessageBuilder::Position(
                    {
                        Error_i8_array_ref_d2e9(
                            t_3.p(),
                            c"bitfield struct ".as_ptr() as *const [i8; 17],
                            name,
                            c": .tq extends ".as_ptr() as *const [i8; 15],
                            {
                                rt::ok!(TypeExpressionKey(t_4.p(), (*decl).parent));
                                t_4.live()
                            },
                            c", C++ ".as_ptr() as *const [i8; 7],
                            {
                                rt::ok!(TypeExpressionKey(t_5.p(), parent));
                                t_5.live()
                            },
                        );
                        t_3.live()
                    },
                    (*(decl as *const AstNode)).pos,
                )
            };
            return false;
        }
        if vector_BitFieldDeclaration::size(&raw const (*decl).fields) != vector_BitFieldDeclaration::size(built) {
            {
                let mut t_7 = rt::room!(usize);
                let mut t_8 = rt::room!(usize);
                rt::temp!(t_6, MessageBuilder);
                MessageBuilder::Position(
                    {
                        Error_i8_array_ref_8386(
                            t_6.p(),
                            c"bitfield struct ".as_ptr() as *const [i8; 17],
                            name,
                            c": .tq declares ".as_ptr() as *const [i8; 16],
                            {
                                t_7 = vector_BitFieldDeclaration::size(&raw const (*decl).fields);
                                &raw mut t_7
                            },
                            c" field(s), C++ ".as_ptr() as *const [i8; 16],
                            {
                                t_8 = vector_BitFieldDeclaration::size(built);
                                &raw mut t_8
                            },
                        );
                        t_6.live()
                    },
                    (*(decl as *const AstNode)).pos,
                )
            };
            return false;
        }
        let mut equivalent: bool = true;
        let mut offset: isize = 0;
        let mut i: usize = 0;
        while i < vector_BitFieldDeclaration::size(built) {
            {
                offset = if (*vector_BitFieldDeclaration::op_index(&raw const (*decl).fields, i))
                    .offset
                    .__Cr_to_bool_const_2cee0()
                {
                    *optional_i32::__Cr_op_deref_const_12789(
                        &raw const (*vector_BitFieldDeclaration::op_index(&raw const (*decl).fields, i)).offset,
                    ) as isize
                } else {
                    offset
                };
                let mut a = rt::room!(string);
                rt::ok!(Self::BitFieldKey(
                    &raw mut a,
                    vector_BitFieldDeclaration::op_index(&raw const (*decl).fields, i),
                    offset
                ));
                let _a = rt::guard(&raw mut a);
                let mut b = rt::room!(string);
                rt::ok!(Self::BitFieldKey(
                    &raw mut b,
                    vector_BitFieldDeclaration::op_index(built, i),
                    *optional_i32::__Cr_op_deref_const_12789(
                        &raw const (*vector_BitFieldDeclaration::op_index(built, i)).offset
                    ) as isize
                ));
                let _b = rt::guard(&raw mut b);
                offset = offset.wrapping_add(
                    (*vector_BitFieldDeclaration::op_index(&raw const (*decl).fields, i)).num_bits as isize,
                );
                if !op_eq_i8_char_traits_i8_allocator_i8_string_ref(&raw const a, &raw const b) {
                    {
                        rt::temp!(t_9, MessageBuilder);
                        MessageBuilder::Position(
                            {
                                Error_i8_array_ref_8607(
                                    t_9.p(),
                                    c"bitfield struct ".as_ptr() as *const [i8; 17],
                                    name,
                                    c": .tq field \"".as_ptr() as *const [i8; 14],
                                    &raw mut a,
                                    c"\" differs from C++ field \"".as_ptr() as *const [i8; 27],
                                    &raw mut b,
                                    c"\"".as_ptr() as *const [i8; 2],
                                );
                                t_9.live()
                            },
                            (*(*vector_BitFieldDeclaration::op_index(&raw const (*decl).fields, i)).name_and_type.name)
                                .base
                                .pos,
                        )
                    };
                    equivalent = false;
                }
            }
            i = i.wrapping_add(1);
        }
        equivalent
    }

    #[inline]
    pub unsafe fn BitFieldKey(ret: *mut string, field: *const BitFieldDeclaration, offset: isize) {
        {
            rt::temp!(t_5, string);
            rt::temp!(t_6, string);
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_7, string);
            rt::temp!(t_2, string);
            rt::temp!(t_1, string);
            rt::temp!(t_8, string);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                ret,
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_1.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                                t_2.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                        t_3.p(),
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                                                t_4.p(),
                                                {
                                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                                                        t_5.p(),
                                                        &raw const (*(*field).name_and_type.name).value,
                                                        c": ".as_ptr(),
                                                    );
                                                    t_5.live()
                                                },
                                                {
                                                    rt::ok!(TypeExpressionKey(t_6.p(), (*field).name_and_type.type_));
                                                    t_6.live()
                                                },
                                            );
                                            t_4.live()
                                        },
                                        c": ".as_ptr(),
                                    );
                                    t_3.live()
                                },
                                {
                                    to_string_i32(t_7.p(), (*field).num_bits);
                                    t_7.live()
                                },
                            );
                            t_2.live()
                        },
                        c" bit at ".as_ptr(),
                    );
                    t_1.live()
                },
                {
                    to_string_isize(t_8.p(), offset);
                    t_8.live()
                },
            );
        }
    }

    // Groups stored as Smis use uint31; other groups use their storage width.
    #[inline]
    pub unsafe fn BitFieldParent(
        this: *mut Self,
        context: *const string,
        storage: *const JsonObject,
    ) -> *mut TypeExpression {
        if {
            rt::temp!(t_1, string);
            op_eq_i8_char_traits_i8_allocator_i8(
                rt::ok!(RequireString(
                    storage,
                    {
                        string::ctor_0(t_1.p(), c"kind".as_ptr(), rt::zeroed!(allocator_i8));
                        t_1.live()
                    },
                    context
                )),
                c"smi_bitfield".as_ptr(),
            )
        } {
            return {
                rt::temp!(t_2, string);
                Self::NamedType(
                    this,
                    {
                        string::ctor_0(t_2.p(), c"uint31".as_ptr(), rt::zeroed!(allocator_i8));
                        t_2.live()
                    },
                    std::ptr::null_mut::<TypeExpression>(),
                )
            };
        }
        {
            rt::temp!(t_5, string);
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            Self::NamedType(
                this,
                {
                    op_add_i8_char_traits_i8_allocator_i8_3740(t_3.p(), c"uint".as_ptr(), {
                        to_string_usize(
                            t_4.p(),
                            rt::ok!(RequireSize(
                                storage,
                                {
                                    string::ctor_0(t_5.p(), c"width".as_ptr(), rt::zeroed!(allocator_i8));
                                    t_5.live()
                                },
                                context
                            ))
                            .wrapping_mul(8),
                        );
                        t_4.live()
                    });
                    t_3.live()
                },
                std::ptr::null_mut::<TypeExpression>(),
            )
        }
    }

    // Build the fields at the current position, or at `positions` (one per
    // field) when replacing a .tq declaration.
    #[inline]
    pub unsafe fn BitFieldEntries(
        ret: *mut vector_BitFieldDeclaration,
        this: *mut Self,
        context: *const string,
        storage: *const JsonObject,
        positions: *const vector_SourcePosition,
    ) {
        let bits: *const JsonValue = {
            rt::temp!(t_1, string);
            rt::ok!(Require(
                storage,
                {
                    string::ctor_0(t_1.p(), c"bits".as_ptr(), rt::zeroed!(allocator_i8));
                    t_1.live()
                },
                context
            ))
        };
        if !JsonValue::IsArray(bits) || JsonArray::empty(JsonValue::ToArray_const(bits)) {
            {
                ReportError_i8_array_ref_1465(
                    c"layout JSON: ".as_ptr() as *const [i8; 14],
                    context,
                    c": bitfield without fields".as_ptr() as *const [i8; 26],
                );
                return rt::nothing();
            };
        }
        *ret = vector_BitFieldDeclaration::new();
        let _fields = rt::guard(ret);
        let range_1: *const JsonArray = JsonValue::ToArray_const(bits);
        for bit in rt::each(JsonArray::begin_const(range_1).__i_, JsonArray::end_const(range_1).__i_) {
            if !JsonValue::IsObject(bit) {
                {
                    ReportError_i8_array_ref_9a0b(
                        c"layout JSON: ".as_ptr() as *const [i8; 14],
                        context,
                        c": bit field is not an object".as_ptr() as *const [i8; 29],
                    );
                    return rt::nothing();
                };
            }
            let b: *const JsonObject = JsonValue::ToObject_const(bit);
            let cpp_name: *const string = {
                rt::temp!(t_2, string);
                rt::ok!(RequireString(
                    b,
                    {
                        string::ctor_0(t_2.p(), c"cpp_name".as_ptr(), rt::zeroed!(allocator_i8));
                        t_2.live()
                    },
                    context
                ))
            };
            let num_bits: usize = {
                rt::temp!(t_3, string);
                rt::ok!(RequireSize(
                    b,
                    {
                        string::ctor_0(t_3.p(), c"num_bits".as_ptr(), rt::zeroed!(allocator_i8));
                        t_3.live()
                    },
                    context
                ))
            };
            let offset: usize = {
                rt::temp!(t_4, string);
                rt::ok!(RequireSize(
                    b,
                    {
                        string::ctor_0(t_4.p(), c"offset".as_ptr(), rt::zeroed!(allocator_i8));
                        t_4.live()
                    },
                    context
                ))
            };
            if offset > 64 || num_bits > 64 {
                {
                    ReportError_i8_array_ref_4a30(
                        c"layout JSON: ".as_ptr() as *const [i8; 14],
                        context,
                        c": bit field exceeds 64 bits".as_ptr() as *const [i8; 28],
                    );
                    return rt::nothing();
                };
            }
            let mut position_scope = rt::room!(ContextualVariable_e4cb_Scope);
            ContextualVariable_e4cb_Scope::base_ctor_SourcePosition_ref_SourcePosition_ref_39_4172b(
                &raw mut position_scope,
                if !positions.is_null() {
                    vector_SourcePosition::at(positions, vector_BitFieldDeclaration::size(ret))
                } else {
                    ContextualVariable_e4cb::Get()
                },
            );
            let _position_scope = rt::guard(&raw mut position_scope);
            {
                rt::temp!(t_5, string);
                rt::temp!(t_9, string);
                rt::temp!(t_8, string);
                rt::temp!(t_7, string);
                rt::temp!(t_6, string);
                vector_BitFieldDeclaration::push_back(
                    ret,
                    &mut BitFieldDeclaration {
                        name_and_type: NameAndTypeExpression {
                            name: MakeNode_Identifier_string({
                                rt::ok!(TorqueBitFieldName(t_5.p(), cpp_name, num_bits, context));
                                t_5.live()
                            }),
                            type_: Self::NamedType(
                                this,
                                {
                                    TorqueTypeName(t_6.p(), {
                                        TorqueNameFromClassScopedName(t_7.p(), {
                                            string::__Cr_ctor_string_ref_366d5(
                                                t_8.p(),
                                                rt::ok!(RequireString(
                                                    b,
                                                    {
                                                        string::ctor_0(
                                                            t_9.p(),
                                                            c"type".as_ptr(),
                                                            rt::zeroed!(allocator_i8),
                                                        );
                                                        t_9.live()
                                                    },
                                                    context
                                                )),
                                            );
                                            t_8.live()
                                        });
                                        t_7.live()
                                    });
                                    t_6.live()
                                },
                                std::ptr::null_mut::<TypeExpression>(),
                            ),
                        },
                        num_bits: num_bits as i32,
                        offset: optional_i32::__Cr_new_i32_0_i32_ref_389_48383(offset as i32),
                    },
                );
            }
        }
        _fields.forget();
    }

    // Fall back to the .tq declaration when the positions JSON has no entry.
    #[inline]
    pub unsafe fn LoadPositions(this: *mut Self, path: *const string) {
        let mut document_value = rt::room!(JsonValue);
        rt::ok!(LoadLayoutDocument(&raw mut document_value, path));
        let _document_value = rt::guard(&raw mut document_value);
        let classes: *const JsonValue = {
            rt::temp!(t_1, string);
            rt::temp!(t_2, string);
            rt::ok!(Require(
                JsonValue::ToObject(&raw mut document_value),
                {
                    string::ctor_0(t_1.p(), c"classes".as_ptr(), rt::zeroed!(allocator_i8));
                    t_1.live()
                },
                {
                    string::ctor_0(t_2.p(), c"positions".as_ptr(), rt::zeroed!(allocator_i8));
                    t_2.live()
                }
            ))
        };
        if !JsonValue::IsArray(classes) {
            {
                torque_ReportError_i8_array_ref_i8_array_ref_95_dd1ac(
                    c"layout JSON: positions \"classes\" is not an array".as_ptr() as *const [i8; 49],
                );
                return rt::nothing();
            };
        }
        let range_1: *const JsonArray = JsonValue::ToArray_const(classes);
        for entry in rt::each(JsonArray::begin_const(range_1).__i_, JsonArray::end_const(range_1).__i_) {
            if !JsonValue::IsObject(entry) {
                {
                    torque_ReportError_i8_array_ref_i8_array_ref_95_8adac(
                        c"layout JSON: positions entry is not an object".as_ptr() as *const [i8; 46],
                    );
                    return rt::nothing();
                };
            }
            let object: *const JsonObject = JsonValue::ToObject_const(entry);
            let cpp_name: *const string = {
                rt::temp!(t_3, string);
                rt::temp!(t_4, string);
                rt::ok!(RequireString(
                    object,
                    {
                        string::ctor_0(t_3.p(), c"cpp_name".as_ptr(), rt::zeroed!(allocator_i8));
                        t_3.live()
                    },
                    {
                        string::ctor_0(t_4.p(), c"positions".as_ptr(), rt::zeroed!(allocator_i8));
                        t_4.live()
                    }
                ))
            };
            let members: *const JsonValue = {
                rt::temp!(t_5, string);
                rt::ok!(Require(
                    object,
                    {
                        string::ctor_0(t_5.p(), c"members".as_ptr(), rt::zeroed!(allocator_i8));
                        t_5.live()
                    },
                    cpp_name
                ))
            };
            if !JsonValue::IsObject(members) {
                {
                    ReportError_i8_array_ref_9a0b(
                        c"layout JSON: ".as_ptr() as *const [i8; 14],
                        cpp_name,
                        c": \"members\" is not an object".as_ptr() as *const [i8; 29],
                    );
                    return rt::nothing();
                };
            }
            let class_positions: *mut map_string_SourcePosition =
                map_string_map_string_SourcePosition::op_index(&raw mut (*this).positions_, cpp_name);
            let range_2: *const JsonObject = JsonValue::ToObject_const(members);
            let mut begin_2 = JsonObject::begin(range_2);
            let end_2 = JsonObject::end(range_2);
            while op_ne___map_const_iterator_6acf_ref(begin_2, end_2) {
                let parts: *const pair_const_string_JsonValue = __map_const_iterator_6acf::op_deref(&raw const begin_2);
                let member: *const string = get_0_const_string_JsonValue(parts);
                let value: *const JsonValue = get_1_const_string_JsonValue(parts);
                if !JsonValue::IsString(value) {
                    {
                        ReportError_i8_array_ref_b68d(
                            c"layout JSON: ".as_ptr() as *const [i8; 14],
                            cpp_name,
                            c".".as_ptr() as *const [i8; 2],
                            member,
                            c": position is not a string".as_ptr() as *const [i8; 27],
                        );
                        return rt::nothing();
                    };
                }
                map_string_SourcePosition::emplace_string_ref_SourcePosition(
                    class_positions,
                    member,
                    &mut rt::ok!(Self::ParsePosition(this, JsonValue::ToString(value))),
                );
                __map_const_iterator_6acf::op_inc(&raw mut begin_2);
            }
        }
    }

    #[inline]
    pub unsafe fn MemberPosition(
        this: *mut Self,
        class_cpp_name: *const string,
        member_cpp_name: *const string,
        fallback: SourcePosition,
    ) -> SourcePosition {
        let class_it = map_string_map_string_SourcePosition::find(&raw mut (*this).positions_, class_cpp_name);
        if op_eq___map_iterator_a4ba_ref(
            class_it,
            map_string_map_string_SourcePosition::end(&raw mut (*this).positions_),
        ) {
            return fallback;
        }
        let member_it = map_string_SourcePosition::find(
            &raw mut (*__map_iterator_a4ba::op_arrow(&raw const class_it)).second,
            member_cpp_name,
        );
        if op_eq(
            member_it,
            map_string_SourcePosition::end(&raw mut (*__map_iterator_a4ba::op_arrow(&raw const class_it)).second),
        ) {
            return fallback;
        }
        (*__map_iterator_0624::op_arrow(&raw const member_it)).second
    }

    #[inline]
    pub unsafe fn Import(this: *mut Self, declarations: *const vector_Declaration_ptr) {
        for declaration in rt::values(
            vector_Declaration_ptr::begin_const(declarations).__i_,
            vector_Declaration_ptr::end_const(declarations).__i_,
        ) {
            let ns = NamespaceDeclaration::DynamicCast(declaration as *mut AstNode);
            if !ns.is_null() {
                rt::ok!(Self::Import(this, &raw const (*ns).declarations));
                continue;
            }
            let decl = ClassDeclaration::DynamicCast(declaration as *mut AstNode);
            if decl.is_null() {
                continue;
            }
            if op_and_ClassFlags_ref_ClassFlag((*decl).flags, class_flag::kCppObjectLayoutDefinition).op_lnot() {
                continue;
            }
            rt::ok!(Self::ImportClass(this, decl));
        }
    }

    #[inline]
    pub unsafe fn ImportClass(this: *mut Self, decl: *mut ClassDeclaration) {
        let name: *const string = &raw const (*(*decl).base.name).value;
        let body_less: bool =
            op_and_ClassFlags_ref_ClassFlag((*decl).flags, class_flag::kUndefinedLayout).to_i32() != 0;
        let it = map_string_const_JsonObject_ptr::find(&raw mut (*this).records_by_torque_name_, name);
        if op_eq___map_iterator_34e9_ref(
            it,
            map_string_const_JsonObject_ptr::end(&raw mut (*this).records_by_torque_name_),
        ) {
            // Classes without a record, such as templates, keep their .tq fields.
            if body_less {
                {
                    rt::temp!(t_1, MessageBuilder);
                    MessageBuilder::Position(
                        {
                            Error_i8_array_ref_2b81(t_1.p(), c"class ".as_ptr() as *const [i8; 7], name, c" has no layout record; a @cppObjectLayoutDefinition class without a .tq body takes its fields from the layout JSON".as_ptr() as *const [i8; 115]);
                            t_1.live()
                        },
                        (*(decl as *mut AstNode)).pos,
                    )
                };
            }
            return;
        }
        let record: *const JsonObject = (*__map_iterator_34e9::op_arrow(&raw const it)).second;
        let mut torque_base = rt::room!(string);
        TorqueSuperName(&raw mut torque_base, (*decl).super_);
        let _torque_base = rt::guard(&raw mut torque_base);
        let mut groups = rt::room!(vector_const_JsonObject_ptr);
        rt::ok!(local_CollapseCppOnlyBases_Lambda_JsonObject_ref_string_ref_map_string_const_Json_846d8(
            &raw mut groups,
            record,
            name,
            &raw const (*this).records_by_cpp_name_,
            LayoutImporter_ImportClass_Lambda { torque_base: &raw const torque_base }
        ));
        let _groups = rt::guard(&raw mut groups);
        // Members of C++-only bases belong to this class, including any bit field
        // groups among them.
        for group in rt::values(
            vector_const_JsonObject_ptr::begin(&raw mut groups).__i_,
            vector_const_JsonObject_ptr::end(&raw mut groups).__i_,
        ) {
            {
                rt::temp!(t_2, string);
                rt::ok!(Self::ImportBitFieldStructs(
                    this,
                    group,
                    rt::ok!(RequireString(
                        group,
                        {
                            string::ctor_0(t_2.p(), c"cpp_name".as_ptr(), rt::zeroed!(allocator_i8));
                            t_2.live()
                        },
                        name
                    )),
                    (*(decl as *mut AstNode)).pos
                ));
            }
        }
        let mut tail_record = rt::ok!(LookupTail(record, name));
        // Keep the .tq fields when the tail has no length. An omitted tail
        // contributes no field, but its fixed header still does.
        let tail_representation = rt::ok!(GetTailRepresentation(record, tail_record, name));
        if tail_representation == tail_representation::kUnspecified {
            return;
        }
        if tail_representation == tail_representation::kNone {
            tail_record = std::ptr::null::<JsonObject>();
        }
        // Use C++ positions for diagnostics and strict comparison first.
        let mut fields = rt::room!(vector_ClassFieldExpression);
        rt::ok!(Self::BuildFields(
            &raw mut fields,
            this,
            name,
            record,
            &raw const groups,
            tail_record,
            tail_representation,
            (*(decl as *mut AstNode)).pos,
            std::ptr::null::<vector_SourcePosition>()
        ));
        let _fields = rt::guard(&raw mut fields);
        // Replace a .tq field block only if the built fields are equivalent.
        if !body_less && !rt::ok!(Self::FieldsEquivalent(this, name, &raw const (*decl).fields, &raw const fields)) {
            return;
        }
        // Rebuild accepted fields at Torque positions so generated accessors stay
        // in the same compilation units as on the legacy path.
        let mut torque_positions = vector_SourcePosition::new();
        let _torque_positions = rt::guard(&raw mut torque_positions);
        vector_SourcePosition::reserve(&raw mut torque_positions, vector_ClassFieldExpression::size(&raw const fields));
        if body_less {
            vector_SourcePosition::resize(
                &raw mut torque_positions,
                vector_ClassFieldExpression::size(&raw const fields),
                &raw const (*(decl as *mut AstNode)).pos,
            );
        } else {
            let range_2: *mut vector_ClassFieldExpression = &raw mut (*decl).fields;
            for field in rt::each(
                vector_ClassFieldExpression::begin(range_2).__i_,
                vector_ClassFieldExpression::end(range_2).__i_,
            ) {
                vector_SourcePosition::push_back(
                    &raw mut torque_positions,
                    &raw const (*(*field).name_and_type.name).base.pos,
                );
            }
        }
        {
            rt::temp!(t_3, vector_ClassFieldExpression);
            vector_ClassFieldExpression::__Cr_op_assign_vector_ClassFieldExpression_ref_31d4c(&raw mut fields, {
                rt::ok!(Self::BuildFields(
                    t_3.p(),
                    this,
                    name,
                    record,
                    &raw const groups,
                    tail_record,
                    tail_representation,
                    (*(decl as *mut AstNode)).pos,
                    &raw const torque_positions
                ));
                t_3.live()
            })
        };
        vector_ClassFieldExpression::__Cr_op_assign_vector_ClassFieldExpression_ref_31d4c(
            &raw mut (*decl).fields,
            &raw mut fields,
        );
        ClassFlags::op_and_assign(
            &raw mut (*decl).flags,
            ClassFlags::new_ClassFlag(class_flag::kUndefinedLayout).op_not(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LayoutImporter_ImportClass_Lambda {
    pub torque_base: *const string,
}

impl LayoutImporter_ImportClass_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, base: *const string) -> bool {
        op_eq_i8_char_traits_i8_allocator_i8_string_ref(base, (*this).torque_base)
    }
}

impl LayoutImporter {
    #[inline]
    pub unsafe fn BuildFields(
        ret: *mut vector_ClassFieldExpression,
        this: *mut Self,
        class_name: *const string,
        class_record: *const JsonObject,
        groups: *const vector_const_JsonObject_ptr,
        tail_record: *const JsonObject,
        tail_representation: TailRepresentation,
        mut default_position: SourcePosition,
        mut positions: *const vector_SourcePosition,
    ) {
        *ret = vector_ClassFieldExpression::new();
        let _fields = rt::guard(ret);
        let mut cpp_names_by_torque_name = rt::room!(map_string_string);
        map_string_string::__Cr_ctor_a92e4(&raw mut cpp_names_by_torque_name);
        let _cpp_names_by_torque_name = rt::guard(&raw mut cpp_names_by_torque_name);
        let build = LayoutImporter_BuildFields_Lambda {
            class_name,
            cpp_names_by_torque_name: &raw mut cpp_names_by_torque_name,
            positions: &raw mut positions,
            fields: ret,
            this_: this,
            default_position: &raw mut default_position,
            class_record,
        };
        for group in rt::values(
            vector_const_JsonObject_ptr::begin_const(groups).__i_,
            vector_const_JsonObject_ptr::end_const(groups).__i_,
        ) {
            let owner: *const string = {
                rt::temp!(t_1, string);
                rt::ok!(RequireString(
                    group,
                    {
                        string::ctor_0(t_1.p(), c"cpp_name".as_ptr(), rt::zeroed!(allocator_i8));
                        t_1.live()
                    },
                    class_name
                ))
            };
            let range_2: *const JsonArray = rt::ok!(RequireFields(group, class_name));
            for field in rt::each(JsonArray::begin_const(range_2).__i_, JsonArray::end_const(range_2).__i_) {
                rt::ok!(LayoutImporter_BuildFields_Lambda::call(
                    &raw const build,
                    rt::ok!(RequireFieldObject(field, class_name)),
                    owner,
                    false
                ));
            }
        }
        if tail_representation == tail_representation::kIndexedField {
            {
                rt::temp!(t_2, string);
                rt::ok!(LayoutImporter_BuildFields_Lambda::call(
                    &raw const build,
                    tail_record,
                    rt::ok!(RequireString(
                        *vector_const_JsonObject_ptr::back_const(groups),
                        {
                            string::ctor_0(t_2.p(), c"cpp_name".as_ptr(), rt::zeroed!(allocator_i8));
                            t_2.live()
                        },
                        class_name
                    )),
                    true
                ));
            }
        }
        _fields.forget();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LayoutImporter_BuildFields_Lambda {
    pub class_name: *const string,
    pub cpp_names_by_torque_name: *mut map_string_string,
    pub positions: *mut *const vector_SourcePosition,
    pub fields: *mut vector_ClassFieldExpression,
    pub this_: *mut LayoutImporter,
    pub default_position: *mut SourcePosition,
    pub class_record: *const JsonObject,
}

impl LayoutImporter_BuildFields_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        field_record: *const JsonObject,
        owner_cpp_name: *const string,
        is_tail: bool,
    ) {
        let mut torque_name = rt::room!(string);
        rt::ok!(TorqueFieldName(&raw mut torque_name, field_record, (*this).class_name));
        let _torque_name = rt::guard(&raw mut torque_name);
        let cpp_name: *const string = {
            rt::temp!(t_1, string);
            rt::ok!(RequireString(
                field_record,
                {
                    string::ctor_0(t_1.p(), c"cpp_name".as_ptr(), rt::zeroed!(allocator_i8));
                    t_1.live()
                },
                (*this).class_name
            ))
        };
        let mut parts = map_string_string::__Cr_emplace_string_ref_string_ref_string_ref_string_ref_1185_31b63(
            (*this).cpp_names_by_torque_name,
            &raw mut torque_name,
            cpp_name,
        );
        let name_it: *mut __map_iterator_5ad6 = get_0_5a54(&raw mut parts);
        let inserted: *mut bool = get_1_ce82(&raw mut parts);
        if !*inserted {
            {
                ReportError_i8_array_ref_cb4a(
                    c"layout JSON: C++ fields ".as_ptr() as *const [i8; 25],
                    &raw mut (*__map_iterator_5ad6::__Cr_op_arrow_const_aa0b3(name_it)).second,
                    c" and ".as_ptr() as *const [i8; 6],
                    cpp_name,
                    c" in class ".as_ptr() as *const [i8; 11],
                    (*this).class_name,
                    c" both map to Torque field ".as_ptr() as *const [i8; 27],
                    &raw mut torque_name,
                );
                return rt::nothing();
            };
        }
        let position: SourcePosition = if !(*(*this).positions).is_null() {
            *vector_SourcePosition::at(*(*this).positions, vector_ClassFieldExpression::size((*this).fields))
        } else {
            LayoutImporter::MemberPosition((*this).this_, owner_cpp_name, cpp_name, *(*this).default_position)
        };
        {
            rt::temp!(t_2, ClassFieldExpression);
            vector_ClassFieldExpression::__Cr_push_back_ClassFieldExpression_ref_d8513((*this).fields, {
                if is_tail {
                    rt::ok!(LayoutImporter::BuildTail(
                        t_2.p(),
                        (*this).this_,
                        (*this).class_name,
                        (*this).class_record,
                        field_record,
                        position
                    ));
                } else {
                    rt::ok!(LayoutImporter::BuildField(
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
    pub unsafe fn FieldsEquivalent(
        this: *mut Self,
        class_name: *const string,
        declared: *const vector_ClassFieldExpression,
        built: *const vector_ClassFieldExpression,
    ) -> bool {
        if vector_ClassFieldExpression::size(declared) != vector_ClassFieldExpression::size(built) {
            {
                let mut t_2 = rt::room!(usize);
                let mut t_3 = rt::room!(usize);
                rt::temp!(t_1, MessageBuilder);
                MessageBuilder::Position(
                    {
                        Error_i8_array_ref_ca6e(
                            t_1.p(),
                            c"class ".as_ptr() as *const [i8; 7],
                            class_name,
                            c": .tq declares ".as_ptr() as *const [i8; 16],
                            {
                                t_2 = vector_ClassFieldExpression::size(declared);
                                &raw mut t_2
                            },
                            c" field(s), C++ ".as_ptr() as *const [i8; 16],
                            {
                                t_3 = vector_ClassFieldExpression::size(built);
                                &raw mut t_3
                            },
                        );
                        t_1.live()
                    },
                    *if vector_ClassFieldExpression::empty(declared) {
                        ContextualVariable_e4cb::Get()
                    } else {
                        &raw mut (*(*vector_ClassFieldExpression::front(declared)).name_and_type.name).base.pos
                    },
                )
            };
            return false;
        }
        let mut equivalent: bool = true;
        let mut i: usize = 0;
        while i < vector_ClassFieldExpression::size(declared) {
            {
                // Errors building comparison keys should point at this field.
                let mut position_scope = rt::room!(ContextualVariable_e4cb_Scope);
                ContextualVariable_e4cb_Scope::base_ctor_SourcePosition_ref_SourcePosition_ref_39_a16c4(
                    &raw mut position_scope,
                    &raw mut (*(*vector_ClassFieldExpression::op_index(declared, i)).name_and_type.name).base.pos,
                );
                let _position_scope = rt::guard(&raw mut position_scope);
                let mut a = rt::room!(string);
                rt::ok!(FieldKey(&raw mut a, vector_ClassFieldExpression::op_index(declared, i)));
                let _a = rt::guard(&raw mut a);
                let mut b = rt::room!(string);
                rt::ok!(FieldKey(&raw mut b, vector_ClassFieldExpression::op_index(built, i)));
                let _b = rt::guard(&raw mut b);
                if !op_eq_i8_char_traits_i8_allocator_i8_string_ref(&raw const a, &raw const b) {
                    {
                        rt::temp!(t_4, MessageBuilder);
                        MessageBuilder::Position(
                            {
                                Error_i8_array_ref_04a9(
                                    t_4.p(),
                                    c"class ".as_ptr() as *const [i8; 7],
                                    class_name,
                                    c": .tq field \"".as_ptr() as *const [i8; 14],
                                    &raw mut a,
                                    c"\" differs from C++ field \"".as_ptr() as *const [i8; 27],
                                    &raw mut b,
                                    c"\"".as_ptr() as *const [i8; 2],
                                );
                                t_4.live()
                            },
                            (*(*vector_ClassFieldExpression::op_index(declared, i)).name_and_type.name).base.pos,
                        )
                    };
                    equivalent = false;
                }
            }
            i = i.wrapping_add(1);
        }
        equivalent
    }

    #[inline]
    pub unsafe fn BuildField(
        ret: *mut ClassFieldExpression,
        this: *mut Self,
        class_name: *const string,
        record: *const JsonObject,
        mut position: SourcePosition,
    ) {
        let mut name = rt::room!(string);
        rt::ok!(TorqueFieldName(&raw mut name, record, class_name));
        let _name = rt::guard(&raw mut name);
        let mut context = rt::room!(string);
        {
            rt::temp!(t_1, string);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                &raw mut context,
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(t_1.p(), class_name, c".".as_ptr());
                    t_1.live()
                },
                &raw const name,
            );
        }
        let _context = rt::guard(&raw mut context);
        let mut position_scope = rt::room!(ContextualVariable_e4cb_Scope);
        ContextualVariable_e4cb_Scope::base_ctor_SourcePosition_ref_SourcePosition_ref_39_a16c4(
            &raw mut position_scope,
            &raw mut position,
        );
        let _position_scope = rt::guard(&raw mut position_scope);
        let mut index = optional_ClassFieldIndexInfo::new();
        if {
            rt::temp!(t_2, string);
            !Lookup(record, {
                string::ctor_0(t_2.p(), c"array_extent".as_ptr(), rt::zeroed!(allocator_i8));
                t_2.live()
            })
            .is_null()
        } {
            let extent: usize = {
                rt::temp!(t_3, string);
                rt::ok!(RequireSize(
                    record,
                    {
                        string::ctor_0(t_3.p(), c"array_extent".as_ptr(), rt::zeroed!(allocator_i8));
                        t_3.live()
                    },
                    &raw const context
                ))
            };
            let mut extent_expr = std::ptr::null_mut::<Expression>();
            let extent_name = rt::ok!(AnnotationArgument(
                record,
                string_view { __data_: c"V8_TQ_EXTENT_NAME".as_ptr(), __size_: 17 },
                &raw const context
            ));
            if !extent_name.is_null() {
                // The size checks verify the V8_TQ_EXTENT_NAME expression.
                extent_expr = rt::ok!(ParseTorqueExpression(extent_name));
            } else {
                extent_expr = MakeNode_f263(IntegerLiteral::new(false, extent)) as *mut Expression;
            }
            optional_ClassFieldIndexInfo::op_assign_ClassFieldIndexInfo_0(
                &raw mut index,
                ClassFieldIndexInfo { expr: extent_expr, optional: false },
            );
        }
        let type_: *mut TypeExpression = {
            rt::temp!(t_4, string);
            rt::temp!(t_5, string);
            rt::temp!(t_6, string);
            if rt::ok!(RequireSize(
                record,
                {
                    string::ctor_0(t_4.p(), c"size".as_ptr(), rt::zeroed!(allocator_i8));
                    t_4.live()
                },
                &raw const context
            )) == 0
            {
                Self::NamedType(
                    this,
                    {
                        string::ctor_0(t_5.p(), c"void".as_ptr(), rt::zeroed!(allocator_i8));
                        t_5.live()
                    },
                    std::ptr::null_mut::<TypeExpression>(),
                )
            } else {
                rt::ok!(Self::BuildFieldType(this, &raw const context, record, {
                    string::ctor_0(t_6.p(), c"storage".as_ptr(), rt::zeroed!(allocator_i8));
                    t_6.live()
                }))
            }
        };
        *ret = {
            rt::temp!(t_7, string);
            {
                let part_8: NameAndTypeExpression = NameAndTypeExpression {
                    name: MakeNode_Identifier_string({
                        string::__Cr_ctor_string_ref_366d5(t_7.p(), &raw const name);
                        t_7.live()
                    }),
                    type_,
                };
                let part_9: optional_ClassFieldIndexInfo = index;
                let part_10 = rt::scoped(vector_ConditionalAnnotation::new());
                let part_11: bool = rt::ok!(HasAnnotation(
                    record,
                    string_view { __data_: c"V8_TQ_CUSTOM_WEAK".as_ptr(), __size_: 17 },
                    &raw const context
                ));
                let part_12: bool = rt::ok!(HasAnnotation(
                    record,
                    string_view { __data_: c"V8_TQ_CONST".as_ptr(), __size_: 11 },
                    &raw const context
                ));
                ClassFieldExpression {
                    name_and_type: part_8,
                    index: part_9,
                    conditions: part_10.take(),
                    custom_weak_marking: part_11,
                    const_qualified: part_12,
                    synchronization: rt::ok!(ReadSynchronization(record, &raw const context)),
                }
            }
        };
    }

    #[inline]
    pub unsafe fn BuildTail(
        ret: *mut ClassFieldExpression,
        this: *mut Self,
        class_name: *const string,
        class_record: *const JsonObject,
        record: *const JsonObject,
        mut position: SourcePosition,
    ) {
        let mut name = rt::room!(string);
        rt::ok!(TorqueFieldName(&raw mut name, record, class_name));
        let _name = rt::guard(&raw mut name);
        let mut context = rt::room!(string);
        {
            rt::temp!(t_1, string);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                &raw mut context,
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(t_1.p(), class_name, c".".as_ptr());
                    t_1.live()
                },
                &raw const name,
            );
        }
        let _context = rt::guard(&raw mut context);
        let mut position_scope = rt::room!(ContextualVariable_e4cb_Scope);
        ContextualVariable_e4cb_Scope::base_ctor_SourcePosition_ref_SourcePosition_ref_39_a16c4(
            &raw mut position_scope,
            &raw mut position,
        );
        let _position_scope = rt::guard(&raw mut position_scope);
        let length: *const string = rt::ok!(AnnotationArgument(
            class_record,
            string_view { __data_: c"V8_TQ_TAIL_LENGTH".as_ptr(), __size_: 17 },
            &raw const context
        ));
        let index = ClassFieldIndexInfo { expr: rt::ok!(ParseTorqueExpression(length)), optional: false };
        *ret = {
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            {
                let part_4: NameAndTypeExpression = NameAndTypeExpression {
                    name: MakeNode_Identifier_string({
                        string::__Cr_ctor_string_ref_366d5(t_2.p(), &raw const name);
                        t_2.live()
                    }),
                    type_: rt::ok!(Self::BuildFieldType(this, &raw const context, record, {
                        string::ctor_0(t_3.p(), c"element_storage".as_ptr(), rt::zeroed!(allocator_i8));
                        t_3.live()
                    })),
                };
                let part_5: optional_ClassFieldIndexInfo =
                    optional_ClassFieldIndexInfo::new_ClassFieldIndexInfo_0(index);
                let part_6 = rt::scoped(vector_ConditionalAnnotation::new());
                let part_7: bool = rt::ok!(HasAnnotation(
                    record,
                    string_view { __data_: c"V8_TQ_CUSTOM_WEAK".as_ptr(), __size_: 17 },
                    &raw const context
                ));
                let part_8: bool = rt::ok!(HasAnnotation(
                    record,
                    string_view { __data_: c"V8_TQ_CONST".as_ptr(), __size_: 11 },
                    &raw const context
                ));
                ClassFieldExpression {
                    name_and_type: part_4,
                    index: part_5,
                    conditions: part_6.take(),
                    custom_weak_marking: part_7,
                    const_qualified: part_8,
                    synchronization: rt::ok!(ReadSynchronization(record, &raw const context)),
                }
            }
        };
    }

    #[inline]
    pub unsafe fn BuildType(
        this: *mut Self,
        context: *const string,
        record: *const JsonObject,
        key: *const string,
    ) -> *mut TypeExpression {
        let value: *const JsonValue = rt::ok!(Require(record, key, context));
        if !JsonValue::IsObject(value) {
            {
                ReportError_i8_array_ref_9a15(
                    c"layout JSON: ".as_ptr() as *const [i8; 14],
                    context,
                    c": \"".as_ptr() as *const [i8; 4],
                    key,
                    c"\" is not an object".as_ptr() as *const [i8; 19],
                );
                return rt::nothing();
            };
        }
        rt::ok!(Self::BuildTypeExpression(this, context, JsonValue::ToObject_const(value)))
    }

    #[inline]
    pub unsafe fn NamedType(
        this: *mut Self,
        name: *const string,
        argument: *mut TypeExpression,
    ) -> *mut TypeExpression {
        let mut arguments = vector_TypeExpression_ptr::new();
        let _arguments = rt::guard(&raw mut arguments);
        if !argument.is_null() {
            vector_TypeExpression_ptr::__Cr_push_back_TypeExpression_ptr_ref_92428(
                &raw mut arguments,
                &raw const argument,
            );
        }
        let mut identifier = rt::room!(string);
        string::__Cr_ctor_string_ref_366d5(&raw mut identifier, name);
        let _identifier = rt::guard(&raw mut identifier);
        let mut namespaces = rt::room!(vector_string);
        SplitQualification(&raw mut namespaces, &raw mut identifier);
        let _namespaces = rt::guard(&raw mut namespaces);
        {
            rt::temp!(t_2, vector_string);
            rt::temp!(t_1, string);
            rt::temp!(t_3, vector_TypeExpression_ptr);
            MakeNode_592d(
                {
                    *t_2.p() = vector_string::__Cr_new_vector_string_ref_06d32(&raw mut namespaces);
                    t_2.live()
                },
                MakeNode_Identifier_string({
                    string::__Cr_ctor_string_ref_366d5(t_1.p(), &raw const identifier);
                    t_1.live()
                }),
                {
                    *t_3.p() = vector_TypeExpression_ptr::new_vector_TypeExpression_ptr_ref(&raw mut arguments);
                    t_3.live()
                },
            ) as *mut TypeExpression
        }
    }

    // Map C++ storage to the Torque field type.
    #[inline]
    pub unsafe fn DeriveType(
        this: *mut Self,
        context: *const string,
        storage: *const JsonObject,
    ) -> *mut TypeExpression {
        let kind: *const string = {
            rt::temp!(t_1, string);
            rt::ok!(RequireString(
                storage,
                {
                    string::ctor_0(t_1.p(), c"kind".as_ptr(), rt::zeroed!(allocator_i8));
                    t_1.live()
                },
                context
            ))
        };
        if op_eq_i8_char_traits_i8_allocator_i8(kind, c"tagged".as_ptr())
            || op_eq_i8_char_traits_i8_allocator_i8(kind, c"unaligned".as_ptr())
        {
            return {
                rt::temp!(t_2, string);
                rt::ok!(Self::BuildType(this, context, storage, {
                    string::ctor_0(t_2.p(), c"arg".as_ptr(), rt::zeroed!(allocator_i8));
                    t_2.live()
                }))
            };
        }
        if op_eq_i8_char_traits_i8_allocator_i8(kind, c"protected_tagged".as_ptr()) {
            return {
                rt::temp!(t_3, string);
                rt::temp!(t_4, string);
                Self::NamedType(
                    this,
                    {
                        string::ctor_0(t_3.p(), c"ProtectedPointer".as_ptr(), rt::zeroed!(allocator_i8));
                        t_3.live()
                    },
                    rt::ok!(Self::BuildType(this, context, storage, {
                        string::ctor_0(t_4.p(), c"arg".as_ptr(), rt::zeroed!(allocator_i8));
                        t_4.live()
                    })),
                )
            };
        }
        if op_eq_i8_char_traits_i8_allocator_i8(kind, c"trusted_pointer".as_ptr()) {
            // An object's own pointer-table entry has no pointee type.
            return {
                rt::temp!(t_5, string);
                rt::temp!(t_6, string);
                rt::temp!(t_7, string);
                rt::temp!(t_8, string);
                if Lookup(storage, {
                    string::ctor_0(t_5.p(), c"arg".as_ptr(), rt::zeroed!(allocator_i8));
                    t_5.live()
                })
                .is_null()
                {
                    Self::NamedType(
                        this,
                        {
                            string::ctor_0(t_6.p(), c"TrustedPointer".as_ptr(), rt::zeroed!(allocator_i8));
                            t_6.live()
                        },
                        std::ptr::null_mut::<TypeExpression>(),
                    )
                } else {
                    Self::NamedType(
                        this,
                        {
                            string::ctor_0(t_7.p(), c"TrustedPointer".as_ptr(), rt::zeroed!(allocator_i8));
                            t_7.live()
                        },
                        rt::ok!(Self::BuildType(this, context, storage, {
                            string::ctor_0(t_8.p(), c"arg".as_ptr(), rt::zeroed!(allocator_i8));
                            t_8.live()
                        })),
                    )
                }
            };
        }
        if op_eq_i8_char_traits_i8_allocator_i8(kind, c"external_pointer".as_ptr()) {
            return {
                rt::temp!(t_9, string);
                Self::NamedType(
                    this,
                    {
                        string::ctor_0(t_9.p(), c"ExternalPointer".as_ptr(), rt::zeroed!(allocator_i8));
                        t_9.live()
                    },
                    std::ptr::null_mut::<TypeExpression>(),
                )
            };
        }
        if op_eq_i8_char_traits_i8_allocator_i8(kind, c"cpp_heap_pointer".as_ptr()) {
            return {
                rt::temp!(t_10, string);
                Self::NamedType(
                    this,
                    {
                        string::ctor_0(t_10.p(), c"CppHeapPointer".as_ptr(), rt::zeroed!(allocator_i8));
                        t_10.live()
                    },
                    std::ptr::null_mut::<TypeExpression>(),
                )
            };
        }
        // Dispatch handles are typed int32 (see js-function.tq).
        if op_eq_i8_char_traits_i8_allocator_i8(kind, c"js_dispatch_handle".as_ptr()) {
            return {
                rt::temp!(t_11, string);
                Self::NamedType(
                    this,
                    {
                        string::ctor_0(t_11.p(), c"int32".as_ptr(), rt::zeroed!(allocator_i8));
                        t_11.live()
                    },
                    std::ptr::null_mut::<TypeExpression>(),
                )
            };
        }
        if op_eq_i8_char_traits_i8_allocator_i8(kind, c"bool".as_ptr()) {
            return {
                rt::temp!(t_12, string);
                Self::NamedType(
                    this,
                    {
                        string::ctor_0(t_12.p(), c"bool".as_ptr(), rt::zeroed!(allocator_i8));
                        t_12.live()
                    },
                    std::ptr::null_mut::<TypeExpression>(),
                )
            };
        }
        if op_eq_i8_char_traits_i8_allocator_i8(kind, c"bitfield".as_ptr()) {
            return {
                rt::temp!(t_13, string);
                Self::NamedType(
                    this,
                    {
                        rt::ok!(TorqueBitFieldStructName(t_13.p(), storage, context));
                        t_13.live()
                    },
                    std::ptr::null_mut::<TypeExpression>(),
                )
            };
        }
        if op_eq_i8_char_traits_i8_allocator_i8(kind, c"enum".as_ptr())
            || op_eq_i8_char_traits_i8_allocator_i8(kind, c"struct".as_ptr())
        {
            return {
                rt::temp!(t_15, string);
                rt::temp!(t_14, string);
                Self::NamedType(
                    this,
                    {
                        TorqueTypeName(
                            t_14.p(),
                            rt::ok!(RequireString(
                                storage,
                                {
                                    string::ctor_0(t_15.p(), c"name".as_ptr(), rt::zeroed!(allocator_i8));
                                    t_15.live()
                                },
                                context
                            )),
                        );
                        t_14.live()
                    },
                    std::ptr::null_mut::<TypeExpression>(),
                )
            };
        }
        if op_eq_i8_char_traits_i8_allocator_i8(kind, c"smi_bitfield".as_ptr()) {
            return {
                rt::temp!(t_16, string);
                rt::temp!(t_17, string);
                Self::NamedType(
                    this,
                    {
                        string::ctor_0(t_16.p(), c"SmiTagged".as_ptr(), rt::zeroed!(allocator_i8));
                        t_16.live()
                    },
                    Self::NamedType(
                        this,
                        {
                            rt::ok!(TorqueBitFieldStructName(t_17.p(), storage, context));
                            t_17.live()
                        },
                        std::ptr::null_mut::<TypeExpression>(),
                    ),
                )
            };
        }
        if op_eq_i8_char_traits_i8_allocator_i8(kind, c"int".as_ptr()) {
            let alias: *const JsonValue = {
                rt::temp!(t_18, string);
                Lookup(storage, {
                    string::ctor_0(t_18.p(), c"pointer_width_alias".as_ptr(), rt::zeroed!(allocator_i8));
                    t_18.live()
                })
            };
            if !alias.is_null() {
                if !JsonValue::IsString(alias) {
                    {
                        ReportError_i8_array_ref_1a4f(
                            c"layout JSON: ".as_ptr() as *const [i8; 14],
                            context,
                            c": \"pointer_width_alias\" is not a string".as_ptr() as *const [i8; 40],
                        );
                        return rt::nothing();
                    };
                }
                return {
                    rt::temp!(t_19, string);
                    Self::NamedType(
                        this,
                        {
                            TorqueTypeName(t_19.p(), JsonValue::ToString(alias));
                            t_19.live()
                        },
                        std::ptr::null_mut::<TypeExpression>(),
                    )
                };
            }
            let is_signed: bool = {
                rt::temp!(t_20, string);
                rt::ok!(OptionalBool(
                    storage,
                    {
                        string::ctor_0(t_20.p(), c"signed".as_ptr(), rt::zeroed!(allocator_i8));
                        t_20.live()
                    },
                    context
                ))
            };
            let bits: usize = {
                rt::temp!(t_21, string);
                rt::ok!(RequireSize(
                    storage,
                    {
                        string::ctor_0(t_21.p(), c"width".as_ptr(), rt::zeroed!(allocator_i8));
                        t_21.live()
                    },
                    context
                ))
                .wrapping_mul(8)
            };
            return {
                rt::temp!(t_23, string);
                rt::temp!(t_22, string);
                Self::NamedType(
                    this,
                    {
                        op_add_i8_char_traits_i8_allocator_i8_3740(
                            t_22.p(),
                            if is_signed { c"int".as_ptr() } else { c"uint".as_ptr() },
                            {
                                to_string_usize(t_23.p(), bits);
                                t_23.live()
                            },
                        );
                        t_22.live()
                    },
                    std::ptr::null_mut::<TypeExpression>(),
                )
            };
        }
        {
            ReportError_i8_array_ref_35ca(
                c"layout JSON: ".as_ptr() as *const [i8; 14],
                context,
                c": unknown storage kind \"".as_ptr() as *const [i8; 25],
                kind,
                c"\"".as_ptr() as *const [i8; 2],
            );
            return rt::nothing();
        }
    }

    #[inline]
    pub unsafe fn BuildFieldType(
        this: *mut Self,
        context: *const string,
        record: *const JsonObject,
        storage_key: *const string,
    ) -> *mut TypeExpression {
        let override_ =
            rt::ok!(AnnotationArgument(record, string_view { __data_: c"V8_TQ_TYPE".as_ptr(), __size_: 10 }, context));
        if !override_.is_null() {
            return rt::ok!(ParseTorqueTypeExpression(override_));
        }
        let storage: *const JsonValue = rt::ok!(Require(record, storage_key, context));
        if !JsonValue::IsObject(storage) {
            {
                ReportError_i8_array_ref_9a15(
                    c"layout JSON: ".as_ptr() as *const [i8; 14],
                    context,
                    c": \"".as_ptr() as *const [i8; 4],
                    storage_key,
                    c"\" is not an object".as_ptr() as *const [i8; 19],
                );
                return rt::nothing();
            };
        }
        rt::ok!(Self::DeriveType(this, context, JsonValue::ToObject_const(storage)))
    }

    // Map a supported C++ class template to a Torque type. Torque has no generic
    // class types, so known instantiations get specific names. For example,
    // CppGCManaged<BackingStore> becomes ManagedBackingStore. Other
    // instantiations use the template's Torque base type. Return nullptr if the
    // template is not supported.
    #[inline]
    pub unsafe fn ClassTemplateTorqueName(this: *mut Self, name: *const string, type_: *const JsonObject) -> *const i8 {
        let mut base_name: *const i8 = std::ptr::null::<i8>();
        for entry in rt::each_in(kClassTemplateNames.p()) {
            if op_eq_i8_char_traits_i8_allocator_i8(name, (*entry).cpp) {
                base_name = (*entry).torque;
            }
        }
        if base_name.is_null() {
            return std::ptr::null::<i8>();
        }
        let args: *const JsonValue = {
            rt::temp!(t_1, string);
            Lookup(type_, {
                string::ctor_0(t_1.p(), c"args".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            })
        };
        if args.is_null()
            || !JsonValue::IsArray(args)
            || JsonArray::__Cr_size_const_03cf1(JsonValue::ToArray_const(args)) != 1
            || !JsonValue::IsObject(JsonArray::__Cr_op_index_usize_const_e5ebc(JsonValue::ToArray_const(args), 0))
        {
            return base_name;
        }
        let payload: *const JsonObject =
            JsonValue::ToObject_const(JsonArray::__Cr_op_index_usize_const_e5ebc(JsonValue::ToArray_const(args), 0));
        let payload_name: *const JsonValue = {
            rt::temp!(t_2, string);
            Lookup(payload, {
                string::ctor_0(t_2.p(), c"name".as_ptr(), rt::zeroed!(allocator_i8));
                t_2.live()
            })
        };
        if payload_name.is_null() || !JsonValue::IsString(payload_name) {
            return base_name;
        }
        let mut key = rt::room!(string);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(&raw mut key, name, c"<".as_ptr());
        let _key = rt::guard(&raw mut key);
        let namespaces: *const JsonValue = {
            rt::temp!(t_3, string);
            Lookup(payload, {
                string::ctor_0(t_3.p(), c"namespaces".as_ptr(), rt::zeroed!(allocator_i8));
                t_3.live()
            })
        };
        if !namespaces.is_null() {
            if JsonValue::IsArray(namespaces) {
                let range_2: *const JsonArray = JsonValue::ToArray_const(namespaces);
                for part in rt::each(JsonArray::begin_const(range_2).__i_, JsonArray::end_const(range_2).__i_) {
                    if JsonValue::IsString(part) {
                        {
                            rt::temp!(t_4, string);
                            string::op_add_assign_string_ref(&raw mut key, {
                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                                    t_4.p(),
                                    JsonValue::ToString(part),
                                    c"::".as_ptr(),
                                );
                                t_4.live()
                            })
                        };
                    }
                }
            }
        }
        {
            rt::temp!(t_5, string);
            string::op_add_assign_string_ref(&raw mut key, {
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                    t_5.p(),
                    JsonValue::ToString(payload_name),
                    c">".as_ptr(),
                );
                t_5.live()
            })
        };
        for entry in rt::each_in(kClassTemplateInstantiations.p()) {
            if op_eq_i8_char_traits_i8_allocator_i8(&raw const key, (*entry).cpp) {
                return (*entry).torque;
            }
        }
        base_name
    }

    #[inline]
    pub unsafe fn BuildTypeExpression(
        this: *mut Self,
        context: *const string,
        type_: *const JsonObject,
    ) -> *mut TypeExpression {
        let kind: *const string = {
            rt::temp!(t_1, string);
            rt::ok!(RequireString(
                type_,
                {
                    string::ctor_0(t_1.p(), c"kind".as_ptr(), rt::zeroed!(allocator_i8));
                    t_1.live()
                },
                context
            ))
        };
        if op_eq_i8_char_traits_i8_allocator_i8(kind, c"name".as_ptr()) {
            let torque: *const i8 = {
                rt::temp!(t_2, string);
                Self::ClassTemplateTorqueName(
                    this,
                    rt::ok!(RequireString(
                        type_,
                        {
                            string::ctor_0(t_2.p(), c"name".as_ptr(), rt::zeroed!(allocator_i8));
                            t_2.live()
                        },
                        context
                    )),
                    type_,
                )
            };
            if !torque.is_null() {
                return MakeNode_592d(
                    &mut rt::scoped(vector_string::__Cr_new_47bef()).0,
                    MakeNode_Identifier_const_i8_ptr(torque),
                    &mut rt::scoped(vector_TypeExpression_ptr::new()).0,
                ) as *mut TypeExpression;
            }
            let mut args = vector_TypeExpression_ptr::new();
            let _args = rt::guard(&raw mut args);
            let args_value: *const JsonValue = {
                rt::temp!(t_3, string);
                Lookup(type_, {
                    string::ctor_0(t_3.p(), c"args".as_ptr(), rt::zeroed!(allocator_i8));
                    t_3.live()
                })
            };
            if !args_value.is_null() {
                if !JsonValue::IsArray(args_value) {
                    {
                        ReportError_i8_array_ref_fb9a(
                            c"layout JSON: ".as_ptr() as *const [i8; 14],
                            context,
                            c": type \"args\" is not an array".as_ptr() as *const [i8; 30],
                        );
                        return rt::nothing();
                    };
                }
                let range_1: *const JsonArray = JsonValue::ToArray_const(args_value);
                for arg in rt::each(JsonArray::begin_const(range_1).__i_, JsonArray::end_const(range_1).__i_) {
                    if !JsonValue::IsObject(arg) {
                        {
                            ReportError_i8_array_ref_3269(
                                c"layout JSON: ".as_ptr() as *const [i8; 14],
                                context,
                                c": type argument is not an object".as_ptr() as *const [i8; 33],
                            );
                            return rt::nothing();
                        };
                    }
                    vector_TypeExpression_ptr::__Cr_push_back_TypeExpression_ptr_ref_052ac(
                        &raw mut args,
                        &mut rt::ok!(Self::BuildTypeExpression(this, context, JsonValue::ToObject_const(arg))),
                    );
                }
            }
            let mut namespaces = vector_string::__Cr_new_47bef();
            let _namespaces = rt::guard(&raw mut namespaces);
            let namespaces_value: *const JsonValue = {
                rt::temp!(t_4, string);
                Lookup(type_, {
                    string::ctor_0(t_4.p(), c"namespaces".as_ptr(), rt::zeroed!(allocator_i8));
                    t_4.live()
                })
            };
            if !namespaces_value.is_null() {
                if !JsonValue::IsArray(namespaces_value) {
                    {
                        ReportError_i8_array_ref_7ab3(
                            c"layout JSON: ".as_ptr() as *const [i8; 14],
                            context,
                            c": type \"namespaces\" is not an array".as_ptr() as *const [i8; 36],
                        );
                        return rt::nothing();
                    };
                }
                let range_2: *const JsonArray = JsonValue::ToArray_const(namespaces_value);
                for part in rt::each(JsonArray::begin_const(range_2).__i_, JsonArray::end_const(range_2).__i_) {
                    if !JsonValue::IsString(part) {
                        {
                            ReportError_i8_array_ref_3269(
                                c"layout JSON: ".as_ptr() as *const [i8; 14],
                                context,
                                c": type namespace is not a string".as_ptr() as *const [i8; 33],
                            );
                            return rt::nothing();
                        };
                    }
                    vector_string::__Cr_push_back_string_ref_4b0a3(&raw mut namespaces, JsonValue::ToString(part));
                }
            }
            let mut identifier = rt::room!(string);
            {
                rt::temp!(t_5, string);
                TorqueTypeName(
                    &raw mut identifier,
                    rt::ok!(RequireString(
                        type_,
                        {
                            string::ctor_0(t_5.p(), c"name".as_ptr(), rt::zeroed!(allocator_i8));
                            t_5.live()
                        },
                        context
                    )),
                );
            }
            let _identifier = rt::guard(&raw mut identifier);
            {
                let mut range_3 = rt::room!(vector_string);
                SplitQualification(&raw mut range_3, &raw mut identifier);
                let ___range4 = rt::guard(&raw mut range_3);
                for part in rt::each(
                    vector_string::__Cr_begin_723fd(&raw mut range_3).__i_,
                    vector_string::__Cr_end_98c2f(&raw mut range_3).__i_,
                ) {
                    vector_string::__Cr_push_back_string_ref_dcb97(&raw mut namespaces, part);
                }
            }
            return {
                rt::temp!(t_7, vector_string);
                rt::temp!(t_6, string);
                rt::temp!(t_8, vector_TypeExpression_ptr);
                MakeNode_592d(
                    {
                        *t_7.p() = vector_string::__Cr_new_vector_string_ref_06d32(&raw mut namespaces);
                        t_7.live()
                    },
                    MakeNode_Identifier_string({
                        string::__Cr_ctor_string_ref_366d5(t_6.p(), &raw const identifier);
                        t_6.live()
                    }),
                    {
                        *t_8.p() = vector_TypeExpression_ptr::new_vector_TypeExpression_ptr_ref(&raw mut args);
                        t_8.live()
                    },
                ) as *mut TypeExpression
            };
        }
        if op_eq_i8_char_traits_i8_allocator_i8(kind, c"union".as_ptr()) {
            let members: *const JsonValue = {
                rt::temp!(t_9, string);
                rt::ok!(Require(
                    type_,
                    {
                        string::ctor_0(t_9.p(), c"members".as_ptr(), rt::zeroed!(allocator_i8));
                        t_9.live()
                    },
                    context
                ))
            };
            if !JsonValue::IsArray(members) || JsonArray::__Cr_size_const_03cf1(JsonValue::ToArray_const(members)) < 2 {
                {
                    ReportError_i8_array_ref_e669(
                        c"layout JSON: ".as_ptr() as *const [i8; 14],
                        context,
                        c": malformed union type".as_ptr() as *const [i8; 23],
                    );
                    return rt::nothing();
                };
            }
            let mut result: *mut TypeExpression = std::ptr::null_mut::<TypeExpression>();
            let range_4: *const JsonArray = JsonValue::ToArray_const(members);
            for member in rt::each(JsonArray::begin_const(range_4).__i_, JsonArray::end_const(range_4).__i_) {
                if !JsonValue::IsObject(member) {
                    {
                        ReportError_i8_array_ref_dab9(
                            c"layout JSON: ".as_ptr() as *const [i8; 14],
                            context,
                            c": union member is not an object".as_ptr() as *const [i8; 32],
                        );
                        return rt::nothing();
                    };
                }
                let next = rt::ok!(Self::BuildTypeExpression(this, context, JsonValue::ToObject_const(member)));
                result = if result.is_null() { next } else { MakeNode_238a(result, next) as *mut TypeExpression };
            }
            return result;
        }
        {
            ReportError_i8_array_ref_f54f(
                c"layout JSON: ".as_ptr() as *const [i8; 14],
                context,
                c": unknown type kind \"".as_ptr() as *const [i8; 22],
                kind,
                c"\"".as_ptr() as *const [i8; 2],
            );
            return rt::nothing();
        }
    }

    // Parse a 1-based "path:line:column" C++ source position.
    #[inline]
    pub unsafe fn ParsePosition(this: *mut Self, position: *const string) -> SourcePosition {
        let column_sep = string::rfind(position, b':' as i8, usize::MAX);
        let line_sep: usize = if column_sep == usize::MAX {
            usize::MAX
        } else {
            string::rfind(position, b':' as i8, column_sep.wrapping_sub(1))
        };
        if line_sep == usize::MAX {
            {
                ReportError_i8_array_ref_beed(
                    c"layout JSON: malformed position \"".as_ptr() as *const [i8; 34],
                    position,
                    c"\"".as_ptr() as *const [i8; 2],
                );
                return rt::nothing();
            };
        }
        let mut path = rt::room!(string);
        string::substr(&raw mut path, position, 0, line_sep);
        let _path = rt::guard(&raw mut path);
        let line: i32 = {
            rt::temp!(t_1, string);
            atoi(string::c_str({
                string::substr(t_1.p(), position, line_sep.wrapping_add(1), usize::MAX);
                t_1.live()
            }))
        };
        let column: i32 = {
            rt::temp!(t_2, string);
            atoi(string::c_str({
                string::substr(t_2.p(), position, column_sep.wrapping_add(1), usize::MAX);
                t_2.live()
            }))
        };
        if line <= 0 || column <= 0 {
            {
                ReportError_i8_array_ref_beed(
                    c"layout JSON: malformed position \"".as_ptr() as *const [i8; 34],
                    position,
                    c"\"".as_ptr() as *const [i8; 2],
                );
                return rt::nothing();
            };
        }
        let mut it = map_string_SourceId::find(&raw mut (*this).source_ids_, &raw const path);
        if op_eq___map_iterator_866e_ref(it, map_string_SourceId::end(&raw mut (*this).source_ids_)) {
            {
                rt::temp!(t_3, string);
                it = map_string_SourceId::emplace_string_ref_SourceId(
                    &raw mut (*this).source_ids_,
                    &raw mut path,
                    &mut SourceFileMap::AddSource({
                        string::__Cr_ctor_string_ref_366d5(t_3.p(), &raw const path);
                        t_3.live()
                    }),
                )
                .first;
            }
        }
        // Torque positions are 0-based; the JSON's are 1-based.
        let start = LineAndColumn::WithUnknownOffset(line.wrapping_sub(1), column.wrapping_sub(1));
        SourcePosition { source: (*__map_iterator_866e::op_arrow(&raw const it)).second, start, end: start }
    }
}

pub unsafe fn VerifyCppLayouts(layout_json_path: *const string) {
    {
        rt::temp!(t_1, LayoutVerifier);
        rt::ok!(LayoutVerifier::Run(
            {
                *t_1.p() = rt::zeroed!(LayoutVerifier);
                LayoutVerifier::ctor(t_1.p());
                t_1.live()
            },
            layout_json_path
        ));
    }
}

pub unsafe fn ImportCppLayouts(layout_json_path: *const string, positions_path: *const string) {
    {
        rt::large_temp!(t_1, LayoutImporter);
        rt::ok!(LayoutImporter::Run(
            {
                *t_1.p() = rt::zeroed!(LayoutImporter);
                LayoutImporter::ctor(t_1.p());
                t_1.live()
            },
            layout_json_path,
            positions_path
        ));
    }
}
