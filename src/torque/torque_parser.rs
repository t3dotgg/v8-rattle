// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/torque-parser.cc

use crate::lib::__functional::operations::__Cr_less_755af;
use crate::lib::__hash_table::__hash_iterator_8302;
use crate::lib::__iterator::back_insert_iterator::back_inserter;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{
    __Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_AnnotationParameter_0,
    __optional_move_base_ImplicitParameters_0, __optional_move_base_ParseResult_0,
    __optional_storage_base_AnnotationParameter, __optional_storage_base_ParseResult, __optional_storage_base_string,
    optional_string,
};
use crate::lib::__tree::{
    __Cr___tree_node_c55ed, __Cr_op_eq_T_T_750d1, __Cr_op_ne_T_T_76893, __tree_const_iterator_723c,
    __tree_node_string_void_ptr,
};
use crate::lib::__utility::pair::{pair, pair_const_string_ab2a};
use crate::lib::__vector::vector::{
    GenericParameters, LabelAndTypesVector, __Cr_vector_Entry_27391, __Cr_vector_Expression_ptr_8aae8,
    __Cr_vector_Identifier_ptr_91199, __Cr_vector_Statement_ptr_8e4f4, vector_Annotation, vector_BitFieldDeclaration,
    vector_ClassFieldExpression, vector_ConditionalAnnotation, vector_Declaration_ptr, vector_EnumEntry,
    vector_NameAndExpression, vector_NameAndTypeExpression, vector_StructFieldExpression, vector_Symbol_ptr,
    vector_TryHandler_ptr, vector_TypeExpression_ptr, vector_TypeswitchCase, vector_string,
    vector_vector_Declaration_ptr,
};
use crate::lib::ctype::{isalnum, isalpha, isdigit, isspace, isxdigit};
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::{__Cr_op_eq_T_T_70eaf, __map_const_iterator, map_string_adf1};
use crate::lib::set::set_string;
use crate::lib::stdexcept::{invalid_argument, out_of_range};
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8, op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734, op_eq_i8_char_traits_i8_allocator_i8,
    op_eq_i8_char_traits_i8_allocator_i8_string_ref,
};
use crate::lib::unordered_map::{__Cr_op_eq_T_T_95895, __hash_map_iterator, unordered_map_string_bool};
use crate::opaque::__value_type_string_5731;
use crate::src::base::contextual::{ContextualVariable, ContextualVariable_Scope};
use crate::src::base::flags::{Flags, base_op_and_T_T_10d27};
use crate::src::base::logging::V8_Fatal;
use crate::src::numbers::integer_literal::IntegerLiteral;
use crate::src::torque::ast::{
    AbstractTypeDeclaration, Annotation, AnnotationParameter, AssertStatement_AssertKind, Ast, AstNode,
    BasicTypeExpression, BitFieldDeclaration, BlockStatement, CallExpression, CallableDeclaration, ClassBody,
    ClassFieldExpression, ClassFieldIndexInfo, ConditionalAnnotation, ConditionalExpression, CurrentAst, Declaration,
    EnumDescription, Expression, ExpressionStatement, GenericParameter, Identifier, IdentifierExpression, IfStatement,
    ImplicitParameters, IncrementDecrementOperator, InstanceTypeConstraints, LabelAndTypes, MakeNode, MakeNode_0096,
    MakeNode_0864, MakeNode_09e3, MakeNode_0a28, MakeNode_0b0f, MakeNode_1a4f, MakeNode_1fed, MakeNode_238a,
    MakeNode_2410, MakeNode_261a, MakeNode_2620, MakeNode_2755, MakeNode_27a7, MakeNode_2dbc, MakeNode_30a5,
    MakeNode_30de, MakeNode_3caa, MakeNode_4c21, MakeNode_592d, MakeNode_5989, MakeNode_72a5, MakeNode_731c,
    MakeNode_7a17, MakeNode_7ce7, MakeNode_805d, MakeNode_809c, MakeNode_810f, MakeNode_8304, MakeNode_8645,
    MakeNode_8cf2, MakeNode_8d4a, MakeNode_8f8e, MakeNode_94b2, MakeNode_9cde, MakeNode_AssertStatement_20bb,
    MakeNode_BlockStatement, MakeNode_BlockStatement_06aa, MakeNode_BreakStatement, MakeNode_CallExpression_dc5e,
    MakeNode_ClassBody_9ec4, MakeNode_ClassDeclaration_5d6a, MakeNode_ConstDeclaration_0f44,
    MakeNode_ConstDeclaration_37f7, MakeNode_ContinueStatement, MakeNode_DebugStatement_Kind,
    MakeNode_ForLoopStatement_47a2, MakeNode_GotoStatement_d842, MakeNode_Identifier_const_i8_ptr,
    MakeNode_Identifier_string, MakeNode_IfStatement_bool_286b, MakeNode_NewExpression_afda,
    MakeNode_ReturnStatement_1cd6, MakeNode_ReturnStatement_6a1c, MakeNode_ReturnStatement_Expression_ptr,
    MakeNode_SpreadExpression_Expression_ptr, MakeNode_StringLiteralExpression_string, MakeNode_StructExpression_c88f,
    MakeNode_TryHandler_8a4b, MakeNode_TryHandler_d45b, MakeNode_WhileStatement_ef41, MakeNode_a499, MakeNode_b79f,
    MakeNode_bcf1, MakeNode_c382, MakeNode_cea2, MakeNode_cf98, MakeNode_d077, MakeNode_d296, MakeNode_d533,
    MakeNode_e01d, MakeNode_e5f5, MakeNode_eb20, MakeNode_ef22, MakeNode_f048, MakeNode_f263, MakeNode_f2ba,
    MakeNode_f41a, MakeNode_f4b6, MakeNode_f8e1, MakeNode_fae6, MakeNode_fc27, MakeNode_ff7f, NameAndExpression,
    NameAndTypeExpression, ParameterList, ReturnStatement, Statement, StructFieldExpression, TryHandler,
    TryLabelExpression, TypeDeclaration, TypeExpression, TypeswitchCase, assert_statement_assert_kind,
    conditional_annotation_type, debug_statement_kind, implicit_kind, include_selector, try_handler_handler_kind,
};
use crate::src::torque::constants::{
    ANNOTATION_ABSTRACT, ANNOTATION_CPP_ACQUIRE_LOAD, ANNOTATION_CPP_OBJECT_LAYOUT_DEFINITION,
    ANNOTATION_CPP_RELAXED_LOAD, ANNOTATION_CPP_RELAXED_STORE, ANNOTATION_CPP_RELEASE_STORE, ANNOTATION_CPP_SCOPE,
    ANNOTATION_CUSTOM_CPP_CLASS, ANNOTATION_CUSTOM_INTERFACE_DESCRIPTOR, ANNOTATION_CUSTOM_MAP,
    ANNOTATION_CUSTOM_WEAK_MARKING, ANNOTATION_DO_NOT_GENERATE_CAST, ANNOTATION_DO_NOT_GENERATE_CPP_CLASS,
    ANNOTATION_DO_NOT_GENERATE_INSTANCE_TYPE_CHECK, ANNOTATION_EXPORT, ANNOTATION_HAS_SAME_INSTANCE_TYPE_AS_PARENT,
    ANNOTATION_HIGHEST_INSTANCE_TYPE_WITHIN_PARENT, ANNOTATION_IF, ANNOTATION_IFNOT, ANNOTATION_INCREMENT_USE_COUNTER,
    ANNOTATION_INSTANCE_TYPE_VALUE, ANNOTATION_LOWEST_INSTANCE_TYPE_WITHIN_PARENT,
    ANNOTATION_RESERVE_BITS_IN_INSTANCE_TYPE, ANNOTATION_SAME_ENUM_VALUE_AS, ANNOTATION_SUPPORTS_TSA,
    ANNOTATION_USE_PARENT_TYPE_CHECKER, CONSTEXPR_TYPE_PREFIX, CONST_REFERENCE_TYPE_STRING, GetConstexprName,
    MUTABLE_REFERENCE_TYPE_STRING, TORQUE_INTERNAL_NAMESPACE_STRING, abstract_type_flag, class_flag,
    field_synchronization, struct_flag,
};
use crate::src::torque::copies::lib::__algorithm::copy_if::copy_if_43d3;
use crate::src::torque::copies::src::base::flags::op_or;
use crate::src::torque::declarations::{kCatchLabelName, kNextCaseLabelName};
use crate::src::torque::earley_parser::{
    AsSingletonVector_Declaration_ptr_4c8c, AsSingletonVector_Declaration_ptr_801d,
    AsSingletonVector_Declaration_ptr_9437, AsSingletonVector_Declaration_ptr_9706,
    AsSingletonVector_Declaration_ptr_9b49, AsSingletonVector_Declaration_ptr_a44e,
    AsSingletonVector_Declaration_ptr_a709, DefaultAction, Grammar, MatchedInput, ParseResult,
    ParseResultHolderBase_TypeId, ParseResultIterator, Rule, Symbol, parse_result_holder_base_type_id,
};
use crate::src::torque::global_context::TargetArchitecture;
use crate::src::torque::source_positions::{CurrentSourcePosition, SourceFileMap, SourceId, SourcePosition};
use crate::src::torque::utils::{
    Error_i8_array_ref_80, Error_i8_ptr_ref_f894, IsLowerCamelCase, IsSnakeCase, IsUpperCamelCase,
    IsValidNamespaceConstName, IsValidTypeName, Lint, Lint_i8_array_ref_3734, Lint_i8_array_ref_string_ref_84,
    Lint_string_ref_ec03, MessageBuilder, ReportError, ReportError_i8_array_ref_d26d, StringLiteralUnquote,
    torque_Error_i8_array_ref_string_ref_i8_array_ref_80_0127d,
    torque_Error_i8_array_ref_string_ref_i8_array_ref_80_a32d1, torque_ReportError_i8_array_ref_string_ref_95_63f03,
};
use crate::third_party::libc__::src::src::string::{stod, stoi, stoull, to_string_usize};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionWithSource {
    pub expression: *mut Expression,
    pub source: basic_string<i8>,
}

impl rt::Destroy for ExpressionWithSource {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExpressionWithSource) { ExpressionWithSource::dtor(this) }
}

impl ExpressionWithSource {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        (*this).expression = (*p1).expression;
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).source, &raw mut (*p1).source);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).source); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnumEntry {
    pub name: *mut Identifier,
    pub type_: __Cr_optional_15d95<*mut TypeExpression>,
    pub alias_entry: optional_string,
}

impl rt::Destroy for EnumEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut EnumEntry) { EnumEntry::dtor(this) }
}

impl EnumEntry {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        (*this).name = (*p1).name;
        (*this).type_ = (*p1).type_;
        optional_string::__Cr_ctor_optional_string_ref_aba3b(&raw mut (*this).alias_entry, &raw mut (*p1).alias_entry);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { optional_string::__Cr_dtor_32709(&raw mut (*this).alias_entry); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuildFlags {
    pub build_flags_: unordered_map_string_bool,
}

impl rt::Destroy for BuildFlags {
    #[inline(always)]
    unsafe fn destroy(this: *mut BuildFlags) { BuildFlags::dtor(this) }
}

impl BuildFlags {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unordered_map_string_bool::__Cr_dtor_2e4bd(&raw mut (*this).build_flags_); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).build_flags_ = unordered_map_string_bool::new();

        {
            rt::temp!(t_1, basic_string<i8>);
            *unordered_map_string_bool::__Cr_op_index_string_ref_4ff6e(&raw mut (*this).build_flags_, {
                <basic_string<i8>>::ctor_0(t_1.p(), c"V8_EXTERNAL_CODE_SPACE".as_ptr(), rt::zeroed!(allocator<i8>));
                t_1.live()
            }) = true;
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            *unordered_map_string_bool::__Cr_op_index_string_ref_4ff6e(&raw mut (*this).build_flags_, {
                <basic_string<i8>>::ctor_0(t_2.p(), c"TAGGED_SIZE_8_BYTES".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            }) = TargetArchitecture::TaggedSize() == 8;
        }
        {
            rt::temp!(t_3, basic_string<i8>);
            *unordered_map_string_bool::__Cr_op_index_string_ref_4ff6e(&raw mut (*this).build_flags_, {
                <basic_string<i8>>::ctor_0(t_3.p(), c"V8_ENABLE_UNDEFINED_DOUBLE".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }) = true;
        }
        {
            rt::temp!(t_4, basic_string<i8>);
            *unordered_map_string_bool::__Cr_op_index_string_ref_4ff6e(&raw mut (*this).build_flags_, {
                <basic_string<i8>>::ctor_0(
                    t_4.p(),
                    c"V8_ENABLE_EXPERIMENTAL_TSA_BUILTINS".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t_4.live()
            }) = false;
        }
        {
            rt::temp!(t_5, basic_string<i8>);
            *unordered_map_string_bool::__Cr_op_index_string_ref_4ff6e(&raw mut (*this).build_flags_, {
                <basic_string<i8>>::ctor_0(
                    t_5.p(),
                    c"V8_ENABLE_EXPERIMENTAL_TSA_BUILTINS_WITHOUT_TQ_TO_TSA".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t_5.live()
            }) = false;
        }
        {
            rt::temp!(t_6, basic_string<i8>);
            *unordered_map_string_bool::__Cr_op_index_string_ref_4ff6e(&raw mut (*this).build_flags_, {
                <basic_string<i8>>::ctor_0(t_6.p(), c"V8_INTL_SUPPORT".as_ptr(), rt::zeroed!(allocator<i8>));
                t_6.live()
            }) = true;
        }
        {
            rt::temp!(t_7, basic_string<i8>);
            *unordered_map_string_bool::__Cr_op_index_string_ref_4ff6e(&raw mut (*this).build_flags_, {
                <basic_string<i8>>::ctor_0(
                    t_7.p(),
                    c"V8_ENABLE_SWISS_NAME_DICTIONARY".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t_7.live()
            }) = false;
        }
        {
            rt::temp!(t_8, basic_string<i8>);
            *unordered_map_string_bool::__Cr_op_index_string_ref_4ff6e(&raw mut (*this).build_flags_, {
                <basic_string<i8>>::ctor_0(
                    t_8.p(),
                    c"V8_ENABLE_DESCRIPTOR_ARRAY_LOOKUP_TABLE".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t_8.live()
            }) = false;
        }
        {
            rt::temp!(t_9, basic_string<i8>);
            *unordered_map_string_bool::__Cr_op_index_string_ref_4ff6e(&raw mut (*this).build_flags_, {
                <basic_string<i8>>::ctor_0(
                    t_9.p(),
                    c"V8_ENABLE_JAVASCRIPT_PROMISE_HOOKS".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t_9.live()
            }) = false;
        }
        {
            rt::temp!(t_10, basic_string<i8>);
            *unordered_map_string_bool::__Cr_op_index_string_ref_4ff6e(&raw mut (*this).build_flags_, {
                <basic_string<i8>>::ctor_0(
                    t_10.p(),
                    c"V8_ENABLE_CONTINUATION_PRESERVED_EMBEDDER_DATA".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t_10.live()
            }) = true;
        }
        {
            rt::temp!(t_11, basic_string<i8>);
            *unordered_map_string_bool::__Cr_op_index_string_ref_4ff6e(&raw mut (*this).build_flags_, {
                <basic_string<i8>>::ctor_0(t_11.p(), c"TRUE_FOR_TESTING".as_ptr(), rt::zeroed!(allocator<i8>));
                t_11.live()
            }) = true;
        }
        {
            rt::temp!(t_12, basic_string<i8>);
            *unordered_map_string_bool::__Cr_op_index_string_ref_4ff6e(&raw mut (*this).build_flags_, {
                <basic_string<i8>>::ctor_0(t_12.p(), c"FALSE_FOR_TESTING".as_ptr(), rt::zeroed!(allocator<i8>));
                t_12.live()
            }) = false;
        }
        {
            rt::temp!(t_13, basic_string<i8>);
            *unordered_map_string_bool::__Cr_op_index_string_ref_4ff6e(&raw mut (*this).build_flags_, {
                <basic_string<i8>>::ctor_0(
                    t_13.p(),
                    c"V8_SCRIPTORMODULE_LEGACY_LIFETIME".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t_13.live()
            }) = false;
        }
        {
            rt::temp!(t_14, basic_string<i8>);
            *unordered_map_string_bool::__Cr_op_index_string_ref_4ff6e(&raw mut (*this).build_flags_, {
                <basic_string<i8>>::ctor_0(t_14.p(), c"V8_ENABLE_WEBASSEMBLY".as_ptr(), rt::zeroed!(allocator<i8>));
                t_14.live()
            }) = true;
        }
        {
            rt::temp!(t_15, basic_string<i8>);
            *unordered_map_string_bool::__Cr_op_index_string_ref_4ff6e(&raw mut (*this).build_flags_, {
                <basic_string<i8>>::ctor_0(
                    t_15.p(),
                    c"WASM_CODE_POINTER_NEEDS_PADDING".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t_15.live()
            }) = TargetArchitecture::TaggedSize() == 8;
        }
        {
            rt::temp!(t_16, basic_string<i8>);
            *unordered_map_string_bool::__Cr_op_index_string_ref_4ff6e(&raw mut (*this).build_flags_, {
                <basic_string<i8>>::ctor_0(t_16.p(), c"V8_ENABLE_SANDBOX".as_ptr(), rt::zeroed!(allocator<i8>));
                t_16.live()
            }) = true;
        }
        {
            rt::temp!(t_17, basic_string<i8>);
            *unordered_map_string_bool::__Cr_op_index_string_ref_4ff6e(&raw mut (*this).build_flags_, {
                <basic_string<i8>>::ctor_0(t_17.p(), c"DEBUG".as_ptr(), rt::zeroed!(allocator<i8>));
                t_17.live()
            }) = false;
        }
        {
            rt::temp!(t_18, basic_string<i8>);
            *unordered_map_string_bool::__Cr_op_index_string_ref_4ff6e(&raw mut (*this).build_flags_, {
                <basic_string<i8>>::ctor_0(t_18.p(), c"V8_ENABLE_DRUMBRAKE".as_ptr(), rt::zeroed!(allocator<i8>));
                t_18.live()
            }) = false;
        }
        {
            rt::temp!(t_19, basic_string<i8>);
            *unordered_map_string_bool::__Cr_op_index_string_ref_4ff6e(&raw mut (*this).build_flags_, {
                <basic_string<i8>>::ctor_0(
                    t_19.p(),
                    c"V8_ENABLE_SEEDED_ARRAY_INDEX_HASH".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t_19.live()
            }) = false;
        }
        {
            rt::temp!(t_20, basic_string<i8>);
            *unordered_map_string_bool::__Cr_op_index_string_ref_4ff6e(&raw mut (*this).build_flags_, {
                <basic_string<i8>>::ctor_0(t_20.p(), c"V8_IS_TSAN".as_ptr(), rt::zeroed!(allocator<i8>));
                t_20.live()
            }) = false;
        }
    }

    #[inline]
    pub unsafe fn GetFlag(name: *const basic_string<i8>, mut production: *const i8) -> bool {
        let it: __hash_map_iterator<__hash_iterator_8302> = unordered_map_string_bool::__Cr_find_string_ref_afbfb(
            &raw mut (*ContextualVariable::<Self, Self>::base_Get_227fb()).build_flags_,
            name,
        );
        if __Cr_op_eq_T_T_95895::<basic_string<i8>, bool>(
            it,
            unordered_map_string_bool::end(&raw mut (*ContextualVariable::<Self, Self>::base_Get_227fb()).build_flags_),
        ) {
            {
                ReportError_i8_array_ref_d26d(
                    c"Unknown flag used in ".as_ptr() as *const [i8; 22],
                    &raw mut production,
                    c": ".as_ptr() as *const [i8; 3],
                    name,
                    c". Please add it to the list in BuildFlags.".as_ptr() as *const [i8; 43],
                );
                return rt::nothing();
            };
        }
        (*it.op_arrow()).second
    }
}

pub static ParseResultHolder_string_id: rt::Const<ParseResultHolderBase_TypeId> =
    rt::Const::new(parse_result_holder_base_type_id::kStdString);

pub static ParseResultHolder_bool_id: rt::Const<ParseResultHolderBase_TypeId> =
    rt::Const::new(parse_result_holder_base_type_id::kBool);

pub static ParseResultHolder_i32_id: rt::Const<ParseResultHolderBase_TypeId> =
    rt::Const::new(parse_result_holder_base_type_id::kInt32);

pub static ParseResultHolder_optional_i32_id: rt::Const<ParseResultHolderBase_TypeId> =
    rt::Const::new(parse_result_holder_base_type_id::kOptionalInt32);

pub static ParseResultHolder_f64_id: rt::Const<ParseResultHolderBase_TypeId> =
    rt::Const::new(parse_result_holder_base_type_id::kDouble);

pub static ParseResultHolder_IntegerLiteral_id: rt::Const<ParseResultHolderBase_TypeId> =
    rt::Const::new(parse_result_holder_base_type_id::kIntegerLiteral);

pub static ParseResultHolder_vector_string_id: rt::Const<ParseResultHolderBase_TypeId> =
    rt::Const::new(parse_result_holder_base_type_id::kStdVectorOfString);

pub static ParseResultHolder_Declaration_ptr_id: rt::Const<ParseResultHolderBase_TypeId> =
    rt::Const::new(parse_result_holder_base_type_id::kDeclarationPtr);

pub static ParseResultHolder_TypeExpression_ptr_id: rt::Const<ParseResultHolderBase_TypeId> =
    rt::Const::new(parse_result_holder_base_type_id::kTypeExpressionPtr);

pub static ParseResultHolder_optional_TypeExpression_ptr_id: rt::Const<ParseResultHolderBase_TypeId> =
    rt::Const::new(parse_result_holder_base_type_id::kOptionalTypeExpressionPtr);

pub static ParseResultHolder_TryHandler_ptr_id: rt::Const<ParseResultHolderBase_TypeId> =
    rt::Const::new(parse_result_holder_base_type_id::kTryHandlerPtr);

pub static ParseResultHolder_Expression_ptr_id: rt::Const<ParseResultHolderBase_TypeId> =
    rt::Const::new(parse_result_holder_base_type_id::kExpressionPtr);

pub static ParseResultHolder_Identifier_ptr_id: rt::Const<ParseResultHolderBase_TypeId> =
    rt::Const::new(parse_result_holder_base_type_id::kIdentifierPtr);

pub static ParseResultHolder_optional_Identifier_ptr_id: rt::Const<ParseResultHolderBase_TypeId> =
    rt::Const::new(parse_result_holder_base_type_id::kOptionalIdentifierPtr);

pub static ParseResultHolder_Statement_ptr_id: rt::Const<ParseResultHolderBase_TypeId> =
    rt::Const::new(parse_result_holder_base_type_id::kStatementPtr);

pub static ParseResultHolder_NameAndTypeExpression_id: rt::Const<ParseResultHolderBase_TypeId> =
    rt::Const::new(parse_result_holder_base_type_id::kNameAndTypeExpression);

pub static ParseResultHolder_EnumEntry_id: rt::Const<ParseResultHolderBase_TypeId> =
    rt::Const::new(parse_result_holder_base_type_id::kEnumEntry);

pub static ParseResultHolder_vector_EnumEntry_id: rt::Const<ParseResultHolderBase_TypeId> =
    rt::Const::new(parse_result_holder_base_type_id::kStdVectorOfEnumEntry);

pub static ParseResultHolder_NameAndExpression_id: rt::Const<ParseResultHolderBase_TypeId> =
    rt::Const::new(parse_result_holder_base_type_id::kNameAndExpression);

pub static ParseResultHolder_Annotation_id: rt::Const<ParseResultHolderBase_TypeId> =
    rt::Const::new(parse_result_holder_base_type_id::kAnnotation);

pub static ParseResultHolder_vector_Annotation_id: rt::Const<ParseResultHolderBase_TypeId> =
    rt::Const::new(parse_result_holder_base_type_id::kVectorOfAnnotation);

pub static ParseResultHolder_AnnotationParameter_id: rt::Const<ParseResultHolderBase_TypeId> =
    rt::Const::new(parse_result_holder_base_type_id::kAnnotationParameter);

pub static ParseResultHolder_optional_AnnotationParameter_id: rt::Const<ParseResultHolderBase_TypeId> =
    rt::Const::new(parse_result_holder_base_type_id::kOptionalAnnotationParameter);

pub static ParseResultHolder_ClassFieldExpression_id: rt::Const<ParseResultHolderBase_TypeId> =
    rt::Const::new(parse_result_holder_base_type_id::kClassFieldExpression);

pub static ParseResultHolder_StructFieldExpression_id: rt::Const<ParseResultHolderBase_TypeId> =
    rt::Const::new(parse_result_holder_base_type_id::kStructFieldExpression);

pub static ParseResultHolder_BitFieldDeclaration_id: rt::Const<ParseResultHolderBase_TypeId> =
    rt::Const::new(parse_result_holder_base_type_id::kBitFieldDeclaration);

pub static ParseResultHolder_vector_NameAndTypeExpression_id: rt::Const<ParseResultHolderBase_TypeId> =
    rt::Const::new(parse_result_holder_base_type_id::kStdVectorOfNameAndTypeExpression);

pub static ParseResultHolder_ImplicitParameters_id: rt::Const<ParseResultHolderBase_TypeId> =
    rt::Const::new(parse_result_holder_base_type_id::kImplicitParameters);

pub static ParseResultHolder_optional_ImplicitParameters_id: rt::Const<ParseResultHolderBase_TypeId> =
    rt::Const::new(parse_result_holder_base_type_id::kOptionalImplicitParameters);

pub static ParseResultHolder_vector_NameAndExpression_id: rt::Const<ParseResultHolderBase_TypeId> =
    rt::Const::new(parse_result_holder_base_type_id::kStdVectorOfNameAndExpression);

pub static ParseResultHolder_vector_ClassFieldExpression_id: rt::Const<ParseResultHolderBase_TypeId> =
    rt::Const::new(parse_result_holder_base_type_id::kStdVectorOfClassFieldExpression);

pub static ParseResultHolder_vector_StructFieldExpression_id: rt::Const<ParseResultHolderBase_TypeId> =
    rt::Const::new(parse_result_holder_base_type_id::kStdVectorOfStructFieldExpression);

pub static ParseResultHolder_vector_BitFieldDeclaration_id: rt::Const<ParseResultHolderBase_TypeId> =
    rt::Const::new(parse_result_holder_base_type_id::kStdVectorOfBitFieldDeclaration);

pub static ParseResultHolder_IncrementDecrementOperator_id: rt::Const<ParseResultHolderBase_TypeId> =
    rt::Const::new(parse_result_holder_base_type_id::kIncrementDecrementOperator);

pub static ParseResultHolder_optional_string_id: rt::Const<ParseResultHolderBase_TypeId> =
    rt::Const::new(parse_result_holder_base_type_id::kOptionalStdString);

pub static ParseResultHolder_vector_Statement_ptr_id: rt::Const<ParseResultHolderBase_TypeId> =
    rt::Const::new(parse_result_holder_base_type_id::kStdVectorOfStatementPtr);

pub static ParseResultHolder_vector_Declaration_ptr_id: rt::Const<ParseResultHolderBase_TypeId> =
    rt::Const::new(parse_result_holder_base_type_id::kStdVectorOfDeclarationPtr);

pub static ParseResultHolder_vector_vector_Declaration_ptr_id: rt::Const<ParseResultHolderBase_TypeId> =
    rt::Const::new(parse_result_holder_base_type_id::kStdVectorOfStdVectorOfDeclarationPtr);

pub static ParseResultHolder_vector_Expression_ptr_id: rt::Const<ParseResultHolderBase_TypeId> =
    rt::Const::new(parse_result_holder_base_type_id::kStdVectorOfExpressionPtr);

pub static ParseResultHolder_ExpressionWithSource_id: rt::Const<ParseResultHolderBase_TypeId> =
    rt::Const::new(parse_result_holder_base_type_id::kExpressionWithSource);

pub static ParseResultHolder_ParameterList_id: rt::Const<ParseResultHolderBase_TypeId> =
    rt::Const::new(parse_result_holder_base_type_id::kParameterList);

pub static ParseResultHolder_vector_TypeExpression_ptr_id: rt::Const<ParseResultHolderBase_TypeId> =
    rt::Const::new(parse_result_holder_base_type_id::kTypeList);

pub static ParseResultHolder_f7b6_id: rt::Const<ParseResultHolderBase_TypeId> =
    rt::Const::new(parse_result_holder_base_type_id::kOptionalTypeList);

pub static ParseResultHolder_LabelAndTypes_id: rt::Const<ParseResultHolderBase_TypeId> =
    rt::Const::new(parse_result_holder_base_type_id::kLabelAndTypes);

pub static ParseResultHolder_LabelAndTypesVector_id: rt::Const<ParseResultHolderBase_TypeId> =
    rt::Const::new(parse_result_holder_base_type_id::kStdVectorOfLabelAndTypes);

pub static ParseResultHolder_vector_TryHandler_ptr_id: rt::Const<ParseResultHolderBase_TypeId> =
    rt::Const::new(parse_result_holder_base_type_id::kStdVectorOfTryHandlerPtr);

pub static ParseResultHolder_optional_Statement_ptr_id: rt::Const<ParseResultHolderBase_TypeId> =
    rt::Const::new(parse_result_holder_base_type_id::kOptionalStatementPtr);

pub static ParseResultHolder_optional_Expression_ptr_id: rt::Const<ParseResultHolderBase_TypeId> =
    rt::Const::new(parse_result_holder_base_type_id::kOptionalExpressionPtr);

pub static ParseResultHolder_TypeswitchCase_id: rt::Const<ParseResultHolderBase_TypeId> =
    rt::Const::new(parse_result_holder_base_type_id::kTypeswitchCase);

pub static ParseResultHolder_vector_TypeswitchCase_id: rt::Const<ParseResultHolderBase_TypeId> =
    rt::Const::new(parse_result_holder_base_type_id::kStdVectorOfTypeswitchCase);

pub static ParseResultHolder_vector_Identifier_ptr_id: rt::Const<ParseResultHolderBase_TypeId> =
    rt::Const::new(parse_result_holder_base_type_id::kStdVectorOfIdentifierPtr);

pub static ParseResultHolder_optional_ClassBody_ptr_id: rt::Const<ParseResultHolderBase_TypeId> =
    rt::Const::new(parse_result_holder_base_type_id::kOptionalClassBody);

pub static ParseResultHolder_GenericParameter_id: rt::Const<ParseResultHolderBase_TypeId> =
    rt::Const::new(parse_result_holder_base_type_id::kGenericParameter);

pub static ParseResultHolder_GenericParameters_id: rt::Const<ParseResultHolderBase_TypeId> =
    rt::Const::new(parse_result_holder_base_type_id::kGenericParameters);

pub unsafe fn AddGlobalDeclarations(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let mut declarations = rt::room!(vector_Declaration_ptr);
    ParseResultIterator::NextAs_vector_Declaration_ptr(&raw mut declarations, child_results);
    let _declarations = rt::guard(&raw mut declarations);
    for declaration in rt::values(
        vector_Declaration_ptr::begin(&raw mut declarations).__i_,
        vector_Declaration_ptr::end(&raw mut declarations).__i_,
    ) {
        vector_Declaration_ptr::__Cr_push_back_T_dbd19(
            Ast::declarations(ContextualVariable::<CurrentAst, Ast>::base_Get_55196()),
            declaration,
        );
    }
    *ret = __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::__Cr_new_nullopt_t_77985(nullopt);
}

pub unsafe fn NamingConventionError_string_ref(
    type_: *const basic_string<i8>,
    name: *const basic_string<i8>,
    convention: *const basic_string<i8>,
    pos: SourcePosition,
) {
    {
        rt::temp!(t_1, MessageBuilder);
        MessageBuilder::Position(
            {
                Lint_string_ref_ec03(
                    t_1.p(),
                    type_,
                    c" \"".as_ptr() as *const [i8; 3],
                    name,
                    c"\" does not follow \"".as_ptr() as *const [i8; 20],
                    convention,
                    c"\" naming convention.".as_ptr() as *const [i8; 21],
                );
                t_1.live()
            },
            pos,
        );
    }
}

pub unsafe fn NamingConventionError(
    type_: *const basic_string<i8>,
    name: *const Identifier,
    convention: *const basic_string<i8>,
) {
    NamingConventionError_string_ref(type_, &raw const (*name).value, convention, (*name).base.pos);
}

pub unsafe fn LintGenericParameters(parameters: *const GenericParameters) {
    for parameter in
        rt::values(GenericParameters::begin_const(parameters).__i_, GenericParameters::end_const(parameters).__i_)
    {
        if !IsUpperCamelCase(<basic_string<i8>>::to_string_view(&raw const (*parameter.name).value)) {
            {
                rt::temp!(t_1, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                NamingConventionError(
                    {
                        <basic_string<i8>>::ctor_0(t_1.p(), c"Generic parameter".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_1.live()
                    },
                    parameter.name,
                    {
                        <basic_string<i8>>::ctor_0(t_2.p(), c"UpperCamelCase".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                );
            }
        }
    }
}

pub unsafe fn ConcatList(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let mut list_of_lists = rt::room!(vector_vector_Declaration_ptr);
    ParseResultIterator::NextAs_vector_vector_Declaration_ptr(&raw mut list_of_lists, child_results);
    let _list_of_lists = rt::guard(&raw mut list_of_lists);
    let mut result: vector_Declaration_ptr = vector_Declaration_ptr::new();
    let _result = rt::guard(&raw mut result);
    for list in rt::each(
        vector_vector_Declaration_ptr::begin(&raw mut list_of_lists).__i_,
        vector_vector_Declaration_ptr::end(&raw mut list_of_lists).__i_,
    ) {
        vector_Declaration_ptr::insert_1614(
            &raw mut result,
            __wrap_iter::<*const *mut Declaration>::new_T_56(vector_Declaration_ptr::end(&raw mut result)),
            vector_Declaration_ptr::begin(list),
            vector_Declaration_ptr::end(list),
        );
    }
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_vector_Declaration_ptr(
                &mut rt::scoped(vector_Declaration_ptr::__Cr_new_T_8c437(&raw mut result)).0,
            ))
            .0,
        )
    };
}

pub unsafe fn CheckNotDeferredStatement(statement: *mut Statement) {
    rt::local!(source_position, ContextualVariable_Scope<CurrentSourcePosition, SourcePosition>);
    ContextualVariable_Scope::<CurrentSourcePosition, SourcePosition>::ctor_SourcePosition_ref_39(
        source_position,
        &raw mut (*statement).base.pos,
    );
    let _source_position = rt::guard(source_position);
    let block: *mut BlockStatement = BlockStatement::DynamicCast(statement as *mut AstNode);
    if !block.is_null() {
        if (*block).deferred {
            {
                rt::temp!(t_1, MessageBuilder);
                Lint::<72>(
                    t_1.p(),
                    c"cannot use deferred with a statement block here, it will have no effect".as_ptr()
                        as *const [i8; 72],
                );
                t_1.live();
            }
        }
    }
}

pub unsafe fn AddConstexpr(type_: *mut TypeExpression) -> *mut TypeExpression {
    let basic: *mut BasicTypeExpression = BasicTypeExpression::DynamicCast(type_ as *mut AstNode);
    if basic.is_null() {
        {
            rt::temp!(t_1, MessageBuilder);
            {
                MessageBuilder::Throw({
                    Error_i8_array_ref_80::<28>(t_1.p(), c"Unsupported extends clause.".as_ptr() as *const [i8; 28]);
                    t_1.live()
                });
                return rt::nothing();
            }
        }
    }
    {
        rt::temp!(t_2, vector_string);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_4, vector_TypeExpression_ptr);
        MakeNode_592d(
            {
                vector_string::__Cr_ctor_vector_string_ref_d842b(t_2.p(), &raw const (*basic).namespace_qualification);
                t_2.live()
            },
            MakeNode_Identifier_string({
                op_add_i8_char_traits_i8_allocator_i8(
                    t_3.p(),
                    *CONSTEXPR_TYPE_PREFIX.p(),
                    &raw const (*(*basic).name).value,
                );
                t_3.live()
            }),
            {
                vector_TypeExpression_ptr::__Cr_ctor_T_7b1d7(t_4.p(), &raw const (*basic).generic_arguments);
                t_4.live()
            },
        ) as *mut TypeExpression
    }
}

pub unsafe fn MakeCall_IdentifierExpression_ptr(
    callee: *mut IdentifierExpression,
    mut target: __Cr_optional_15d95<*mut Expression>,
    arguments: *mut __Cr_vector_Expression_ptr_8aae8,
    otherwise: *const __Cr_vector_Statement_ptr_8e4f4,
) -> *mut Expression {
    let mut labels: __Cr_vector_Identifier_ptr_91199 = __Cr_vector_Identifier_ptr_91199::new();
    let _labels = rt::guard(&raw mut labels);
    // All IdentifierExpressions are treated as label names and can be directly
    // used as labels identifiers. All other statements in a call's otherwise
    // must create intermediate Labels for the otherwise's statement code.
    let mut label_id_count: usize = 0;
    let mut temp_labels: vector_TryHandler_ptr = vector_TryHandler_ptr::new();
    let _temp_labels = rt::guard(&raw mut temp_labels);
    for statement in rt::values(
        __Cr_vector_Statement_ptr_8e4f4::begin_const(otherwise).__i_,
        __Cr_vector_Statement_ptr_8e4f4::end_const(otherwise).__i_,
    ) {
        let e: *mut ExpressionStatement = ExpressionStatement::DynamicCast(statement as *mut AstNode);
        if !e.is_null() {
            let id: *mut IdentifierExpression = IdentifierExpression::DynamicCast((*e).expression as *mut AstNode);
            if !id.is_null() {
                if !vector_TypeExpression_ptr::empty(&raw const (*id).generic_arguments) {
                    {
                        ReportError::<50>(
                            c"An otherwise label cannot have generic parameters".as_ptr() as *const [i8; 50]
                        );
                        return rt::nothing();
                    };
                }
                __Cr_vector_Identifier_ptr_91199::__Cr_push_back_T_dbd19(&raw mut labels, (*id).name);
                continue;
            }
        }
        let mut label_name = rt::room!(basic_string<i8>);
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                &raw mut label_name,
                {
                    <basic_string<i8>>::ctor_0(t_1.p(), c"__label".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                {
                    to_string_usize(t_2.p(), label_id_count);
                    t_2.live()
                },
            );
        }
        let _label_name = rt::guard(&raw mut label_name);
        label_id_count = label_id_count.wrapping_add(1);
        let label_id: *mut Identifier = {
            rt::temp!(t_3, basic_string<i8>);
            MakeNode_Identifier_string({
                <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_3.p(), &raw const label_name);
                t_3.live()
            })
        };
        (*label_id).base.pos = SourcePosition::Invalid();
        __Cr_vector_Identifier_ptr_91199::__Cr_push_back_T_dbd19(&raw mut labels, label_id);
        let handler: *mut TryHandler = {
            rt::temp!(t_4, ParameterList);
            MakeNode_TryHandler_8a4b(
                try_handler_handler_kind::kLabel,
                label_id,
                {
                    ParameterList::Empty(t_4.p());
                    t_4.live()
                },
                statement,
            )
        };
        vector_TryHandler_ptr::__Cr_push_back_T_dbd19(&raw mut temp_labels, handler);
    }
    // Create nested try-label expression for all of the temporary Labels that
    // were created.
    let mut result: *mut Expression = if target.__Cr_to_bool_const_b2e93() {
        MakeNode_eb20(
            *__Cr_optional_15d95::<*mut Expression>::__Cr_op_deref_67575(&raw mut target),
            callee,
            &mut rt::scoped(__Cr_vector_Expression_ptr_8aae8::__Cr_new_T_8c437(arguments)).0,
            &mut rt::scoped(__Cr_vector_Identifier_ptr_91199::__Cr_new_T_8c437(&raw mut labels)).0,
        ) as *mut Expression
    } else {
        MakeNode_CallExpression_dc5e(
            callee,
            &mut rt::scoped(__Cr_vector_Expression_ptr_8aae8::__Cr_new_T_8c437(arguments)).0,
            &mut rt::scoped(__Cr_vector_Identifier_ptr_91199::__Cr_new_T_8c437(&raw mut labels)).0,
        ) as *mut Expression
    };
    for label in rt::values(
        vector_TryHandler_ptr::begin(&raw mut temp_labels).__i_,
        vector_TryHandler_ptr::end(&raw mut temp_labels).__i_,
    ) {
        result = MakeNode_f4b6(result, label) as *mut Expression;
    }
    result
}

pub unsafe fn MakeCall_Identifier_ptr(
    callee: *mut Identifier,
    generic_arguments: *const vector_TypeExpression_ptr,
    arguments: *const __Cr_vector_Expression_ptr_8aae8,
    otherwise: *const __Cr_vector_Statement_ptr_8e4f4,
) -> *mut Expression {
    rt::temp!(t_1, vector_TypeExpression_ptr);
    rt::temp!(t_2, __Cr_vector_Expression_ptr_8aae8);
    rt::ok!(MakeCall_IdentifierExpression_ptr(
        MakeNode_cea2(callee, {
            vector_TypeExpression_ptr::__Cr_ctor_T_7b1d7(t_1.p(), generic_arguments);
            t_1.live()
        }),
        __Cr_optional_15d95::<*mut Expression>::__Cr_new_nullopt_t_f4201(nullopt),
        {
            __Cr_vector_Expression_ptr_8aae8::__Cr_ctor_T_7b1d7(t_2.p(), arguments);
            t_2.live()
        },
        otherwise
    ))
}

pub unsafe fn MakeCall(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let callee: *mut Expression = ParseResultIterator::NextAs_Expression_ptr(child_results);
    let mut args = rt::room!(__Cr_vector_Expression_ptr_8aae8);
    ParseResultIterator::NextAs_vector_Expression_ptr(&raw mut args, child_results);
    let _args = rt::guard(&raw mut args);
    let mut otherwise = rt::room!(__Cr_vector_Statement_ptr_8e4f4);
    ParseResultIterator::NextAs_vector_Statement_ptr(&raw mut otherwise, child_results);
    let _otherwise = rt::guard(&raw mut otherwise);
    let target: *mut IdentifierExpression = IdentifierExpression::cast(callee as *mut AstNode);
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_Expression_ptr(rt::ok!(MakeCall_IdentifierExpression_ptr(
                target,
                __Cr_optional_15d95::<*mut Expression>::__Cr_new_nullopt_t_f4201(nullopt),
                &mut rt::scoped(__Cr_vector_Expression_ptr_8aae8::__Cr_new_T_8c437(&raw mut args)).0,
                &raw const otherwise
            ))))
            .0,
        )
    };
}

pub unsafe fn MakeMethodCall(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let this_arg: *mut Expression = ParseResultIterator::NextAs_Expression_ptr(child_results);
    let callee: *mut Identifier = ParseResultIterator::NextAs_Identifier_ptr(child_results);
    let mut args = rt::room!(__Cr_vector_Expression_ptr_8aae8);
    ParseResultIterator::NextAs_vector_Expression_ptr(&raw mut args, child_results);
    let _args = rt::guard(&raw mut args);
    let mut otherwise = rt::room!(__Cr_vector_Statement_ptr_8e4f4);
    ParseResultIterator::NextAs_vector_Statement_ptr(&raw mut otherwise, child_results);
    let _otherwise = rt::guard(&raw mut otherwise);
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_Expression_ptr(rt::ok!(MakeCall_IdentifierExpression_ptr(
                MakeNode_810f(callee),
                __Cr_optional_15d95::<*mut Expression>::__Cr_new_T_389_124fd(this_arg),
                &mut rt::scoped(__Cr_vector_Expression_ptr_8aae8::__Cr_new_T_8c437(&raw mut args)).0,
                &raw const otherwise
            ))))
            .0,
        )
    };
}

pub unsafe fn MakeNewExpression(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let clear_padding: bool = ParseResultIterator::NextAs_bool(child_results);
    let type_: *mut TypeExpression = ParseResultIterator::NextAs_TypeExpression_ptr(child_results);
    let mut initializers = rt::room!(vector_NameAndExpression);
    ParseResultIterator::NextAs_vector_NameAndExpression(&raw mut initializers, child_results);
    let _initializers = rt::guard(&raw mut initializers);
    let result = MakeNode_NewExpression_afda(
        type_,
        &mut rt::scoped(vector_NameAndExpression::__Cr_new_T_8c437(&raw mut initializers)).0,
        clear_padding,
    ) as *mut Expression;
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_Expression_ptr(result)).0,
        )
    };
}

pub unsafe fn MakeBinaryOperator(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let left: *mut Expression = ParseResultIterator::NextAs_Expression_ptr(child_results);
    let op: *mut Identifier = ParseResultIterator::NextAs_Identifier_ptr(child_results);
    let right: *mut Expression = ParseResultIterator::NextAs_Expression_ptr(child_results);
    *ret = {
        rt::temp!(t_2, vector_TypeExpression_ptr);
        let mut t_3 = rt::room!([*mut Expression; 2]);
        rt::temp!(t_1, __Cr_vector_Expression_ptr_8aae8);
        rt::temp!(t_4, __Cr_vector_Statement_ptr_8e4f4);
        rt::temp!(t_5, ParseResult);
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref({
            *t_5.p() = ParseResult::new_Expression_ptr(rt::ok!(MakeCall_Identifier_ptr(
                op,
                {
                    *t_2.p() = vector_TypeExpression_ptr::new();
                    t_2.live()
                },
                {
                    __Cr_vector_Expression_ptr_8aae8::__Cr_ctor_T_65955(
                        t_1.p(),
                        initializer_list::<*mut Expression> {
                            __begin_: {
                                t_3 = [left, right];
                                &raw const t_3
                            } as *const *mut Expression,
                            __size_: 2,
                        },
                    );
                    t_1.live()
                },
                {
                    *t_4.p() = __Cr_vector_Statement_ptr_8e4f4::new();
                    t_4.live()
                }
            )));
            t_5.live()
        })
    };
}

pub unsafe fn MakeIntrinsicCallExpression(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let callee: *mut Identifier = ParseResultIterator::NextAs_Identifier_ptr(child_results);
    let mut generic_arguments = rt::room!(vector_TypeExpression_ptr);
    ParseResultIterator::NextAs_vector_TypeExpression_ptr(&raw mut generic_arguments, child_results);
    let _generic_arguments = rt::guard(&raw mut generic_arguments);
    let mut args = rt::room!(__Cr_vector_Expression_ptr_8aae8);
    ParseResultIterator::NextAs_vector_Expression_ptr(&raw mut args, child_results);
    let _args = rt::guard(&raw mut args);
    let result = MakeNode_0a28(
        callee,
        &mut rt::scoped(vector_TypeExpression_ptr::__Cr_new_T_8c437(&raw mut generic_arguments)).0,
        &mut rt::scoped(__Cr_vector_Expression_ptr_8aae8::__Cr_new_T_8c437(&raw mut args)).0,
    ) as *mut Expression;
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_Expression_ptr(result)).0,
        )
    };
}

pub unsafe fn MakeUnaryOperator(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let op: *mut Identifier = ParseResultIterator::NextAs_Identifier_ptr(child_results);
    let e: *mut Expression = ParseResultIterator::NextAs_Expression_ptr(child_results);
    *ret = {
        rt::temp!(t_2, vector_TypeExpression_ptr);
        let mut t_3 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_1, __Cr_vector_Expression_ptr_8aae8);
        rt::temp!(t_4, __Cr_vector_Statement_ptr_8e4f4);
        rt::temp!(t_5, ParseResult);
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref({
            *t_5.p() = ParseResult::new_Expression_ptr(rt::ok!(MakeCall_Identifier_ptr(
                op,
                {
                    *t_2.p() = vector_TypeExpression_ptr::new();
                    t_2.live()
                },
                {
                    __Cr_vector_Expression_ptr_8aae8::__Cr_ctor_T_65955(
                        t_1.p(),
                        initializer_list::<*mut Expression> {
                            __begin_: {
                                t_3 = [e];
                                &raw const t_3
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    t_1.live()
                },
                {
                    *t_4.p() = __Cr_vector_Statement_ptr_8e4f4::new();
                    t_4.live()
                }
            )));
            t_5.live()
        })
    };
}

pub unsafe fn MakeSpreadExpression(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let spreadee: *mut Expression = ParseResultIterator::NextAs_Expression_ptr(child_results);
    let result = MakeNode_SpreadExpression_Expression_ptr(spreadee) as *mut Expression;
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_Expression_ptr(result)).0,
        )
    };
}

pub unsafe fn MakeImplicitParameterList(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let kind: *mut Identifier = ParseResultIterator::NextAs_Identifier_ptr(child_results);
    let mut parameters = rt::room!(vector_NameAndTypeExpression);
    ParseResultIterator::NextAs_vector_NameAndTypeExpression(&raw mut parameters, child_results);
    let _parameters = rt::guard(&raw mut parameters);
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_ImplicitParameters(
                &mut rt::scoped(ImplicitParameters {
                    kind,
                    parameters: vector_NameAndTypeExpression::__Cr_new_T_8c437(&raw mut parameters),
                })
                .0,
            ))
            .0,
        )
    };
}

pub unsafe fn AddParameter(parameter_list: *mut ParameterList, param: *const NameAndTypeExpression) {
    if !IsLowerCamelCase(<basic_string<i8>>::to_string_view(&raw const (*(*param).name).value)) {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            NamingConventionError(
                {
                    <basic_string<i8>>::ctor_0(t_1.p(), c"Parameter".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                (*param).name,
                {
                    <basic_string<i8>>::ctor_0(t_2.p(), c"lowerCamelCase".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
            );
        }
    }
    __Cr_vector_Identifier_ptr_91199::__Cr_push_back_T_dbd19(&raw mut (*parameter_list).names, (*param).name);
    vector_TypeExpression_ptr::__Cr_push_back_T_dbd19(&raw mut (*parameter_list).types, (*param).type_);
}

pub unsafe fn MakeParameterList_0_0(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let mut implicit_params =
        rt::room!(__Cr_optional_695cf<ImplicitParameters, __optional_move_base_ImplicitParameters_0>);
    ParseResultIterator::NextAs_optional_ImplicitParameters(&raw mut implicit_params, child_results);
    let _implicit_params = rt::guard(&raw mut implicit_params);
    rt::local!(result, ParameterList);
    ParameterList::ctor(result);
    let _result = rt::guard(result);
    (*result).has_varargs = false;
    (*result).implicit_count = 0;
    (*result).implicit_kind = implicit_kind::kNoImplicit;
    if __Cr_optional_695cf::<ImplicitParameters, __optional_move_base_ImplicitParameters_0>::__Cr_to_bool_const_a5a8d(
        &raw const implicit_params,
    ) {
        (*result).implicit_count = vector_NameAndTypeExpression::size(&raw const (*__Cr_optional_695cf::<ImplicitParameters, __optional_move_base_ImplicitParameters_0>::__Cr_op_arrow_85e75(&raw mut implicit_params)).parameters);
        if op_eq_i8_char_traits_i8_allocator_i8(&raw const (*(*__Cr_optional_695cf::<ImplicitParameters, __optional_move_base_ImplicitParameters_0>::__Cr_op_arrow_85e75(&raw mut implicit_params)).kind).value, c"implicit".as_ptr()) {
            (*result).implicit_kind = implicit_kind::kImplicit;
        } else {
            (*result).implicit_kind = implicit_kind::kJSImplicit;
        }
        (*result).implicit_kind_pos = (*(*__Cr_optional_695cf::<
            ImplicitParameters,
            __optional_move_base_ImplicitParameters_0,
        >::__Cr_op_arrow_85e75(&raw mut implicit_params))
        .kind)
            .base
            .pos;
        let range_1 = &raw mut (*__Cr_optional_695cf::<ImplicitParameters, __optional_move_base_ImplicitParameters_0>::__Cr_op_arrow_85e75(&raw mut implicit_params)).parameters;
        for implicit_param in
            rt::each(vector_NameAndTypeExpression::begin(range_1).__i_, vector_NameAndTypeExpression::end(range_1).__i_)
        {
            AddParameter(result, implicit_param);
        }
    }
    {
        let mut explicit_types = rt::room!(vector_TypeExpression_ptr);
        ParseResultIterator::NextAs_vector_TypeExpression_ptr(&raw mut explicit_types, child_results);
        let _explicit_types = rt::guard(&raw mut explicit_types);
        for explicit_type in rt::values(
            vector_TypeExpression_ptr::begin(&raw mut explicit_types).__i_,
            vector_TypeExpression_ptr::end(&raw mut explicit_types).__i_,
        ) {
            vector_TypeExpression_ptr::__Cr_push_back_T_dbd19(&raw mut (*result).types, explicit_type);
        }
    }
    *ret = {
        rt::temp!(t_1, ParameterList);
        rt::temp!(t_2, ParseResult);
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref({
            *t_2.p() = ParseResult::new_ParameterList({
                ParameterList::torque_ctor_ParameterList_ref_52ac9(t_1.p(), result);
                t_1.live()
            });
            t_2.live()
        })
    };
}

pub unsafe fn MakeParameterList_0_1(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let mut implicit_params =
        rt::room!(__Cr_optional_695cf<ImplicitParameters, __optional_move_base_ImplicitParameters_0>);
    ParseResultIterator::NextAs_optional_ImplicitParameters(&raw mut implicit_params, child_results);
    let _implicit_params = rt::guard(&raw mut implicit_params);
    rt::local!(result, ParameterList);
    ParameterList::ctor(result);
    let _result = rt::guard(result);
    (*result).has_varargs = false;
    (*result).implicit_count = 0;
    (*result).implicit_kind = implicit_kind::kNoImplicit;
    if __Cr_optional_695cf::<ImplicitParameters, __optional_move_base_ImplicitParameters_0>::__Cr_to_bool_const_a5a8d(
        &raw const implicit_params,
    ) {
        (*result).implicit_count = vector_NameAndTypeExpression::size(&raw const (*__Cr_optional_695cf::<ImplicitParameters, __optional_move_base_ImplicitParameters_0>::__Cr_op_arrow_85e75(&raw mut implicit_params)).parameters);
        if op_eq_i8_char_traits_i8_allocator_i8(&raw const (*(*__Cr_optional_695cf::<ImplicitParameters, __optional_move_base_ImplicitParameters_0>::__Cr_op_arrow_85e75(&raw mut implicit_params)).kind).value, c"implicit".as_ptr()) {
            (*result).implicit_kind = implicit_kind::kImplicit;
        } else {
            (*result).implicit_kind = implicit_kind::kJSImplicit;
        }
        (*result).implicit_kind_pos = (*(*__Cr_optional_695cf::<
            ImplicitParameters,
            __optional_move_base_ImplicitParameters_0,
        >::__Cr_op_arrow_85e75(&raw mut implicit_params))
        .kind)
            .base
            .pos;
        let range_1 = &raw mut (*__Cr_optional_695cf::<ImplicitParameters, __optional_move_base_ImplicitParameters_0>::__Cr_op_arrow_85e75(&raw mut implicit_params)).parameters;
        for implicit_param in
            rt::each(vector_NameAndTypeExpression::begin(range_1).__i_, vector_NameAndTypeExpression::end(range_1).__i_)
        {
            AddParameter(result, implicit_param);
        }
    }
    {
        let mut explicit_params = rt::room!(vector_NameAndTypeExpression);
        ParseResultIterator::NextAs_vector_NameAndTypeExpression(&raw mut explicit_params, child_results);
        let _explicit_params = rt::guard(&raw mut explicit_params);
        rt::local!(arguments_variable, basic_string<i8>);
        <basic_string<i8>>::ctor_0(arguments_variable, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        let _arguments_variable = rt::guard(arguments_variable);
        for param in rt::each(
            vector_NameAndTypeExpression::begin(&raw mut explicit_params).__i_,
            vector_NameAndTypeExpression::end(&raw mut explicit_params).__i_,
        ) {
            AddParameter(result, param);
        }
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*result).arguments_variable, arguments_variable);
    }
    *ret = {
        rt::temp!(t_1, ParameterList);
        rt::temp!(t_2, ParseResult);
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref({
            *t_2.p() = ParseResult::new_ParameterList({
                ParameterList::torque_ctor_ParameterList_ref_52ac9(t_1.p(), result);
                t_1.live()
            });
            t_2.live()
        })
    };
}

pub unsafe fn MakeParameterList_1_0(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let mut implicit_params =
        rt::room!(__Cr_optional_695cf<ImplicitParameters, __optional_move_base_ImplicitParameters_0>);
    ParseResultIterator::NextAs_optional_ImplicitParameters(&raw mut implicit_params, child_results);
    let _implicit_params = rt::guard(&raw mut implicit_params);
    rt::local!(result, ParameterList);
    ParameterList::ctor(result);
    let _result = rt::guard(result);
    (*result).has_varargs = true;
    (*result).implicit_count = 0;
    (*result).implicit_kind = implicit_kind::kNoImplicit;
    if __Cr_optional_695cf::<ImplicitParameters, __optional_move_base_ImplicitParameters_0>::__Cr_to_bool_const_a5a8d(
        &raw const implicit_params,
    ) {
        (*result).implicit_count = vector_NameAndTypeExpression::size(&raw const (*__Cr_optional_695cf::<ImplicitParameters, __optional_move_base_ImplicitParameters_0>::__Cr_op_arrow_85e75(&raw mut implicit_params)).parameters);
        if op_eq_i8_char_traits_i8_allocator_i8(&raw const (*(*__Cr_optional_695cf::<ImplicitParameters, __optional_move_base_ImplicitParameters_0>::__Cr_op_arrow_85e75(&raw mut implicit_params)).kind).value, c"implicit".as_ptr()) {
            (*result).implicit_kind = implicit_kind::kImplicit;
        } else {
            (*result).implicit_kind = implicit_kind::kJSImplicit;
        }
        (*result).implicit_kind_pos = (*(*__Cr_optional_695cf::<
            ImplicitParameters,
            __optional_move_base_ImplicitParameters_0,
        >::__Cr_op_arrow_85e75(&raw mut implicit_params))
        .kind)
            .base
            .pos;
        let range_1 = &raw mut (*__Cr_optional_695cf::<ImplicitParameters, __optional_move_base_ImplicitParameters_0>::__Cr_op_arrow_85e75(&raw mut implicit_params)).parameters;
        for implicit_param in
            rt::each(vector_NameAndTypeExpression::begin(range_1).__i_, vector_NameAndTypeExpression::end(range_1).__i_)
        {
            AddParameter(result, implicit_param);
        }
    }
    {
        let mut explicit_types = rt::room!(vector_TypeExpression_ptr);
        ParseResultIterator::NextAs_vector_TypeExpression_ptr(&raw mut explicit_types, child_results);
        let _explicit_types = rt::guard(&raw mut explicit_types);
        for explicit_type in rt::values(
            vector_TypeExpression_ptr::begin(&raw mut explicit_types).__i_,
            vector_TypeExpression_ptr::end(&raw mut explicit_types).__i_,
        ) {
            vector_TypeExpression_ptr::__Cr_push_back_T_dbd19(&raw mut (*result).types, explicit_type);
        }
    }
    *ret = {
        rt::temp!(t_1, ParameterList);
        rt::temp!(t_2, ParseResult);
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref({
            *t_2.p() = ParseResult::new_ParameterList({
                ParameterList::torque_ctor_ParameterList_ref_52ac9(t_1.p(), result);
                t_1.live()
            });
            t_2.live()
        })
    };
}

pub unsafe fn MakeParameterList_1_1(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let mut implicit_params =
        rt::room!(__Cr_optional_695cf<ImplicitParameters, __optional_move_base_ImplicitParameters_0>);
    ParseResultIterator::NextAs_optional_ImplicitParameters(&raw mut implicit_params, child_results);
    let _implicit_params = rt::guard(&raw mut implicit_params);
    rt::local!(result, ParameterList);
    ParameterList::ctor(result);
    let _result = rt::guard(result);
    (*result).has_varargs = true;
    (*result).implicit_count = 0;
    (*result).implicit_kind = implicit_kind::kNoImplicit;
    if __Cr_optional_695cf::<ImplicitParameters, __optional_move_base_ImplicitParameters_0>::__Cr_to_bool_const_a5a8d(
        &raw const implicit_params,
    ) {
        (*result).implicit_count = vector_NameAndTypeExpression::size(&raw const (*__Cr_optional_695cf::<ImplicitParameters, __optional_move_base_ImplicitParameters_0>::__Cr_op_arrow_85e75(&raw mut implicit_params)).parameters);
        if op_eq_i8_char_traits_i8_allocator_i8(&raw const (*(*__Cr_optional_695cf::<ImplicitParameters, __optional_move_base_ImplicitParameters_0>::__Cr_op_arrow_85e75(&raw mut implicit_params)).kind).value, c"implicit".as_ptr()) {
            (*result).implicit_kind = implicit_kind::kImplicit;
        } else {
            (*result).implicit_kind = implicit_kind::kJSImplicit;
        }
        (*result).implicit_kind_pos = (*(*__Cr_optional_695cf::<
            ImplicitParameters,
            __optional_move_base_ImplicitParameters_0,
        >::__Cr_op_arrow_85e75(&raw mut implicit_params))
        .kind)
            .base
            .pos;
        let range_1 = &raw mut (*__Cr_optional_695cf::<ImplicitParameters, __optional_move_base_ImplicitParameters_0>::__Cr_op_arrow_85e75(&raw mut implicit_params)).parameters;
        for implicit_param in
            rt::each(vector_NameAndTypeExpression::begin(range_1).__i_, vector_NameAndTypeExpression::end(range_1).__i_)
        {
            AddParameter(result, implicit_param);
        }
    }
    {
        let mut explicit_params = rt::room!(vector_NameAndTypeExpression);
        ParseResultIterator::NextAs_vector_NameAndTypeExpression(&raw mut explicit_params, child_results);
        let _explicit_params = rt::guard(&raw mut explicit_params);
        rt::local!(arguments_variable, basic_string<i8>);
        <basic_string<i8>>::ctor_0(arguments_variable, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        let _arguments_variable = rt::guard(arguments_variable);
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(arguments_variable, {
                ParseResultIterator::NextAs_string(t_1.p(), child_results);
                t_1.live()
            });
        }
        for param in rt::each(
            vector_NameAndTypeExpression::begin(&raw mut explicit_params).__i_,
            vector_NameAndTypeExpression::end(&raw mut explicit_params).__i_,
        ) {
            AddParameter(result, param);
        }
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*result).arguments_variable, arguments_variable);
    }
    *ret = {
        rt::temp!(t_2, ParameterList);
        rt::temp!(t_3, ParseResult);
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref({
            *t_3.p() = ParseResult::new_ParameterList({
                ParameterList::torque_ctor_ParameterList_ref_52ac9(t_2.p(), result);
                t_2.live()
            });
            t_3.live()
        })
    };
}

pub unsafe fn MakeAssertStatement(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    rt::local!(kind_string, basic_string<i8>);
    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
        kind_string,
        &raw const (*ParseResultIterator::NextAs_Identifier_ptr(child_results)).value,
    );
    let _kind_string = rt::guard(kind_string);
    let mut expr_with_source = rt::room!(ExpressionWithSource);
    ParseResultIterator::NextAs_ExpressionWithSource(&raw mut expr_with_source, child_results);
    let _expr_with_source = rt::guard(&raw mut expr_with_source);
    let kind: AssertStatement_AssertKind = if op_eq_i8_char_traits_i8_allocator_i8(kind_string, c"dcheck".as_ptr()) {
        assert_statement_assert_kind::kDcheck
    } else if op_eq_i8_char_traits_i8_allocator_i8(kind_string, c"check".as_ptr()) {
        assert_statement_assert_kind::kCheck
    } else if op_eq_i8_char_traits_i8_allocator_i8(kind_string, c"sbxcheck".as_ptr()) {
        assert_statement_assert_kind::kSbxCheck
    } else if op_eq_i8_char_traits_i8_allocator_i8(kind_string, c"static_assert".as_ptr()) {
        assert_statement_assert_kind::kStaticAssert
    } else {
        rt::fatal!(V8_Fatal, c"unreachable code")
    };
    let result: *mut Statement = {
        rt::temp!(t_1, basic_string<i8>);
        MakeNode_AssertStatement_20bb(kind, expr_with_source.expression, {
            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_1.p(), &raw const expr_with_source.source);
            t_1.live()
        }) as *mut Statement
    };
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_Statement_ptr(result)).0,
        )
    };
}

pub unsafe fn MakeDebugStatement(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    rt::local!(kind, basic_string<i8>);
    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
        kind,
        &raw const (*ParseResultIterator::NextAs_Identifier_ptr(child_results)).value,
    );
    let _kind = rt::guard(kind);
    let result = MakeNode_DebugStatement_Kind(if op_eq_i8_char_traits_i8_allocator_i8(kind, c"unreachable".as_ptr()) {
        debug_statement_kind::kUnreachable
    } else {
        debug_statement_kind::kDebug
    }) as *mut Statement;
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_Statement_ptr(result)).0,
        )
    };
}

pub unsafe fn DeprecatedMakeVoidType(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    {
        rt::temp!(t_1, MessageBuilder);
        Error_i8_array_ref_80::<56>(
            t_1.p(),
            c"Default void return types are deprecated. Add `: void`.".as_ptr() as *const [i8; 56],
        );
        t_1.live();
    }
    let result = MakeNode_592d(
        &mut rt::scoped(vector_string::new()).0,
        MakeNode_Identifier_const_i8_ptr(c"void".as_ptr()),
        &mut rt::scoped(vector_TypeExpression_ptr::new()).0,
    ) as *mut TypeExpression;
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_TypeExpression_ptr(result)).0,
        )
    };
}

pub unsafe fn MakeExternalMacro(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let enabled: bool = rt::ok!(ProcessIfAnnotation_ParseResultIterator_ptr(child_results));
    let transitioning: bool = ParseResultIterator::NextAs_bool(child_results);
    let mut operator_name = rt::room!(optional_string);
    ParseResultIterator::NextAs_optional_string(&raw mut operator_name, child_results);
    let _operator_name = rt::guard(&raw mut operator_name);
    let mut external_assembler_name = rt::room!(optional_string);
    ParseResultIterator::NextAs_optional_string(&raw mut external_assembler_name, child_results);
    let _external_assembler_name = rt::guard(&raw mut external_assembler_name);
    let name: *mut Identifier = ParseResultIterator::NextAs_Identifier_ptr(child_results);
    let mut generic_parameters = rt::room!(GenericParameters);
    ParseResultIterator::NextAs_GenericParameters(&raw mut generic_parameters, child_results);
    let _generic_parameters = rt::guard(&raw mut generic_parameters);
    LintGenericParameters(&raw const generic_parameters);
    let mut args = rt::room!(ParameterList);
    ParseResultIterator::NextAs_ParameterList(&raw mut args, child_results);
    let _args = rt::guard(&raw mut args);
    let return_type: *mut TypeExpression = ParseResultIterator::NextAs_TypeExpression_ptr(child_results);
    let mut labels = rt::room!(LabelAndTypesVector);
    ParseResultIterator::NextAs_LabelAndTypesVector(&raw mut labels, child_results);
    let _labels = rt::guard(&raw mut labels);
    let mut result: vector_Declaration_ptr = vector_Declaration_ptr::new();
    let _result = rt::guard(&raw mut result);
    if enabled {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, optional_string);
            rt::temp!(t_3, ParameterList);
            rt::temp!(t_4, LabelAndTypesVector);
            vector_Declaration_ptr::__Cr_op_assign_T_f66d3(
                &raw mut result,
                initializer_list::<*mut Declaration> {
                    __begin_: &[MakeNode_ef22(
                        transitioning,
                        {
                            if optional_string::__Cr_to_bool_const_a5a8d(&raw const external_assembler_name) {
                                <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
                                    t_1.p(),
                                    optional_string::__Cr_op_deref_6c06b(&raw mut external_assembler_name),
                                );
                            } else {
                                <basic_string<i8>>::ctor_0(
                                    t_1.p(),
                                    c"CodeStubAssembler".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                            }
                            t_1.live()
                        },
                        name,
                        {
                            optional_string::__Cr_ctor_optional_string_ref_c1eb7(t_2.p(), &raw const operator_name);
                            t_2.live()
                        },
                        {
                            ParameterList::torque_ctor_ParameterList_ref_35f6c(t_3.p(), &raw const args);
                            t_3.live()
                        },
                        return_type,
                        {
                            *t_4.p() = LabelAndTypesVector::__Cr_new_T_8c437(&raw mut labels);
                            t_4.live()
                        },
                    ) as *mut Declaration] as *const [*mut Declaration; 1]
                        as *const *mut Declaration,
                    __size_: 1,
                },
            );
        }
    }
    if !GenericParameters::empty(&raw const generic_parameters) {
        {
            rt::temp!(t_5, MessageBuilder);
            Error_i8_array_ref_80::<37>(t_5.p(), c"External builtins cannot be generic.".as_ptr() as *const [i8; 37]);
            t_5.live();
        }
    }
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_vector_Declaration_ptr(
                &mut rt::scoped(vector_Declaration_ptr::__Cr_new_T_8c437(&raw mut result)).0,
            ))
            .0,
        )
    };
}

pub unsafe fn MakeIntrinsicDeclaration(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let name: *mut Identifier = ParseResultIterator::NextAs_Identifier_ptr(child_results);
    let mut generic_parameters = rt::room!(GenericParameters);
    ParseResultIterator::NextAs_GenericParameters(&raw mut generic_parameters, child_results);
    let _generic_parameters = rt::guard(&raw mut generic_parameters);
    LintGenericParameters(&raw const generic_parameters);
    let mut args = rt::room!(ParameterList);
    ParseResultIterator::NextAs_ParameterList(&raw mut args, child_results);
    let _args = rt::guard(&raw mut args);
    let return_type: *mut TypeExpression = ParseResultIterator::NextAs_TypeExpression_ptr(child_results);
    let body: __Cr_optional_15d95<*mut Statement> = ParseResultIterator::NextAs_optional_Statement_ptr(child_results);
    let declaration: *mut CallableDeclaration = if body.__Cr_to_bool_const_b2e93() {
        {
            rt::temp!(t_2, optional_string);
            rt::temp!(t_1, ParameterList);
            rt::temp!(t_3, LabelAndTypesVector);
            MakeNode_e5f5(
                false,
                name,
                {
                    *t_2.p() = optional_string::__Cr_new_5e35f();
                    t_2.live()
                },
                {
                    ParameterList::torque_ctor_ParameterList_ref_35f6c(t_1.p(), &raw const args);
                    t_1.live()
                },
                return_type,
                {
                    *t_3.p() = LabelAndTypesVector::new();
                    t_3.live()
                },
                false,
                false,
                body,
            ) as *mut CallableDeclaration
        }
    } else {
        {
            rt::temp!(t_4, ParameterList);
            MakeNode_8d4a(
                name,
                {
                    ParameterList::torque_ctor_ParameterList_ref_35f6c(t_4.p(), &raw const args);
                    t_4.live()
                },
                return_type,
            ) as *mut CallableDeclaration
        }
    };
    let mut result = declaration as *mut Declaration;
    if !GenericParameters::empty(&raw const generic_parameters) {
        result = MakeNode_fae6(
            &mut rt::scoped(GenericParameters::__Cr_new_T_8c437(&raw mut generic_parameters)).0,
            declaration,
        ) as *mut Declaration;
    }
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_Declaration_ptr(result)).0,
        )
    };
}

pub unsafe fn HasAnnotation(
    child_results: *mut ParseResultIterator,
    mut annotation: *const i8,
    mut declaration: *const i8,
) -> bool {
    let mut annotations = rt::room!(vector_Annotation);
    ParseResultIterator::NextAs_vector_Annotation(&raw mut annotations, child_results);
    let _annotations = rt::guard(&raw mut annotations);
    if !vector_Annotation::empty(&raw const annotations) {
        if vector_Annotation::size(&raw const annotations) > 1
            || !op_eq_i8_char_traits_i8_allocator_i8(
                &raw const (*(*vector_Annotation::op_index(&raw mut annotations, 0)).name).value,
                annotation,
            )
        {
            {
                rt::temp!(t_1, MessageBuilder);
                Error_i8_ptr_ref_f894(
                    t_1.p(),
                    &raw mut declaration,
                    c" declarations only support a single ".as_ptr() as *const [i8; 37],
                    &raw mut annotation,
                    c" annotation".as_ptr() as *const [i8; 12],
                );
                t_1.live();
            }
        }
        return true;
    }
    false
}

pub unsafe fn HasExportAnnotation(child_results: *mut ParseResultIterator, declaration: *const i8) -> bool {
    HasAnnotation(child_results, *ANNOTATION_EXPORT.p(), declaration)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnnotationSet {
    pub set_: set_string,
    pub map_: map_string_adf1,
}

impl rt::Destroy for AnnotationSet {
    #[inline(always)]
    unsafe fn destroy(this: *mut AnnotationSet) { AnnotationSet::dtor(this) }
}

impl AnnotationSet {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        map_string_adf1::__Cr_dtor_9a0f6(&raw mut (*this).map_);
        set_string::__Cr_dtor_c3e43(&raw mut (*this).set_);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        iter: *mut ParseResultIterator,
        allowed_without_param: *const set_string,
        allowed_with_param: *const set_string,
    ) {
        set_string::ctor(&raw mut (*this).set_);

        map_string_adf1::ctor(&raw mut (*this).map_);

        let mut list = rt::room!(vector_Annotation);
        ParseResultIterator::NextAs_vector_Annotation(&raw mut list, iter);
        let _list = rt::guard(&raw mut list);
        for a in rt::each(vector_Annotation::begin(&raw mut list).__i_, vector_Annotation::end(&raw mut list).__i_) {
            if __optional_storage_base_AnnotationParameter::__Cr_has_value_const_c7ad7(
                &raw const (*a).param.base.base.base.base.base,
            ) {
                if __Cr_op_eq_T_T_750d1::<basic_string<i8>, __tree_node_string_void_ptr>(
                    set_string::__Cr_find_string_ref_const_e38d4(allowed_with_param, &raw const (*(*a).name).value),
                    set_string::__Cr_end_const_3a711::<__tree_node_string_void_ptr>(allowed_with_param),
                ) {
                    let mut error_message: *const i8 =
                        if __Cr_op_eq_T_T_750d1::<basic_string<i8>, __tree_node_string_void_ptr>(
                            set_string::__Cr_find_string_ref_const_e38d4(
                                allowed_without_param,
                                &raw const (*(*a).name).value,
                            ),
                            set_string::__Cr_end_const_3a711::<__tree_node_string_void_ptr>(allowed_without_param),
                        ) {
                            c" is not allowed here".as_ptr()
                        } else {
                            c" cannot have parameter here".as_ptr()
                        };
                    {
                        rt::temp!(t_1, MessageBuilder);
                        MessageBuilder::Position(
                            {
                                Lint_i8_array_ref_3734(
                                    t_1.p(),
                                    c"Annotation ".as_ptr() as *const [i8; 12],
                                    &raw mut (*(*a).name).value,
                                    &raw mut error_message,
                                );
                                t_1.live()
                            },
                            (*(*a).name).base.pos,
                        );
                    }
                }
                if {
                    rt::temp!(t_3, pair<AnnotationParameter, SourcePosition>);
                    rt::temp!(t_2, pair_const_string_ab2a);
                    !map_string_adf1::insert_pair_const_string_ab2a_ref(&raw mut (*this).map_, {
                        pair_const_string_ab2a::ctor_a1fb(t_2.p(), &raw const (*(*a).name).value, {
                            pair::<AnnotationParameter, SourcePosition>::ctor_329b(t_3.p(), __Cr_optional_695cf::<AnnotationParameter, __optional_move_base_AnnotationParameter_0>::__Cr_op_deref_const_09ebd(&raw const (*a).param), &raw mut (*(*a).name).base.pos);
                            t_3.live()
                        });
                        t_2.live()
                    }).second
                } {
                    {
                        rt::temp!(t_4, MessageBuilder);
                        MessageBuilder::Position(
                            {
                                Lint_i8_array_ref_string_ref_84::<22>(
                                    t_4.p(),
                                    c"Duplicate annotation ".as_ptr() as *const [i8; 22],
                                    &raw mut (*(*a).name).value,
                                );
                                t_4.live()
                            },
                            (*(*a).name).base.pos,
                        );
                    }
                }
            } else {
                if __Cr_op_eq_T_T_750d1::<basic_string<i8>, __tree_node_string_void_ptr>(
                    set_string::__Cr_find_string_ref_const_e38d4(allowed_without_param, &raw const (*(*a).name).value),
                    set_string::__Cr_end_const_3a711::<__tree_node_string_void_ptr>(allowed_without_param),
                ) {
                    let mut error_message: *const i8 = if __Cr_op_eq_T_T_750d1::<
                        basic_string<i8>,
                        __tree_node_string_void_ptr,
                    >(
                        set_string::__Cr_find_string_ref_const_e38d4(allowed_with_param, &raw const (*(*a).name).value),
                        set_string::__Cr_end_const_3a711::<__tree_node_string_void_ptr>(allowed_with_param),
                    ) {
                        c" is not allowed here".as_ptr()
                    } else {
                        c" requires a parameter here".as_ptr()
                    };
                    {
                        rt::temp!(t_5, MessageBuilder);
                        MessageBuilder::Position(
                            {
                                Lint_i8_array_ref_3734(
                                    t_5.p(),
                                    c"Annotation ".as_ptr() as *const [i8; 12],
                                    &raw mut (*(*a).name).value,
                                    &raw mut error_message,
                                );
                                t_5.live()
                            },
                            (*(*a).name).base.pos,
                        );
                    }
                }
                if !set_string::__Cr_insert_string_ref_f2ea3(&raw mut (*this).set_, &raw const (*(*a).name).value)
                    .second
                {
                    {
                        rt::temp!(t_6, MessageBuilder);
                        MessageBuilder::Position(
                            {
                                Lint_i8_array_ref_string_ref_84::<22>(
                                    t_6.p(),
                                    c"Duplicate annotation ".as_ptr() as *const [i8; 22],
                                    &raw mut (*(*a).name).value,
                                );
                                t_6.live()
                            },
                            (*(*a).name).base.pos,
                        );
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn Contains(this: *const Self, s: *const basic_string<i8>) -> bool {
        __Cr_op_ne_T_T_76893::<basic_string<i8>, __tree_node_string_void_ptr>(
            set_string::__Cr_find_string_ref_const_e38d4(&raw const (*this).set_, s),
            set_string::__Cr_end_const_3a711::<__tree_node_string_void_ptr>(&raw const (*this).set_),
        )
    }

    #[inline]
    pub unsafe fn GetStringParam(ret: *mut optional_string, this: *const Self, s: *const basic_string<i8>) {
        let it: __map_const_iterator<__tree_const_iterator_723c> =
            map_string_adf1::__Cr_find_string_ref_const_e7039(&raw const (*this).map_, s);
        if __Cr_op_eq_T_T_70eaf::<
            basic_string<i8>,
            pair<AnnotationParameter, SourcePosition>,
            __Cr___tree_node_c55ed<__value_type_string_5731, pair_const_string_ab2a>,
        >(
            it,
            map_string_adf1::end_const::<__Cr___tree_node_c55ed<__value_type_string_5731, pair_const_string_ab2a>>(
                &raw const (*this).map_,
            ),
        ) {
            *ret = optional_string::__Cr_new_5e35f();
            return;
        }
        if (*__map_const_iterator::<__tree_const_iterator_723c>::__Cr_op_arrow_const_d574b(&raw const it))
            .second
            .first
            .is_int
        {
            {
                rt::temp!(t_1, MessageBuilder);
                MessageBuilder::Position(
                    {
                        torque_Error_i8_array_ref_string_ref_i8_array_ref_80_0127d::<12, 44>(
                            t_1.p(),
                            c"Annotation ".as_ptr() as *const [i8; 12],
                            s,
                            c" requires a string parameter but has an int".as_ptr() as *const [i8; 44],
                        );
                        t_1.live()
                    },
                    (*__map_const_iterator::<__tree_const_iterator_723c>::__Cr_op_arrow_const_d574b(&raw const it))
                        .second
                        .second,
                );
            }
        }
        optional_string::__Cr_ctor_string_ref_389_bcf1b(
            ret,
            &raw const (*__map_const_iterator::<__tree_const_iterator_723c>::__Cr_op_arrow_const_d574b(&raw const it))
                .second
                .first
                .string_value,
        );
    }

    #[inline]
    pub unsafe fn GetIntParam(this: *const Self, s: *const basic_string<i8>) -> __Cr_optional_15d95<i32> {
        let it: __map_const_iterator<__tree_const_iterator_723c> =
            map_string_adf1::__Cr_find_string_ref_const_e7039(&raw const (*this).map_, s);
        if __Cr_op_eq_T_T_70eaf::<
            basic_string<i8>,
            pair<AnnotationParameter, SourcePosition>,
            __Cr___tree_node_c55ed<__value_type_string_5731, pair_const_string_ab2a>,
        >(
            it,
            map_string_adf1::end_const::<__Cr___tree_node_c55ed<__value_type_string_5731, pair_const_string_ab2a>>(
                &raw const (*this).map_,
            ),
        ) {
            return __Cr_optional_15d95::<i32>::__Cr_new_fc009();
        }
        if !(*__map_const_iterator::<__tree_const_iterator_723c>::__Cr_op_arrow_const_d574b(&raw const it))
            .second
            .first
            .is_int
        {
            {
                rt::temp!(t_1, MessageBuilder);
                MessageBuilder::Position(
                    {
                        torque_Error_i8_array_ref_string_ref_i8_array_ref_80_0127d::<12, 44>(
                            t_1.p(),
                            c"Annotation ".as_ptr() as *const [i8; 12],
                            s,
                            c" requires an int parameter but has a string".as_ptr() as *const [i8; 44],
                        );
                        t_1.live()
                    },
                    (*__map_const_iterator::<__tree_const_iterator_723c>::__Cr_op_arrow_const_d574b(&raw const it))
                        .second
                        .second,
                );
            }
        }
        __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(
            (*__map_const_iterator::<__tree_const_iterator_723c>::__Cr_op_arrow_const_d574b(&raw const it))
                .second
                .first
                .int_value,
        )
    }
}

pub unsafe fn MakeTorqueMacroDeclaration(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    rt::local!(annotations, AnnotationSet);
    {
        rt::temp!(t_2, [basic_string<i8>; 2]);
        rt::temp!(t_1, set_string);
        rt::temp!(t_5, [basic_string<i8>; 2]);
        rt::temp!(t_4, set_string);
        AnnotationSet::ctor(
            annotations,
            child_results,
            {
                set_string::__Cr_ctor_initializer_list_string_less_string_ref_de157(
                    t_1.p(),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            {
                                let a_3 = t_2.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::ctor_0(a_3, *ANNOTATION_EXPORT.p(), rt::zeroed!(allocator<i8>));

                                <basic_string<i8>>::ctor_0(
                                    a_3.add(1),
                                    *ANNOTATION_SUPPORTS_TSA.p(),
                                    rt::zeroed!(allocator<i8>),
                                );
                            }
                            t_2.live()
                        } as *const basic_string<i8>,
                        __size_: 2,
                    },
                    rt::zeroed!(__Cr_less_755af<basic_string<i8>>),
                );
                t_1.live()
            },
            {
                set_string::__Cr_ctor_initializer_list_string_less_string_ref_de157(
                    t_4.p(),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            {
                                let a_6 = t_5.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::ctor_0(a_6, *ANNOTATION_IF.p(), rt::zeroed!(allocator<i8>));

                                <basic_string<i8>>::ctor_0(
                                    a_6.add(1),
                                    *ANNOTATION_IFNOT.p(),
                                    rt::zeroed!(allocator<i8>),
                                );
                            }
                            t_5.live()
                        } as *const basic_string<i8>,
                        __size_: 2,
                    },
                    rt::zeroed!(__Cr_less_755af<basic_string<i8>>),
                );
                t_4.live()
            },
        );
    }
    let _annotations = rt::guard(annotations);
    let enabled: bool = rt::ok!(ProcessIfAnnotation(annotations));
    let export_to_csa: bool = {
        rt::temp!(t_7, basic_string<i8>);
        AnnotationSet::Contains(annotations, {
            <basic_string<i8>>::ctor_0(t_7.p(), *ANNOTATION_EXPORT.p(), rt::zeroed!(allocator<i8>));
            t_7.live()
        })
    };
    let supports_tsa: bool = {
        rt::temp!(t_8, basic_string<i8>);
        AnnotationSet::Contains(annotations, {
            <basic_string<i8>>::ctor_0(t_8.p(), *ANNOTATION_SUPPORTS_TSA.p(), rt::zeroed!(allocator<i8>));
            t_8.live()
        })
    };
    let transitioning: bool = ParseResultIterator::NextAs_bool(child_results);
    let mut operator_name = rt::room!(optional_string);
    ParseResultIterator::NextAs_optional_string(&raw mut operator_name, child_results);
    let _operator_name = rt::guard(&raw mut operator_name);
    let name: *mut Identifier = ParseResultIterator::NextAs_Identifier_ptr(child_results);
    if !IsUpperCamelCase(<basic_string<i8>>::to_string_view(&raw const (*name).value)) {
        {
            rt::temp!(t_9, basic_string<i8>);
            rt::temp!(t_10, basic_string<i8>);
            NamingConventionError(
                {
                    <basic_string<i8>>::ctor_0(t_9.p(), c"Macro".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_9.live()
                },
                name,
                {
                    <basic_string<i8>>::ctor_0(t_10.p(), c"UpperCamelCase".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_10.live()
                },
            );
        }
    }
    let mut generic_parameters = rt::room!(GenericParameters);
    ParseResultIterator::NextAs_GenericParameters(&raw mut generic_parameters, child_results);
    let _generic_parameters = rt::guard(&raw mut generic_parameters);
    LintGenericParameters(&raw const generic_parameters);
    let mut args = rt::room!(ParameterList);
    ParseResultIterator::NextAs_ParameterList(&raw mut args, child_results);
    let _args = rt::guard(&raw mut args);
    let return_type: *mut TypeExpression = ParseResultIterator::NextAs_TypeExpression_ptr(child_results);
    let mut labels = rt::room!(LabelAndTypesVector);
    ParseResultIterator::NextAs_LabelAndTypesVector(&raw mut labels, child_results);
    let _labels = rt::guard(&raw mut labels);
    let body: __Cr_optional_15d95<*mut Statement> = ParseResultIterator::NextAs_optional_Statement_ptr(child_results);
    let mut result: vector_Declaration_ptr = vector_Declaration_ptr::new();
    let _result = rt::guard(&raw mut result);
    if enabled {
        let declaration: *mut CallableDeclaration = {
            rt::temp!(t_11, optional_string);
            rt::temp!(t_12, ParameterList);
            rt::temp!(t_13, LabelAndTypesVector);
            MakeNode_e5f5(
                transitioning,
                name,
                {
                    optional_string::__Cr_ctor_optional_string_ref_c1eb7(t_11.p(), &raw const operator_name);
                    t_11.live()
                },
                {
                    ParameterList::torque_ctor_ParameterList_ref_35f6c(t_12.p(), &raw const args);
                    t_12.live()
                },
                return_type,
                {
                    *t_13.p() = LabelAndTypesVector::__Cr_new_T_8c437(&raw mut labels);
                    t_13.live()
                },
                export_to_csa,
                supports_tsa,
                body,
            ) as *mut CallableDeclaration
        };
        vector_Declaration_ptr::__Cr_op_assign_T_f66d3(
            &raw mut result,
            initializer_list::<*mut Declaration> {
                __begin_: &[declaration as *mut Declaration] as *const [*mut Declaration; 1] as *const *mut Declaration,
                __size_: 1,
            },
        );
        if GenericParameters::empty(&raw const generic_parameters) {
            if !body.__Cr_to_bool_const_b2e93() {
                {
                    ReportError::<40>(c"A non-generic declaration needs a body.".as_ptr() as *const [i8; 40]);
                    return rt::nothing();
                };
            }
        } else {
            if export_to_csa {
                {
                    ReportError::<31>(c"Cannot export generics to CSA.".as_ptr() as *const [i8; 31]);
                    return rt::nothing();
                };
            }
            vector_Declaration_ptr::__Cr_op_assign_T_f66d3(
                &raw mut result,
                initializer_list::<*mut Declaration> {
                    __begin_: &[MakeNode_fae6(
                        &mut rt::scoped(GenericParameters::__Cr_new_T_8c437(&raw mut generic_parameters)).0,
                        declaration,
                    ) as *mut Declaration] as *const [*mut Declaration; 1]
                        as *const *mut Declaration,
                    __size_: 1,
                },
            );
        }
    }
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_vector_Declaration_ptr(
                &mut rt::scoped(vector_Declaration_ptr::__Cr_new_T_8c437(&raw mut result)).0,
            ))
            .0,
        )
    };
}

pub unsafe fn MakeConstDeclaration(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let enabled: bool = rt::ok!(ProcessIfAnnotation_ParseResultIterator_ptr(child_results));
    let name: *mut Identifier = ParseResultIterator::NextAs_Identifier_ptr(child_results);
    if !IsValidNamespaceConstName(<basic_string<i8>>::to_string_view(&raw const (*name).value)) {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            NamingConventionError(
                {
                    <basic_string<i8>>::ctor_0(t_1.p(), c"Constant".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                name,
                {
                    <basic_string<i8>>::ctor_0(t_2.p(), c"kUpperCamelCase".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
            );
        }
    }
    let type_: *mut TypeExpression = ParseResultIterator::NextAs_TypeExpression_ptr(child_results);
    let expression: *mut Expression = ParseResultIterator::NextAs_Expression_ptr(child_results);
    let mut result: vector_Declaration_ptr = vector_Declaration_ptr::new();
    let _result = rt::guard(&raw mut result);
    if enabled {
        vector_Declaration_ptr::__Cr_op_assign_T_f66d3(
            &raw mut result,
            initializer_list::<*mut Declaration> {
                __begin_: &[MakeNode_ConstDeclaration_0f44(name, type_, expression) as *mut Declaration]
                    as *const [*mut Declaration; 1] as *const *mut Declaration,
                __size_: 1,
            },
        );
    }
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_vector_Declaration_ptr(
                &mut rt::scoped(vector_Declaration_ptr::__Cr_new_T_8c437(&raw mut result)).0,
            ))
            .0,
        )
    };
}

pub unsafe fn MakeExternConstDeclaration(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let name: *mut Identifier = ParseResultIterator::NextAs_Identifier_ptr(child_results);
    let type_: *mut TypeExpression = ParseResultIterator::NextAs_TypeExpression_ptr(child_results);
    let mut literal = rt::room!(basic_string<i8>);
    ParseResultIterator::NextAs_string(&raw mut literal, child_results);
    let _literal = rt::guard(&raw mut literal);
    let result: *mut Declaration = {
        rt::temp!(t_1, basic_string<i8>);
        MakeNode_261a(name, type_, {
            <basic_string<i8>>::__Cr_ctor_string_ref_c350e(t_1.p(), &raw mut literal);
            t_1.live()
        }) as *mut Declaration
    };
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_Declaration_ptr(result)).0,
        )
    };
}

pub unsafe fn MakeTypeAliasDeclaration(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let enabled: bool = rt::ok!(ProcessIfAnnotation_ParseResultIterator_ptr(child_results));
    let name: *mut Identifier = ParseResultIterator::NextAs_Identifier_ptr(child_results);
    let type_: *mut TypeExpression = ParseResultIterator::NextAs_TypeExpression_ptr(child_results);
    let mut result: vector_Declaration_ptr = vector_Declaration_ptr::new();
    let _result = rt::guard(&raw mut result);
    if enabled {
        vector_Declaration_ptr::__Cr_op_assign_T_f66d3(
            &raw mut result,
            initializer_list::<*mut Declaration> {
                __begin_: &[MakeNode_cf98(name, type_) as *mut Declaration] as *const [*mut Declaration; 1]
                    as *const *mut Declaration,
                __size_: 1,
            },
        );
    }
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_vector_Declaration_ptr(
                &mut rt::scoped(vector_Declaration_ptr::__Cr_new_T_8c437(&raw mut result)).0,
            ))
            .0,
        )
    };
}

pub unsafe fn MakeAbstractTypeDeclaration(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let use_parent_type_checker: bool =
        HasAnnotation(child_results, *ANNOTATION_USE_PARENT_TYPE_CHECKER.p(), c"abstract type".as_ptr());
    let transient: bool = ParseResultIterator::NextAs_bool(child_results);
    let name: *mut Identifier = ParseResultIterator::NextAs_Identifier_ptr(child_results);
    if !IsValidTypeName(&raw const (*name).value) {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            NamingConventionError(
                {
                    <basic_string<i8>>::ctor_0(t_1.p(), c"Type".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                name,
                {
                    <basic_string<i8>>::ctor_0(t_2.p(), c"UpperCamelCase".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
            );
        }
    }
    let mut generic_parameters = rt::room!(GenericParameters);
    ParseResultIterator::NextAs_GenericParameters(&raw mut generic_parameters, child_results);
    let _generic_parameters = rt::guard(&raw mut generic_parameters);
    let mut extends: __Cr_optional_15d95<*mut TypeExpression> =
        ParseResultIterator::NextAs_optional_TypeExpression_ptr(child_results);
    let mut generates = rt::room!(optional_string);
    ParseResultIterator::NextAs_optional_string(&raw mut generates, child_results);
    let _generates = rt::guard(&raw mut generates);
    let mut flags: Flags<i32> = <Flags<i32>>::base_new_T_a7beb(abstract_type_flag::kNone);
    if transient {
        <Flags<i32>>::base_op_or_assign_T_4c4fb(&raw mut flags, abstract_type_flag::kTransient);
    }
    if use_parent_type_checker {
        <Flags<i32>>::base_op_or_assign_T_4c4fb(&raw mut flags, abstract_type_flag::kUseParentTypeChecker);
    }
    let type_decl: *mut TypeDeclaration = {
        rt::temp!(t_3, optional_string);
        MakeNode_f8e1(name, flags, extends, {
            optional_string::__Cr_ctor_optional_string_ref_aba3b(t_3.p(), &raw mut generates);
            t_3.live()
        }) as *mut TypeDeclaration
    };
    let mut decl = type_decl as *mut Declaration;
    if !GenericParameters::empty(&raw const generic_parameters) {
        {
            rt::temp!(t_4, GenericParameters);
            decl = MakeNode_fc27(
                {
                    GenericParameters::__Cr_ctor_T_7b1d7(t_4.p(), &raw const generic_parameters);
                    t_4.live()
                },
                type_decl,
            ) as *mut Declaration;
        }
    }
    let mut constexpr_generates = rt::room!(optional_string);
    ParseResultIterator::NextAs_optional_string(&raw mut constexpr_generates, child_results);
    let _constexpr_generates = rt::guard(&raw mut constexpr_generates);
    rt::local!(result, vector_Declaration_ptr);
    vector_Declaration_ptr::__Cr_ctor_T_65955(
        result,
        initializer_list::<*mut Declaration> {
            __begin_: &[decl] as *const [*mut Declaration; 1] as *const *mut Declaration,
            __size_: 1,
        },
    );
    let _result = rt::guard(result);
    if optional_string::__Cr_to_bool_const_a5a8d(&raw const constexpr_generates) {
        // Create a AbstractTypeDeclaration for the associated constexpr type.
        let constexpr_name: *mut Identifier = {
            rt::temp!(t_5, basic_string<i8>);
            MakeNode_Identifier_string({
                op_add_i8_char_traits_i8_allocator_i8(t_5.p(), *CONSTEXPR_TYPE_PREFIX.p(), &raw const (*name).value);
                t_5.live()
            })
        };
        (*constexpr_name).base.pos = (*name).base.pos;
        let mut constexpr_extends: __Cr_optional_15d95<*mut TypeExpression> =
            __Cr_optional_15d95::<*mut TypeExpression>::__Cr_new_192e9();
        if extends.__Cr_to_bool_const_b2e93() {
            constexpr_extends = __Cr_optional_15d95::<*mut TypeExpression>::__Cr_new_T_389_124fd(rt::ok!(
                AddConstexpr(*__Cr_optional_15d95::<*mut TypeExpression>::__Cr_op_deref_67575(&raw mut extends))
            ));
        }
        let constexpr_decl: *mut TypeDeclaration = {
            rt::temp!(t_6, optional_string);
            MakeNode_f8e1(constexpr_name, op_or(flags, abstract_type_flag::kConstexpr), constexpr_extends, {
                optional_string::__Cr_ctor_optional_string_ref_c1eb7(t_6.p(), &raw const constexpr_generates);
                t_6.live()
            }) as *mut TypeDeclaration
        };
        (*constexpr_decl).base.base.pos = (*name).base.pos;
        decl = constexpr_decl as *mut Declaration;
        if !GenericParameters::empty(&raw const generic_parameters) {
            decl = MakeNode_fc27(
                &mut rt::scoped(GenericParameters::__Cr_new_T_8c437(&raw mut generic_parameters)).0,
                constexpr_decl,
            ) as *mut Declaration;
        }
        vector_Declaration_ptr::__Cr_push_back_T_dbd19(result, decl);
    }
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_vector_Declaration_ptr(
                &mut rt::scoped(vector_Declaration_ptr::__Cr_new_T_8c437(result)).0,
            ))
            .0,
        )
    };
}

pub unsafe fn MakeMethodDeclaration(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let transitioning: bool = ParseResultIterator::NextAs_bool(child_results);
    let mut operator_name = rt::room!(optional_string);
    ParseResultIterator::NextAs_optional_string(&raw mut operator_name, child_results);
    let _operator_name = rt::guard(&raw mut operator_name);
    let name: *mut Identifier = ParseResultIterator::NextAs_Identifier_ptr(child_results);
    if !IsUpperCamelCase(<basic_string<i8>>::to_string_view(&raw const (*name).value)) {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            NamingConventionError(
                {
                    <basic_string<i8>>::ctor_0(t_1.p(), c"Method".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                name,
                {
                    <basic_string<i8>>::ctor_0(t_2.p(), c"UpperCamelCase".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
            );
        }
    }
    let mut args = rt::room!(ParameterList);
    ParseResultIterator::NextAs_ParameterList(&raw mut args, child_results);
    let _args = rt::guard(&raw mut args);
    let return_type: *mut TypeExpression = ParseResultIterator::NextAs_TypeExpression_ptr(child_results);
    let mut labels = rt::room!(LabelAndTypesVector);
    ParseResultIterator::NextAs_LabelAndTypesVector(&raw mut labels, child_results);
    let _labels = rt::guard(&raw mut labels);
    let body: *mut Statement = ParseResultIterator::NextAs_Statement_ptr(child_results);
    let result: *mut Declaration = {
        rt::temp!(t_3, optional_string);
        rt::temp!(t_4, ParameterList);
        rt::temp!(t_5, LabelAndTypesVector);
        MakeNode_30a5(
            transitioning,
            name,
            {
                optional_string::__Cr_ctor_optional_string_ref_c1eb7(t_3.p(), &raw const operator_name);
                t_3.live()
            },
            {
                ParameterList::torque_ctor_ParameterList_ref_35f6c(t_4.p(), &raw const args);
                t_4.live()
            },
            return_type,
            {
                *t_5.p() = LabelAndTypesVector::__Cr_new_T_8c437(&raw mut labels);
                t_5.live()
            },
            false,
            false,
            body,
        ) as *mut Declaration
    };
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_Declaration_ptr(result)).0,
        )
    };
}

pub unsafe fn ProcessIfAnnotation(annotations: *const AnnotationSet) -> bool {
    {
        let mut condition = rt::room!(optional_string);
        {
            rt::temp!(t_1, basic_string<i8>);
            AnnotationSet::GetStringParam(&raw mut condition, annotations, {
                <basic_string<i8>>::ctor_0(t_1.p(), *ANNOTATION_IF.p(), rt::zeroed!(allocator<i8>));
                t_1.live()
            });
        }
        let _condition = rt::guard(&raw mut condition);
        if optional_string::__Cr_to_bool_const_a5a8d(&raw const condition) {
            if !rt::ok!(BuildFlags::GetFlag(
                optional_string::__Cr_op_deref_6c06b(&raw mut condition),
                *ANNOTATION_IF.p()
            )) {
                return false;
            }
        }
    }
    {
        let mut condition = rt::room!(optional_string);
        {
            rt::temp!(t_2, basic_string<i8>);
            AnnotationSet::GetStringParam(&raw mut condition, annotations, {
                <basic_string<i8>>::ctor_0(t_2.p(), *ANNOTATION_IFNOT.p(), rt::zeroed!(allocator<i8>));
                t_2.live()
            });
        }
        let _condition_2 = rt::guard(&raw mut condition);
        if optional_string::__Cr_to_bool_const_a5a8d(&raw const condition) {
            if rt::ok!(BuildFlags::GetFlag(
                optional_string::__Cr_op_deref_6c06b(&raw mut condition),
                *ANNOTATION_IFNOT.p()
            )) {
                return false;
            }
        }
    }
    true
}

pub unsafe fn ProcessIfAnnotation_ParseResultIterator_ptr(child_results: *mut ParseResultIterator) -> bool {
    rt::local!(annotations, AnnotationSet);
    {
        rt::temp!(t_1, set_string);
        rt::temp!(t_3, [basic_string<i8>; 2]);
        rt::temp!(t_2, set_string);
        AnnotationSet::ctor(
            annotations,
            child_results,
            {
                set_string::ctor(t_1.p());
                t_1.live()
            },
            {
                set_string::__Cr_ctor_initializer_list_string_less_string_ref_de157(
                    t_2.p(),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            {
                                let a_4 = t_3.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::ctor_0(a_4, *ANNOTATION_IF.p(), rt::zeroed!(allocator<i8>));

                                <basic_string<i8>>::ctor_0(
                                    a_4.add(1),
                                    *ANNOTATION_IFNOT.p(),
                                    rt::zeroed!(allocator<i8>),
                                );
                            }
                            t_3.live()
                        } as *const basic_string<i8>,
                        __size_: 2,
                    },
                    rt::zeroed!(__Cr_less_755af<basic_string<i8>>),
                );
                t_2.live()
            },
        );
    }
    let _annotations = rt::guard(annotations);
    rt::ok!(ProcessIfAnnotation(annotations))
}

pub unsafe fn YieldInt32(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let mut value = rt::room!(basic_string<i8>);
    MatchedInput::ToString(&raw mut value, ParseResultIterator::matched_input(child_results));
    let _value = rt::guard(&raw mut value);
    let mut num_chars_converted: usize = 0;
    let mut result: i32 = 0;
    'tried: {
        'caught: {
            rt::tried!(c"St16invalid_argument", c"St12out_of_range");
            result = rt::ok!(stoi(&raw const value, &raw mut num_chars_converted, 0), break 'caught);
            break 'tried;
        }
        if let Some(caught) = rt::caught::<invalid_argument>(c"St16invalid_argument") {
            {
                rt::temp!(t_1, MessageBuilder);
                Error_i8_array_ref_80::<20>(t_1.p(), c"Expected an integer".as_ptr() as *const [i8; 20]);
                t_1.live();
            }
            *ret = {
                __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                    &mut rt::scoped(ParseResult::new_i32(result)).0,
                )
            };
            return;
        }
        if let Some(caught_2) = rt::caught::<out_of_range>(c"St12out_of_range") {
            {
                rt::temp!(t_2, MessageBuilder);
                Error_i8_array_ref_80::<28>(t_2.p(), c"Integer out of 32-bit range".as_ptr() as *const [i8; 28]);
                t_2.live();
            }
            *ret = {
                __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                    &mut rt::scoped(ParseResult::new_i32(result)).0,
                )
            };
            return;
        }
        return rt::nothing();
    }
    // Tokenizer shouldn't have included extra trailing characters.
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_i32(result)).0,
        )
    };
}

pub unsafe fn YieldDouble(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let mut value = rt::room!(basic_string<i8>);
    MatchedInput::ToString(&raw mut value, ParseResultIterator::matched_input(child_results));
    let _value = rt::guard(&raw mut value);
    let mut num_chars_converted: usize = 0;
    let mut result: f64 = 0.0;
    'tried: {
        'caught: {
            rt::tried!(c"St12out_of_range");
            result = rt::ok!(stod(&raw const value, &raw mut num_chars_converted), break 'caught);
            break 'tried;
        }
        if let Some(caught) = rt::caught::<out_of_range>(c"St12out_of_range") {
            {
                rt::temp!(t_1, MessageBuilder);
                Error_i8_array_ref_80::<28>(t_1.p(), c"double literal out-of-range".as_ptr() as *const [i8; 28]);
                t_1.live();
            }
            *ret = {
                __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                    &mut rt::scoped(ParseResult::new_f64(result)).0,
                )
            };
            return;
        }
        return rt::nothing();
    }
    // Tokenizer shouldn't have included extra trailing characters.
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_f64(result)).0,
        )
    };
}

pub unsafe fn YieldIntegerLiteral(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let mut value = rt::room!(basic_string<i8>);
    MatchedInput::ToString(&raw mut value, ParseResultIterator::matched_input(child_results));
    let _value = rt::guard(&raw mut value);
    // Consume a leading minus.
    let mut negative = false;
    if !<basic_string<i8>>::__Cr_empty_const_672c8(&raw const value)
        && *<basic_string<i8>>::__Cr_op_index_usize_7901d(&raw mut value, 0) as u8 == b'-'
    {
        negative = true;
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut value, {
                rt::ok!(<basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(
                    t_1.p(),
                    &raw const value,
                    1,
                    usize::MAX
                ));
                t_1.live()
            });
        }
    }
    let mut absolute_value: usize = 0;
    'tried: {
        'caught: {
            rt::tried!(c"St16invalid_argument", c"St12out_of_range");
            let mut parsed: usize = 0;
            absolute_value = rt::ok!(stoull(&raw const value, &raw mut parsed, 0), break 'caught) as usize;
            break 'tried;
        }
        if let Some(caught) = rt::caught::<invalid_argument>(c"St16invalid_argument") {
            {
                rt::temp!(t_2, MessageBuilder);
                {
                    MessageBuilder::Throw({
                        Error_i8_array_ref_80::<36>(
                            t_2.p(),
                            c"integer literal could not be parsed".as_ptr() as *const [i8; 36],
                        );
                        t_2.live()
                    });
                    return rt::nothing();
                }
            }
        }
        if let Some(caught_2) = rt::caught::<out_of_range>(c"St12out_of_range") {
            {
                rt::temp!(t_3, MessageBuilder);
                {
                    MessageBuilder::Throw({
                        Error_i8_array_ref_80::<35>(
                            t_3.p(),
                            c"integer literal value out of range".as_ptr() as *const [i8; 35],
                        );
                        t_3.live()
                    });
                    return rt::nothing();
                }
            }
        }
        return rt::nothing();
    }
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_IntegerLiteral(IntegerLiteral::new(negative, absolute_value))).0,
        )
    };
}

pub unsafe fn MakeStringAnnotationParameter(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let mut value = rt::room!(basic_string<i8>);
    ParseResultIterator::NextAs_string(&raw mut value, child_results);
    let _value = rt::guard(&raw mut value);
    let mut result = rt::room!(AnnotationParameter);
    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut result.string_value, &raw const value);
    result.int_value = 0;
    result.is_int = false;
    let _result = rt::guard(&raw mut result);
    *ret = {
        rt::temp!(t_1, AnnotationParameter);
        rt::temp!(t_2, ParseResult);
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref({
            *t_2.p() = ParseResult::new_AnnotationParameter({
                AnnotationParameter::torque_ctor_AnnotationParameter_ref_8320a(t_1.p(), &raw const result);
                t_1.live()
            });
            t_2.live()
        })
    };
}

pub unsafe fn MakeIntAnnotationParameter(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let value: i32 = ParseResultIterator::NextAs_i32(child_results);
    let mut result = rt::room!(AnnotationParameter);
    <basic_string<i8>>::ctor_0(&raw mut result.string_value, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
    result.int_value = value;
    result.is_int = true;
    let _result = rt::guard(&raw mut result);
    *ret = {
        rt::temp!(t_1, AnnotationParameter);
        rt::temp!(t_2, ParseResult);
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref({
            *t_2.p() = ParseResult::new_AnnotationParameter({
                AnnotationParameter::torque_ctor_AnnotationParameter_ref_8320a(t_1.p(), &raw const result);
                t_1.live()
            });
            t_2.live()
        })
    };
}

pub unsafe fn GetAnnotationValue(annotations: *const AnnotationSet, name: *const i8, default_value: i32) -> i32 {
    let mut opt_value: __Cr_optional_15d95<i32> = {
        rt::temp!(t_1, basic_string<i8>);
        AnnotationSet::GetIntParam(annotations, {
            <basic_string<i8>>::ctor_0(t_1.p(), name, rt::zeroed!(allocator<i8>));
            t_1.live()
        })
    };
    if opt_value.base.base.base.base.base.__Cr_has_value_const_bef97() {
        *__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut opt_value)
    } else {
        default_value
    }
}

pub unsafe fn MakeTorqueBuiltinDeclaration(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    rt::local!(annotations, AnnotationSet);
    {
        rt::temp!(t_2, [basic_string<i8>; 2]);
        rt::temp!(t_1, set_string);
        rt::temp!(t_5, [basic_string<i8>; 3]);
        rt::temp!(t_4, set_string);
        AnnotationSet::ctor(
            annotations,
            child_results,
            {
                set_string::__Cr_ctor_initializer_list_string_less_string_ref_de157(
                    t_1.p(),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            {
                                let a_3 = t_2.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::ctor_0(
                                    a_3,
                                    *ANNOTATION_CUSTOM_INTERFACE_DESCRIPTOR.p(),
                                    rt::zeroed!(allocator<i8>),
                                );

                                <basic_string<i8>>::ctor_0(
                                    a_3.add(1),
                                    *ANNOTATION_SUPPORTS_TSA.p(),
                                    rt::zeroed!(allocator<i8>),
                                );
                            }
                            t_2.live()
                        } as *const basic_string<i8>,
                        __size_: 2,
                    },
                    rt::zeroed!(__Cr_less_755af<basic_string<i8>>),
                );
                t_1.live()
            },
            {
                set_string::__Cr_ctor_initializer_list_string_less_string_ref_de157(
                    t_4.p(),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            {
                                let a_6 = t_5.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::ctor_0(a_6, *ANNOTATION_IF.p(), rt::zeroed!(allocator<i8>));

                                <basic_string<i8>>::ctor_0(
                                    a_6.add(1),
                                    *ANNOTATION_IFNOT.p(),
                                    rt::zeroed!(allocator<i8>),
                                );

                                <basic_string<i8>>::ctor_0(
                                    a_6.add(2),
                                    *ANNOTATION_INCREMENT_USE_COUNTER.p(),
                                    rt::zeroed!(allocator<i8>),
                                );
                            }
                            t_5.live()
                        } as *const basic_string<i8>,
                        __size_: 3,
                    },
                    rt::zeroed!(__Cr_less_755af<basic_string<i8>>),
                );
                t_4.live()
            },
        );
    }
    let _annotations = rt::guard(annotations);
    let has_custom_interface_descriptor: bool = {
        rt::temp!(t_7, basic_string<i8>);
        AnnotationSet::Contains(annotations, {
            <basic_string<i8>>::ctor_0(
                t_7.p(),
                *ANNOTATION_CUSTOM_INTERFACE_DESCRIPTOR.p(),
                rt::zeroed!(allocator<i8>),
            );
            t_7.live()
        })
    };
    let mut use_counter_name = rt::room!(optional_string);
    {
        rt::temp!(t_8, basic_string<i8>);
        AnnotationSet::GetStringParam(&raw mut use_counter_name, annotations, {
            <basic_string<i8>>::ctor_0(t_8.p(), *ANNOTATION_INCREMENT_USE_COUNTER.p(), rt::zeroed!(allocator<i8>));
            t_8.live()
        });
    }
    let _use_counter_name = rt::guard(&raw mut use_counter_name);
    let enabled: bool = rt::ok!(ProcessIfAnnotation(annotations));
    let supports_tsa: bool = {
        rt::temp!(t_9, basic_string<i8>);
        AnnotationSet::Contains(annotations, {
            <basic_string<i8>>::ctor_0(t_9.p(), *ANNOTATION_SUPPORTS_TSA.p(), rt::zeroed!(allocator<i8>));
            t_9.live()
        })
    };
    let transitioning: bool = ParseResultIterator::NextAs_bool(child_results);
    let javascript_linkage: bool = ParseResultIterator::NextAs_bool(child_results);
    let name: *mut Identifier = ParseResultIterator::NextAs_Identifier_ptr(child_results);
    if !IsUpperCamelCase(<basic_string<i8>>::to_string_view(&raw const (*name).value)) {
        {
            rt::temp!(t_10, basic_string<i8>);
            rt::temp!(t_11, basic_string<i8>);
            NamingConventionError(
                {
                    <basic_string<i8>>::ctor_0(t_10.p(), c"Builtin".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_10.live()
                },
                name,
                {
                    <basic_string<i8>>::ctor_0(t_11.p(), c"UpperCamelCase".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_11.live()
                },
            );
        }
    }
    let mut generic_parameters = rt::room!(GenericParameters);
    ParseResultIterator::NextAs_GenericParameters(&raw mut generic_parameters, child_results);
    let _generic_parameters = rt::guard(&raw mut generic_parameters);
    LintGenericParameters(&raw const generic_parameters);
    let mut args = rt::room!(ParameterList);
    ParseResultIterator::NextAs_ParameterList(&raw mut args, child_results);
    let _args = rt::guard(&raw mut args);
    let return_type: *mut TypeExpression = ParseResultIterator::NextAs_TypeExpression_ptr(child_results);
    let body: __Cr_optional_15d95<*mut Statement> = ParseResultIterator::NextAs_optional_Statement_ptr(child_results);
    let declaration: *mut CallableDeclaration = {
        rt::temp!(t_12, ParameterList);
        rt::temp!(t_13, optional_string);
        MakeNode_731c(
            transitioning,
            javascript_linkage,
            name,
            {
                ParameterList::torque_ctor_ParameterList_ref_35f6c(t_12.p(), &raw const args);
                t_12.live()
            },
            return_type,
            has_custom_interface_descriptor,
            supports_tsa,
            {
                optional_string::__Cr_ctor_optional_string_ref_c1eb7(t_13.p(), &raw const use_counter_name);
                t_13.live()
            },
            body,
        ) as *mut CallableDeclaration
    };
    let mut result = declaration as *mut Declaration;
    if GenericParameters::empty(&raw const generic_parameters) {
        if !body.__Cr_to_bool_const_b2e93() {
            {
                ReportError::<40>(c"A non-generic declaration needs a body.".as_ptr() as *const [i8; 40]);
                return rt::nothing();
            };
        }
    } else {
        result = MakeNode_fae6(
            &mut rt::scoped(GenericParameters::__Cr_new_T_8c437(&raw mut generic_parameters)).0,
            declaration,
        ) as *mut Declaration;
    }
    if optional_string::__Cr_to_bool_const_a5a8d(&raw const use_counter_name) && !body.__Cr_to_bool_const_b2e93() {
        {
            ReportError::<35>(c"@incrementUseCounter needs a body.".as_ptr() as *const [i8; 35]);
            return rt::nothing();
        };
    }
    let mut results: vector_Declaration_ptr = vector_Declaration_ptr::new();
    let _results = rt::guard(&raw mut results);
    if enabled {
        vector_Declaration_ptr::__Cr_push_back_T_dbd19(&raw mut results, result);
    }
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_vector_Declaration_ptr(
                &mut rt::scoped(vector_Declaration_ptr::__Cr_new_T_8c437(&raw mut results)).0,
            ))
            .0,
        )
    };
}

pub unsafe fn MakeInstanceTypeConstraints(annotations: *const AnnotationSet) -> InstanceTypeConstraints {
    let mut result: InstanceTypeConstraints = InstanceTypeConstraints::new();
    result.value = GetAnnotationValue(annotations, *ANNOTATION_INSTANCE_TYPE_VALUE.p(), -1);
    result.num_flags_bits = GetAnnotationValue(annotations, *ANNOTATION_RESERVE_BITS_IN_INSTANCE_TYPE.p(), -1);
    result
}

pub unsafe fn MakeClassBody(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let mut methods = rt::room!(vector_Declaration_ptr);
    ParseResultIterator::NextAs_vector_Declaration_ptr(&raw mut methods, child_results);
    let _methods = rt::guard(&raw mut methods);
    let mut fields = rt::room!(vector_ClassFieldExpression);
    ParseResultIterator::NextAs_vector_ClassFieldExpression(&raw mut fields, child_results);
    let _fields = rt::guard(&raw mut fields);
    let result: __Cr_optional_15d95<*mut ClassBody> =
        __Cr_optional_15d95::<*mut ClassBody>::__Cr_new_T_389_124fd(MakeNode_ClassBody_9ec4(
            &mut rt::scoped(vector_Declaration_ptr::__Cr_new_T_8c437(&raw mut methods)).0,
            &mut rt::scoped(vector_ClassFieldExpression::__Cr_new_T_8c437(&raw mut fields)).0,
        ));
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_optional_ClassBody_ptr(result)).0,
        )
    };
}

pub unsafe fn MakeClassDeclaration(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    rt::local!(annotations, AnnotationSet);
    {
        rt::temp!(t_2, [basic_string<i8>; 11]);
        rt::temp!(t_1, set_string);
        rt::temp!(t_5, [basic_string<i8>; 2]);
        rt::temp!(t_4, set_string);
        AnnotationSet::ctor(
            annotations,
            child_results,
            {
                set_string::__Cr_ctor_initializer_list_string_less_string_ref_de157(
                    t_1.p(),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            {
                                let a_3 = t_2.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::ctor_0(a_3, *ANNOTATION_ABSTRACT.p(), rt::zeroed!(allocator<i8>));

                                <basic_string<i8>>::ctor_0(
                                    a_3.add(1),
                                    *ANNOTATION_HAS_SAME_INSTANCE_TYPE_AS_PARENT.p(),
                                    rt::zeroed!(allocator<i8>),
                                );

                                <basic_string<i8>>::ctor_0(
                                    a_3.add(2),
                                    *ANNOTATION_DO_NOT_GENERATE_CPP_CLASS.p(),
                                    rt::zeroed!(allocator<i8>),
                                );

                                <basic_string<i8>>::ctor_0(
                                    a_3.add(3),
                                    *ANNOTATION_CUSTOM_CPP_CLASS.p(),
                                    rt::zeroed!(allocator<i8>),
                                );

                                <basic_string<i8>>::ctor_0(
                                    a_3.add(4),
                                    *ANNOTATION_CUSTOM_MAP.p(),
                                    rt::zeroed!(allocator<i8>),
                                );

                                <basic_string<i8>>::ctor_0(
                                    a_3.add(5),
                                    *ANNOTATION_EXPORT.p(),
                                    rt::zeroed!(allocator<i8>),
                                );

                                <basic_string<i8>>::ctor_0(
                                    a_3.add(6),
                                    *ANNOTATION_DO_NOT_GENERATE_CAST.p(),
                                    rt::zeroed!(allocator<i8>),
                                );

                                <basic_string<i8>>::ctor_0(
                                    a_3.add(7),
                                    *ANNOTATION_DO_NOT_GENERATE_INSTANCE_TYPE_CHECK.p(),
                                    rt::zeroed!(allocator<i8>),
                                );

                                <basic_string<i8>>::ctor_0(
                                    a_3.add(8),
                                    *ANNOTATION_HIGHEST_INSTANCE_TYPE_WITHIN_PARENT.p(),
                                    rt::zeroed!(allocator<i8>),
                                );

                                <basic_string<i8>>::ctor_0(
                                    a_3.add(9),
                                    *ANNOTATION_LOWEST_INSTANCE_TYPE_WITHIN_PARENT.p(),
                                    rt::zeroed!(allocator<i8>),
                                );

                                <basic_string<i8>>::ctor_0(
                                    a_3.add(10),
                                    *ANNOTATION_CPP_OBJECT_LAYOUT_DEFINITION.p(),
                                    rt::zeroed!(allocator<i8>),
                                );
                            }
                            t_2.live()
                        } as *const basic_string<i8>,
                        __size_: 11,
                    },
                    rt::zeroed!(__Cr_less_755af<basic_string<i8>>),
                );
                t_1.live()
            },
            {
                set_string::__Cr_ctor_initializer_list_string_less_string_ref_de157(
                    t_4.p(),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            {
                                let a_6 = t_5.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::ctor_0(
                                    a_6,
                                    *ANNOTATION_RESERVE_BITS_IN_INSTANCE_TYPE.p(),
                                    rt::zeroed!(allocator<i8>),
                                );

                                <basic_string<i8>>::ctor_0(
                                    a_6.add(1),
                                    *ANNOTATION_INSTANCE_TYPE_VALUE.p(),
                                    rt::zeroed!(allocator<i8>),
                                );
                            }
                            t_5.live()
                        } as *const basic_string<i8>,
                        __size_: 2,
                    },
                    rt::zeroed!(__Cr_less_755af<basic_string<i8>>),
                );
                t_4.live()
            },
        );
    }
    let _annotations = rt::guard(annotations);
    let mut flags: Flags<i32> = <Flags<i32>>::base_new_T_a7beb(class_flag::kNone);
    if {
        rt::temp!(t_7, basic_string<i8>);
        AnnotationSet::Contains(annotations, {
            <basic_string<i8>>::ctor_0(t_7.p(), *ANNOTATION_ABSTRACT.p(), rt::zeroed!(allocator<i8>));
            t_7.live()
        })
    } {
        <Flags<i32>>::base_op_or_assign_T_4c4fb(&raw mut flags, class_flag::kAbstract);
    }
    if {
        rt::temp!(t_8, basic_string<i8>);
        AnnotationSet::Contains(annotations, {
            <basic_string<i8>>::ctor_0(
                t_8.p(),
                *ANNOTATION_HAS_SAME_INSTANCE_TYPE_AS_PARENT.p(),
                rt::zeroed!(allocator<i8>),
            );
            t_8.live()
        })
    } {
        <Flags<i32>>::base_op_or_assign_T_4c4fb(&raw mut flags, class_flag::kHasSameInstanceTypeAsParent);
    }
    let do_not_generate_cpp_class: bool = {
        rt::temp!(t_9, basic_string<i8>);
        AnnotationSet::Contains(annotations, {
            <basic_string<i8>>::ctor_0(t_9.p(), *ANNOTATION_DO_NOT_GENERATE_CPP_CLASS.p(), rt::zeroed!(allocator<i8>));
            t_9.live()
        })
    };
    if {
        rt::temp!(t_10, basic_string<i8>);
        AnnotationSet::Contains(annotations, {
            <basic_string<i8>>::ctor_0(t_10.p(), *ANNOTATION_CUSTOM_CPP_CLASS.p(), rt::zeroed!(allocator<i8>));
            t_10.live()
        })
    } {
        {
            rt::temp!(t_11, MessageBuilder);
            Error_i8_array_ref_80::<133>(t_11.p(), c"@customCppClass is deprecated. Use 'extern' instead. @generateUniqueMap accomplishes most of what '@export @customCppClass' used to.".as_ptr() as *const [i8; 133]);
            t_11.live();
        }
    }
    if {
        rt::temp!(t_12, basic_string<i8>);
        AnnotationSet::Contains(annotations, {
            <basic_string<i8>>::ctor_0(t_12.p(), *ANNOTATION_CUSTOM_MAP.p(), rt::zeroed!(allocator<i8>));
            t_12.live()
        })
    } {
        {
            rt::temp!(t_13, MessageBuilder);
            Error_i8_array_ref_80::<90>(
                t_13.p(),
                c"@customMap is deprecated. Generating a unique map is opt-in now using @generateUniqueMap.".as_ptr()
                    as *const [i8; 90],
            );
            t_13.live();
        }
    }
    if {
        rt::temp!(t_14, basic_string<i8>);
        AnnotationSet::Contains(annotations, {
            <basic_string<i8>>::ctor_0(t_14.p(), *ANNOTATION_DO_NOT_GENERATE_CAST.p(), rt::zeroed!(allocator<i8>));
            t_14.live()
        })
    } {
        <Flags<i32>>::base_op_or_assign_T_4c4fb(&raw mut flags, class_flag::kDoNotGenerateCast);
    }
    if {
        rt::temp!(t_15, basic_string<i8>);
        AnnotationSet::Contains(annotations, {
            <basic_string<i8>>::ctor_0(
                t_15.p(),
                *ANNOTATION_DO_NOT_GENERATE_INSTANCE_TYPE_CHECK.p(),
                rt::zeroed!(allocator<i8>),
            );
            t_15.live()
        })
    } {
        <Flags<i32>>::base_op_or_assign_T_4c4fb(&raw mut flags, class_flag::kDoNotGenerateInstanceTypeCheck);
    }
    if {
        rt::temp!(t_16, basic_string<i8>);
        AnnotationSet::Contains(annotations, {
            <basic_string<i8>>::ctor_0(t_16.p(), *ANNOTATION_EXPORT.p(), rt::zeroed!(allocator<i8>));
            t_16.live()
        })
    } {
        <Flags<i32>>::base_op_or_assign_T_4c4fb(&raw mut flags, class_flag::kExport);
    }
    if {
        rt::temp!(t_17, basic_string<i8>);
        AnnotationSet::Contains(annotations, {
            <basic_string<i8>>::ctor_0(
                t_17.p(),
                *ANNOTATION_HIGHEST_INSTANCE_TYPE_WITHIN_PARENT.p(),
                rt::zeroed!(allocator<i8>),
            );
            t_17.live()
        })
    } {
        <Flags<i32>>::base_op_or_assign_T_4c4fb(&raw mut flags, class_flag::kHighestInstanceTypeWithinParent);
    }
    if {
        rt::temp!(t_18, basic_string<i8>);
        AnnotationSet::Contains(annotations, {
            <basic_string<i8>>::ctor_0(
                t_18.p(),
                *ANNOTATION_LOWEST_INSTANCE_TYPE_WITHIN_PARENT.p(),
                rt::zeroed!(allocator<i8>),
            );
            t_18.live()
        })
    } {
        <Flags<i32>>::base_op_or_assign_T_4c4fb(&raw mut flags, class_flag::kLowestInstanceTypeWithinParent);
    }
    if {
        rt::temp!(t_19, basic_string<i8>);
        AnnotationSet::Contains(annotations, {
            <basic_string<i8>>::ctor_0(
                t_19.p(),
                *ANNOTATION_CPP_OBJECT_LAYOUT_DEFINITION.p(),
                rt::zeroed!(allocator<i8>),
            );
            t_19.live()
        })
    } {
        <Flags<i32>>::base_op_or_assign_T_4c4fb(&raw mut flags, class_flag::kCppObjectLayoutDefinition);
    }
    let is_extern: bool = ParseResultIterator::NextAs_bool(child_results);
    if is_extern {
        <Flags<i32>>::base_op_or_assign_T_4c4fb(&raw mut flags, class_flag::kExtern);
    }
    let transient: bool = ParseResultIterator::NextAs_bool(child_results);
    if transient {
        <Flags<i32>>::base_op_or_assign_T_4c4fb(&raw mut flags, class_flag::kTransient);
    }
    rt::local!(kind, basic_string<i8>);
    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
        kind,
        &raw const (*ParseResultIterator::NextAs_Identifier_ptr(child_results)).value,
    );
    let _kind = rt::guard(kind);
    if op_eq_i8_char_traits_i8_allocator_i8(kind, c"shape".as_ptr()) {
        <Flags<i32>>::base_op_or_assign_T_4c4fb(&raw mut flags, class_flag::kIsShape);
        <Flags<i32>>::base_op_or_assign_T_4c4fb(&raw mut flags, class_flag::kTransient);
        <Flags<i32>>::base_op_or_assign_T_4c4fb(&raw mut flags, class_flag::kHasSameInstanceTypeAsParent);
        <Flags<i32>>::base_op_or_assign_T_4c4fb(&raw mut flags, class_flag::kDoNotGenerateCast);
    }
    let name: *mut Identifier = ParseResultIterator::NextAs_Identifier_ptr(child_results);
    if !IsValidTypeName(&raw const (*name).value) {
        {
            rt::temp!(t_20, basic_string<i8>);
            rt::temp!(t_21, basic_string<i8>);
            NamingConventionError(
                {
                    <basic_string<i8>>::ctor_0(t_20.p(), c"Type".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_20.live()
                },
                name,
                {
                    <basic_string<i8>>::ctor_0(t_21.p(), c"UpperCamelCase".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_21.live()
                },
            );
        }
    }
    let extends: *mut TypeExpression = ParseResultIterator::NextAs_TypeExpression_ptr(child_results);
    if BasicTypeExpression::DynamicCast(extends as *mut AstNode).is_null() {
        {
            ReportError::<38>(c"Expected type name in extends clause.".as_ptr() as *const [i8; 38]);
            return rt::nothing();
        };
    }
    let mut generates = rt::room!(optional_string);
    ParseResultIterator::NextAs_optional_string(&raw mut generates, child_results);
    let _generates = rt::guard(&raw mut generates);
    let mut body: __Cr_optional_15d95<*mut ClassBody> =
        ParseResultIterator::NextAs_optional_ClassBody_ptr(child_results);
    let mut methods: vector_Declaration_ptr = vector_Declaration_ptr::new();
    let _methods = rt::guard(&raw mut methods);
    let mut fields_raw: vector_ClassFieldExpression = vector_ClassFieldExpression::new();
    let _fields_raw = rt::guard(&raw mut fields_raw);
    if body.base.base.base.base.base.__Cr_has_value_const_bef97() {
        vector_Declaration_ptr::__Cr_op_assign_T_9e5ab(
            &raw mut methods,
            &raw const (**__Cr_optional_15d95::<*mut ClassBody>::__Cr_op_deref_67575(&raw mut body)).methods,
        );
        vector_ClassFieldExpression::__Cr_op_assign_vector_ClassFieldExpression_ref_52805(
            &raw mut fields_raw,
            &raw const (**__Cr_optional_15d95::<*mut ClassBody>::__Cr_op_deref_67575(&raw mut body)).fields,
        );
    } else {
        <Flags<i32>>::base_op_or_assign_T_4c4fb(&raw mut flags, class_flag::kUndefinedLayout);
    }
    let is_shape = base_op_and_T_T_10d27(flags, class_flag::kIsShape).to_i32() != 0;
    if is_extern && body.base.base.base.base.base.__Cr_has_value_const_bef97() && !is_shape {
        if !do_not_generate_cpp_class {
            <Flags<i32>>::base_op_or_assign_T_4c4fb(&raw mut flags, class_flag::kGenerateCppClassDefinitions);
        }
    } else if do_not_generate_cpp_class {
        {
            rt::temp!(t_22, MessageBuilder);
            Lint::<48>(t_22.p(), c"Annotation @doNotGenerateCppClass has no effect".as_ptr() as *const [i8; 48]);
            t_22.live();
        }
    }
    // Filter to only include fields that should be present based on decoration.
    let mut fields: vector_ClassFieldExpression = vector_ClassFieldExpression::new();
    let _fields = rt::guard(&raw mut fields);
    rt::ok!(copy_if_43d3(
        vector_ClassFieldExpression::begin(&raw mut fields_raw),
        vector_ClassFieldExpression::end(&raw mut fields_raw),
        back_inserter::<vector_ClassFieldExpression>(&raw mut fields),
        MakeClassDeclaration_Lambda { _empty: 0 }
    ));
    let mut result: vector_Declaration_ptr = vector_Declaration_ptr::new();
    let _result = rt::guard(&raw mut result);
    {
        rt::temp!(t_23, optional_string);
        rt::temp!(t_24, vector_Declaration_ptr);
        rt::temp!(t_25, vector_ClassFieldExpression);
        vector_Declaration_ptr::__Cr_push_back_T_208ff(
            &raw mut result,
            MakeNode_ClassDeclaration_5d6a(
                name,
                flags,
                extends,
                {
                    optional_string::__Cr_ctor_optional_string_ref_c1eb7(t_23.p(), &raw const generates);
                    t_23.live()
                },
                {
                    *t_24.p() = vector_Declaration_ptr::__Cr_new_T_8c437(&raw mut methods);
                    t_24.live()
                },
                {
                    *t_25.p() = vector_ClassFieldExpression::__Cr_new_T_8c437(&raw mut fields);
                    t_25.live()
                },
                MakeInstanceTypeConstraints(annotations),
            ) as *mut Declaration,
        );
    }
    let constexpr_name: *mut Identifier = {
        rt::temp!(t_26, basic_string<i8>);
        MakeNode_Identifier_string({
            op_add_i8_char_traits_i8_allocator_i8(t_26.p(), *CONSTEXPR_TYPE_PREFIX.p(), &raw const (*name).value);
            t_26.live()
        })
    };
    (*constexpr_name).base.pos = (*name).base.pos;
    let constexpr_extends: *mut TypeExpression = rt::ok!(AddConstexpr(extends));
    let mut abstract_type_flags: Flags<i32> = <Flags<i32>>::base_new_T_a7beb(abstract_type_flag::kConstexpr);
    if transient {
        <Flags<i32>>::base_op_or_assign_T_4c4fb(&raw mut abstract_type_flags, abstract_type_flag::kTransient);
    }
    let constexpr_decl: *mut TypeDeclaration = {
        rt::temp!(t_27, basic_string<i8>);
        MakeNode_27a7(constexpr_name, abstract_type_flags, constexpr_extends, {
            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
                t_27.p(),
                if optional_string::__Cr_to_bool_const_a5a8d(&raw const generates) {
                    optional_string::__Cr_op_deref_6c06b(&raw mut generates)
                } else {
                    &raw mut (*name).value
                },
            );
            t_27.live()
        }) as *mut TypeDeclaration
    };
    (*constexpr_decl).base.base.pos = (*name).base.pos;
    vector_Declaration_ptr::__Cr_push_back_T_208ff(&raw mut result, constexpr_decl as *mut Declaration);
    if base_op_and_T_T_10d27(flags, class_flag::kDoNotGenerateCast).to_i32() == 0
        && base_op_and_T_T_10d27(flags, class_flag::kIsShape).to_i32() == 0
    {
        rt::local!(parameters, ParameterList);
        ParameterList::ctor(parameters);
        let _parameters = rt::guard(parameters);
        __Cr_vector_Identifier_ptr_91199::__Cr_push_back_T_208ff(
            &raw mut (*parameters).names,
            MakeNode_Identifier_const_i8_ptr(c"obj".as_ptr()),
        );
        vector_TypeExpression_ptr::__Cr_push_back_T_208ff(
            &raw mut (*parameters).types,
            MakeNode_592d(
                &mut rt::scoped(vector_string::new()).0,
                MakeNode_Identifier_const_i8_ptr(c"HeapObject".as_ptr()),
                &mut rt::scoped(vector_TypeExpression_ptr::new()).0,
            ) as *mut TypeExpression,
        );
        let mut labels: LabelAndTypesVector = LabelAndTypesVector::new();
        let _labels = rt::guard(&raw mut labels);
        LabelAndTypesVector::push_back_LabelAndTypes_ref(
            &raw mut labels,
            &mut rt::scoped(LabelAndTypes {
                name: MakeNode_Identifier_const_i8_ptr(c"CastError".as_ptr()),
                types: vector_TypeExpression_ptr::new(),
            })
            .0,
        );
        let class_type = MakeNode_592d(
            &mut rt::scoped(vector_string::new()).0,
            name,
            &mut rt::scoped(vector_TypeExpression_ptr::new()).0,
        ) as *mut TypeExpression;
        rt::local!(namespace_qualification, vector_string);
        {
            rt::temp!(t_28, [basic_string<i8>; 1]);
            vector_string::__Cr_ctor_initializer_list_string_bb016(
                namespace_qualification,
                initializer_list::<basic_string<i8>> {
                    __begin_: {
                        let a_29 = t_28.p() as *mut basic_string<i8>;
                        <basic_string<i8>>::ctor_0(
                            a_29,
                            *TORQUE_INTERNAL_NAMESPACE_STRING.p(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_28.live()
                    } as *const basic_string<i8>,
                    __size_: 1,
                },
            );
        }
        let _namespace_qualification = rt::guard(namespace_qualification);
        let internal_downcast_target: *mut IdentifierExpression = {
            rt::temp!(t_31, vector_string);
            let mut t_32 = rt::room!([*mut TypeExpression; 1]);
            rt::temp!(t_30, vector_TypeExpression_ptr);
            MakeNode_d077(
                {
                    *t_31.p() = vector_string::__Cr_new_T_8c437(namespace_qualification);
                    t_31.live()
                },
                MakeNode_Identifier_const_i8_ptr(c"DownCastForTorqueClass".as_ptr()),
                {
                    vector_TypeExpression_ptr::__Cr_ctor_T_65955(
                        t_30.p(),
                        initializer_list::<*mut TypeExpression> {
                            __begin_: {
                                t_32 = [class_type];
                                &raw const t_32
                            } as *const *mut TypeExpression,
                            __size_: 1,
                        },
                    );
                    t_30.live()
                },
            )
        };
        let internal_downcast_otherwise: *mut IdentifierExpression = MakeNode_f41a(
            &mut rt::scoped(vector_string::new()).0,
            MakeNode_Identifier_const_i8_ptr(c"CastError".as_ptr()),
        );
        let argument =
            MakeNode_f41a(&mut rt::scoped(vector_string::new()).0, MakeNode_Identifier_const_i8_ptr(c"obj".as_ptr()))
                as *mut Expression;
        let value: *mut Expression = {
            let mut t_35 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_33, __Cr_vector_Expression_ptr_8aae8);
            let mut t_36 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_34, __Cr_vector_Statement_ptr_8e4f4);
            rt::ok!(MakeCall_IdentifierExpression_ptr(
                internal_downcast_target,
                __Cr_optional_15d95::<*mut Expression>::__Cr_new_nullopt_t_f4201(nullopt),
                {
                    __Cr_vector_Expression_ptr_8aae8::__Cr_ctor_T_65955(
                        t_33.p(),
                        initializer_list::<*mut Expression> {
                            __begin_: {
                                t_35 = [argument];
                                &raw const t_35
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    t_33.live()
                },
                {
                    __Cr_vector_Statement_ptr_8e4f4::__Cr_ctor_T_65955(
                        t_34.p(),
                        initializer_list::<*mut Statement> {
                            __begin_: {
                                t_36 =
                                    [MakeNode::<IdentifierExpression>(internal_downcast_otherwise) as *mut Statement];
                                &raw const t_36
                            } as *const *mut Statement,
                            __size_: 1,
                        },
                    );
                    t_34.live()
                }
            ))
        };
        let cast_body: *mut ReturnStatement = MakeNode_ReturnStatement_Expression_ptr(value);
        let mut generic_parameters: vector_TypeExpression_ptr = vector_TypeExpression_ptr::new();
        let _generic_parameters = rt::guard(&raw mut generic_parameters);
        vector_TypeExpression_ptr::__Cr_push_back_T_208ff(
            &raw mut generic_parameters,
            MakeNode_592d(
                &mut rt::scoped(vector_string::new()).0,
                name,
                &mut rt::scoped(vector_TypeExpression_ptr::new()).0,
            ) as *mut TypeExpression,
        );
        let specialization: *mut Declaration = {
            rt::temp!(t_38, vector_TypeExpression_ptr);
            rt::temp!(t_37, ParameterList);
            rt::temp!(t_39, LabelAndTypesVector);
            MakeNode_2620(
                false,
                MakeNode_Identifier_const_i8_ptr(c"Cast".as_ptr()),
                {
                    *t_38.p() = vector_TypeExpression_ptr::__Cr_new_T_8c437(&raw mut generic_parameters);
                    t_38.live()
                },
                {
                    ParameterList::torque_ctor_ParameterList_ref_52ac9(t_37.p(), parameters);
                    t_37.live()
                },
                class_type,
                {
                    *t_39.p() = LabelAndTypesVector::__Cr_new_T_8c437(&raw mut labels);
                    t_39.live()
                },
                cast_body,
            ) as *mut Declaration
        };
        vector_Declaration_ptr::__Cr_push_back_T_dbd19(&raw mut result, specialization);
    }
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_vector_Declaration_ptr(
                &mut rt::scoped(vector_Declaration_ptr::__Cr_new_T_8c437(&raw mut result)).0,
            ))
            .0,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeClassDeclaration_Lambda {
    pub _empty: u8,
}

impl MakeClassDeclaration_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, exp: *const ClassFieldExpression) -> bool {
        for condition in rt::each(
            vector_ConditionalAnnotation::begin_const(&raw const (*exp).conditions).__i_,
            vector_ConditionalAnnotation::end_const(&raw const (*exp).conditions).__i_,
        ) {
            if if (*condition).type_ == conditional_annotation_type::kPositive {
                !rt::ok!(BuildFlags::GetFlag(&raw const (*condition).condition, *ANNOTATION_IF.p()))
            } else {
                rt::ok!(BuildFlags::GetFlag(&raw const (*condition).condition, *ANNOTATION_IFNOT.p()))
            } {
                return false;
            }
        }
        true
    }
}

pub unsafe fn MakeNamespaceDeclaration(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let mut name = rt::room!(basic_string<i8>);
    ParseResultIterator::NextAs_string(&raw mut name, child_results);
    let _name = rt::guard(&raw mut name);
    if !IsSnakeCase(&raw const name) {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            NamingConventionError_string_ref(
                {
                    <basic_string<i8>>::ctor_0(t_1.p(), c"Namespace".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                &raw const name,
                {
                    <basic_string<i8>>::ctor_0(t_2.p(), c"snake_case".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                *ContextualVariable::<CurrentSourcePosition, SourcePosition>::base_Get_1eb56(),
            );
        }
    }
    let mut declarations = rt::room!(vector_Declaration_ptr);
    ParseResultIterator::NextAs_vector_Declaration_ptr(&raw mut declarations, child_results);
    let _declarations = rt::guard(&raw mut declarations);
    let result: *mut Declaration = {
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_4, vector_Declaration_ptr);
        MakeNode_f048(
            {
                <basic_string<i8>>::__Cr_ctor_string_ref_c350e(t_3.p(), &raw mut name);
                t_3.live()
            },
            {
                *t_4.p() = vector_Declaration_ptr::__Cr_new_T_8c437(&raw mut declarations);
                t_4.live()
            },
        ) as *mut Declaration
    };
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_Declaration_ptr(result)).0,
        )
    };
}

pub unsafe fn MakeSpecializationDeclaration(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let enabled: bool = rt::ok!(ProcessIfAnnotation_ParseResultIterator_ptr(child_results));
    let transitioning: bool = ParseResultIterator::NextAs_bool(child_results);
    let name: *mut Identifier = ParseResultIterator::NextAs_Identifier_ptr(child_results);
    let mut generic_parameters = rt::room!(vector_TypeExpression_ptr);
    ParseResultIterator::NextAs_vector_TypeExpression_ptr(&raw mut generic_parameters, child_results);
    let _generic_parameters = rt::guard(&raw mut generic_parameters);
    let mut parameters = rt::room!(ParameterList);
    ParseResultIterator::NextAs_ParameterList(&raw mut parameters, child_results);
    let _parameters = rt::guard(&raw mut parameters);
    let return_type: *mut TypeExpression = ParseResultIterator::NextAs_TypeExpression_ptr(child_results);
    let mut labels = rt::room!(LabelAndTypesVector);
    ParseResultIterator::NextAs_LabelAndTypesVector(&raw mut labels, child_results);
    let _labels = rt::guard(&raw mut labels);
    let body: *mut Statement = ParseResultIterator::NextAs_Statement_ptr(child_results);
    CheckNotDeferredStatement(body);
    let mut result: vector_Declaration_ptr = vector_Declaration_ptr::new();
    let _result = rt::guard(&raw mut result);
    if enabled {
        {
            rt::temp!(t_2, vector_TypeExpression_ptr);
            rt::temp!(t_1, ParameterList);
            rt::temp!(t_3, LabelAndTypesVector);
            vector_Declaration_ptr::__Cr_op_assign_T_f66d3(
                &raw mut result,
                initializer_list::<*mut Declaration> {
                    __begin_: &[MakeNode_c382(
                        transitioning,
                        name,
                        {
                            *t_2.p() = vector_TypeExpression_ptr::__Cr_new_T_8c437(&raw mut generic_parameters);
                            t_2.live()
                        },
                        {
                            ParameterList::torque_ctor_ParameterList_ref_52ac9(t_1.p(), &raw mut parameters);
                            t_1.live()
                        },
                        return_type,
                        {
                            *t_3.p() = LabelAndTypesVector::__Cr_new_T_8c437(&raw mut labels);
                            t_3.live()
                        },
                        body,
                    ) as *mut Declaration] as *const [*mut Declaration; 1]
                        as *const *mut Declaration,
                    __size_: 1,
                },
            );
        }
    }
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_vector_Declaration_ptr(
                &mut rt::scoped(vector_Declaration_ptr::__Cr_new_T_8c437(&raw mut result)).0,
            ))
            .0,
        )
    };
}

pub unsafe fn MakeStructDeclaration(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let is_export: bool = HasExportAnnotation(child_results, c"Struct".as_ptr());
    let mut flags: Flags<i32> = <Flags<i32>>::base_new_T_a7beb(struct_flag::kNone);
    if is_export {
        <Flags<i32>>::base_op_or_assign_T_4c4fb(&raw mut flags, struct_flag::kExport);
    }
    let name: *mut Identifier = ParseResultIterator::NextAs_Identifier_ptr(child_results);
    if !IsValidTypeName(&raw const (*name).value) {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            NamingConventionError(
                {
                    <basic_string<i8>>::ctor_0(t_1.p(), c"Struct".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                name,
                {
                    <basic_string<i8>>::ctor_0(t_2.p(), c"UpperCamelCase".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
            );
        }
    }
    let mut generic_parameters = rt::room!(GenericParameters);
    ParseResultIterator::NextAs_GenericParameters(&raw mut generic_parameters, child_results);
    let _generic_parameters = rt::guard(&raw mut generic_parameters);
    LintGenericParameters(&raw const generic_parameters);
    let mut methods = rt::room!(vector_Declaration_ptr);
    ParseResultIterator::NextAs_vector_Declaration_ptr(&raw mut methods, child_results);
    let _methods = rt::guard(&raw mut methods);
    let mut fields = rt::room!(vector_StructFieldExpression);
    ParseResultIterator::NextAs_vector_StructFieldExpression(&raw mut fields, child_results);
    let _fields = rt::guard(&raw mut fields);
    let struct_decl = MakeNode_a499(
        flags,
        name,
        &mut rt::scoped(vector_Declaration_ptr::__Cr_new_T_8c437(&raw mut methods)).0,
        &mut rt::scoped(vector_StructFieldExpression::__Cr_new_T_8c437(&raw mut fields)).0,
    ) as *mut TypeDeclaration;
    let mut result = struct_decl as *mut Declaration;
    if !GenericParameters::empty(&raw const generic_parameters) {
        result = MakeNode_fc27(
            &mut rt::scoped(GenericParameters::__Cr_new_T_8c437(&raw mut generic_parameters)).0,
            struct_decl,
        ) as *mut Declaration;
    }
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_Declaration_ptr(result)).0,
        )
    };
}

pub unsafe fn MakeBitFieldStructDeclaration(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    rt::local!(annotations, AnnotationSet);
    {
        rt::temp!(t_1, set_string);
        rt::temp!(t_3, [basic_string<i8>; 1]);
        rt::temp!(t_2, set_string);
        AnnotationSet::ctor(
            annotations,
            child_results,
            {
                set_string::ctor(t_1.p());
                t_1.live()
            },
            {
                set_string::__Cr_ctor_initializer_list_string_less_string_ref_de157(
                    t_2.p(),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            let a_4 = t_3.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::ctor_0(a_4, *ANNOTATION_CPP_SCOPE.p(), rt::zeroed!(allocator<i8>));
                            t_3.live()
                        } as *const basic_string<i8>,
                        __size_: 1,
                    },
                    rt::zeroed!(__Cr_less_755af<basic_string<i8>>),
                );
                t_2.live()
            },
        );
    }
    let _annotations = rt::guard(annotations);
    let mut cpp_scope = rt::room!(optional_string);
    {
        rt::temp!(t_5, basic_string<i8>);
        AnnotationSet::GetStringParam(&raw mut cpp_scope, annotations, {
            <basic_string<i8>>::ctor_0(t_5.p(), *ANNOTATION_CPP_SCOPE.p(), rt::zeroed!(allocator<i8>));
            t_5.live()
        });
    }
    let _cpp_scope = rt::guard(&raw mut cpp_scope);
    let name: *mut Identifier = ParseResultIterator::NextAs_Identifier_ptr(child_results);
    if !IsValidTypeName(&raw const (*name).value) {
        {
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            NamingConventionError(
                {
                    <basic_string<i8>>::ctor_0(t_6.p(), c"Bitfield struct".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_6.live()
                },
                name,
                {
                    <basic_string<i8>>::ctor_0(t_7.p(), c"UpperCamelCase".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_7.live()
                },
            );
        }
    }
    let extends: *mut TypeExpression = ParseResultIterator::NextAs_TypeExpression_ptr(child_results);
    let mut fields = rt::room!(vector_BitFieldDeclaration);
    ParseResultIterator::NextAs_vector_BitFieldDeclaration(&raw mut fields, child_results);
    let _fields = rt::guard(&raw mut fields);
    let decl: *mut Declaration = {
        rt::temp!(t_9, vector_BitFieldDeclaration);
        rt::temp!(t_8, optional_string);
        MakeNode_0864(
            name,
            extends,
            {
                *t_9.p() = vector_BitFieldDeclaration::__Cr_new_T_8c437(&raw mut fields);
                t_9.live()
            },
            {
                optional_string::__Cr_ctor_optional_string_ref_aba3b(t_8.p(), &raw mut cpp_scope);
                t_8.live()
            },
        ) as *mut Declaration
    };
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_Declaration_ptr(decl)).0,
        )
    };
}

pub unsafe fn MakeCppIncludeDeclaration(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let mut include_selector = rt::room!(optional_string);
    ParseResultIterator::NextAs_optional_string(&raw mut include_selector, child_results);
    let _include_selector = rt::guard(&raw mut include_selector);
    let mut include_path = rt::room!(basic_string<i8>);
    ParseResultIterator::NextAs_string(&raw mut include_path, child_results);
    let _include_path = rt::guard(&raw mut include_path);
    let mut selector = include_selector::kAny;
    if optional_string::__Cr_to_bool_const_a5a8d(&raw const include_selector) {
        if op_eq_i8_char_traits_i8_allocator_i8(
            optional_string::__Cr_value_585ec(&raw mut include_selector),
            c"csa".as_ptr(),
        ) {
            selector = include_selector::kCSA;
        } else if op_eq_i8_char_traits_i8_allocator_i8(
            optional_string::__Cr_value_585ec(&raw mut include_selector),
            c"tsa".as_ptr(),
        ) {
            selector = include_selector::kTSA;
        } else {
            {
                rt::temp!(t_1, MessageBuilder);
                torque_Error_i8_array_ref_string_ref_i8_array_ref_80_a32d1::<2, 34>(
                    t_1.p(),
                    c"'".as_ptr() as *const [i8; 2],
                    optional_string::__Cr_value_585ec(&raw mut include_selector),
                    c"' is not a valid include selector".as_ptr() as *const [i8; 34],
                );
                t_1.live();
            }
        }
    }
    let result: *mut Declaration = {
        rt::temp!(t_2, basic_string<i8>);
        MakeNode_2dbc(
            {
                <basic_string<i8>>::__Cr_ctor_string_ref_c350e(t_2.p(), &raw mut include_path);
                t_2.live()
            },
            selector,
        ) as *mut Declaration
    };
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_Declaration_ptr(result)).0,
        )
    };
}

pub unsafe fn ProcessTorqueImportDeclaration(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let mut import_path = rt::room!(basic_string<i8>);
    ParseResultIterator::NextAs_string(&raw mut import_path, child_results);
    let _import_path = rt::guard(&raw mut import_path);
    if !SourceFileMap::FileRelativeToV8RootExists(&raw const import_path) {
        {
            rt::temp!(t_1, MessageBuilder);
            torque_Error_i8_array_ref_string_ref_i8_array_ref_80_a32d1::<7, 13>(
                t_1.p(),
                c"File '".as_ptr() as *const [i8; 7],
                &raw mut import_path,
                c"' not found.".as_ptr() as *const [i8; 13],
            );
            t_1.live();
        }
    }
    let import_id: SourceId = SourceFileMap::GetSourceId(&raw const import_path);
    if !import_id.IsValid() {
        // TODO(szuend): Instead of reporting and error. Queue the file up
        //               for compilation.
        {
            rt::temp!(t_2, MessageBuilder);
            {
                MessageBuilder::Throw({
                    torque_Error_i8_array_ref_string_ref_i8_array_ref_80_a32d1::<7, 32>(
                        t_2.p(),
                        c"File '".as_ptr() as *const [i8; 7],
                        &raw mut import_path,
                        c"'is not part of the source set.".as_ptr() as *const [i8; 32],
                    );
                    t_2.live()
                });
                return rt::nothing();
            }
        }
    }
    Ast::DeclareImportForCurrentFile(ContextualVariable::<CurrentAst, Ast>::base_Get_55196(), import_id);
    *ret = __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::__Cr_new_nullopt_t_77985(nullopt);
}

pub unsafe fn MakeExternalBuiltin(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    rt::local!(annotations, AnnotationSet);
    {
        rt::temp!(t_1, set_string);
        rt::temp!(t_3, [basic_string<i8>; 2]);
        rt::temp!(t_2, set_string);
        AnnotationSet::ctor(
            annotations,
            child_results,
            {
                set_string::ctor(t_1.p());
                t_1.live()
            },
            {
                set_string::__Cr_ctor_initializer_list_string_less_string_ref_de157(
                    t_2.p(),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            {
                                let a_4 = t_3.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::ctor_0(a_4, *ANNOTATION_IF.p(), rt::zeroed!(allocator<i8>));

                                <basic_string<i8>>::ctor_0(
                                    a_4.add(1),
                                    *ANNOTATION_IFNOT.p(),
                                    rt::zeroed!(allocator<i8>),
                                );
                            }
                            t_3.live()
                        } as *const basic_string<i8>,
                        __size_: 2,
                    },
                    rt::zeroed!(__Cr_less_755af<basic_string<i8>>),
                );
                t_2.live()
            },
        );
    }
    let _annotations = rt::guard(annotations);
    let enabled: bool = rt::ok!(ProcessIfAnnotation(annotations));
    let transitioning: bool = ParseResultIterator::NextAs_bool(child_results);
    let js_linkage: bool = ParseResultIterator::NextAs_bool(child_results);
    let name: *mut Identifier = ParseResultIterator::NextAs_Identifier_ptr(child_results);
    let mut generic_parameters = rt::room!(GenericParameters);
    ParseResultIterator::NextAs_GenericParameters(&raw mut generic_parameters, child_results);
    let _generic_parameters = rt::guard(&raw mut generic_parameters);
    LintGenericParameters(&raw const generic_parameters);
    let mut args = rt::room!(ParameterList);
    ParseResultIterator::NextAs_ParameterList(&raw mut args, child_results);
    let _args = rt::guard(&raw mut args);
    let return_type: *mut TypeExpression = ParseResultIterator::NextAs_TypeExpression_ptr(child_results);
    let result: *mut Declaration = {
        rt::temp!(t_5, ParameterList);
        MakeNode_0b0f(
            transitioning,
            js_linkage,
            name,
            {
                ParameterList::torque_ctor_ParameterList_ref_35f6c(t_5.p(), &raw const args);
                t_5.live()
            },
            return_type,
        ) as *mut Declaration
    };
    if !GenericParameters::empty(&raw const generic_parameters) {
        {
            rt::temp!(t_6, MessageBuilder);
            Error_i8_array_ref_80::<37>(t_6.p(), c"External builtins cannot be generic.".as_ptr() as *const [i8; 37]);
            t_6.live();
        }
    }
    let mut results: vector_Declaration_ptr = vector_Declaration_ptr::new();
    let _results = rt::guard(&raw mut results);
    if enabled {
        vector_Declaration_ptr::__Cr_push_back_T_dbd19(&raw mut results, result);
    }
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_vector_Declaration_ptr(
                &mut rt::scoped(vector_Declaration_ptr::__Cr_new_T_8c437(&raw mut results)).0,
            ))
            .0,
        )
    };
}

pub unsafe fn MakeExternalRuntime(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let transitioning: bool = ParseResultIterator::NextAs_bool(child_results);
    let name: *mut Identifier = ParseResultIterator::NextAs_Identifier_ptr(child_results);
    let mut args = rt::room!(ParameterList);
    ParseResultIterator::NextAs_ParameterList(&raw mut args, child_results);
    let _args = rt::guard(&raw mut args);
    let return_type: *mut TypeExpression = ParseResultIterator::NextAs_TypeExpression_ptr(child_results);
    let result: *mut Declaration = {
        rt::temp!(t_1, ParameterList);
        MakeNode_8f8e(
            transitioning,
            name,
            {
                ParameterList::torque_ctor_ParameterList_ref_35f6c(t_1.p(), &raw const args);
                t_1.live()
            },
            return_type,
        ) as *mut Declaration
    };
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_Declaration_ptr(result)).0,
        )
    };
}

pub unsafe fn StringLiteralUnquoteAction(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    *ret = {
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, ParseResult);
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref({
            *t_3.p() = ParseResult::new_string({
                StringLiteralUnquote(t_1.p(), {
                    ParseResultIterator::NextAs_string(t_2.p(), child_results);
                    t_2.live()
                });
                t_1.live()
            });
            t_3.live()
        })
    };
}

pub unsafe fn MakeBasicTypeExpression(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let mut namespace_qualification = rt::room!(vector_string);
    ParseResultIterator::NextAs_vector_string(&raw mut namespace_qualification, child_results);
    let _namespace_qualification = rt::guard(&raw mut namespace_qualification);
    let is_constexpr: bool = ParseResultIterator::NextAs_bool(child_results);
    let mut name = rt::room!(basic_string<i8>);
    ParseResultIterator::NextAs_string(&raw mut name, child_results);
    let _name = rt::guard(&raw mut name);
    let mut generic_arguments = rt::room!(vector_TypeExpression_ptr);
    ParseResultIterator::NextAs_vector_TypeExpression_ptr(&raw mut generic_arguments, child_results);
    let _generic_arguments = rt::guard(&raw mut generic_arguments);
    let result: *mut TypeExpression = {
        rt::temp!(t_2, vector_string);
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, vector_TypeExpression_ptr);
        MakeNode_592d(
            {
                *t_2.p() = vector_string::__Cr_new_T_8c437(&raw mut namespace_qualification);
                t_2.live()
            },
            MakeNode_Identifier_string({
                if is_constexpr {
                    GetConstexprName(t_1.p(), &raw const name);
                } else {
                    <basic_string<i8>>::__Cr_ctor_string_ref_c350e(t_1.p(), &raw mut name);
                }
                t_1.live()
            }),
            {
                *t_3.p() = vector_TypeExpression_ptr::__Cr_new_T_8c437(&raw mut generic_arguments);
                t_3.live()
            },
        ) as *mut TypeExpression
    };
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_TypeExpression_ptr(result)).0,
        )
    };
}

pub unsafe fn MakeFunctionTypeExpression(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let mut parameters = rt::room!(vector_TypeExpression_ptr);
    ParseResultIterator::NextAs_vector_TypeExpression_ptr(&raw mut parameters, child_results);
    let _parameters = rt::guard(&raw mut parameters);
    let return_type: *mut TypeExpression = ParseResultIterator::NextAs_TypeExpression_ptr(child_results);
    let result =
        MakeNode_d296(&mut rt::scoped(vector_TypeExpression_ptr::__Cr_new_T_8c437(&raw mut parameters)).0, return_type)
            as *mut TypeExpression;
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_TypeExpression_ptr(result)).0,
        )
    };
}

pub unsafe fn MakeReferenceTypeExpression(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let is_const: bool = ParseResultIterator::NextAs_bool(child_results);
    let referenced_type: *mut TypeExpression = ParseResultIterator::NextAs_TypeExpression_ptr(child_results);
    rt::local!(namespace_qualification, vector_string);
    {
        rt::temp!(t_1, [basic_string<i8>; 1]);
        vector_string::__Cr_ctor_initializer_list_string_bb016(
            namespace_qualification,
            initializer_list::<basic_string<i8>> {
                __begin_: {
                    let a_2 = t_1.p() as *mut basic_string<i8>;
                    <basic_string<i8>>::ctor_0(a_2, *TORQUE_INTERNAL_NAMESPACE_STRING.p(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                } as *const basic_string<i8>,
                __size_: 1,
            },
        );
    }
    let _namespace_qualification = rt::guard(namespace_qualification);
    rt::local!(generic_arguments, vector_TypeExpression_ptr);
    vector_TypeExpression_ptr::__Cr_ctor_T_65955(
        generic_arguments,
        initializer_list::<*mut TypeExpression> {
            __begin_: &[referenced_type] as *const [*mut TypeExpression; 1] as *const *mut TypeExpression,
            __size_: 1,
        },
    );
    let _generic_arguments = rt::guard(generic_arguments);
    let result = MakeNode_592d(
        &mut rt::scoped(vector_string::__Cr_new_T_8c437(namespace_qualification)).0,
        MakeNode_Identifier_const_i8_ptr(if is_const {
            *CONST_REFERENCE_TYPE_STRING.p()
        } else {
            *MUTABLE_REFERENCE_TYPE_STRING.p()
        }),
        &mut rt::scoped(vector_TypeExpression_ptr::__Cr_new_T_8c437(generic_arguments)).0,
    ) as *mut TypeExpression;
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_TypeExpression_ptr(result)).0,
        )
    };
}

pub unsafe fn MakeUnionTypeExpression(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let a: *mut TypeExpression = ParseResultIterator::NextAs_TypeExpression_ptr(child_results);
    let b: *mut TypeExpression = ParseResultIterator::NextAs_TypeExpression_ptr(child_results);
    let result = MakeNode_238a(a, b) as *mut TypeExpression;
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_TypeExpression_ptr(result)).0,
        )
    };
}

pub unsafe fn MakeGenericParameter(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let name: *mut Identifier = ParseResultIterator::NextAs_Identifier_ptr(child_results);
    let constraint: __Cr_optional_15d95<*mut TypeExpression> =
        ParseResultIterator::NextAs_optional_TypeExpression_ptr(child_results);
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_GenericParameter(GenericParameter { name, constraint })).0,
        )
    };
}

pub unsafe fn MakeExpressionStatement(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let expression: *mut Expression = ParseResultIterator::NextAs_Expression_ptr(child_results);
    let result = MakeNode_09e3(expression) as *mut Statement;
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_Statement_ptr(result)).0,
        )
    };
}

pub unsafe fn MakeIfStatement(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let is_constexpr: bool = ParseResultIterator::NextAs_bool(child_results);
    let condition: *mut Expression = ParseResultIterator::NextAs_Expression_ptr(child_results);
    let if_true: *mut Statement = ParseResultIterator::NextAs_Statement_ptr(child_results);
    let mut if_false: __Cr_optional_15d95<*mut Statement> =
        ParseResultIterator::NextAs_optional_Statement_ptr(child_results);
    if if_false.__Cr_to_bool_const_b2e93()
        && !(!BlockStatement::DynamicCast(if_true as *mut AstNode).is_null()
            && (!BlockStatement::DynamicCast(*__Cr_optional_15d95::<*mut Statement>::__Cr_op_deref_67575(
                &raw mut if_false,
            ) as *mut AstNode)
            .is_null()
                || !IfStatement::DynamicCast(*__Cr_optional_15d95::<*mut Statement>::__Cr_op_deref_67575(
                    &raw mut if_false,
                ) as *mut AstNode)
                .is_null()))
    {
        {
            ReportError::<40>(c"if-else statements require curly braces".as_ptr() as *const [i8; 40]);
            return rt::nothing();
        };
    }
    if is_constexpr {
        CheckNotDeferredStatement(if_true);
        if if_false.__Cr_to_bool_const_b2e93() {
            CheckNotDeferredStatement(*__Cr_optional_15d95::<*mut Statement>::__Cr_op_deref_67575(&raw mut if_false));
        }
    }
    let result = MakeNode_IfStatement_bool_286b(is_constexpr, condition, if_true, if_false) as *mut Statement;
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_Statement_ptr(result)).0,
        )
    };
}

pub unsafe fn MakeEnumDeclaration(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let is_extern: bool = ParseResultIterator::NextAs_bool(child_results);
    let name_identifier: *mut Identifier = ParseResultIterator::NextAs_Identifier_ptr(child_results);
    rt::local!(name, basic_string<i8>);
    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(name, &raw const (*name_identifier).value);
    let _name = rt::guard(name);
    let mut base_type_expression: __Cr_optional_15d95<*mut TypeExpression> =
        ParseResultIterator::NextAs_optional_TypeExpression_ptr(child_results);
    let mut constexpr_generates_opt = rt::room!(optional_string);
    ParseResultIterator::NextAs_optional_string(&raw mut constexpr_generates_opt, child_results);
    let _constexpr_generates_opt = rt::guard(&raw mut constexpr_generates_opt);
    let mut entries = rt::room!(vector_EnumEntry);
    ParseResultIterator::NextAs_vector_EnumEntry(&raw mut entries, child_results);
    let _entries = rt::guard(&raw mut entries);
    let is_open: bool = ParseResultIterator::NextAs_bool(child_results);
    rt::local!(current_source_position, ContextualVariable_Scope<CurrentSourcePosition, SourcePosition>);
    ContextualVariable_Scope::<CurrentSourcePosition, SourcePosition>::ctor_SourcePosition_ref_SourcePosition_ref_39(
        current_source_position,
        &raw const (*ParseResultIterator::matched_input(child_results)).pos,
    );
    let _current_source_position = rt::guard(current_source_position);
    if !is_extern {
        {
            ReportError::<39>(c"non-extern enums are not supported yet".as_ptr() as *const [i8; 39]);
            return rt::nothing();
        };
    }
    if !IsValidTypeName(name) {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            NamingConventionError_string_ref(
                {
                    <basic_string<i8>>::ctor_0(t_1.p(), c"Type".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                name,
                {
                    <basic_string<i8>>::ctor_0(t_2.p(), c"UpperCamelCase".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                *ContextualVariable::<CurrentSourcePosition, SourcePosition>::base_Get_1eb56(),
            );
        }
    }
    if optional_string::__Cr_to_bool_const_a5a8d(&raw const constexpr_generates_opt)
        && op_eq_i8_char_traits_i8_allocator_i8_string_ref(
            optional_string::__Cr_op_deref_6c06b(&raw mut constexpr_generates_opt),
            name,
        )
    {
        {
            rt::temp!(t_3, MessageBuilder);
            Lint_i8_array_ref_string_ref_84::<41>(
                t_3.p(),
                c"Unnecessary 'constexpr' clause for enum ".as_ptr() as *const [i8; 41],
                name,
            );
            t_3.live();
        }
    }
    rt::local!(constexpr_generates, basic_string<i8>);
    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
        constexpr_generates,
        if optional_string::__Cr_to_bool_const_a5a8d(&raw const constexpr_generates_opt) {
            optional_string::__Cr_op_deref_6c06b(&raw mut constexpr_generates_opt)
        } else {
            name
        },
    );
    let _constexpr_generates = rt::guard(constexpr_generates);
    let generate_nonconstexpr: bool = base_type_expression.base.base.base.base.base.__Cr_has_value_const_bef97();
    let mut result: vector_Declaration_ptr = vector_Declaration_ptr::new();
    let _result = rt::guard(&raw mut result);
    // Build non-constexpr types.
    if generate_nonconstexpr {
        if is_open {
            // For open enumerations, we define an abstract type and inherit all
            // entries' types from that:
            //   type Enum extends Base;
            //   namespace Enum {
            //     type kEntry0 extends Enum;
            //     ...
            //     type kEntryN extends Enum;
            //   }
            let type_decl: *mut AbstractTypeDeclaration =
                MakeNode_72a5(name_identifier, abstract_type_flag::kNone, base_type_expression, nullopt);
            let mut name_type_expression = MakeNode_809c(name_identifier) as *mut TypeExpression;
            (*name_type_expression).base.pos = (*name_identifier).base.pos;
            let mut entry_decls: vector_Declaration_ptr = vector_Declaration_ptr::new();
            let _entry_decls = rt::guard(&raw mut entry_decls);
            vector_Declaration_ptr::__Cr_reserve_usize_8c2bb(
                &raw mut entry_decls,
                vector_EnumEntry::size(&raw const entries),
            );
            for entry in
                rt::each(vector_EnumEntry::begin(&raw mut entries).__i_, vector_EnumEntry::end(&raw mut entries).__i_)
            {
                vector_Declaration_ptr::__Cr_push_back_T_208ff(
                    &raw mut entry_decls,
                    MakeNode_3caa(
                        (*entry).name,
                        abstract_type_flag::kNone,
                        __Cr_optional_15d95::<*mut TypeExpression>::value_or_const(
                            &raw const (*entry).type_,
                            &raw mut name_type_expression,
                        ),
                        nullopt,
                    ) as *mut Declaration,
                );
            }
            vector_Declaration_ptr::__Cr_push_back_T_208ff(&raw mut result, type_decl as *mut Declaration);
            {
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_5, vector_Declaration_ptr);
                vector_Declaration_ptr::__Cr_push_back_T_208ff(
                    &raw mut result,
                    MakeNode_f048(
                        {
                            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_4.p(), name);
                            t_4.live()
                        },
                        {
                            *t_5.p() = vector_Declaration_ptr::__Cr_new_T_8c437(&raw mut entry_decls);
                            t_5.live()
                        },
                    ) as *mut Declaration,
                );
            }
        } else {
            // For closed enumerations, we define abstract types for all entries and
            // define the enumeration as a union of those:
            //   namespace Enum {
            //     type kEntry0 extends Base;
            //     ...
            //     type kEntryN extends Base;
            //   }
            //   type Enum = Enum::kEntry0 | ... | Enum::kEntryN;
            let mut union_type: *mut TypeExpression = std::ptr::null_mut::<TypeExpression>();
            let mut entry_decls: vector_Declaration_ptr = vector_Declaration_ptr::new();
            let _entry_decls_2 = rt::guard(&raw mut entry_decls);
            for entry in
                rt::each(vector_EnumEntry::begin(&raw mut entries).__i_, vector_EnumEntry::end(&raw mut entries).__i_)
            {
                vector_Declaration_ptr::__Cr_push_back_T_208ff(
                    &raw mut entry_decls,
                    MakeNode_3caa(
                        (*entry).name,
                        abstract_type_flag::kNone,
                        __Cr_optional_15d95::<*mut TypeExpression>::value_or_const(
                            &raw const (*entry).type_,
                            __Cr_optional_15d95::<*mut TypeExpression>::__Cr_op_deref_67575(
                                &raw mut base_type_expression,
                            ),
                        ),
                        nullopt,
                    ) as *mut Declaration,
                );
                let entry_type: *mut BasicTypeExpression = {
                    rt::temp!(t_7, [basic_string<i8>; 1]);
                    rt::temp!(t_6, vector_string);
                    rt::temp!(t_9, vector_TypeExpression_ptr);
                    MakeNode_592d(
                        {
                            vector_string::__Cr_ctor_initializer_list_string_bb016(
                                t_6.p(),
                                initializer_list::<basic_string<i8>> {
                                    __begin_: {
                                        let a_8 = t_7.p() as *mut basic_string<i8>;
                                        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(a_8, name);
                                        t_7.live()
                                    } as *const basic_string<i8>,
                                    __size_: 1,
                                },
                            );
                            t_6.live()
                        },
                        (*entry).name,
                        {
                            *t_9.p() = vector_TypeExpression_ptr::new();
                            t_9.live()
                        },
                    )
                };
                if !union_type.is_null() {
                    union_type = MakeNode_ff7f(union_type, entry_type) as *mut TypeExpression;
                } else {
                    union_type = entry_type as *mut TypeExpression;
                }
            }
            {
                rt::temp!(t_10, basic_string<i8>);
                rt::temp!(t_11, vector_Declaration_ptr);
                vector_Declaration_ptr::__Cr_push_back_T_208ff(
                    &raw mut result,
                    MakeNode_f048(
                        {
                            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_10.p(), name);
                            t_10.live()
                        },
                        {
                            *t_11.p() = vector_Declaration_ptr::__Cr_new_T_8c437(&raw mut entry_decls);
                            t_11.live()
                        },
                    ) as *mut Declaration,
                );
            }
            vector_Declaration_ptr::__Cr_push_back_T_208ff(
                &raw mut result,
                MakeNode_cf98(name_identifier, union_type) as *mut Declaration,
            );
        }
    }
    // Build constexpr types.
    {
        // The constexpr entries inherit from an abstract enumeration type:
        //   type constexpr Enum extends constexpr Base;
        //   namespace Enum {
        //     type constexpr kEntry0 extends constexpr Enum;
        //     ...
        //     type constexpr kEntry1 extends constexpr Enum;
        //   }
        let constexpr_type_identifier: *mut Identifier = {
            rt::temp!(t_13, basic_string<i8>);
            rt::temp!(t_12, basic_string<i8>);
            MakeNode_Identifier_string({
                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                    t_12.p(),
                    {
                        <basic_string<i8>>::ctor_0(t_13.p(), *CONSTEXPR_TYPE_PREFIX.p(), rt::zeroed!(allocator<i8>));
                        t_13.live()
                    },
                    name,
                );
                t_12.live()
            })
        };
        let constexpr_type_expression: *mut TypeExpression = {
            rt::temp!(t_15, basic_string<i8>);
            rt::temp!(t_14, basic_string<i8>);
            MakeNode_809c(MakeNode_Identifier_string({
                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                    t_14.p(),
                    {
                        <basic_string<i8>>::ctor_0(t_15.p(), *CONSTEXPR_TYPE_PREFIX.p(), rt::zeroed!(allocator<i8>));
                        t_15.live()
                    },
                    name,
                );
                t_14.live()
            })) as *mut TypeExpression
        };
        let mut base_constexpr_type_expression: __Cr_optional_15d95<*mut TypeExpression> =
            __Cr_optional_15d95::<*mut TypeExpression>::__Cr_new_nullopt_t_f4201(nullopt);
        if base_type_expression.__Cr_to_bool_const_b2e93() {
            base_constexpr_type_expression =
                __Cr_optional_15d95::<*mut TypeExpression>::__Cr_new_T_389_124fd(rt::ok!(AddConstexpr(
                    *__Cr_optional_15d95::<*mut TypeExpression>::__Cr_op_deref_67575(&raw mut base_type_expression)
                )));
        }
        {
            rt::temp!(t_16, basic_string<i8>);
            vector_Declaration_ptr::__Cr_push_back_T_208ff(
                &raw mut result,
                MakeNode_f2ba(
                    constexpr_type_identifier,
                    abstract_type_flag::kConstexpr,
                    base_constexpr_type_expression,
                    {
                        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_16.p(), constexpr_generates);
                        t_16.live()
                    },
                ) as *mut Declaration,
            );
        }
        let mut type_expr: *mut TypeExpression = std::ptr::null_mut::<TypeExpression>();
        let mut fromconstexpr_identifier: *mut Identifier = std::ptr::null_mut::<Identifier>();
        let mut fromconstexpr_parameter_identifier: *mut Identifier = std::ptr::null_mut::<Identifier>();
        let mut fromconstexpr_body: *mut Statement = std::ptr::null_mut::<Statement>();
        if generate_nonconstexpr {
            {
                rt::temp!(t_18, vector_string);
                rt::temp!(t_17, basic_string<i8>);
                rt::temp!(t_19, vector_TypeExpression_ptr);
                type_expr = MakeNode_592d(
                    {
                        *t_18.p() = vector_string::new();
                        t_18.live()
                    },
                    MakeNode_Identifier_string({
                        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_17.p(), name);
                        t_17.live()
                    }),
                    {
                        *t_19.p() = vector_TypeExpression_ptr::new();
                        t_19.live()
                    },
                ) as *mut TypeExpression;
            }
            // return %RawDownCast<Enum>(%FromConstexpr<Base>(o)))
            fromconstexpr_identifier = MakeNode_Identifier_const_i8_ptr(c"FromConstexpr".as_ptr());
            fromconstexpr_parameter_identifier = MakeNode_Identifier_const_i8_ptr(c"o".as_ptr());
            {
                let mut t_24 = rt::room!([*mut TypeExpression; 1]);
                rt::temp!(t_20, vector_TypeExpression_ptr);
                let mut t_25 = rt::room!([*mut TypeExpression; 1]);
                rt::temp!(t_22, vector_TypeExpression_ptr);
                rt::temp!(t_26, vector_string);
                let mut t_27 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_23, __Cr_vector_Expression_ptr_8aae8);
                let mut t_28 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_21, __Cr_vector_Expression_ptr_8aae8);
                fromconstexpr_body = MakeNode_ReturnStatement_6a1c(MakeNode_0a28(
                    MakeNode_Identifier_const_i8_ptr(c"%RawDownCast".as_ptr()),
                    {
                        vector_TypeExpression_ptr::__Cr_ctor_T_65955(
                            t_20.p(),
                            initializer_list::<*mut TypeExpression> {
                                __begin_: {
                                    t_24 = [type_expr];
                                    &raw const t_24
                                } as *const *mut TypeExpression,
                                __size_: 1,
                            },
                        );
                        t_20.live()
                    },
                    {
                        __Cr_vector_Expression_ptr_8aae8::__Cr_ctor_T_65955(
                            t_21.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_28 = [MakeNode_0a28(
                                        MakeNode_Identifier_const_i8_ptr(c"%FromConstexpr".as_ptr()),
                                        {
                                            vector_TypeExpression_ptr::__Cr_ctor_T_65955(
                                                t_22.p(),
                                                initializer_list::<*mut TypeExpression> {
                                                    __begin_: {
                                                        t_25 = [*__Cr_optional_15d95::<*mut TypeExpression>::__Cr_op_deref_67575(&raw mut base_type_expression)];
                                                        &raw const t_25
                                                    }
                                                        as *const *mut TypeExpression,
                                                    __size_: 1,
                                                },
                                            );
                                            t_22.live()
                                        },
                                        {
                                            __Cr_vector_Expression_ptr_8aae8::__Cr_ctor_T_65955(
                                                t_23.p(),
                                                initializer_list::<*mut Expression> {
                                                    __begin_: {
                                                        t_27 = [MakeNode_f41a(
                                                            {
                                                                *t_26.p() = vector_string::new();
                                                                t_26.live()
                                                            },
                                                            fromconstexpr_parameter_identifier,
                                                        )
                                                            as *mut Expression];
                                                        &raw const t_27
                                                    }
                                                        as *const *mut Expression,
                                                    __size_: 1,
                                                },
                                            );
                                            t_23.live()
                                        },
                                    ) as *mut Expression];
                                    &raw const t_28
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_21.live()
                    },
                )) as *mut Statement;
            }
        }
        rt::local!(enum_description, EnumDescription);
        {
            rt::temp!(t_29, basic_string<i8>);
            rt::temp!(t_30, basic_string<i8>);
            rt::temp!(t_31, __Cr_vector_Entry_27391);
            EnumDescription::ctor_SourcePosition(
                enum_description,
                *ContextualVariable::<CurrentSourcePosition, SourcePosition>::base_Get_1eb56(),
                {
                    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_29.p(), name);
                    t_29.live()
                },
                {
                    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_30.p(), constexpr_generates);
                    t_30.live()
                },
                is_open,
                {
                    *t_31.p() = __Cr_vector_Entry_27391::new();
                    t_31.live()
                },
            );
        }
        let _enum_description = rt::guard(enum_description);
        let mut entry_decls: vector_Declaration_ptr = vector_Declaration_ptr::new();
        let _entry_decls_3 = rt::guard(&raw mut entry_decls);
        for entry in
            rt::each(vector_EnumEntry::begin(&raw mut entries).__i_, vector_EnumEntry::end(&raw mut entries).__i_)
        {
            rt::local!(entry_name, basic_string<i8>);
            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(entry_name, &raw const (*(*entry).name).value);
            let _entry_name = rt::guard(entry_name);
            let mut entry_constexpr_type = rt::room!(basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8(
                &raw mut entry_constexpr_type,
                *CONSTEXPR_TYPE_PREFIX.p(),
                entry_name,
            );
            let _entry_constexpr_type = rt::guard(&raw mut entry_constexpr_type);
            rt::local!(alias_entry, basic_string<i8>);
            <basic_string<i8>>::ctor(alias_entry);
            let _alias_entry = rt::guard(alias_entry);
            if optional_string::__Cr_to_bool_const_a5a8d(&raw const (*entry).alias_entry) {
                {
                    rt::temp!(t_33, basic_string<i8>);
                    rt::temp!(t_32, basic_string<i8>);
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(alias_entry, {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                            t_32.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                                    t_33.p(),
                                    constexpr_generates,
                                    c"::".as_ptr(),
                                );
                                t_33.live()
                            },
                            optional_string::__Cr_op_deref_const_09ebd(&raw const (*entry).alias_entry),
                        );
                        t_32.live()
                    });
                }
            }
            {
                rt::temp!(t_35, basic_string<i8>);
                rt::temp!(t_34, basic_string<i8>);
                __Cr_vector_Entry_27391::emplace_back_string_string_ref(
                    &raw mut (*enum_description).entries,
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                            t_34.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                                    t_35.p(),
                                    constexpr_generates,
                                    c"::".as_ptr(),
                                );
                                t_35.live()
                            },
                            entry_name,
                        );
                        t_34.live()
                    },
                    alias_entry,
                );
            }
            {
                rt::temp!(t_36, basic_string<i8>);
                rt::temp!(t_37, basic_string<i8>);
                vector_Declaration_ptr::__Cr_push_back_T_208ff(
                    &raw mut entry_decls,
                    MakeNode_2410(
                        MakeNode_Identifier_string({
                            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_36.p(), &raw const entry_constexpr_type);
                            t_36.live()
                        }),
                        abstract_type_flag::kConstexpr,
                        constexpr_type_expression,
                        {
                            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_37.p(), constexpr_generates);
                            t_37.live()
                        },
                    ) as *mut Declaration,
                );
            }
            let generate_typed_constant: bool = (*entry).type_.base.base.base.base.base.__Cr_has_value_const_bef97();
            if generate_typed_constant {
                // namespace Enum {
                //   const constexpr_constant_kEntry0: constexpr kEntry0 constexpr
                //       'Enum::kEntry0';
                //   const kEntry0 = %RawDownCast<T, Base>(
                //       FromConstexpr<Enum>(constexpr_constant_kEntry0));
                // }
                if !generate_nonconstexpr {
                    {
                        rt::temp!(t_38, MessageBuilder);
                        MessageBuilder::Position(
                            {
                                Error_i8_array_ref_80::<73>(
                                    t_38.p(),
                                    c"Enum constants with custom types require an enum with an extends clause.".as_ptr()
                                        as *const [i8; 73],
                                );
                                t_38.live()
                            },
                            (**__Cr_optional_15d95::<*mut TypeExpression>::__Cr_op_deref_const_d5249(
                                &raw const (*entry).type_,
                            ))
                            .base
                            .pos,
                        );
                    }
                }
                let constexpr_constant_name: *mut Identifier = {
                    rt::temp!(t_39, basic_string<i8>);
                    MakeNode_Identifier_string({
                        op_add_i8_char_traits_i8_allocator_i8(t_39.p(), c"constexpr constant ".as_ptr(), entry_name);
                        t_39.live()
                    })
                };
                {
                    rt::temp!(t_43, vector_string);
                    rt::temp!(t_40, basic_string<i8>);
                    rt::temp!(t_44, vector_TypeExpression_ptr);
                    rt::temp!(t_42, basic_string<i8>);
                    rt::temp!(t_41, basic_string<i8>);
                    vector_Declaration_ptr::__Cr_push_back_T_208ff(
                        &raw mut entry_decls,
                        MakeNode_2755(
                            constexpr_constant_name,
                            MakeNode_592d(
                                {
                                    *t_43.p() = vector_string::new();
                                    t_43.live()
                                },
                                MakeNode_Identifier_string({
                                    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
                                        t_40.p(),
                                        &raw const entry_constexpr_type,
                                    );
                                    t_40.live()
                                }),
                                {
                                    *t_44.p() = vector_TypeExpression_ptr::new();
                                    t_44.live()
                                },
                            ),
                            {
                                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                    t_41.p(),
                                    {
                                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                                            t_42.p(),
                                            constexpr_generates,
                                            c"::".as_ptr(),
                                        );
                                        t_42.live()
                                    },
                                    entry_name,
                                );
                                t_41.live()
                            },
                        ) as *mut Declaration,
                    );
                }
                {
                    let mut t_49 = rt::room!([*mut TypeExpression; 2]);
                    rt::temp!(t_45, vector_TypeExpression_ptr);
                    let mut t_50 = rt::room!([*mut TypeExpression; 1]);
                    rt::temp!(t_47, vector_TypeExpression_ptr);
                    rt::temp!(t_51, vector_string);
                    let mut t_52 = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_48, __Cr_vector_Expression_ptr_8aae8);
                    rt::temp!(t_53, __Cr_vector_Statement_ptr_8e4f4);
                    let mut t_54 = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_46, __Cr_vector_Expression_ptr_8aae8);
                    vector_Declaration_ptr::__Cr_push_back_T_208ff(
                        &raw mut entry_decls,
                        MakeNode_ConstDeclaration_37f7(
                            (*entry).name,
                            *__Cr_optional_15d95::<*mut TypeExpression>::__Cr_op_deref_const_d5249(
                                &raw const (*entry).type_,
                            ),
                            MakeNode_0a28(
                                MakeNode_Identifier_const_i8_ptr(c"%RawDownCast".as_ptr()),
                                {
                                    vector_TypeExpression_ptr::__Cr_ctor_T_65955(
                                        t_45.p(),
                                        initializer_list::<*mut TypeExpression> {
                                            __begin_: {
                                                t_49 = [*__Cr_optional_15d95::<*mut TypeExpression>::__Cr_op_deref_const_d5249(&raw const (*entry).type_), *__Cr_optional_15d95::<*mut TypeExpression>::__Cr_op_deref_67575(&raw mut base_type_expression)];
                                                &raw const t_49
                                            }
                                                as *const *mut TypeExpression,
                                            __size_: 2,
                                        },
                                    );
                                    t_45.live()
                                },
                                {
                                    __Cr_vector_Expression_ptr_8aae8::__Cr_ctor_T_65955(
                                        t_46.p(),
                                        initializer_list::<*mut Expression> {
                                            __begin_: {
                                                t_54 = [rt::ok!(MakeCall_Identifier_ptr(
                                                    MakeNode_Identifier_const_i8_ptr(c"FromConstexpr".as_ptr()),
                                                    {
                                                        vector_TypeExpression_ptr::__Cr_ctor_T_65955(
                                                            t_47.p(),
                                                            initializer_list::<*mut TypeExpression> {
                                                                __begin_: {
                                                                    t_50 = [type_expr];
                                                                    &raw const t_50
                                                                }
                                                                    as *const *mut TypeExpression,
                                                                __size_: 1,
                                                            },
                                                        );
                                                        t_47.live()
                                                    },
                                                    {
                                                        __Cr_vector_Expression_ptr_8aae8::__Cr_ctor_T_65955(
                                                            t_48.p(),
                                                            initializer_list::<*mut Expression> {
                                                                __begin_: {
                                                                    t_52 = [MakeNode_f41a(
                                                                        {
                                                                            *t_51.p() = vector_string::new();
                                                                            t_51.live()
                                                                        },
                                                                        constexpr_constant_name,
                                                                    )
                                                                        as *mut Expression];
                                                                    &raw const t_52
                                                                }
                                                                    as *const *mut Expression,
                                                                __size_: 1,
                                                            },
                                                        );
                                                        t_48.live()
                                                    },
                                                    {
                                                        *t_53.p() = __Cr_vector_Statement_ptr_8e4f4::new();
                                                        t_53.live()
                                                    }
                                                ))];
                                                &raw const t_54
                                            }
                                                as *const *mut Expression,
                                            __size_: 1,
                                        },
                                    );
                                    t_46.live()
                                },
                            ),
                        ) as *mut Declaration,
                    );
                }
            } else {
                // namespace Enum {
                //   const kEntry0: constexpr kEntry0 constexpr 'Enum::kEntry0';
                // }
                {
                    rt::temp!(t_58, vector_string);
                    rt::temp!(t_55, basic_string<i8>);
                    rt::temp!(t_59, vector_TypeExpression_ptr);
                    rt::temp!(t_57, basic_string<i8>);
                    rt::temp!(t_56, basic_string<i8>);
                    vector_Declaration_ptr::__Cr_push_back_T_208ff(
                        &raw mut entry_decls,
                        MakeNode_2755(
                            (*entry).name,
                            MakeNode_592d(
                                {
                                    *t_58.p() = vector_string::new();
                                    t_58.live()
                                },
                                MakeNode_Identifier_string({
                                    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
                                        t_55.p(),
                                        &raw const entry_constexpr_type,
                                    );
                                    t_55.live()
                                }),
                                {
                                    *t_59.p() = vector_TypeExpression_ptr::new();
                                    t_59.live()
                                },
                            ),
                            {
                                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                    t_56.p(),
                                    {
                                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                                            t_57.p(),
                                            constexpr_generates,
                                            c"::".as_ptr(),
                                        );
                                        t_57.live()
                                    },
                                    entry_name,
                                );
                                t_56.live()
                            },
                        ) as *mut Declaration,
                    );
                }
            }
            // FromConstexpr<Enum, Enum::constexpr kEntry0>(
            //   : Enum::constexpr kEntry0): Enum
            if generate_nonconstexpr {
                let entry_constexpr_type_expr: *mut TypeExpression = {
                    rt::temp!(t_61, [basic_string<i8>; 1]);
                    rt::temp!(t_60, vector_string);
                    rt::temp!(t_63, basic_string<i8>);
                    rt::temp!(t_64, vector_TypeExpression_ptr);
                    MakeNode_592d(
                        {
                            vector_string::__Cr_ctor_initializer_list_string_bb016(
                                t_60.p(),
                                initializer_list::<basic_string<i8>> {
                                    __begin_: {
                                        let a_62 = t_61.p() as *mut basic_string<i8>;
                                        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(a_62, name);
                                        t_61.live()
                                    } as *const basic_string<i8>,
                                    __size_: 1,
                                },
                            );
                            t_60.live()
                        },
                        MakeNode_Identifier_string({
                            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_63.p(), &raw const entry_constexpr_type);
                            t_63.live()
                        }),
                        {
                            *t_64.p() = vector_TypeExpression_ptr::new();
                            t_64.live()
                        },
                    ) as *mut TypeExpression
                };
                rt::local!(parameters, ParameterList);
                ParameterList::ctor(parameters);
                let _parameters = rt::guard(parameters);
                __Cr_vector_Identifier_ptr_91199::__Cr_push_back_T_dbd19(
                    &raw mut (*parameters).names,
                    fromconstexpr_parameter_identifier,
                );
                vector_TypeExpression_ptr::__Cr_push_back_T_dbd19(
                    &raw mut (*parameters).types,
                    entry_constexpr_type_expr,
                );
                {
                    let mut t_67 = rt::room!([*mut TypeExpression; 2]);
                    rt::temp!(t_65, vector_TypeExpression_ptr);
                    rt::temp!(t_66, ParameterList);
                    rt::temp!(t_68, LabelAndTypesVector);
                    vector_Declaration_ptr::__Cr_push_back_T_208ff(
                        &raw mut result,
                        MakeNode_c382(
                            false,
                            fromconstexpr_identifier,
                            {
                                vector_TypeExpression_ptr::__Cr_ctor_T_65955(
                                    t_65.p(),
                                    initializer_list::<*mut TypeExpression> {
                                        __begin_: {
                                            t_67 = [type_expr, entry_constexpr_type_expr];
                                            &raw const t_67
                                        }
                                            as *const *mut TypeExpression,
                                        __size_: 2,
                                    },
                                );
                                t_65.live()
                            },
                            {
                                ParameterList::torque_ctor_ParameterList_ref_52ac9(t_66.p(), parameters);
                                t_66.live()
                            },
                            type_expr,
                            {
                                *t_68.p() = LabelAndTypesVector::new();
                                t_68.live()
                            },
                            fromconstexpr_body,
                        ) as *mut Declaration,
                    );
                }
            }
        }
        {
            rt::temp!(t_69, basic_string<i8>);
            rt::temp!(t_70, vector_Declaration_ptr);
            vector_Declaration_ptr::__Cr_push_back_T_208ff(
                &raw mut result,
                MakeNode_f048(
                    {
                        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_69.p(), name);
                        t_69.live()
                    },
                    {
                        *t_70.p() = vector_Declaration_ptr::__Cr_new_T_8c437(&raw mut entry_decls);
                        t_70.live()
                    },
                ) as *mut Declaration,
            );
        }
        {
            rt::temp!(t_71, EnumDescription);
            Ast::AddEnumDescription(ContextualVariable::<CurrentAst, Ast>::base_Get_55196(), {
                EnumDescription::ctor(t_71.p(), enum_description);
                t_71.live()
            });
        }
    }
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_vector_Declaration_ptr(
                &mut rt::scoped(vector_Declaration_ptr::__Cr_new_T_8c437(&raw mut result)).0,
            ))
            .0,
        )
    };
}

pub unsafe fn MakeTypeswitchStatement(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let expression: *mut Expression = ParseResultIterator::NextAs_Expression_ptr(child_results);
    let mut cases = rt::room!(vector_TypeswitchCase);
    ParseResultIterator::NextAs_vector_TypeswitchCase(&raw mut cases, child_results);
    let _cases = rt::guard(&raw mut cases);
    rt::local!(matched_input_current_source_position, ContextualVariable_Scope<CurrentSourcePosition, SourcePosition>);
    ContextualVariable_Scope::<CurrentSourcePosition, SourcePosition>::ctor_SourcePosition_ref_SourcePosition_ref_39(
        matched_input_current_source_position,
        &raw const (*ParseResultIterator::matched_input(child_results)).pos,
    );
    let _matched_input_current_source_position = rt::guard(matched_input_current_source_position);
    // typeswitch (expression) case (x1 : T1) {
    //   ...b1
    // } case (x2 : T2) {
    //   ...b2
    // } case (x3 : T3) {
    //   ...b3
    // }
    //
    // desugars to
    //
    // {
    //   const _value = expression;
    //   try {
    //     const x1 : T1 = cast<T1>(_value) otherwise _NextCase;
    //     ...b1
    //   } label _NextCase {
    //     try {
    //       const x2 : T2 = cast<T2>(%assume_impossible<T1>(_value));
    //       ...b2
    //     } label _NextCase {
    //       const x3 : T3 = %assume_impossible<T1|T2>(_value);
    //       ...b3
    //     }
    //   }
    // }

    let mut current_block: *mut BlockStatement = MakeNode_BlockStatement();
    let result = current_block as *mut Statement;
    {
        rt::local!(current_source_position, ContextualVariable_Scope<CurrentSourcePosition, SourcePosition>);
        ContextualVariable_Scope::<CurrentSourcePosition, SourcePosition>::ctor_SourcePosition_ref_39(
            current_source_position,
            &raw mut (*expression).base.pos,
        );
        let _current_source_position = rt::guard(current_source_position);
        __Cr_vector_Statement_ptr_8e4f4::__Cr_push_back_T_208ff(
            &raw mut (*current_block).statements,
            MakeNode_805d(true, MakeNode_Identifier_const_i8_ptr(c"__value".as_ptr()), nullopt, expression)
                as *mut Statement,
        );
    }
    let mut accumulated_types = std::ptr::null_mut::<TypeExpression>();
    let mut i: usize = 0;
    while i < vector_TypeswitchCase::size(&raw const cases) {
        {
            rt::local!(current_source_position, ContextualVariable_Scope<CurrentSourcePosition, SourcePosition>);
            ContextualVariable_Scope::<CurrentSourcePosition, SourcePosition>::ctor_SourcePosition_ref_39(
                current_source_position,
                &raw mut (*vector_TypeswitchCase::op_index(&raw mut cases, i)).pos,
            );
            let _current_source_position_2 = rt::guard(current_source_position);
            let mut value = MakeNode_810f(MakeNode_Identifier_const_i8_ptr(c"__value".as_ptr())) as *mut Expression;
            if i >= 1 {
                value = MakeNode_0096(accumulated_types, value) as *mut Expression;
            }
            let case_block: *mut BlockStatement = if i < vector_TypeswitchCase::size(&raw const cases).wrapping_sub(1) {
                {
                    let mut t_4 = rt::room!([*mut TypeExpression; 1]);
                    rt::temp!(t_1, vector_TypeExpression_ptr);
                    let mut t_5 = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_2, __Cr_vector_Expression_ptr_8aae8);
                    let mut t_6 = rt::room!([*mut Statement; 1]);
                    rt::temp!(t_3, __Cr_vector_Statement_ptr_8e4f4);
                    value = rt::ok!(MakeCall_Identifier_ptr(
                        MakeNode_Identifier_const_i8_ptr(c"Cast".as_ptr()),
                        {
                            vector_TypeExpression_ptr::__Cr_ctor_T_65955(
                                t_1.p(),
                                initializer_list::<*mut TypeExpression> {
                                    __begin_: {
                                        t_4 = [(*vector_TypeswitchCase::op_index(&raw mut cases, i)).type_];
                                        &raw const t_4
                                    } as *const *mut TypeExpression,
                                    __size_: 1,
                                },
                            );
                            t_1.live()
                        },
                        {
                            __Cr_vector_Expression_ptr_8aae8::__Cr_ctor_T_65955(
                                t_2.p(),
                                initializer_list::<*mut Expression> {
                                    __begin_: {
                                        t_5 = [value];
                                        &raw const t_5
                                    } as *const *mut Expression,
                                    __size_: 1,
                                },
                            );
                            t_2.live()
                        },
                        {
                            __Cr_vector_Statement_ptr_8e4f4::__Cr_ctor_T_65955(
                                t_3.p(),
                                initializer_list::<*mut Statement> {
                                    __begin_: {
                                        t_6 = [MakeNode::<IdentifierExpression>(MakeNode_810f(
                                            MakeNode_Identifier_const_i8_ptr(*kNextCaseLabelName.p()),
                                        )) as *mut Statement];
                                        &raw const t_6
                                    } as *const *mut Statement,
                                    __size_: 1,
                                },
                            );
                            t_3.live()
                        }
                    ));
                }
                MakeNode_BlockStatement()
            } else {
                current_block
            };
            let mut name: *mut Identifier =
                if (*vector_TypeswitchCase::op_index(&raw mut cases, i)).name.__Cr_to_bool_const_b2e93() {
                    *__Cr_optional_15d95::<*mut Identifier>::__Cr_op_deref_67575(
                        &raw mut (*vector_TypeswitchCase::op_index(&raw mut cases, i)).name,
                    )
                } else {
                    MakeNode_Identifier_const_i8_ptr(c"__case_value".as_ptr())
                };
            if (*vector_TypeswitchCase::op_index(&raw mut cases, i)).name.__Cr_to_bool_const_b2e93() {
                name = *__Cr_optional_15d95::<*mut Identifier>::__Cr_op_deref_67575(
                    &raw mut (*vector_TypeswitchCase::op_index(&raw mut cases, i)).name,
                );
            }
            __Cr_vector_Statement_ptr_8e4f4::__Cr_push_back_T_208ff(
                &raw mut (*case_block).statements,
                MakeNode_94b2(true, name, (*vector_TypeswitchCase::op_index(&raw mut cases, i)).type_, value)
                    as *mut Statement,
            );
            __Cr_vector_Statement_ptr_8e4f4::__Cr_push_back_T_dbd19(
                &raw mut (*case_block).statements,
                (*vector_TypeswitchCase::op_index(&raw mut cases, i)).block,
            );
            if i < vector_TypeswitchCase::size(&raw const cases).wrapping_sub(1) {
                let next_block: *mut BlockStatement = MakeNode_BlockStatement();
                {
                    rt::temp!(t_7, ParameterList);
                    __Cr_vector_Statement_ptr_8e4f4::__Cr_push_back_T_208ff(
                        &raw mut (*current_block).statements,
                        MakeNode::<TryLabelExpression>(MakeNode_7a17(
                            MakeNode_8304(case_block),
                            MakeNode_TryHandler_d45b(
                                try_handler_handler_kind::kLabel,
                                MakeNode_Identifier_const_i8_ptr(*kNextCaseLabelName.p()),
                                {
                                    ParameterList::Empty(t_7.p());
                                    t_7.live()
                                },
                                next_block,
                            ),
                        )) as *mut Statement,
                    );
                }
                current_block = next_block;
            }
            accumulated_types = if i > 0 {
                MakeNode_238a(accumulated_types, (*vector_TypeswitchCase::op_index(&raw mut cases, i)).type_)
                    as *mut TypeExpression
            } else {
                (*vector_TypeswitchCase::op_index(&raw mut cases, i)).type_
            };
        }
        i = i.wrapping_add(1);
    }
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_Statement_ptr(result)).0,
        )
    };
}

pub unsafe fn MakeTypeswitchCase(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let name: __Cr_optional_15d95<*mut Identifier> = ParseResultIterator::NextAs_optional_Identifier_ptr(child_results);
    let type_: *mut TypeExpression = ParseResultIterator::NextAs_TypeExpression_ptr(child_results);
    let block: *mut Statement = ParseResultIterator::NextAs_Statement_ptr(child_results);
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_TypeswitchCase(TypeswitchCase {
                pos: (*ParseResultIterator::matched_input(child_results)).pos,
                name,
                type_,
                block,
            }))
            .0,
        )
    };
}

pub unsafe fn MakeWhileStatement(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let condition: *mut Expression = ParseResultIterator::NextAs_Expression_ptr(child_results);
    let body: *mut Statement = ParseResultIterator::NextAs_Statement_ptr(child_results);
    let result = MakeNode_WhileStatement_ef41(condition, body) as *mut Statement;
    CheckNotDeferredStatement(result);
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_Statement_ptr(result)).0,
        )
    };
}

pub unsafe fn MakeReturnStatement(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let value: __Cr_optional_15d95<*mut Expression> =
        ParseResultIterator::NextAs_optional_Expression_ptr(child_results);
    let result = MakeNode_ReturnStatement_1cd6(value) as *mut Statement;
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_Statement_ptr(result)).0,
        )
    };
}

pub unsafe fn MakeTailCallStatement(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let value: *mut Expression = ParseResultIterator::NextAs_Expression_ptr(child_results);
    let result = MakeNode_9cde(CallExpression::cast(value as *mut AstNode)) as *mut Statement;
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_Statement_ptr(result)).0,
        )
    };
}

pub unsafe fn MakeVarDeclarationStatement(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let kind: *mut Identifier = ParseResultIterator::NextAs_Identifier_ptr(child_results);
    let const_qualified: bool = op_eq_i8_char_traits_i8_allocator_i8(&raw const (*kind).value, c"const".as_ptr());
    let name: *mut Identifier = ParseResultIterator::NextAs_Identifier_ptr(child_results);
    if !IsLowerCamelCase(<basic_string<i8>>::to_string_view(&raw const (*name).value)) {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            NamingConventionError(
                {
                    <basic_string<i8>>::ctor_0(t_1.p(), c"Variable".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                name,
                {
                    <basic_string<i8>>::ctor_0(t_2.p(), c"lowerCamelCase".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
            );
        }
    }
    let type_: __Cr_optional_15d95<*mut TypeExpression> =
        ParseResultIterator::NextAs_optional_TypeExpression_ptr(child_results);
    let mut initializer: __Cr_optional_15d95<*mut Expression> =
        __Cr_optional_15d95::<*mut Expression>::__Cr_new_192e9();
    if ParseResultIterator::HasNext(child_results) {
        initializer = __Cr_optional_15d95::<*mut Expression>::__Cr_new_T_389_124fd(
            ParseResultIterator::NextAs_Expression_ptr(child_results),
        );
    }
    if !initializer.__Cr_to_bool_const_b2e93() && !type_.__Cr_to_bool_const_b2e93() {
        {
            ReportError::<31>(c"Declaration is missing a type.".as_ptr() as *const [i8; 31]);
            return rt::nothing();
        };
    }
    let result = MakeNode_1a4f(const_qualified, name, type_, initializer) as *mut Statement;
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_Statement_ptr(result)).0,
        )
    };
}

pub unsafe fn MakeBreakStatement(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let result = MakeNode_BreakStatement() as *mut Statement;
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_Statement_ptr(result)).0,
        )
    };
}

pub unsafe fn MakeContinueStatement(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let result = MakeNode_ContinueStatement() as *mut Statement;
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_Statement_ptr(result)).0,
        )
    };
}

pub unsafe fn MakeGotoStatement(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let label: *mut Identifier = ParseResultIterator::NextAs_Identifier_ptr(child_results);
    let mut arguments = rt::room!(__Cr_vector_Expression_ptr_8aae8);
    ParseResultIterator::NextAs_vector_Expression_ptr(&raw mut arguments, child_results);
    let _arguments = rt::guard(&raw mut arguments);
    let result = MakeNode_GotoStatement_d842(
        label,
        &mut rt::scoped(__Cr_vector_Expression_ptr_8aae8::__Cr_new_T_8c437(&raw mut arguments)).0,
    ) as *mut Statement;
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_Statement_ptr(result)).0,
        )
    };
}

pub unsafe fn MakeBlockStatement(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let deferred: bool = ParseResultIterator::NextAs_bool(child_results);
    let mut statements = rt::room!(__Cr_vector_Statement_ptr_8e4f4);
    ParseResultIterator::NextAs_vector_Statement_ptr(&raw mut statements, child_results);
    let _statements = rt::guard(&raw mut statements);
    for statement in rt::values(
        __Cr_vector_Statement_ptr_8e4f4::begin(&raw mut statements).__i_,
        __Cr_vector_Statement_ptr_8e4f4::end(&raw mut statements).__i_,
    ) {
        CheckNotDeferredStatement(statement);
    }
    let result = MakeNode_BlockStatement_06aa(
        deferred,
        &mut rt::scoped(__Cr_vector_Statement_ptr_8e4f4::__Cr_new_T_8c437(&raw mut statements)).0,
    ) as *mut Statement;
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_Statement_ptr(result)).0,
        )
    };
}

pub unsafe fn MakeTryLabelExpression(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let try_block: *mut Statement = ParseResultIterator::NextAs_Statement_ptr(child_results);
    CheckNotDeferredStatement(try_block);
    let mut result = try_block;
    let mut handlers = rt::room!(vector_TryHandler_ptr);
    ParseResultIterator::NextAs_vector_TryHandler_ptr(&raw mut handlers, child_results);
    let _handlers = rt::guard(&raw mut handlers);
    if vector_TryHandler_ptr::empty(&raw const handlers) {
        {
            rt::temp!(t_1, MessageBuilder);
            Error_i8_array_ref_80::<52>(
                t_1.p(),
                c"Try blocks without catch or label don't make sense.".as_ptr() as *const [i8; 52],
            );
            t_1.live();
        }
    }
    let mut i: usize = 0;
    while i < vector_TryHandler_ptr::size(&raw const handlers) {
        if i != 0
            && (**vector_TryHandler_ptr::op_index(&raw mut handlers, i)).handler_kind
                == try_handler_handler_kind::kCatch
        {
            {
                rt::temp!(t_2, MessageBuilder);
                MessageBuilder::Position(
                    {
                        Error_i8_array_ref_80::<153>(t_2.p(), c"A catch handler always has to be first, before any label handler, to avoid ambiguity about whether it catches exceptions from preceding handlers or not.".as_ptr() as *const [i8; 153]);
                        t_2.live()
                    },
                    (**vector_TryHandler_ptr::op_index(&raw mut handlers, i)).base.pos,
                );
            }
        }
        result = MakeNode::<TryLabelExpression>(MakeNode_7a17(
            MakeNode_b79f(result),
            *vector_TryHandler_ptr::op_index(&raw mut handlers, i),
        )) as *mut Statement;
        i = i.wrapping_add(1);
    }
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_Statement_ptr(result)).0,
        )
    };
}

pub unsafe fn MakeForLoopStatement(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let var_decl: __Cr_optional_15d95<*mut Statement> =
        ParseResultIterator::NextAs_optional_Statement_ptr(child_results);
    let test: __Cr_optional_15d95<*mut Expression> = ParseResultIterator::NextAs_optional_Expression_ptr(child_results);
    let mut action: __Cr_optional_15d95<*mut Expression> =
        ParseResultIterator::NextAs_optional_Expression_ptr(child_results);
    let mut action_stmt: __Cr_optional_15d95<*mut Statement> = __Cr_optional_15d95::<*mut Statement>::__Cr_new_192e9();
    if action.__Cr_to_bool_const_b2e93() {
        __Cr_optional_15d95::<*mut Statement>::__Cr_op_assign_T_444_d9cbf::<ExpressionStatement>(
            &raw mut action_stmt,
            MakeNode_09e3(*__Cr_optional_15d95::<*mut Expression>::__Cr_op_deref_67575(&raw mut action)),
        );
    }
    let body: *mut Statement = ParseResultIterator::NextAs_Statement_ptr(child_results);
    CheckNotDeferredStatement(body);
    let result = MakeNode_ForLoopStatement_47a2(var_decl, test, action_stmt, body) as *mut Statement;
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_Statement_ptr(result)).0,
        )
    };
}

pub unsafe fn MakeLabelBlock(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let label: *mut Identifier = ParseResultIterator::NextAs_Identifier_ptr(child_results);
    if !IsUpperCamelCase(<basic_string<i8>>::to_string_view(&raw const (*label).value)) {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            NamingConventionError(
                {
                    <basic_string<i8>>::ctor_0(t_1.p(), c"Label".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                label,
                {
                    <basic_string<i8>>::ctor_0(t_2.p(), c"UpperCamelCase".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
            );
        }
    }
    let mut parameters = rt::room!(ParameterList);
    ParseResultIterator::NextAs_ParameterList(&raw mut parameters, child_results);
    let _parameters = rt::guard(&raw mut parameters);
    let body: *mut Statement = ParseResultIterator::NextAs_Statement_ptr(child_results);
    let result: *mut TryHandler = {
        rt::temp!(t_3, ParameterList);
        MakeNode_TryHandler_8a4b(
            try_handler_handler_kind::kLabel,
            label,
            {
                ParameterList::torque_ctor_ParameterList_ref_52ac9(t_3.p(), &raw mut parameters);
                t_3.live()
            },
            body,
        )
    };
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_TryHandler_ptr(result)).0,
        )
    };
}

pub unsafe fn MakeCatchBlock(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let mut parameter_names = rt::room!(vector_string);
    ParseResultIterator::NextAs_vector_string(&raw mut parameter_names, child_results);
    let _parameter_names = rt::guard(&raw mut parameter_names);
    let body: *mut Statement = ParseResultIterator::NextAs_Statement_ptr(child_results);
    for variable in
        rt::each(vector_string::begin(&raw mut parameter_names).__i_, vector_string::end(&raw mut parameter_names).__i_)
    {
        if !IsLowerCamelCase(<basic_string<i8>>::to_string_view(variable)) {
            {
                rt::temp!(t_1, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                NamingConventionError_string_ref(
                    {
                        <basic_string<i8>>::ctor_0(t_1.p(), c"Exception".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_1.live()
                    },
                    variable,
                    {
                        <basic_string<i8>>::ctor_0(t_2.p(), c"lowerCamelCase".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                    *ContextualVariable::<CurrentSourcePosition, SourcePosition>::base_Get_1eb56(),
                );
            }
        }
    }
    if vector_string::size(&raw const parameter_names) != 2 {
        {
            ReportError::<131>(c"A catch clause needs to have exactly two parameters: The exception and the message. How about: \"catch (exception, message) { ...\".".as_ptr() as *const [i8; 131]);
            return rt::nothing();
        };
    }
    rt::local!(parameters, ParameterList);
    ParameterList::ctor(parameters);
    let _parameters = rt::guard(parameters);
    {
        rt::temp!(t_3, basic_string<i8>);
        __Cr_vector_Identifier_ptr_91199::__Cr_push_back_T_208ff(
            &raw mut (*parameters).names,
            MakeNode_Identifier_string({
                <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
                    t_3.p(),
                    vector_string::op_index(&raw mut parameter_names, 0),
                );
                t_3.live()
            }),
        );
    }
    vector_TypeExpression_ptr::__Cr_push_back_T_208ff(
        &raw mut (*parameters).types,
        MakeNode_592d(
            &mut rt::scoped(vector_string::new()).0,
            MakeNode_Identifier_const_i8_ptr(c"JSAny".as_ptr()),
            &mut rt::scoped(vector_TypeExpression_ptr::new()).0,
        ) as *mut TypeExpression,
    );
    {
        rt::temp!(t_4, basic_string<i8>);
        __Cr_vector_Identifier_ptr_91199::__Cr_push_back_T_208ff(
            &raw mut (*parameters).names,
            MakeNode_Identifier_string({
                <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
                    t_4.p(),
                    vector_string::op_index(&raw mut parameter_names, 1),
                );
                t_4.live()
            }),
        );
    }
    vector_TypeExpression_ptr::__Cr_push_back_T_208ff(
        &raw mut (*parameters).types,
        MakeNode_d533(
            MakeNode_592d(
                &mut rt::scoped(vector_string::new()).0,
                MakeNode_Identifier_const_i8_ptr(c"JSMessageObject".as_ptr()),
                &mut rt::scoped(vector_TypeExpression_ptr::new()).0,
            ),
            MakeNode_592d(
                &mut rt::scoped(vector_string::new()).0,
                MakeNode_Identifier_const_i8_ptr(c"TheHole".as_ptr()),
                &mut rt::scoped(vector_TypeExpression_ptr::new()).0,
            ),
        ) as *mut TypeExpression,
    );
    (*parameters).has_varargs = false;
    let result: *mut TryHandler = {
        rt::temp!(t_5, ParameterList);
        MakeNode_TryHandler_8a4b(
            try_handler_handler_kind::kCatch,
            MakeNode_Identifier_const_i8_ptr(*kCatchLabelName.p()),
            {
                ParameterList::torque_ctor_ParameterList_ref_52ac9(t_5.p(), parameters);
                t_5.live()
            },
            body,
        )
    };
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_TryHandler_ptr(result)).0,
        )
    };
}

pub unsafe fn MakeExpressionWithSource(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let e: *mut Expression = ParseResultIterator::NextAs_Expression_ptr(child_results);
    *ret = {
        rt::temp!(t_1, ExpressionWithSource);
        rt::temp!(t_3, ParseResult);
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref({
            *t_3.p() = ParseResult::new_ExpressionWithSource({
                let v_2 = t_1.p();
                (*v_2).expression = e;
                MatchedInput::ToString(&raw mut (*v_2).source, ParseResultIterator::matched_input(child_results));
                t_1.live()
            });
            t_3.live()
        })
    };
}

pub unsafe fn MakeIdentifier(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let mut name = rt::room!(basic_string<i8>);
    ParseResultIterator::NextAs_string(&raw mut name, child_results);
    let _name = rt::guard(&raw mut name);
    let result: *mut Identifier = {
        rt::temp!(t_1, basic_string<i8>);
        MakeNode_Identifier_string({
            <basic_string<i8>>::__Cr_ctor_string_ref_c350e(t_1.p(), &raw mut name);
            t_1.live()
        })
    };
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_Identifier_ptr(result)).0,
        )
    };
}

pub unsafe fn MakeIdentifierFromMatchedInput(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    *ret = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, ParseResult);
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref({
            *t_2.p() = ParseResult::new_Identifier_ptr(MakeNode_Identifier_string({
                MatchedInput::ToString(t_1.p(), ParseResultIterator::matched_input(child_results));
                t_1.live()
            }));
            t_2.live()
        })
    };
}

pub unsafe fn MakeRightShiftIdentifier(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let mut str_ = rt::room!(basic_string<i8>);
    MatchedInput::ToString(&raw mut str_, ParseResultIterator::matched_input(child_results));
    let _str = rt::guard(&raw mut str_);
    for character in rt::values(
        <basic_string<i8>>::__Cr_begin_97e26(&raw mut str_).__i_,
        <basic_string<i8>>::end(&raw mut str_).__i_,
    ) {
        if character as u8 != b'>' {
            {
                ReportError::<53>(c"right-shift operators may not contain any whitespace".as_ptr() as *const [i8; 53]);
                return rt::nothing();
            };
        }
    }
    *ret = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, ParseResult);
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref({
            *t_2.p() = ParseResult::new_Identifier_ptr(MakeNode_Identifier_string({
                <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_1.p(), &raw const str_);
                t_1.live()
            }));
            t_2.live()
        })
    };
}

pub unsafe fn MakeNamespaceQualification(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let global_namespace: bool = ParseResultIterator::NextAs_bool(child_results);
    let mut namespace_qualification = rt::room!(vector_string);
    ParseResultIterator::NextAs_vector_string(&raw mut namespace_qualification, child_results);
    let _namespace_qualification = rt::guard(&raw mut namespace_qualification);
    if global_namespace {
        {
            rt::temp!(t_1, basic_string<i8>);
            vector_string::__Cr_insert___wrap_iter_const_string_ptr_string_ref_4acb0(
                &raw mut namespace_qualification,
                __wrap_iter::<*const basic_string<i8>>::new_T_56(vector_string::begin(
                    &raw mut namespace_qualification,
                )),
                {
                    <basic_string<i8>>::ctor_0(t_1.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
            );
        }
    }
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_vector_string(
                &mut rt::scoped(vector_string::__Cr_new_T_8c437(&raw mut namespace_qualification)).0,
            ))
            .0,
        )
    };
}

pub unsafe fn MakeIdentifierExpression(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let mut namespace_qualification = rt::room!(vector_string);
    ParseResultIterator::NextAs_vector_string(&raw mut namespace_qualification, child_results);
    let _namespace_qualification = rt::guard(&raw mut namespace_qualification);
    let name: *mut Identifier = ParseResultIterator::NextAs_Identifier_ptr(child_results);
    let mut generic_arguments = rt::room!(vector_TypeExpression_ptr);
    ParseResultIterator::NextAs_vector_TypeExpression_ptr(&raw mut generic_arguments, child_results);
    let _generic_arguments = rt::guard(&raw mut generic_arguments);
    let result = MakeNode_d077(
        &mut rt::scoped(vector_string::__Cr_new_T_8c437(&raw mut namespace_qualification)).0,
        name,
        &mut rt::scoped(vector_TypeExpression_ptr::__Cr_new_T_8c437(&raw mut generic_arguments)).0,
    ) as *mut Expression;
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_Expression_ptr(result)).0,
        )
    };
}

pub unsafe fn MakeFieldAccessExpression(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let object: *mut Expression = ParseResultIterator::NextAs_Expression_ptr(child_results);
    let field: *mut Identifier = ParseResultIterator::NextAs_Identifier_ptr(child_results);
    let result = MakeNode_8cf2(object, field) as *mut Expression;
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_Expression_ptr(result)).0,
        )
    };
}

pub unsafe fn MakeReferenceFieldAccessExpression(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let object: *mut Expression = ParseResultIterator::NextAs_Expression_ptr(child_results);
    let field: *mut Identifier = ParseResultIterator::NextAs_Identifier_ptr(child_results);
    // `a->b` is equivalent to `(*a).b`.
    let deref = MakeNode_5989(object) as *mut Expression;
    let result = MakeNode_8cf2(deref, field) as *mut Expression;
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_Expression_ptr(result)).0,
        )
    };
}

pub unsafe fn MakeElementAccessExpression(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let object: *mut Expression = ParseResultIterator::NextAs_Expression_ptr(child_results);
    let field: *mut Expression = ParseResultIterator::NextAs_Expression_ptr(child_results);
    let result = MakeNode_e01d(object, field) as *mut Expression;
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_Expression_ptr(result)).0,
        )
    };
}

pub unsafe fn MakeDereferenceExpression(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let reference: *mut Expression = ParseResultIterator::NextAs_Expression_ptr(child_results);
    let result = MakeNode_5989(reference) as *mut Expression;
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_Expression_ptr(result)).0,
        )
    };
}

pub unsafe fn MakeStructExpression(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let type_: *mut TypeExpression = ParseResultIterator::NextAs_TypeExpression_ptr(child_results);
    let mut initializers = rt::room!(vector_NameAndExpression);
    ParseResultIterator::NextAs_vector_NameAndExpression(&raw mut initializers, child_results);
    let _initializers = rt::guard(&raw mut initializers);
    let result = MakeNode_StructExpression_c88f(
        type_,
        &mut rt::scoped(vector_NameAndExpression::__Cr_new_T_8c437(&raw mut initializers)).0,
    ) as *mut Expression;
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_Expression_ptr(result)).0,
        )
    };
}

pub unsafe fn MakeAssignmentExpression(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let location: *mut Expression = ParseResultIterator::NextAs_Expression_ptr(child_results);
    let mut op = rt::room!(optional_string);
    ParseResultIterator::NextAs_optional_string(&raw mut op, child_results);
    let _op = rt::guard(&raw mut op);
    let value: *mut Expression = ParseResultIterator::NextAs_Expression_ptr(child_results);
    let result: *mut Expression = {
        rt::temp!(t_1, optional_string);
        MakeNode_7ce7(
            location,
            {
                optional_string::__Cr_ctor_optional_string_ref_aba3b(t_1.p(), &raw mut op);
                t_1.live()
            },
            value,
        ) as *mut Expression
    };
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_Expression_ptr(result)).0,
        )
    };
}

pub unsafe fn MakeFloatingPointLiteralExpression(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let value: f64 = ParseResultIterator::NextAs_f64(child_results);
    let result = MakeNode_bcf1(value) as *mut Expression;
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_Expression_ptr(result)).0,
        )
    };
}

pub unsafe fn MakeIntegerLiteralExpression(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let value: IntegerLiteral = ParseResultIterator::NextAs_IntegerLiteral(child_results);
    let result = MakeNode_f263(value) as *mut Expression;
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_Expression_ptr(result)).0,
        )
    };
}

pub unsafe fn MakeStringLiteralExpression(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let mut literal = rt::room!(basic_string<i8>);
    ParseResultIterator::NextAs_string(&raw mut literal, child_results);
    let _literal = rt::guard(&raw mut literal);
    let result: *mut Expression = {
        rt::temp!(t_1, basic_string<i8>);
        MakeNode_StringLiteralExpression_string({
            <basic_string<i8>>::__Cr_ctor_string_ref_c350e(t_1.p(), &raw mut literal);
            t_1.live()
        }) as *mut Expression
    };
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_Expression_ptr(result)).0,
        )
    };
}

pub unsafe fn MakeIncrementDecrementExpressionPostfix(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let location: *mut Expression = ParseResultIterator::NextAs_Expression_ptr(child_results);
    let op: IncrementDecrementOperator = ParseResultIterator::NextAs_IncrementDecrementOperator(child_results);
    let result = MakeNode_8645(location, op, true) as *mut Expression;
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_Expression_ptr(result)).0,
        )
    };
}

pub unsafe fn MakeIncrementDecrementExpressionPrefix(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let op: IncrementDecrementOperator = ParseResultIterator::NextAs_IncrementDecrementOperator(child_results);
    let location: *mut Expression = ParseResultIterator::NextAs_Expression_ptr(child_results);
    let result = MakeNode_8645(location, op, false) as *mut Expression;
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_Expression_ptr(result)).0,
        )
    };
}

pub unsafe fn MakeLogicalOrExpression(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let left: *mut Expression = ParseResultIterator::NextAs_Expression_ptr(child_results);
    let right: *mut Expression = ParseResultIterator::NextAs_Expression_ptr(child_results);
    let result = MakeNode_1fed(left, right) as *mut Expression;
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_Expression_ptr(result)).0,
        )
    };
}

pub unsafe fn MakeLogicalAndExpression(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let left: *mut Expression = ParseResultIterator::NextAs_Expression_ptr(child_results);
    let right: *mut Expression = ParseResultIterator::NextAs_Expression_ptr(child_results);
    let result = MakeNode_4c21(left, right) as *mut Expression;
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_Expression_ptr(result)).0,
        )
    };
}

pub unsafe fn MakeConditionalExpression(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let condition: *mut Expression = ParseResultIterator::NextAs_Expression_ptr(child_results);
    let if_true: *mut Expression = ParseResultIterator::NextAs_Expression_ptr(child_results);
    let if_false: *mut Expression = ParseResultIterator::NextAs_Expression_ptr(child_results);
    let result = MakeNode_30de(condition, if_true, if_false) as *mut Expression;
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_Expression_ptr(result)).0,
        )
    };
}

pub unsafe fn MakeLabelAndTypes(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let name: *mut Identifier = ParseResultIterator::NextAs_Identifier_ptr(child_results);
    if !IsUpperCamelCase(<basic_string<i8>>::to_string_view(&raw const (*name).value)) {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            NamingConventionError(
                {
                    <basic_string<i8>>::ctor_0(t_1.p(), c"Label".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                name,
                {
                    <basic_string<i8>>::ctor_0(t_2.p(), c"UpperCamelCase".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
            );
        }
    }
    let mut types = rt::room!(vector_TypeExpression_ptr);
    ParseResultIterator::NextAs_vector_TypeExpression_ptr(&raw mut types, child_results);
    let _types = rt::guard(&raw mut types);
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_LabelAndTypes(
                &mut rt::scoped(LabelAndTypes {
                    name,
                    types: vector_TypeExpression_ptr::__Cr_new_T_8c437(&raw mut types),
                })
                .0,
            ))
            .0,
        )
    };
}

pub unsafe fn MakeNameAndType(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let name: *mut Identifier = ParseResultIterator::NextAs_Identifier_ptr(child_results);
    let type_: *mut TypeExpression = ParseResultIterator::NextAs_TypeExpression_ptr(child_results);
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_NameAndTypeExpression(NameAndTypeExpression { name, type_ })).0,
        )
    };
}

pub unsafe fn MakeEnumEntry(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    rt::local!(annotations, AnnotationSet);
    {
        rt::temp!(t_1, set_string);
        rt::temp!(t_3, [basic_string<i8>; 1]);
        rt::temp!(t_2, set_string);
        AnnotationSet::ctor(
            annotations,
            child_results,
            {
                set_string::ctor(t_1.p());
                t_1.live()
            },
            {
                set_string::__Cr_ctor_initializer_list_string_less_string_ref_de157(
                    t_2.p(),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            let a_4 = t_3.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::ctor_0(
                                a_4,
                                *ANNOTATION_SAME_ENUM_VALUE_AS.p(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        } as *const basic_string<i8>,
                        __size_: 1,
                    },
                    rt::zeroed!(__Cr_less_755af<basic_string<i8>>),
                );
                t_2.live()
            },
        );
    }
    let _annotations = rt::guard(annotations);
    let _conditions = rt::scoped(vector_ConditionalAnnotation::new());
    let mut alias_entry = rt::room!(optional_string);
    {
        rt::temp!(t_5, basic_string<i8>);
        AnnotationSet::GetStringParam(&raw mut alias_entry, annotations, {
            <basic_string<i8>>::ctor_0(t_5.p(), *ANNOTATION_SAME_ENUM_VALUE_AS.p(), rt::zeroed!(allocator<i8>));
            t_5.live()
        });
    }
    let _alias_entry = rt::guard(&raw mut alias_entry);
    let name: *mut Identifier = ParseResultIterator::NextAs_Identifier_ptr(child_results);
    let type_: __Cr_optional_15d95<*mut TypeExpression> =
        ParseResultIterator::NextAs_optional_TypeExpression_ptr(child_results);
    *ret = {
        rt::temp!(t_6, EnumEntry);
        rt::temp!(t_8, ParseResult);
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref({
            *t_8.p() = ParseResult::new_EnumEntry({
                let v_7 = t_6.p();
                (*v_7).name = name;
                (*v_7).type_ = type_;
                optional_string::__Cr_ctor_optional_string_ref_c1eb7(
                    &raw mut (*v_7).alias_entry,
                    &raw const alias_entry,
                );
                t_6.live()
            });
            t_8.live()
        })
    };
}

pub unsafe fn MakeNameAndExpression(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let name: *mut Identifier = ParseResultIterator::NextAs_Identifier_ptr(child_results);
    let expression: *mut Expression = ParseResultIterator::NextAs_Expression_ptr(child_results);
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_NameAndExpression(NameAndExpression { name, expression })).0,
        )
    };
}

pub unsafe fn MakeNameAndExpressionFromExpression(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let expression: *mut Expression = ParseResultIterator::NextAs_Expression_ptr(child_results);
    let id: *mut IdentifierExpression = IdentifierExpression::DynamicCast(expression as *mut AstNode);
    if !id.is_null() {
        if !vector_TypeExpression_ptr::empty(&raw const (*id).generic_arguments)
            || !vector_string::empty(&raw const (*id).namespace_qualification)
        {
            {
                ReportError::<50>(c"expected a plain identifier without qualification".as_ptr() as *const [i8; 50]);
                return rt::nothing();
            };
        }
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_NameAndExpression(NameAndExpression {
                    name: (*id).name,
                    expression: id as *mut Expression,
                }))
                .0,
            )
        };
        return;
    }
    {
        ReportError::<41>(c"Constructor parameters need to be named.".as_ptr() as *const [i8; 41]);
        return rt::nothing();
    }
}

pub unsafe fn MakeAnnotation(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    *ret = {
        rt::temp!(t_1, Annotation);
        rt::temp!(t_3, ParseResult);
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref({
            *t_3.p() = ParseResult::new_Annotation({
                let v_2 = t_1.p();
                (*v_2).name = ParseResultIterator::NextAs_Identifier_ptr(child_results);
                ParseResultIterator::NextAs_optional_AnnotationParameter(&raw mut (*v_2).param, child_results);
                t_1.live()
            });
            t_3.live()
        })
    };
}

pub unsafe fn MakeClassField(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    rt::local!(annotations, AnnotationSet);
    {
        rt::temp!(t_2, [basic_string<i8>; 5]);
        rt::temp!(t_1, set_string);
        rt::temp!(t_5, [basic_string<i8>; 2]);
        rt::temp!(t_4, set_string);
        AnnotationSet::ctor(
            annotations,
            child_results,
            {
                set_string::__Cr_ctor_initializer_list_string_less_string_ref_de157(
                    t_1.p(),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            {
                                let a_3 = t_2.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::ctor_0(
                                    a_3,
                                    *ANNOTATION_CPP_RELAXED_STORE.p(),
                                    rt::zeroed!(allocator<i8>),
                                );

                                <basic_string<i8>>::ctor_0(
                                    a_3.add(1),
                                    *ANNOTATION_CPP_RELAXED_LOAD.p(),
                                    rt::zeroed!(allocator<i8>),
                                );

                                <basic_string<i8>>::ctor_0(
                                    a_3.add(2),
                                    *ANNOTATION_CPP_RELEASE_STORE.p(),
                                    rt::zeroed!(allocator<i8>),
                                );

                                <basic_string<i8>>::ctor_0(
                                    a_3.add(3),
                                    *ANNOTATION_CPP_ACQUIRE_LOAD.p(),
                                    rt::zeroed!(allocator<i8>),
                                );

                                <basic_string<i8>>::ctor_0(
                                    a_3.add(4),
                                    *ANNOTATION_CUSTOM_WEAK_MARKING.p(),
                                    rt::zeroed!(allocator<i8>),
                                );
                            }
                            t_2.live()
                        } as *const basic_string<i8>,
                        __size_: 5,
                    },
                    rt::zeroed!(__Cr_less_755af<basic_string<i8>>),
                );
                t_1.live()
            },
            {
                set_string::__Cr_ctor_initializer_list_string_less_string_ref_de157(
                    t_4.p(),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            {
                                let a_6 = t_5.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::ctor_0(a_6, *ANNOTATION_IF.p(), rt::zeroed!(allocator<i8>));

                                <basic_string<i8>>::ctor_0(
                                    a_6.add(1),
                                    *ANNOTATION_IFNOT.p(),
                                    rt::zeroed!(allocator<i8>),
                                );
                            }
                            t_5.live()
                        } as *const basic_string<i8>,
                        __size_: 2,
                    },
                    rt::zeroed!(__Cr_less_755af<basic_string<i8>>),
                );
                t_4.live()
            },
        );
    }
    let _annotations = rt::guard(annotations);
    let mut synchronization = field_synchronization::kNone;
    if {
        rt::temp!(t_7, basic_string<i8>);
        AnnotationSet::Contains(annotations, {
            <basic_string<i8>>::ctor_0(t_7.p(), *ANNOTATION_CPP_RELEASE_STORE.p(), rt::zeroed!(allocator<i8>));
            t_7.live()
        })
    } {
        synchronization = field_synchronization::kAcquireRelease;
    } else if {
        rt::temp!(t_8, basic_string<i8>);
        AnnotationSet::Contains(annotations, {
            <basic_string<i8>>::ctor_0(t_8.p(), *ANNOTATION_CPP_RELAXED_STORE.p(), rt::zeroed!(allocator<i8>));
            t_8.live()
        })
    } {
        synchronization = field_synchronization::kRelaxed;
    }
    let mut read_synchronization = field_synchronization::kNone;
    if {
        rt::temp!(t_9, basic_string<i8>);
        AnnotationSet::Contains(annotations, {
            <basic_string<i8>>::ctor_0(t_9.p(), *ANNOTATION_CPP_ACQUIRE_LOAD.p(), rt::zeroed!(allocator<i8>));
            t_9.live()
        })
    } {
        read_synchronization = field_synchronization::kAcquireRelease;
    } else if {
        rt::temp!(t_10, basic_string<i8>);
        AnnotationSet::Contains(annotations, {
            <basic_string<i8>>::ctor_0(t_10.p(), *ANNOTATION_CPP_RELAXED_LOAD.p(), rt::zeroed!(allocator<i8>));
            t_10.live()
        })
    } {
        read_synchronization = field_synchronization::kRelaxed;
    }
    if read_synchronization != synchronization {
        {
            rt::temp!(t_11, MessageBuilder);
            Error_i8_array_ref_80::<65>(
                t_11.p(),
                c"Incompatible read/write synchronization annotations for a field.".as_ptr() as *const [i8; 65],
            );
            t_11.live();
        }
    }
    let mut conditions: vector_ConditionalAnnotation = vector_ConditionalAnnotation::new();
    let _conditions = rt::guard(&raw mut conditions);
    let mut if_condition = rt::room!(optional_string);
    {
        rt::temp!(t_12, basic_string<i8>);
        AnnotationSet::GetStringParam(&raw mut if_condition, annotations, {
            <basic_string<i8>>::ctor_0(t_12.p(), *ANNOTATION_IF.p(), rt::zeroed!(allocator<i8>));
            t_12.live()
        });
    }
    let _if_condition = rt::guard(&raw mut if_condition);
    let mut ifnot_condition = rt::room!(optional_string);
    {
        rt::temp!(t_13, basic_string<i8>);
        AnnotationSet::GetStringParam(&raw mut ifnot_condition, annotations, {
            <basic_string<i8>>::ctor_0(t_13.p(), *ANNOTATION_IFNOT.p(), rt::zeroed!(allocator<i8>));
            t_13.live()
        });
    }
    let _ifnot_condition = rt::guard(&raw mut ifnot_condition);
    if __optional_storage_base_string::__Cr_has_value_const_c7ad7(&raw const if_condition.base.base.base.base.base) {
        {
            rt::temp!(t_14, ConditionalAnnotation);
            vector_ConditionalAnnotation::push_back_ConditionalAnnotation_ref(&raw mut conditions, {
                let v_15 = t_14.p();
                <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
                    &raw mut (*v_15).condition,
                    optional_string::__Cr_op_deref_6c06b(&raw mut if_condition),
                );
                (*v_15).type_ = conditional_annotation_type::kPositive;
                t_14.live()
            });
        }
    }
    if __optional_storage_base_string::__Cr_has_value_const_c7ad7(&raw const ifnot_condition.base.base.base.base.base) {
        {
            rt::temp!(t_16, ConditionalAnnotation);
            vector_ConditionalAnnotation::push_back_ConditionalAnnotation_ref(&raw mut conditions, {
                let v_17 = t_16.p();
                <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
                    &raw mut (*v_17).condition,
                    optional_string::__Cr_op_deref_6c06b(&raw mut ifnot_condition),
                );
                (*v_17).type_ = conditional_annotation_type::kNegative;
                t_16.live()
            });
        }
    }
    let mut custom_weak_marking: bool = {
        rt::temp!(t_18, basic_string<i8>);
        AnnotationSet::Contains(annotations, {
            <basic_string<i8>>::ctor_0(t_18.p(), *ANNOTATION_CUSTOM_WEAK_MARKING.p(), rt::zeroed!(allocator<i8>));
            t_18.live()
        })
    };
    let deprecated_weak: bool = ParseResultIterator::NextAs_bool(child_results);
    if deprecated_weak {
        {
            rt::temp!(t_19, MessageBuilder);
            Error_i8_array_ref_80::<182>(t_19.p(), c"The keyword 'weak' is deprecated. For a field that can contain a normal weak pointer, use type Weak<T>. For a field that should be marked in some custom way, use @customWeakMarking.".as_ptr() as *const [i8; 182]);
            t_19.live();
        }
        custom_weak_marking = true;
    }
    let const_qualified: bool = ParseResultIterator::NextAs_bool(child_results);
    let name: *mut Identifier = ParseResultIterator::NextAs_Identifier_ptr(child_results);
    let optional: bool = ParseResultIterator::NextAs_bool(child_results);
    let mut index: __Cr_optional_15d95<*mut Expression> =
        ParseResultIterator::NextAs_optional_Expression_ptr(child_results);
    if optional && !index.__Cr_to_bool_const_b2e93() {
        {
            rt::temp!(t_20, MessageBuilder);
            Error_i8_array_ref_80::<122>(t_20.p(), c"Fields using optional specifier must also provide an expression indicating the condition for whether the field is present".as_ptr() as *const [i8; 122]);
            t_20.live();
        }
    }
    let mut index_info: __Cr_optional_15d95<ClassFieldIndexInfo> =
        __Cr_optional_15d95::<ClassFieldIndexInfo>::__Cr_new_0c043();
    if index.__Cr_to_bool_const_b2e93() {
        if optional {
            // Internally, an optional field is just an indexed field where the count
            // is zero or one.
            {
                rt::temp!(t_25, vector_string);
                rt::temp!(t_26, vector_TypeExpression_ptr);
                let mut t_27 = rt::room!([*mut TypeExpression; 1]);
                rt::temp!(t_21, vector_TypeExpression_ptr);
                let mut t_28 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_22, __Cr_vector_Expression_ptr_8aae8);
                rt::temp!(t_29, __Cr_vector_Statement_ptr_8e4f4);
                rt::temp!(t_30, vector_string);
                rt::temp!(t_31, vector_TypeExpression_ptr);
                let mut t_32 = rt::room!([*mut TypeExpression; 1]);
                rt::temp!(t_23, vector_TypeExpression_ptr);
                let mut t_33 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_24, __Cr_vector_Expression_ptr_8aae8);
                rt::temp!(t_34, __Cr_vector_Statement_ptr_8e4f4);
                __Cr_optional_15d95::<*mut Expression>::__Cr_op_assign_T_444_d9cbf::<ConditionalExpression>(
                    &raw mut index,
                    MakeNode_30de(
                        *__Cr_optional_15d95::<*mut Expression>::__Cr_op_deref_67575(&raw mut index),
                        rt::ok!(MakeCall_Identifier_ptr(
                            MakeNode_Identifier_const_i8_ptr(c"FromConstexpr".as_ptr()),
                            {
                                vector_TypeExpression_ptr::__Cr_ctor_T_65955(
                                    t_21.p(),
                                    initializer_list::<*mut TypeExpression> {
                                        __begin_: {
                                            t_27 = [MakeNode_592d(
                                                {
                                                    *t_25.p() = vector_string::new();
                                                    t_25.live()
                                                },
                                                MakeNode_Identifier_const_i8_ptr(c"intptr".as_ptr()),
                                                {
                                                    *t_26.p() = vector_TypeExpression_ptr::new();
                                                    t_26.live()
                                                },
                                            )
                                                as *mut TypeExpression];
                                            &raw const t_27
                                        }
                                            as *const *mut TypeExpression,
                                        __size_: 1,
                                    },
                                );
                                t_21.live()
                            },
                            {
                                __Cr_vector_Expression_ptr_8aae8::__Cr_ctor_T_65955(
                                    t_22.p(),
                                    initializer_list::<*mut Expression> {
                                        __begin_: {
                                            t_28 = [MakeNode_f263(IntegerLiteral::new_i32(1)) as *mut Expression];
                                            &raw const t_28
                                        } as *const *mut Expression,
                                        __size_: 1,
                                    },
                                );
                                t_22.live()
                            },
                            {
                                *t_29.p() = __Cr_vector_Statement_ptr_8e4f4::new();
                                t_29.live()
                            }
                        )),
                        rt::ok!(MakeCall_Identifier_ptr(
                            MakeNode_Identifier_const_i8_ptr(c"FromConstexpr".as_ptr()),
                            {
                                vector_TypeExpression_ptr::__Cr_ctor_T_65955(
                                    t_23.p(),
                                    initializer_list::<*mut TypeExpression> {
                                        __begin_: {
                                            t_32 = [MakeNode_592d(
                                                {
                                                    *t_30.p() = vector_string::new();
                                                    t_30.live()
                                                },
                                                MakeNode_Identifier_const_i8_ptr(c"intptr".as_ptr()),
                                                {
                                                    *t_31.p() = vector_TypeExpression_ptr::new();
                                                    t_31.live()
                                                },
                                            )
                                                as *mut TypeExpression];
                                            &raw const t_32
                                        }
                                            as *const *mut TypeExpression,
                                        __size_: 1,
                                    },
                                );
                                t_23.live()
                            },
                            {
                                __Cr_vector_Expression_ptr_8aae8::__Cr_ctor_T_65955(
                                    t_24.p(),
                                    initializer_list::<*mut Expression> {
                                        __begin_: {
                                            t_33 = [MakeNode_f263(IntegerLiteral::new_i32(0)) as *mut Expression];
                                            &raw const t_33
                                        } as *const *mut Expression,
                                        __size_: 1,
                                    },
                                );
                                t_24.live()
                            },
                            {
                                *t_34.p() = __Cr_vector_Statement_ptr_8e4f4::new();
                                t_34.live()
                            }
                        )),
                    ),
                );
            }
        }
        __Cr_optional_15d95::<ClassFieldIndexInfo>::op_assign_ClassFieldIndexInfo_0(
            &raw mut index_info,
            ClassFieldIndexInfo {
                expr: *__Cr_optional_15d95::<*mut Expression>::__Cr_op_deref_67575(&raw mut index),
                optional,
            },
        );
    }
    let type_: *mut TypeExpression = ParseResultIterator::NextAs_TypeExpression_ptr(child_results);
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_ClassFieldExpression(
                &mut rt::scoped(ClassFieldExpression {
                    name_and_type: NameAndTypeExpression { name, type_ },
                    index: index_info,
                    conditions: vector_ConditionalAnnotation::__Cr_new_T_8c437(&raw mut conditions),
                    custom_weak_marking,
                    const_qualified,
                    synchronization,
                })
                .0,
            ))
            .0,
        )
    };
}

pub unsafe fn MakeStructField(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let const_qualified: bool = ParseResultIterator::NextAs_bool(child_results);
    let name: *mut Identifier = ParseResultIterator::NextAs_Identifier_ptr(child_results);
    let type_: *mut TypeExpression = ParseResultIterator::NextAs_TypeExpression_ptr(child_results);
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_StructFieldExpression(StructFieldExpression {
                name_and_type: NameAndTypeExpression { name, type_ },
                const_qualified,
            }))
            .0,
        )
    };
}

pub unsafe fn MakeBitFieldDeclaration(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let name: *mut Identifier = ParseResultIterator::NextAs_Identifier_ptr(child_results);
    let type_: *mut TypeExpression = ParseResultIterator::NextAs_TypeExpression_ptr(child_results);
    let num_bits: i32 = ParseResultIterator::NextAs_i32(child_results);
    let offset: __Cr_optional_15d95<i32> = ParseResultIterator::NextAs_optional_i32(child_results);
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResult::new_BitFieldDeclaration(BitFieldDeclaration {
                name_and_type: NameAndTypeExpression { name, type_ },
                num_bits,
                offset,
            }))
            .0,
        )
    };
}

pub unsafe fn ExtractAssignmentOperator(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let op: *mut Identifier = ParseResultIterator::NextAs_Identifier_ptr(child_results);
    rt::local!(result, optional_string);
    {
        rt::temp!(t_1, basic_string<i8>);
        optional_string::__Cr_ctor_string_ref_389_f6363(result, {
            <basic_string<i8>>::ctor___wrap_iter_i8_ptr_0(
                t_1.p(),
                <basic_string<i8>>::__Cr_begin_97e26(&raw mut (*op).value),
                <basic_string<i8>>::end(&raw mut (*op).value).__Cr_op_sub_isize_const_d33c5(1),
                rt::zeroed!(allocator<i8>),
            );
            t_1.live()
        });
    }
    let _result = rt::guard(result);
    *ret = {
        rt::temp!(t_2, optional_string);
        rt::temp!(t_3, ParseResult);
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref({
            *t_3.p() = ParseResult::new_optional_string({
                optional_string::__Cr_ctor_optional_string_ref_aba3b(t_2.p(), result);
                t_2.live()
            });
            t_3.live()
        })
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueGrammar {
    pub base: Grammar,
    /// Result: Expression*
    pub expression: *mut Symbol,
    /// Result: std::string
    pub identifier: Symbol,
    /// Result: Identifier*
    pub name: Symbol,
    /// Result: Identifier*
    pub annotationName: Symbol,
    /// Result: std::string
    pub intrinsicName: Symbol,
    /// Result: std::string
    pub stringLiteral: Symbol,
    /// Result: std::string
    pub externalString: Symbol,
    /// Result: IntegerLiteral
    pub integerLiteral: Symbol,
    /// Result: double
    pub floatingPointLiteral: Symbol,
    /// Result: int32_t
    pub int32Literal: Symbol,
    /// Result: AnnotationParameter
    pub annotationParameter: Symbol,
    /// Result: AnnotationParameter
    pub annotationParameters: Symbol,
    /// Result: Annotation
    pub annotation: Symbol,
    /// Result: std::vector<Annotation>
    pub annotations: *mut Symbol,
    /// Result: std::vector<std::string>
    pub namespaceQualification: Symbol,
    /// Result: TypeList
    pub typeList: *mut Symbol,
    /// Result: TypeExpression*
    pub simpleType: Symbol,
    /// Result: TypeExpression*
    pub type_: Symbol,
    /// Result: GenericParameter
    pub genericParameter: Symbol,
    /// Result: GenericParameters
    pub genericParameters: Symbol,
    /// Result: TypeList
    pub genericSpecializationTypeList: Symbol,
    /// Result: std::optional<GenericParameters>
    pub optionalGenericParameters: *mut Symbol,
    pub implicitParameterList: Symbol,
    pub optionalImplicitParameterList: *mut Symbol,
    /// Result: ParameterList
    pub typeListMaybeVarArgs: Symbol,
    /// Result: LabelAndTypes
    pub labelParameter: Symbol,
    /// Result: TypeExpression*
    pub returnType: Symbol,
    /// Result: LabelAndTypesVector
    pub optionalLabelList: *mut Symbol,
    /// Result: std::vector<Statement*>
    pub optionalOtherwise: *mut Symbol,
    /// Result: NameAndTypeExpression
    pub nameAndType: Symbol,
    /// Result: std::optional<Expression*>
    pub optionalArraySpecifier: *mut Symbol,
    /// Result: ClassFieldExpression
    pub classField: Symbol,
    /// Result: StructFieldExpression
    pub structField: Symbol,
    /// Result: BitFieldDeclaration
    pub bitFieldDeclaration: Symbol,
    /// Result: ParameterList
    pub parameterListNoVararg: Symbol,
    /// Result: ParameterList
    pub parameterListAllowVararg: Symbol,
    /// Result: IncrementDecrementOperator
    pub incrementDecrementOperator: Symbol,
    /// Result: Expression*
    pub identifierExpression: Symbol,
    /// Result: std::vector<Expression*>
    pub argumentList: Symbol,
    /// Result: Expression*
    pub callExpression: Symbol,
    /// Result: Expression*
    pub callMethodExpression: Symbol,
    /// Result: NameAndExpression
    pub namedExpression: Symbol,
    /// Result: std::vector<NameAndExpression>
    pub initializerList: Symbol,
    /// Result: Expression*
    pub intrinsicCallExpression: Symbol,
    /// Result: Expression*
    pub newExpression: Symbol,
    /// Result: Expression*
    pub primaryExpression: Symbol,
    /// Result: Expression*
    pub unaryExpression: Symbol,
    /// Result: Expression*
    pub multiplicativeExpression: *mut Symbol,
    /// Result: Expression*
    pub additiveExpression: *mut Symbol,
    /// Result: Identifier*
    pub shiftOperator: Symbol,
    /// Result: Expression*
    pub shiftExpression: *mut Symbol,
    /// Do not allow expressions like a < b > c because this is never
    /// useful and ambiguous with template parameters.
    /// Result: Expression*
    pub relationalExpression: Symbol,
    /// Result: Expression*
    pub equalityExpression: *mut Symbol,
    /// Result: Expression*
    pub bitwiseExpression: *mut Symbol,
    /// Result: Expression*
    pub logicalAndExpression: Symbol,
    /// Result: Expression*
    pub logicalOrExpression: Symbol,
    /// Result: Expression*
    pub conditionalExpression: Symbol,
    /// Result: std::optional<std::string>
    pub assignmentOperator: Symbol,
    /// Result: Expression*
    pub assignmentExpression: Symbol,
    /// Result: Statement*
    pub block: Symbol,
    /// Result: TryHandler*
    pub tryHandler: Symbol,
    /// Result: ExpressionWithSource
    pub expressionWithSource: Symbol,
    pub optionalTypeSpecifier: *mut Symbol,
    /// Result: EnumEntry
    pub enumEntry: Symbol,
    /// Result: Statement*
    pub varDeclaration: Symbol,
    /// Result: Statement*
    pub varDeclarationWithInitialization: Symbol,
    /// Result: Statement*
    pub atomarStatement: Symbol,
    /// Result: Statement*
    pub statement: Symbol,
    /// Result: TypeswitchCase
    pub typeswitchCase: Symbol,
    /// Result: std::optional<Statement*>
    pub optionalBody: Symbol,
    /// Result: Declaration*
    pub method: Symbol,
    /// Result: std::optional<ClassBody*>
    pub optionalClassBody: Symbol,
    /// Result: std::vector<Declaration*>
    pub declaration: Symbol,
    /// Result: std::vector<Declaration*>
    pub declarationList: Symbol,
    pub file: Symbol,
}

impl rt::Destroy for TorqueGrammar {
    #[inline(always)]
    unsafe fn destroy(this: *mut TorqueGrammar) { TorqueGrammar::dtor(this) }
}

impl TorqueGrammar {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Symbol::dtor(&raw mut (*this).file);
        Symbol::dtor(&raw mut (*this).declarationList);
        Symbol::dtor(&raw mut (*this).declaration);
        Symbol::dtor(&raw mut (*this).optionalClassBody);
        Symbol::dtor(&raw mut (*this).method);
        Symbol::dtor(&raw mut (*this).optionalBody);
        Symbol::dtor(&raw mut (*this).typeswitchCase);
        Symbol::dtor(&raw mut (*this).statement);
        Symbol::dtor(&raw mut (*this).atomarStatement);
        Symbol::dtor(&raw mut (*this).varDeclarationWithInitialization);
        Symbol::dtor(&raw mut (*this).varDeclaration);
        Symbol::dtor(&raw mut (*this).enumEntry);
        Symbol::dtor(&raw mut (*this).expressionWithSource);
        Symbol::dtor(&raw mut (*this).tryHandler);
        Symbol::dtor(&raw mut (*this).block);
        Symbol::dtor(&raw mut (*this).assignmentExpression);
        Symbol::dtor(&raw mut (*this).assignmentOperator);
        Symbol::dtor(&raw mut (*this).conditionalExpression);
        Symbol::dtor(&raw mut (*this).logicalOrExpression);
        Symbol::dtor(&raw mut (*this).logicalAndExpression);
        Symbol::dtor(&raw mut (*this).relationalExpression);
        Symbol::dtor(&raw mut (*this).shiftOperator);
        Symbol::dtor(&raw mut (*this).unaryExpression);
        Symbol::dtor(&raw mut (*this).primaryExpression);
        Symbol::dtor(&raw mut (*this).newExpression);
        Symbol::dtor(&raw mut (*this).intrinsicCallExpression);
        Symbol::dtor(&raw mut (*this).initializerList);
        Symbol::dtor(&raw mut (*this).namedExpression);
        Symbol::dtor(&raw mut (*this).callMethodExpression);
        Symbol::dtor(&raw mut (*this).callExpression);
        Symbol::dtor(&raw mut (*this).argumentList);
        Symbol::dtor(&raw mut (*this).identifierExpression);
        Symbol::dtor(&raw mut (*this).incrementDecrementOperator);
        Symbol::dtor(&raw mut (*this).parameterListAllowVararg);
        Symbol::dtor(&raw mut (*this).parameterListNoVararg);
        Symbol::dtor(&raw mut (*this).bitFieldDeclaration);
        Symbol::dtor(&raw mut (*this).structField);
        Symbol::dtor(&raw mut (*this).classField);
        Symbol::dtor(&raw mut (*this).nameAndType);
        Symbol::dtor(&raw mut (*this).returnType);
        Symbol::dtor(&raw mut (*this).labelParameter);
        Symbol::dtor(&raw mut (*this).typeListMaybeVarArgs);
        Symbol::dtor(&raw mut (*this).implicitParameterList);
        Symbol::dtor(&raw mut (*this).genericSpecializationTypeList);
        Symbol::dtor(&raw mut (*this).genericParameters);
        Symbol::dtor(&raw mut (*this).genericParameter);
        Symbol::dtor(&raw mut (*this).type_);
        Symbol::dtor(&raw mut (*this).simpleType);
        Symbol::dtor(&raw mut (*this).namespaceQualification);
        Symbol::dtor(&raw mut (*this).annotation);
        Symbol::dtor(&raw mut (*this).annotationParameters);
        Symbol::dtor(&raw mut (*this).annotationParameter);
        Symbol::dtor(&raw mut (*this).int32Literal);
        Symbol::dtor(&raw mut (*this).floatingPointLiteral);
        Symbol::dtor(&raw mut (*this).integerLiteral);
        Symbol::dtor(&raw mut (*this).externalString);
        Symbol::dtor(&raw mut (*this).stringLiteral);
        Symbol::dtor(&raw mut (*this).intrinsicName);
        Symbol::dtor(&raw mut (*this).annotationName);
        Symbol::dtor(&raw mut (*this).name);
        Symbol::dtor(&raw mut (*this).identifier);
        Grammar::dtor(this as *mut Grammar);
    }

    #[inline]
    pub unsafe fn MatchWhitespace(pos: *mut *const i8) -> bool {
        loop {
            if Grammar::torque_MatchChar_fn_i8_ptr_ptr_7961c(Some(isspace), pos) {
                continue;
            }
            if Grammar::MatchString(c"//".as_ptr(), pos) {
                while Grammar::torque_MatchChar_fn_i8_ptr_ptr_457e4(
                    TorqueGrammar_MatchWhitespace_Lambda::to_fn(&TorqueGrammar_MatchWhitespace_Lambda { _empty: 0 }),
                    pos,
                ) {}
                continue;
            }
            if Grammar::MatchString(c"/*".as_ptr(), pos) {
                while !Grammar::MatchString(c"*/".as_ptr(), pos) {
                    *pos = (*pos).add(1);
                }
                continue;
            }
            return true;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueGrammar_MatchWhitespace_Lambda {
    pub _empty: u8,
}

impl TorqueGrammar_MatchWhitespace_Lambda {
    #[inline]
    pub unsafe fn __invoke(c: i8) -> bool { Self::call(std::ptr::null::<Self>(), c) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(i8) -> bool> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, c: i8) -> bool { c as u8 != b'\n' }
}

impl TorqueGrammar {
    #[inline]
    pub unsafe fn MatchIdentifier(pos: *mut *const i8) -> bool {
        let mut current = *pos;
        Grammar::MatchString(c"_".as_ptr(), &raw mut current);
        if !Grammar::torque_MatchChar_fn_i8_ptr_ptr_7961c(Some(isalpha), &raw mut current) {
            return false;
        }
        while Grammar::torque_MatchChar_fn_i8_ptr_ptr_7961c(Some(isalnum), &raw mut current)
            || Grammar::MatchString(c"_".as_ptr(), &raw mut current)
        {}
        *pos = current;
        true
    }

    #[inline]
    pub unsafe fn MatchAnnotation(pos: *mut *const i8) -> bool {
        let mut current = *pos;
        if !Grammar::MatchString(c"@".as_ptr(), &raw mut current) {
            return false;
        }
        if !Self::MatchIdentifier(&raw mut current) {
            return false;
        }
        *pos = current;
        true
    }

    #[inline]
    pub unsafe fn MatchIntrinsicName(pos: *mut *const i8) -> bool {
        let mut current = *pos;
        if !Grammar::MatchString(c"%".as_ptr(), &raw mut current) {
            return false;
        }
        if !Self::MatchIdentifier(&raw mut current) {
            return false;
        }
        *pos = current;
        true
    }

    #[inline]
    pub unsafe fn MatchStringLiteral(pos: *mut *const i8) -> bool {
        let mut current = *pos;
        if Grammar::MatchString(c"\"".as_ptr(), &raw mut current) {
            while (Grammar::MatchString(c"\\".as_ptr(), &raw mut current) && Grammar::MatchAnyChar(&raw mut current))
                || Grammar::torque_MatchChar_fn_i8_ptr_ptr_457e4(
                    TorqueGrammar_MatchStringLiteral_Lambda_2339::to_fn(
                        &TorqueGrammar_MatchStringLiteral_Lambda_2339 { _empty: 0 },
                    ),
                    &raw mut current,
                )
            {}
            if Grammar::MatchString(c"\"".as_ptr(), &raw mut current) {
                *pos = current;
                return true;
            }
        }
        current = *pos;
        if Grammar::MatchString(c"'".as_ptr(), &raw mut current) {
            while (Grammar::MatchString(c"\\".as_ptr(), &raw mut current) && Grammar::MatchAnyChar(&raw mut current))
                || Grammar::torque_MatchChar_fn_i8_ptr_ptr_457e4(
                    TorqueGrammar_MatchStringLiteral_Lambda_2350::to_fn(
                        &TorqueGrammar_MatchStringLiteral_Lambda_2350 { _empty: 0 },
                    ),
                    &raw mut current,
                )
            {}
            if Grammar::MatchString(c"'".as_ptr(), &raw mut current) {
                *pos = current;
                return true;
            }
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueGrammar_MatchStringLiteral_Lambda_2339 {
    pub _empty: u8,
}

impl TorqueGrammar_MatchStringLiteral_Lambda_2339 {
    #[inline]
    pub unsafe fn __invoke(c: i8) -> bool { Self::call(std::ptr::null::<Self>(), c) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(i8) -> bool> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, c: i8) -> bool { c as u8 != b'"' && c as u8 != b'\n' }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueGrammar_MatchStringLiteral_Lambda_2350 {
    pub _empty: u8,
}

impl TorqueGrammar_MatchStringLiteral_Lambda_2350 {
    #[inline]
    pub unsafe fn __invoke(c: i8) -> bool { Self::call(std::ptr::null::<Self>(), c) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(i8) -> bool> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, c: i8) -> bool { c != 39 && c as u8 != b'\n' }
}

impl TorqueGrammar {
    #[inline]
    pub unsafe fn MatchHexLiteral(pos: *mut *const i8) -> bool {
        let mut current = *pos;
        Grammar::MatchString(c"-".as_ptr(), &raw mut current);
        if Grammar::MatchString(c"0x".as_ptr(), &raw mut current)
            && Grammar::torque_MatchChar_fn_i8_ptr_ptr_7961c(Some(isxdigit), &raw mut current)
        {
            while Grammar::torque_MatchChar_fn_i8_ptr_ptr_7961c(Some(isxdigit), &raw mut current) {}
            *pos = current;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn MatchIntegerLiteral(pos: *mut *const i8) -> bool {
        let mut current = *pos;
        let mut found_digit = false;
        Grammar::MatchString(c"-".as_ptr(), &raw mut current);
        while Grammar::torque_MatchChar_fn_i8_ptr_ptr_7961c(Some(isdigit), &raw mut current) {
            found_digit = true;
        }
        if found_digit {
            *pos = current;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn MatchFloatingPointLiteral(pos: *mut *const i8) -> bool {
        let mut current = *pos;
        let mut found_digit = false;
        Grammar::MatchString(c"-".as_ptr(), &raw mut current);
        while Grammar::torque_MatchChar_fn_i8_ptr_ptr_7961c(Some(isdigit), &raw mut current) {
            found_digit = true;
        }
        if !Grammar::MatchString(c".".as_ptr(), &raw mut current) {
            return false;
        }
        while Grammar::torque_MatchChar_fn_i8_ptr_ptr_7961c(Some(isdigit), &raw mut current) {
            found_digit = true;
        }
        if !found_digit {
            return false;
        }
        *pos = current;
        if (Grammar::MatchString(c"e".as_ptr(), &raw mut current)
            || Grammar::MatchString(c"E".as_ptr(), &raw mut current))
            && (Grammar::MatchString(c"+".as_ptr(), &raw mut current)
                || Grammar::MatchString(c"-".as_ptr(), &raw mut current)
                || true)
            && Grammar::torque_MatchChar_fn_i8_ptr_ptr_7961c(Some(isdigit), &raw mut current)
        {
            while Grammar::torque_MatchChar_fn_i8_ptr_ptr_7961c(Some(isdigit), &raw mut current) {}
            *pos = current;
            return true;
        }
        true
    }

    #[inline]
    pub unsafe fn MakeExtendedVectorIfAnnotation_BitFieldDeclaration_0(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut l: vector_BitFieldDeclaration = vector_BitFieldDeclaration::new();
        let _l = rt::guard(&raw mut l);
        {
            rt::temp!(t_1, vector_BitFieldDeclaration);
            vector_BitFieldDeclaration::__Cr_op_assign_T_b4737(&raw mut l, {
                ParseResultIterator::NextAs_vector_BitFieldDeclaration(t_1.p(), child_results);
                t_1.live()
            });
        }
        let enabled: bool = rt::ok!(ProcessIfAnnotation_ParseResultIterator_ptr(child_results));
        let mut x: BitFieldDeclaration = ParseResultIterator::NextAs_BitFieldDeclaration(child_results);
        if enabled {
            vector_BitFieldDeclaration::__Cr_push_back_T_55f55(&raw mut l, &raw mut x);
        }
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_BitFieldDeclaration(
                    &mut rt::scoped(vector_BitFieldDeclaration::__Cr_new_T_8c437(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn MakeExtendedVectorIfAnnotation_BitFieldDeclaration_1(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut l: vector_BitFieldDeclaration = vector_BitFieldDeclaration::new();
        let _l = rt::guard(&raw mut l);
        let enabled: bool = rt::ok!(ProcessIfAnnotation_ParseResultIterator_ptr(child_results));
        let mut x: BitFieldDeclaration = ParseResultIterator::NextAs_BitFieldDeclaration(child_results);
        if enabled {
            vector_BitFieldDeclaration::__Cr_push_back_T_55f55(&raw mut l, &raw mut x);
        }
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_BitFieldDeclaration(
                    &mut rt::scoped(vector_BitFieldDeclaration::__Cr_new_T_8c437(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn MakeExtendedVectorIfAnnotation_Declaration_ptr_0(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut l: vector_Declaration_ptr = vector_Declaration_ptr::new();
        let _l = rt::guard(&raw mut l);
        {
            rt::temp!(t_1, vector_Declaration_ptr);
            vector_Declaration_ptr::__Cr_op_assign_T_b4737(&raw mut l, {
                ParseResultIterator::NextAs_vector_Declaration_ptr(t_1.p(), child_results);
                t_1.live()
            });
        }
        let enabled: bool = rt::ok!(ProcessIfAnnotation_ParseResultIterator_ptr(child_results));
        let x: *mut Declaration = ParseResultIterator::NextAs_Declaration_ptr(child_results);
        if enabled {
            vector_Declaration_ptr::__Cr_push_back_T_208ff(&raw mut l, x);
        }
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_Declaration_ptr(
                    &mut rt::scoped(vector_Declaration_ptr::__Cr_new_T_8c437(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn MakeExtendedVectorIfAnnotation_Declaration_ptr_1(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut l: vector_Declaration_ptr = vector_Declaration_ptr::new();
        let _l = rt::guard(&raw mut l);
        let enabled: bool = rt::ok!(ProcessIfAnnotation_ParseResultIterator_ptr(child_results));
        let x: *mut Declaration = ParseResultIterator::NextAs_Declaration_ptr(child_results);
        if enabled {
            vector_Declaration_ptr::__Cr_push_back_T_208ff(&raw mut l, x);
        }
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_Declaration_ptr(
                    &mut rt::scoped(vector_Declaration_ptr::__Cr_new_T_8c437(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn MakeExtendedVectorIfAnnotation_EnumEntry_0(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut l: vector_EnumEntry = vector_EnumEntry::new();
        let _l = rt::guard(&raw mut l);
        {
            rt::temp!(t_1, vector_EnumEntry);
            vector_EnumEntry::op_assign_vector_EnumEntry_ref(&raw mut l, {
                ParseResultIterator::NextAs_vector_EnumEntry(t_1.p(), child_results);
                t_1.live()
            });
        }
        let enabled: bool = rt::ok!(ProcessIfAnnotation_ParseResultIterator_ptr(child_results));
        let mut x = rt::room!(EnumEntry);
        ParseResultIterator::NextAs_EnumEntry(&raw mut x, child_results);
        let _x = rt::guard(&raw mut x);
        if enabled {
            vector_EnumEntry::push_back_EnumEntry_ref(&raw mut l, &raw mut x);
        }
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_EnumEntry(
                    &mut rt::scoped(vector_EnumEntry::__Cr_new_T_8c437(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn MakeExtendedVectorIfAnnotation_EnumEntry_1(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut l: vector_EnumEntry = vector_EnumEntry::new();
        let _l = rt::guard(&raw mut l);
        let enabled: bool = rt::ok!(ProcessIfAnnotation_ParseResultIterator_ptr(child_results));
        let mut x = rt::room!(EnumEntry);
        ParseResultIterator::NextAs_EnumEntry(&raw mut x, child_results);
        let _x = rt::guard(&raw mut x);
        if enabled {
            vector_EnumEntry::push_back_EnumEntry_ref(&raw mut l, &raw mut x);
        }
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_EnumEntry(
                    &mut rt::scoped(vector_EnumEntry::__Cr_new_T_8c437(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn MakeExtendedVectorIfAnnotation_Statement_ptr_0(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut l: __Cr_vector_Statement_ptr_8e4f4 = __Cr_vector_Statement_ptr_8e4f4::new();
        let _l = rt::guard(&raw mut l);
        {
            rt::temp!(t_1, __Cr_vector_Statement_ptr_8e4f4);
            __Cr_vector_Statement_ptr_8e4f4::__Cr_op_assign_T_b4737(&raw mut l, {
                ParseResultIterator::NextAs_vector_Statement_ptr(t_1.p(), child_results);
                t_1.live()
            });
        }
        let enabled: bool = rt::ok!(ProcessIfAnnotation_ParseResultIterator_ptr(child_results));
        let x: *mut Statement = ParseResultIterator::NextAs_Statement_ptr(child_results);
        if enabled {
            __Cr_vector_Statement_ptr_8e4f4::__Cr_push_back_T_208ff(&raw mut l, x);
        }
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_Statement_ptr(
                    &mut rt::scoped(__Cr_vector_Statement_ptr_8e4f4::__Cr_new_T_8c437(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn MakeExtendedVectorIfAnnotation_Statement_ptr_1(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut l: __Cr_vector_Statement_ptr_8e4f4 = __Cr_vector_Statement_ptr_8e4f4::new();
        let _l = rt::guard(&raw mut l);
        let enabled: bool = rt::ok!(ProcessIfAnnotation_ParseResultIterator_ptr(child_results));
        let x: *mut Statement = ParseResultIterator::NextAs_Statement_ptr(child_results);
        if enabled {
            __Cr_vector_Statement_ptr_8e4f4::__Cr_push_back_T_208ff(&raw mut l, x);
        }
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_Statement_ptr(
                    &mut rt::scoped(__Cr_vector_Statement_ptr_8e4f4::__Cr_new_T_8c437(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn MakeExtendedVectorIfAnnotation_StructFieldExpression_0(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut l: vector_StructFieldExpression = vector_StructFieldExpression::new();
        let _l = rt::guard(&raw mut l);
        {
            rt::temp!(t_1, vector_StructFieldExpression);
            vector_StructFieldExpression::__Cr_op_assign_T_b4737(&raw mut l, {
                ParseResultIterator::NextAs_vector_StructFieldExpression(t_1.p(), child_results);
                t_1.live()
            });
        }
        let enabled: bool = rt::ok!(ProcessIfAnnotation_ParseResultIterator_ptr(child_results));
        let mut x: StructFieldExpression = ParseResultIterator::NextAs_StructFieldExpression(child_results);
        if enabled {
            vector_StructFieldExpression::__Cr_push_back_T_55f55(&raw mut l, &raw mut x);
        }
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_StructFieldExpression(
                    &mut rt::scoped(vector_StructFieldExpression::__Cr_new_T_8c437(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn MakeExtendedVectorIfAnnotation_StructFieldExpression_1(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut l: vector_StructFieldExpression = vector_StructFieldExpression::new();
        let _l = rt::guard(&raw mut l);
        let enabled: bool = rt::ok!(ProcessIfAnnotation_ParseResultIterator_ptr(child_results));
        let mut x: StructFieldExpression = ParseResultIterator::NextAs_StructFieldExpression(child_results);
        if enabled {
            vector_StructFieldExpression::__Cr_push_back_T_55f55(&raw mut l, &raw mut x);
        }
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_StructFieldExpression(
                    &mut rt::scoped(vector_StructFieldExpression::__Cr_new_T_8c437(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn MakeExtendedVectorIfAnnotation_TypeswitchCase_0(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut l: vector_TypeswitchCase = vector_TypeswitchCase::new();
        let _l = rt::guard(&raw mut l);
        {
            rt::temp!(t_1, vector_TypeswitchCase);
            vector_TypeswitchCase::__Cr_op_assign_T_b4737(&raw mut l, {
                ParseResultIterator::NextAs_vector_TypeswitchCase(t_1.p(), child_results);
                t_1.live()
            });
        }
        let enabled: bool = rt::ok!(ProcessIfAnnotation_ParseResultIterator_ptr(child_results));
        let mut x: TypeswitchCase = ParseResultIterator::NextAs_TypeswitchCase(child_results);
        if enabled {
            vector_TypeswitchCase::__Cr_push_back_T_55f55(&raw mut l, &raw mut x);
        }
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_TypeswitchCase(
                    &mut rt::scoped(vector_TypeswitchCase::__Cr_new_T_8c437(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn MakeExtendedVectorIfAnnotation_TypeswitchCase_1(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut l: vector_TypeswitchCase = vector_TypeswitchCase::new();
        let _l = rt::guard(&raw mut l);
        let enabled: bool = rt::ok!(ProcessIfAnnotation_ParseResultIterator_ptr(child_results));
        let mut x: TypeswitchCase = ParseResultIterator::NextAs_TypeswitchCase(child_results);
        if enabled {
            vector_TypeswitchCase::__Cr_push_back_T_55f55(&raw mut l, &raw mut x);
        }
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_TypeswitchCase(
                    &mut rt::scoped(vector_TypeswitchCase::__Cr_new_T_8c437(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn NonemptyListAllowIfAnnotation_BitFieldDeclaration(
        this: *mut Self,
        element: *mut Symbol,
        mut separator: __Cr_optional_15d95<*mut Symbol>,
    ) -> *mut Symbol {
        let list: *mut Symbol = Grammar::NewSymbol(this as *mut Grammar, initializer_list::<Rule>::new());
        {
            let mut t_4 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_1, vector_Symbol_ptr);
            let mut t_5 = rt::room!([*mut Symbol; 4]);
            rt::temp!(t_2, vector_Symbol_ptr);
            let mut t_6 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_3, vector_Symbol_ptr);
            rt::temp!(t_7, [Rule; 2]);
            Symbol::op_assign(
                list,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_7.p() = [
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_1.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_4 = [(*this).annotations, element];
                                                &raw const t_4
                                            }
                                                as *const *mut Symbol,
                                            __size_: 2,
                                        },
                                    );
                                    t_1.live()
                                },
                                Some(Self::MakeExtendedVectorIfAnnotation_BitFieldDeclaration_1),
                            ),
                            if separator.__Cr_to_bool_const_b2e93() {
                                Rule::new(
                                    {
                                        vector_Symbol_ptr::__Cr_ctor_T_65955(
                                            t_2.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin_: {
                                                    t_5 = [
                                                        list,
                                                        (*this).annotations,
                                                        *__Cr_optional_15d95::<*mut Symbol>::__Cr_op_deref_67575(
                                                            &raw mut separator,
                                                        ),
                                                        element,
                                                    ];
                                                    &raw const t_5
                                                }
                                                    as *const *mut Symbol,
                                                __size_: 4,
                                            },
                                        );
                                        t_2.live()
                                    },
                                    Some(Self::MakeExtendedVectorIfAnnotation_BitFieldDeclaration_0),
                                )
                            } else {
                                Rule::new(
                                    {
                                        vector_Symbol_ptr::__Cr_ctor_T_65955(
                                            t_3.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin_: {
                                                    t_6 = [list, (*this).annotations, element];
                                                    &raw const t_6
                                                }
                                                    as *const *mut Symbol,
                                                __size_: 3,
                                            },
                                        );
                                        t_3.live()
                                    },
                                    Some(Self::MakeExtendedVectorIfAnnotation_BitFieldDeclaration_0),
                                )
                            },
                        ];
                        t_7.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size_: 2,
                },
            );
        }
        list
    }

    #[inline]
    pub unsafe fn NonemptyListAllowIfAnnotation_Declaration_ptr(
        this: *mut Self,
        element: *mut Symbol,
        mut separator: __Cr_optional_15d95<*mut Symbol>,
    ) -> *mut Symbol {
        let list: *mut Symbol = Grammar::NewSymbol(this as *mut Grammar, initializer_list::<Rule>::new());
        {
            let mut t_4 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_1, vector_Symbol_ptr);
            let mut t_5 = rt::room!([*mut Symbol; 4]);
            rt::temp!(t_2, vector_Symbol_ptr);
            let mut t_6 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_3, vector_Symbol_ptr);
            rt::temp!(t_7, [Rule; 2]);
            Symbol::op_assign(
                list,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_7.p() = [
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_1.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_4 = [(*this).annotations, element];
                                                &raw const t_4
                                            }
                                                as *const *mut Symbol,
                                            __size_: 2,
                                        },
                                    );
                                    t_1.live()
                                },
                                Some(Self::MakeExtendedVectorIfAnnotation_Declaration_ptr_1),
                            ),
                            if separator.__Cr_to_bool_const_b2e93() {
                                Rule::new(
                                    {
                                        vector_Symbol_ptr::__Cr_ctor_T_65955(
                                            t_2.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin_: {
                                                    t_5 = [
                                                        list,
                                                        (*this).annotations,
                                                        *__Cr_optional_15d95::<*mut Symbol>::__Cr_op_deref_67575(
                                                            &raw mut separator,
                                                        ),
                                                        element,
                                                    ];
                                                    &raw const t_5
                                                }
                                                    as *const *mut Symbol,
                                                __size_: 4,
                                            },
                                        );
                                        t_2.live()
                                    },
                                    Some(Self::MakeExtendedVectorIfAnnotation_Declaration_ptr_0),
                                )
                            } else {
                                Rule::new(
                                    {
                                        vector_Symbol_ptr::__Cr_ctor_T_65955(
                                            t_3.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin_: {
                                                    t_6 = [list, (*this).annotations, element];
                                                    &raw const t_6
                                                }
                                                    as *const *mut Symbol,
                                                __size_: 3,
                                            },
                                        );
                                        t_3.live()
                                    },
                                    Some(Self::MakeExtendedVectorIfAnnotation_Declaration_ptr_0),
                                )
                            },
                        ];
                        t_7.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size_: 2,
                },
            );
        }
        list
    }

    #[inline]
    pub unsafe fn NonemptyListAllowIfAnnotation_EnumEntry(
        this: *mut Self,
        element: *mut Symbol,
        mut separator: __Cr_optional_15d95<*mut Symbol>,
    ) -> *mut Symbol {
        let list: *mut Symbol = Grammar::NewSymbol(this as *mut Grammar, initializer_list::<Rule>::new());
        {
            let mut t_4 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_1, vector_Symbol_ptr);
            let mut t_5 = rt::room!([*mut Symbol; 4]);
            rt::temp!(t_2, vector_Symbol_ptr);
            let mut t_6 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_3, vector_Symbol_ptr);
            rt::temp!(t_7, [Rule; 2]);
            Symbol::op_assign(
                list,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_7.p() = [
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_1.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_4 = [(*this).annotations, element];
                                                &raw const t_4
                                            }
                                                as *const *mut Symbol,
                                            __size_: 2,
                                        },
                                    );
                                    t_1.live()
                                },
                                Some(Self::MakeExtendedVectorIfAnnotation_EnumEntry_1),
                            ),
                            if separator.__Cr_to_bool_const_b2e93() {
                                Rule::new(
                                    {
                                        vector_Symbol_ptr::__Cr_ctor_T_65955(
                                            t_2.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin_: {
                                                    t_5 = [
                                                        list,
                                                        (*this).annotations,
                                                        *__Cr_optional_15d95::<*mut Symbol>::__Cr_op_deref_67575(
                                                            &raw mut separator,
                                                        ),
                                                        element,
                                                    ];
                                                    &raw const t_5
                                                }
                                                    as *const *mut Symbol,
                                                __size_: 4,
                                            },
                                        );
                                        t_2.live()
                                    },
                                    Some(Self::MakeExtendedVectorIfAnnotation_EnumEntry_0),
                                )
                            } else {
                                Rule::new(
                                    {
                                        vector_Symbol_ptr::__Cr_ctor_T_65955(
                                            t_3.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin_: {
                                                    t_6 = [list, (*this).annotations, element];
                                                    &raw const t_6
                                                }
                                                    as *const *mut Symbol,
                                                __size_: 3,
                                            },
                                        );
                                        t_3.live()
                                    },
                                    Some(Self::MakeExtendedVectorIfAnnotation_EnumEntry_0),
                                )
                            },
                        ];
                        t_7.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size_: 2,
                },
            );
        }
        list
    }

    #[inline]
    pub unsafe fn NonemptyListAllowIfAnnotation_Statement_ptr(
        this: *mut Self,
        element: *mut Symbol,
        mut separator: __Cr_optional_15d95<*mut Symbol>,
    ) -> *mut Symbol {
        let list: *mut Symbol = Grammar::NewSymbol(this as *mut Grammar, initializer_list::<Rule>::new());
        {
            let mut t_4 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_1, vector_Symbol_ptr);
            let mut t_5 = rt::room!([*mut Symbol; 4]);
            rt::temp!(t_2, vector_Symbol_ptr);
            let mut t_6 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_3, vector_Symbol_ptr);
            rt::temp!(t_7, [Rule; 2]);
            Symbol::op_assign(
                list,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_7.p() = [
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_1.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_4 = [(*this).annotations, element];
                                                &raw const t_4
                                            }
                                                as *const *mut Symbol,
                                            __size_: 2,
                                        },
                                    );
                                    t_1.live()
                                },
                                Some(Self::MakeExtendedVectorIfAnnotation_Statement_ptr_1),
                            ),
                            if separator.__Cr_to_bool_const_b2e93() {
                                Rule::new(
                                    {
                                        vector_Symbol_ptr::__Cr_ctor_T_65955(
                                            t_2.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin_: {
                                                    t_5 = [
                                                        list,
                                                        (*this).annotations,
                                                        *__Cr_optional_15d95::<*mut Symbol>::__Cr_op_deref_67575(
                                                            &raw mut separator,
                                                        ),
                                                        element,
                                                    ];
                                                    &raw const t_5
                                                }
                                                    as *const *mut Symbol,
                                                __size_: 4,
                                            },
                                        );
                                        t_2.live()
                                    },
                                    Some(Self::MakeExtendedVectorIfAnnotation_Statement_ptr_0),
                                )
                            } else {
                                Rule::new(
                                    {
                                        vector_Symbol_ptr::__Cr_ctor_T_65955(
                                            t_3.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin_: {
                                                    t_6 = [list, (*this).annotations, element];
                                                    &raw const t_6
                                                }
                                                    as *const *mut Symbol,
                                                __size_: 3,
                                            },
                                        );
                                        t_3.live()
                                    },
                                    Some(Self::MakeExtendedVectorIfAnnotation_Statement_ptr_0),
                                )
                            },
                        ];
                        t_7.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size_: 2,
                },
            );
        }
        list
    }

    #[inline]
    pub unsafe fn NonemptyListAllowIfAnnotation_StructFieldExpression(
        this: *mut Self,
        element: *mut Symbol,
        mut separator: __Cr_optional_15d95<*mut Symbol>,
    ) -> *mut Symbol {
        let list: *mut Symbol = Grammar::NewSymbol(this as *mut Grammar, initializer_list::<Rule>::new());
        {
            let mut t_4 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_1, vector_Symbol_ptr);
            let mut t_5 = rt::room!([*mut Symbol; 4]);
            rt::temp!(t_2, vector_Symbol_ptr);
            let mut t_6 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_3, vector_Symbol_ptr);
            rt::temp!(t_7, [Rule; 2]);
            Symbol::op_assign(
                list,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_7.p() = [
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_1.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_4 = [(*this).annotations, element];
                                                &raw const t_4
                                            }
                                                as *const *mut Symbol,
                                            __size_: 2,
                                        },
                                    );
                                    t_1.live()
                                },
                                Some(Self::MakeExtendedVectorIfAnnotation_StructFieldExpression_1),
                            ),
                            if separator.__Cr_to_bool_const_b2e93() {
                                Rule::new(
                                    {
                                        vector_Symbol_ptr::__Cr_ctor_T_65955(
                                            t_2.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin_: {
                                                    t_5 = [
                                                        list,
                                                        (*this).annotations,
                                                        *__Cr_optional_15d95::<*mut Symbol>::__Cr_op_deref_67575(
                                                            &raw mut separator,
                                                        ),
                                                        element,
                                                    ];
                                                    &raw const t_5
                                                }
                                                    as *const *mut Symbol,
                                                __size_: 4,
                                            },
                                        );
                                        t_2.live()
                                    },
                                    Some(Self::MakeExtendedVectorIfAnnotation_StructFieldExpression_0),
                                )
                            } else {
                                Rule::new(
                                    {
                                        vector_Symbol_ptr::__Cr_ctor_T_65955(
                                            t_3.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin_: {
                                                    t_6 = [list, (*this).annotations, element];
                                                    &raw const t_6
                                                }
                                                    as *const *mut Symbol,
                                                __size_: 3,
                                            },
                                        );
                                        t_3.live()
                                    },
                                    Some(Self::MakeExtendedVectorIfAnnotation_StructFieldExpression_0),
                                )
                            },
                        ];
                        t_7.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size_: 2,
                },
            );
        }
        list
    }

    #[inline]
    pub unsafe fn NonemptyListAllowIfAnnotation_TypeswitchCase(
        this: *mut Self,
        element: *mut Symbol,
        mut separator: __Cr_optional_15d95<*mut Symbol>,
    ) -> *mut Symbol {
        let list: *mut Symbol = Grammar::NewSymbol(this as *mut Grammar, initializer_list::<Rule>::new());
        {
            let mut t_4 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_1, vector_Symbol_ptr);
            let mut t_5 = rt::room!([*mut Symbol; 4]);
            rt::temp!(t_2, vector_Symbol_ptr);
            let mut t_6 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_3, vector_Symbol_ptr);
            rt::temp!(t_7, [Rule; 2]);
            Symbol::op_assign(
                list,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_7.p() = [
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_1.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_4 = [(*this).annotations, element];
                                                &raw const t_4
                                            }
                                                as *const *mut Symbol,
                                            __size_: 2,
                                        },
                                    );
                                    t_1.live()
                                },
                                Some(Self::MakeExtendedVectorIfAnnotation_TypeswitchCase_1),
                            ),
                            if separator.__Cr_to_bool_const_b2e93() {
                                Rule::new(
                                    {
                                        vector_Symbol_ptr::__Cr_ctor_T_65955(
                                            t_2.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin_: {
                                                    t_5 = [
                                                        list,
                                                        (*this).annotations,
                                                        *__Cr_optional_15d95::<*mut Symbol>::__Cr_op_deref_67575(
                                                            &raw mut separator,
                                                        ),
                                                        element,
                                                    ];
                                                    &raw const t_5
                                                }
                                                    as *const *mut Symbol,
                                                __size_: 4,
                                            },
                                        );
                                        t_2.live()
                                    },
                                    Some(Self::MakeExtendedVectorIfAnnotation_TypeswitchCase_0),
                                )
                            } else {
                                Rule::new(
                                    {
                                        vector_Symbol_ptr::__Cr_ctor_T_65955(
                                            t_3.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin_: {
                                                    t_6 = [list, (*this).annotations, element];
                                                    &raw const t_6
                                                }
                                                    as *const *mut Symbol,
                                                __size_: 3,
                                            },
                                        );
                                        t_3.live()
                                    },
                                    Some(Self::MakeExtendedVectorIfAnnotation_TypeswitchCase_0),
                                )
                            },
                        ];
                        t_7.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size_: 2,
                },
            );
        }
        list
    }

    #[inline]
    pub unsafe fn ListAllowIfAnnotation_BitFieldDeclaration(
        this: *mut Self,
        element: *mut Symbol,
        separator: __Cr_optional_15d95<*mut Symbol>,
    ) -> *mut Symbol {
        Grammar::TryOrDefault_e561(
            this as *mut Grammar,
            Self::NonemptyListAllowIfAnnotation_BitFieldDeclaration(this, element, separator),
        )
    }

    #[inline]
    pub unsafe fn ListAllowIfAnnotation_Declaration_ptr(
        this: *mut Self,
        element: *mut Symbol,
        separator: __Cr_optional_15d95<*mut Symbol>,
    ) -> *mut Symbol {
        Grammar::TryOrDefault_0b88(
            this as *mut Grammar,
            Self::NonemptyListAllowIfAnnotation_Declaration_ptr(this, element, separator),
        )
    }

    #[inline]
    pub unsafe fn ListAllowIfAnnotation_Statement_ptr(
        this: *mut Self,
        element: *mut Symbol,
        separator: __Cr_optional_15d95<*mut Symbol>,
    ) -> *mut Symbol {
        Grammar::TryOrDefault_4d4b(
            this as *mut Grammar,
            Self::NonemptyListAllowIfAnnotation_Statement_ptr(this, element, separator),
        )
    }

    #[inline]
    pub unsafe fn ListAllowIfAnnotation_StructFieldExpression(
        this: *mut Self,
        element: *mut Symbol,
        separator: __Cr_optional_15d95<*mut Symbol>,
    ) -> *mut Symbol {
        Grammar::TryOrDefault_27ed(
            this as *mut Grammar,
            Self::NonemptyListAllowIfAnnotation_StructFieldExpression(this, element, separator),
        )
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Grammar::ctor(this as *mut Grammar, &raw mut (*this).file);

        (*this).expression = &raw mut (*this).assignmentExpression;
        {
            let mut t_6 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_1, vector_Symbol_ptr);
            rt::temp!(t_3, basic_string<i8>);
            let mut t_7 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_2, vector_Symbol_ptr);
            rt::temp!(t_5, basic_string<i8>);
            let mut t_8 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_4, vector_Symbol_ptr);
            rt::temp!(t_9, [Rule; 3]);
            Symbol::ctor(
                &raw mut (*this).identifier,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_9.p() = [
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_1.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_6 = [Grammar::Pattern(
                                                    this as *mut Grammar,
                                                    Some(Self::MatchIdentifier),
                                                )];
                                                &raw const t_6
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_1.live()
                                },
                                Some(Grammar::YieldMatchedInput),
                            ),
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_2.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_7 = [Grammar::Token(this as *mut Grammar, {
                                                    <basic_string<i8>>::ctor_0(
                                                        t_3.p(),
                                                        c"runtime".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_3.live()
                                                })];
                                                &raw const t_7
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_2.live()
                                },
                                Some(Grammar::YieldMatchedInput),
                            ),
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_4.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_8 = [Grammar::Token(this as *mut Grammar, {
                                                    <basic_string<i8>>::ctor_0(
                                                        t_5.p(),
                                                        c"type".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_5.live()
                                                })];
                                                &raw const t_8
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_4.live()
                                },
                                Some(Grammar::YieldMatchedInput),
                            ),
                        ];
                        t_9.live()
                    } as *const [Rule; 3] as *const Rule,
                    __size_: 3,
                },
            );
        }

        {
            let mut t_11 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_10, vector_Symbol_ptr);
            rt::temp!(t_12, [Rule; 1]);
            Symbol::ctor(
                &raw mut (*this).name,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_12.p() = [Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_10.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_11 = [&raw mut (*this).identifier];
                                            &raw const t_11
                                        } as *const *mut Symbol,
                                        __size_: 1,
                                    },
                                );
                                t_10.live()
                            },
                            Some(MakeIdentifier),
                        )];
                        t_12.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size_: 1,
                },
            );
        }

        {
            let mut t_14 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_13, vector_Symbol_ptr);
            rt::temp!(t_15, [Rule; 1]);
            Symbol::ctor(
                &raw mut (*this).annotationName,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_15.p() = [Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_13.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_14 =
                                                [Grammar::Pattern(this as *mut Grammar, Some(Self::MatchAnnotation))];
                                            &raw const t_14
                                        } as *const *mut Symbol,
                                        __size_: 1,
                                    },
                                );
                                t_13.live()
                            },
                            Some(MakeIdentifierFromMatchedInput),
                        )];
                        t_15.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size_: 1,
                },
            );
        }

        {
            let mut t_17 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_16, vector_Symbol_ptr);
            rt::temp!(t_18, [Rule; 1]);
            Symbol::ctor(
                &raw mut (*this).intrinsicName,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_18.p() = [Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_16.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_17 = [Grammar::Pattern(
                                                this as *mut Grammar,
                                                Some(Self::MatchIntrinsicName),
                                            )];
                                            &raw const t_17
                                        } as *const *mut Symbol,
                                        __size_: 1,
                                    },
                                );
                                t_16.live()
                            },
                            Some(MakeIdentifierFromMatchedInput),
                        )];
                        t_18.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size_: 1,
                },
            );
        }

        {
            let mut t_20 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_19, vector_Symbol_ptr);
            rt::temp!(t_21, [Rule; 1]);
            Symbol::ctor(
                &raw mut (*this).stringLiteral,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_21.p() = [Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_19.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_20 = [Grammar::Pattern(
                                                this as *mut Grammar,
                                                Some(Self::MatchStringLiteral),
                                            )];
                                            &raw const t_20
                                        } as *const *mut Symbol,
                                        __size_: 1,
                                    },
                                );
                                t_19.live()
                            },
                            Some(Grammar::YieldMatchedInput),
                        )];
                        t_21.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size_: 1,
                },
            );
        }

        {
            let mut t_23 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_22, vector_Symbol_ptr);
            rt::temp!(t_24, [Rule; 1]);
            Symbol::ctor(
                &raw mut (*this).externalString,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_24.p() = [Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_22.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_23 = [&raw mut (*this).stringLiteral];
                                            &raw const t_23
                                        } as *const *mut Symbol,
                                        __size_: 1,
                                    },
                                );
                                t_22.live()
                            },
                            Some(StringLiteralUnquoteAction),
                        )];
                        t_24.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size_: 1,
                },
            );
        }

        {
            let mut t_27 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_25, vector_Symbol_ptr);
            let mut t_28 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_26, vector_Symbol_ptr);
            rt::temp!(t_29, [Rule; 2]);
            Symbol::ctor(
                &raw mut (*this).integerLiteral,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_29.p() = [
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_25.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_27 = [Grammar::Pattern(
                                                    this as *mut Grammar,
                                                    Some(Self::MatchIntegerLiteral),
                                                )];
                                                &raw const t_27
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_25.live()
                                },
                                Some(YieldIntegerLiteral),
                            ),
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_26.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_28 = [Grammar::Pattern(
                                                    this as *mut Grammar,
                                                    Some(Self::MatchHexLiteral),
                                                )];
                                                &raw const t_28
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_26.live()
                                },
                                Some(YieldIntegerLiteral),
                            ),
                        ];
                        t_29.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size_: 2,
                },
            );
        }

        {
            let mut t_31 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_30, vector_Symbol_ptr);
            rt::temp!(t_32, [Rule; 1]);
            Symbol::ctor(
                &raw mut (*this).floatingPointLiteral,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_32.p() = [Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_30.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_31 = [Grammar::Pattern(
                                                this as *mut Grammar,
                                                Some(Self::MatchFloatingPointLiteral),
                                            )];
                                            &raw const t_31
                                        } as *const *mut Symbol,
                                        __size_: 1,
                                    },
                                );
                                t_30.live()
                            },
                            Some(YieldDouble),
                        )];
                        t_32.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size_: 1,
                },
            );
        }

        {
            let mut t_35 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_33, vector_Symbol_ptr);
            let mut t_36 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_34, vector_Symbol_ptr);
            rt::temp!(t_37, [Rule; 2]);
            Symbol::ctor(
                &raw mut (*this).int32Literal,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_37.p() = [
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_33.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_35 = [Grammar::Pattern(
                                                    this as *mut Grammar,
                                                    Some(Self::MatchIntegerLiteral),
                                                )];
                                                &raw const t_35
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_33.live()
                                },
                                Some(YieldInt32),
                            ),
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_34.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_36 = [Grammar::Pattern(
                                                    this as *mut Grammar,
                                                    Some(Self::MatchHexLiteral),
                                                )];
                                                &raw const t_36
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_34.live()
                                },
                                Some(YieldInt32),
                            ),
                        ];
                        t_37.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size_: 2,
                },
            );
        }

        {
            let mut t_41 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_38, vector_Symbol_ptr);
            let mut t_42 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_39, vector_Symbol_ptr);
            let mut t_43 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_40, vector_Symbol_ptr);
            rt::temp!(t_44, [Rule; 3]);
            Symbol::ctor(
                &raw mut (*this).annotationParameter,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_44.p() = [
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_38.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_41 = [&raw mut (*this).identifier];
                                                &raw const t_41
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_38.live()
                                },
                                Some(MakeStringAnnotationParameter),
                            ),
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_39.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_42 = [&raw mut (*this).int32Literal];
                                                &raw const t_42
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_39.live()
                                },
                                Some(MakeIntAnnotationParameter),
                            ),
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_40.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_43 = [&raw mut (*this).externalString];
                                                &raw const t_43
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_40.live()
                                },
                                Some(MakeStringAnnotationParameter),
                            ),
                        ];
                        t_44.live()
                    } as *const [Rule; 3] as *const Rule,
                    __size_: 3,
                },
            );
        }

        {
            rt::temp!(t_46, basic_string<i8>);
            rt::temp!(t_47, basic_string<i8>);
            let mut t_48 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_45, vector_Symbol_ptr);
            rt::temp!(t_49, [Rule; 1]);
            Symbol::ctor(
                &raw mut (*this).annotationParameters,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_49.p() = [Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_45.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_48 = [
                                                Grammar::Token(this as *mut Grammar, {
                                                    <basic_string<i8>>::ctor_0(
                                                        t_46.p(),
                                                        c"(".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_46.live()
                                                }),
                                                &raw mut (*this).annotationParameter,
                                                Grammar::Token(this as *mut Grammar, {
                                                    <basic_string<i8>>::ctor_0(
                                                        t_47.p(),
                                                        c")".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_47.live()
                                                }),
                                            ];
                                            &raw const t_48
                                        } as *const *mut Symbol,
                                        __size_: 3,
                                    },
                                );
                                t_45.live()
                            },
                            Some(DefaultAction),
                        )];
                        t_49.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size_: 1,
                },
            );
        }

        {
            let mut t_51 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_50, vector_Symbol_ptr);
            rt::temp!(t_52, [Rule; 1]);
            Symbol::ctor(
                &raw mut (*this).annotation,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_52.p() = [Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_50.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_51 = [
                                                &raw mut (*this).annotationName,
                                                Grammar::Optional_AnnotationParameter(
                                                    this as *mut Grammar,
                                                    &raw mut (*this).annotationParameters,
                                                ),
                                            ];
                                            &raw const t_51
                                        } as *const *mut Symbol,
                                        __size_: 2,
                                    },
                                );
                                t_50.live()
                            },
                            Some(MakeAnnotation),
                        )];
                        t_52.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size_: 1,
                },
            );
        }

        (*this).annotations = Grammar::List_Annotation(
            this as *mut Grammar,
            &raw mut (*this).annotation,
            __Cr_optional_15d95::<*mut Symbol>::__Cr_new_192e9(),
        );
        {
            rt::temp!(t_54, basic_string<i8>);
            rt::temp!(t_56, basic_string<i8>);
            let mut t_57 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_55, vector_Symbol_ptr);
            let mut t_58 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_53, vector_Symbol_ptr);
            rt::temp!(t_59, [Rule; 1]);
            Symbol::ctor(
                &raw mut (*this).namespaceQualification,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_59.p() = [Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_53.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_58 = [
                                                Grammar::CheckIf(
                                                    this as *mut Grammar,
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_54.p(),
                                                            c"::".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_54.live()
                                                    }),
                                                ),
                                                Grammar::List_string(
                                                    this as *mut Grammar,
                                                    Grammar::Sequence(this as *mut Grammar, {
                                                        vector_Symbol_ptr::__Cr_ctor_T_65955(
                                                            t_55.p(),
                                                            initializer_list::<*mut Symbol> {
                                                                __begin_: {
                                                                    t_57 = [
                                                                        &raw mut (*this).identifier,
                                                                        Grammar::Token(this as *mut Grammar, {
                                                                            <basic_string<i8>>::ctor_0(
                                                                                t_56.p(),
                                                                                c"::".as_ptr(),
                                                                                rt::zeroed!(allocator<i8>),
                                                                            );
                                                                            t_56.live()
                                                                        }),
                                                                    ];
                                                                    &raw const t_57
                                                                }
                                                                    as *const *mut Symbol,
                                                                __size_: 2,
                                                            },
                                                        );
                                                        t_55.live()
                                                    }),
                                                    __Cr_optional_15d95::<*mut Symbol>::__Cr_new_192e9(),
                                                ),
                                            ];
                                            &raw const t_58
                                        } as *const *mut Symbol,
                                        __size_: 2,
                                    },
                                );
                                t_53.live()
                            },
                            Some(MakeNamespaceQualification),
                        )];
                        t_59.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size_: 1,
                },
            );
        }

        (*this).typeList = {
            rt::temp!(t_60, basic_string<i8>);
            Grammar::List_TypeExpression_ptr(
                this as *mut Grammar,
                &raw mut (*this).type_,
                __Cr_optional_15d95::<*mut Symbol>::__Cr_new_T_389_124fd(Grammar::Token(this as *mut Grammar, {
                    <basic_string<i8>>::ctor_0(t_60.p(), c",".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_60.live()
                })),
            )
        };
        {
            rt::temp!(t_64, basic_string<i8>);
            rt::temp!(t_65, basic_string<i8>);
            let mut t_76 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_63, vector_Symbol_ptr);
            rt::temp!(t_67, basic_string<i8>);
            let mut t_77 = rt::room!([*mut Symbol; 4]);
            rt::temp!(t_66, vector_Symbol_ptr);
            rt::temp!(t_69, basic_string<i8>);
            rt::temp!(t_70, basic_string<i8>);
            rt::temp!(t_71, basic_string<i8>);
            rt::temp!(t_72, basic_string<i8>);
            let mut t_78 = rt::room!([*mut Symbol; 6]);
            rt::temp!(t_68, vector_Symbol_ptr);
            rt::temp!(t_74, basic_string<i8>);
            rt::temp!(t_75, basic_string<i8>);
            let mut t_79 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_73, vector_Symbol_ptr);
            rt::temp!(t_61, [Rule; 4]);
            Symbol::ctor(
                &raw mut (*this).simpleType,
                initializer_list::<Rule> {
                    __begin_: {
                        {
                            let a_62 = t_61.p() as *mut Rule;
                            *a_62 = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_63.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_76 = [
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_64.p(),
                                                            c"(".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_64.live()
                                                    }),
                                                    &raw mut (*this).type_,
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_65.p(),
                                                            c")".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_65.live()
                                                    }),
                                                ];
                                                &raw const t_76
                                            }
                                                as *const *mut Symbol,
                                            __size_: 3,
                                        },
                                    );
                                    t_63.live()
                                },
                                Some(DefaultAction),
                            );

                            *a_62.add(1) = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_66.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_77 = [
                                                    &raw mut (*this).namespaceQualification,
                                                    Grammar::CheckIf(
                                                        this as *mut Grammar,
                                                        Grammar::Token(this as *mut Grammar, {
                                                            <basic_string<i8>>::ctor_0(
                                                                t_67.p(),
                                                                c"constexpr".as_ptr(),
                                                                rt::zeroed!(allocator<i8>),
                                                            );
                                                            t_67.live()
                                                        }),
                                                    ),
                                                    &raw mut (*this).identifier,
                                                    Grammar::TryOrDefault_83cd(
                                                        this as *mut Grammar,
                                                        &raw mut (*this).genericSpecializationTypeList,
                                                    ),
                                                ];
                                                &raw const t_77
                                            }
                                                as *const *mut Symbol,
                                            __size_: 4,
                                        },
                                    );
                                    t_66.live()
                                },
                                Some(MakeBasicTypeExpression),
                            );

                            *a_62.add(2) = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_68.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_78 = [
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_69.p(),
                                                            c"builtin".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_69.live()
                                                    }),
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_70.p(),
                                                            c"(".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_70.live()
                                                    }),
                                                    (*this).typeList,
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_71.p(),
                                                            c")".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_71.live()
                                                    }),
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_72.p(),
                                                            c"=>".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_72.live()
                                                    }),
                                                    &raw mut (*this).simpleType,
                                                ];
                                                &raw const t_78
                                            }
                                                as *const *mut Symbol,
                                            __size_: 6,
                                        },
                                    );
                                    t_68.live()
                                },
                                Some(MakeFunctionTypeExpression),
                            );

                            *a_62.add(3) = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_73.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_79 = [
                                                    Grammar::CheckIf(
                                                        this as *mut Grammar,
                                                        Grammar::Token(this as *mut Grammar, {
                                                            <basic_string<i8>>::ctor_0(
                                                                t_74.p(),
                                                                c"const".as_ptr(),
                                                                rt::zeroed!(allocator<i8>),
                                                            );
                                                            t_74.live()
                                                        }),
                                                    ),
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_75.p(),
                                                            c"&".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_75.live()
                                                    }),
                                                    &raw mut (*this).simpleType,
                                                ];
                                                &raw const t_79
                                            }
                                                as *const *mut Symbol,
                                            __size_: 3,
                                        },
                                    );
                                    t_73.live()
                                },
                                Some(MakeReferenceTypeExpression),
                            );
                        }
                        t_61.live()
                    } as *const Rule,
                    __size_: 4,
                },
            );
        }

        {
            let mut t_83 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_80, vector_Symbol_ptr);
            rt::temp!(t_82, basic_string<i8>);
            let mut t_84 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_81, vector_Symbol_ptr);
            rt::temp!(t_85, [Rule; 2]);
            Symbol::ctor(
                &raw mut (*this).type_,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_85.p() = [
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_80.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_83 = [&raw mut (*this).simpleType];
                                                &raw const t_83
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_80.live()
                                },
                                Some(DefaultAction),
                            ),
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_81.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_84 = [
                                                    &raw mut (*this).type_,
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_82.p(),
                                                            c"|".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_82.live()
                                                    }),
                                                    &raw mut (*this).simpleType,
                                                ];
                                                &raw const t_84
                                            }
                                                as *const *mut Symbol,
                                            __size_: 3,
                                        },
                                    );
                                    t_81.live()
                                },
                                Some(MakeUnionTypeExpression),
                            ),
                        ];
                        t_85.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size_: 2,
                },
            );
        }

        {
            rt::temp!(t_87, basic_string<i8>);
            rt::temp!(t_88, basic_string<i8>);
            rt::temp!(t_90, basic_string<i8>);
            let mut t_91 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_89, vector_Symbol_ptr);
            let mut t_92 = rt::room!([*mut Symbol; 4]);
            rt::temp!(t_86, vector_Symbol_ptr);
            rt::temp!(t_93, [Rule; 1]);
            Symbol::ctor(
                &raw mut (*this).genericParameter,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_93.p() = [Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_86.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_92 = [
                                                &raw mut (*this).name,
                                                Grammar::Token(this as *mut Grammar, {
                                                    <basic_string<i8>>::ctor_0(
                                                        t_87.p(),
                                                        c":".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_87.live()
                                                }),
                                                Grammar::Token(this as *mut Grammar, {
                                                    <basic_string<i8>>::ctor_0(
                                                        t_88.p(),
                                                        c"type".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_88.live()
                                                }),
                                                Grammar::Optional_TypeExpression_ptr(
                                                    this as *mut Grammar,
                                                    Grammar::Sequence(this as *mut Grammar, {
                                                        vector_Symbol_ptr::__Cr_ctor_T_65955(
                                                            t_89.p(),
                                                            initializer_list::<*mut Symbol> {
                                                                __begin_: {
                                                                    t_91 = [
                                                                        Grammar::Token(this as *mut Grammar, {
                                                                            <basic_string<i8>>::ctor_0(
                                                                                t_90.p(),
                                                                                c"extends".as_ptr(),
                                                                                rt::zeroed!(allocator<i8>),
                                                                            );
                                                                            t_90.live()
                                                                        }),
                                                                        &raw mut (*this).type_,
                                                                    ];
                                                                    &raw const t_91
                                                                }
                                                                    as *const *mut Symbol,
                                                                __size_: 2,
                                                            },
                                                        );
                                                        t_89.live()
                                                    }),
                                                ),
                                            ];
                                            &raw const t_92
                                        } as *const *mut Symbol,
                                        __size_: 4,
                                    },
                                );
                                t_86.live()
                            },
                            Some(MakeGenericParameter),
                        )];
                        t_93.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size_: 1,
                },
            );
        }

        {
            rt::temp!(t_95, basic_string<i8>);
            rt::temp!(t_96, basic_string<i8>);
            rt::temp!(t_97, basic_string<i8>);
            let mut t_98 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_94, vector_Symbol_ptr);
            rt::temp!(t_99, [Rule; 1]);
            Symbol::ctor(
                &raw mut (*this).genericParameters,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_99.p() = [Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_94.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_98 = [
                                                Grammar::Token(this as *mut Grammar, {
                                                    <basic_string<i8>>::ctor_0(
                                                        t_95.p(),
                                                        c"<".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_95.live()
                                                }),
                                                Grammar::List_GenericParameter(
                                                    this as *mut Grammar,
                                                    &raw mut (*this).genericParameter,
                                                    __Cr_optional_15d95::<*mut Symbol>::__Cr_new_T_389_124fd(
                                                        Grammar::Token(this as *mut Grammar, {
                                                            <basic_string<i8>>::ctor_0(
                                                                t_96.p(),
                                                                c",".as_ptr(),
                                                                rt::zeroed!(allocator<i8>),
                                                            );
                                                            t_96.live()
                                                        }),
                                                    ),
                                                ),
                                                Grammar::Token(this as *mut Grammar, {
                                                    <basic_string<i8>>::ctor_0(
                                                        t_97.p(),
                                                        c">".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_97.live()
                                                }),
                                            ];
                                            &raw const t_98
                                        } as *const *mut Symbol,
                                        __size_: 3,
                                    },
                                );
                                t_94.live()
                            },
                            Some(DefaultAction),
                        )];
                        t_99.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size_: 1,
                },
            );
        }

        {
            rt::temp!(t_101, basic_string<i8>);
            rt::temp!(t_102, basic_string<i8>);
            let mut t_103 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_100, vector_Symbol_ptr);
            rt::temp!(t_104, [Rule; 1]);
            Symbol::ctor(
                &raw mut (*this).genericSpecializationTypeList,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_104.p() = [Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_100.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_103 = [
                                                Grammar::Token(this as *mut Grammar, {
                                                    <basic_string<i8>>::ctor_0(
                                                        t_101.p(),
                                                        c"<".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_101.live()
                                                }),
                                                (*this).typeList,
                                                Grammar::Token(this as *mut Grammar, {
                                                    <basic_string<i8>>::ctor_0(
                                                        t_102.p(),
                                                        c">".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_102.live()
                                                }),
                                            ];
                                            &raw const t_103
                                        } as *const *mut Symbol,
                                        __size_: 3,
                                    },
                                );
                                t_100.live()
                            },
                            Some(DefaultAction),
                        )];
                        t_104.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size_: 1,
                },
            );
        }

        (*this).optionalGenericParameters =
            Grammar::Optional_vector_TypeExpression_ptr(this as *mut Grammar, &raw mut (*this).genericParameters);
        {
            rt::temp!(t_106, basic_string<i8>);
            rt::temp!(t_108, [basic_string<i8>; 2]);
            rt::temp!(t_107, vector_string);
            rt::temp!(t_110, basic_string<i8>);
            rt::temp!(t_111, basic_string<i8>);
            let mut t_112 = rt::room!([*mut Symbol; 4]);
            rt::temp!(t_105, vector_Symbol_ptr);
            rt::temp!(t_113, [Rule; 1]);
            Symbol::ctor(
                &raw mut (*this).implicitParameterList,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_113.p() = [Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_105.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_112 = [
                                                Grammar::Token(this as *mut Grammar, {
                                                    <basic_string<i8>>::ctor_0(
                                                        t_106.p(),
                                                        c"(".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_106.live()
                                                }),
                                                Self::OneOf(this, {
                                                    vector_string::__Cr_ctor_initializer_list_string_bb016(
                                                        t_107.p(),
                                                        initializer_list::<basic_string<i8>> {
                                                            __begin_: {
                                                                {
                                                                    let a_109 = t_108.p() as *mut basic_string<i8>;
                                                                    <basic_string<i8>>::ctor_0(
                                                                        a_109,
                                                                        c"implicit".as_ptr(),
                                                                        rt::zeroed!(allocator<i8>),
                                                                    );

                                                                    <basic_string<i8>>::ctor_0(
                                                                        a_109.add(1),
                                                                        c"js-implicit".as_ptr(),
                                                                        rt::zeroed!(allocator<i8>),
                                                                    );
                                                                }
                                                                t_108.live()
                                                            }
                                                                as *const basic_string<i8>,
                                                            __size_: 2,
                                                        },
                                                    );
                                                    t_107.live()
                                                }),
                                                Grammar::List_NameAndTypeExpression(
                                                    this as *mut Grammar,
                                                    &raw mut (*this).nameAndType,
                                                    __Cr_optional_15d95::<*mut Symbol>::__Cr_new_T_389_124fd(
                                                        Grammar::Token(this as *mut Grammar, {
                                                            <basic_string<i8>>::ctor_0(
                                                                t_110.p(),
                                                                c",".as_ptr(),
                                                                rt::zeroed!(allocator<i8>),
                                                            );
                                                            t_110.live()
                                                        }),
                                                    ),
                                                ),
                                                Grammar::Token(this as *mut Grammar, {
                                                    <basic_string<i8>>::ctor_0(
                                                        t_111.p(),
                                                        c")".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_111.live()
                                                }),
                                            ];
                                            &raw const t_112
                                        } as *const *mut Symbol,
                                        __size_: 4,
                                    },
                                );
                                t_105.live()
                            },
                            Some(MakeImplicitParameterList),
                        )];
                        t_113.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size_: 1,
                },
            );
        }

        (*this).optionalImplicitParameterList =
            Grammar::Optional_ImplicitParameters(this as *mut Grammar, &raw mut (*this).implicitParameterList);
        {
            rt::temp!(t_115, basic_string<i8>);
            rt::temp!(t_117, basic_string<i8>);
            let mut t_123 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_116, vector_Symbol_ptr);
            rt::temp!(t_118, basic_string<i8>);
            rt::temp!(t_119, basic_string<i8>);
            let mut t_124 = rt::room!([*mut Symbol; 5]);
            rt::temp!(t_114, vector_Symbol_ptr);
            rt::temp!(t_121, basic_string<i8>);
            rt::temp!(t_122, basic_string<i8>);
            let mut t_125 = rt::room!([*mut Symbol; 4]);
            rt::temp!(t_120, vector_Symbol_ptr);
            rt::temp!(t_126, [Rule; 2]);
            Symbol::ctor(
                &raw mut (*this).typeListMaybeVarArgs,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_126.p() = [
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_114.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_124 = [
                                                    (*this).optionalImplicitParameterList,
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_115.p(),
                                                            c"(".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_115.live()
                                                    }),
                                                    Grammar::List_TypeExpression_ptr(
                                                        this as *mut Grammar,
                                                        Grammar::Sequence(this as *mut Grammar, {
                                                            vector_Symbol_ptr::__Cr_ctor_T_65955(
                                                                t_116.p(),
                                                                initializer_list::<*mut Symbol> {
                                                                    __begin_: {
                                                                        t_123 = [
                                                                            &raw mut (*this).type_,
                                                                            Grammar::Token(this as *mut Grammar, {
                                                                                <basic_string<i8>>::ctor_0(
                                                                                    t_117.p(),
                                                                                    c",".as_ptr(),
                                                                                    rt::zeroed!(allocator<i8>),
                                                                                );
                                                                                t_117.live()
                                                                            }),
                                                                        ];
                                                                        &raw const t_123
                                                                    }
                                                                        as *const *mut Symbol,
                                                                    __size_: 2,
                                                                },
                                                            );
                                                            t_116.live()
                                                        }),
                                                        __Cr_optional_15d95::<*mut Symbol>::__Cr_new_192e9(),
                                                    ),
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_118.p(),
                                                            c"...".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_118.live()
                                                    }),
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_119.p(),
                                                            c")".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_119.live()
                                                    }),
                                                ];
                                                &raw const t_124
                                            }
                                                as *const *mut Symbol,
                                            __size_: 5,
                                        },
                                    );
                                    t_114.live()
                                },
                                Some(MakeParameterList_1_0),
                            ),
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_120.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_125 = [
                                                    (*this).optionalImplicitParameterList,
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_121.p(),
                                                            c"(".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_121.live()
                                                    }),
                                                    (*this).typeList,
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_122.p(),
                                                            c")".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_122.live()
                                                    }),
                                                ];
                                                &raw const t_125
                                            }
                                                as *const *mut Symbol,
                                            __size_: 4,
                                        },
                                    );
                                    t_120.live()
                                },
                                Some(MakeParameterList_0_0),
                            ),
                        ];
                        t_126.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size_: 2,
                },
            );
        }

        {
            rt::temp!(t_129, basic_string<i8>);
            rt::temp!(t_130, basic_string<i8>);
            let mut t_131 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_128, vector_Symbol_ptr);
            let mut t_132 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_127, vector_Symbol_ptr);
            rt::temp!(t_133, [Rule; 1]);
            Symbol::ctor(
                &raw mut (*this).labelParameter,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_133.p() = [Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_127.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_132 = [
                                                &raw mut (*this).name,
                                                Grammar::TryOrDefault_83cd(
                                                    this as *mut Grammar,
                                                    Grammar::Sequence(this as *mut Grammar, {
                                                        vector_Symbol_ptr::__Cr_ctor_T_65955(
                                                            t_128.p(),
                                                            initializer_list::<*mut Symbol> {
                                                                __begin_: {
                                                                    t_131 = [
                                                                        Grammar::Token(this as *mut Grammar, {
                                                                            <basic_string<i8>>::ctor_0(
                                                                                t_129.p(),
                                                                                c"(".as_ptr(),
                                                                                rt::zeroed!(allocator<i8>),
                                                                            );
                                                                            t_129.live()
                                                                        }),
                                                                        (*this).typeList,
                                                                        Grammar::Token(this as *mut Grammar, {
                                                                            <basic_string<i8>>::ctor_0(
                                                                                t_130.p(),
                                                                                c")".as_ptr(),
                                                                                rt::zeroed!(allocator<i8>),
                                                                            );
                                                                            t_130.live()
                                                                        }),
                                                                    ];
                                                                    &raw const t_131
                                                                }
                                                                    as *const *mut Symbol,
                                                                __size_: 3,
                                                            },
                                                        );
                                                        t_128.live()
                                                    }),
                                                ),
                                            ];
                                            &raw const t_132
                                        } as *const *mut Symbol,
                                        __size_: 2,
                                    },
                                );
                                t_127.live()
                            },
                            Some(MakeLabelAndTypes),
                        )];
                        t_133.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size_: 1,
                },
            );
        }

        {
            rt::temp!(t_135, basic_string<i8>);
            let mut t_136 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_134, vector_Symbol_ptr);
            rt::temp!(t_137, vector_Symbol_ptr);
            rt::temp!(t_138, [Rule; 2]);
            Symbol::ctor(
                &raw mut (*this).returnType,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_138.p() = [
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_134.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_136 = [
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_135.p(),
                                                            c":".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_135.live()
                                                    }),
                                                    &raw mut (*this).type_,
                                                ];
                                                &raw const t_136
                                            }
                                                as *const *mut Symbol,
                                            __size_: 2,
                                        },
                                    );
                                    t_134.live()
                                },
                                Some(DefaultAction),
                            ),
                            Rule::new(
                                {
                                    *t_137.p() = vector_Symbol_ptr::new();
                                    t_137.live()
                                },
                                Some(DeprecatedMakeVoidType),
                            ),
                        ];
                        t_138.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size_: 2,
                },
            );
        }

        (*this).optionalLabelList = {
            rt::temp!(t_140, basic_string<i8>);
            rt::temp!(t_141, basic_string<i8>);
            let mut t_142 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_139, vector_Symbol_ptr);
            Grammar::TryOrDefault_d8aa(
                this as *mut Grammar,
                Grammar::Sequence(this as *mut Grammar, {
                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                        t_139.p(),
                        initializer_list::<*mut Symbol> {
                            __begin_: {
                                t_142 = [
                                    Grammar::Token(this as *mut Grammar, {
                                        <basic_string<i8>>::ctor_0(
                                            t_140.p(),
                                            c"labels".as_ptr(),
                                            rt::zeroed!(allocator<i8>),
                                        );
                                        t_140.live()
                                    }),
                                    Grammar::NonemptyList_LabelAndTypes(
                                        this as *mut Grammar,
                                        &raw mut (*this).labelParameter,
                                        __Cr_optional_15d95::<*mut Symbol>::__Cr_new_T_389_124fd(Grammar::Token(
                                            this as *mut Grammar,
                                            {
                                                <basic_string<i8>>::ctor_0(
                                                    t_141.p(),
                                                    c",".as_ptr(),
                                                    rt::zeroed!(allocator<i8>),
                                                );
                                                t_141.live()
                                            },
                                        )),
                                    ),
                                ];
                                &raw const t_142
                            } as *const *mut Symbol,
                            __size_: 2,
                        },
                    );
                    t_139.live()
                }),
            )
        };
        (*this).optionalOtherwise = {
            rt::temp!(t_144, basic_string<i8>);
            rt::temp!(t_145, basic_string<i8>);
            let mut t_146 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_143, vector_Symbol_ptr);
            Grammar::TryOrDefault_4d4b(
                this as *mut Grammar,
                Grammar::Sequence(this as *mut Grammar, {
                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                        t_143.p(),
                        initializer_list::<*mut Symbol> {
                            __begin_: {
                                t_146 = [
                                    Grammar::Token(this as *mut Grammar, {
                                        <basic_string<i8>>::ctor_0(
                                            t_144.p(),
                                            c"otherwise".as_ptr(),
                                            rt::zeroed!(allocator<i8>),
                                        );
                                        t_144.live()
                                    }),
                                    Grammar::NonemptyList_Statement_ptr(
                                        this as *mut Grammar,
                                        &raw mut (*this).atomarStatement,
                                        __Cr_optional_15d95::<*mut Symbol>::__Cr_new_T_389_124fd(Grammar::Token(
                                            this as *mut Grammar,
                                            {
                                                <basic_string<i8>>::ctor_0(
                                                    t_145.p(),
                                                    c",".as_ptr(),
                                                    rt::zeroed!(allocator<i8>),
                                                );
                                                t_145.live()
                                            },
                                        )),
                                    ),
                                ];
                                &raw const t_146
                            } as *const *mut Symbol,
                            __size_: 2,
                        },
                    );
                    t_143.live()
                }),
            )
        };
        {
            rt::temp!(t_148, basic_string<i8>);
            let mut t_149 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_147, vector_Symbol_ptr);
            rt::temp!(t_150, [Rule; 1]);
            Symbol::ctor(
                &raw mut (*this).nameAndType,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_150.p() = [Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_147.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_149 = [
                                                &raw mut (*this).name,
                                                Grammar::Token(this as *mut Grammar, {
                                                    <basic_string<i8>>::ctor_0(
                                                        t_148.p(),
                                                        c":".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_148.live()
                                                }),
                                                &raw mut (*this).type_,
                                            ];
                                            &raw const t_149
                                        } as *const *mut Symbol,
                                        __size_: 3,
                                    },
                                );
                                t_147.live()
                            },
                            Some(MakeNameAndType),
                        )];
                        t_150.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size_: 1,
                },
            );
        }

        (*this).optionalArraySpecifier = {
            rt::temp!(t_152, basic_string<i8>);
            rt::temp!(t_153, basic_string<i8>);
            let mut t_154 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_151, vector_Symbol_ptr);
            Grammar::Optional_Expression_ptr(
                this as *mut Grammar,
                Grammar::Sequence(this as *mut Grammar, {
                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                        t_151.p(),
                        initializer_list::<*mut Symbol> {
                            __begin_: {
                                t_154 = [
                                    Grammar::Token(this as *mut Grammar, {
                                        <basic_string<i8>>::ctor_0(
                                            t_152.p(),
                                            c"[".as_ptr(),
                                            rt::zeroed!(allocator<i8>),
                                        );
                                        t_152.live()
                                    }),
                                    (*this).expression,
                                    Grammar::Token(this as *mut Grammar, {
                                        <basic_string<i8>>::ctor_0(
                                            t_153.p(),
                                            c"]".as_ptr(),
                                            rt::zeroed!(allocator<i8>),
                                        );
                                        t_153.live()
                                    }),
                                ];
                                &raw const t_154
                            } as *const *mut Symbol,
                            __size_: 3,
                        },
                    );
                    t_151.live()
                }),
            )
        };
        {
            rt::temp!(t_156, basic_string<i8>);
            rt::temp!(t_157, basic_string<i8>);
            rt::temp!(t_158, basic_string<i8>);
            rt::temp!(t_159, basic_string<i8>);
            rt::temp!(t_160, basic_string<i8>);
            let mut t_161 = rt::room!([*mut Symbol; 9]);
            rt::temp!(t_155, vector_Symbol_ptr);
            rt::temp!(t_162, [Rule; 1]);
            Symbol::ctor(
                &raw mut (*this).classField,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_162.p() = [Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_155.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_161 = [
                                                (*this).annotations,
                                                Grammar::CheckIf(
                                                    this as *mut Grammar,
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_156.p(),
                                                            c"weak".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_156.live()
                                                    }),
                                                ),
                                                Grammar::CheckIf(
                                                    this as *mut Grammar,
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_157.p(),
                                                            c"const".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_157.live()
                                                    }),
                                                ),
                                                &raw mut (*this).name,
                                                Grammar::CheckIf(
                                                    this as *mut Grammar,
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_158.p(),
                                                            c"?".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_158.live()
                                                    }),
                                                ),
                                                (*this).optionalArraySpecifier,
                                                Grammar::Token(this as *mut Grammar, {
                                                    <basic_string<i8>>::ctor_0(
                                                        t_159.p(),
                                                        c":".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_159.live()
                                                }),
                                                &raw mut (*this).type_,
                                                Grammar::Token(this as *mut Grammar, {
                                                    <basic_string<i8>>::ctor_0(
                                                        t_160.p(),
                                                        c";".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_160.live()
                                                }),
                                            ];
                                            &raw const t_161
                                        } as *const *mut Symbol,
                                        __size_: 9,
                                    },
                                );
                                t_155.live()
                            },
                            Some(MakeClassField),
                        )];
                        t_162.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size_: 1,
                },
            );
        }

        {
            rt::temp!(t_164, basic_string<i8>);
            rt::temp!(t_165, basic_string<i8>);
            rt::temp!(t_166, basic_string<i8>);
            let mut t_167 = rt::room!([*mut Symbol; 5]);
            rt::temp!(t_163, vector_Symbol_ptr);
            rt::temp!(t_168, [Rule; 1]);
            Symbol::ctor(
                &raw mut (*this).structField,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_168.p() = [Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_163.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_167 = [
                                                Grammar::CheckIf(
                                                    this as *mut Grammar,
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_164.p(),
                                                            c"const".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_164.live()
                                                    }),
                                                ),
                                                &raw mut (*this).name,
                                                Grammar::Token(this as *mut Grammar, {
                                                    <basic_string<i8>>::ctor_0(
                                                        t_165.p(),
                                                        c":".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_165.live()
                                                }),
                                                &raw mut (*this).type_,
                                                Grammar::Token(this as *mut Grammar, {
                                                    <basic_string<i8>>::ctor_0(
                                                        t_166.p(),
                                                        c";".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_166.live()
                                                }),
                                            ];
                                            &raw const t_167
                                        } as *const *mut Symbol,
                                        __size_: 5,
                                    },
                                );
                                t_163.live()
                            },
                            Some(MakeStructField),
                        )];
                        t_168.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size_: 1,
                },
            );
        }

        {
            rt::temp!(t_170, basic_string<i8>);
            rt::temp!(t_171, basic_string<i8>);
            rt::temp!(t_172, basic_string<i8>);
            rt::temp!(t_174, basic_string<i8>);
            let mut t_176 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_173, vector_Symbol_ptr);
            rt::temp!(t_175, basic_string<i8>);
            let mut t_177 = rt::room!([*mut Symbol; 8]);
            rt::temp!(t_169, vector_Symbol_ptr);
            rt::temp!(t_178, [Rule; 1]);
            Symbol::ctor(
                &raw mut (*this).bitFieldDeclaration,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_178.p() = [Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_169.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_177 = [
                                                &raw mut (*this).name,
                                                Grammar::Token(this as *mut Grammar, {
                                                    <basic_string<i8>>::ctor_0(
                                                        t_170.p(),
                                                        c":".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_170.live()
                                                }),
                                                &raw mut (*this).type_,
                                                Grammar::Token(this as *mut Grammar, {
                                                    <basic_string<i8>>::ctor_0(
                                                        t_171.p(),
                                                        c":".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_171.live()
                                                }),
                                                &raw mut (*this).int32Literal,
                                                Grammar::Token(this as *mut Grammar, {
                                                    <basic_string<i8>>::ctor_0(
                                                        t_172.p(),
                                                        c"bit".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_172.live()
                                                }),
                                                Grammar::Optional_i32(
                                                    this as *mut Grammar,
                                                    Grammar::Sequence(this as *mut Grammar, {
                                                        vector_Symbol_ptr::__Cr_ctor_T_65955(
                                                            t_173.p(),
                                                            initializer_list::<*mut Symbol> {
                                                                __begin_: {
                                                                    t_176 = [
                                                                        Grammar::Token(this as *mut Grammar, {
                                                                            <basic_string<i8>>::ctor_0(
                                                                                t_174.p(),
                                                                                c"at".as_ptr(),
                                                                                rt::zeroed!(allocator<i8>),
                                                                            );
                                                                            t_174.live()
                                                                        }),
                                                                        &raw mut (*this).int32Literal,
                                                                    ];
                                                                    &raw const t_176
                                                                }
                                                                    as *const *mut Symbol,
                                                                __size_: 2,
                                                            },
                                                        );
                                                        t_173.live()
                                                    }),
                                                ),
                                                Grammar::Token(this as *mut Grammar, {
                                                    <basic_string<i8>>::ctor_0(
                                                        t_175.p(),
                                                        c";".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_175.live()
                                                }),
                                            ];
                                            &raw const t_177
                                        } as *const *mut Symbol,
                                        __size_: 8,
                                    },
                                );
                                t_169.live()
                            },
                            Some(MakeBitFieldDeclaration),
                        )];
                        t_178.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size_: 1,
                },
            );
        }

        {
            rt::temp!(t_180, basic_string<i8>);
            rt::temp!(t_181, basic_string<i8>);
            rt::temp!(t_182, basic_string<i8>);
            let mut t_183 = rt::room!([*mut Symbol; 4]);
            rt::temp!(t_179, vector_Symbol_ptr);
            rt::temp!(t_184, [Rule; 1]);
            Symbol::ctor(
                &raw mut (*this).parameterListNoVararg,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_184.p() = [Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_179.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_183 = [
                                                (*this).optionalImplicitParameterList,
                                                Grammar::Token(this as *mut Grammar, {
                                                    <basic_string<i8>>::ctor_0(
                                                        t_180.p(),
                                                        c"(".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_180.live()
                                                }),
                                                Grammar::List_NameAndTypeExpression(
                                                    this as *mut Grammar,
                                                    &raw mut (*this).nameAndType,
                                                    __Cr_optional_15d95::<*mut Symbol>::__Cr_new_T_389_124fd(
                                                        Grammar::Token(this as *mut Grammar, {
                                                            <basic_string<i8>>::ctor_0(
                                                                t_181.p(),
                                                                c",".as_ptr(),
                                                                rt::zeroed!(allocator<i8>),
                                                            );
                                                            t_181.live()
                                                        }),
                                                    ),
                                                ),
                                                Grammar::Token(this as *mut Grammar, {
                                                    <basic_string<i8>>::ctor_0(
                                                        t_182.p(),
                                                        c")".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_182.live()
                                                }),
                                            ];
                                            &raw const t_183
                                        } as *const *mut Symbol,
                                        __size_: 4,
                                    },
                                );
                                t_179.live()
                            },
                            Some(MakeParameterList_0_1),
                        )];
                        t_184.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size_: 1,
                },
            );
        }

        {
            let mut t_192 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_185, vector_Symbol_ptr);
            rt::temp!(t_187, basic_string<i8>);
            rt::temp!(t_189, basic_string<i8>);
            let mut t_193 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_188, vector_Symbol_ptr);
            rt::temp!(t_190, basic_string<i8>);
            rt::temp!(t_191, basic_string<i8>);
            let mut t_194 = rt::room!([*mut Symbol; 6]);
            rt::temp!(t_186, vector_Symbol_ptr);
            rt::temp!(t_195, [Rule; 2]);
            Symbol::ctor(
                &raw mut (*this).parameterListAllowVararg,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_195.p() = [
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_185.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_192 = [&raw mut (*this).parameterListNoVararg];
                                                &raw const t_192
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_185.live()
                                },
                                Some(DefaultAction),
                            ),
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_186.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_194 = [
                                                    (*this).optionalImplicitParameterList,
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_187.p(),
                                                            c"(".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_187.live()
                                                    }),
                                                    Grammar::List_NameAndTypeExpression(
                                                        this as *mut Grammar,
                                                        Grammar::Sequence(this as *mut Grammar, {
                                                            vector_Symbol_ptr::__Cr_ctor_T_65955(
                                                                t_188.p(),
                                                                initializer_list::<*mut Symbol> {
                                                                    __begin_: {
                                                                        t_193 = [
                                                                            &raw mut (*this).nameAndType,
                                                                            Grammar::Token(this as *mut Grammar, {
                                                                                <basic_string<i8>>::ctor_0(
                                                                                    t_189.p(),
                                                                                    c",".as_ptr(),
                                                                                    rt::zeroed!(allocator<i8>),
                                                                                );
                                                                                t_189.live()
                                                                            }),
                                                                        ];
                                                                        &raw const t_193
                                                                    }
                                                                        as *const *mut Symbol,
                                                                    __size_: 2,
                                                                },
                                                            );
                                                            t_188.live()
                                                        }),
                                                        __Cr_optional_15d95::<*mut Symbol>::__Cr_new_192e9(),
                                                    ),
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_190.p(),
                                                            c"...".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_190.live()
                                                    }),
                                                    &raw mut (*this).identifier,
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_191.p(),
                                                            c")".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_191.live()
                                                    }),
                                                ];
                                                &raw const t_194
                                            }
                                                as *const *mut Symbol,
                                            __size_: 6,
                                        },
                                    );
                                    t_186.live()
                                },
                                Some(MakeParameterList_1_1),
                            ),
                        ];
                        t_195.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size_: 2,
                },
            );
        }

        {
            rt::temp!(t_197, basic_string<i8>);
            let mut t_200 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_196, vector_Symbol_ptr);
            rt::temp!(t_199, basic_string<i8>);
            let mut t_201 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_198, vector_Symbol_ptr);
            rt::temp!(t_202, [Rule; 2]);
            Symbol::ctor(
                &raw mut (*this).incrementDecrementOperator,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_202.p() = [
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_196.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_200 = [Grammar::Token(this as *mut Grammar, {
                                                    <basic_string<i8>>::ctor_0(
                                                        t_197.p(),
                                                        c"++".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_197.live()
                                                })];
                                                &raw const t_200
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_196.live()
                                },
                                Some(Grammar::YieldIntegralConstant_IncrementDecrementOperator_0),
                            ),
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_198.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_201 = [Grammar::Token(this as *mut Grammar, {
                                                    <basic_string<i8>>::ctor_0(
                                                        t_199.p(),
                                                        c"--".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_199.live()
                                                })];
                                                &raw const t_201
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_198.live()
                                },
                                Some(Grammar::YieldIntegralConstant_IncrementDecrementOperator_1),
                            ),
                        ];
                        t_202.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size_: 2,
                },
            );
        }

        {
            let mut t_204 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_203, vector_Symbol_ptr);
            rt::temp!(t_205, [Rule; 1]);
            Symbol::ctor(
                &raw mut (*this).identifierExpression,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_205.p() = [Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_203.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_204 = [
                                                &raw mut (*this).namespaceQualification,
                                                &raw mut (*this).name,
                                                Grammar::TryOrDefault_83cd(
                                                    this as *mut Grammar,
                                                    &raw mut (*this).genericSpecializationTypeList,
                                                ),
                                            ];
                                            &raw const t_204
                                        } as *const *mut Symbol,
                                        __size_: 3,
                                    },
                                );
                                t_203.live()
                            },
                            Some(MakeIdentifierExpression),
                        )];
                        t_205.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size_: 1,
                },
            );
        }

        {
            rt::temp!(t_207, basic_string<i8>);
            rt::temp!(t_208, basic_string<i8>);
            rt::temp!(t_209, basic_string<i8>);
            let mut t_210 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_206, vector_Symbol_ptr);
            rt::temp!(t_211, [Rule; 1]);
            Symbol::ctor(
                &raw mut (*this).argumentList,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_211.p() = [Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_206.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_210 = [
                                                Grammar::Token(this as *mut Grammar, {
                                                    <basic_string<i8>>::ctor_0(
                                                        t_207.p(),
                                                        c"(".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_207.live()
                                                }),
                                                Grammar::List_Expression_ptr(
                                                    this as *mut Grammar,
                                                    (*this).expression,
                                                    __Cr_optional_15d95::<*mut Symbol>::__Cr_new_T_389_124fd(
                                                        Grammar::Token(this as *mut Grammar, {
                                                            <basic_string<i8>>::ctor_0(
                                                                t_208.p(),
                                                                c",".as_ptr(),
                                                                rt::zeroed!(allocator<i8>),
                                                            );
                                                            t_208.live()
                                                        }),
                                                    ),
                                                ),
                                                Grammar::Token(this as *mut Grammar, {
                                                    <basic_string<i8>>::ctor_0(
                                                        t_209.p(),
                                                        c")".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_209.live()
                                                }),
                                            ];
                                            &raw const t_210
                                        } as *const *mut Symbol,
                                        __size_: 3,
                                    },
                                );
                                t_206.live()
                            },
                            Some(DefaultAction),
                        )];
                        t_211.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size_: 1,
                },
            );
        }

        {
            let mut t_213 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_212, vector_Symbol_ptr);
            rt::temp!(t_214, [Rule; 1]);
            Symbol::ctor(
                &raw mut (*this).callExpression,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_214.p() = [Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_212.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_213 = [
                                                &raw mut (*this).identifierExpression,
                                                &raw mut (*this).argumentList,
                                                (*this).optionalOtherwise,
                                            ];
                                            &raw const t_213
                                        } as *const *mut Symbol,
                                        __size_: 3,
                                    },
                                );
                                t_212.live()
                            },
                            Some(MakeCall),
                        )];
                        t_214.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size_: 1,
                },
            );
        }

        {
            rt::temp!(t_216, basic_string<i8>);
            let mut t_217 = rt::room!([*mut Symbol; 5]);
            rt::temp!(t_215, vector_Symbol_ptr);
            rt::temp!(t_218, [Rule; 1]);
            Symbol::ctor(
                &raw mut (*this).callMethodExpression,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_218.p() = [Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_215.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_217 = [
                                                &raw mut (*this).primaryExpression,
                                                Grammar::Token(this as *mut Grammar, {
                                                    <basic_string<i8>>::ctor_0(
                                                        t_216.p(),
                                                        c".".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_216.live()
                                                }),
                                                &raw mut (*this).name,
                                                &raw mut (*this).argumentList,
                                                (*this).optionalOtherwise,
                                            ];
                                            &raw const t_217
                                        } as *const *mut Symbol,
                                        __size_: 5,
                                    },
                                );
                                t_215.live()
                            },
                            Some(MakeMethodCall),
                        )];
                        t_218.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size_: 1,
                },
            );
        }

        {
            rt::temp!(t_220, basic_string<i8>);
            let mut t_222 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_219, vector_Symbol_ptr);
            let mut t_223 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_221, vector_Symbol_ptr);
            rt::temp!(t_224, [Rule; 2]);
            Symbol::ctor(
                &raw mut (*this).namedExpression,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_224.p() = [
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_219.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_222 = [
                                                    &raw mut (*this).name,
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_220.p(),
                                                            c":".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_220.live()
                                                    }),
                                                    (*this).expression,
                                                ];
                                                &raw const t_222
                                            }
                                                as *const *mut Symbol,
                                            __size_: 3,
                                        },
                                    );
                                    t_219.live()
                                },
                                Some(MakeNameAndExpression),
                            ),
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_221.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_223 = [(*this).expression];
                                                &raw const t_223
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_221.live()
                                },
                                Some(MakeNameAndExpressionFromExpression),
                            ),
                        ];
                        t_224.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size_: 2,
                },
            );
        }

        {
            rt::temp!(t_226, basic_string<i8>);
            rt::temp!(t_227, basic_string<i8>);
            rt::temp!(t_228, basic_string<i8>);
            let mut t_229 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_225, vector_Symbol_ptr);
            rt::temp!(t_230, [Rule; 1]);
            Symbol::ctor(
                &raw mut (*this).initializerList,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_230.p() = [Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_225.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_229 = [
                                                Grammar::Token(this as *mut Grammar, {
                                                    <basic_string<i8>>::ctor_0(
                                                        t_226.p(),
                                                        c"{".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_226.live()
                                                }),
                                                Grammar::List_NameAndExpression(
                                                    this as *mut Grammar,
                                                    &raw mut (*this).namedExpression,
                                                    __Cr_optional_15d95::<*mut Symbol>::__Cr_new_T_389_124fd(
                                                        Grammar::Token(this as *mut Grammar, {
                                                            <basic_string<i8>>::ctor_0(
                                                                t_227.p(),
                                                                c",".as_ptr(),
                                                                rt::zeroed!(allocator<i8>),
                                                            );
                                                            t_227.live()
                                                        }),
                                                    ),
                                                ),
                                                Grammar::Token(this as *mut Grammar, {
                                                    <basic_string<i8>>::ctor_0(
                                                        t_228.p(),
                                                        c"}".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_228.live()
                                                }),
                                            ];
                                            &raw const t_229
                                        } as *const *mut Symbol,
                                        __size_: 3,
                                    },
                                );
                                t_225.live()
                            },
                            Some(DefaultAction),
                        )];
                        t_230.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size_: 1,
                },
            );
        }

        {
            let mut t_232 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_231, vector_Symbol_ptr);
            rt::temp!(t_233, [Rule; 1]);
            Symbol::ctor(
                &raw mut (*this).intrinsicCallExpression,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_233.p() = [Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_231.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_232 = [
                                                &raw mut (*this).intrinsicName,
                                                Grammar::TryOrDefault_83cd(
                                                    this as *mut Grammar,
                                                    &raw mut (*this).genericSpecializationTypeList,
                                                ),
                                                &raw mut (*this).argumentList,
                                            ];
                                            &raw const t_232
                                        } as *const *mut Symbol,
                                        __size_: 3,
                                    },
                                );
                                t_231.live()
                            },
                            Some(MakeIntrinsicCallExpression),
                        )];
                        t_233.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size_: 1,
                },
            );
        }

        {
            rt::temp!(t_235, basic_string<i8>);
            rt::temp!(t_237, basic_string<i8>);
            rt::temp!(t_238, basic_string<i8>);
            rt::temp!(t_239, basic_string<i8>);
            let mut t_240 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_236, vector_Symbol_ptr);
            let mut t_241 = rt::room!([*mut Symbol; 4]);
            rt::temp!(t_234, vector_Symbol_ptr);
            rt::temp!(t_242, [Rule; 1]);
            Symbol::ctor(
                &raw mut (*this).newExpression,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_242.p() = [Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_234.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_241 = [
                                                Grammar::Token(this as *mut Grammar, {
                                                    <basic_string<i8>>::ctor_0(
                                                        t_235.p(),
                                                        c"new".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_235.live()
                                                }),
                                                Grammar::CheckIf(
                                                    this as *mut Grammar,
                                                    Grammar::Sequence(this as *mut Grammar, {
                                                        vector_Symbol_ptr::__Cr_ctor_T_65955(
                                                            t_236.p(),
                                                            initializer_list::<*mut Symbol> {
                                                                __begin_: {
                                                                    t_240 = [
                                                                        Grammar::Token(this as *mut Grammar, {
                                                                            <basic_string<i8>>::ctor_0(
                                                                                t_237.p(),
                                                                                c"(".as_ptr(),
                                                                                rt::zeroed!(allocator<i8>),
                                                                            );
                                                                            t_237.live()
                                                                        }),
                                                                        Grammar::Token(this as *mut Grammar, {
                                                                            <basic_string<i8>>::ctor_0(
                                                                                t_238.p(),
                                                                                c"ClearPadding".as_ptr(),
                                                                                rt::zeroed!(allocator<i8>),
                                                                            );
                                                                            t_238.live()
                                                                        }),
                                                                        Grammar::Token(this as *mut Grammar, {
                                                                            <basic_string<i8>>::ctor_0(
                                                                                t_239.p(),
                                                                                c")".as_ptr(),
                                                                                rt::zeroed!(allocator<i8>),
                                                                            );
                                                                            t_239.live()
                                                                        }),
                                                                    ];
                                                                    &raw const t_240
                                                                }
                                                                    as *const *mut Symbol,
                                                                __size_: 3,
                                                            },
                                                        );
                                                        t_236.live()
                                                    }),
                                                ),
                                                &raw mut (*this).simpleType,
                                                &raw mut (*this).initializerList,
                                            ];
                                            &raw const t_241
                                        } as *const *mut Symbol,
                                        __size_: 4,
                                    },
                                );
                                t_234.live()
                            },
                            Some(MakeNewExpression),
                        )];
                        t_242.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size_: 1,
                },
            );
        }

        {
            let mut t_264 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_245, vector_Symbol_ptr);
            let mut t_265 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_246, vector_Symbol_ptr);
            let mut t_266 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_247, vector_Symbol_ptr);
            let mut t_267 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_248, vector_Symbol_ptr);
            rt::temp!(t_250, basic_string<i8>);
            let mut t_268 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_249, vector_Symbol_ptr);
            rt::temp!(t_252, basic_string<i8>);
            let mut t_269 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_251, vector_Symbol_ptr);
            rt::temp!(t_254, basic_string<i8>);
            rt::temp!(t_255, basic_string<i8>);
            let mut t_270 = rt::room!([*mut Symbol; 4]);
            rt::temp!(t_253, vector_Symbol_ptr);
            let mut t_271 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_256, vector_Symbol_ptr);
            let mut t_272 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_257, vector_Symbol_ptr);
            let mut t_273 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_258, vector_Symbol_ptr);
            let mut t_274 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_259, vector_Symbol_ptr);
            let mut t_275 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_260, vector_Symbol_ptr);
            rt::temp!(t_262, basic_string<i8>);
            rt::temp!(t_263, basic_string<i8>);
            let mut t_276 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_261, vector_Symbol_ptr);
            rt::temp!(t_243, [Rule; 13]);
            Symbol::ctor(
                &raw mut (*this).primaryExpression,
                initializer_list::<Rule> {
                    __begin_: {
                        {
                            let a_244 = t_243.p() as *mut Rule;
                            *a_244 = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_245.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_264 = [&raw mut (*this).callExpression];
                                                &raw const t_264
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_245.live()
                                },
                                Some(DefaultAction),
                            );

                            *a_244.add(1) = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_246.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_265 = [&raw mut (*this).callMethodExpression];
                                                &raw const t_265
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_246.live()
                                },
                                Some(DefaultAction),
                            );

                            *a_244.add(2) = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_247.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_266 = [&raw mut (*this).intrinsicCallExpression];
                                                &raw const t_266
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_247.live()
                                },
                                Some(DefaultAction),
                            );

                            *a_244.add(3) = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_248.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_267 = [&raw mut (*this).identifierExpression];
                                                &raw const t_267
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_248.live()
                                },
                                Some(DefaultAction),
                            );

                            *a_244.add(4) = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_249.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_268 = [
                                                    &raw mut (*this).primaryExpression,
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_250.p(),
                                                            c".".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_250.live()
                                                    }),
                                                    &raw mut (*this).name,
                                                ];
                                                &raw const t_268
                                            }
                                                as *const *mut Symbol,
                                            __size_: 3,
                                        },
                                    );
                                    t_249.live()
                                },
                                Some(MakeFieldAccessExpression),
                            );

                            *a_244.add(5) = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_251.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_269 = [
                                                    &raw mut (*this).primaryExpression,
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_252.p(),
                                                            c"->".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_252.live()
                                                    }),
                                                    &raw mut (*this).name,
                                                ];
                                                &raw const t_269
                                            }
                                                as *const *mut Symbol,
                                            __size_: 3,
                                        },
                                    );
                                    t_251.live()
                                },
                                Some(MakeReferenceFieldAccessExpression),
                            );

                            *a_244.add(6) = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_253.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_270 = [
                                                    &raw mut (*this).primaryExpression,
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_254.p(),
                                                            c"[".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_254.live()
                                                    }),
                                                    (*this).expression,
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_255.p(),
                                                            c"]".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_255.live()
                                                    }),
                                                ];
                                                &raw const t_270
                                            }
                                                as *const *mut Symbol,
                                            __size_: 4,
                                        },
                                    );
                                    t_253.live()
                                },
                                Some(MakeElementAccessExpression),
                            );

                            *a_244.add(7) = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_256.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_271 = [&raw mut (*this).integerLiteral];
                                                &raw const t_271
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_256.live()
                                },
                                Some(MakeIntegerLiteralExpression),
                            );

                            *a_244.add(8) = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_257.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_272 = [&raw mut (*this).floatingPointLiteral];
                                                &raw const t_272
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_257.live()
                                },
                                Some(MakeFloatingPointLiteralExpression),
                            );

                            *a_244.add(9) = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_258.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_273 = [&raw mut (*this).stringLiteral];
                                                &raw const t_273
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_258.live()
                                },
                                Some(MakeStringLiteralExpression),
                            );

                            *a_244.add(10) = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_259.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_274 = [&raw mut (*this).simpleType, &raw mut (*this).initializerList];
                                                &raw const t_274
                                            }
                                                as *const *mut Symbol,
                                            __size_: 2,
                                        },
                                    );
                                    t_259.live()
                                },
                                Some(MakeStructExpression),
                            );

                            *a_244.add(11) = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_260.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_275 = [&raw mut (*this).newExpression];
                                                &raw const t_275
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_260.live()
                                },
                                Some(DefaultAction),
                            );

                            *a_244.add(12) = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_261.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_276 = [
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_262.p(),
                                                            c"(".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_262.live()
                                                    }),
                                                    (*this).expression,
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_263.p(),
                                                            c")".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_263.live()
                                                    }),
                                                ];
                                                &raw const t_276
                                            }
                                                as *const *mut Symbol,
                                            __size_: 3,
                                        },
                                    );
                                    t_261.live()
                                },
                                Some(DefaultAction),
                            );
                        }
                        t_243.live()
                    } as *const Rule,
                    __size_: 13,
                },
            );
        }

        {
            let mut t_290 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_279, vector_Symbol_ptr);
            rt::temp!(t_282, [basic_string<i8>; 5]);
            rt::temp!(t_281, vector_string);
            let mut t_291 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_280, vector_Symbol_ptr);
            rt::temp!(t_285, basic_string<i8>);
            let mut t_292 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_284, vector_Symbol_ptr);
            rt::temp!(t_287, basic_string<i8>);
            let mut t_293 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_286, vector_Symbol_ptr);
            let mut t_294 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_288, vector_Symbol_ptr);
            let mut t_295 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_289, vector_Symbol_ptr);
            rt::temp!(t_277, [Rule; 6]);
            Symbol::ctor(
                &raw mut (*this).unaryExpression,
                initializer_list::<Rule> {
                    __begin_: {
                        {
                            let a_278 = t_277.p() as *mut Rule;
                            *a_278 = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_279.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_290 = [&raw mut (*this).primaryExpression];
                                                &raw const t_290
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_279.live()
                                },
                                Some(DefaultAction),
                            );

                            *a_278.add(1) = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_280.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_291 = [
                                                    Self::OneOf(this, {
                                                        vector_string::__Cr_ctor_initializer_list_string_bb016(
                                                            t_281.p(),
                                                            initializer_list::<basic_string<i8>> {
                                                                __begin_: {
                                                                    {
                                                                        let a_283 = t_282.p() as *mut basic_string<i8>;
                                                                        <basic_string<i8>>::ctor_0(
                                                                            a_283,
                                                                            c"+".as_ptr(),
                                                                            rt::zeroed!(allocator<i8>),
                                                                        );

                                                                        <basic_string<i8>>::ctor_0(
                                                                            a_283.add(1),
                                                                            c"-".as_ptr(),
                                                                            rt::zeroed!(allocator<i8>),
                                                                        );

                                                                        <basic_string<i8>>::ctor_0(
                                                                            a_283.add(2),
                                                                            c"!".as_ptr(),
                                                                            rt::zeroed!(allocator<i8>),
                                                                        );

                                                                        <basic_string<i8>>::ctor_0(
                                                                            a_283.add(3),
                                                                            c"~".as_ptr(),
                                                                            rt::zeroed!(allocator<i8>),
                                                                        );

                                                                        <basic_string<i8>>::ctor_0(
                                                                            a_283.add(4),
                                                                            c"&".as_ptr(),
                                                                            rt::zeroed!(allocator<i8>),
                                                                        );
                                                                    }
                                                                    t_282.live()
                                                                }
                                                                    as *const basic_string<i8>,
                                                                __size_: 5,
                                                            },
                                                        );
                                                        t_281.live()
                                                    }),
                                                    &raw mut (*this).unaryExpression,
                                                ];
                                                &raw const t_291
                                            }
                                                as *const *mut Symbol,
                                            __size_: 2,
                                        },
                                    );
                                    t_280.live()
                                },
                                Some(MakeUnaryOperator),
                            );

                            *a_278.add(2) = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_284.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_292 = [
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_285.p(),
                                                            c"*".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_285.live()
                                                    }),
                                                    &raw mut (*this).unaryExpression,
                                                ];
                                                &raw const t_292
                                            }
                                                as *const *mut Symbol,
                                            __size_: 2,
                                        },
                                    );
                                    t_284.live()
                                },
                                Some(MakeDereferenceExpression),
                            );

                            *a_278.add(3) = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_286.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_293 = [
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_287.p(),
                                                            c"...".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_287.live()
                                                    }),
                                                    &raw mut (*this).unaryExpression,
                                                ];
                                                &raw const t_293
                                            }
                                                as *const *mut Symbol,
                                            __size_: 2,
                                        },
                                    );
                                    t_286.live()
                                },
                                Some(MakeSpreadExpression),
                            );

                            *a_278.add(4) = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_288.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_294 = [
                                                    &raw mut (*this).incrementDecrementOperator,
                                                    &raw mut (*this).unaryExpression,
                                                ];
                                                &raw const t_294
                                            }
                                                as *const *mut Symbol,
                                            __size_: 2,
                                        },
                                    );
                                    t_288.live()
                                },
                                Some(MakeIncrementDecrementExpressionPrefix),
                            );

                            *a_278.add(5) = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_289.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_295 = [
                                                    &raw mut (*this).unaryExpression,
                                                    &raw mut (*this).incrementDecrementOperator,
                                                ];
                                                &raw const t_295
                                            }
                                                as *const *mut Symbol,
                                            __size_: 2,
                                        },
                                    );
                                    t_289.live()
                                },
                                Some(MakeIncrementDecrementExpressionPostfix),
                            );
                        }
                        t_277.live()
                    } as *const Rule,
                    __size_: 6,
                },
            );
        }

        (*this).multiplicativeExpression = {
            rt::temp!(t_297, [basic_string<i8>; 3]);
            rt::temp!(t_296, vector_string);
            Self::BinaryOperator(
                this,
                &raw mut (*this).unaryExpression,
                Self::OneOf(this, {
                    vector_string::__Cr_ctor_initializer_list_string_bb016(
                        t_296.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin_: {
                                {
                                    let a_298 = t_297.p() as *mut basic_string<i8>;
                                    <basic_string<i8>>::ctor_0(a_298, c"*".as_ptr(), rt::zeroed!(allocator<i8>));

                                    <basic_string<i8>>::ctor_0(a_298.add(1), c"/".as_ptr(), rt::zeroed!(allocator<i8>));

                                    <basic_string<i8>>::ctor_0(a_298.add(2), c"%".as_ptr(), rt::zeroed!(allocator<i8>));
                                }
                                t_297.live()
                            } as *const basic_string<i8>,
                            __size_: 3,
                        },
                    );
                    t_296.live()
                }),
            )
        };
        (*this).additiveExpression = {
            rt::temp!(t_300, [basic_string<i8>; 2]);
            rt::temp!(t_299, vector_string);
            Self::BinaryOperator(
                this,
                (*this).multiplicativeExpression,
                Self::OneOf(this, {
                    vector_string::__Cr_ctor_initializer_list_string_bb016(
                        t_299.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin_: {
                                {
                                    let a_301 = t_300.p() as *mut basic_string<i8>;
                                    <basic_string<i8>>::ctor_0(a_301, c"+".as_ptr(), rt::zeroed!(allocator<i8>));

                                    <basic_string<i8>>::ctor_0(a_301.add(1), c"-".as_ptr(), rt::zeroed!(allocator<i8>));
                                }
                                t_300.live()
                            } as *const basic_string<i8>,
                            __size_: 2,
                        },
                    );
                    t_299.live()
                }),
            )
        };
        {
            rt::temp!(t_303, basic_string<i8>);
            let mut t_311 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_302, vector_Symbol_ptr);
            rt::temp!(t_305, basic_string<i8>);
            rt::temp!(t_306, basic_string<i8>);
            let mut t_312 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_304, vector_Symbol_ptr);
            rt::temp!(t_308, basic_string<i8>);
            rt::temp!(t_309, basic_string<i8>);
            rt::temp!(t_310, basic_string<i8>);
            let mut t_313 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_307, vector_Symbol_ptr);
            rt::temp!(t_314, [Rule; 3]);
            Symbol::ctor(
                &raw mut (*this).shiftOperator,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_314.p() = [
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_302.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_311 = [Grammar::Token(this as *mut Grammar, {
                                                    <basic_string<i8>>::ctor_0(
                                                        t_303.p(),
                                                        c"<<".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_303.live()
                                                })];
                                                &raw const t_311
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_302.live()
                                },
                                Some(MakeIdentifierFromMatchedInput),
                            ),
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_304.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_312 = [
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_305.p(),
                                                            c">".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_305.live()
                                                    }),
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_306.p(),
                                                            c">".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_306.live()
                                                    }),
                                                ];
                                                &raw const t_312
                                            }
                                                as *const *mut Symbol,
                                            __size_: 2,
                                        },
                                    );
                                    t_304.live()
                                },
                                Some(MakeRightShiftIdentifier),
                            ),
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_307.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_313 = [
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_308.p(),
                                                            c">".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_308.live()
                                                    }),
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_309.p(),
                                                            c">".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_309.live()
                                                    }),
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_310.p(),
                                                            c">".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_310.live()
                                                    }),
                                                ];
                                                &raw const t_313
                                            }
                                                as *const *mut Symbol,
                                            __size_: 3,
                                        },
                                    );
                                    t_307.live()
                                },
                                Some(MakeRightShiftIdentifier),
                            ),
                        ];
                        t_314.live()
                    } as *const [Rule; 3] as *const Rule,
                    __size_: 3,
                },
            );
        }

        (*this).shiftExpression =
            Self::BinaryOperator(this, (*this).additiveExpression, &raw mut (*this).shiftOperator);
        {
            let mut t_320 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_315, vector_Symbol_ptr);
            rt::temp!(t_318, [basic_string<i8>; 4]);
            rt::temp!(t_317, vector_string);
            let mut t_321 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_316, vector_Symbol_ptr);
            rt::temp!(t_322, [Rule; 2]);
            Symbol::ctor(
                &raw mut (*this).relationalExpression,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_322.p() = [
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_315.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_320 = [(*this).shiftExpression];
                                                &raw const t_320
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_315.live()
                                },
                                Some(DefaultAction),
                            ),
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_316.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_321 = [
                                                    (*this).shiftExpression,
                                                    Self::OneOf(this, {
                                                        vector_string::__Cr_ctor_initializer_list_string_bb016(
                                                            t_317.p(),
                                                            initializer_list::<basic_string<i8>> {
                                                                __begin_: {
                                                                    {
                                                                        let a_319 = t_318.p() as *mut basic_string<i8>;
                                                                        <basic_string<i8>>::ctor_0(
                                                                            a_319,
                                                                            c"<".as_ptr(),
                                                                            rt::zeroed!(allocator<i8>),
                                                                        );

                                                                        <basic_string<i8>>::ctor_0(
                                                                            a_319.add(1),
                                                                            c">".as_ptr(),
                                                                            rt::zeroed!(allocator<i8>),
                                                                        );

                                                                        <basic_string<i8>>::ctor_0(
                                                                            a_319.add(2),
                                                                            c"<=".as_ptr(),
                                                                            rt::zeroed!(allocator<i8>),
                                                                        );

                                                                        <basic_string<i8>>::ctor_0(
                                                                            a_319.add(3),
                                                                            c">=".as_ptr(),
                                                                            rt::zeroed!(allocator<i8>),
                                                                        );
                                                                    }
                                                                    t_318.live()
                                                                }
                                                                    as *const basic_string<i8>,
                                                                __size_: 4,
                                                            },
                                                        );
                                                        t_317.live()
                                                    }),
                                                    (*this).shiftExpression,
                                                ];
                                                &raw const t_321
                                            }
                                                as *const *mut Symbol,
                                            __size_: 3,
                                        },
                                    );
                                    t_316.live()
                                },
                                Some(MakeBinaryOperator),
                            ),
                        ];
                        t_322.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size_: 2,
                },
            );
        }

        (*this).equalityExpression = {
            rt::temp!(t_324, [basic_string<i8>; 2]);
            rt::temp!(t_323, vector_string);
            Self::BinaryOperator(
                this,
                &raw mut (*this).relationalExpression,
                Self::OneOf(this, {
                    vector_string::__Cr_ctor_initializer_list_string_bb016(
                        t_323.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin_: {
                                {
                                    let a_325 = t_324.p() as *mut basic_string<i8>;
                                    <basic_string<i8>>::ctor_0(a_325, c"==".as_ptr(), rt::zeroed!(allocator<i8>));

                                    <basic_string<i8>>::ctor_0(
                                        a_325.add(1),
                                        c"!=".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                }
                                t_324.live()
                            } as *const basic_string<i8>,
                            __size_: 2,
                        },
                    );
                    t_323.live()
                }),
            )
        };
        (*this).bitwiseExpression = {
            rt::temp!(t_327, [basic_string<i8>; 2]);
            rt::temp!(t_326, vector_string);
            Self::BinaryOperator(
                this,
                (*this).equalityExpression,
                Self::OneOf(this, {
                    vector_string::__Cr_ctor_initializer_list_string_bb016(
                        t_326.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin_: {
                                {
                                    let a_328 = t_327.p() as *mut basic_string<i8>;
                                    <basic_string<i8>>::ctor_0(a_328, c"&".as_ptr(), rt::zeroed!(allocator<i8>));

                                    <basic_string<i8>>::ctor_0(a_328.add(1), c"|".as_ptr(), rt::zeroed!(allocator<i8>));
                                }
                                t_327.live()
                            } as *const basic_string<i8>,
                            __size_: 2,
                        },
                    );
                    t_326.live()
                }),
            )
        };
        {
            let mut t_332 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_329, vector_Symbol_ptr);
            rt::temp!(t_331, basic_string<i8>);
            let mut t_333 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_330, vector_Symbol_ptr);
            rt::temp!(t_334, [Rule; 2]);
            Symbol::ctor(
                &raw mut (*this).logicalAndExpression,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_334.p() = [
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_329.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_332 = [(*this).bitwiseExpression];
                                                &raw const t_332
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_329.live()
                                },
                                Some(DefaultAction),
                            ),
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_330.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_333 = [
                                                    &raw mut (*this).logicalAndExpression,
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_331.p(),
                                                            c"&&".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_331.live()
                                                    }),
                                                    (*this).bitwiseExpression,
                                                ];
                                                &raw const t_333
                                            }
                                                as *const *mut Symbol,
                                            __size_: 3,
                                        },
                                    );
                                    t_330.live()
                                },
                                Some(MakeLogicalAndExpression),
                            ),
                        ];
                        t_334.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size_: 2,
                },
            );
        }

        {
            let mut t_338 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_335, vector_Symbol_ptr);
            rt::temp!(t_337, basic_string<i8>);
            let mut t_339 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_336, vector_Symbol_ptr);
            rt::temp!(t_340, [Rule; 2]);
            Symbol::ctor(
                &raw mut (*this).logicalOrExpression,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_340.p() = [
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_335.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_338 = [&raw mut (*this).logicalAndExpression];
                                                &raw const t_338
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_335.live()
                                },
                                Some(DefaultAction),
                            ),
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_336.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_339 = [
                                                    &raw mut (*this).logicalOrExpression,
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_337.p(),
                                                            c"||".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_337.live()
                                                    }),
                                                    &raw mut (*this).logicalAndExpression,
                                                ];
                                                &raw const t_339
                                            }
                                                as *const *mut Symbol,
                                            __size_: 3,
                                        },
                                    );
                                    t_336.live()
                                },
                                Some(MakeLogicalOrExpression),
                            ),
                        ];
                        t_340.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size_: 2,
                },
            );
        }

        {
            let mut t_345 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_341, vector_Symbol_ptr);
            rt::temp!(t_343, basic_string<i8>);
            rt::temp!(t_344, basic_string<i8>);
            let mut t_346 = rt::room!([*mut Symbol; 5]);
            rt::temp!(t_342, vector_Symbol_ptr);
            rt::temp!(t_347, [Rule; 2]);
            Symbol::ctor(
                &raw mut (*this).conditionalExpression,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_347.p() = [
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_341.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_345 = [&raw mut (*this).logicalOrExpression];
                                                &raw const t_345
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_341.live()
                                },
                                Some(DefaultAction),
                            ),
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_342.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_346 = [
                                                    &raw mut (*this).logicalOrExpression,
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_343.p(),
                                                            c"?".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_343.live()
                                                    }),
                                                    (*this).expression,
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_344.p(),
                                                            c":".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_344.live()
                                                    }),
                                                    &raw mut (*this).conditionalExpression,
                                                ];
                                                &raw const t_346
                                            }
                                                as *const *mut Symbol,
                                            __size_: 5,
                                        },
                                    );
                                    t_342.live()
                                },
                                Some(MakeConditionalExpression),
                            ),
                        ];
                        t_347.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size_: 2,
                },
            );
        }

        {
            rt::temp!(t_349, basic_string<i8>);
            let mut t_354 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_348, vector_Symbol_ptr);
            rt::temp!(t_352, [basic_string<i8>; 11]);
            rt::temp!(t_351, vector_string);
            let mut t_355 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_350, vector_Symbol_ptr);
            rt::temp!(t_356, [Rule; 2]);
            Symbol::ctor(
                &raw mut (*this).assignmentOperator,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_356.p() = [
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_348.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_354 = [Grammar::Token(this as *mut Grammar, {
                                                    <basic_string<i8>>::ctor_0(
                                                        t_349.p(),
                                                        c"=".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_349.live()
                                                })];
                                                &raw const t_354
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_348.live()
                                },
                                Some(Grammar::YieldDefaultValue_optional_string),
                            ),
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_350.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_355 = [Self::OneOf(this, {
                                                    vector_string::__Cr_ctor_initializer_list_string_bb016(
                                                        t_351.p(),
                                                        initializer_list::<basic_string<i8>> {
                                                            __begin_: {
                                                                {
                                                                    let a_353 = t_352.p() as *mut basic_string<i8>;
                                                                    <basic_string<i8>>::ctor_0(
                                                                        a_353,
                                                                        c"*=".as_ptr(),
                                                                        rt::zeroed!(allocator<i8>),
                                                                    );

                                                                    <basic_string<i8>>::ctor_0(
                                                                        a_353.add(1),
                                                                        c"/=".as_ptr(),
                                                                        rt::zeroed!(allocator<i8>),
                                                                    );

                                                                    <basic_string<i8>>::ctor_0(
                                                                        a_353.add(2),
                                                                        c"%=".as_ptr(),
                                                                        rt::zeroed!(allocator<i8>),
                                                                    );

                                                                    <basic_string<i8>>::ctor_0(
                                                                        a_353.add(3),
                                                                        c"+=".as_ptr(),
                                                                        rt::zeroed!(allocator<i8>),
                                                                    );

                                                                    <basic_string<i8>>::ctor_0(
                                                                        a_353.add(4),
                                                                        c"-=".as_ptr(),
                                                                        rt::zeroed!(allocator<i8>),
                                                                    );

                                                                    <basic_string<i8>>::ctor_0(
                                                                        a_353.add(5),
                                                                        c"<<=".as_ptr(),
                                                                        rt::zeroed!(allocator<i8>),
                                                                    );

                                                                    <basic_string<i8>>::ctor_0(
                                                                        a_353.add(6),
                                                                        c">>=".as_ptr(),
                                                                        rt::zeroed!(allocator<i8>),
                                                                    );

                                                                    <basic_string<i8>>::ctor_0(
                                                                        a_353.add(7),
                                                                        c">>>=".as_ptr(),
                                                                        rt::zeroed!(allocator<i8>),
                                                                    );

                                                                    <basic_string<i8>>::ctor_0(
                                                                        a_353.add(8),
                                                                        c"&=".as_ptr(),
                                                                        rt::zeroed!(allocator<i8>),
                                                                    );

                                                                    <basic_string<i8>>::ctor_0(
                                                                        a_353.add(9),
                                                                        c"^=".as_ptr(),
                                                                        rt::zeroed!(allocator<i8>),
                                                                    );

                                                                    <basic_string<i8>>::ctor_0(
                                                                        a_353.add(10),
                                                                        c"|=".as_ptr(),
                                                                        rt::zeroed!(allocator<i8>),
                                                                    );
                                                                }
                                                                t_352.live()
                                                            }
                                                                as *const basic_string<i8>,
                                                            __size_: 11,
                                                        },
                                                    );
                                                    t_351.live()
                                                })];
                                                &raw const t_355
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_350.live()
                                },
                                Some(ExtractAssignmentOperator),
                            ),
                        ];
                        t_356.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size_: 2,
                },
            );
        }

        {
            let mut t_359 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_357, vector_Symbol_ptr);
            let mut t_360 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_358, vector_Symbol_ptr);
            rt::temp!(t_361, [Rule; 2]);
            Symbol::ctor(
                &raw mut (*this).assignmentExpression,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_361.p() = [
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_357.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_359 = [&raw mut (*this).conditionalExpression];
                                                &raw const t_359
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_357.live()
                                },
                                Some(DefaultAction),
                            ),
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_358.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_360 = [
                                                    &raw mut (*this).conditionalExpression,
                                                    &raw mut (*this).assignmentOperator,
                                                    &raw mut (*this).assignmentExpression,
                                                ];
                                                &raw const t_360
                                            }
                                                as *const *mut Symbol,
                                            __size_: 3,
                                        },
                                    );
                                    t_358.live()
                                },
                                Some(MakeAssignmentExpression),
                            ),
                        ];
                        t_361.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size_: 2,
                },
            );
        }

        {
            rt::temp!(t_363, basic_string<i8>);
            rt::temp!(t_364, basic_string<i8>);
            rt::temp!(t_365, basic_string<i8>);
            let mut t_366 = rt::room!([*mut Symbol; 4]);
            rt::temp!(t_362, vector_Symbol_ptr);
            rt::temp!(t_367, [Rule; 1]);
            Symbol::ctor(
                &raw mut (*this).block,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_367.p() = [Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_362.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_366 = [
                                                Grammar::CheckIf(
                                                    this as *mut Grammar,
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_363.p(),
                                                            c"deferred".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_363.live()
                                                    }),
                                                ),
                                                Grammar::Token(this as *mut Grammar, {
                                                    <basic_string<i8>>::ctor_0(
                                                        t_364.p(),
                                                        c"{".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_364.live()
                                                }),
                                                Self::ListAllowIfAnnotation_Statement_ptr(
                                                    this,
                                                    &raw mut (*this).statement,
                                                    __Cr_optional_15d95::<*mut Symbol>::__Cr_new_192e9(),
                                                ),
                                                Grammar::Token(this as *mut Grammar, {
                                                    <basic_string<i8>>::ctor_0(
                                                        t_365.p(),
                                                        c"}".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_365.live()
                                                }),
                                            ];
                                            &raw const t_366
                                        } as *const *mut Symbol,
                                        __size_: 4,
                                    },
                                );
                                t_362.live()
                            },
                            Some(MakeBlockStatement),
                        )];
                        t_367.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size_: 1,
                },
            );
        }

        {
            rt::temp!(t_369, basic_string<i8>);
            let mut t_375 = rt::room!([*mut Symbol; 4]);
            rt::temp!(t_368, vector_Symbol_ptr);
            rt::temp!(t_371, basic_string<i8>);
            rt::temp!(t_372, basic_string<i8>);
            rt::temp!(t_373, basic_string<i8>);
            rt::temp!(t_374, basic_string<i8>);
            let mut t_376 = rt::room!([*mut Symbol; 5]);
            rt::temp!(t_370, vector_Symbol_ptr);
            rt::temp!(t_377, [Rule; 2]);
            Symbol::ctor(
                &raw mut (*this).tryHandler,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_377.p() = [
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_368.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_375 = [
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_369.p(),
                                                            c"label".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_369.live()
                                                    }),
                                                    &raw mut (*this).name,
                                                    Grammar::TryOrDefault_ParameterList_ParameterList(
                                                        this as *mut Grammar,
                                                        &raw mut (*this).parameterListNoVararg,
                                                    ),
                                                    &raw mut (*this).block,
                                                ];
                                                &raw const t_375
                                            }
                                                as *const *mut Symbol,
                                            __size_: 4,
                                        },
                                    );
                                    t_368.live()
                                },
                                Some(MakeLabelBlock),
                            ),
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_370.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_376 = [
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_371.p(),
                                                            c"catch".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_371.live()
                                                    }),
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_372.p(),
                                                            c"(".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_372.live()
                                                    }),
                                                    Grammar::List_string(
                                                        this as *mut Grammar,
                                                        &raw mut (*this).identifier,
                                                        __Cr_optional_15d95::<*mut Symbol>::__Cr_new_T_389_124fd(
                                                            Grammar::Token(this as *mut Grammar, {
                                                                <basic_string<i8>>::ctor_0(
                                                                    t_373.p(),
                                                                    c",".as_ptr(),
                                                                    rt::zeroed!(allocator<i8>),
                                                                );
                                                                t_373.live()
                                                            }),
                                                        ),
                                                    ),
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_374.p(),
                                                            c")".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_374.live()
                                                    }),
                                                    &raw mut (*this).block,
                                                ];
                                                &raw const t_376
                                            }
                                                as *const *mut Symbol,
                                            __size_: 5,
                                        },
                                    );
                                    t_370.live()
                                },
                                Some(MakeCatchBlock),
                            ),
                        ];
                        t_377.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size_: 2,
                },
            );
        }

        {
            let mut t_379 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_378, vector_Symbol_ptr);
            rt::temp!(t_380, [Rule; 1]);
            Symbol::ctor(
                &raw mut (*this).expressionWithSource,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_380.p() = [Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_378.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_379 = [(*this).expression];
                                            &raw const t_379
                                        } as *const *mut Symbol,
                                        __size_: 1,
                                    },
                                );
                                t_378.live()
                            },
                            Some(MakeExpressionWithSource),
                        )];
                        t_380.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size_: 1,
                },
            );
        }

        (*this).optionalTypeSpecifier = {
            rt::temp!(t_382, basic_string<i8>);
            let mut t_383 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_381, vector_Symbol_ptr);
            Grammar::Optional_TypeExpression_ptr(
                this as *mut Grammar,
                Grammar::Sequence(this as *mut Grammar, {
                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                        t_381.p(),
                        initializer_list::<*mut Symbol> {
                            __begin_: {
                                t_383 = [
                                    Grammar::Token(this as *mut Grammar, {
                                        <basic_string<i8>>::ctor_0(
                                            t_382.p(),
                                            c":".as_ptr(),
                                            rt::zeroed!(allocator<i8>),
                                        );
                                        t_382.live()
                                    }),
                                    &raw mut (*this).type_,
                                ];
                                &raw const t_383
                            } as *const *mut Symbol,
                            __size_: 2,
                        },
                    );
                    t_381.live()
                }),
            )
        };
        {
            let mut t_385 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_384, vector_Symbol_ptr);
            rt::temp!(t_386, [Rule; 1]);
            Symbol::ctor(
                &raw mut (*this).enumEntry,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_386.p() = [Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_384.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_385 = [
                                                (*this).annotations,
                                                &raw mut (*this).name,
                                                (*this).optionalTypeSpecifier,
                                            ];
                                            &raw const t_385
                                        } as *const *mut Symbol,
                                        __size_: 3,
                                    },
                                );
                                t_384.live()
                            },
                            Some(MakeEnumEntry),
                        )];
                        t_386.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size_: 1,
                },
            );
        }

        {
            rt::temp!(t_389, [basic_string<i8>; 2]);
            rt::temp!(t_388, vector_string);
            let mut t_391 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_387, vector_Symbol_ptr);
            rt::temp!(t_392, [Rule; 1]);
            Symbol::ctor(
                &raw mut (*this).varDeclaration,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_392.p() = [Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_387.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_391 = [
                                                Self::OneOf(this, {
                                                    vector_string::__Cr_ctor_initializer_list_string_bb016(
                                                        t_388.p(),
                                                        initializer_list::<basic_string<i8>> {
                                                            __begin_: {
                                                                {
                                                                    let a_390 = t_389.p() as *mut basic_string<i8>;
                                                                    <basic_string<i8>>::ctor_0(
                                                                        a_390,
                                                                        c"let".as_ptr(),
                                                                        rt::zeroed!(allocator<i8>),
                                                                    );

                                                                    <basic_string<i8>>::ctor_0(
                                                                        a_390.add(1),
                                                                        c"const".as_ptr(),
                                                                        rt::zeroed!(allocator<i8>),
                                                                    );
                                                                }
                                                                t_389.live()
                                                            }
                                                                as *const basic_string<i8>,
                                                            __size_: 2,
                                                        },
                                                    );
                                                    t_388.live()
                                                }),
                                                &raw mut (*this).name,
                                                (*this).optionalTypeSpecifier,
                                            ];
                                            &raw const t_391
                                        } as *const *mut Symbol,
                                        __size_: 3,
                                    },
                                );
                                t_387.live()
                            },
                            Some(MakeVarDeclarationStatement),
                        )];
                        t_392.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size_: 1,
                },
            );
        }

        {
            rt::temp!(t_395, [basic_string<i8>; 2]);
            rt::temp!(t_394, vector_string);
            rt::temp!(t_397, basic_string<i8>);
            let mut t_398 = rt::room!([*mut Symbol; 5]);
            rt::temp!(t_393, vector_Symbol_ptr);
            rt::temp!(t_399, [Rule; 1]);
            Symbol::ctor(
                &raw mut (*this).varDeclarationWithInitialization,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_399.p() = [Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_393.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_398 = [
                                                Self::OneOf(this, {
                                                    vector_string::__Cr_ctor_initializer_list_string_bb016(
                                                        t_394.p(),
                                                        initializer_list::<basic_string<i8>> {
                                                            __begin_: {
                                                                {
                                                                    let a_396 = t_395.p() as *mut basic_string<i8>;
                                                                    <basic_string<i8>>::ctor_0(
                                                                        a_396,
                                                                        c"let".as_ptr(),
                                                                        rt::zeroed!(allocator<i8>),
                                                                    );

                                                                    <basic_string<i8>>::ctor_0(
                                                                        a_396.add(1),
                                                                        c"const".as_ptr(),
                                                                        rt::zeroed!(allocator<i8>),
                                                                    );
                                                                }
                                                                t_395.live()
                                                            }
                                                                as *const basic_string<i8>,
                                                            __size_: 2,
                                                        },
                                                    );
                                                    t_394.live()
                                                }),
                                                &raw mut (*this).name,
                                                (*this).optionalTypeSpecifier,
                                                Grammar::Token(this as *mut Grammar, {
                                                    <basic_string<i8>>::ctor_0(
                                                        t_397.p(),
                                                        c"=".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_397.live()
                                                }),
                                                (*this).expression,
                                            ];
                                            &raw const t_398
                                        } as *const *mut Symbol,
                                        __size_: 5,
                                    },
                                );
                                t_393.live()
                            },
                            Some(MakeVarDeclarationStatement),
                        )];
                        t_399.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size_: 1,
                },
            );
        }

        {
            let mut t_417 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_402, vector_Symbol_ptr);
            rt::temp!(t_404, basic_string<i8>);
            let mut t_418 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_403, vector_Symbol_ptr);
            rt::temp!(t_406, basic_string<i8>);
            let mut t_419 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_405, vector_Symbol_ptr);
            rt::temp!(t_408, basic_string<i8>);
            let mut t_420 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_407, vector_Symbol_ptr);
            rt::temp!(t_410, basic_string<i8>);
            let mut t_421 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_409, vector_Symbol_ptr);
            rt::temp!(t_412, basic_string<i8>);
            let mut t_422 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_411, vector_Symbol_ptr);
            rt::temp!(t_415, [basic_string<i8>; 2]);
            rt::temp!(t_414, vector_string);
            let mut t_423 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_413, vector_Symbol_ptr);
            rt::temp!(t_400, [Rule; 7]);
            Symbol::ctor(
                &raw mut (*this).atomarStatement,
                initializer_list::<Rule> {
                    __begin_: {
                        {
                            let a_401 = t_400.p() as *mut Rule;
                            *a_401 = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_402.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_417 = [(*this).expression];
                                                &raw const t_417
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_402.live()
                                },
                                Some(MakeExpressionStatement),
                            );

                            *a_401.add(1) = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_403.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_418 = [
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_404.p(),
                                                            c"return".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_404.live()
                                                    }),
                                                    Grammar::Optional_Expression_ptr(
                                                        this as *mut Grammar,
                                                        (*this).expression,
                                                    ),
                                                ];
                                                &raw const t_418
                                            }
                                                as *const *mut Symbol,
                                            __size_: 2,
                                        },
                                    );
                                    t_403.live()
                                },
                                Some(MakeReturnStatement),
                            );

                            *a_401.add(2) = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_405.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_419 = [
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_406.p(),
                                                            c"tail".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_406.live()
                                                    }),
                                                    &raw mut (*this).callExpression,
                                                ];
                                                &raw const t_419
                                            }
                                                as *const *mut Symbol,
                                            __size_: 2,
                                        },
                                    );
                                    t_405.live()
                                },
                                Some(MakeTailCallStatement),
                            );

                            *a_401.add(3) = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_407.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_420 = [Grammar::Token(this as *mut Grammar, {
                                                    <basic_string<i8>>::ctor_0(
                                                        t_408.p(),
                                                        c"break".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_408.live()
                                                })];
                                                &raw const t_420
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_407.live()
                                },
                                Some(MakeBreakStatement),
                            );

                            *a_401.add(4) = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_409.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_421 = [Grammar::Token(this as *mut Grammar, {
                                                    <basic_string<i8>>::ctor_0(
                                                        t_410.p(),
                                                        c"continue".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_410.live()
                                                })];
                                                &raw const t_421
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_409.live()
                                },
                                Some(MakeContinueStatement),
                            );

                            *a_401.add(5) = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_411.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_422 = [
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_412.p(),
                                                            c"goto".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_412.live()
                                                    }),
                                                    &raw mut (*this).name,
                                                    Grammar::TryOrDefault_87ec(
                                                        this as *mut Grammar,
                                                        &raw mut (*this).argumentList,
                                                    ),
                                                ];
                                                &raw const t_422
                                            }
                                                as *const *mut Symbol,
                                            __size_: 3,
                                        },
                                    );
                                    t_411.live()
                                },
                                Some(MakeGotoStatement),
                            );

                            *a_401.add(6) = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_413.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_423 = [Self::OneOf(this, {
                                                    vector_string::__Cr_ctor_initializer_list_string_bb016(
                                                        t_414.p(),
                                                        initializer_list::<basic_string<i8>> {
                                                            __begin_: {
                                                                {
                                                                    let a_416 = t_415.p() as *mut basic_string<i8>;
                                                                    <basic_string<i8>>::ctor_0(
                                                                        a_416,
                                                                        c"debug".as_ptr(),
                                                                        rt::zeroed!(allocator<i8>),
                                                                    );

                                                                    <basic_string<i8>>::ctor_0(
                                                                        a_416.add(1),
                                                                        c"unreachable".as_ptr(),
                                                                        rt::zeroed!(allocator<i8>),
                                                                    );
                                                                }
                                                                t_415.live()
                                                            }
                                                                as *const basic_string<i8>,
                                                            __size_: 2,
                                                        },
                                                    );
                                                    t_414.live()
                                                })];
                                                &raw const t_423
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_413.live()
                                },
                                Some(MakeDebugStatement),
                            );
                        }
                        t_400.live()
                    } as *const Rule,
                    __size_: 7,
                },
            );
        }

        {
            let mut t_465 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_426, vector_Symbol_ptr);
            rt::temp!(t_428, basic_string<i8>);
            let mut t_466 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_427, vector_Symbol_ptr);
            rt::temp!(t_430, basic_string<i8>);
            let mut t_467 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_429, vector_Symbol_ptr);
            rt::temp!(t_432, basic_string<i8>);
            let mut t_468 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_431, vector_Symbol_ptr);
            rt::temp!(t_434, basic_string<i8>);
            rt::temp!(t_435, basic_string<i8>);
            rt::temp!(t_436, basic_string<i8>);
            rt::temp!(t_437, basic_string<i8>);
            rt::temp!(t_439, basic_string<i8>);
            let mut t_469 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_438, vector_Symbol_ptr);
            let mut t_470 = rt::room!([*mut Symbol; 7]);
            rt::temp!(t_433, vector_Symbol_ptr);
            rt::temp!(t_441, basic_string<i8>);
            rt::temp!(t_442, basic_string<i8>);
            rt::temp!(t_443, basic_string<i8>);
            rt::temp!(t_444, basic_string<i8>);
            rt::temp!(t_445, basic_string<i8>);
            let mut t_471 = rt::room!([*mut Symbol; 7]);
            rt::temp!(t_440, vector_Symbol_ptr);
            rt::temp!(t_447, basic_string<i8>);
            let mut t_472 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_446, vector_Symbol_ptr);
            rt::temp!(t_450, [basic_string<i8>; 4]);
            rt::temp!(t_449, vector_string);
            rt::temp!(t_452, basic_string<i8>);
            rt::temp!(t_453, basic_string<i8>);
            rt::temp!(t_454, basic_string<i8>);
            let mut t_473 = rt::room!([*mut Symbol; 5]);
            rt::temp!(t_448, vector_Symbol_ptr);
            rt::temp!(t_456, basic_string<i8>);
            rt::temp!(t_457, basic_string<i8>);
            rt::temp!(t_458, basic_string<i8>);
            let mut t_474 = rt::room!([*mut Symbol; 5]);
            rt::temp!(t_455, vector_Symbol_ptr);
            rt::temp!(t_460, basic_string<i8>);
            rt::temp!(t_461, basic_string<i8>);
            rt::temp!(t_462, basic_string<i8>);
            rt::temp!(t_463, basic_string<i8>);
            rt::temp!(t_464, basic_string<i8>);
            let mut t_475 = rt::room!([*mut Symbol; 9]);
            rt::temp!(t_459, vector_Symbol_ptr);
            rt::temp!(t_424, [Rule; 10]);
            Symbol::ctor(
                &raw mut (*this).statement,
                initializer_list::<Rule> {
                    __begin_: {
                        {
                            let a_425 = t_424.p() as *mut Rule;
                            *a_425 = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_426.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_465 = [&raw mut (*this).block];
                                                &raw const t_465
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_426.live()
                                },
                                Some(DefaultAction),
                            );

                            *a_425.add(1) = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_427.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_466 = [
                                                    &raw mut (*this).atomarStatement,
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_428.p(),
                                                            c";".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_428.live()
                                                    }),
                                                ];
                                                &raw const t_466
                                            }
                                                as *const *mut Symbol,
                                            __size_: 2,
                                        },
                                    );
                                    t_427.live()
                                },
                                Some(DefaultAction),
                            );

                            *a_425.add(2) = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_429.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_467 = [
                                                    &raw mut (*this).varDeclaration,
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_430.p(),
                                                            c";".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_430.live()
                                                    }),
                                                ];
                                                &raw const t_467
                                            }
                                                as *const *mut Symbol,
                                            __size_: 2,
                                        },
                                    );
                                    t_429.live()
                                },
                                Some(DefaultAction),
                            );

                            *a_425.add(3) = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_431.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_468 = [
                                                    &raw mut (*this).varDeclarationWithInitialization,
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_432.p(),
                                                            c";".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_432.live()
                                                    }),
                                                ];
                                                &raw const t_468
                                            }
                                                as *const *mut Symbol,
                                            __size_: 2,
                                        },
                                    );
                                    t_431.live()
                                },
                                Some(DefaultAction),
                            );

                            *a_425.add(4) = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_433.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_470 = [
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_434.p(),
                                                            c"if".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_434.live()
                                                    }),
                                                    Grammar::CheckIf(
                                                        this as *mut Grammar,
                                                        Grammar::Token(this as *mut Grammar, {
                                                            <basic_string<i8>>::ctor_0(
                                                                t_435.p(),
                                                                c"constexpr".as_ptr(),
                                                                rt::zeroed!(allocator<i8>),
                                                            );
                                                            t_435.live()
                                                        }),
                                                    ),
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_436.p(),
                                                            c"(".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_436.live()
                                                    }),
                                                    (*this).expression,
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_437.p(),
                                                            c")".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_437.live()
                                                    }),
                                                    &raw mut (*this).statement,
                                                    Grammar::Optional_Statement_ptr(
                                                        this as *mut Grammar,
                                                        Grammar::Sequence(this as *mut Grammar, {
                                                            vector_Symbol_ptr::__Cr_ctor_T_65955(
                                                                t_438.p(),
                                                                initializer_list::<*mut Symbol> {
                                                                    __begin_: {
                                                                        t_469 = [
                                                                            Grammar::Token(this as *mut Grammar, {
                                                                                <basic_string<i8>>::ctor_0(
                                                                                    t_439.p(),
                                                                                    c"else".as_ptr(),
                                                                                    rt::zeroed!(allocator<i8>),
                                                                                );
                                                                                t_439.live()
                                                                            }),
                                                                            &raw mut (*this).statement,
                                                                        ];
                                                                        &raw const t_469
                                                                    }
                                                                        as *const *mut Symbol,
                                                                    __size_: 2,
                                                                },
                                                            );
                                                            t_438.live()
                                                        }),
                                                    ),
                                                ];
                                                &raw const t_470
                                            }
                                                as *const *mut Symbol,
                                            __size_: 7,
                                        },
                                    );
                                    t_433.live()
                                },
                                Some(MakeIfStatement),
                            );

                            *a_425.add(5) = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_440.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_471 = [
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_441.p(),
                                                            c"typeswitch".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_441.live()
                                                    }),
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_442.p(),
                                                            c"(".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_442.live()
                                                    }),
                                                    (*this).expression,
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_443.p(),
                                                            c")".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_443.live()
                                                    }),
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_444.p(),
                                                            c"{".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_444.live()
                                                    }),
                                                    Self::NonemptyListAllowIfAnnotation_TypeswitchCase(
                                                        this,
                                                        &raw mut (*this).typeswitchCase,
                                                        __Cr_optional_15d95::<*mut Symbol>::__Cr_new_192e9(),
                                                    ),
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_445.p(),
                                                            c"}".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_445.live()
                                                    }),
                                                ];
                                                &raw const t_471
                                            }
                                                as *const *mut Symbol,
                                            __size_: 7,
                                        },
                                    );
                                    t_440.live()
                                },
                                Some(MakeTypeswitchStatement),
                            );

                            *a_425.add(6) = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_446.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_472 = [
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_447.p(),
                                                            c"try".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_447.live()
                                                    }),
                                                    &raw mut (*this).block,
                                                    Grammar::List_TryHandler_ptr(
                                                        this as *mut Grammar,
                                                        &raw mut (*this).tryHandler,
                                                        __Cr_optional_15d95::<*mut Symbol>::__Cr_new_192e9(),
                                                    ),
                                                ];
                                                &raw const t_472
                                            }
                                                as *const *mut Symbol,
                                            __size_: 3,
                                        },
                                    );
                                    t_446.live()
                                },
                                Some(MakeTryLabelExpression),
                            );

                            *a_425.add(7) = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_448.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_473 = [
                                                    Self::OneOf(this, {
                                                        vector_string::__Cr_ctor_initializer_list_string_bb016(
                                                            t_449.p(),
                                                            initializer_list::<basic_string<i8>> {
                                                                __begin_: {
                                                                    {
                                                                        let a_451 = t_450.p() as *mut basic_string<i8>;
                                                                        <basic_string<i8>>::ctor_0(
                                                                            a_451,
                                                                            c"dcheck".as_ptr(),
                                                                            rt::zeroed!(allocator<i8>),
                                                                        );

                                                                        <basic_string<i8>>::ctor_0(
                                                                            a_451.add(1),
                                                                            c"check".as_ptr(),
                                                                            rt::zeroed!(allocator<i8>),
                                                                        );

                                                                        <basic_string<i8>>::ctor_0(
                                                                            a_451.add(2),
                                                                            c"sbxcheck".as_ptr(),
                                                                            rt::zeroed!(allocator<i8>),
                                                                        );

                                                                        <basic_string<i8>>::ctor_0(
                                                                            a_451.add(3),
                                                                            c"static_assert".as_ptr(),
                                                                            rt::zeroed!(allocator<i8>),
                                                                        );
                                                                    }
                                                                    t_450.live()
                                                                }
                                                                    as *const basic_string<i8>,
                                                                __size_: 4,
                                                            },
                                                        );
                                                        t_449.live()
                                                    }),
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_452.p(),
                                                            c"(".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_452.live()
                                                    }),
                                                    &raw mut (*this).expressionWithSource,
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_453.p(),
                                                            c")".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_453.live()
                                                    }),
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_454.p(),
                                                            c";".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_454.live()
                                                    }),
                                                ];
                                                &raw const t_473
                                            }
                                                as *const *mut Symbol,
                                            __size_: 5,
                                        },
                                    );
                                    t_448.live()
                                },
                                Some(MakeAssertStatement),
                            );

                            *a_425.add(8) = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_455.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_474 = [
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_456.p(),
                                                            c"while".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_456.live()
                                                    }),
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_457.p(),
                                                            c"(".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_457.live()
                                                    }),
                                                    (*this).expression,
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_458.p(),
                                                            c")".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_458.live()
                                                    }),
                                                    &raw mut (*this).statement,
                                                ];
                                                &raw const t_474
                                            }
                                                as *const *mut Symbol,
                                            __size_: 5,
                                        },
                                    );
                                    t_455.live()
                                },
                                Some(MakeWhileStatement),
                            );

                            *a_425.add(9) = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_459.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_475 = [
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_460.p(),
                                                            c"for".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_460.live()
                                                    }),
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_461.p(),
                                                            c"(".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_461.live()
                                                    }),
                                                    Grammar::Optional_Statement_ptr(
                                                        this as *mut Grammar,
                                                        &raw mut (*this).varDeclarationWithInitialization,
                                                    ),
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_462.p(),
                                                            c";".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_462.live()
                                                    }),
                                                    Grammar::Optional_Expression_ptr(
                                                        this as *mut Grammar,
                                                        (*this).expression,
                                                    ),
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_463.p(),
                                                            c";".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_463.live()
                                                    }),
                                                    Grammar::Optional_Expression_ptr(
                                                        this as *mut Grammar,
                                                        (*this).expression,
                                                    ),
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_464.p(),
                                                            c")".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_464.live()
                                                    }),
                                                    &raw mut (*this).statement,
                                                ];
                                                &raw const t_475
                                            }
                                                as *const *mut Symbol,
                                            __size_: 9,
                                        },
                                    );
                                    t_459.live()
                                },
                                Some(MakeForLoopStatement),
                            );
                        }
                        t_424.live()
                    } as *const Rule,
                    __size_: 10,
                },
            );
        }

        {
            rt::temp!(t_477, basic_string<i8>);
            rt::temp!(t_478, basic_string<i8>);
            rt::temp!(t_480, basic_string<i8>);
            let mut t_483 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_479, vector_Symbol_ptr);
            rt::temp!(t_481, basic_string<i8>);
            rt::temp!(t_482, basic_string<i8>);
            let mut t_484 = rt::room!([*mut Symbol; 7]);
            rt::temp!(t_476, vector_Symbol_ptr);
            rt::temp!(t_485, [Rule; 1]);
            Symbol::ctor(
                &raw mut (*this).typeswitchCase,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_485.p() = [Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_476.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_484 = [
                                                Grammar::Token(this as *mut Grammar, {
                                                    <basic_string<i8>>::ctor_0(
                                                        t_477.p(),
                                                        c"case".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_477.live()
                                                }),
                                                Grammar::Token(this as *mut Grammar, {
                                                    <basic_string<i8>>::ctor_0(
                                                        t_478.p(),
                                                        c"(".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_478.live()
                                                }),
                                                Grammar::Optional_Identifier_ptr(
                                                    this as *mut Grammar,
                                                    Grammar::Sequence(this as *mut Grammar, {
                                                        vector_Symbol_ptr::__Cr_ctor_T_65955(
                                                            t_479.p(),
                                                            initializer_list::<*mut Symbol> {
                                                                __begin_: {
                                                                    t_483 = [
                                                                        &raw mut (*this).name,
                                                                        Grammar::Token(this as *mut Grammar, {
                                                                            <basic_string<i8>>::ctor_0(
                                                                                t_480.p(),
                                                                                c":".as_ptr(),
                                                                                rt::zeroed!(allocator<i8>),
                                                                            );
                                                                            t_480.live()
                                                                        }),
                                                                    ];
                                                                    &raw const t_483
                                                                }
                                                                    as *const *mut Symbol,
                                                                __size_: 2,
                                                            },
                                                        );
                                                        t_479.live()
                                                    }),
                                                ),
                                                &raw mut (*this).type_,
                                                Grammar::Token(this as *mut Grammar, {
                                                    <basic_string<i8>>::ctor_0(
                                                        t_481.p(),
                                                        c")".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_481.live()
                                                }),
                                                Grammar::Token(this as *mut Grammar, {
                                                    <basic_string<i8>>::ctor_0(
                                                        t_482.p(),
                                                        c":".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_482.live()
                                                }),
                                                &raw mut (*this).block,
                                            ];
                                            &raw const t_484
                                        } as *const *mut Symbol,
                                        __size_: 7,
                                    },
                                );
                                t_476.live()
                            },
                            Some(MakeTypeswitchCase),
                        )];
                        t_485.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size_: 1,
                },
            );
        }

        {
            let mut t_489 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_486, vector_Symbol_ptr);
            rt::temp!(t_488, basic_string<i8>);
            let mut t_490 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_487, vector_Symbol_ptr);
            rt::temp!(t_491, [Rule; 2]);
            Symbol::ctor(
                &raw mut (*this).optionalBody,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_491.p() = [
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_486.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_489 = [&raw mut (*this).block];
                                                &raw const t_489
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_486.live()
                                },
                                Some(Grammar::CastParseResult_Statement_ptr_b4f3),
                            ),
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_487.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_490 = [Grammar::Token(this as *mut Grammar, {
                                                    <basic_string<i8>>::ctor_0(
                                                        t_488.p(),
                                                        c";".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_488.live()
                                                })];
                                                &raw const t_490
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_487.live()
                                },
                                Some(Grammar::YieldDefaultValue_optional_Statement_ptr),
                            ),
                        ];
                        t_491.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size_: 2,
                },
            );
        }

        {
            rt::temp!(t_493, basic_string<i8>);
            rt::temp!(t_495, basic_string<i8>);
            let mut t_497 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_494, vector_Symbol_ptr);
            rt::temp!(t_496, basic_string<i8>);
            let mut t_498 = rt::room!([*mut Symbol; 8]);
            rt::temp!(t_492, vector_Symbol_ptr);
            rt::temp!(t_499, [Rule; 1]);
            Symbol::ctor(
                &raw mut (*this).method,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_499.p() = [Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_492.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_498 = [
                                                Grammar::CheckIf(
                                                    this as *mut Grammar,
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_493.p(),
                                                            c"transitioning".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_493.live()
                                                    }),
                                                ),
                                                Grammar::Optional_string(
                                                    this as *mut Grammar,
                                                    Grammar::Sequence(this as *mut Grammar, {
                                                        vector_Symbol_ptr::__Cr_ctor_T_65955(
                                                            t_494.p(),
                                                            initializer_list::<*mut Symbol> {
                                                                __begin_: {
                                                                    t_497 = [
                                                                        Grammar::Token(this as *mut Grammar, {
                                                                            <basic_string<i8>>::ctor_0(
                                                                                t_495.p(),
                                                                                c"operator".as_ptr(),
                                                                                rt::zeroed!(allocator<i8>),
                                                                            );
                                                                            t_495.live()
                                                                        }),
                                                                        &raw mut (*this).externalString,
                                                                    ];
                                                                    &raw const t_497
                                                                }
                                                                    as *const *mut Symbol,
                                                                __size_: 2,
                                                            },
                                                        );
                                                        t_494.live()
                                                    }),
                                                ),
                                                Grammar::Token(this as *mut Grammar, {
                                                    <basic_string<i8>>::ctor_0(
                                                        t_496.p(),
                                                        c"macro".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_496.live()
                                                }),
                                                &raw mut (*this).name,
                                                &raw mut (*this).parameterListNoVararg,
                                                &raw mut (*this).returnType,
                                                (*this).optionalLabelList,
                                                &raw mut (*this).block,
                                            ];
                                            &raw const t_498
                                        } as *const *mut Symbol,
                                        __size_: 8,
                                    },
                                );
                                t_492.live()
                            },
                            Some(MakeMethodDeclaration),
                        )];
                        t_499.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size_: 1,
                },
            );
        }

        {
            rt::temp!(t_501, basic_string<i8>);
            rt::temp!(t_502, basic_string<i8>);
            let mut t_505 = rt::room!([*mut Symbol; 4]);
            rt::temp!(t_500, vector_Symbol_ptr);
            rt::temp!(t_504, basic_string<i8>);
            let mut t_506 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_503, vector_Symbol_ptr);
            rt::temp!(t_507, [Rule; 2]);
            Symbol::ctor(
                &raw mut (*this).optionalClassBody,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_507.p() = [
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_500.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_505 = [
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_501.p(),
                                                            c"{".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_501.live()
                                                    }),
                                                    Grammar::List_Declaration_ptr(
                                                        this as *mut Grammar,
                                                        &raw mut (*this).method,
                                                        __Cr_optional_15d95::<*mut Symbol>::__Cr_new_192e9(),
                                                    ),
                                                    Grammar::List_ClassFieldExpression(
                                                        this as *mut Grammar,
                                                        &raw mut (*this).classField,
                                                        __Cr_optional_15d95::<*mut Symbol>::__Cr_new_192e9(),
                                                    ),
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_502.p(),
                                                            c"}".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_502.live()
                                                    }),
                                                ];
                                                &raw const t_505
                                            }
                                                as *const *mut Symbol,
                                            __size_: 4,
                                        },
                                    );
                                    t_500.live()
                                },
                                Some(MakeClassBody),
                            ),
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_503.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_506 = [Grammar::Token(this as *mut Grammar, {
                                                    <basic_string<i8>>::ctor_0(
                                                        t_504.p(),
                                                        c";".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_504.live()
                                                })];
                                                &raw const t_506
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_503.live()
                                },
                                Some(Grammar::YieldDefaultValue_optional_ClassBody_ptr),
                            ),
                        ];
                        t_507.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size_: 2,
                },
            );
        }

        {
            rt::temp!(t_511, basic_string<i8>);
            rt::temp!(t_512, basic_string<i8>);
            rt::temp!(t_513, basic_string<i8>);
            rt::temp!(t_514, basic_string<i8>);
            let mut t_608 = rt::room!([*mut Symbol; 8]);
            rt::temp!(t_510, vector_Symbol_ptr);
            rt::temp!(t_516, basic_string<i8>);
            rt::temp!(t_517, basic_string<i8>);
            rt::temp!(t_518, basic_string<i8>);
            rt::temp!(t_519, basic_string<i8>);
            let mut t_609 = rt::room!([*mut Symbol; 7]);
            rt::temp!(t_515, vector_Symbol_ptr);
            rt::temp!(t_521, basic_string<i8>);
            rt::temp!(t_522, basic_string<i8>);
            rt::temp!(t_524, [basic_string<i8>; 2]);
            rt::temp!(t_523, vector_string);
            rt::temp!(t_526, basic_string<i8>);
            rt::temp!(t_528, basic_string<i8>);
            let mut t_610 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_527, vector_Symbol_ptr);
            let mut t_611 = rt::room!([*mut Symbol; 9]);
            rt::temp!(t_520, vector_Symbol_ptr);
            rt::temp!(t_530, basic_string<i8>);
            rt::temp!(t_531, basic_string<i8>);
            rt::temp!(t_532, basic_string<i8>);
            let mut t_612 = rt::room!([*mut Symbol; 8]);
            rt::temp!(t_529, vector_Symbol_ptr);
            rt::temp!(t_534, basic_string<i8>);
            rt::temp!(t_535, basic_string<i8>);
            rt::temp!(t_536, basic_string<i8>);
            rt::temp!(t_537, basic_string<i8>);
            rt::temp!(t_538, basic_string<i8>);
            let mut t_613 = rt::room!([*mut Symbol; 9]);
            rt::temp!(t_533, vector_Symbol_ptr);
            rt::temp!(t_540, basic_string<i8>);
            rt::temp!(t_541, basic_string<i8>);
            rt::temp!(t_543, basic_string<i8>);
            let mut t_614 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_542, vector_Symbol_ptr);
            rt::temp!(t_545, basic_string<i8>);
            let mut t_615 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_544, vector_Symbol_ptr);
            rt::temp!(t_547, basic_string<i8>);
            let mut t_616 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_546, vector_Symbol_ptr);
            rt::temp!(t_548, basic_string<i8>);
            let mut t_617 = rt::room!([*mut Symbol; 9]);
            rt::temp!(t_539, vector_Symbol_ptr);
            rt::temp!(t_550, basic_string<i8>);
            rt::temp!(t_551, basic_string<i8>);
            rt::temp!(t_552, basic_string<i8>);
            let mut t_618 = rt::room!([*mut Symbol; 6]);
            rt::temp!(t_549, vector_Symbol_ptr);
            rt::temp!(t_554, basic_string<i8>);
            let mut t_619 = rt::room!([*mut Symbol; 6]);
            rt::temp!(t_553, vector_Symbol_ptr);
            rt::temp!(t_556, basic_string<i8>);
            rt::temp!(t_557, basic_string<i8>);
            rt::temp!(t_559, basic_string<i8>);
            let mut t_620 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_558, vector_Symbol_ptr);
            rt::temp!(t_560, basic_string<i8>);
            rt::temp!(t_562, basic_string<i8>);
            let mut t_621 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_561, vector_Symbol_ptr);
            rt::temp!(t_563, basic_string<i8>);
            let mut t_622 = rt::room!([*mut Symbol; 12]);
            rt::temp!(t_555, vector_Symbol_ptr);
            rt::temp!(t_565, basic_string<i8>);
            rt::temp!(t_566, basic_string<i8>);
            rt::temp!(t_567, basic_string<i8>);
            rt::temp!(t_568, basic_string<i8>);
            rt::temp!(t_569, basic_string<i8>);
            let mut t_623 = rt::room!([*mut Symbol; 10]);
            rt::temp!(t_564, vector_Symbol_ptr);
            rt::temp!(t_571, basic_string<i8>);
            rt::temp!(t_572, basic_string<i8>);
            rt::temp!(t_573, basic_string<i8>);
            rt::temp!(t_574, basic_string<i8>);
            let mut t_624 = rt::room!([*mut Symbol; 7]);
            rt::temp!(t_570, vector_Symbol_ptr);
            rt::temp!(t_576, basic_string<i8>);
            rt::temp!(t_578, basic_string<i8>);
            let mut t_625 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_577, vector_Symbol_ptr);
            rt::temp!(t_579, basic_string<i8>);
            let mut t_626 = rt::room!([*mut Symbol; 10]);
            rt::temp!(t_575, vector_Symbol_ptr);
            rt::temp!(t_581, basic_string<i8>);
            rt::temp!(t_582, basic_string<i8>);
            rt::temp!(t_583, basic_string<i8>);
            let mut t_627 = rt::room!([*mut Symbol; 9]);
            rt::temp!(t_580, vector_Symbol_ptr);
            rt::temp!(t_585, basic_string<i8>);
            let mut t_628 = rt::room!([*mut Symbol; 8]);
            rt::temp!(t_584, vector_Symbol_ptr);
            rt::temp!(t_587, basic_string<i8>);
            rt::temp!(t_589, basic_string<i8>);
            rt::temp!(t_590, basic_string<i8>);
            let mut t_629 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_588, vector_Symbol_ptr);
            let mut t_630 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_586, vector_Symbol_ptr);
            rt::temp!(t_592, basic_string<i8>);
            rt::temp!(t_593, basic_string<i8>);
            rt::temp!(t_595, basic_string<i8>);
            let mut t_631 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_594, vector_Symbol_ptr);
            rt::temp!(t_597, basic_string<i8>);
            let mut t_632 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_596, vector_Symbol_ptr);
            rt::temp!(t_598, basic_string<i8>);
            rt::temp!(t_599, basic_string<i8>);
            rt::temp!(t_601, basic_string<i8>);
            rt::temp!(t_602, basic_string<i8>);
            let mut t_633 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_600, vector_Symbol_ptr);
            rt::temp!(t_603, basic_string<i8>);
            let mut t_634 = rt::room!([*mut Symbol; 9]);
            rt::temp!(t_591, vector_Symbol_ptr);
            rt::temp!(t_605, basic_string<i8>);
            rt::temp!(t_606, basic_string<i8>);
            rt::temp!(t_607, basic_string<i8>);
            let mut t_635 = rt::room!([*mut Symbol; 5]);
            rt::temp!(t_604, vector_Symbol_ptr);
            rt::temp!(t_508, [Rule; 17]);
            Symbol::ctor(
                &raw mut (*this).declaration,
                initializer_list::<Rule> {
                    __begin_: {
                        {
                            let a_509 = t_508.p() as *mut Rule;
                            *a_509 = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_510.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_608 = [
                                                    (*this).annotations,
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_511.p(),
                                                            c"const".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_511.live()
                                                    }),
                                                    &raw mut (*this).name,
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_512.p(),
                                                            c":".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_512.live()
                                                    }),
                                                    &raw mut (*this).type_,
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_513.p(),
                                                            c"=".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_513.live()
                                                    }),
                                                    (*this).expression,
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_514.p(),
                                                            c";".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_514.live()
                                                    }),
                                                ];
                                                &raw const t_608
                                            }
                                                as *const *mut Symbol,
                                            __size_: 8,
                                        },
                                    );
                                    t_510.live()
                                },
                                Some(MakeConstDeclaration),
                            );

                            *a_509.add(1) = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_515.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_609 = [
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_516.p(),
                                                            c"const".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_516.live()
                                                    }),
                                                    &raw mut (*this).name,
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_517.p(),
                                                            c":".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_517.live()
                                                    }),
                                                    &raw mut (*this).type_,
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_518.p(),
                                                            c"generates".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_518.live()
                                                    }),
                                                    &raw mut (*this).externalString,
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_519.p(),
                                                            c";".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_519.live()
                                                    }),
                                                ];
                                                &raw const t_609
                                            }
                                                as *const *mut Symbol,
                                            __size_: 7,
                                        },
                                    );
                                    t_515.live()
                                },
                                AsSingletonVector_Declaration_ptr_a44e(),
                            );

                            *a_509.add(2) = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_520.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_611 = [
                                                    (*this).annotations,
                                                    Grammar::CheckIf(
                                                        this as *mut Grammar,
                                                        Grammar::Token(this as *mut Grammar, {
                                                            <basic_string<i8>>::ctor_0(
                                                                t_521.p(),
                                                                c"extern".as_ptr(),
                                                                rt::zeroed!(allocator<i8>),
                                                            );
                                                            t_521.live()
                                                        }),
                                                    ),
                                                    Grammar::CheckIf(
                                                        this as *mut Grammar,
                                                        Grammar::Token(this as *mut Grammar, {
                                                            <basic_string<i8>>::ctor_0(
                                                                t_522.p(),
                                                                c"transient".as_ptr(),
                                                                rt::zeroed!(allocator<i8>),
                                                            );
                                                            t_522.live()
                                                        }),
                                                    ),
                                                    Self::OneOf(this, {
                                                        vector_string::__Cr_ctor_initializer_list_string_bb016(
                                                            t_523.p(),
                                                            initializer_list::<basic_string<i8>> {
                                                                __begin_: {
                                                                    {
                                                                        let a_525 = t_524.p() as *mut basic_string<i8>;
                                                                        <basic_string<i8>>::ctor_0(
                                                                            a_525,
                                                                            c"class".as_ptr(),
                                                                            rt::zeroed!(allocator<i8>),
                                                                        );

                                                                        <basic_string<i8>>::ctor_0(
                                                                            a_525.add(1),
                                                                            c"shape".as_ptr(),
                                                                            rt::zeroed!(allocator<i8>),
                                                                        );
                                                                    }
                                                                    t_524.live()
                                                                }
                                                                    as *const basic_string<i8>,
                                                                __size_: 2,
                                                            },
                                                        );
                                                        t_523.live()
                                                    }),
                                                    &raw mut (*this).name,
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_526.p(),
                                                            c"extends".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_526.live()
                                                    }),
                                                    &raw mut (*this).type_,
                                                    Grammar::Optional_string(
                                                        this as *mut Grammar,
                                                        Grammar::Sequence(this as *mut Grammar, {
                                                            vector_Symbol_ptr::__Cr_ctor_T_65955(
                                                                t_527.p(),
                                                                initializer_list::<*mut Symbol> {
                                                                    __begin_: {
                                                                        t_610 = [
                                                                            Grammar::Token(this as *mut Grammar, {
                                                                                <basic_string<i8>>::ctor_0(
                                                                                    t_528.p(),
                                                                                    c"generates".as_ptr(),
                                                                                    rt::zeroed!(allocator<i8>),
                                                                                );
                                                                                t_528.live()
                                                                            }),
                                                                            &raw mut (*this).externalString,
                                                                        ];
                                                                        &raw const t_610
                                                                    }
                                                                        as *const *mut Symbol,
                                                                    __size_: 2,
                                                                },
                                                            );
                                                            t_527.live()
                                                        }),
                                                    ),
                                                    &raw mut (*this).optionalClassBody,
                                                ];
                                                &raw const t_611
                                            }
                                                as *const *mut Symbol,
                                            __size_: 9,
                                        },
                                    );
                                    t_520.live()
                                },
                                Some(MakeClassDeclaration),
                            );

                            *a_509.add(3) = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_529.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_612 = [
                                                    (*this).annotations,
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_530.p(),
                                                            c"struct".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_530.live()
                                                    }),
                                                    &raw mut (*this).name,
                                                    Grammar::TryOrDefault_bc74(
                                                        this as *mut Grammar,
                                                        &raw mut (*this).genericParameters,
                                                    ),
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_531.p(),
                                                            c"{".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_531.live()
                                                    }),
                                                    Self::ListAllowIfAnnotation_Declaration_ptr(
                                                        this,
                                                        &raw mut (*this).method,
                                                        __Cr_optional_15d95::<*mut Symbol>::__Cr_new_192e9(),
                                                    ),
                                                    Self::ListAllowIfAnnotation_StructFieldExpression(
                                                        this,
                                                        &raw mut (*this).structField,
                                                        __Cr_optional_15d95::<*mut Symbol>::__Cr_new_192e9(),
                                                    ),
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_532.p(),
                                                            c"}".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_532.live()
                                                    }),
                                                ];
                                                &raw const t_612
                                            }
                                                as *const *mut Symbol,
                                            __size_: 8,
                                        },
                                    );
                                    t_529.live()
                                },
                                AsSingletonVector_Declaration_ptr_801d(),
                            );

                            *a_509.add(4) = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_533.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_613 = [
                                                    (*this).annotations,
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_534.p(),
                                                            c"bitfield".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_534.live()
                                                    }),
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_535.p(),
                                                            c"struct".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_535.live()
                                                    }),
                                                    &raw mut (*this).name,
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_536.p(),
                                                            c"extends".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_536.live()
                                                    }),
                                                    &raw mut (*this).type_,
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_537.p(),
                                                            c"{".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_537.live()
                                                    }),
                                                    Self::ListAllowIfAnnotation_BitFieldDeclaration(
                                                        this,
                                                        &raw mut (*this).bitFieldDeclaration,
                                                        __Cr_optional_15d95::<*mut Symbol>::__Cr_new_192e9(),
                                                    ),
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_538.p(),
                                                            c"}".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_538.live()
                                                    }),
                                                ];
                                                &raw const t_613
                                            }
                                                as *const *mut Symbol,
                                            __size_: 9,
                                        },
                                    );
                                    t_533.live()
                                },
                                AsSingletonVector_Declaration_ptr_9437(),
                            );

                            *a_509.add(5) = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_539.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_617 = [
                                                    (*this).annotations,
                                                    Grammar::CheckIf(
                                                        this as *mut Grammar,
                                                        Grammar::Token(this as *mut Grammar, {
                                                            <basic_string<i8>>::ctor_0(
                                                                t_540.p(),
                                                                c"transient".as_ptr(),
                                                                rt::zeroed!(allocator<i8>),
                                                            );
                                                            t_540.live()
                                                        }),
                                                    ),
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_541.p(),
                                                            c"type".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_541.live()
                                                    }),
                                                    &raw mut (*this).name,
                                                    Grammar::TryOrDefault_bc74(
                                                        this as *mut Grammar,
                                                        &raw mut (*this).genericParameters,
                                                    ),
                                                    Grammar::Optional_TypeExpression_ptr(
                                                        this as *mut Grammar,
                                                        Grammar::Sequence(this as *mut Grammar, {
                                                            vector_Symbol_ptr::__Cr_ctor_T_65955(
                                                                t_542.p(),
                                                                initializer_list::<*mut Symbol> {
                                                                    __begin_: {
                                                                        t_614 = [
                                                                            Grammar::Token(this as *mut Grammar, {
                                                                                <basic_string<i8>>::ctor_0(
                                                                                    t_543.p(),
                                                                                    c"extends".as_ptr(),
                                                                                    rt::zeroed!(allocator<i8>),
                                                                                );
                                                                                t_543.live()
                                                                            }),
                                                                            &raw mut (*this).type_,
                                                                        ];
                                                                        &raw const t_614
                                                                    }
                                                                        as *const *mut Symbol,
                                                                    __size_: 2,
                                                                },
                                                            );
                                                            t_542.live()
                                                        }),
                                                    ),
                                                    Grammar::Optional_string(
                                                        this as *mut Grammar,
                                                        Grammar::Sequence(this as *mut Grammar, {
                                                            vector_Symbol_ptr::__Cr_ctor_T_65955(
                                                                t_544.p(),
                                                                initializer_list::<*mut Symbol> {
                                                                    __begin_: {
                                                                        t_615 = [
                                                                            Grammar::Token(this as *mut Grammar, {
                                                                                <basic_string<i8>>::ctor_0(
                                                                                    t_545.p(),
                                                                                    c"generates".as_ptr(),
                                                                                    rt::zeroed!(allocator<i8>),
                                                                                );
                                                                                t_545.live()
                                                                            }),
                                                                            &raw mut (*this).externalString,
                                                                        ];
                                                                        &raw const t_615
                                                                    }
                                                                        as *const *mut Symbol,
                                                                    __size_: 2,
                                                                },
                                                            );
                                                            t_544.live()
                                                        }),
                                                    ),
                                                    Grammar::Optional_string(
                                                        this as *mut Grammar,
                                                        Grammar::Sequence(this as *mut Grammar, {
                                                            vector_Symbol_ptr::__Cr_ctor_T_65955(
                                                                t_546.p(),
                                                                initializer_list::<*mut Symbol> {
                                                                    __begin_: {
                                                                        t_616 = [
                                                                            Grammar::Token(this as *mut Grammar, {
                                                                                <basic_string<i8>>::ctor_0(
                                                                                    t_547.p(),
                                                                                    c"constexpr".as_ptr(),
                                                                                    rt::zeroed!(allocator<i8>),
                                                                                );
                                                                                t_547.live()
                                                                            }),
                                                                            &raw mut (*this).externalString,
                                                                        ];
                                                                        &raw const t_616
                                                                    }
                                                                        as *const *mut Symbol,
                                                                    __size_: 2,
                                                                },
                                                            );
                                                            t_546.live()
                                                        }),
                                                    ),
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_548.p(),
                                                            c";".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_548.live()
                                                    }),
                                                ];
                                                &raw const t_617
                                            }
                                                as *const *mut Symbol,
                                            __size_: 9,
                                        },
                                    );
                                    t_539.live()
                                },
                                Some(MakeAbstractTypeDeclaration),
                            );

                            *a_509.add(6) = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_549.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_618 = [
                                                    (*this).annotations,
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_550.p(),
                                                            c"type".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_550.live()
                                                    }),
                                                    &raw mut (*this).name,
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_551.p(),
                                                            c"=".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_551.live()
                                                    }),
                                                    &raw mut (*this).type_,
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_552.p(),
                                                            c";".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_552.live()
                                                    }),
                                                ];
                                                &raw const t_618
                                            }
                                                as *const *mut Symbol,
                                            __size_: 6,
                                        },
                                    );
                                    t_549.live()
                                },
                                Some(MakeTypeAliasDeclaration),
                            );

                            *a_509.add(7) = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_553.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_619 = [
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_554.p(),
                                                            c"intrinsic".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_554.live()
                                                    }),
                                                    &raw mut (*this).intrinsicName,
                                                    Grammar::TryOrDefault_bc74(
                                                        this as *mut Grammar,
                                                        &raw mut (*this).genericParameters,
                                                    ),
                                                    &raw mut (*this).parameterListNoVararg,
                                                    &raw mut (*this).returnType,
                                                    &raw mut (*this).optionalBody,
                                                ];
                                                &raw const t_619
                                            }
                                                as *const *mut Symbol,
                                            __size_: 6,
                                        },
                                    );
                                    t_553.live()
                                },
                                AsSingletonVector_Declaration_ptr_9b49(),
                            );

                            *a_509.add(8) = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_555.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_622 = [
                                                    (*this).annotations,
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_556.p(),
                                                            c"extern".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_556.live()
                                                    }),
                                                    Grammar::CheckIf(
                                                        this as *mut Grammar,
                                                        Grammar::Token(this as *mut Grammar, {
                                                            <basic_string<i8>>::ctor_0(
                                                                t_557.p(),
                                                                c"transitioning".as_ptr(),
                                                                rt::zeroed!(allocator<i8>),
                                                            );
                                                            t_557.live()
                                                        }),
                                                    ),
                                                    Grammar::Optional_string(
                                                        this as *mut Grammar,
                                                        Grammar::Sequence(this as *mut Grammar, {
                                                            vector_Symbol_ptr::__Cr_ctor_T_65955(
                                                                t_558.p(),
                                                                initializer_list::<*mut Symbol> {
                                                                    __begin_: {
                                                                        t_620 = [
                                                                            Grammar::Token(this as *mut Grammar, {
                                                                                <basic_string<i8>>::ctor_0(
                                                                                    t_559.p(),
                                                                                    c"operator".as_ptr(),
                                                                                    rt::zeroed!(allocator<i8>),
                                                                                );
                                                                                t_559.live()
                                                                            }),
                                                                            &raw mut (*this).externalString,
                                                                        ];
                                                                        &raw const t_620
                                                                    }
                                                                        as *const *mut Symbol,
                                                                    __size_: 2,
                                                                },
                                                            );
                                                            t_558.live()
                                                        }),
                                                    ),
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_560.p(),
                                                            c"macro".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_560.live()
                                                    }),
                                                    Grammar::Optional_string(
                                                        this as *mut Grammar,
                                                        Grammar::Sequence(this as *mut Grammar, {
                                                            vector_Symbol_ptr::__Cr_ctor_T_65955(
                                                                t_561.p(),
                                                                initializer_list::<*mut Symbol> {
                                                                    __begin_: {
                                                                        t_621 = [
                                                                            &raw mut (*this).identifier,
                                                                            Grammar::Token(this as *mut Grammar, {
                                                                                <basic_string<i8>>::ctor_0(
                                                                                    t_562.p(),
                                                                                    c"::".as_ptr(),
                                                                                    rt::zeroed!(allocator<i8>),
                                                                                );
                                                                                t_562.live()
                                                                            }),
                                                                        ];
                                                                        &raw const t_621
                                                                    }
                                                                        as *const *mut Symbol,
                                                                    __size_: 2,
                                                                },
                                                            );
                                                            t_561.live()
                                                        }),
                                                    ),
                                                    &raw mut (*this).name,
                                                    Grammar::TryOrDefault_bc74(
                                                        this as *mut Grammar,
                                                        &raw mut (*this).genericParameters,
                                                    ),
                                                    &raw mut (*this).typeListMaybeVarArgs,
                                                    &raw mut (*this).returnType,
                                                    (*this).optionalLabelList,
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_563.p(),
                                                            c";".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_563.live()
                                                    }),
                                                ];
                                                &raw const t_622
                                            }
                                                as *const *mut Symbol,
                                            __size_: 12,
                                        },
                                    );
                                    t_555.live()
                                },
                                Some(MakeExternalMacro),
                            );

                            *a_509.add(9) = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_564.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_623 = [
                                                    (*this).annotations,
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_565.p(),
                                                            c"extern".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_565.live()
                                                    }),
                                                    Grammar::CheckIf(
                                                        this as *mut Grammar,
                                                        Grammar::Token(this as *mut Grammar, {
                                                            <basic_string<i8>>::ctor_0(
                                                                t_566.p(),
                                                                c"transitioning".as_ptr(),
                                                                rt::zeroed!(allocator<i8>),
                                                            );
                                                            t_566.live()
                                                        }),
                                                    ),
                                                    Grammar::CheckIf(
                                                        this as *mut Grammar,
                                                        Grammar::Token(this as *mut Grammar, {
                                                            <basic_string<i8>>::ctor_0(
                                                                t_567.p(),
                                                                c"javascript".as_ptr(),
                                                                rt::zeroed!(allocator<i8>),
                                                            );
                                                            t_567.live()
                                                        }),
                                                    ),
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_568.p(),
                                                            c"builtin".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_568.live()
                                                    }),
                                                    &raw mut (*this).name,
                                                    Grammar::TryOrDefault_bc74(
                                                        this as *mut Grammar,
                                                        &raw mut (*this).genericParameters,
                                                    ),
                                                    &raw mut (*this).typeListMaybeVarArgs,
                                                    &raw mut (*this).returnType,
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_569.p(),
                                                            c";".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_569.live()
                                                    }),
                                                ];
                                                &raw const t_623
                                            }
                                                as *const *mut Symbol,
                                            __size_: 10,
                                        },
                                    );
                                    t_564.live()
                                },
                                Some(MakeExternalBuiltin),
                            );

                            *a_509.add(10) = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_570.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_624 = [
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_571.p(),
                                                            c"extern".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_571.live()
                                                    }),
                                                    Grammar::CheckIf(
                                                        this as *mut Grammar,
                                                        Grammar::Token(this as *mut Grammar, {
                                                            <basic_string<i8>>::ctor_0(
                                                                t_572.p(),
                                                                c"transitioning".as_ptr(),
                                                                rt::zeroed!(allocator<i8>),
                                                            );
                                                            t_572.live()
                                                        }),
                                                    ),
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_573.p(),
                                                            c"runtime".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_573.live()
                                                    }),
                                                    &raw mut (*this).name,
                                                    &raw mut (*this).typeListMaybeVarArgs,
                                                    &raw mut (*this).returnType,
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_574.p(),
                                                            c";".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_574.live()
                                                    }),
                                                ];
                                                &raw const t_624
                                            }
                                                as *const *mut Symbol,
                                            __size_: 7,
                                        },
                                    );
                                    t_570.live()
                                },
                                AsSingletonVector_Declaration_ptr_a709(),
                            );

                            *a_509.add(11) = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_575.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_626 = [
                                                    (*this).annotations,
                                                    Grammar::CheckIf(
                                                        this as *mut Grammar,
                                                        Grammar::Token(this as *mut Grammar, {
                                                            <basic_string<i8>>::ctor_0(
                                                                t_576.p(),
                                                                c"transitioning".as_ptr(),
                                                                rt::zeroed!(allocator<i8>),
                                                            );
                                                            t_576.live()
                                                        }),
                                                    ),
                                                    Grammar::Optional_string(
                                                        this as *mut Grammar,
                                                        Grammar::Sequence(this as *mut Grammar, {
                                                            vector_Symbol_ptr::__Cr_ctor_T_65955(
                                                                t_577.p(),
                                                                initializer_list::<*mut Symbol> {
                                                                    __begin_: {
                                                                        t_625 = [
                                                                            Grammar::Token(this as *mut Grammar, {
                                                                                <basic_string<i8>>::ctor_0(
                                                                                    t_578.p(),
                                                                                    c"operator".as_ptr(),
                                                                                    rt::zeroed!(allocator<i8>),
                                                                                );
                                                                                t_578.live()
                                                                            }),
                                                                            &raw mut (*this).externalString,
                                                                        ];
                                                                        &raw const t_625
                                                                    }
                                                                        as *const *mut Symbol,
                                                                    __size_: 2,
                                                                },
                                                            );
                                                            t_577.live()
                                                        }),
                                                    ),
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_579.p(),
                                                            c"macro".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_579.live()
                                                    }),
                                                    &raw mut (*this).name,
                                                    Grammar::TryOrDefault_bc74(
                                                        this as *mut Grammar,
                                                        &raw mut (*this).genericParameters,
                                                    ),
                                                    &raw mut (*this).parameterListNoVararg,
                                                    &raw mut (*this).returnType,
                                                    (*this).optionalLabelList,
                                                    &raw mut (*this).optionalBody,
                                                ];
                                                &raw const t_626
                                            }
                                                as *const *mut Symbol,
                                            __size_: 10,
                                        },
                                    );
                                    t_575.live()
                                },
                                Some(MakeTorqueMacroDeclaration),
                            );

                            *a_509.add(12) = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_580.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_627 = [
                                                    (*this).annotations,
                                                    Grammar::CheckIf(
                                                        this as *mut Grammar,
                                                        Grammar::Token(this as *mut Grammar, {
                                                            <basic_string<i8>>::ctor_0(
                                                                t_581.p(),
                                                                c"transitioning".as_ptr(),
                                                                rt::zeroed!(allocator<i8>),
                                                            );
                                                            t_581.live()
                                                        }),
                                                    ),
                                                    Grammar::CheckIf(
                                                        this as *mut Grammar,
                                                        Grammar::Token(this as *mut Grammar, {
                                                            <basic_string<i8>>::ctor_0(
                                                                t_582.p(),
                                                                c"javascript".as_ptr(),
                                                                rt::zeroed!(allocator<i8>),
                                                            );
                                                            t_582.live()
                                                        }),
                                                    ),
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_583.p(),
                                                            c"builtin".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_583.live()
                                                    }),
                                                    &raw mut (*this).name,
                                                    Grammar::TryOrDefault_bc74(
                                                        this as *mut Grammar,
                                                        &raw mut (*this).genericParameters,
                                                    ),
                                                    &raw mut (*this).parameterListAllowVararg,
                                                    &raw mut (*this).returnType,
                                                    &raw mut (*this).optionalBody,
                                                ];
                                                &raw const t_627
                                            }
                                                as *const *mut Symbol,
                                            __size_: 9,
                                        },
                                    );
                                    t_580.live()
                                },
                                Some(MakeTorqueBuiltinDeclaration),
                            );

                            *a_509.add(13) = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_584.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_628 = [
                                                    (*this).annotations,
                                                    Grammar::CheckIf(
                                                        this as *mut Grammar,
                                                        Grammar::Token(this as *mut Grammar, {
                                                            <basic_string<i8>>::ctor_0(
                                                                t_585.p(),
                                                                c"transitioning".as_ptr(),
                                                                rt::zeroed!(allocator<i8>),
                                                            );
                                                            t_585.live()
                                                        }),
                                                    ),
                                                    &raw mut (*this).name,
                                                    &raw mut (*this).genericSpecializationTypeList,
                                                    &raw mut (*this).parameterListAllowVararg,
                                                    &raw mut (*this).returnType,
                                                    (*this).optionalLabelList,
                                                    &raw mut (*this).block,
                                                ];
                                                &raw const t_628
                                            }
                                                as *const *mut Symbol,
                                            __size_: 8,
                                        },
                                    );
                                    t_584.live()
                                },
                                Some(MakeSpecializationDeclaration),
                            );

                            *a_509.add(14) = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_586.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_630 = [
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_587.p(),
                                                            c"#include".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_587.live()
                                                    }),
                                                    Grammar::Optional_string(
                                                        this as *mut Grammar,
                                                        Grammar::Sequence(this as *mut Grammar, {
                                                            vector_Symbol_ptr::__Cr_ctor_T_65955(
                                                                t_588.p(),
                                                                initializer_list::<*mut Symbol> {
                                                                    __begin_: {
                                                                        t_629 = [
                                                                            Grammar::Token(this as *mut Grammar, {
                                                                                <basic_string<i8>>::ctor_0(
                                                                                    t_589.p(),
                                                                                    c"[".as_ptr(),
                                                                                    rt::zeroed!(allocator<i8>),
                                                                                );
                                                                                t_589.live()
                                                                            }),
                                                                            &raw mut (*this).externalString,
                                                                            Grammar::Token(this as *mut Grammar, {
                                                                                <basic_string<i8>>::ctor_0(
                                                                                    t_590.p(),
                                                                                    c"]".as_ptr(),
                                                                                    rt::zeroed!(allocator<i8>),
                                                                                );
                                                                                t_590.live()
                                                                            }),
                                                                        ];
                                                                        &raw const t_629
                                                                    }
                                                                        as *const *mut Symbol,
                                                                    __size_: 3,
                                                                },
                                                            );
                                                            t_588.live()
                                                        }),
                                                    ),
                                                    &raw mut (*this).externalString,
                                                ];
                                                &raw const t_630
                                            }
                                                as *const *mut Symbol,
                                            __size_: 3,
                                        },
                                    );
                                    t_586.live()
                                },
                                AsSingletonVector_Declaration_ptr_9706(),
                            );

                            *a_509.add(15) = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_591.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_634 = [
                                                    Grammar::CheckIf(
                                                        this as *mut Grammar,
                                                        Grammar::Token(this as *mut Grammar, {
                                                            <basic_string<i8>>::ctor_0(
                                                                t_592.p(),
                                                                c"extern".as_ptr(),
                                                                rt::zeroed!(allocator<i8>),
                                                            );
                                                            t_592.live()
                                                        }),
                                                    ),
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_593.p(),
                                                            c"enum".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_593.live()
                                                    }),
                                                    &raw mut (*this).name,
                                                    Grammar::Optional_TypeExpression_ptr(
                                                        this as *mut Grammar,
                                                        Grammar::Sequence(this as *mut Grammar, {
                                                            vector_Symbol_ptr::__Cr_ctor_T_65955(
                                                                t_594.p(),
                                                                initializer_list::<*mut Symbol> {
                                                                    __begin_: {
                                                                        t_631 = [
                                                                            Grammar::Token(this as *mut Grammar, {
                                                                                <basic_string<i8>>::ctor_0(
                                                                                    t_595.p(),
                                                                                    c"extends".as_ptr(),
                                                                                    rt::zeroed!(allocator<i8>),
                                                                                );
                                                                                t_595.live()
                                                                            }),
                                                                            &raw mut (*this).type_,
                                                                        ];
                                                                        &raw const t_631
                                                                    }
                                                                        as *const *mut Symbol,
                                                                    __size_: 2,
                                                                },
                                                            );
                                                            t_594.live()
                                                        }),
                                                    ),
                                                    Grammar::Optional_string(
                                                        this as *mut Grammar,
                                                        Grammar::Sequence(this as *mut Grammar, {
                                                            vector_Symbol_ptr::__Cr_ctor_T_65955(
                                                                t_596.p(),
                                                                initializer_list::<*mut Symbol> {
                                                                    __begin_: {
                                                                        t_632 = [
                                                                            Grammar::Token(this as *mut Grammar, {
                                                                                <basic_string<i8>>::ctor_0(
                                                                                    t_597.p(),
                                                                                    c"constexpr".as_ptr(),
                                                                                    rt::zeroed!(allocator<i8>),
                                                                                );
                                                                                t_597.live()
                                                                            }),
                                                                            &raw mut (*this).externalString,
                                                                        ];
                                                                        &raw const t_632
                                                                    }
                                                                        as *const *mut Symbol,
                                                                    __size_: 2,
                                                                },
                                                            );
                                                            t_596.live()
                                                        }),
                                                    ),
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_598.p(),
                                                            c"{".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_598.live()
                                                    }),
                                                    Self::NonemptyListAllowIfAnnotation_EnumEntry(
                                                        this,
                                                        &raw mut (*this).enumEntry,
                                                        __Cr_optional_15d95::<*mut Symbol>::__Cr_new_T_389_124fd(
                                                            Grammar::Token(this as *mut Grammar, {
                                                                <basic_string<i8>>::ctor_0(
                                                                    t_599.p(),
                                                                    c",".as_ptr(),
                                                                    rt::zeroed!(allocator<i8>),
                                                                );
                                                                t_599.live()
                                                            }),
                                                        ),
                                                    ),
                                                    Grammar::CheckIf(
                                                        this as *mut Grammar,
                                                        Grammar::Sequence(this as *mut Grammar, {
                                                            vector_Symbol_ptr::__Cr_ctor_T_65955(
                                                                t_600.p(),
                                                                initializer_list::<*mut Symbol> {
                                                                    __begin_: {
                                                                        t_633 = [
                                                                            Grammar::Token(this as *mut Grammar, {
                                                                                <basic_string<i8>>::ctor_0(
                                                                                    t_601.p(),
                                                                                    c",".as_ptr(),
                                                                                    rt::zeroed!(allocator<i8>),
                                                                                );
                                                                                t_601.live()
                                                                            }),
                                                                            Grammar::Token(this as *mut Grammar, {
                                                                                <basic_string<i8>>::ctor_0(
                                                                                    t_602.p(),
                                                                                    c"...".as_ptr(),
                                                                                    rt::zeroed!(allocator<i8>),
                                                                                );
                                                                                t_602.live()
                                                                            }),
                                                                        ];
                                                                        &raw const t_633
                                                                    }
                                                                        as *const *mut Symbol,
                                                                    __size_: 2,
                                                                },
                                                            );
                                                            t_600.live()
                                                        }),
                                                    ),
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_603.p(),
                                                            c"}".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_603.live()
                                                    }),
                                                ];
                                                &raw const t_634
                                            }
                                                as *const *mut Symbol,
                                            __size_: 9,
                                        },
                                    );
                                    t_591.live()
                                },
                                Some(MakeEnumDeclaration),
                            );

                            *a_509.add(16) = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_604.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_635 = [
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_605.p(),
                                                            c"namespace".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_605.live()
                                                    }),
                                                    &raw mut (*this).identifier,
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_606.p(),
                                                            c"{".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_606.live()
                                                    }),
                                                    &raw mut (*this).declarationList,
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_607.p(),
                                                            c"}".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_607.live()
                                                    }),
                                                ];
                                                &raw const t_635
                                            }
                                                as *const *mut Symbol,
                                            __size_: 5,
                                        },
                                    );
                                    t_604.live()
                                },
                                AsSingletonVector_Declaration_ptr_4c8c(),
                            );
                        }
                        t_508.live()
                    } as *const Rule,
                    __size_: 17,
                },
            );
        }

        {
            let mut t_637 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_636, vector_Symbol_ptr);
            rt::temp!(t_638, [Rule; 1]);
            Symbol::ctor(
                &raw mut (*this).declarationList,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_638.p() = [Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_636.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_637 = [Grammar::List_vector_Declaration_ptr(
                                                this as *mut Grammar,
                                                &raw mut (*this).declaration,
                                                __Cr_optional_15d95::<*mut Symbol>::__Cr_new_192e9(),
                                            )];
                                            &raw const t_637
                                        } as *const *mut Symbol,
                                        __size_: 1,
                                    },
                                );
                                t_636.live()
                            },
                            Some(ConcatList),
                        )];
                        t_638.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size_: 1,
                },
            );
        }

        {
            rt::temp!(t_640, basic_string<i8>);
            let mut t_642 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_639, vector_Symbol_ptr);
            let mut t_643 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_641, vector_Symbol_ptr);
            rt::temp!(t_644, vector_Symbol_ptr);
            rt::temp!(t_645, [Rule; 3]);
            Symbol::ctor(
                &raw mut (*this).file,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_645.p() = [
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_639.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_642 = [
                                                    &raw mut (*this).file,
                                                    Grammar::Token(this as *mut Grammar, {
                                                        <basic_string<i8>>::ctor_0(
                                                            t_640.p(),
                                                            c"import".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_640.live()
                                                    }),
                                                    &raw mut (*this).externalString,
                                                ];
                                                &raw const t_642
                                            }
                                                as *const *mut Symbol,
                                            __size_: 3,
                                        },
                                    );
                                    t_639.live()
                                },
                                Some(ProcessTorqueImportDeclaration),
                            ),
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_641.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_643 = [&raw mut (*this).file, &raw mut (*this).declaration];
                                                &raw const t_643
                                            }
                                                as *const *mut Symbol,
                                            __size_: 2,
                                        },
                                    );
                                    t_641.live()
                                },
                                Some(AddGlobalDeclarations),
                            ),
                            Rule::new(
                                {
                                    *t_644.p() = vector_Symbol_ptr::new();
                                    t_644.live()
                                },
                                Some(DefaultAction),
                            ),
                        ];
                        t_645.live()
                    } as *const [Rule; 3] as *const Rule,
                    __size_: 3,
                },
            );
        }

        Grammar::SetWhitespace(this as *mut Grammar, Some(Self::MatchWhitespace));
    }

    /// Result: Identifier*
    #[inline]
    pub unsafe fn OneOf(this: *mut Self, alternatives: *const vector_string) -> *mut Symbol {
        let result: *mut Symbol = Grammar::NewSymbol(this as *mut Grammar, initializer_list::<Rule>::new());
        for s in rt::each(vector_string::begin_const(alternatives).__i_, vector_string::end_const(alternatives).__i_) {
            {
                let mut t_2 = rt::room!([*mut Symbol; 1]);
                rt::temp!(t_1, vector_Symbol_ptr);
                rt::temp!(t_3, Rule);
                Symbol::AddRule(result, {
                    *t_3.p() = Rule::new(
                        {
                            vector_Symbol_ptr::__Cr_ctor_T_65955(
                                t_1.p(),
                                initializer_list::<*mut Symbol> {
                                    __begin_: {
                                        t_2 = [Grammar::Token(this as *mut Grammar, s)];
                                        &raw const t_2
                                    } as *const *mut Symbol,
                                    __size_: 1,
                                },
                            );
                            t_1.live()
                        },
                        Some(MakeIdentifierFromMatchedInput),
                    );
                    t_3.live()
                });
            }
        }
        result
    }

    /// Result: Expression*
    #[inline]
    pub unsafe fn BinaryOperator(this: *mut Self, nextLevel: *mut Symbol, op: *mut Symbol) -> *mut Symbol {
        let result: *mut Symbol = Grammar::NewSymbol(this as *mut Grammar, initializer_list::<Rule>::new());
        {
            let mut t_3 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_1, vector_Symbol_ptr);
            let mut t_4 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_2, vector_Symbol_ptr);
            rt::temp!(t_5, [Rule; 2]);
            Symbol::op_assign(
                result,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_5.p() = [
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_1.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_3 = [nextLevel];
                                                &raw const t_3
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_1.live()
                                },
                                Some(DefaultAction),
                            ),
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_2.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_4 = [result, op, nextLevel];
                                                &raw const t_4
                                            }
                                                as *const *mut Symbol,
                                            __size_: 3,
                                        },
                                    );
                                    t_2.live()
                                },
                                Some(MakeBinaryOperator),
                            ),
                        ];
                        t_5.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size_: 2,
                },
            );
        }
        result
    }
}

/// Adds the parsed input to {CurrentAst}
pub unsafe fn ParseTorque(input: *const basic_string<i8>) {
    rt::local!(build_flags_scope, ContextualVariable_Scope<BuildFlags, BuildFlags>);
    ContextualVariable_Scope::<BuildFlags, BuildFlags>::base_ctor_39_fa9cd(build_flags_scope);
    let _build_flags_scope = rt::guard(build_flags_scope);
    {
        rt::temp!(t_2, TorqueGrammar);
        rt::temp!(t_1, __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>);
        rt::ok!(Grammar::Parse(
            t_1.p(),
            {
                TorqueGrammar::ctor(t_2.p());
                t_2.live()
            } as *mut Grammar,
            input
        ));
        t_1.live();
    }
}

/// The annotation argument parsers run once per V8_TQ_TYPE / V8_TQ_EXTENT_NAME
/// argument; the grammar is immutable after construction, so build it once.
pub unsafe fn AnnotationGrammar() -> *mut TorqueGrammar {
    if AnnotationGrammar_grammar_guard.begin() {
        *AnnotationGrammar_grammar.p() = {
            let p_1 = rt::operator_new(size_of::<TorqueGrammar>()) as *mut TorqueGrammar;
            TorqueGrammar::ctor(p_1);
            p_1
        };
        AnnotationGrammar_grammar_guard.end();
    }
    *AnnotationGrammar_grammar.p()
}

pub static AnnotationGrammar_grammar: rt::Global<*mut TorqueGrammar> = rt::Global::zeroed();

pub static AnnotationGrammar_grammar_guard: rt::StaticGuard = rt::StaticGuard::new();

/// Parse a standalone Torque type or expression without adding a declaration
/// to CurrentAst. Used for the Torque source in V8_TQ_* annotation arguments.
pub unsafe fn ParseTorqueTypeExpression(input: *const basic_string<i8>) -> *mut TypeExpression {
    rt::local!(build_flags_scope, ContextualVariable_Scope<BuildFlags, BuildFlags>);
    ContextualVariable_Scope::<BuildFlags, BuildFlags>::base_ctor_39_fa9cd(build_flags_scope);
    let _build_flags_scope = rt::guard(build_flags_scope);
    let grammar: *mut TorqueGrammar = AnnotationGrammar();
    let mut result = rt::room!(__Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>);
    rt::ok!(Grammar::Parse_Symbol_ptr(
        &raw mut result,
        grammar as *mut Grammar,
        &raw mut (*grammar).type_,
        input,
        *ContextualVariable::<CurrentSourcePosition, SourcePosition>::base_Get_1eb56()
    ));
    let _result = rt::guard(&raw mut result);
    if !__optional_storage_base_ParseResult::__Cr_has_value_const_c7ad7(&raw const result.base.base.base.base.base) {
        {
            torque_ReportError_i8_array_ref_string_ref_95_63f03::<38>(
                c"cannot parse Torque type expression: ".as_ptr() as *const [i8; 38],
                input,
            );
            return rt::nothing();
        };
    }
    *ParseResult::Cast_TypeExpression_ptr(
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::__Cr_op_deref_6c06b(&raw mut result),
    )
}

pub unsafe fn ParseTorqueExpression(input: *const basic_string<i8>) -> *mut Expression {
    rt::local!(build_flags_scope, ContextualVariable_Scope<BuildFlags, BuildFlags>);
    ContextualVariable_Scope::<BuildFlags, BuildFlags>::base_ctor_39_fa9cd(build_flags_scope);
    let _build_flags_scope = rt::guard(build_flags_scope);
    let grammar: *mut TorqueGrammar = AnnotationGrammar();
    let mut result = rt::room!(__Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>);
    rt::ok!(Grammar::Parse_Symbol_ptr(
        &raw mut result,
        grammar as *mut Grammar,
        (*grammar).expression,
        input,
        *ContextualVariable::<CurrentSourcePosition, SourcePosition>::base_Get_1eb56()
    ));
    let _result = rt::guard(&raw mut result);
    if !__optional_storage_base_ParseResult::__Cr_has_value_const_c7ad7(&raw const result.base.base.base.base.base) {
        {
            torque_ReportError_i8_array_ref_string_ref_95_63f03::<33>(
                c"cannot parse Torque expression: ".as_ptr() as *const [i8; 33],
                input,
            );
            return rt::nothing();
        };
    }
    *ParseResult::Cast_Expression_ptr(
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::__Cr_op_deref_6c06b(&raw mut result),
    )
}
