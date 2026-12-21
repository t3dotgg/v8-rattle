// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/torque-parser.cc

use crate::include::v8_maybe::NewWithZone;
use crate::lib::map;
use crate::lib::ctype::{isalnum, isalpha, isdigit, isspace, isxdigit};
use crate::lib::functional::less;
use crate::lib::hash_table::{HashNodeBoolString, __hash_iterator};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, back_inserter};
use crate::lib::map::{MapAnnotationParameter, __map_const_iterator};
use crate::lib::memory::{ConstructAtJsonObject, allocator};
use crate::lib::optional::{
    NULLOPT, OptionalAnnotationParameter, OptionalImplicitParameters, OptionalParseResult, OptionalStringBasicString,
    OptionalTypeExpression, __optional_destruct_base, __optional_storage_base, optional_2, optional_3,
};
use crate::lib::set::SetStringString;
use crate::lib::split_buffer::__split_buffer;
use crate::lib::stdexcept::{invalid_argument, out_of_range};
use crate::lib::string::{add_str_copy, add_string_copy, add_string_string, add_string_string_copy, eq_str, string};
use crate::lib::tree::{
    TreeConstIteratorStringAnnotationParameter, __tree_node, eq_tree_const_iterator, ne_tree_const_iterator,
};
use crate::lib::unordered_map::{UnorderedMapBoolString, __hash_map_iterator, eq};
use crate::lib::utility::pair;
use crate::lib::vector::{GenericParameters, LabelAndTypesVector, NameVector, VectorDeclaration, vector};
use crate::src::base::contextual::{ContextualVariable, ContextualVariableScope};
use crate::src::base::flags::{AbstractTypeFlags, ClassFlags, StructFlags, bitand_4, bitor};
use crate::src::base::logging::unreachable;
use crate::src::numbers::integer_literal::IntegerLiteral;
use crate::src::torque::ast::{
    AbstractTypeDeclaration, Annotation, AnnotationParameter, AssertKind, AssertStatement, AssignmentExpression, Ast,
    BasicTypeExpression, BitFieldDeclaration, BitFieldStructDeclaration, BlockStatement, BreakStatement,
    CallExpression, CallMethodExpression, CallableDeclaration, ClassBody, ClassFieldExpression, ClassFieldIndexInfo,
    ConditionalAnnotation, ConditionalAnnotationType, ConditionalExpression, ConstDeclaration, ContinueStatement,
    CppIncludeDeclaration, CurrentAst, DebugStatementKind, Declaration, EnumDescription, EnumDescriptionEntry,
    Expression, ExpressionStatement, ExternConstDeclaration, ForLoopStatement, FunctionTypeExpression,
    GenericCallableDeclaration, GenericParameter, GenericTypeDeclaration, HandlerKind, Identifier,
    IdentifierExpression, IfStatement, ImplicitKind, ImplicitParameters, IncludeSelector, IncrementDecrementExpression,
    IncrementDecrementOperator, InstanceTypeConstraints, IntrinsicCallExpression, IntrinsicDeclaration, LabelAndTypes,
    NameAndExpression, NameAndTypeExpression, NamespaceDeclaration, NewExpression, ParameterList, ReturnStatement,
    Statement, StructDeclaration, StructExpression, StructFieldExpression, TryHandler, TryLabelExpression,
    TypeDeclaration, TypeExpression, TypeswitchCase, VarDeclarationStatement, make_node, make_node_2, make_node_3,
    make_node_assume_type_impossible_expression, make_node_basic_type_expression, make_node_block_statement,
    make_node_class_declaration, make_node_const_declaration, make_node_debug_statement,
    make_node_dereference_expression, make_node_element_access_expression_expression,
    make_node_expression_statement_expression, make_node_expression_statement_ptr, make_node_extern_const_declaration,
    make_node_external_builtin_declaration, make_node_external_macro_declaration,
    make_node_external_runtime_declaration, make_node_field_access_expression,
    make_node_floating_point_literal_expression, make_node_goto_statement, make_node_identifier,
    make_node_identifier_expression_identifier, make_node_identifier_expression_string, make_node_identifier_str,
    make_node_identifier_string, make_node_integer_literal_expression, make_node_logical_and_expression,
    make_node_logical_or_expression, make_node_ptr, make_node_ptr_2, make_node_ptr_3, make_node_ptr_vector,
    make_node_return_statement_expression, make_node_return_statement_expression_optional,
    make_node_return_statement_intrinsic_call_expression, make_node_specialization_declaration,
    make_node_spread_expression, make_node_statement_expression_block_statement,
    make_node_statement_expression_statement, make_node_string_literal_expression, make_node_tail_call_statement,
    make_node_torque_builtin_declaration, make_node_torque_macro_declaration,
    make_node_try_label_expression_expression, make_node_try_label_expression_statement_expression,
    make_node_type_alias_declaration, make_node_union_type_expression_basic_type_expression,
    make_node_union_type_expression_type_expression_basic_type_expression,
    make_node_union_type_expression_type_expression_type_expression, make_node_vector, make_node_vector_2,
    make_node_while_statement,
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
    ANNOTATION_USE_PARENT_TYPE_CHECKER, AbstractTypeFlag, CONSTEXPR_TYPE_PREFIX, CONST_REFERENCE_TYPE_STRING,
    ClassFlag, FieldSynchronization, MUTABLE_REFERENCE_TYPE_STRING, StructFlag, TORQUE_INTERNAL_NAMESPACE_STRING,
    get_constexpr_name,
};
use crate::src::torque::copies::lib::algorithm::copy_if_class_field_expression;
use crate::src::torque::declarations::{CATCH_LABEL_NAME, NEXT_CASE_LABEL_NAME};
use crate::src::torque::earley_parser::{
    Construct, Grammar, Id, Id_2, ParseResult, ParseResultHolder, ParseResultHolder_2, ParseResultIterator, Rule,
    Symbol, TryOrDefault, TypeId, as_singleton_vector_make_bit_field_struct_declaration,
    as_singleton_vector_make_cpp_include_declaration, as_singleton_vector_make_extern_const_declaration,
    as_singleton_vector_make_external_runtime, as_singleton_vector_make_intrinsic_declaration,
    as_singleton_vector_make_namespace_declaration, as_singleton_vector_make_struct_declaration, default_action_plain,
};
use crate::src::torque::global_context::TargetArchitecture;
use crate::src::torque::source_positions::{CurrentSourcePosition, SourceFileMap, SourceId, SourcePosition};
use crate::src::torque::utils::{
    MessageBuilder, error, error_with_4_args, error_with_arg, is_lower_camel_case, is_snake_case, is_upper_camel_case,
    is_valid_namespace_const_name, is_valid_type_name, lint, lint_2, lint_3, lint_string, report_error_4,
    report_error_i8, report_error_with_arg, string_literal_unquote,
};
use crate::third_party::libc__::src::src::string::{stod, stoi, stoull, to_string_usize};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionWithSource {
    pub expression: Ptr<Expression>,
    pub source: string,
}

impl ExpressionWithSource {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { expression: other.expression, source: string::new_move(other.source.p()) }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.source.destroy(); }
}

rt::forward!(ExpressionWithSource as NewWithZone<Ptr<ExpressionWithSource>, false, (), (), (), false>: new(other: Ptr<ExpressionWithSource>) -> Self = Self::new_move);

impl rt::Destroy for ExpressionWithSource {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExpressionWithSource) { ExpressionWithSource::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnumEntry {
    pub name: Ptr<Identifier>,
    pub type_: optional_2<Ptr<TypeExpression>>,
    pub alias_entry: OptionalStringBasicString,
}

impl EnumEntry {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().name = other.name;
        self.m().type_ = other.type_;
        self.alias_entry.construct_move_optional_move(other.alias_entry.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.alias_entry.destroy(); }
}

impl rt::Destroy for EnumEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut EnumEntry) { EnumEntry::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuildFlags {
    pub build_flags: UnorderedMapBoolString,
}

impl BuildFlags {
    #[inline]
    pub unsafe fn destroy(&self) { self.build_flags.destroy_3(); }

    #[inline]
    pub unsafe fn construct(&self) {
        self.m().build_flags = UnorderedMapBoolString::new();

        *self
            .build_flags
            .index_move(Ptr::to(
                &mut rt::scoped(string::with_value(c"V8_EXTERNAL_CODE_SPACE".p(), rt::zeroed!(allocator<i8>))).0,
            ))
            .m() = true;
        *self
            .build_flags
            .index_move(Ptr::to(
                &mut rt::scoped(string::with_value(c"TAGGED_SIZE_8_BYTES".p(), rt::zeroed!(allocator<i8>))).0,
            ))
            .m() = TargetArchitecture::tagged_size() == 8;
        *self
            .build_flags
            .index_move(Ptr::to(
                &mut rt::scoped(string::with_value(c"V8_ENABLE_UNDEFINED_DOUBLE".p(), rt::zeroed!(allocator<i8>))).0,
            ))
            .m() = true;
        *self
            .build_flags
            .index_move(Ptr::to(
                &mut rt::scoped(string::with_value(
                    c"V8_ENABLE_EXPERIMENTAL_TSA_BUILTINS".p(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            ))
            .m() = false;
        *self
            .build_flags
            .index_move(Ptr::to(
                &mut rt::scoped(string::with_value(
                    c"V8_ENABLE_EXPERIMENTAL_TSA_BUILTINS_WITHOUT_TQ_TO_TSA".p(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            ))
            .m() = false;
        *self
            .build_flags
            .index_move(Ptr::to(
                &mut rt::scoped(string::with_value(c"V8_INTL_SUPPORT".p(), rt::zeroed!(allocator<i8>))).0,
            ))
            .m() = true;
        *self
            .build_flags
            .index_move(Ptr::to(
                &mut rt::scoped(string::with_value(c"V8_ENABLE_SWISS_NAME_DICTIONARY".p(), rt::zeroed!(allocator<i8>)))
                    .0,
            ))
            .m() = false;
        *self
            .build_flags
            .index_move(Ptr::to(
                &mut rt::scoped(string::with_value(
                    c"V8_ENABLE_DESCRIPTOR_ARRAY_LOOKUP_TABLE".p(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            ))
            .m() = false;
        *self
            .build_flags
            .index_move(Ptr::to(
                &mut rt::scoped(string::with_value(
                    c"V8_ENABLE_JAVASCRIPT_PROMISE_HOOKS".p(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            ))
            .m() = false;
        *self
            .build_flags
            .index_move(Ptr::to(
                &mut rt::scoped(string::with_value(
                    c"V8_ENABLE_CONTINUATION_PRESERVED_EMBEDDER_DATA".p(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            ))
            .m() = true;
        *self
            .build_flags
            .index_move(Ptr::to(
                &mut rt::scoped(string::with_value(c"TRUE_FOR_TESTING".p(), rt::zeroed!(allocator<i8>))).0,
            ))
            .m() = true;
        *self
            .build_flags
            .index_move(Ptr::to(
                &mut rt::scoped(string::with_value(c"FALSE_FOR_TESTING".p(), rt::zeroed!(allocator<i8>))).0,
            ))
            .m() = false;
        *self
            .build_flags
            .index_move(Ptr::to(
                &mut rt::scoped(string::with_value(
                    c"V8_SCRIPTORMODULE_LEGACY_LIFETIME".p(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            ))
            .m() = false;
        *self
            .build_flags
            .index_move(Ptr::to(
                &mut rt::scoped(string::with_value(c"V8_ENABLE_WEBASSEMBLY".p(), rt::zeroed!(allocator<i8>))).0,
            ))
            .m() = true;
        *self
            .build_flags
            .index_move(Ptr::to(
                &mut rt::scoped(string::with_value(c"WASM_CODE_POINTER_NEEDS_PADDING".p(), rt::zeroed!(allocator<i8>)))
                    .0,
            ))
            .m() = TargetArchitecture::tagged_size() == 8;
        *self
            .build_flags
            .index_move(Ptr::to(
                &mut rt::scoped(string::with_value(c"V8_ENABLE_SANDBOX".p(), rt::zeroed!(allocator<i8>))).0,
            ))
            .m() = true;
        *self
            .build_flags
            .index_move(Ptr::to(&mut rt::scoped(string::with_value(c"DEBUG".p(), rt::zeroed!(allocator<i8>))).0))
            .m() = false;
        *self
            .build_flags
            .index_move(Ptr::to(
                &mut rt::scoped(string::with_value(c"V8_ENABLE_DRUMBRAKE".p(), rt::zeroed!(allocator<i8>))).0,
            ))
            .m() = false;
        *self
            .build_flags
            .index_move(Ptr::to(
                &mut rt::scoped(string::with_value(
                    c"V8_ENABLE_SEEDED_ARRAY_INDEX_HASH".p(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            ))
            .m() = false;
        *self
            .build_flags
            .index_move(Ptr::to(&mut rt::scoped(string::with_value(c"V8_IS_TSAN".p(), rt::zeroed!(allocator<i8>))).0))
            .m() = false;
    }

    #[inline]
    pub unsafe fn get_flag(name: Ptr<string>, mut production: Ptr<i8>) -> bool {
        let it: __hash_map_iterator<__hash_iterator<Ptr<HashNodeBoolString>>> =
            ContextualVariable::<Self, Self>::get().build_flags.find_mut_string(name);
        if eq(it, ContextualVariable::<Self, Self>::get().build_flags.end_mut()) {
            {
                report_error_i8::<Ptr<Ptr<i8>>, Ptr<string>, 22, _, 3, _, 43>(
                    Ptr::new(rt::literal(b"Unknown flag used in \0")),
                    production.p(),
                    Ptr::new(rt::literal(b": \0")),
                    name,
                    Ptr::new(rt::literal(b". Please add it to the list in BuildFlags.\0")),
                );
                return rt::nothing();
            };
        }
        it.arrow().second
    }
}

impl rt::Destroy for BuildFlags {
    #[inline(always)]
    unsafe fn destroy(this: *mut BuildFlags) { BuildFlags::destroy(&*this) }
}

pub static PARSE_RESULT_HOLDER_ID: rt::Const<TypeId> = rt::Const::new(TypeId::StdString);

rt::forward!(ParseResultHolder<string> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID);

pub static PARSE_RESULT_HOLDER_ID_2: rt::Const<TypeId> = rt::Const::new(TypeId::Bool);

rt::forward!(ParseResultHolder_2<bool> as Id_2: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_2);

pub static PARSE_RESULT_HOLDER_ID_3: rt::Const<TypeId> = rt::Const::new(TypeId::Int32);

rt::forward!(ParseResultHolder_2<i32> as Id_2: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_3);

pub static PARSE_RESULT_HOLDER_ID_4: rt::Const<TypeId> = rt::Const::new(TypeId::OptionalInt32);

rt::forward!(ParseResultHolder_2<optional_2<i32>> as Id_2: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_4);

pub static PARSE_RESULT_HOLDER_ID_5: rt::Const<TypeId> = rt::Const::new(TypeId::Double);

rt::forward!(ParseResultHolder<f64> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_5);

pub static PARSE_RESULT_HOLDER_ID_6: rt::Const<TypeId> = rt::Const::new(TypeId::IntegerLiteral);

rt::forward!(ParseResultHolder<IntegerLiteral> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_6);

pub static PARSE_RESULT_HOLDER_ID_7: rt::Const<TypeId> = rt::Const::new(TypeId::StdVectorOfString);

rt::forward!(ParseResultHolder<vector<string, allocator<string>>> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_7);

pub static PARSE_RESULT_HOLDER_ID_8: rt::Const<TypeId> = rt::Const::new(TypeId::DeclarationPtr);

rt::forward!(ParseResultHolder<Ptr<Declaration>> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_8);

pub static PARSE_RESULT_HOLDER_ID_9: rt::Const<TypeId> = rt::Const::new(TypeId::TypeExpressionPtr);

rt::forward!(ParseResultHolder<Ptr<TypeExpression>> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_9);

pub static PARSE_RESULT_HOLDER_ID_10: rt::Const<TypeId> = rt::Const::new(TypeId::OptionalTypeExpressionPtr);

rt::forward!(ParseResultHolder<optional_2<Ptr<TypeExpression>>> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_10);

pub static PARSE_RESULT_HOLDER_ID_11: rt::Const<TypeId> = rt::Const::new(TypeId::TryHandlerPtr);

rt::forward!(ParseResultHolder<Ptr<TryHandler>> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_11);

pub static PARSE_RESULT_HOLDER_ID_12: rt::Const<TypeId> = rt::Const::new(TypeId::ExpressionPtr);

rt::forward!(ParseResultHolder<Ptr<Expression>> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_12);

pub static PARSE_RESULT_HOLDER_ID_13: rt::Const<TypeId> = rt::Const::new(TypeId::IdentifierPtr);

rt::forward!(ParseResultHolder<Ptr<Identifier>> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_13);

pub static PARSE_RESULT_HOLDER_ID_14: rt::Const<TypeId> = rt::Const::new(TypeId::OptionalIdentifierPtr);

rt::forward!(ParseResultHolder<optional_2<Ptr<Identifier>>> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_14);

pub static PARSE_RESULT_HOLDER_ID_15: rt::Const<TypeId> = rt::Const::new(TypeId::StatementPtr);

rt::forward!(ParseResultHolder<Ptr<Statement>> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_15);

pub static PARSE_RESULT_HOLDER_ID_16: rt::Const<TypeId> = rt::Const::new(TypeId::NameAndTypeExpression);

rt::forward!(ParseResultHolder<NameAndTypeExpression> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_16);

pub static PARSE_RESULT_HOLDER_ID_17: rt::Const<TypeId> = rt::Const::new(TypeId::EnumEntry);

rt::forward!(ParseResultHolder<EnumEntry> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_17);

pub static PARSE_RESULT_HOLDER_ID_18: rt::Const<TypeId> = rt::Const::new(TypeId::StdVectorOfEnumEntry);

rt::forward!(ParseResultHolder<vector<EnumEntry, allocator<EnumEntry>>> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_18);

pub static PARSE_RESULT_HOLDER_ID_19: rt::Const<TypeId> = rt::Const::new(TypeId::NameAndExpression);

rt::forward!(ParseResultHolder<NameAndExpression> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_19);

pub static PARSE_RESULT_HOLDER_ID_20: rt::Const<TypeId> = rt::Const::new(TypeId::Annotation);

rt::forward!(ParseResultHolder<Annotation> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_20);

pub static PARSE_RESULT_HOLDER_ID_21: rt::Const<TypeId> = rt::Const::new(TypeId::VectorOfAnnotation);

rt::forward!(ParseResultHolder<vector<Annotation, allocator<Annotation>>> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_21);

pub static PARSE_RESULT_HOLDER_ID_22: rt::Const<TypeId> = rt::Const::new(TypeId::AnnotationParameter);

rt::forward!(ParseResultHolder<AnnotationParameter> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_22);

pub static PARSE_RESULT_HOLDER_ID_23: rt::Const<TypeId> = rt::Const::new(TypeId::OptionalAnnotationParameter);

rt::forward!(ParseResultHolder<OptionalAnnotationParameter> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_23);

pub static PARSE_RESULT_HOLDER_ID_24: rt::Const<TypeId> = rt::Const::new(TypeId::ClassFieldExpression);

rt::forward!(ParseResultHolder<ClassFieldExpression> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_24);

pub static PARSE_RESULT_HOLDER_ID_25: rt::Const<TypeId> = rt::Const::new(TypeId::StructFieldExpression);

rt::forward!(ParseResultHolder<StructFieldExpression> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_25);

pub static PARSE_RESULT_HOLDER_ID_26: rt::Const<TypeId> = rt::Const::new(TypeId::BitFieldDeclaration);

rt::forward!(ParseResultHolder<BitFieldDeclaration> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_26);

pub static PARSE_RESULT_HOLDER_ID_27: rt::Const<TypeId> = rt::Const::new(TypeId::StdVectorOfNameAndTypeExpression);

rt::forward!(ParseResultHolder<vector<NameAndTypeExpression, allocator<NameAndTypeExpression>>> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_27);

pub static PARSE_RESULT_HOLDER_ID_28: rt::Const<TypeId> = rt::Const::new(TypeId::ImplicitParameters);

rt::forward!(ParseResultHolder<ImplicitParameters> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_28);

pub static PARSE_RESULT_HOLDER_ID_29: rt::Const<TypeId> = rt::Const::new(TypeId::OptionalImplicitParameters);

rt::forward!(ParseResultHolder<OptionalImplicitParameters> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_29);

pub static PARSE_RESULT_HOLDER_ID_30: rt::Const<TypeId> = rt::Const::new(TypeId::StdVectorOfNameAndExpression);

rt::forward!(ParseResultHolder<vector<NameAndExpression, allocator<NameAndExpression>>> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_30);

pub static PARSE_RESULT_HOLDER_ID_31: rt::Const<TypeId> = rt::Const::new(TypeId::StdVectorOfClassFieldExpression);

rt::forward!(ParseResultHolder<vector<ClassFieldExpression, allocator<ClassFieldExpression>>> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_31);

pub static PARSE_RESULT_HOLDER_ID_32: rt::Const<TypeId> = rt::Const::new(TypeId::StdVectorOfStructFieldExpression);

rt::forward!(ParseResultHolder<vector<StructFieldExpression, allocator<StructFieldExpression>>> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_32);

pub static PARSE_RESULT_HOLDER_ID_33: rt::Const<TypeId> = rt::Const::new(TypeId::StdVectorOfBitFieldDeclaration);

rt::forward!(ParseResultHolder<vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_33);

pub static PARSE_RESULT_HOLDER_ID_34: rt::Const<TypeId> = rt::Const::new(TypeId::IncrementDecrementOperator);

rt::forward!(ParseResultHolder_2<IncrementDecrementOperator> as Id_2: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_34);

pub static PARSE_RESULT_HOLDER_ID_35: rt::Const<TypeId> = rt::Const::new(TypeId::OptionalStdString);

rt::forward!(ParseResultHolder<OptionalStringBasicString> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_35);

pub static PARSE_RESULT_HOLDER_ID_36: rt::Const<TypeId> = rt::Const::new(TypeId::StdVectorOfStatementPtr);

rt::forward!(ParseResultHolder<vector<Ptr<Statement>, allocator<Ptr<Statement>>>> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_36);

pub static PARSE_RESULT_HOLDER_ID_37: rt::Const<TypeId> = rt::Const::new(TypeId::StdVectorOfDeclarationPtr);

rt::forward!(ParseResultHolder<vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_37);

pub static PARSE_RESULT_HOLDER_ID_38: rt::Const<TypeId> = rt::Const::new(TypeId::StdVectorOfStdVectorOfDeclarationPtr);

rt::forward!(ParseResultHolder<VectorDeclaration> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_38);

pub static PARSE_RESULT_HOLDER_ID_39: rt::Const<TypeId> = rt::Const::new(TypeId::StdVectorOfExpressionPtr);

rt::forward!(ParseResultHolder<vector<Ptr<Expression>, allocator<Ptr<Expression>>>> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_39);

pub static PARSE_RESULT_HOLDER_ID_40: rt::Const<TypeId> = rt::Const::new(TypeId::ExpressionWithSource);

rt::forward!(ParseResultHolder<ExpressionWithSource> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_40);

pub static PARSE_RESULT_HOLDER_ID_41: rt::Const<TypeId> = rt::Const::new(TypeId::ParameterList);

rt::forward!(ParseResultHolder<ParameterList> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_41);

pub static PARSE_RESULT_HOLDER_ID_42: rt::Const<TypeId> = rt::Const::new(TypeId::TypeList);

rt::forward!(ParseResultHolder<vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_42);

pub static PARSE_RESULT_HOLDER_ID_43: rt::Const<TypeId> = rt::Const::new(TypeId::OptionalTypeList);

pub static PARSE_RESULT_HOLDER_ID_44: rt::Const<TypeId> = rt::Const::new(TypeId::LabelAndTypes);

rt::forward!(ParseResultHolder<LabelAndTypes> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_44);

pub static PARSE_RESULT_HOLDER_ID_45: rt::Const<TypeId> = rt::Const::new(TypeId::StdVectorOfLabelAndTypes);

rt::forward!(ParseResultHolder<LabelAndTypesVector> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_45);

pub static PARSE_RESULT_HOLDER_ID_46: rt::Const<TypeId> = rt::Const::new(TypeId::StdVectorOfTryHandlerPtr);

rt::forward!(ParseResultHolder<vector<Ptr<TryHandler>, allocator<Ptr<TryHandler>>>> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_46);

pub static PARSE_RESULT_HOLDER_ID_47: rt::Const<TypeId> = rt::Const::new(TypeId::OptionalStatementPtr);

rt::forward!(ParseResultHolder<optional_2<Ptr<Statement>>> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_47);

pub static PARSE_RESULT_HOLDER_ID_48: rt::Const<TypeId> = rt::Const::new(TypeId::OptionalExpressionPtr);

rt::forward!(ParseResultHolder<optional_2<Ptr<Expression>>> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_48);

pub static PARSE_RESULT_HOLDER_ID_49: rt::Const<TypeId> = rt::Const::new(TypeId::TypeswitchCase);

rt::forward!(ParseResultHolder<TypeswitchCase> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_49);

pub static PARSE_RESULT_HOLDER_ID_50: rt::Const<TypeId> = rt::Const::new(TypeId::StdVectorOfTypeswitchCase);

rt::forward!(ParseResultHolder<vector<TypeswitchCase, allocator<TypeswitchCase>>> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_50);

pub static PARSE_RESULT_HOLDER_ID_51: rt::Const<TypeId> = rt::Const::new(TypeId::StdVectorOfIdentifierPtr);

pub static PARSE_RESULT_HOLDER_ID_52: rt::Const<TypeId> = rt::Const::new(TypeId::OptionalClassBody);

rt::forward!(ParseResultHolder<optional_2<Ptr<ClassBody>>> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_52);

pub static PARSE_RESULT_HOLDER_ID_53: rt::Const<TypeId> = rt::Const::new(TypeId::GenericParameter);

rt::forward!(ParseResultHolder<GenericParameter> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_53);

pub static PARSE_RESULT_HOLDER_ID_54: rt::Const<TypeId> = rt::Const::new(TypeId::GenericParameters);

rt::forward!(ParseResultHolder<GenericParameters> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_54);

pub unsafe fn add_global_declarations(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let mut declarations = rt::room!(vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>);
    child_results.next_as_2(declarations.p());
    let _declarations = rt::guard(declarations.p());
    for declaration in rt::values(declarations.begin_mut().__i, declarations.end_mut().__i) {
        ContextualVariable::<CurrentAst, Ast>::get().declarations().push_back_copy_4(declaration);
    }
    *ret.m() = OptionalParseResult::from_nullopt_t(NULLOPT);
}

pub unsafe fn add_global_declarations_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    add_global_declarations(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn naming_convention_error_string(
    type_: Ptr<string>,
    name: Ptr<string>,
    convention: Ptr<string>,
    pos: SourcePosition,
) {
    {
        rt::temp!(t, MessageBuilder);
        ({
            lint_string(
                t.p(),
                type_,
                Ptr::new(rt::literal(b" \"\0")),
                name,
                Ptr::new(rt::literal(b"\" does not follow \"\0")),
                convention,
                Ptr::new(rt::literal(b"\" naming convention.\0")),
            );
            t.live()
        })
        .position(pos);
    }
}

pub unsafe fn naming_convention_error(type_: Ptr<string>, name: Ptr<Identifier>, convention: Ptr<string>) {
    naming_convention_error_string(type_, name.value.p(), convention, name.pos);
}

pub unsafe fn lint_generic_parameters(parameters: Ptr<GenericParameters>) {
    for parameter in rt::values(parameters.begin().__i, parameters.end().__i) {
        if !is_upper_camel_case(parameter.name.value.to_basic_string_view()) {
            naming_convention_error(
                Ptr::to(&mut rt::scoped(string::with_value(c"Generic parameter".p(), rt::zeroed!(allocator<i8>))).0),
                parameter.name,
                Ptr::to(&mut rt::scoped(string::with_value(c"UpperCamelCase".p(), rt::zeroed!(allocator<i8>))).0),
            );
        }
    }
}

pub unsafe fn concat_list(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let mut list_of_lists = rt::room!(VectorDeclaration);
    child_results.next_as_2(list_of_lists.p());
    let _list_of_lists = rt::guard(list_of_lists.p());
    rt::scoped!(
        vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>,
        result = vector::<Ptr<Declaration>, allocator<Ptr<Declaration>>>::new()
    );
    for list in rt::each(list_of_lists.begin_mut().__i, list_of_lists.end_mut().__i) {
        result.insert_copy_with_last_declaration(
            __wrap_iter::from_ptr(result.end_mut()),
            list.begin_mut(),
            list.end_mut(),
        );
    }
    *ret.m() = {
        OptionalParseResult::from_value(Ptr::to(
            &mut rt::scoped(ParseResult::new_2(Ptr::to(&mut rt::scoped(vector::new_move(result.p())).0))).0,
        ))
    };
}

pub unsafe fn concat_list_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    concat_list(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn check_not_deferred_statement(statement: Ptr<Statement>) {
    rt::local!(source_position, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
    source_position.construct(statement.pos.p());
    let _source_position = rt::guard(source_position);
    let block: Ptr<BlockStatement> = BlockStatement::dynamic_cast(statement.cast());
    if !block.is_null() {
        if block.deferred {
            {
                rt::temp!(t, MessageBuilder);
                lint_2::<72>(
                    t.p(),
                    Ptr::new(rt::literal(b"cannot use deferred with a statement block here, it will have no effect\0")),
                );
                t.live();
            }
        }
    }
}

pub unsafe fn add_constexpr(type_: Ptr<TypeExpression>) -> Ptr<TypeExpression> {
    let basic: Ptr<BasicTypeExpression> = BasicTypeExpression::dynamic_cast(type_.cast());
    if basic.is_null() {
        {
            rt::temp!(t, MessageBuilder);
            {
                ({
                    error_with_arg::<Ptr<[i8; 28]>, [i8; 28]>(
                        t.p(),
                        Ptr::new(rt::literal(b"Unsupported extends clause.\0")),
                    );
                    t.live()
                })
                .throw();
                return rt::nothing();
            }
        }
    }
    {
        rt::temp!(t, vector<string, allocator<string>>);
        rt::temp!(t_2, string);
        rt::temp!(t_3, vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>);
        make_node_identifier::<BasicTypeExpression>(
            {
                *t.p().m() = vector::new_copy_3(basic.namespace_qualification.p());
                t.live()
            },
            make_node_identifier_string({
                add_str_copy(t_2.p(), *CONSTEXPR_TYPE_PREFIX.p(), basic.name.value.p());
                t_2.live()
            }),
            {
                *t_3.p().m() = vector::new_copy_2(basic.generic_arguments.p());
                t_3.live()
            },
        )
        .cast()
    }
}

pub unsafe fn make_call_identifier_expression(
    callee: Ptr<IdentifierExpression>,
    target: optional_2<Ptr<Expression>>,
    arguments: Ptr<vector<Ptr<Expression>, allocator<Ptr<Expression>>>>,
    otherwise: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> Ptr<Expression> {
    rt::scoped!(NameVector, labels = NameVector::new());
    // All IdentifierExpressions are treated as label names and can be directly
    // used as labels identifiers. All other statements in a call's otherwise
    // must create intermediate Labels for the otherwise's statement code.
    let mut label_id_count: usize = 0;
    rt::scoped!(
        vector<Ptr<TryHandler>, allocator<Ptr<TryHandler>>>,
        temp_labels = vector::<Ptr<TryHandler>, allocator<Ptr<TryHandler>>>::new()
    );
    for statement in rt::values(otherwise.begin().__i, otherwise.end().__i) {
        let e: Ptr<ExpressionStatement> = ExpressionStatement::dynamic_cast(statement.cast());
        if !e.is_null() {
            let id: Ptr<IdentifierExpression> = IdentifierExpression::dynamic_cast(e.expression.cast());
            if !id.is_null() {
                if !id.generic_arguments.empty() {
                    {
                        report_error_with_arg::<Ptr<[i8; 50]>, [i8; 50]>(Ptr::new(rt::literal(
                            b"An otherwise label cannot have generic parameters\0",
                        )));
                        return rt::nothing();
                    };
                }
                labels.push_back_copy_4(id.name);
                continue;
            }
        }
        let mut label_name = rt::room!(string);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            add_string_string(
                label_name.p(),
                {
                    *t.p().m() = string::with_value(c"__label".p(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                {
                    to_string_usize(t_2.p().raw(), label_id_count);
                    t_2.live()
                },
            );
        }
        let _label_name = rt::guard(label_name.p());
        label_id_count = label_id_count.wrapping_add(1);
        let label_id: Ptr<Identifier> =
            make_node_identifier_string(Ptr::to(&mut rt::scoped(string::new_copy(label_name.p())).0));
        label_id.m().pos = SourcePosition::invalid();
        labels.push_back_copy_4(label_id);
        let handler: Ptr<TryHandler> = {
            rt::temp!(t, ParameterList);
            make_node::<TryHandler, _, _, _, _, Ptr<ParameterList>, _>(
                HandlerKind::Label,
                label_id,
                {
                    ParameterList::empty(t.p());
                    t.live()
                },
                statement,
            )
        };
        temp_labels.push_back_copy_4(handler);
    }
    // Create nested try-label expression for all of the temporary Labels that
    // were created.
    let mut result: Ptr<Expression> = if target.to_bool() {
        make_node::<
            CallMethodExpression,
            _,
            _,
            _,
            _,
            Ptr<vector<Ptr<Expression>, allocator<Ptr<Expression>>>>,
            Ptr<NameVector>,
        >(
            *target.deref_mut(),
            callee,
            Ptr::to(&mut rt::scoped(vector::new_move(arguments)).0),
            Ptr::to(&mut rt::scoped(NameVector::new_move(labels.p())).0),
        )
        .cast()
    } else {
        make_node_ptr_vector::<CallExpression, _, _, _>(
            callee,
            Ptr::to(&mut rt::scoped(vector::new_move(arguments)).0),
            Ptr::to(&mut rt::scoped(NameVector::new_move(labels.p())).0),
        )
        .cast()
    };
    for label in rt::values(temp_labels.begin_mut().__i, temp_labels.end_mut().__i) {
        result = make_node_try_label_expression_expression(result, label).cast();
    }
    result
}

pub unsafe fn make_call_identifier(
    callee: Ptr<Identifier>,
    generic_arguments: Ptr<vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>>,
    arguments: Ptr<vector<Ptr<Expression>, allocator<Ptr<Expression>>>>,
    otherwise: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> Ptr<Expression> {
    rt::ok!(make_call_identifier_expression(
        make_node_vector_2::<IdentifierExpression, _, _>(
            callee,
            Ptr::to(&mut rt::scoped(vector::new_copy_2(generic_arguments)).0)
        ),
        optional_2::from_nullopt_t(NULLOPT),
        Ptr::to(&mut rt::scoped(vector::new_copy_2(arguments)).0),
        otherwise
    ))
}

pub unsafe fn make_call(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let callee: Ptr<Expression> = child_results.next_as::<Ptr<Expression>>();
    let mut args = rt::room!(vector<Ptr<Expression>, allocator<Ptr<Expression>>>);
    child_results.next_as_2(args.p());
    let _args = rt::guard(args.p());
    let mut otherwise = rt::room!(vector<Ptr<Statement>, allocator<Ptr<Statement>>>);
    child_results.next_as_2(otherwise.p());
    let _otherwise = rt::guard(otherwise.p());
    let target: Ptr<IdentifierExpression> = IdentifierExpression::cast(callee.cast());
    *ret.m() = {
        OptionalParseResult::from_value(Ptr::to(
            &mut rt::scoped(ParseResult::new::<Ptr<Expression>>(rt::ok!(make_call_identifier_expression(
                target,
                optional_2::from_nullopt_t(NULLOPT),
                Ptr::to(&mut rt::scoped(vector::new_move(args.p())).0),
                otherwise.p()
            ))))
            .0,
        ))
    };
}

pub unsafe fn make_call_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_call(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_method_call(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let this_arg: Ptr<Expression> = child_results.next_as::<Ptr<Expression>>();
    let callee: Ptr<Identifier> = child_results.next_as::<Ptr<Identifier>>();
    let mut args = rt::room!(vector<Ptr<Expression>, allocator<Ptr<Expression>>>);
    child_results.next_as_2(args.p());
    let _args = rt::guard(args.p());
    let mut otherwise = rt::room!(vector<Ptr<Statement>, allocator<Ptr<Statement>>>);
    child_results.next_as_2(otherwise.p());
    let _otherwise = rt::guard(otherwise.p());
    *ret.m() = {
        OptionalParseResult::from_value(Ptr::to(
            &mut rt::scoped(ParseResult::new::<Ptr<Expression>>(rt::ok!(make_call_identifier_expression(
                make_node_identifier_expression_identifier(callee),
                optional_2::from_value_2(this_arg),
                Ptr::to(&mut rt::scoped(vector::new_move(args.p())).0),
                otherwise.p()
            ))))
            .0,
        ))
    };
}

pub unsafe fn make_method_call_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_method_call(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_new_expression(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let clear_padding: bool = child_results.next_as_3::<bool>();
    let type_: Ptr<TypeExpression> = child_results.next_as::<Ptr<TypeExpression>>();
    let mut initializers = rt::room!(vector<NameAndExpression, allocator<NameAndExpression>>);
    child_results.next_as_2(initializers.p());
    let _initializers = rt::guard(initializers.p());
    let result = make_node_ptr_2::<NewExpression, _, _, _>(
        type_,
        Ptr::to(&mut rt::scoped(vector::new_move(initializers.p())).0),
        clear_padding,
    )
    .cast::<Expression>();
    *ret.m() = { OptionalParseResult::from_value(Ptr::to(&mut rt::scoped(ParseResult::new(result)).0)) };
}

pub unsafe fn make_new_expression_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_new_expression(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_binary_operator(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let left: Ptr<Expression> = child_results.next_as::<Ptr<Expression>>();
    let op: Ptr<Identifier> = child_results.next_as::<Ptr<Identifier>>();
    let right: Ptr<Expression> = child_results.next_as::<Ptr<Expression>>();
    *ret.m() = {
        OptionalParseResult::from_value(Ptr::to(
            &mut rt::scoped(ParseResult::new::<Ptr<Expression>>(rt::ok!(make_call_identifier(
                op,
                Ptr::to(&mut rt::scoped(vector::<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>::new()).0),
                Ptr::to(
                    &mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::from_initializer_list_ptr(
                        initializer_list::of(&[left, right])
                    ))
                    .0
                ),
                Ptr::to(&mut rt::scoped(vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()).0)
            ))))
            .0,
        ))
    };
}

pub unsafe fn make_binary_operator_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_binary_operator(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_intrinsic_call_expression(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let callee: Ptr<Identifier> = child_results.next_as::<Ptr<Identifier>>();
    let mut generic_arguments = rt::room!(vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>);
    child_results.next_as_2(generic_arguments.p());
    let _generic_arguments = rt::guard(generic_arguments.p());
    let mut args = rt::room!(vector<Ptr<Expression>, allocator<Ptr<Expression>>>);
    child_results.next_as_2(args.p());
    let _args = rt::guard(args.p());
    let result = make_node_ptr_vector::<IntrinsicCallExpression, _, _, _>(
        callee,
        Ptr::to(&mut rt::scoped(vector::new_move(generic_arguments.p())).0),
        Ptr::to(&mut rt::scoped(vector::new_move(args.p())).0),
    )
    .cast::<Expression>();
    *ret.m() = { OptionalParseResult::from_value(Ptr::to(&mut rt::scoped(ParseResult::new(result)).0)) };
}

pub unsafe fn make_intrinsic_call_expression_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_intrinsic_call_expression(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_unary_operator(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let op: Ptr<Identifier> = child_results.next_as::<Ptr<Identifier>>();
    let e: Ptr<Expression> = child_results.next_as::<Ptr<Expression>>();
    *ret.m() = {
        OptionalParseResult::from_value(Ptr::to(
            &mut rt::scoped(ParseResult::new::<Ptr<Expression>>(rt::ok!(make_call_identifier(
                op,
                Ptr::to(&mut rt::scoped(vector::<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>::new()).0),
                Ptr::to(
                    &mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::from_initializer_list_ptr(
                        initializer_list::of(&[e])
                    ))
                    .0
                ),
                Ptr::to(&mut rt::scoped(vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()).0)
            ))))
            .0,
        ))
    };
}

pub unsafe fn make_unary_operator_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_unary_operator(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_spread_expression(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let spreadee: Ptr<Expression> = child_results.next_as::<Ptr<Expression>>();
    let result = make_node_spread_expression(spreadee).cast::<Expression>();
    *ret.m() = { OptionalParseResult::from_value(Ptr::to(&mut rt::scoped(ParseResult::new(result)).0)) };
}

pub unsafe fn make_spread_expression_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_spread_expression(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_implicit_parameter_list(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let kind: Ptr<Identifier> = child_results.next_as::<Ptr<Identifier>>();
    let mut parameters = rt::room!(vector<NameAndTypeExpression, allocator<NameAndTypeExpression>>);
    child_results.next_as_2(parameters.p());
    let _parameters = rt::guard(parameters.p());
    *ret.m() = {
        OptionalParseResult::from_value(Ptr::to(
            &mut rt::scoped(ParseResult::new_2(Ptr::to(
                &mut rt::scoped(ImplicitParameters { kind, parameters: vector::new_move(parameters.p()) }).0,
            )))
            .0,
        ))
    };
}

pub unsafe fn make_implicit_parameter_list_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_implicit_parameter_list(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn add_parameter(parameter_list: Ptr<ParameterList>, param: Ptr<NameAndTypeExpression>) {
    if !is_lower_camel_case(param.name.value.to_basic_string_view()) {
        naming_convention_error(
            Ptr::to(&mut rt::scoped(string::with_value(c"Parameter".p(), rt::zeroed!(allocator<i8>))).0),
            param.name,
            Ptr::to(&mut rt::scoped(string::with_value(c"lowerCamelCase".p(), rt::zeroed!(allocator<i8>))).0),
        );
    }
    parameter_list.names.push_back_copy_4(param.name);
    parameter_list.types.push_back_copy_4(param.type_);
}

pub unsafe fn make_parameter_list<const HAS_VARARGS: bool>(
    ret: Ptr<OptionalParseResult>,
    child_results: Ptr<ParseResultIterator>,
) {
    let mut implicit_params = rt::room!(OptionalImplicitParameters);
    child_results.next_as_optional(implicit_params.p());
    let _implicit_params = rt::guard(implicit_params.p());
    rt::scoped!(ParameterList, result = ParameterList::new());
    result.has_varargs = HAS_VARARGS;
    result.implicit_count = 0;
    result.implicit_kind = ImplicitKind::NoImplicit;
    if implicit_params.to_bool() {
        result.implicit_count = implicit_params.arrow_mut_2().parameters.size();
        if eq_str(implicit_params.arrow_mut_2().kind.value.p(), c"implicit".p()) {
            result.implicit_kind = ImplicitKind::Implicit;
        } else {
            // DCHECK_EQ(implicit_params->kind->value, "js-implicit");
            result.implicit_kind = ImplicitKind::JSImplicit;
        }
        result.implicit_kind_pos = implicit_params.arrow_mut_2().kind.pos;
        let range = implicit_params.arrow_mut_2().parameters.p();
        for implicit_param in rt::each(range.begin_mut().__i, range.end_mut().__i) {
            add_parameter(result.p(), implicit_param);
        }
    }
    {
        let mut explicit_types = rt::room!(vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>);
        child_results.next_as_2(explicit_types.p());
        let _explicit_types = rt::guard(explicit_types.p());
        for explicit_type in rt::values(explicit_types.begin_mut().__i, explicit_types.end_mut().__i) {
            result.types.push_back_copy_4(explicit_type);
        }
    }
    *ret.m() = {
        OptionalParseResult::from_value(Ptr::to(
            &mut rt::scoped(ParseResult::new_2(Ptr::to(&mut rt::scoped(ParameterList::new_move(result.p())).0))).0,
        ))
    };
}

pub unsafe fn make_parameter_list_plain_no_has_varargs_no_has_explicit_parameter_names(
    p0: *mut OptionalParseResult,
    p1: *mut ParseResultIterator,
) {
    make_parameter_list::<false>(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_parameter_list_no_has_varargs(
    ret: Ptr<OptionalParseResult>,
    child_results: Ptr<ParseResultIterator>,
) {
    let mut implicit_params = rt::room!(OptionalImplicitParameters);
    child_results.next_as_optional(implicit_params.p());
    let _implicit_params = rt::guard(implicit_params.p());
    rt::scoped!(ParameterList, result = ParameterList::new());
    result.has_varargs = false;
    result.implicit_count = 0;
    result.implicit_kind = ImplicitKind::NoImplicit;
    if implicit_params.to_bool() {
        result.implicit_count = implicit_params.arrow_mut_2().parameters.size();
        if eq_str(implicit_params.arrow_mut_2().kind.value.p(), c"implicit".p()) {
            result.implicit_kind = ImplicitKind::Implicit;
        } else {
            // DCHECK_EQ(implicit_params->kind->value, "js-implicit");
            result.implicit_kind = ImplicitKind::JSImplicit;
        }
        result.implicit_kind_pos = implicit_params.arrow_mut_2().kind.pos;
        let range = implicit_params.arrow_mut_2().parameters.p();
        for implicit_param in rt::each(range.begin_mut().__i, range.end_mut().__i) {
            add_parameter(result.p(), implicit_param);
        }
    }
    {
        let mut explicit_params = rt::room!(vector<NameAndTypeExpression, allocator<NameAndTypeExpression>>);
        child_results.next_as_2(explicit_params.p());
        let _explicit_params = rt::guard(explicit_params.p());
        rt::scoped!(
            string,
            arguments_variable = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>))
        );
        for param in rt::each(explicit_params.begin_mut().__i, explicit_params.end_mut().__i) {
            add_parameter(result.p(), param);
        }
        result.arguments_variable.assign_str_str_2(arguments_variable.p());
    }
    *ret.m() = {
        OptionalParseResult::from_value(Ptr::to(
            &mut rt::scoped(ParseResult::new_2(Ptr::to(&mut rt::scoped(ParameterList::new_move(result.p())).0))).0,
        ))
    };
}

pub unsafe fn make_parameter_list_plain_no_has_varargs_has_explicit_parameter_names(
    p0: *mut OptionalParseResult,
    p1: *mut ParseResultIterator,
) {
    make_parameter_list_no_has_varargs(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_parameter_list_plain_has_varargs_no_has_explicit_parameter_names(
    p0: *mut OptionalParseResult,
    p1: *mut ParseResultIterator,
) {
    make_parameter_list::<true>(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_parameter_list_has_varargs(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let mut implicit_params = rt::room!(OptionalImplicitParameters);
    child_results.next_as_optional(implicit_params.p());
    let _implicit_params = rt::guard(implicit_params.p());
    rt::scoped!(ParameterList, result = ParameterList::new());
    result.has_varargs = true;
    result.implicit_count = 0;
    result.implicit_kind = ImplicitKind::NoImplicit;
    if implicit_params.to_bool() {
        result.implicit_count = implicit_params.arrow_mut_2().parameters.size();
        if eq_str(implicit_params.arrow_mut_2().kind.value.p(), c"implicit".p()) {
            result.implicit_kind = ImplicitKind::Implicit;
        } else {
            // DCHECK_EQ(implicit_params->kind->value, "js-implicit");
            result.implicit_kind = ImplicitKind::JSImplicit;
        }
        result.implicit_kind_pos = implicit_params.arrow_mut_2().kind.pos;
        let range = implicit_params.arrow_mut_2().parameters.p();
        for implicit_param in rt::each(range.begin_mut().__i, range.end_mut().__i) {
            add_parameter(result.p(), implicit_param);
        }
    }
    {
        let mut explicit_params = rt::room!(vector<NameAndTypeExpression, allocator<NameAndTypeExpression>>);
        child_results.next_as_2(explicit_params.p());
        let _explicit_params = rt::guard(explicit_params.p());
        rt::scoped!(
            string,
            arguments_variable = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>))
        );
        {
            rt::temp!(t, string);
            arguments_variable.assign_move({
                child_results.next_as_2::<string>(t.p());
                t.live()
            });
        }
        for param in rt::each(explicit_params.begin_mut().__i, explicit_params.end_mut().__i) {
            add_parameter(result.p(), param);
        }
        result.arguments_variable.assign_str_str_2(arguments_variable.p());
    }
    *ret.m() = {
        OptionalParseResult::from_value(Ptr::to(
            &mut rt::scoped(ParseResult::new_2(Ptr::to(&mut rt::scoped(ParameterList::new_move(result.p())).0))).0,
        ))
    };
}

pub unsafe fn make_parameter_list_plain_has_varargs_has_explicit_parameter_names(
    p0: *mut OptionalParseResult,
    p1: *mut ParseResultIterator,
) {
    make_parameter_list_has_varargs(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_assert_statement(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    rt::scoped!(string, kind_string = string::new_copy(child_results.next_as::<Ptr<Identifier>>().value.p()));
    let mut expr_with_source = rt::room!(ExpressionWithSource);
    child_results.next_as_2(expr_with_source.p());
    let _expr_with_source = rt::guard(expr_with_source.p());
    let mut kind = AssertKind::Dcheck;
    if eq_str(kind_string.p(), c"dcheck".p()) {
        kind = AssertKind::Dcheck;
    } else if eq_str(kind_string.p(), c"check".p()) {
        kind = AssertKind::Check;
    } else if eq_str(kind_string.p(), c"sbxcheck".p()) {
        kind = AssertKind::SbxCheck;
    } else if eq_str(kind_string.p(), c"static_assert".p()) {
        kind = AssertKind::StaticAssert;
    } else {
        unreachable!();
    }
    let result = make_node_ptr_3::<AssertStatement, _, _>(
        kind,
        expr_with_source.expression,
        Ptr::to(&mut rt::scoped(string::new_copy(expr_with_source.source.p())).0),
    )
    .cast::<Statement>();
    *ret.m() = { OptionalParseResult::from_value(Ptr::to(&mut rt::scoped(ParseResult::new(result)).0)) };
}

pub unsafe fn make_assert_statement_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_assert_statement(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_debug_statement(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    rt::scoped!(string, kind = string::new_copy(child_results.next_as::<Ptr<Identifier>>().value.p()));
    rt::dcheck!(eq_str(kind.p(), c"unreachable".p()) || eq_str(kind.p(), c"debug".p()));
    let result = make_node_debug_statement(if eq_str(kind.p(), c"unreachable".p()) {
        DebugStatementKind::Unreachable
    } else {
        DebugStatementKind::Debug
    })
    .cast::<Statement>();
    *ret.m() = { OptionalParseResult::from_value(Ptr::to(&mut rt::scoped(ParseResult::new(result)).0)) };
}

pub unsafe fn make_debug_statement_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_debug_statement(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn deprecated_make_void_type(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    {
        rt::temp!(t, MessageBuilder);
        error_with_arg::<Ptr<[i8; 56]>, [i8; 56]>(
            t.p(),
            Ptr::new(rt::literal(b"Default void return types are deprecated. Add `: void`.\0")),
        );
        t.live();
    }
    let result = make_node_identifier::<BasicTypeExpression>(
        Ptr::to(&mut rt::scoped(vector::<string, allocator<string>>::new()).0),
        make_node_identifier_str(c"void".p()),
        Ptr::to(&mut rt::scoped(vector::<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>::new()).0),
    )
    .cast::<TypeExpression>();
    *ret.m() = { OptionalParseResult::from_value(Ptr::to(&mut rt::scoped(ParseResult::new(result)).0)) };
}

pub unsafe fn deprecated_make_void_type_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    deprecated_make_void_type(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_external_macro(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let enabled: bool = rt::ok!(process_if_annotation_parse_result_iterator(child_results));
    let transitioning: bool = child_results.next_as_3::<bool>();
    let mut operator_name = rt::room!(OptionalStringBasicString);
    child_results.next_as_optional(operator_name.p());
    let _operator_name = rt::guard(operator_name.p());
    let mut external_assembler_name = rt::room!(OptionalStringBasicString);
    child_results.next_as_optional(external_assembler_name.p());
    let _external_assembler_name = rt::guard(external_assembler_name.p());
    let name: Ptr<Identifier> = child_results.next_as::<Ptr<Identifier>>();
    let mut generic_parameters = rt::room!(GenericParameters);
    child_results.next_as_2(generic_parameters.p());
    let _generic_parameters = rt::guard(generic_parameters.p());
    lint_generic_parameters(generic_parameters.p());
    let mut args = rt::room!(ParameterList);
    child_results.next_as_2(args.p());
    let _args = rt::guard(args.p());
    let return_type: Ptr<TypeExpression> = child_results.next_as::<Ptr<TypeExpression>>();
    let mut labels = rt::room!(LabelAndTypesVector);
    child_results.next_as_2(labels.p());
    let _labels = rt::guard(labels.p());
    rt::scoped!(
        vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>,
        result = vector::<Ptr<Declaration>, allocator<Ptr<Declaration>>>::new()
    );
    if enabled {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, OptionalStringBasicString);
            rt::temp!(t_3, ParameterList);
            rt::temp!(t_4, LabelAndTypesVector);
            result.assign_initializer_list_initializer_list(initializer_list::of(&[
                make_node_external_macro_declaration(
                    transitioning,
                    {
                        *t.p().m() = if external_assembler_name.to_bool() {
                            string::new_copy(external_assembler_name.deref_mut())
                        } else {
                            string::with_value(c"CodeStubAssembler".p(), rt::zeroed!(allocator<i8>))
                        };
                        t.live()
                    },
                    name,
                    {
                        t_2.p().construct_copy(operator_name.p());
                        t_2.live()
                    },
                    {
                        *t_3.p().m() = ParameterList::new_copy(args.p());
                        t_3.live()
                    },
                    return_type,
                    {
                        *t_4.p().m() = LabelAndTypesVector::new_move(labels.p());
                        t_4.live()
                    },
                )
                .cast(),
            ]));
        }
    }
    if !generic_parameters.empty() {
        {
            rt::temp!(t, MessageBuilder);
            error_with_arg::<Ptr<[i8; 37]>, [i8; 37]>(
                t.p(),
                Ptr::new(rt::literal(b"External builtins cannot be generic.\0")),
            );
            t.live();
        }
    }
    *ret.m() = {
        OptionalParseResult::from_value(Ptr::to(
            &mut rt::scoped(ParseResult::new_2(Ptr::to(&mut rt::scoped(vector::new_move(result.p())).0))).0,
        ))
    };
}

pub unsafe fn make_external_macro_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_external_macro(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_intrinsic_declaration(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let name: Ptr<Identifier> = child_results.next_as::<Ptr<Identifier>>();
    let mut generic_parameters = rt::room!(GenericParameters);
    child_results.next_as_2(generic_parameters.p());
    let _generic_parameters = rt::guard(generic_parameters.p());
    lint_generic_parameters(generic_parameters.p());
    let mut args = rt::room!(ParameterList);
    child_results.next_as_2(args.p());
    let _args = rt::guard(args.p());
    let return_type: Ptr<TypeExpression> = child_results.next_as::<Ptr<TypeExpression>>();
    let body: optional_2<Ptr<Statement>> = child_results.next_as::<optional_2<Ptr<Statement>>>();
    let declaration: Ptr<CallableDeclaration> = if body.to_bool() {
        make_node_torque_macro_declaration(
            false,
            name,
            Ptr::to(&mut rt::scoped(OptionalStringBasicString::new()).0),
            Ptr::to(&mut rt::scoped(ParameterList::new_copy(args.p())).0),
            return_type,
            Ptr::to(&mut rt::scoped(LabelAndTypesVector::new()).0),
            false,
            false,
            body,
        )
        .cast()
    } else {
        make_node_ptr_2::<IntrinsicDeclaration, _, _, _>(
            name,
            Ptr::to(&mut rt::scoped(ParameterList::new_copy(args.p())).0),
            return_type,
        )
        .cast()
    };
    let mut result = declaration.cast::<Declaration>();
    if !generic_parameters.empty() {
        result = make_node_3::<GenericCallableDeclaration, _, _>(
            Ptr::to(&mut rt::scoped(GenericParameters::new_move(generic_parameters.p())).0),
            declaration,
        )
        .cast();
    }
    *ret.m() = { OptionalParseResult::from_value(Ptr::to(&mut rt::scoped(ParseResult::new(result)).0)) };
}

pub unsafe fn has_annotation(
    child_results: Ptr<ParseResultIterator>,
    mut annotation: Ptr<i8>,
    mut declaration: Ptr<i8>,
) -> bool {
    let mut annotations = rt::room!(vector<Annotation, allocator<Annotation>>);
    child_results.next_as_2(annotations.p());
    let _annotations = rt::guard(annotations.p());
    if !annotations.empty() {
        if annotations.size() > 1 || !eq_str(annotations.index_mut(0).name.value.p(), annotation) {
            {
                rt::temp!(t, MessageBuilder);
                error_with_4_args::<Ptr<[i8; 12]>, _, [i8; 37], _, [i8; 12]>(
                    t.p(),
                    declaration.p(),
                    Ptr::new(rt::literal(b" declarations only support a single \0")),
                    annotation.p(),
                    Ptr::new(rt::literal(b" annotation\0")),
                );
                t.live();
            }
        }
        return true;
    }
    false
}

pub unsafe fn has_export_annotation(child_results: Ptr<ParseResultIterator>, declaration: Ptr<i8>) -> bool {
    has_annotation(child_results, *ANNOTATION_EXPORT.p(), declaration)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnnotationSet {
    pub set: SetStringString,
    pub map: MapAnnotationParameter,
}

impl AnnotationSet {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.map.destroy_2();
        self.set.destroy_4();
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        iter: Ptr<ParseResultIterator>,
        allowed_without_param: Ptr<SetStringString>,
        allowed_with_param: Ptr<SetStringString>,
    ) {
        self.set.construct();

        self.map.construct();

        let mut list = rt::room!(vector<Annotation, allocator<Annotation>>);
        iter.next_as_2(list.p());
        let _list = rt::guard(list.p());
        for a in rt::each(list.begin_mut().__i, list.end_mut().__i) {
            if __optional_storage_base::<AnnotationParameter, __optional_destruct_base<AnnotationParameter>>::has_value(
                &a.param.base,
            ) {
                if eq_tree_const_iterator::<string, __tree_node<string, string>>(
                    allowed_with_param.find_string(a.name.value.p()),
                    allowed_with_param.end(),
                ) {
                    let mut error_message: Ptr<i8> = if eq_tree_const_iterator::<string, __tree_node<string, string>>(
                        allowed_without_param.find_string(a.name.value.p()),
                        allowed_without_param.end(),
                    ) {
                        c" is not allowed here".p()
                    } else {
                        c" cannot have parameter here".p()
                    };
                    {
                        rt::temp!(t, MessageBuilder);
                        ({
                            lint_3::<12, _>(
                                t.p(),
                                Ptr::new(rt::literal(b"Annotation \0")),
                                a.name.value.p(),
                                error_message.p(),
                            );
                            t.live()
                        })
                        .position(a.name.pos);
                    }
                }
                if !self
                    .map
                    .insert_string_pair(Ptr::to(
                        &mut rt::scoped(
                            pair::<string, pair<AnnotationParameter, SourcePosition>>::with_t1_string_basic_string(
                                a.name.value.p(),
                                Ptr::to(
                                    &mut rt::scoped(
                                        pair::<AnnotationParameter, SourcePosition>::with_u1_annotation_parameter(
                                            a.param.deref(),
                                            a.name.pos.p(),
                                        ),
                                    )
                                    .0,
                                ),
                            ),
                        )
                        .0,
                    ))
                    .second
                {
                    {
                        rt::temp!(t, MessageBuilder);
                        ({
                            lint::<22>(t.p(), Ptr::new(rt::literal(b"Duplicate annotation \0")), a.name.value.p());
                            t.live()
                        })
                        .position(a.name.pos);
                    }
                }
            } else {
                if eq_tree_const_iterator::<string, __tree_node<string, string>>(
                    allowed_without_param.find_string(a.name.value.p()),
                    allowed_without_param.end(),
                ) {
                    let mut error_message: Ptr<i8> = if eq_tree_const_iterator::<string, __tree_node<string, string>>(
                        allowed_with_param.find_string(a.name.value.p()),
                        allowed_with_param.end(),
                    ) {
                        c" is not allowed here".p()
                    } else {
                        c" requires a parameter here".p()
                    };
                    {
                        rt::temp!(t, MessageBuilder);
                        ({
                            lint_3::<12, _>(
                                t.p(),
                                Ptr::new(rt::literal(b"Annotation \0")),
                                a.name.value.p(),
                                error_message.p(),
                            );
                            t.live()
                        })
                        .position(a.name.pos);
                    }
                }
                if !self.set.insert_copy_string(a.name.value.p()).second {
                    {
                        rt::temp!(t, MessageBuilder);
                        ({
                            lint::<22>(t.p(), Ptr::new(rt::literal(b"Duplicate annotation \0")), a.name.value.p());
                            t.live()
                        })
                        .position(a.name.pos);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn contains(&self, s: Ptr<string>) -> bool {
        ne_tree_const_iterator::<string, __tree_node<string, string>>(self.set.find_string(s), self.set.end())
    }

    #[inline]
    pub unsafe fn get_string_param(&self, ret: Ptr<OptionalStringBasicString>, s: Ptr<string>) {
        let it: __map_const_iterator<TreeConstIteratorStringAnnotationParameter> = self.map.find_string(s);
        if map::eq_tree_const_iterator(it, self.map.end()) {
            *ret.m() = OptionalStringBasicString::new();
            return;
        }
        if it.arrow().second.first.is_int {
            {
                rt::temp!(t, MessageBuilder);
                ({
                    error::<Ptr<string>, 12, _, 44>(
                        t.p(),
                        Ptr::new(rt::literal(b"Annotation \0")),
                        s,
                        Ptr::new(rt::literal(b" requires a string parameter but has an int\0")),
                    );
                    t.live()
                })
                .position(it.arrow().second.second);
            }
        }
        *ret.m() = OptionalStringBasicString::from_value_3(it.arrow().second.first.string_value.p());
    }

    #[inline]
    pub unsafe fn get_int_param(&self, s: Ptr<string>) -> optional_2<i32> {
        let it: __map_const_iterator<TreeConstIteratorStringAnnotationParameter> = self.map.find_string(s);
        if map::eq_tree_const_iterator(it, self.map.end()) {
            return optional_2::new();
        }
        if !it.arrow().second.first.is_int {
            {
                rt::temp!(t, MessageBuilder);
                ({
                    error::<Ptr<string>, 12, _, 44>(
                        t.p(),
                        Ptr::new(rt::literal(b"Annotation \0")),
                        s,
                        Ptr::new(rt::literal(b" requires an int parameter but has a string\0")),
                    );
                    t.live()
                })
                .position(it.arrow().second.second);
            }
        }
        optional_2::from_value_2(it.arrow().second.first.int_value)
    }
}

impl rt::Destroy for AnnotationSet {
    #[inline(always)]
    unsafe fn destroy(this: *mut AnnotationSet) { AnnotationSet::destroy(&*this) }
}

pub unsafe fn make_torque_macro_declaration(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    rt::local!(annotations, AnnotationSet);
    {
        rt::temp!(t, [string; 2]);
        rt::temp!(t_3, SetStringString);
        rt::temp!(t_4, [string; 2]);
        rt::temp!(t_2, SetStringString);
        annotations.construct(
            child_results,
            {
                t_3.p().construct_with_il_initializer_list(
                    initializer_list::<string>::of(
                        ({
                            *t.p().m() = [
                                string::with_value(*ANNOTATION_EXPORT.p(), rt::zeroed!(allocator<i8>)),
                                string::with_value(*ANNOTATION_SUPPORTS_TSA.p(), rt::zeroed!(allocator<i8>)),
                            ];
                            t.live()
                        })
                        .raw(),
                    ),
                    rt::zeroed!(less<string>),
                );
                t_3.live()
            },
            {
                t_2.p().construct_with_il_initializer_list(
                    initializer_list::<string>::of(
                        ({
                            *t_4.p().m() = [
                                string::with_value(*ANNOTATION_IF.p(), rt::zeroed!(allocator<i8>)),
                                string::with_value(*ANNOTATION_IFNOT.p(), rt::zeroed!(allocator<i8>)),
                            ];
                            t_4.live()
                        })
                        .raw(),
                    ),
                    rt::zeroed!(less<string>),
                );
                t_2.live()
            },
        );
    }
    let _annotations = rt::guard(annotations);
    let enabled: bool = rt::ok!(process_if_annotation(annotations));
    let export_to_csa: bool = annotations
        .contains(Ptr::to(&mut rt::scoped(string::with_value(*ANNOTATION_EXPORT.p(), rt::zeroed!(allocator<i8>))).0));
    let supports_tsa: bool = annotations.contains(Ptr::to(
        &mut rt::scoped(string::with_value(*ANNOTATION_SUPPORTS_TSA.p(), rt::zeroed!(allocator<i8>))).0,
    ));
    let transitioning: bool = child_results.next_as_3::<bool>();
    let mut operator_name = rt::room!(OptionalStringBasicString);
    child_results.next_as_optional(operator_name.p());
    let _operator_name = rt::guard(operator_name.p());
    let name: Ptr<Identifier> = child_results.next_as::<Ptr<Identifier>>();
    if !is_upper_camel_case(name.value.to_basic_string_view()) {
        naming_convention_error(
            Ptr::to(&mut rt::scoped(string::with_value(c"Macro".p(), rt::zeroed!(allocator<i8>))).0),
            name,
            Ptr::to(&mut rt::scoped(string::with_value(c"UpperCamelCase".p(), rt::zeroed!(allocator<i8>))).0),
        );
    }
    let mut generic_parameters = rt::room!(GenericParameters);
    child_results.next_as_2(generic_parameters.p());
    let _generic_parameters = rt::guard(generic_parameters.p());
    lint_generic_parameters(generic_parameters.p());
    let mut args = rt::room!(ParameterList);
    child_results.next_as_2(args.p());
    let _args = rt::guard(args.p());
    let return_type: Ptr<TypeExpression> = child_results.next_as::<Ptr<TypeExpression>>();
    let mut labels = rt::room!(LabelAndTypesVector);
    child_results.next_as_2(labels.p());
    let _labels = rt::guard(labels.p());
    let body: optional_2<Ptr<Statement>> = child_results.next_as::<optional_2<Ptr<Statement>>>();
    rt::scoped!(
        vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>,
        result = vector::<Ptr<Declaration>, allocator<Ptr<Declaration>>>::new()
    );
    if enabled {
        let declaration: Ptr<CallableDeclaration> = {
            rt::temp!(t, OptionalStringBasicString);
            rt::temp!(t_2, ParameterList);
            rt::temp!(t_3, LabelAndTypesVector);
            make_node_torque_macro_declaration(
                transitioning,
                name,
                {
                    t.p().construct_copy(operator_name.p());
                    t.live()
                },
                {
                    *t_2.p().m() = ParameterList::new_copy(args.p());
                    t_2.live()
                },
                return_type,
                {
                    *t_3.p().m() = LabelAndTypesVector::new_move(labels.p());
                    t_3.live()
                },
                export_to_csa,
                supports_tsa,
                body,
            )
            .cast()
        };
        result.assign_initializer_list_initializer_list(initializer_list::of(&[declaration.cast()]));
        if generic_parameters.empty() {
            if !body.to_bool() {
                {
                    report_error_with_arg::<Ptr<[i8; 40]>, [i8; 40]>(Ptr::new(rt::literal(
                        b"A non-generic declaration needs a body.\0",
                    )));
                    return rt::nothing();
                };
            }
        } else {
            if export_to_csa {
                {
                    report_error_with_arg::<Ptr<[i8; 31]>, [i8; 31]>(Ptr::new(rt::literal(
                        b"Cannot export generics to CSA.\0",
                    )));
                    return rt::nothing();
                };
            }
            result.assign_initializer_list_initializer_list(initializer_list::of(&[make_node_3::<
                GenericCallableDeclaration,
                _,
                _,
            >(
                Ptr::to(&mut rt::scoped(GenericParameters::new_move(generic_parameters.p())).0),
                declaration,
            )
            .cast()]));
        }
    }
    *ret.m() = {
        OptionalParseResult::from_value(Ptr::to(
            &mut rt::scoped(ParseResult::new_2(Ptr::to(&mut rt::scoped(vector::new_move(result.p())).0))).0,
        ))
    };
}

pub unsafe fn make_torque_macro_declaration_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_torque_macro_declaration(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_const_declaration(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let enabled: bool = rt::ok!(process_if_annotation_parse_result_iterator(child_results));
    let name: Ptr<Identifier> = child_results.next_as::<Ptr<Identifier>>();
    if !is_valid_namespace_const_name(name.value.to_basic_string_view()) {
        naming_convention_error(
            Ptr::to(&mut rt::scoped(string::with_value(c"Constant".p(), rt::zeroed!(allocator<i8>))).0),
            name,
            Ptr::to(&mut rt::scoped(string::with_value(c"kUpperCamelCase".p(), rt::zeroed!(allocator<i8>))).0),
        );
    }
    let type_: Ptr<TypeExpression> = child_results.next_as::<Ptr<TypeExpression>>();
    let expression: Ptr<Expression> = child_results.next_as::<Ptr<Expression>>();
    rt::scoped!(
        vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>,
        result = vector::<Ptr<Declaration>, allocator<Ptr<Declaration>>>::new()
    );
    if enabled {
        result.assign_initializer_list_initializer_list(initializer_list::of(&[make_node_ptr::<
            ConstDeclaration,
            _,
            _,
            _,
        >(name, type_, expression)
        .cast()]));
    }
    *ret.m() = {
        OptionalParseResult::from_value(Ptr::to(
            &mut rt::scoped(ParseResult::new_2(Ptr::to(&mut rt::scoped(vector::new_move(result.p())).0))).0,
        ))
    };
}

pub unsafe fn make_const_declaration_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_const_declaration(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_extern_const_declaration(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let name: Ptr<Identifier> = child_results.next_as::<Ptr<Identifier>>();
    let type_: Ptr<TypeExpression> = child_results.next_as::<Ptr<TypeExpression>>();
    let mut literal = rt::room!(string);
    child_results.next_as_2(literal.p());
    let _literal = rt::guard(literal.p());
    let result = make_node_ptr_3::<ExternConstDeclaration, _, _>(
        name,
        type_,
        Ptr::to(&mut rt::scoped(string::new_move(literal.p())).0),
    )
    .cast::<Declaration>();
    *ret.m() = { OptionalParseResult::from_value(Ptr::to(&mut rt::scoped(ParseResult::new(result)).0)) };
}

pub unsafe fn make_type_alias_declaration(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let enabled: bool = rt::ok!(process_if_annotation_parse_result_iterator(child_results));
    let name: Ptr<Identifier> = child_results.next_as::<Ptr<Identifier>>();
    let type_: Ptr<TypeExpression> = child_results.next_as::<Ptr<TypeExpression>>();
    rt::scoped!(
        vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>,
        result = vector::<Ptr<Declaration>, allocator<Ptr<Declaration>>>::new()
    );
    if enabled {
        result.assign_initializer_list_initializer_list(initializer_list::of(&[make_node_type_alias_declaration(
            name, type_,
        )
        .cast()]));
    }
    *ret.m() = {
        OptionalParseResult::from_value(Ptr::to(
            &mut rt::scoped(ParseResult::new_2(Ptr::to(&mut rt::scoped(vector::new_move(result.p())).0))).0,
        ))
    };
}

pub unsafe fn make_type_alias_declaration_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_type_alias_declaration(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_abstract_type_declaration(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let use_parent_type_checker: bool =
        has_annotation(child_results, *ANNOTATION_USE_PARENT_TYPE_CHECKER.p(), c"abstract type".p());
    let transient: bool = child_results.next_as_3::<bool>();
    let name: Ptr<Identifier> = child_results.next_as::<Ptr<Identifier>>();
    if !is_valid_type_name(name.value.p()) {
        naming_convention_error(
            Ptr::to(&mut rt::scoped(string::with_value(c"Type".p(), rt::zeroed!(allocator<i8>))).0),
            name,
            Ptr::to(&mut rt::scoped(string::with_value(c"UpperCamelCase".p(), rt::zeroed!(allocator<i8>))).0),
        );
    }
    let mut generic_parameters = rt::room!(GenericParameters);
    child_results.next_as_2(generic_parameters.p());
    let _generic_parameters = rt::guard(generic_parameters.p());
    let extends: optional_2<Ptr<TypeExpression>> = child_results.next_as::<optional_2<Ptr<TypeExpression>>>();
    let mut generates = rt::room!(OptionalStringBasicString);
    child_results.next_as_optional(generates.p());
    let _generates = rt::guard(generates.p());
    let flags: AbstractTypeFlags = AbstractTypeFlags::from_flag_abstract_type_flag(AbstractTypeFlag::None);
    if transient {
        flags.bitor_assign(AbstractTypeFlag::Transient);
    }
    if use_parent_type_checker {
        flags.bitor_assign(AbstractTypeFlag::UseParentTypeChecker);
    }
    let type_decl: Ptr<TypeDeclaration> = {
        rt::temp!(t, OptionalStringBasicString);
        make_node::<
            AbstractTypeDeclaration,
            _,
            _,
            optional_2<Ptr<TypeExpression>>,
            OptionalStringBasicString,
            _,
            Ptr<OptionalStringBasicString>,
        >(name, flags, extends, {
            t.p().construct_move_optional_move(generates.p());
            t.live()
        })
        .cast()
    };
    let mut decl = type_decl.cast::<Declaration>();
    if !generic_parameters.empty() {
        decl = make_node_3::<GenericTypeDeclaration, _, _>(
            Ptr::to(&mut rt::scoped(GenericParameters::new_copy_2(generic_parameters.p())).0),
            type_decl,
        )
        .cast();
    }
    let mut constexpr_generates = rt::room!(OptionalStringBasicString);
    child_results.next_as_optional(constexpr_generates.p());
    let _constexpr_generates = rt::guard(constexpr_generates.p());
    rt::scoped!(
        vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>,
        result = vector::<Ptr<Declaration>, allocator<Ptr<Declaration>>>::from_initializer_list_ptr(
            initializer_list::of(&[decl])
        )
    );
    if constexpr_generates.to_bool() {
        // Create a AbstractTypeDeclaration for the associated constexpr type.
        let constexpr_name: Ptr<Identifier> = {
            rt::temp!(t, string);
            make_node_identifier_string({
                add_str_copy(t.p(), *CONSTEXPR_TYPE_PREFIX.p(), name.value.p());
                t.live()
            })
        };
        constexpr_name.m().pos = name.pos;
        let mut constexpr_extends: optional_2<Ptr<TypeExpression>> = optional_2::<Ptr<TypeExpression>>::new();
        if extends.to_bool() {
            constexpr_extends =
                optional_2::<Ptr<TypeExpression>>::from_value(rt::ok!(add_constexpr(*extends.deref_mut())));
        }
        let constexpr_decl: Ptr<TypeDeclaration> = {
            rt::temp!(t, OptionalStringBasicString);
            make_node::<
                AbstractTypeDeclaration,
                _,
                AbstractTypeFlags,
                optional_2<Ptr<TypeExpression>>,
                OptionalStringBasicString,
                _,
                Ptr<OptionalStringBasicString>,
            >(constexpr_name, bitor(flags, AbstractTypeFlag::Constexpr), constexpr_extends, {
                t.p().construct_copy(constexpr_generates.p());
                t.live()
            })
            .cast()
        };
        constexpr_decl.m().pos = name.pos;
        decl = constexpr_decl.cast();
        if !generic_parameters.empty() {
            decl = make_node_3::<GenericTypeDeclaration, _, _>(
                Ptr::to(&mut rt::scoped(GenericParameters::new_move(generic_parameters.p())).0),
                constexpr_decl,
            )
            .cast();
        }
        result.push_back_copy_4(decl);
    }
    *ret.m() = {
        OptionalParseResult::from_value(Ptr::to(
            &mut rt::scoped(ParseResult::new_2(Ptr::to(&mut rt::scoped(vector::new_move(result.p())).0))).0,
        ))
    };
}

pub unsafe fn make_abstract_type_declaration_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_abstract_type_declaration(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_method_declaration(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let transitioning: bool = child_results.next_as_3::<bool>();
    let mut operator_name = rt::room!(OptionalStringBasicString);
    child_results.next_as_optional(operator_name.p());
    let _operator_name = rt::guard(operator_name.p());
    let name: Ptr<Identifier> = child_results.next_as::<Ptr<Identifier>>();
    if !is_upper_camel_case(name.value.to_basic_string_view()) {
        naming_convention_error(
            Ptr::to(&mut rt::scoped(string::with_value(c"Method".p(), rt::zeroed!(allocator<i8>))).0),
            name,
            Ptr::to(&mut rt::scoped(string::with_value(c"UpperCamelCase".p(), rt::zeroed!(allocator<i8>))).0),
        );
    }
    let mut args = rt::room!(ParameterList);
    child_results.next_as_2(args.p());
    let _args = rt::guard(args.p());
    let return_type: Ptr<TypeExpression> = child_results.next_as::<Ptr<TypeExpression>>();
    let mut labels = rt::room!(LabelAndTypesVector);
    child_results.next_as_2(labels.p());
    let _labels = rt::guard(labels.p());
    let body: Ptr<Statement> = child_results.next_as::<Ptr<Statement>>();
    let result: Ptr<Declaration> = {
        rt::temp!(t, OptionalStringBasicString);
        rt::temp!(t_2, ParameterList);
        rt::temp!(t_3, LabelAndTypesVector);
        make_node_torque_macro_declaration(
            transitioning,
            name,
            {
                t.p().construct_copy(operator_name.p());
                t.live()
            },
            {
                *t_2.p().m() = ParameterList::new_copy(args.p());
                t_2.live()
            },
            return_type,
            {
                *t_3.p().m() = LabelAndTypesVector::new_move(labels.p());
                t_3.live()
            },
            false,
            false,
            body,
        )
        .cast()
    };
    *ret.m() = { OptionalParseResult::from_value(Ptr::to(&mut rt::scoped(ParseResult::new(result)).0)) };
}

pub unsafe fn make_method_declaration_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_method_declaration(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn process_if_annotation(annotations: Ptr<AnnotationSet>) -> bool {
    {
        let mut condition = rt::room!(OptionalStringBasicString);
        annotations.get_string_param(
            condition.p(),
            Ptr::to(&mut rt::scoped(string::with_value(*ANNOTATION_IF.p(), rt::zeroed!(allocator<i8>))).0),
        );
        let _condition = rt::guard(condition.p());
        if condition.to_bool() {
            if !rt::ok!(BuildFlags::get_flag(condition.deref_mut(), *ANNOTATION_IF.p())) {
                return false;
            }
        }
    }
    {
        let mut condition = rt::room!(OptionalStringBasicString);
        annotations.get_string_param(
            condition.p(),
            Ptr::to(&mut rt::scoped(string::with_value(*ANNOTATION_IFNOT.p(), rt::zeroed!(allocator<i8>))).0),
        );
        let _condition = rt::guard(condition.p());
        if condition.to_bool() {
            if rt::ok!(BuildFlags::get_flag(condition.deref_mut(), *ANNOTATION_IFNOT.p())) {
                return false;
            }
        }
    }
    true
}

pub unsafe fn process_if_annotation_parse_result_iterator(child_results: Ptr<ParseResultIterator>) -> bool {
    rt::local!(annotations, AnnotationSet);
    {
        rt::temp!(t, SetStringString);
        rt::temp!(t_3, [string; 2]);
        rt::temp!(t_2, SetStringString);
        annotations.construct(
            child_results,
            {
                t.p().construct();
                t.live()
            },
            {
                t_2.p().construct_with_il_initializer_list(
                    initializer_list::<string>::of(
                        ({
                            *t_3.p().m() = [
                                string::with_value(*ANNOTATION_IF.p(), rt::zeroed!(allocator<i8>)),
                                string::with_value(*ANNOTATION_IFNOT.p(), rt::zeroed!(allocator<i8>)),
                            ];
                            t_3.live()
                        })
                        .raw(),
                    ),
                    rt::zeroed!(less<string>),
                );
                t_2.live()
            },
        );
    }
    let _annotations = rt::guard(annotations);
    rt::ok!(process_if_annotation(annotations))
}

pub unsafe fn yield_int32(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let mut value = rt::room!(string);
    child_results.matched_input().to_string(value.p());
    let _value = rt::guard(value.p());
    let mut num_chars_converted: usize = 0;
    let mut result: i32 = 0;
    'tried: {
        'caught: {
            rt::tried!(c"St16invalid_argument", c"St12out_of_range");
            result = rt::ok!(stoi(value.p().raw(), num_chars_converted.p().raw(), 0), break 'caught);
            break 'tried;
        }
        if let Some(caught) = rt::caught::<invalid_argument>(c"St16invalid_argument") {
            {
                rt::temp!(t, MessageBuilder);
                error_with_arg::<Ptr<[i8; 20]>, [i8; 20]>(t.p(), Ptr::new(rt::literal(b"Expected an integer\0")));
                t.live();
            }
            *ret.m() = { OptionalParseResult::from_value(Ptr::to(&mut rt::scoped(ParseResult::new_3(result)).0)) };
            return;
        }
        if let Some(caught_2) = rt::caught::<out_of_range>(c"St12out_of_range") {
            {
                rt::temp!(t, MessageBuilder);
                error_with_arg::<Ptr<[i8; 28]>, [i8; 28]>(
                    t.p(),
                    Ptr::new(rt::literal(b"Integer out of 32-bit range\0")),
                );
                t.live();
            }
            *ret.m() = { OptionalParseResult::from_value(Ptr::to(&mut rt::scoped(ParseResult::new_3(result)).0)) };
            return;
        }
        return rt::nothing();
    }
    // Tokenizer shouldn't have included extra trailing characters.
    // DCHECK_EQ(num_chars_converted, value.size());
    *ret.m() = { OptionalParseResult::from_value(Ptr::to(&mut rt::scoped(ParseResult::new_3(result)).0)) };
}

pub unsafe fn yield_int32_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    yield_int32(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn yield_double(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let mut value = rt::room!(string);
    child_results.matched_input().to_string(value.p());
    let _value = rt::guard(value.p());
    let mut num_chars_converted: usize = 0;
    let mut result: f64 = 0.0;
    'tried: {
        'caught: {
            rt::tried!(c"St12out_of_range");
            result = rt::ok!(stod(value.p().raw(), num_chars_converted.p().raw()), break 'caught);
            break 'tried;
        }
        if let Some(caught) = rt::caught::<out_of_range>(c"St12out_of_range") {
            {
                rt::temp!(t, MessageBuilder);
                error_with_arg::<Ptr<[i8; 28]>, [i8; 28]>(
                    t.p(),
                    Ptr::new(rt::literal(b"double literal out-of-range\0")),
                );
                t.live();
            }
            *ret.m() = { OptionalParseResult::from_value(Ptr::to(&mut rt::scoped(ParseResult::new(result)).0)) };
            return;
        }
        return rt::nothing();
    }
    // Tokenizer shouldn't have included extra trailing characters.
    // DCHECK_EQ(num_chars_converted, value.size());
    *ret.m() = { OptionalParseResult::from_value(Ptr::to(&mut rt::scoped(ParseResult::new(result)).0)) };
}

pub unsafe fn yield_double_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    yield_double(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn yield_integer_literal(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let mut value = rt::room!(string);
    child_results.matched_input().to_string(value.p());
    let _value = rt::guard(value.p());
    // Consume a leading minus.
    let mut negative = false;
    if !value.empty() && *value.index_mut(0) as u8 == b'-' {
        negative = true;
        {
            rt::temp!(t, string);
            value.assign_move({
                rt::ok!(value.substr(t.p(), 1, usize::MAX));
                t.live()
            });
        }
    }
    let mut absolute_value: usize = 0;
    'tried: {
        'caught: {
            rt::tried!(c"St16invalid_argument", c"St12out_of_range");
            let mut parsed: usize = 0;
            absolute_value = rt::ok!(stoull(value.p().raw(), parsed.p().raw(), 0), break 'caught) as usize;
            // DCHECK_EQ(parsed, value.size());
            break 'tried;
        }
        if let Some(caught) = rt::caught::<invalid_argument>(c"St16invalid_argument") {
            {
                rt::temp!(t, MessageBuilder);
                {
                    ({
                        error_with_arg::<Ptr<[i8; 36]>, [i8; 36]>(
                            t.p(),
                            Ptr::new(rt::literal(b"integer literal could not be parsed\0")),
                        );
                        t.live()
                    })
                    .throw();
                    return rt::nothing();
                }
            }
        }
        if let Some(caught_2) = rt::caught::<out_of_range>(c"St12out_of_range") {
            {
                rt::temp!(t, MessageBuilder);
                {
                    ({
                        error_with_arg::<Ptr<[i8; 35]>, [i8; 35]>(
                            t.p(),
                            Ptr::new(rt::literal(b"integer literal value out of range\0")),
                        );
                        t.live()
                    })
                    .throw();
                    return rt::nothing();
                }
            }
        }
        return rt::nothing();
    }
    *ret.m() = {
        OptionalParseResult::from_value(Ptr::to(
            &mut rt::scoped(ParseResult::new::<IntegerLiteral>(IntegerLiteral::with_negative(
                negative,
                absolute_value,
            )))
            .0,
        ))
    };
}

pub unsafe fn yield_integer_literal_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    yield_integer_literal(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_string_annotation_parameter(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let mut value = rt::room!(string);
    child_results.next_as_2(value.p());
    let _value = rt::guard(value.p());
    rt::scoped!(
        AnnotationParameter,
        result = AnnotationParameter { string_value: string::new_copy(value.p()), int_value: 0, is_int: false }
    );
    *ret.m() = {
        OptionalParseResult::from_value(Ptr::to(
            &mut rt::scoped(ParseResult::new_2(Ptr::to(&mut rt::scoped(AnnotationParameter::new_copy(result.p())).0)))
                .0,
        ))
    };
}

pub unsafe fn make_string_annotation_parameter_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_string_annotation_parameter(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_int_annotation_parameter(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let value: i32 = child_results.next_as_3::<i32>();
    rt::scoped!(
        AnnotationParameter,
        result = AnnotationParameter {
            string_value: string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>)),
            int_value: value,
            is_int: true
        }
    );
    *ret.m() = {
        OptionalParseResult::from_value(Ptr::to(
            &mut rt::scoped(ParseResult::new_2(Ptr::to(&mut rt::scoped(AnnotationParameter::new_copy(result.p())).0)))
                .0,
        ))
    };
}

pub unsafe fn make_int_annotation_parameter_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_int_annotation_parameter(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn get_annotation_value(annotations: Ptr<AnnotationSet>, name: Ptr<i8>, default_value: i32) -> i32 {
    let opt_value: optional_2<i32> =
        annotations.get_int_param(Ptr::to(&mut rt::scoped(string::with_value(name, rt::zeroed!(allocator<i8>))).0));
    if opt_value.has_value() { *opt_value.deref_mut() } else { default_value }
}

pub unsafe fn make_torque_builtin_declaration(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    rt::local!(annotations, AnnotationSet);
    {
        rt::temp!(t, [string; 2]);
        rt::temp!(t_3, SetStringString);
        rt::temp!(t_4, [string; 3]);
        rt::temp!(t_2, SetStringString);
        annotations.construct(
            child_results,
            {
                t_3.p().construct_with_il_initializer_list(
                    initializer_list::<string>::of(
                        ({
                            *t.p().m() = [
                                string::with_value(
                                    *ANNOTATION_CUSTOM_INTERFACE_DESCRIPTOR.p(),
                                    rt::zeroed!(allocator<i8>),
                                ),
                                string::with_value(*ANNOTATION_SUPPORTS_TSA.p(), rt::zeroed!(allocator<i8>)),
                            ];
                            t.live()
                        })
                        .raw(),
                    ),
                    rt::zeroed!(less<string>),
                );
                t_3.live()
            },
            {
                t_2.p().construct_with_il_initializer_list(
                    initializer_list::<string>::of(
                        ({
                            *t_4.p().m() = [
                                string::with_value(*ANNOTATION_IF.p(), rt::zeroed!(allocator<i8>)),
                                string::with_value(*ANNOTATION_IFNOT.p(), rt::zeroed!(allocator<i8>)),
                                string::with_value(*ANNOTATION_INCREMENT_USE_COUNTER.p(), rt::zeroed!(allocator<i8>)),
                            ];
                            t_4.live()
                        })
                        .raw(),
                    ),
                    rt::zeroed!(less<string>),
                );
                t_2.live()
            },
        );
    }
    let _annotations = rt::guard(annotations);
    let has_custom_interface_descriptor: bool = annotations.contains(Ptr::to(
        &mut rt::scoped(string::with_value(*ANNOTATION_CUSTOM_INTERFACE_DESCRIPTOR.p(), rt::zeroed!(allocator<i8>))).0,
    ));
    let mut use_counter_name = rt::room!(OptionalStringBasicString);
    annotations.get_string_param(
        use_counter_name.p(),
        Ptr::to(
            &mut rt::scoped(string::with_value(*ANNOTATION_INCREMENT_USE_COUNTER.p(), rt::zeroed!(allocator<i8>))).0,
        ),
    );
    let _use_counter_name = rt::guard(use_counter_name.p());
    let enabled: bool = rt::ok!(process_if_annotation(annotations));
    let supports_tsa: bool = annotations.contains(Ptr::to(
        &mut rt::scoped(string::with_value(*ANNOTATION_SUPPORTS_TSA.p(), rt::zeroed!(allocator<i8>))).0,
    ));
    let transitioning: bool = child_results.next_as_3::<bool>();
    let javascript_linkage: bool = child_results.next_as_3::<bool>();
    let name: Ptr<Identifier> = child_results.next_as::<Ptr<Identifier>>();
    if !is_upper_camel_case(name.value.to_basic_string_view()) {
        naming_convention_error(
            Ptr::to(&mut rt::scoped(string::with_value(c"Builtin".p(), rt::zeroed!(allocator<i8>))).0),
            name,
            Ptr::to(&mut rt::scoped(string::with_value(c"UpperCamelCase".p(), rt::zeroed!(allocator<i8>))).0),
        );
    }
    let mut generic_parameters = rt::room!(GenericParameters);
    child_results.next_as_2(generic_parameters.p());
    let _generic_parameters = rt::guard(generic_parameters.p());
    lint_generic_parameters(generic_parameters.p());
    let mut args = rt::room!(ParameterList);
    child_results.next_as_2(args.p());
    let _args = rt::guard(args.p());
    let return_type: Ptr<TypeExpression> = child_results.next_as::<Ptr<TypeExpression>>();
    let body: optional_2<Ptr<Statement>> = child_results.next_as::<optional_2<Ptr<Statement>>>();
    let declaration: Ptr<CallableDeclaration> = {
        rt::temp!(t, ParameterList);
        rt::temp!(t_2, OptionalStringBasicString);
        make_node_torque_builtin_declaration(
            transitioning,
            javascript_linkage,
            name,
            {
                *t.p().m() = ParameterList::new_copy(args.p());
                t.live()
            },
            return_type,
            has_custom_interface_descriptor,
            supports_tsa,
            {
                t_2.p().construct_copy(use_counter_name.p());
                t_2.live()
            },
            body,
        )
        .cast()
    };
    let mut result = declaration.cast::<Declaration>();
    if generic_parameters.empty() {
        if !body.to_bool() {
            {
                report_error_with_arg::<Ptr<[i8; 40]>, [i8; 40]>(Ptr::new(rt::literal(
                    b"A non-generic declaration needs a body.\0",
                )));
                return rt::nothing();
            };
        }
    } else {
        result = make_node_3::<GenericCallableDeclaration, _, _>(
            Ptr::to(&mut rt::scoped(GenericParameters::new_move(generic_parameters.p())).0),
            declaration,
        )
        .cast();
    }
    if use_counter_name.to_bool() && !body.to_bool() {
        {
            report_error_with_arg::<Ptr<[i8; 35]>, [i8; 35]>(Ptr::new(rt::literal(
                b"@incrementUseCounter needs a body.\0",
            )));
            return rt::nothing();
        };
    }
    rt::scoped!(
        vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>,
        results = vector::<Ptr<Declaration>, allocator<Ptr<Declaration>>>::new()
    );
    if enabled {
        results.push_back_copy_4(result);
    }
    *ret.m() = {
        OptionalParseResult::from_value(Ptr::to(
            &mut rt::scoped(ParseResult::new_2(Ptr::to(&mut rt::scoped(vector::new_move(results.p())).0))).0,
        ))
    };
}

pub unsafe fn make_torque_builtin_declaration_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_torque_builtin_declaration(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_instance_type_constraints(annotations: Ptr<AnnotationSet>) -> InstanceTypeConstraints {
    let mut result: InstanceTypeConstraints = InstanceTypeConstraints::new();
    result.value = get_annotation_value(annotations, *ANNOTATION_INSTANCE_TYPE_VALUE.p(), -1);
    result.num_flags_bits = get_annotation_value(annotations, *ANNOTATION_RESERVE_BITS_IN_INSTANCE_TYPE.p(), -1);
    result
}

pub unsafe fn make_class_body(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let mut methods = rt::room!(vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>);
    child_results.next_as_2(methods.p());
    let _methods = rt::guard(methods.p());
    let mut fields = rt::room!(vector<ClassFieldExpression, allocator<ClassFieldExpression>>);
    child_results.next_as_2(fields.p());
    let _fields = rt::guard(fields.p());
    let result: optional_2<Ptr<ClassBody>> =
        optional_2::<Ptr<ClassBody>>::from_value(make_node_vector::<ClassBody, _, _>(
            Ptr::to(&mut rt::scoped(vector::new_move(methods.p())).0),
            Ptr::to(&mut rt::scoped(vector::new_move(fields.p())).0),
        ));
    *ret.m() = { OptionalParseResult::from_value(Ptr::to(&mut rt::scoped(ParseResult::new(result)).0)) };
}

pub unsafe fn make_class_body_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_class_body(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_class_declaration(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    rt::local!(annotations, AnnotationSet);
    {
        rt::temp!(t, [string; 11]);
        rt::temp!(t_2, SetStringString);
        rt::temp!(t_3, [string; 2]);
        rt::temp!(t_4, SetStringString);
        annotations.construct(
            child_results,
            {
                t_2.p().construct_with_il_initializer_list(
                    initializer_list::<string>::of(
                        ({
                            {
                                let a = t.p().cast::<string>();
                                *a.m() = string::with_value(*ANNOTATION_ABSTRACT.p(), rt::zeroed!(allocator<i8>));

                                *a.add(1).m() = string::with_value(
                                    *ANNOTATION_HAS_SAME_INSTANCE_TYPE_AS_PARENT.p(),
                                    rt::zeroed!(allocator<i8>),
                                );

                                *a.add(2).m() = string::with_value(
                                    *ANNOTATION_DO_NOT_GENERATE_CPP_CLASS.p(),
                                    rt::zeroed!(allocator<i8>),
                                );

                                *a.add(3).m() =
                                    string::with_value(*ANNOTATION_CUSTOM_CPP_CLASS.p(), rt::zeroed!(allocator<i8>));

                                *a.add(4).m() =
                                    string::with_value(*ANNOTATION_CUSTOM_MAP.p(), rt::zeroed!(allocator<i8>));

                                *a.add(5).m() = string::with_value(*ANNOTATION_EXPORT.p(), rt::zeroed!(allocator<i8>));

                                *a.add(6).m() = string::with_value(
                                    *ANNOTATION_DO_NOT_GENERATE_CAST.p(),
                                    rt::zeroed!(allocator<i8>),
                                );

                                *a.add(7).m() = string::with_value(
                                    *ANNOTATION_DO_NOT_GENERATE_INSTANCE_TYPE_CHECK.p(),
                                    rt::zeroed!(allocator<i8>),
                                );

                                *a.add(8).m() = string::with_value(
                                    *ANNOTATION_HIGHEST_INSTANCE_TYPE_WITHIN_PARENT.p(),
                                    rt::zeroed!(allocator<i8>),
                                );

                                *a.add(9).m() = string::with_value(
                                    *ANNOTATION_LOWEST_INSTANCE_TYPE_WITHIN_PARENT.p(),
                                    rt::zeroed!(allocator<i8>),
                                );

                                *a.add(10).m() = string::with_value(
                                    *ANNOTATION_CPP_OBJECT_LAYOUT_DEFINITION.p(),
                                    rt::zeroed!(allocator<i8>),
                                );
                            }
                            t.live()
                        })
                        .raw(),
                    ),
                    rt::zeroed!(less<string>),
                );
                t_2.live()
            },
            {
                t_4.p().construct_with_il_initializer_list(
                    initializer_list::<string>::of(
                        ({
                            *t_3.p().m() = [
                                string::with_value(
                                    *ANNOTATION_RESERVE_BITS_IN_INSTANCE_TYPE.p(),
                                    rt::zeroed!(allocator<i8>),
                                ),
                                string::with_value(*ANNOTATION_INSTANCE_TYPE_VALUE.p(), rt::zeroed!(allocator<i8>)),
                            ];
                            t_3.live()
                        })
                        .raw(),
                    ),
                    rt::zeroed!(less<string>),
                );
                t_4.live()
            },
        );
    }
    let _annotations = rt::guard(annotations);
    let flags: ClassFlags = ClassFlags::from_flag_class_flag(ClassFlag::None);
    if annotations
        .contains(Ptr::to(&mut rt::scoped(string::with_value(*ANNOTATION_ABSTRACT.p(), rt::zeroed!(allocator<i8>))).0))
    {
        flags.bitor_assign(ClassFlag::Abstract);
    }
    if annotations.contains(Ptr::to(
        &mut rt::scoped(string::with_value(
            *ANNOTATION_HAS_SAME_INSTANCE_TYPE_AS_PARENT.p(),
            rt::zeroed!(allocator<i8>),
        ))
        .0,
    )) {
        flags.bitor_assign(ClassFlag::HasSameInstanceTypeAsParent);
    }
    let do_not_generate_cpp_class: bool = annotations.contains(Ptr::to(
        &mut rt::scoped(string::with_value(*ANNOTATION_DO_NOT_GENERATE_CPP_CLASS.p(), rt::zeroed!(allocator<i8>))).0,
    ));
    if annotations.contains(Ptr::to(
        &mut rt::scoped(string::with_value(*ANNOTATION_CUSTOM_CPP_CLASS.p(), rt::zeroed!(allocator<i8>))).0,
    )) {
        {
            rt::temp!(t, MessageBuilder);
            error_with_arg::<Ptr<[i8; 133]>, [i8; 133]>(t.p(), Ptr::new(rt::literal(b"@customCppClass is deprecated. Use 'extern' instead. @generateUniqueMap accomplishes most of what '@export @customCppClass' used to.\0")));
            t.live();
        }
    }
    if annotations.contains(Ptr::to(
        &mut rt::scoped(string::with_value(*ANNOTATION_CUSTOM_MAP.p(), rt::zeroed!(allocator<i8>))).0,
    )) {
        {
            rt::temp!(t, MessageBuilder);
            error_with_arg::<Ptr<[i8; 90]>, [i8; 90]>(
                t.p(),
                Ptr::new(rt::literal(
                    b"@customMap is deprecated. Generating a unique map is opt-in now using @generateUniqueMap.\0",
                )),
            );
            t.live();
        }
    }
    if annotations.contains(Ptr::to(
        &mut rt::scoped(string::with_value(*ANNOTATION_DO_NOT_GENERATE_CAST.p(), rt::zeroed!(allocator<i8>))).0,
    )) {
        flags.bitor_assign(ClassFlag::DoNotGenerateCast);
    }
    if annotations.contains(Ptr::to(
        &mut rt::scoped(string::with_value(
            *ANNOTATION_DO_NOT_GENERATE_INSTANCE_TYPE_CHECK.p(),
            rt::zeroed!(allocator<i8>),
        ))
        .0,
    )) {
        flags.bitor_assign(ClassFlag::DoNotGenerateInstanceTypeCheck);
    }
    if annotations
        .contains(Ptr::to(&mut rt::scoped(string::with_value(*ANNOTATION_EXPORT.p(), rt::zeroed!(allocator<i8>))).0))
    {
        flags.bitor_assign(ClassFlag::Export);
    }
    if annotations.contains(Ptr::to(
        &mut rt::scoped(string::with_value(
            *ANNOTATION_HIGHEST_INSTANCE_TYPE_WITHIN_PARENT.p(),
            rt::zeroed!(allocator<i8>),
        ))
        .0,
    )) {
        flags.bitor_assign(ClassFlag::HighestInstanceTypeWithinParent);
    }
    if annotations.contains(Ptr::to(
        &mut rt::scoped(string::with_value(
            *ANNOTATION_LOWEST_INSTANCE_TYPE_WITHIN_PARENT.p(),
            rt::zeroed!(allocator<i8>),
        ))
        .0,
    )) {
        flags.bitor_assign(ClassFlag::LowestInstanceTypeWithinParent);
    }
    if annotations.contains(Ptr::to(
        &mut rt::scoped(string::with_value(*ANNOTATION_CPP_OBJECT_LAYOUT_DEFINITION.p(), rt::zeroed!(allocator<i8>))).0,
    )) {
        flags.bitor_assign(ClassFlag::CppObjectLayoutDefinition);
    }
    let is_extern: bool = child_results.next_as_3::<bool>();
    if is_extern {
        flags.bitor_assign(ClassFlag::Extern);
    }
    let transient: bool = child_results.next_as_3::<bool>();
    if transient {
        flags.bitor_assign(ClassFlag::Transient);
    }
    rt::scoped!(string, kind = string::new_copy(child_results.next_as::<Ptr<Identifier>>().value.p()));
    if eq_str(kind.p(), c"shape".p()) {
        flags.bitor_assign(ClassFlag::IsShape);
        flags.bitor_assign(ClassFlag::Transient);
        flags.bitor_assign(ClassFlag::HasSameInstanceTypeAsParent);
        flags.bitor_assign(ClassFlag::DoNotGenerateCast);
        // DCHECK_EQ(kind, "class");
    }
    let name: Ptr<Identifier> = child_results.next_as::<Ptr<Identifier>>();
    if !is_valid_type_name(name.value.p()) {
        naming_convention_error(
            Ptr::to(&mut rt::scoped(string::with_value(c"Type".p(), rt::zeroed!(allocator<i8>))).0),
            name,
            Ptr::to(&mut rt::scoped(string::with_value(c"UpperCamelCase".p(), rt::zeroed!(allocator<i8>))).0),
        );
    }
    let extends: Ptr<TypeExpression> = child_results.next_as::<Ptr<TypeExpression>>();
    if BasicTypeExpression::dynamic_cast(extends.cast()).is_null() {
        {
            report_error_with_arg::<Ptr<[i8; 38]>, [i8; 38]>(Ptr::new(rt::literal(
                b"Expected type name in extends clause.\0",
            )));
            return rt::nothing();
        };
    }
    let mut generates = rt::room!(OptionalStringBasicString);
    child_results.next_as_optional(generates.p());
    let _generates = rt::guard(generates.p());
    let body: optional_2<Ptr<ClassBody>> = child_results.next_as::<optional_2<Ptr<ClassBody>>>();
    rt::scoped!(
        vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>,
        methods = vector::<Ptr<Declaration>, allocator<Ptr<Declaration>>>::new()
    );
    rt::scoped!(vector<ClassFieldExpression, allocator<ClassFieldExpression>>, fields_raw = vector::<ClassFieldExpression, allocator<ClassFieldExpression>>::new());
    if body.has_value() {
        methods.assign_value_2((*body.deref_mut()).methods.p());
        fields_raw.assign_value_vector_3((*body.deref_mut()).fields.p());
    } else {
        flags.bitor_assign(ClassFlag::UndefinedLayout);
    }
    let is_shape = bitand_4(flags, ClassFlag::IsShape).to_mask_type() != 0;
    if is_extern && body.has_value() && !is_shape {
        if !do_not_generate_cpp_class {
            flags.bitor_assign(ClassFlag::GenerateCppClassDefinitions);
        }
    } else if do_not_generate_cpp_class {
        {
            rt::temp!(t, MessageBuilder);
            lint_2::<48>(t.p(), Ptr::new(rt::literal(b"Annotation @doNotGenerateCppClass has no effect\0")));
            t.live();
        }
    }
    // Filter to only include fields that should be present based on decoration.
    rt::scoped!(vector<ClassFieldExpression, allocator<ClassFieldExpression>>, fields = vector::<ClassFieldExpression, allocator<ClassFieldExpression>>::new());
    rt::ok!(copy_if_class_field_expression(
        fields_raw.begin_mut(),
        fields_raw.end_mut(),
        back_inserter(fields.p()),
        MakeClassDeclarationClosure { _empty: 0 }
    ));
    rt::scoped!(
        vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>,
        result = vector::<Ptr<Declaration>, allocator<Ptr<Declaration>>>::new()
    );
    {
        rt::temp!(t, OptionalStringBasicString);
        rt::temp!(t_2, vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>);
        rt::temp!(t_3, vector<ClassFieldExpression, allocator<ClassFieldExpression>>);
        result.push_back_move_4(
            make_node_class_declaration(
                name,
                flags,
                extends,
                {
                    t.p().construct_copy(generates.p());
                    t.live()
                },
                {
                    *t_2.p().m() = vector::new_move(methods.p());
                    t_2.live()
                },
                {
                    *t_3.p().m() = vector::new_move(fields.p());
                    t_3.live()
                },
                make_instance_type_constraints(annotations),
            )
            .cast(),
        );
    }
    let constexpr_name: Ptr<Identifier> = {
        rt::temp!(t, string);
        make_node_identifier_string({
            add_str_copy(t.p(), *CONSTEXPR_TYPE_PREFIX.p(), name.value.p());
            t.live()
        })
    };
    constexpr_name.m().pos = name.pos;
    let constexpr_extends: Ptr<TypeExpression> = rt::ok!(add_constexpr(extends));
    let abstract_type_flags: AbstractTypeFlags =
        AbstractTypeFlags::from_flag_abstract_type_flag(AbstractTypeFlag::Constexpr);
    if transient {
        abstract_type_flags.bitor_assign(AbstractTypeFlag::Transient);
    }
    let constexpr_decl = make_node::<AbstractTypeDeclaration, _, _, Ptr<TypeExpression>, string, _, Ptr<string>>(
        constexpr_name,
        abstract_type_flags,
        constexpr_extends,
        Ptr::to(
            &mut rt::scoped(string::new_copy(if generates.to_bool() { generates.deref_mut() } else { name.value.p() }))
                .0,
        ),
    )
    .cast::<TypeDeclaration>();
    constexpr_decl.m().pos = name.pos;
    result.push_back_move_4(constexpr_decl.cast());
    if bitand_4(flags, ClassFlag::DoNotGenerateCast).to_mask_type() == 0
        && bitand_4(flags, ClassFlag::IsShape).to_mask_type() == 0
    {
        rt::scoped!(ParameterList, parameters = ParameterList::new());
        parameters.names.push_back_move_4(make_node_identifier_str(c"obj".p()));
        parameters.types.push_back_move_4(
            make_node_identifier::<BasicTypeExpression>(
                Ptr::to(&mut rt::scoped(vector::<string, allocator<string>>::new()).0),
                make_node_identifier_str(c"HeapObject".p()),
                Ptr::to(&mut rt::scoped(vector::<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>::new()).0),
            )
            .cast(),
        );
        rt::scoped!(LabelAndTypesVector, labels = LabelAndTypesVector::new());
        labels.push_back_move_5(Ptr::to(
            &mut rt::scoped(LabelAndTypes { name: make_node_identifier_str(c"CastError".p()), types: vector::new() }).0,
        ));
        let class_type = make_node_identifier::<BasicTypeExpression>(
            Ptr::to(&mut rt::scoped(vector::<string, allocator<string>>::new()).0),
            name,
            Ptr::to(&mut rt::scoped(vector::<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>::new()).0),
        )
        .cast::<TypeExpression>();
        rt::scoped!(vector<string, allocator<string>>, namespace_qualification = vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(initializer_list::<string>::of(&rt::scoped([string::with_value(*TORQUE_INTERNAL_NAMESPACE_STRING.p(), rt::zeroed!(allocator<i8>))]).0)));
        let internal_downcast_target: Ptr<IdentifierExpression> = make_node_identifier::<IdentifierExpression>(
            Ptr::to(&mut rt::scoped(vector::new_move(namespace_qualification.p())).0),
            make_node_identifier_str(c"DownCastForTorqueClass".p()),
            Ptr::to(
                &mut rt::scoped(
                    vector::<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>::from_initializer_list_ptr(
                        initializer_list::of(&[class_type]),
                    ),
                )
                .0,
            ),
        );
        let internal_downcast_otherwise: Ptr<IdentifierExpression> = make_node_identifier_expression_string(
            Ptr::to(&mut rt::scoped(vector::<string, allocator<string>>::new()).0),
            make_node_identifier_str(c"CastError".p()),
        );
        let argument = make_node_identifier_expression_string(
            Ptr::to(&mut rt::scoped(vector::<string, allocator<string>>::new()).0),
            make_node_identifier_str(c"obj".p()),
        )
        .cast::<Expression>();
        let value: Ptr<Expression> = rt::ok!(make_call_identifier_expression(
            internal_downcast_target,
            optional_2::from_nullopt_t(NULLOPT),
            Ptr::to(
                &mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::from_initializer_list_ptr(
                    initializer_list::of(&[argument])
                ))
                .0
            ),
            Ptr::to(
                &mut rt::scoped(vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::from_initializer_list_ptr(
                    initializer_list::of(&[make_node_expression_statement_ptr(internal_downcast_otherwise).cast()])
                ))
                .0
            )
        ));
        let cast_body: Ptr<ReturnStatement> = make_node_return_statement_expression(value);
        rt::scoped!(
            vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>,
            generic_parameters = vector::<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>::new()
        );
        generic_parameters.push_back_move_4(
            make_node_identifier::<BasicTypeExpression>(
                Ptr::to(&mut rt::scoped(vector::<string, allocator<string>>::new()).0),
                name,
                Ptr::to(&mut rt::scoped(vector::<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>::new()).0),
            )
            .cast(),
        );
        let specialization = make_node_specialization_declaration(
            false,
            make_node_identifier_str(c"Cast".p()),
            Ptr::to(&mut rt::scoped(vector::new_move(generic_parameters.p())).0),
            Ptr::to(&mut rt::scoped(ParameterList::new_move(parameters.p())).0),
            class_type,
            Ptr::to(&mut rt::scoped(LabelAndTypesVector::new_move(labels.p())).0),
            cast_body,
        )
        .cast::<Declaration>();
        result.push_back_copy_4(specialization);
    }
    *ret.m() = {
        OptionalParseResult::from_value(Ptr::to(
            &mut rt::scoped(ParseResult::new_2(Ptr::to(&mut rt::scoped(vector::new_move(result.p())).0))).0,
        ))
    };
}

pub unsafe fn make_class_declaration_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_class_declaration(Ptr::new(p0), Ptr::new(p1))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeClassDeclarationClosure {
    pub _empty: u8,
}

impl MakeClassDeclarationClosure {
    #[inline]
    pub unsafe fn call(&self, exp: Ptr<ClassFieldExpression>) -> bool {
        for condition in rt::each(exp.conditions.begin().__i, exp.conditions.end().__i) {
            if if matches!(condition.type_, ConditionalAnnotationType::Positive) {
                !rt::ok!(BuildFlags::get_flag(condition.condition.p(), *ANNOTATION_IF.p()))
            } else {
                rt::ok!(BuildFlags::get_flag(condition.condition.p(), *ANNOTATION_IFNOT.p()))
            } {
                return false;
            }
        }
        true
    }
}

pub unsafe fn make_namespace_declaration(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let mut name = rt::room!(string);
    child_results.next_as_2(name.p());
    let _name = rt::guard(name.p());
    if !is_snake_case(name.p()) {
        naming_convention_error_string(
            Ptr::to(&mut rt::scoped(string::with_value(c"Namespace".p(), rt::zeroed!(allocator<i8>))).0),
            name.p(),
            Ptr::to(&mut rt::scoped(string::with_value(c"snake_case".p(), rt::zeroed!(allocator<i8>))).0),
            *ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
        );
    }
    let mut declarations = rt::room!(vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>);
    child_results.next_as_2(declarations.p());
    let _declarations = rt::guard(declarations.p());
    let result = make_node_vector::<NamespaceDeclaration, _, _>(
        Ptr::to(&mut rt::scoped(string::new_move(name.p())).0),
        Ptr::to(&mut rt::scoped(vector::new_move(declarations.p())).0),
    )
    .cast::<Declaration>();
    *ret.m() = { OptionalParseResult::from_value(Ptr::to(&mut rt::scoped(ParseResult::new(result)).0)) };
}

pub unsafe fn make_specialization_declaration(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let enabled: bool = rt::ok!(process_if_annotation_parse_result_iterator(child_results));
    let transitioning: bool = child_results.next_as_3::<bool>();
    let name: Ptr<Identifier> = child_results.next_as::<Ptr<Identifier>>();
    let mut generic_parameters = rt::room!(vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>);
    child_results.next_as_2(generic_parameters.p());
    let _generic_parameters = rt::guard(generic_parameters.p());
    let mut parameters = rt::room!(ParameterList);
    child_results.next_as_2(parameters.p());
    let _parameters = rt::guard(parameters.p());
    let return_type: Ptr<TypeExpression> = child_results.next_as::<Ptr<TypeExpression>>();
    let mut labels = rt::room!(LabelAndTypesVector);
    child_results.next_as_2(labels.p());
    let _labels = rt::guard(labels.p());
    let body: Ptr<Statement> = child_results.next_as::<Ptr<Statement>>();
    check_not_deferred_statement(body);
    rt::scoped!(
        vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>,
        result = vector::<Ptr<Declaration>, allocator<Ptr<Declaration>>>::new()
    );
    if enabled {
        result.assign_initializer_list_initializer_list(initializer_list::of(&[make_node_specialization_declaration(
            transitioning,
            name,
            Ptr::to(&mut rt::scoped(vector::new_move(generic_parameters.p())).0),
            Ptr::to(&mut rt::scoped(ParameterList::new_move(parameters.p())).0),
            return_type,
            Ptr::to(&mut rt::scoped(LabelAndTypesVector::new_move(labels.p())).0),
            body,
        )
        .cast()]));
    }
    *ret.m() = {
        OptionalParseResult::from_value(Ptr::to(
            &mut rt::scoped(ParseResult::new_2(Ptr::to(&mut rt::scoped(vector::new_move(result.p())).0))).0,
        ))
    };
}

pub unsafe fn make_specialization_declaration_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_specialization_declaration(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_struct_declaration(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let is_export: bool = has_export_annotation(child_results, c"Struct".p());
    let flags: StructFlags = StructFlags::from_flag_struct_flag(StructFlag::None);
    if is_export {
        flags.bitor_assign(StructFlag::Export);
    }
    let name: Ptr<Identifier> = child_results.next_as::<Ptr<Identifier>>();
    if !is_valid_type_name(name.value.p()) {
        naming_convention_error(
            Ptr::to(&mut rt::scoped(string::with_value(c"Struct".p(), rt::zeroed!(allocator<i8>))).0),
            name,
            Ptr::to(&mut rt::scoped(string::with_value(c"UpperCamelCase".p(), rt::zeroed!(allocator<i8>))).0),
        );
    }
    let mut generic_parameters = rt::room!(GenericParameters);
    child_results.next_as_2(generic_parameters.p());
    let _generic_parameters = rt::guard(generic_parameters.p());
    lint_generic_parameters(generic_parameters.p());
    let mut methods = rt::room!(vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>);
    child_results.next_as_2(methods.p());
    let _methods = rt::guard(methods.p());
    let mut fields = rt::room!(vector<StructFieldExpression, allocator<StructFieldExpression>>);
    child_results.next_as_2(fields.p());
    let _fields = rt::guard(fields.p());
    let struct_decl = make_node::<
        StructDeclaration,
        _,
        _,
        _,
        _,
        Ptr<vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>>,
        Ptr<vector<StructFieldExpression, allocator<StructFieldExpression>>>,
    >(
        flags,
        name,
        Ptr::to(&mut rt::scoped(vector::new_move(methods.p())).0),
        Ptr::to(&mut rt::scoped(vector::new_move(fields.p())).0),
    )
    .cast::<TypeDeclaration>();
    let mut result = struct_decl.cast::<Declaration>();
    if !generic_parameters.empty() {
        result = make_node_3::<GenericTypeDeclaration, _, _>(
            Ptr::to(&mut rt::scoped(GenericParameters::new_move(generic_parameters.p())).0),
            struct_decl,
        )
        .cast();
    }
    *ret.m() = { OptionalParseResult::from_value(Ptr::to(&mut rt::scoped(ParseResult::new(result)).0)) };
}

pub unsafe fn make_bit_field_struct_declaration(
    ret: Ptr<OptionalParseResult>,
    child_results: Ptr<ParseResultIterator>,
) {
    rt::local!(annotations, AnnotationSet);
    {
        rt::temp!(t, SetStringString);
        rt::temp!(t_3, [string; 1]);
        rt::temp!(t_2, SetStringString);
        annotations.construct(
            child_results,
            {
                t.p().construct();
                t.live()
            },
            {
                t_2.p().construct_with_il_initializer_list(
                    initializer_list::<string>::of(
                        ({
                            *t_3.p().m() = [string::with_value(*ANNOTATION_CPP_SCOPE.p(), rt::zeroed!(allocator<i8>))];
                            t_3.live()
                        })
                        .raw(),
                    ),
                    rt::zeroed!(less<string>),
                );
                t_2.live()
            },
        );
    }
    let _annotations = rt::guard(annotations);
    let mut cpp_scope = rt::room!(OptionalStringBasicString);
    annotations.get_string_param(
        cpp_scope.p(),
        Ptr::to(&mut rt::scoped(string::with_value(*ANNOTATION_CPP_SCOPE.p(), rt::zeroed!(allocator<i8>))).0),
    );
    let _cpp_scope = rt::guard(cpp_scope.p());
    let name: Ptr<Identifier> = child_results.next_as::<Ptr<Identifier>>();
    if !is_valid_type_name(name.value.p()) {
        naming_convention_error(
            Ptr::to(&mut rt::scoped(string::with_value(c"Bitfield struct".p(), rt::zeroed!(allocator<i8>))).0),
            name,
            Ptr::to(&mut rt::scoped(string::with_value(c"UpperCamelCase".p(), rt::zeroed!(allocator<i8>))).0),
        );
    }
    let extends: Ptr<TypeExpression> = child_results.next_as::<Ptr<TypeExpression>>();
    let mut fields = rt::room!(vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>);
    child_results.next_as_2(fields.p());
    let _fields = rt::guard(fields.p());
    let decl: Ptr<Declaration> = {
        rt::temp!(t, vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>);
        rt::temp!(t_2, OptionalStringBasicString);
        make_node::<
            BitFieldStructDeclaration,
            _,
            _,
            vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>,
            OptionalStringBasicString,
            Ptr<vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>>,
            Ptr<OptionalStringBasicString>,
        >(
            name,
            extends,
            {
                *t.p().m() = vector::new_move(fields.p());
                t.live()
            },
            {
                t_2.p().construct_move_optional_move(cpp_scope.p());
                t_2.live()
            },
        )
        .cast()
    };
    *ret.m() = { OptionalParseResult::from_value(Ptr::to(&mut rt::scoped(ParseResult::new(decl)).0)) };
}

pub unsafe fn make_cpp_include_declaration(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let mut include_selector = rt::room!(OptionalStringBasicString);
    child_results.next_as_optional(include_selector.p());
    let _include_selector = rt::guard(include_selector.p());
    let mut include_path = rt::room!(string);
    child_results.next_as_2(include_path.p());
    let _include_path = rt::guard(include_path.p());
    let mut selector = IncludeSelector::Any;
    if include_selector.to_bool() {
        if eq_str(include_selector.value_mut_string(), c"csa".p()) {
            selector = IncludeSelector::CSA;
        } else if eq_str(include_selector.value_mut_string(), c"tsa".p()) {
            selector = IncludeSelector::TSA;
        } else {
            {
                rt::temp!(t, MessageBuilder);
                error::<Ptr<string>, 2, string, 34>(
                    t.p(),
                    Ptr::new(rt::literal(b"'\0")),
                    include_selector.value_mut_string(),
                    Ptr::new(rt::literal(b"' is not a valid include selector\0")),
                );
                t.live();
            }
        }
    }
    let result = make_node_3::<CppIncludeDeclaration, _, _>(
        Ptr::to(&mut rt::scoped(string::new_move(include_path.p())).0),
        selector,
    )
    .cast::<Declaration>();
    *ret.m() = { OptionalParseResult::from_value(Ptr::to(&mut rt::scoped(ParseResult::new(result)).0)) };
}

pub unsafe fn process_torque_import_declaration(
    ret: Ptr<OptionalParseResult>,
    child_results: Ptr<ParseResultIterator>,
) {
    let mut import_path = rt::room!(string);
    child_results.next_as_2(import_path.p());
    let _import_path = rt::guard(import_path.p());
    if !SourceFileMap::file_relative_to_v8_root_exists(import_path.p()) {
        {
            rt::temp!(t, MessageBuilder);
            error::<Ptr<string>, 7, _, 13>(
                t.p(),
                Ptr::new(rt::literal(b"File '\0")),
                import_path.p(),
                Ptr::new(rt::literal(b"' not found.\0")),
            );
            t.live();
        }
    }
    let import_id: SourceId = SourceFileMap::get_source_id(import_path.p());
    if !import_id.is_valid() {
        // TODO(szuend): Instead of reporting and error. Queue the file up
        //               for compilation.
        {
            rt::temp!(t, MessageBuilder);
            {
                ({
                    error::<Ptr<string>, 7, _, 32>(
                        t.p(),
                        Ptr::new(rt::literal(b"File '\0")),
                        import_path.p(),
                        Ptr::new(rt::literal(b"'is not part of the source set.\0")),
                    );
                    t.live()
                })
                .throw();
                return rt::nothing();
            }
        }
    }
    ContextualVariable::<CurrentAst, Ast>::get().declare_import_for_current_file(import_id);
    *ret.m() = OptionalParseResult::from_nullopt_t(NULLOPT);
}

pub unsafe fn process_torque_import_declaration_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    process_torque_import_declaration(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_external_builtin(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    rt::local!(annotations, AnnotationSet);
    {
        rt::temp!(t, SetStringString);
        rt::temp!(t_3, [string; 2]);
        rt::temp!(t_2, SetStringString);
        annotations.construct(
            child_results,
            {
                t.p().construct();
                t.live()
            },
            {
                t_2.p().construct_with_il_initializer_list(
                    initializer_list::<string>::of(
                        ({
                            *t_3.p().m() = [
                                string::with_value(*ANNOTATION_IF.p(), rt::zeroed!(allocator<i8>)),
                                string::with_value(*ANNOTATION_IFNOT.p(), rt::zeroed!(allocator<i8>)),
                            ];
                            t_3.live()
                        })
                        .raw(),
                    ),
                    rt::zeroed!(less<string>),
                );
                t_2.live()
            },
        );
    }
    let _annotations = rt::guard(annotations);
    let enabled: bool = rt::ok!(process_if_annotation(annotations));
    let transitioning: bool = child_results.next_as_3::<bool>();
    let js_linkage: bool = child_results.next_as_3::<bool>();
    let name: Ptr<Identifier> = child_results.next_as::<Ptr<Identifier>>();
    let mut generic_parameters = rt::room!(GenericParameters);
    child_results.next_as_2(generic_parameters.p());
    let _generic_parameters = rt::guard(generic_parameters.p());
    lint_generic_parameters(generic_parameters.p());
    let mut args = rt::room!(ParameterList);
    child_results.next_as_2(args.p());
    let _args = rt::guard(args.p());
    let return_type: Ptr<TypeExpression> = child_results.next_as::<Ptr<TypeExpression>>();
    let result = make_node_external_builtin_declaration(
        transitioning,
        js_linkage,
        name,
        Ptr::to(&mut rt::scoped(ParameterList::new_copy(args.p())).0),
        return_type,
    )
    .cast::<Declaration>();
    if !generic_parameters.empty() {
        {
            rt::temp!(t, MessageBuilder);
            error_with_arg::<Ptr<[i8; 37]>, [i8; 37]>(
                t.p(),
                Ptr::new(rt::literal(b"External builtins cannot be generic.\0")),
            );
            t.live();
        }
    }
    rt::scoped!(
        vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>,
        results = vector::<Ptr<Declaration>, allocator<Ptr<Declaration>>>::new()
    );
    if enabled {
        results.push_back_copy_4(result);
    }
    *ret.m() = {
        OptionalParseResult::from_value(Ptr::to(
            &mut rt::scoped(ParseResult::new_2(Ptr::to(&mut rt::scoped(vector::new_move(results.p())).0))).0,
        ))
    };
}

pub unsafe fn make_external_builtin_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_external_builtin(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_external_runtime(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let transitioning: bool = child_results.next_as_3::<bool>();
    let name: Ptr<Identifier> = child_results.next_as::<Ptr<Identifier>>();
    let mut args = rt::room!(ParameterList);
    child_results.next_as_2(args.p());
    let _args = rt::guard(args.p());
    let return_type: Ptr<TypeExpression> = child_results.next_as::<Ptr<TypeExpression>>();
    let result = make_node_external_runtime_declaration(
        transitioning,
        name,
        Ptr::to(&mut rt::scoped(ParameterList::new_copy(args.p())).0),
        return_type,
    )
    .cast::<Declaration>();
    *ret.m() = { OptionalParseResult::from_value(Ptr::to(&mut rt::scoped(ParseResult::new(result)).0)) };
}

pub unsafe fn string_literal_unquote_action(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    *ret.m() = {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, ParseResult);
        OptionalParseResult::from_value({
            *t_3.p().m() = ParseResult::new_2::<string>({
                string_literal_unquote(t_2.p(), {
                    child_results.next_as_2::<string>(t.p());
                    t.live()
                });
                t_2.live()
            });
            t_3.live()
        })
    };
}

pub unsafe fn string_literal_unquote_action_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    string_literal_unquote_action(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_basic_type_expression(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let mut namespace_qualification = rt::room!(vector<string, allocator<string>>);
    child_results.next_as_2(namespace_qualification.p());
    let _namespace_qualification = rt::guard(namespace_qualification.p());
    let is_constexpr: bool = child_results.next_as_3::<bool>();
    let mut name = rt::room!(string);
    child_results.next_as_2(name.p());
    let _name = rt::guard(name.p());
    let mut generic_arguments = rt::room!(vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>);
    child_results.next_as_2(generic_arguments.p());
    let _generic_arguments = rt::guard(generic_arguments.p());
    let result: Ptr<TypeExpression> = {
        rt::temp!(t, vector<string, allocator<string>>);
        rt::temp!(t_2, string);
        rt::temp!(t_3, vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>);
        make_node_identifier::<BasicTypeExpression>(
            {
                *t.p().m() = vector::new_move(namespace_qualification.p());
                t.live()
            },
            make_node_identifier_string({
                if is_constexpr {
                    get_constexpr_name(t_2.p(), name.p());
                } else {
                    *t_2.p().m() = string::new_move(name.p());
                }
                t_2.live()
            }),
            {
                *t_3.p().m() = vector::new_move(generic_arguments.p());
                t_3.live()
            },
        )
        .cast()
    };
    *ret.m() = { OptionalParseResult::from_value(Ptr::to(&mut rt::scoped(ParseResult::new(result)).0)) };
}

pub unsafe fn make_basic_type_expression_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_basic_type_expression(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_function_type_expression(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let mut parameters = rt::room!(vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>);
    child_results.next_as_2(parameters.p());
    let _parameters = rt::guard(parameters.p());
    let return_type: Ptr<TypeExpression> = child_results.next_as::<Ptr<TypeExpression>>();
    let result = make_node_3::<FunctionTypeExpression, _, _>(
        Ptr::to(&mut rt::scoped(vector::new_move(parameters.p())).0),
        return_type,
    )
    .cast::<TypeExpression>();
    *ret.m() = { OptionalParseResult::from_value(Ptr::to(&mut rt::scoped(ParseResult::new(result)).0)) };
}

pub unsafe fn make_function_type_expression_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_function_type_expression(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_reference_type_expression(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let is_const: bool = child_results.next_as_3::<bool>();
    let referenced_type: Ptr<TypeExpression> = child_results.next_as::<Ptr<TypeExpression>>();
    rt::scoped!(vector<string, allocator<string>>, namespace_qualification = vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(initializer_list::<string>::of(&rt::scoped([string::with_value(*TORQUE_INTERNAL_NAMESPACE_STRING.p(), rt::zeroed!(allocator<i8>))]).0)));
    rt::scoped!(
        vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>,
        generic_arguments = vector::<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>::from_initializer_list_ptr(
            initializer_list::of(&[referenced_type])
        )
    );
    let result = make_node_identifier::<BasicTypeExpression>(
        Ptr::to(&mut rt::scoped(vector::new_move(namespace_qualification.p())).0),
        make_node_identifier_str(if is_const {
            *CONST_REFERENCE_TYPE_STRING.p()
        } else {
            *MUTABLE_REFERENCE_TYPE_STRING.p()
        }),
        Ptr::to(&mut rt::scoped(vector::new_move(generic_arguments.p())).0),
    )
    .cast::<TypeExpression>();
    *ret.m() = { OptionalParseResult::from_value(Ptr::to(&mut rt::scoped(ParseResult::new(result)).0)) };
}

pub unsafe fn make_reference_type_expression_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_reference_type_expression(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_union_type_expression(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let a: Ptr<TypeExpression> = child_results.next_as::<Ptr<TypeExpression>>();
    let b: Ptr<TypeExpression> = child_results.next_as::<Ptr<TypeExpression>>();
    let result = make_node_union_type_expression_type_expression_type_expression(a, b).cast::<TypeExpression>();
    *ret.m() = { OptionalParseResult::from_value(Ptr::to(&mut rt::scoped(ParseResult::new(result)).0)) };
}

pub unsafe fn make_union_type_expression_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_union_type_expression(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_generic_parameter(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let name: Ptr<Identifier> = child_results.next_as::<Ptr<Identifier>>();
    let constraint: optional_2<Ptr<TypeExpression>> = child_results.next_as::<optional_2<Ptr<TypeExpression>>>();
    *ret.m() = {
        OptionalParseResult::from_value(Ptr::to(
            &mut rt::scoped(ParseResult::new(GenericParameter { name, constraint })).0,
        ))
    };
}

pub unsafe fn make_generic_parameter_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_generic_parameter(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_expression_statement(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let expression: Ptr<Expression> = child_results.next_as::<Ptr<Expression>>();
    let result = make_node_expression_statement_expression(expression).cast::<Statement>();
    *ret.m() = { OptionalParseResult::from_value(Ptr::to(&mut rt::scoped(ParseResult::new(result)).0)) };
}

pub unsafe fn make_expression_statement_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_expression_statement(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_if_statement(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let is_constexpr: bool = child_results.next_as_3::<bool>();
    let condition: Ptr<Expression> = child_results.next_as::<Ptr<Expression>>();
    let if_true: Ptr<Statement> = child_results.next_as::<Ptr<Statement>>();
    let if_false: optional_2<Ptr<Statement>> = child_results.next_as::<optional_2<Ptr<Statement>>>();
    if if_false.to_bool()
        && !(!BlockStatement::dynamic_cast(if_true.cast()).is_null()
            && (!BlockStatement::dynamic_cast((*if_false.deref_mut()).cast()).is_null()
                || !IfStatement::dynamic_cast((*if_false.deref_mut()).cast()).is_null()))
    {
        {
            report_error_with_arg::<Ptr<[i8; 40]>, [i8; 40]>(Ptr::new(rt::literal(
                b"if-else statements require curly braces\0",
            )));
            return rt::nothing();
        };
    }
    if is_constexpr {
        check_not_deferred_statement(if_true);
        if if_false.to_bool() {
            check_not_deferred_statement(*if_false.deref_mut());
        }
    }
    let result =
        make_node::<IfStatement, _, _, _, _, _, _>(is_constexpr, condition, if_true, if_false).cast::<Statement>();
    *ret.m() = { OptionalParseResult::from_value(Ptr::to(&mut rt::scoped(ParseResult::new(result)).0)) };
}

pub unsafe fn make_if_statement_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_if_statement(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_enum_declaration(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let is_extern: bool = child_results.next_as_3::<bool>();
    let name_identifier: Ptr<Identifier> = child_results.next_as::<Ptr<Identifier>>();
    rt::scoped!(string, name = string::new_copy(name_identifier.value.p()));
    let base_type_expression: optional_2<Ptr<TypeExpression>> =
        child_results.next_as::<optional_2<Ptr<TypeExpression>>>();
    let mut constexpr_generates_opt = rt::room!(OptionalStringBasicString);
    child_results.next_as_optional(constexpr_generates_opt.p());
    let _constexpr_generates_opt = rt::guard(constexpr_generates_opt.p());
    let mut entries = rt::room!(vector<EnumEntry, allocator<EnumEntry>>);
    child_results.next_as_2(entries.p());
    let _entries = rt::guard(entries.p());
    let is_open: bool = child_results.next_as_3::<bool>();
    rt::local!(current_source_position, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
    current_source_position.construct(child_results.matched_input().pos.p());
    let _current_source_position = rt::guard(current_source_position);
    if !is_extern {
        {
            report_error_with_arg::<Ptr<[i8; 39]>, [i8; 39]>(Ptr::new(rt::literal(
                b"non-extern enums are not supported yet\0",
            )));
            return rt::nothing();
        };
    }
    if !is_valid_type_name(name.p()) {
        naming_convention_error_string(
            Ptr::to(&mut rt::scoped(string::with_value(c"Type".p(), rt::zeroed!(allocator<i8>))).0),
            name.p(),
            Ptr::to(&mut rt::scoped(string::with_value(c"UpperCamelCase".p(), rt::zeroed!(allocator<i8>))).0),
            *ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
        );
    }
    if constexpr_generates_opt.to_bool() && crate::lib::string::eq(constexpr_generates_opt.deref_mut(), name.p()) {
        {
            rt::temp!(t, MessageBuilder);
            lint::<41>(t.p(), Ptr::new(rt::literal(b"Unnecessary 'constexpr' clause for enum \0")), name.p());
            t.live();
        }
    }
    rt::scoped!(
        string,
        constexpr_generates = string::new_copy(if constexpr_generates_opt.to_bool() {
            constexpr_generates_opt.deref_mut()
        } else {
            name.p()
        })
    );
    let generate_nonconstexpr: bool = base_type_expression.has_value();
    rt::scoped!(
        vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>,
        result = vector::<Ptr<Declaration>, allocator<Ptr<Declaration>>>::new()
    );
    // Build non-constexpr types.
    if generate_nonconstexpr {
        // DCHECK(base_type_expression.has_value());
        if is_open {
            // For open enumerations, we define an abstract type and inherit all
            // entries' types from that:
            //   type Enum extends Base;
            //   namespace Enum {
            //     type kEntry0 extends Enum;
            //     ...
            //     type kEntryN extends Enum;
            //   }
            let type_decl: Ptr<AbstractTypeDeclaration> = make_node::<AbstractTypeDeclaration, _, _, _, _, _, _>(
                name_identifier,
                AbstractTypeFlag::None,
                base_type_expression,
                NULLOPT,
            );
            let mut name_type_expression = make_node_basic_type_expression(name_identifier).cast::<TypeExpression>();
            name_type_expression.m().pos = name_identifier.pos;
            rt::scoped!(
                vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>,
                entry_decls = vector::<Ptr<Declaration>, allocator<Ptr<Declaration>>>::new()
            );
            entry_decls.reserve_3(entries.size());
            for entry in rt::each(entries.begin_mut().__i, entries.end_mut().__i) {
                entry_decls.push_back_move_4(
                    make_node::<AbstractTypeDeclaration, _, _, _, _, Ptr<TypeExpression>, _>(
                        entry.name,
                        AbstractTypeFlag::None,
                        entry.type_.value_or(name_type_expression.p()),
                        NULLOPT,
                    )
                    .cast(),
                );
            }
            result.push_back_move_4(type_decl.cast());
            result.push_back_move_4(
                make_node_vector::<NamespaceDeclaration, _, _>(
                    Ptr::to(&mut rt::scoped(string::new_copy(name.p())).0),
                    Ptr::to(&mut rt::scoped(vector::new_move(entry_decls.p())).0),
                )
                .cast(),
            );
        } else {
            // For closed enumerations, we define abstract types for all entries and
            // define the enumeration as a union of those:
            //   namespace Enum {
            //     type kEntry0 extends Base;
            //     ...
            //     type kEntryN extends Base;
            //   }
            //   type Enum = Enum::kEntry0 | ... | Enum::kEntryN;
            let mut union_type: Ptr<TypeExpression> = Ptr::null();
            rt::scoped!(
                vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>,
                entry_decls = vector::<Ptr<Declaration>, allocator<Ptr<Declaration>>>::new()
            );
            for entry in rt::each(entries.begin_mut().__i, entries.end_mut().__i) {
                entry_decls.push_back_move_4(
                    make_node::<AbstractTypeDeclaration, _, _, _, _, Ptr<TypeExpression>, _>(
                        entry.name,
                        AbstractTypeFlag::None,
                        entry.type_.value_or(base_type_expression.deref_mut()),
                        NULLOPT,
                    )
                    .cast(),
                );
                let entry_type: Ptr<BasicTypeExpression> = make_node_identifier::<BasicTypeExpression>(
                    Ptr::to(
                        &mut rt::scoped(vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(
                            initializer_list::<string>::of(&rt::scoped([string::new_copy(name.p())]).0),
                        ))
                        .0,
                    ),
                    entry.name,
                    Ptr::to(&mut rt::scoped(vector::<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>::new()).0),
                );
                if !union_type.is_null() {
                    union_type =
                        make_node_union_type_expression_type_expression_basic_type_expression(union_type, entry_type)
                            .cast();
                } else {
                    union_type = entry_type.cast();
                }
            }
            result.push_back_move_4(
                make_node_vector::<NamespaceDeclaration, _, _>(
                    Ptr::to(&mut rt::scoped(string::new_copy(name.p())).0),
                    Ptr::to(&mut rt::scoped(vector::new_move(entry_decls.p())).0),
                )
                .cast(),
            );
            result.push_back_move_4(make_node_type_alias_declaration(name_identifier, union_type).cast());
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
        let constexpr_type_identifier: Ptr<Identifier> = {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            make_node_identifier_string({
                add_string_string_copy(
                    t_2.p(),
                    {
                        *t.p().m() = string::with_value(*CONSTEXPR_TYPE_PREFIX.p(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                    name.p(),
                );
                t_2.live()
            })
        };
        let constexpr_type_expression: Ptr<TypeExpression> = {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            make_node_basic_type_expression(make_node_identifier_string({
                add_string_string_copy(
                    t_2.p(),
                    {
                        *t.p().m() = string::with_value(*CONSTEXPR_TYPE_PREFIX.p(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                    name.p(),
                );
                t_2.live()
            }))
            .cast()
        };
        let mut base_constexpr_type_expression: optional_2<Ptr<TypeExpression>> =
            optional_2::<Ptr<TypeExpression>>::from_nullopt_t(NULLOPT);
        if base_type_expression.to_bool() {
            base_constexpr_type_expression = optional_2::<Ptr<TypeExpression>>::from_value(rt::ok!(add_constexpr(
                *base_type_expression.deref_mut()
            )));
        }
        result.push_back_move_4(
            make_node::<AbstractTypeDeclaration, _, _, optional_2<Ptr<TypeExpression>>, string, _, Ptr<string>>(
                constexpr_type_identifier,
                AbstractTypeFlag::Constexpr,
                base_constexpr_type_expression,
                Ptr::to(&mut rt::scoped(string::new_copy(constexpr_generates.p())).0),
            )
            .cast(),
        );
        let mut type_expr: Ptr<TypeExpression> = Ptr::null();
        let mut fromconstexpr_identifier: Ptr<Identifier> = Ptr::null();
        let mut fromconstexpr_parameter_identifier: Ptr<Identifier> = Ptr::null();
        let mut fromconstexpr_body: Ptr<Statement> = Ptr::null();
        if generate_nonconstexpr {
            // DCHECK(base_type_expression.has_value());
            type_expr = make_node_identifier::<BasicTypeExpression>(
                Ptr::to(&mut rt::scoped(vector::<string, allocator<string>>::new()).0),
                make_node_identifier_string(Ptr::to(&mut rt::scoped(string::new_copy(name.p())).0)),
                Ptr::to(&mut rt::scoped(vector::<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>::new()).0),
            )
            .cast();
            // return %RawDownCast<Enum>(%FromConstexpr<Base>(o)))
            fromconstexpr_identifier = make_node_identifier_str(c"FromConstexpr".p());
            fromconstexpr_parameter_identifier = make_node_identifier_str(c"o".p());
            fromconstexpr_body = make_node_return_statement_intrinsic_call_expression(make_node_ptr_vector::<IntrinsicCallExpression, _, _, _>(make_node_identifier_str(c"%RawDownCast".p()), Ptr::to(&mut rt::scoped(vector::<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>::from_initializer_list_ptr(initializer_list::of(&[type_expr]))).0), Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::from_initializer_list_ptr(initializer_list::of(&[make_node_ptr_vector::<IntrinsicCallExpression, _, _, _>(make_node_identifier_str(c"%FromConstexpr".p()), Ptr::to(&mut rt::scoped(vector::<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>::from_initializer_list_ptr(initializer_list::of(&[*base_type_expression.deref_mut()]))).0), Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::from_initializer_list_ptr(initializer_list::of(&[make_node_identifier_expression_string(Ptr::to(&mut rt::scoped(vector::<string, allocator<string>>::new()).0), fromconstexpr_parameter_identifier).cast()]))).0)).cast()]))).0))).cast();
        }
        rt::scoped!(
            EnumDescription,
            enum_description = EnumDescription::new(
                *ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
                Ptr::to(&mut rt::scoped(string::new_copy(name.p())).0),
                Ptr::to(&mut rt::scoped(string::new_copy(constexpr_generates.p())).0),
                is_open,
                Ptr::to(&mut rt::scoped(vector::<EnumDescriptionEntry, allocator<EnumDescriptionEntry>>::new()).0)
            )
        );
        rt::scoped!(
            vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>,
            entry_decls = vector::<Ptr<Declaration>, allocator<Ptr<Declaration>>>::new()
        );
        for entry in rt::each(entries.begin_mut().__i, entries.end_mut().__i) {
            rt::scoped!(string, entry_name = string::new_copy(entry.name.value.p()));
            let mut entry_constexpr_type = rt::room!(string);
            add_str_copy(entry_constexpr_type.p(), *CONSTEXPR_TYPE_PREFIX.p(), entry_name.p());
            let _entry_constexpr_type = rt::guard(entry_constexpr_type.p());
            rt::scoped!(string, alias_entry = string::new());
            if entry.alias_entry.to_bool() {
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    alias_entry.assign_move({
                        add_string_string_copy(
                            t_2.p(),
                            {
                                add_string_copy(t.p(), constexpr_generates.p(), c"::".p());
                                t.live()
                            },
                            entry.alias_entry.deref(),
                        );
                        t_2.live()
                    });
                }
            }
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                enum_description.entries.emplace_back_enum_description_entry(
                    {
                        add_string_string_copy(
                            t_2.p(),
                            {
                                add_string_copy(t.p(), constexpr_generates.p(), c"::".p());
                                t.live()
                            },
                            entry_name.p(),
                        );
                        t_2.live()
                    },
                    alias_entry.p(),
                );
            }
            entry_decls.push_back_move_4(
                make_node::<AbstractTypeDeclaration, Ptr<Identifier>, _, Ptr<TypeExpression>, string, _, Ptr<string>>(
                    make_node_identifier_string(Ptr::to(&mut rt::scoped(string::new_copy(entry_constexpr_type.p())).0)),
                    AbstractTypeFlag::Constexpr,
                    constexpr_type_expression,
                    Ptr::to(&mut rt::scoped(string::new_copy(constexpr_generates.p())).0),
                )
                .cast(),
            );
            let generate_typed_constant: bool = entry.type_.has_value();
            if generate_typed_constant {
                // namespace Enum {
                //   const constexpr_constant_kEntry0: constexpr kEntry0 constexpr
                //       'Enum::kEntry0';
                //   const kEntry0 = %RawDownCast<T, Base>(
                //       FromConstexpr<Enum>(constexpr_constant_kEntry0));
                // }
                if !generate_nonconstexpr {
                    {
                        rt::temp!(t, MessageBuilder);
                        ({
                            error_with_arg::<Ptr<[i8; 73]>, [i8; 73]>(
                                t.p(),
                                Ptr::new(rt::literal(
                                    b"Enum constants with custom types require an enum with an extends clause.\0",
                                )),
                            );
                            t.live()
                        })
                        .position((*entry.type_.deref()).pos);
                    }
                }
                let constexpr_constant_name: Ptr<Identifier> = {
                    rt::temp!(t, string);
                    make_node_identifier_string({
                        add_str_copy(t.p(), c"constexpr constant ".p(), entry_name.p());
                        t.live()
                    })
                };
                {
                    rt::temp!(t, vector<string, allocator<string>>);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>);
                    rt::temp!(t_4, string);
                    rt::temp!(t_5, string);
                    entry_decls.push_back_move_4(
                        make_node_extern_const_declaration(
                            constexpr_constant_name,
                            make_node_identifier::<BasicTypeExpression>(
                                {
                                    *t.p().m() = vector::new();
                                    t.live()
                                },
                                make_node_identifier_string({
                                    *t_2.p().m() = string::new_copy(entry_constexpr_type.p());
                                    t_2.live()
                                }),
                                {
                                    *t_3.p().m() = vector::new();
                                    t_3.live()
                                },
                            ),
                            {
                                add_string_string_copy(
                                    t_5.p(),
                                    {
                                        add_string_copy(t_4.p(), constexpr_generates.p(), c"::".p());
                                        t_4.live()
                                    },
                                    entry_name.p(),
                                );
                                t_5.live()
                            },
                        )
                        .cast(),
                    );
                }
                entry_decls.push_back_move_4(make_node_const_declaration(entry.name, *entry.type_.deref(), make_node_ptr_vector::<IntrinsicCallExpression, _, _, _>(make_node_identifier_str(c"%RawDownCast".p()), Ptr::to(&mut rt::scoped(vector::<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>::from_initializer_list_ptr(initializer_list::of(&[*entry.type_.deref(), *base_type_expression.deref_mut()]))).0), Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::from_initializer_list_ptr(initializer_list::<Ptr<Expression>>::of(&[rt::ok!(make_call_identifier(make_node_identifier_str(c"FromConstexpr".p()), Ptr::to(&mut rt::scoped(vector::<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>::from_initializer_list_ptr(initializer_list::of(&[type_expr]))).0), Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::from_initializer_list_ptr(initializer_list::of(&[make_node_identifier_expression_string(Ptr::to(&mut rt::scoped(vector::<string, allocator<string>>::new()).0), constexpr_constant_name).cast()]))).0), Ptr::to(&mut rt::scoped(vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()).0)))]))).0))).cast());
            } else {
                // namespace Enum {
                //   const kEntry0: constexpr kEntry0 constexpr 'Enum::kEntry0';
                // }
                {
                    rt::temp!(t, vector<string, allocator<string>>);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>);
                    rt::temp!(t_4, string);
                    rt::temp!(t_5, string);
                    entry_decls.push_back_move_4(
                        make_node_extern_const_declaration(
                            entry.name,
                            make_node_identifier::<BasicTypeExpression>(
                                {
                                    *t.p().m() = vector::new();
                                    t.live()
                                },
                                make_node_identifier_string({
                                    *t_2.p().m() = string::new_copy(entry_constexpr_type.p());
                                    t_2.live()
                                }),
                                {
                                    *t_3.p().m() = vector::new();
                                    t_3.live()
                                },
                            ),
                            {
                                add_string_string_copy(
                                    t_5.p(),
                                    {
                                        add_string_copy(t_4.p(), constexpr_generates.p(), c"::".p());
                                        t_4.live()
                                    },
                                    entry_name.p(),
                                );
                                t_5.live()
                            },
                        )
                        .cast(),
                    );
                }
            }
            // FromConstexpr<Enum, Enum::constexpr kEntry0>(
            //   : Enum::constexpr kEntry0): Enum
            if generate_nonconstexpr {
                let entry_constexpr_type_expr = make_node_identifier::<BasicTypeExpression>(
                    Ptr::to(
                        &mut rt::scoped(vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(
                            initializer_list::<string>::of(&rt::scoped([string::new_copy(name.p())]).0),
                        ))
                        .0,
                    ),
                    make_node_identifier_string(Ptr::to(&mut rt::scoped(string::new_copy(entry_constexpr_type.p())).0)),
                    Ptr::to(&mut rt::scoped(vector::<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>::new()).0),
                )
                .cast::<TypeExpression>();
                rt::scoped!(ParameterList, parameters = ParameterList::new());
                parameters.names.push_back_copy_4(fromconstexpr_parameter_identifier);
                parameters.types.push_back_copy_4(entry_constexpr_type_expr);
                result.push_back_move_4(make_node_specialization_declaration(false, fromconstexpr_identifier, Ptr::to(&mut rt::scoped(vector::<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>::from_initializer_list_ptr(initializer_list::of(&[type_expr, entry_constexpr_type_expr]))).0), Ptr::to(&mut rt::scoped(ParameterList::new_move(parameters.p())).0), type_expr, Ptr::to(&mut rt::scoped(LabelAndTypesVector::new()).0), fromconstexpr_body).cast());
            }
        }
        result.push_back_move_4(
            make_node_vector::<NamespaceDeclaration, _, _>(
                Ptr::to(&mut rt::scoped(string::new_copy(name.p())).0),
                Ptr::to(&mut rt::scoped(vector::new_move(entry_decls.p())).0),
            )
            .cast(),
        );
        ContextualVariable::<CurrentAst, Ast>::get()
            .add_enum_description(Ptr::to(&mut rt::scoped(EnumDescription::new_move(enum_description.p())).0));
    }
    *ret.m() = {
        OptionalParseResult::from_value(Ptr::to(
            &mut rt::scoped(ParseResult::new_2(Ptr::to(&mut rt::scoped(vector::new_move(result.p())).0))).0,
        ))
    };
}

pub unsafe fn make_enum_declaration_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_enum_declaration(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_typeswitch_statement(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let expression: Ptr<Expression> = child_results.next_as::<Ptr<Expression>>();
    let mut cases = rt::room!(vector<TypeswitchCase, allocator<TypeswitchCase>>);
    child_results.next_as_2(cases.p());
    let _cases = rt::guard(cases.p());
    rt::local!(matched_input_current_source_position, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
    matched_input_current_source_position.construct(child_results.matched_input().pos.p());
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

    let mut current_block: Ptr<BlockStatement> = make_node_block_statement();
    let result = current_block.cast::<Statement>();
    {
        rt::local!(current_source_position, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
        current_source_position.construct(expression.pos.p());
        let _current_source_position = rt::guard(current_source_position);
        current_block.statements.push_back_move_4(
            make_node::<VarDeclarationStatement, _, Ptr<Identifier>, _, _, _, _>(
                true,
                make_node_identifier_str(c"__value".p()),
                NULLOPT,
                expression,
            )
            .cast(),
        );
    }
    let mut accumulated_types = Ptr::<TypeExpression>::null();
    let mut i: usize = 0;
    while i < cases.size() {
        {
            rt::local!(current_source_position, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
            current_source_position.construct(cases.index_mut(i).pos.p());
            let _current_source_position = rt::guard(current_source_position);
            let mut value = make_node_identifier_expression_identifier(make_node_identifier_str(c"__value".p()))
                .cast::<Expression>();
            if i >= 1 {
                value = make_node_assume_type_impossible_expression(accumulated_types, value).cast();
            }
            let case_block: Ptr<BlockStatement> = if i < cases.size().wrapping_sub(1) {
                value = rt::ok!(make_call_identifier(
                    make_node_identifier_str(c"Cast".p()),
                    Ptr::to(
                        &mut rt::scoped(
                            vector::<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>::from_initializer_list_ptr(
                                initializer_list::of(&[cases.index_mut(i).type_])
                            )
                        )
                        .0
                    ),
                    Ptr::to(
                        &mut rt::scoped(
                            vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::from_initializer_list_ptr(
                                initializer_list::of(&[value])
                            )
                        )
                        .0
                    ),
                    Ptr::to(
                        &mut rt::scoped(
                            vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::from_initializer_list_ptr(
                                initializer_list::of(&[make_node_expression_statement_ptr::<IdentifierExpression>(
                                    make_node_identifier_expression_identifier(make_node_identifier_str(
                                        *NEXT_CASE_LABEL_NAME.p()
                                    ))
                                )
                                .cast()])
                            )
                        )
                        .0
                    )
                ));
                make_node_block_statement()
            } else {
                current_block
            };
            let mut name: Ptr<Identifier> = if cases.index_mut(i).name.to_bool() {
                *cases.index_mut(i).name.deref_mut()
            } else {
                make_node_identifier_str(c"__case_value".p())
            };
            if cases.index_mut(i).name.to_bool() {
                name = *cases.index_mut(i).name.deref_mut();
            }
            case_block.statements.push_back_move_4(
                make_node::<VarDeclarationStatement, _, _, _, _, _, _>(true, name, cases.index_mut(i).type_, value)
                    .cast(),
            );
            case_block.statements.push_back_copy_4(cases.index_mut(i).block);
            if i < cases.size().wrapping_sub(1) {
                let next_block: Ptr<BlockStatement> = make_node_block_statement();
                {
                    rt::temp!(t, ParameterList);
                    current_block.statements.push_back_move_4(
                        make_node_expression_statement_ptr::<TryLabelExpression>(
                            make_node_try_label_expression_statement_expression(
                                make_node_statement_expression_block_statement(case_block),
                                make_node::<TryHandler, _, Ptr<Identifier>, _, _, Ptr<ParameterList>, _>(
                                    HandlerKind::Label,
                                    make_node_identifier_str(*NEXT_CASE_LABEL_NAME.p()),
                                    {
                                        ParameterList::empty(t.p());
                                        t.live()
                                    },
                                    next_block,
                                ),
                            ),
                        )
                        .cast(),
                    );
                }
                current_block = next_block;
            }
            accumulated_types = if i > 0 {
                make_node_union_type_expression_type_expression_type_expression(
                    accumulated_types,
                    cases.index_mut(i).type_,
                )
                .cast()
            } else {
                cases.index_mut(i).type_
            };
        }
        i += 1;
    }
    *ret.m() = { OptionalParseResult::from_value(Ptr::to(&mut rt::scoped(ParseResult::new(result)).0)) };
}

pub unsafe fn make_typeswitch_statement_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_typeswitch_statement(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_typeswitch_case(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let name: optional_2<Ptr<Identifier>> = child_results.next_as::<optional_2<Ptr<Identifier>>>();
    let type_: Ptr<TypeExpression> = child_results.next_as::<Ptr<TypeExpression>>();
    let block: Ptr<Statement> = child_results.next_as::<Ptr<Statement>>();
    *ret.m() = {
        OptionalParseResult::from_value(Ptr::to(
            &mut rt::scoped(ParseResult::new(TypeswitchCase {
                pos: child_results.matched_input().pos,
                name,
                type_,
                block,
            }))
            .0,
        ))
    };
}

pub unsafe fn make_typeswitch_case_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_typeswitch_case(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_while_statement(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let condition: Ptr<Expression> = child_results.next_as::<Ptr<Expression>>();
    let body: Ptr<Statement> = child_results.next_as::<Ptr<Statement>>();
    let result = make_node_while_statement(condition, body).cast::<Statement>();
    check_not_deferred_statement(result);
    *ret.m() = { OptionalParseResult::from_value(Ptr::to(&mut rt::scoped(ParseResult::new(result)).0)) };
}

pub unsafe fn make_while_statement_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_while_statement(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_return_statement(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let value: optional_2<Ptr<Expression>> = child_results.next_as::<optional_2<Ptr<Expression>>>();
    let result = make_node_return_statement_expression_optional(value).cast::<Statement>();
    *ret.m() = { OptionalParseResult::from_value(Ptr::to(&mut rt::scoped(ParseResult::new(result)).0)) };
}

pub unsafe fn make_return_statement_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_return_statement(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_tail_call_statement(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let value: Ptr<Expression> = child_results.next_as::<Ptr<Expression>>();
    let result = make_node_tail_call_statement(CallExpression::cast(value.cast())).cast::<Statement>();
    *ret.m() = { OptionalParseResult::from_value(Ptr::to(&mut rt::scoped(ParseResult::new(result)).0)) };
}

pub unsafe fn make_tail_call_statement_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_tail_call_statement(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_var_declaration_statement(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let kind: Ptr<Identifier> = child_results.next_as::<Ptr<Identifier>>();
    let const_qualified: bool = eq_str(kind.value.p(), c"const".p());
    let name: Ptr<Identifier> = child_results.next_as::<Ptr<Identifier>>();
    if !is_lower_camel_case(name.value.to_basic_string_view()) {
        naming_convention_error(
            Ptr::to(&mut rt::scoped(string::with_value(c"Variable".p(), rt::zeroed!(allocator<i8>))).0),
            name,
            Ptr::to(&mut rt::scoped(string::with_value(c"lowerCamelCase".p(), rt::zeroed!(allocator<i8>))).0),
        );
    }
    let type_: optional_2<Ptr<TypeExpression>> = child_results.next_as::<optional_2<Ptr<TypeExpression>>>();
    let mut initializer: optional_2<Ptr<Expression>> = optional_2::<Ptr<Expression>>::new();
    if child_results.has_next() {
        initializer = optional_2::<Ptr<Expression>>::from_value(child_results.next_as::<Ptr<Expression>>());
    }
    if !initializer.to_bool() && !type_.to_bool() {
        {
            report_error_with_arg::<Ptr<[i8; 31]>, [i8; 31]>(Ptr::new(rt::literal(
                b"Declaration is missing a type.\0",
            )));
            return rt::nothing();
        };
    }
    let result = make_node::<VarDeclarationStatement, _, _, _, _, _, _>(const_qualified, name, type_, initializer)
        .cast::<Statement>();
    *ret.m() = { OptionalParseResult::from_value(Ptr::to(&mut rt::scoped(ParseResult::new(result)).0)) };
}

pub unsafe fn make_var_declaration_statement_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_var_declaration_statement(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_break_statement(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let result = make_node_2::<BreakStatement>().cast::<Statement>();
    *ret.m() = { OptionalParseResult::from_value(Ptr::to(&mut rt::scoped(ParseResult::new(result)).0)) };
}

pub unsafe fn make_break_statement_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_break_statement(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_continue_statement(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let result = make_node_2::<ContinueStatement>().cast::<Statement>();
    *ret.m() = { OptionalParseResult::from_value(Ptr::to(&mut rt::scoped(ParseResult::new(result)).0)) };
}

pub unsafe fn make_continue_statement_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_continue_statement(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_goto_statement(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let label: Ptr<Identifier> = child_results.next_as::<Ptr<Identifier>>();
    let mut arguments = rt::room!(vector<Ptr<Expression>, allocator<Ptr<Expression>>>);
    child_results.next_as_2(arguments.p());
    let _arguments = rt::guard(arguments.p());
    let result = make_node_goto_statement(label, Ptr::to(&mut rt::scoped(vector::new_move(arguments.p())).0))
        .cast::<Statement>();
    *ret.m() = { OptionalParseResult::from_value(Ptr::to(&mut rt::scoped(ParseResult::new(result)).0)) };
}

pub unsafe fn make_goto_statement_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_goto_statement(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_block_statement(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let deferred: bool = child_results.next_as_3::<bool>();
    let mut statements = rt::room!(vector<Ptr<Statement>, allocator<Ptr<Statement>>>);
    child_results.next_as_2(statements.p());
    let _statements = rt::guard(statements.p());
    for statement in rt::values(statements.begin_mut().__i, statements.end_mut().__i) {
        check_not_deferred_statement(statement);
    }
    let result = make_node_vector_2::<BlockStatement, _, _>(
        deferred,
        Ptr::to(&mut rt::scoped(vector::new_move(statements.p())).0),
    )
    .cast::<Statement>();
    *ret.m() = { OptionalParseResult::from_value(Ptr::to(&mut rt::scoped(ParseResult::new(result)).0)) };
}

pub unsafe fn make_block_statement_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_block_statement(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_try_label_expression(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let try_block: Ptr<Statement> = child_results.next_as::<Ptr<Statement>>();
    check_not_deferred_statement(try_block);
    let mut result = try_block;
    let mut handlers = rt::room!(vector<Ptr<TryHandler>, allocator<Ptr<TryHandler>>>);
    child_results.next_as_2(handlers.p());
    let _handlers = rt::guard(handlers.p());
    if handlers.empty() {
        {
            rt::temp!(t, MessageBuilder);
            error_with_arg::<Ptr<[i8; 52]>, [i8; 52]>(
                t.p(),
                Ptr::new(rt::literal(b"Try blocks without catch or label don't make sense.\0")),
            );
            t.live();
        }
    }
    let mut i: usize = 0;
    while i < handlers.size() {
        if i != 0 && matches!((*handlers.index_mut(i)).handler_kind, HandlerKind::Catch) {
            {
                rt::temp!(t, MessageBuilder);
                ({
                    error_with_arg::<Ptr<[i8; 153]>, [i8; 153]>(t.p(), Ptr::new(rt::literal(b"A catch handler always has to be first, before any label handler, to avoid ambiguity about whether it catches exceptions from preceding handlers or not.\0")));
                    t.live()
                }).position((*handlers.index_mut(i)).pos);
            }
        }
        result = make_node_expression_statement_ptr::<TryLabelExpression>(
            make_node_try_label_expression_statement_expression(
                make_node_statement_expression_statement(result),
                *handlers.index_mut(i),
            ),
        )
        .cast();
        i += 1;
    }
    *ret.m() = { OptionalParseResult::from_value(Ptr::to(&mut rt::scoped(ParseResult::new(result)).0)) };
}

pub unsafe fn make_try_label_expression_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_try_label_expression(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_for_loop_statement(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let var_decl: optional_2<Ptr<Statement>> = child_results.next_as::<optional_2<Ptr<Statement>>>();
    let test: optional_2<Ptr<Expression>> = child_results.next_as::<optional_2<Ptr<Expression>>>();
    let action: optional_2<Ptr<Expression>> = child_results.next_as::<optional_2<Ptr<Expression>>>();
    let action_stmt: optional_2<Ptr<Statement>> = optional_2::<Ptr<Statement>>::new();
    if action.to_bool() {
        action_stmt.assign_value::<ExpressionStatement>(make_node_expression_statement_expression(*action.deref_mut()));
    }
    let body: Ptr<Statement> = child_results.next_as::<Ptr<Statement>>();
    check_not_deferred_statement(body);
    let result = make_node::<ForLoopStatement, _, _, _, _, _, _>(var_decl, test, action_stmt, body).cast::<Statement>();
    *ret.m() = { OptionalParseResult::from_value(Ptr::to(&mut rt::scoped(ParseResult::new(result)).0)) };
}

pub unsafe fn make_for_loop_statement_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_for_loop_statement(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_label_block(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let label: Ptr<Identifier> = child_results.next_as::<Ptr<Identifier>>();
    if !is_upper_camel_case(label.value.to_basic_string_view()) {
        naming_convention_error(
            Ptr::to(&mut rt::scoped(string::with_value(c"Label".p(), rt::zeroed!(allocator<i8>))).0),
            label,
            Ptr::to(&mut rt::scoped(string::with_value(c"UpperCamelCase".p(), rt::zeroed!(allocator<i8>))).0),
        );
    }
    let mut parameters = rt::room!(ParameterList);
    child_results.next_as_2(parameters.p());
    let _parameters = rt::guard(parameters.p());
    let body: Ptr<Statement> = child_results.next_as::<Ptr<Statement>>();
    let result: Ptr<TryHandler> = make_node::<TryHandler, _, _, _, _, Ptr<ParameterList>, _>(
        HandlerKind::Label,
        label,
        Ptr::to(&mut rt::scoped(ParameterList::new_move(parameters.p())).0),
        body,
    );
    *ret.m() = { OptionalParseResult::from_value(Ptr::to(&mut rt::scoped(ParseResult::new(result)).0)) };
}

pub unsafe fn make_label_block_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_label_block(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_catch_block(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let mut parameter_names = rt::room!(vector<string, allocator<string>>);
    child_results.next_as_2(parameter_names.p());
    let _parameter_names = rt::guard(parameter_names.p());
    let body: Ptr<Statement> = child_results.next_as::<Ptr<Statement>>();
    for variable in rt::each(parameter_names.begin_mut().__i, parameter_names.end_mut().__i) {
        if !is_lower_camel_case(variable.to_basic_string_view()) {
            naming_convention_error_string(
                Ptr::to(&mut rt::scoped(string::with_value(c"Exception".p(), rt::zeroed!(allocator<i8>))).0),
                variable,
                Ptr::to(&mut rt::scoped(string::with_value(c"lowerCamelCase".p(), rt::zeroed!(allocator<i8>))).0),
                *ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            );
        }
    }
    if parameter_names.size() != 2 {
        {
            report_error_with_arg::<Ptr<[i8; 131]>, [i8; 131]>(Ptr::new(rt::literal(b"A catch clause needs to have exactly two parameters: The exception and the message. How about: \"catch (exception, message) { ...\".\0")));
            return rt::nothing();
        };
    }
    rt::scoped!(ParameterList, parameters = ParameterList::new());
    parameters.names.push_back_move_4(make_node_identifier_string(Ptr::to(
        &mut rt::scoped(string::new_copy(parameter_names.index_mut(0))).0,
    )));
    parameters.types.push_back_move_4(
        make_node_identifier::<BasicTypeExpression>(
            Ptr::to(&mut rt::scoped(vector::<string, allocator<string>>::new()).0),
            make_node_identifier_str(c"JSAny".p()),
            Ptr::to(&mut rt::scoped(vector::<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>::new()).0),
        )
        .cast(),
    );
    parameters.names.push_back_move_4(make_node_identifier_string(Ptr::to(
        &mut rt::scoped(string::new_copy(parameter_names.index_mut(1))).0,
    )));
    parameters.types.push_back_move_4(
        make_node_union_type_expression_basic_type_expression(
            make_node_identifier::<BasicTypeExpression>(
                Ptr::to(&mut rt::scoped(vector::<string, allocator<string>>::new()).0),
                make_node_identifier_str(c"JSMessageObject".p()),
                Ptr::to(&mut rt::scoped(vector::<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>::new()).0),
            ),
            make_node_identifier::<BasicTypeExpression>(
                Ptr::to(&mut rt::scoped(vector::<string, allocator<string>>::new()).0),
                make_node_identifier_str(c"TheHole".p()),
                Ptr::to(&mut rt::scoped(vector::<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>::new()).0),
            ),
        )
        .cast(),
    );
    parameters.has_varargs = false;
    let result: Ptr<TryHandler> = make_node::<TryHandler, _, Ptr<Identifier>, _, _, Ptr<ParameterList>, _>(
        HandlerKind::Catch,
        make_node_identifier_str(*CATCH_LABEL_NAME.p()),
        Ptr::to(&mut rt::scoped(ParameterList::new_move(parameters.p())).0),
        body,
    );
    *ret.m() = { OptionalParseResult::from_value(Ptr::to(&mut rt::scoped(ParseResult::new(result)).0)) };
}

pub unsafe fn make_catch_block_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_catch_block(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_expression_with_source(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let e: Ptr<Expression> = child_results.next_as::<Ptr<Expression>>();
    *ret.m() = {
        rt::temp!(t, ExpressionWithSource);
        rt::temp!(t_2, ParseResult);
        OptionalParseResult::from_value({
            *t_2.p().m() = ParseResult::new_2::<ExpressionWithSource>({
                let v = t.p();
                v.m().expression = e;
                child_results.matched_input().to_string(v.source.p());
                t.live()
            });
            t_2.live()
        })
    };
}

pub unsafe fn make_expression_with_source_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_expression_with_source(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_identifier(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let mut name = rt::room!(string);
    child_results.next_as_2(name.p());
    let _name = rt::guard(name.p());
    let result: Ptr<Identifier> = make_node_identifier_string(Ptr::to(&mut rt::scoped(string::new_move(name.p())).0));
    *ret.m() = { OptionalParseResult::from_value(Ptr::to(&mut rt::scoped(ParseResult::new(result)).0)) };
}

pub unsafe fn make_identifier_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_identifier(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_identifier_from_matched_input(
    ret: Ptr<OptionalParseResult>,
    child_results: Ptr<ParseResultIterator>,
) {
    *ret.m() = {
        rt::temp!(t, string);
        rt::temp!(t_2, ParseResult);
        OptionalParseResult::from_value({
            *t_2.p().m() = ParseResult::new::<Ptr<Identifier>>(make_node_identifier_string({
                child_results.matched_input().to_string(t.p());
                t.live()
            }));
            t_2.live()
        })
    };
}

pub unsafe fn make_identifier_from_matched_input_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_identifier_from_matched_input(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_right_shift_identifier(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let mut str_ = rt::room!(string);
    child_results.matched_input().to_string(str_.p());
    let _str = rt::guard(str_.p());
    for character in rt::values(str_.begin_mut().__i, str_.end_mut().__i) {
        if character as u8 != b'>' {
            {
                report_error_with_arg::<Ptr<[i8; 53]>, [i8; 53]>(Ptr::new(rt::literal(
                    b"right-shift operators may not contain any whitespace\0",
                )));
                return rt::nothing();
            };
        }
    }
    *ret.m() = {
        OptionalParseResult::from_value(Ptr::to(
            &mut rt::scoped(ParseResult::new::<Ptr<Identifier>>(make_node_identifier_string(Ptr::to(
                &mut rt::scoped(string::new_copy(str_.p())).0,
            ))))
            .0,
        ))
    };
}

pub unsafe fn make_right_shift_identifier_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_right_shift_identifier(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_namespace_qualification(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let global_namespace: bool = child_results.next_as_3::<bool>();
    let mut namespace_qualification = rt::room!(vector<string, allocator<string>>);
    child_results.next_as_2(namespace_qualification.p());
    let _namespace_qualification = rt::guard(namespace_qualification.p());
    if global_namespace {
        namespace_qualification.insert_string(
            __wrap_iter::from_ptr(namespace_qualification.begin_mut()),
            Ptr::to(&mut rt::scoped(string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>))).0),
        );
    }
    *ret.m() = {
        OptionalParseResult::from_value(Ptr::to(
            &mut rt::scoped(ParseResult::new_2(Ptr::to(
                &mut rt::scoped(vector::new_move(namespace_qualification.p())).0,
            )))
            .0,
        ))
    };
}

pub unsafe fn make_namespace_qualification_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_namespace_qualification(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_identifier_expression(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let mut namespace_qualification = rt::room!(vector<string, allocator<string>>);
    child_results.next_as_2(namespace_qualification.p());
    let _namespace_qualification = rt::guard(namespace_qualification.p());
    let name: Ptr<Identifier> = child_results.next_as::<Ptr<Identifier>>();
    let mut generic_arguments = rt::room!(vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>);
    child_results.next_as_2(generic_arguments.p());
    let _generic_arguments = rt::guard(generic_arguments.p());
    let result = make_node_identifier::<IdentifierExpression>(
        Ptr::to(&mut rt::scoped(vector::new_move(namespace_qualification.p())).0),
        name,
        Ptr::to(&mut rt::scoped(vector::new_move(generic_arguments.p())).0),
    )
    .cast::<Expression>();
    *ret.m() = { OptionalParseResult::from_value(Ptr::to(&mut rt::scoped(ParseResult::new(result)).0)) };
}

pub unsafe fn make_identifier_expression_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_identifier_expression(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_field_access_expression(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let object: Ptr<Expression> = child_results.next_as::<Ptr<Expression>>();
    let field: Ptr<Identifier> = child_results.next_as::<Ptr<Identifier>>();
    let result = make_node_field_access_expression(object, field).cast::<Expression>();
    *ret.m() = { OptionalParseResult::from_value(Ptr::to(&mut rt::scoped(ParseResult::new(result)).0)) };
}

pub unsafe fn make_field_access_expression_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_field_access_expression(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_reference_field_access_expression(
    ret: Ptr<OptionalParseResult>,
    child_results: Ptr<ParseResultIterator>,
) {
    let object: Ptr<Expression> = child_results.next_as::<Ptr<Expression>>();
    let field: Ptr<Identifier> = child_results.next_as::<Ptr<Identifier>>();
    // `a->b` is equivalent to `(*a).b`.
    let deref = make_node_dereference_expression(object).cast::<Expression>();
    let result = make_node_field_access_expression(deref, field).cast::<Expression>();
    *ret.m() = { OptionalParseResult::from_value(Ptr::to(&mut rt::scoped(ParseResult::new(result)).0)) };
}

pub unsafe fn make_reference_field_access_expression_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_reference_field_access_expression(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_element_access_expression(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let object: Ptr<Expression> = child_results.next_as::<Ptr<Expression>>();
    let field: Ptr<Expression> = child_results.next_as::<Ptr<Expression>>();
    let result = make_node_element_access_expression_expression(object, field).cast::<Expression>();
    *ret.m() = { OptionalParseResult::from_value(Ptr::to(&mut rt::scoped(ParseResult::new(result)).0)) };
}

pub unsafe fn make_element_access_expression_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_element_access_expression(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_dereference_expression(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let reference: Ptr<Expression> = child_results.next_as::<Ptr<Expression>>();
    let result = make_node_dereference_expression(reference).cast::<Expression>();
    *ret.m() = { OptionalParseResult::from_value(Ptr::to(&mut rt::scoped(ParseResult::new(result)).0)) };
}

pub unsafe fn make_dereference_expression_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_dereference_expression(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_struct_expression(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let type_: Ptr<TypeExpression> = child_results.next_as::<Ptr<TypeExpression>>();
    let mut initializers = rt::room!(vector<NameAndExpression, allocator<NameAndExpression>>);
    child_results.next_as_2(initializers.p());
    let _initializers = rt::guard(initializers.p());
    let result = make_node_vector_2::<StructExpression, _, _>(
        type_,
        Ptr::to(&mut rt::scoped(vector::new_move(initializers.p())).0),
    )
    .cast::<Expression>();
    *ret.m() = { OptionalParseResult::from_value(Ptr::to(&mut rt::scoped(ParseResult::new(result)).0)) };
}

pub unsafe fn make_struct_expression_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_struct_expression(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_assignment_expression(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let location: Ptr<Expression> = child_results.next_as::<Ptr<Expression>>();
    let mut op = rt::room!(OptionalStringBasicString);
    child_results.next_as_optional(op.p());
    let _op = rt::guard(op.p());
    let value: Ptr<Expression> = child_results.next_as::<Ptr<Expression>>();
    let result: Ptr<Expression> = {
        rt::temp!(t, OptionalStringBasicString);
        make_node_ptr_2::<AssignmentExpression, OptionalStringBasicString, _, _>(
            location,
            {
                t.p().construct_move_optional_move(op.p());
                t.live()
            },
            value,
        )
        .cast()
    };
    *ret.m() = { OptionalParseResult::from_value(Ptr::to(&mut rt::scoped(ParseResult::new(result)).0)) };
}

pub unsafe fn make_assignment_expression_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_assignment_expression(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_floating_point_literal_expression(
    ret: Ptr<OptionalParseResult>,
    child_results: Ptr<ParseResultIterator>,
) {
    let value: f64 = child_results.next_as::<f64>();
    let result = make_node_floating_point_literal_expression(value).cast::<Expression>();
    *ret.m() = { OptionalParseResult::from_value(Ptr::to(&mut rt::scoped(ParseResult::new(result)).0)) };
}

pub unsafe fn make_floating_point_literal_expression_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_floating_point_literal_expression(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_integer_literal_expression(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let value: IntegerLiteral = child_results.next_as::<IntegerLiteral>();
    let result = make_node_integer_literal_expression(value).cast::<Expression>();
    *ret.m() = { OptionalParseResult::from_value(Ptr::to(&mut rt::scoped(ParseResult::new(result)).0)) };
}

pub unsafe fn make_integer_literal_expression_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_integer_literal_expression(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_string_literal_expression(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let mut literal = rt::room!(string);
    child_results.next_as_2(literal.p());
    let _literal = rt::guard(literal.p());
    let result = make_node_string_literal_expression(Ptr::to(&mut rt::scoped(string::new_move(literal.p())).0))
        .cast::<Expression>();
    *ret.m() = { OptionalParseResult::from_value(Ptr::to(&mut rt::scoped(ParseResult::new(result)).0)) };
}

pub unsafe fn make_string_literal_expression_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_string_literal_expression(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_increment_decrement_expression_postfix(
    ret: Ptr<OptionalParseResult>,
    child_results: Ptr<ParseResultIterator>,
) {
    let location: Ptr<Expression> = child_results.next_as::<Ptr<Expression>>();
    let op: IncrementDecrementOperator = child_results.next_as_3::<IncrementDecrementOperator>();
    let result = make_node_ptr::<IncrementDecrementExpression, _, _, _>(location, op, true).cast::<Expression>();
    *ret.m() = { OptionalParseResult::from_value(Ptr::to(&mut rt::scoped(ParseResult::new(result)).0)) };
}

pub unsafe fn make_increment_decrement_expression_postfix_plain(
    p0: *mut OptionalParseResult,
    p1: *mut ParseResultIterator,
) {
    make_increment_decrement_expression_postfix(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_increment_decrement_expression_prefix(
    ret: Ptr<OptionalParseResult>,
    child_results: Ptr<ParseResultIterator>,
) {
    let op: IncrementDecrementOperator = child_results.next_as_3::<IncrementDecrementOperator>();
    let location: Ptr<Expression> = child_results.next_as::<Ptr<Expression>>();
    let result = make_node_ptr::<IncrementDecrementExpression, _, _, _>(location, op, false).cast::<Expression>();
    *ret.m() = { OptionalParseResult::from_value(Ptr::to(&mut rt::scoped(ParseResult::new(result)).0)) };
}

pub unsafe fn make_increment_decrement_expression_prefix_plain(
    p0: *mut OptionalParseResult,
    p1: *mut ParseResultIterator,
) {
    make_increment_decrement_expression_prefix(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_logical_or_expression(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let left: Ptr<Expression> = child_results.next_as::<Ptr<Expression>>();
    let right: Ptr<Expression> = child_results.next_as::<Ptr<Expression>>();
    let result = make_node_logical_or_expression(left, right).cast::<Expression>();
    *ret.m() = { OptionalParseResult::from_value(Ptr::to(&mut rt::scoped(ParseResult::new(result)).0)) };
}

pub unsafe fn make_logical_or_expression_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_logical_or_expression(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_logical_and_expression(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let left: Ptr<Expression> = child_results.next_as::<Ptr<Expression>>();
    let right: Ptr<Expression> = child_results.next_as::<Ptr<Expression>>();
    let result = make_node_logical_and_expression(left, right).cast::<Expression>();
    *ret.m() = { OptionalParseResult::from_value(Ptr::to(&mut rt::scoped(ParseResult::new(result)).0)) };
}

pub unsafe fn make_logical_and_expression_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_logical_and_expression(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_conditional_expression(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let condition: Ptr<Expression> = child_results.next_as::<Ptr<Expression>>();
    let if_true: Ptr<Expression> = child_results.next_as::<Ptr<Expression>>();
    let if_false: Ptr<Expression> = child_results.next_as::<Ptr<Expression>>();
    let result = make_node_ptr::<ConditionalExpression, _, _, _>(condition, if_true, if_false).cast::<Expression>();
    *ret.m() = { OptionalParseResult::from_value(Ptr::to(&mut rt::scoped(ParseResult::new(result)).0)) };
}

pub unsafe fn make_conditional_expression_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_conditional_expression(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_label_and_types(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let name: Ptr<Identifier> = child_results.next_as::<Ptr<Identifier>>();
    if !is_upper_camel_case(name.value.to_basic_string_view()) {
        naming_convention_error(
            Ptr::to(&mut rt::scoped(string::with_value(c"Label".p(), rt::zeroed!(allocator<i8>))).0),
            name,
            Ptr::to(&mut rt::scoped(string::with_value(c"UpperCamelCase".p(), rt::zeroed!(allocator<i8>))).0),
        );
    }
    let mut types = rt::room!(vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>);
    child_results.next_as_2(types.p());
    let _types = rt::guard(types.p());
    *ret.m() = {
        OptionalParseResult::from_value(Ptr::to(
            &mut rt::scoped(ParseResult::new_2(Ptr::to(
                &mut rt::scoped(LabelAndTypes { name, types: vector::new_move(types.p()) }).0,
            )))
            .0,
        ))
    };
}

pub unsafe fn make_label_and_types_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_label_and_types(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_name_and_type(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let name: Ptr<Identifier> = child_results.next_as::<Ptr<Identifier>>();
    let type_: Ptr<TypeExpression> = child_results.next_as::<Ptr<TypeExpression>>();
    *ret.m() = {
        OptionalParseResult::from_value(Ptr::to(
            &mut rt::scoped(ParseResult::new(NameAndTypeExpression { name, type_ })).0,
        ))
    };
}

pub unsafe fn make_name_and_type_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_name_and_type(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_enum_entry(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    rt::local!(annotations, AnnotationSet);
    {
        rt::temp!(t, SetStringString);
        rt::temp!(t_3, [string; 1]);
        rt::temp!(t_2, SetStringString);
        annotations.construct(
            child_results,
            {
                t.p().construct();
                t.live()
            },
            {
                t_2.p().construct_with_il_initializer_list(
                    initializer_list::<string>::of(
                        ({
                            *t_3.p().m() =
                                [string::with_value(*ANNOTATION_SAME_ENUM_VALUE_AS.p(), rt::zeroed!(allocator<i8>))];
                            t_3.live()
                        })
                        .raw(),
                    ),
                    rt::zeroed!(less<string>),
                );
                t_2.live()
            },
        );
    }
    let _annotations = rt::guard(annotations);
    let _conditions = rt::scoped(vector::<ConditionalAnnotation, allocator<ConditionalAnnotation>>::new());
    let mut alias_entry = rt::room!(OptionalStringBasicString);
    annotations.get_string_param(
        alias_entry.p(),
        Ptr::to(&mut rt::scoped(string::with_value(*ANNOTATION_SAME_ENUM_VALUE_AS.p(), rt::zeroed!(allocator<i8>))).0),
    );
    let _alias_entry = rt::guard(alias_entry.p());
    let name: Ptr<Identifier> = child_results.next_as::<Ptr<Identifier>>();
    let type_: optional_2<Ptr<TypeExpression>> = child_results.next_as::<optional_2<Ptr<TypeExpression>>>();
    *ret.m() = {
        rt::temp!(t, EnumEntry);
        rt::temp!(t_2, ParseResult);
        OptionalParseResult::from_value({
            *t_2.p().m() = ParseResult::from_enum_entry({
                let v = t.p();
                v.m().name = name;
                v.m().type_ = type_;
                v.alias_entry.construct_copy(alias_entry.p());
                t.live()
            });
            t_2.live()
        })
    };
}

pub unsafe fn make_enum_entry_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_enum_entry(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_name_and_expression(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let name: Ptr<Identifier> = child_results.next_as::<Ptr<Identifier>>();
    let expression: Ptr<Expression> = child_results.next_as::<Ptr<Expression>>();
    *ret.m() = {
        OptionalParseResult::from_value(Ptr::to(
            &mut rt::scoped(ParseResult::new(NameAndExpression { name, expression })).0,
        ))
    };
}

pub unsafe fn make_name_and_expression_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_name_and_expression(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_name_and_expression_from_expression(
    ret: Ptr<OptionalParseResult>,
    child_results: Ptr<ParseResultIterator>,
) {
    let expression: Ptr<Expression> = child_results.next_as::<Ptr<Expression>>();
    let id: Ptr<IdentifierExpression> = IdentifierExpression::dynamic_cast(expression.cast());
    if !id.is_null() {
        if !id.generic_arguments.empty() || !id.namespace_qualification.empty() {
            {
                report_error_with_arg::<Ptr<[i8; 50]>, [i8; 50]>(Ptr::new(rt::literal(
                    b"expected a plain identifier without qualification\0",
                )));
                return rt::nothing();
            };
        }
        *ret.m() = {
            OptionalParseResult::from_value(Ptr::to(
                &mut rt::scoped(ParseResult::new(NameAndExpression { name: id.name, expression: id.cast() })).0,
            ))
        };
        return;
    }
    {
        report_error_with_arg::<Ptr<[i8; 41]>, [i8; 41]>(Ptr::new(rt::literal(
            b"Constructor parameters need to be named.\0",
        )));
        return rt::nothing();
    }
}

pub unsafe fn make_name_and_expression_from_expression_plain(
    p0: *mut OptionalParseResult,
    p1: *mut ParseResultIterator,
) {
    make_name_and_expression_from_expression(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_annotation(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    *ret.m() = {
        rt::temp!(t, Annotation);
        rt::temp!(t_2, ParseResult);
        OptionalParseResult::from_value({
            *t_2.p().m() = ParseResult::from_annotation({
                let v = t.p();
                v.m().name = child_results.next_as::<Ptr<Identifier>>();
                child_results.next_as_optional(v.param.p());
                t.live()
            });
            t_2.live()
        })
    };
}

pub unsafe fn make_annotation_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_annotation(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_class_field(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    rt::local!(annotations, AnnotationSet);
    {
        rt::temp!(t, [string; 5]);
        rt::temp!(t_3, SetStringString);
        rt::temp!(t_4, [string; 2]);
        rt::temp!(t_2, SetStringString);
        annotations.construct(
            child_results,
            {
                t_3.p().construct_with_il_initializer_list(
                    initializer_list::<string>::of(
                        ({
                            *t.p().m() = [
                                string::with_value(*ANNOTATION_CPP_RELAXED_STORE.p(), rt::zeroed!(allocator<i8>)),
                                string::with_value(*ANNOTATION_CPP_RELAXED_LOAD.p(), rt::zeroed!(allocator<i8>)),
                                string::with_value(*ANNOTATION_CPP_RELEASE_STORE.p(), rt::zeroed!(allocator<i8>)),
                                string::with_value(*ANNOTATION_CPP_ACQUIRE_LOAD.p(), rt::zeroed!(allocator<i8>)),
                                string::with_value(*ANNOTATION_CUSTOM_WEAK_MARKING.p(), rt::zeroed!(allocator<i8>)),
                            ];
                            t.live()
                        })
                        .raw(),
                    ),
                    rt::zeroed!(less<string>),
                );
                t_3.live()
            },
            {
                t_2.p().construct_with_il_initializer_list(
                    initializer_list::<string>::of(
                        ({
                            *t_4.p().m() = [
                                string::with_value(*ANNOTATION_IF.p(), rt::zeroed!(allocator<i8>)),
                                string::with_value(*ANNOTATION_IFNOT.p(), rt::zeroed!(allocator<i8>)),
                            ];
                            t_4.live()
                        })
                        .raw(),
                    ),
                    rt::zeroed!(less<string>),
                );
                t_2.live()
            },
        );
    }
    let _annotations = rt::guard(annotations);
    let mut synchronization = FieldSynchronization::None;
    if annotations.contains(Ptr::to(
        &mut rt::scoped(string::with_value(*ANNOTATION_CPP_RELEASE_STORE.p(), rt::zeroed!(allocator<i8>))).0,
    )) {
        synchronization = FieldSynchronization::AcquireRelease;
    } else if annotations.contains(Ptr::to(
        &mut rt::scoped(string::with_value(*ANNOTATION_CPP_RELAXED_STORE.p(), rt::zeroed!(allocator<i8>))).0,
    )) {
        synchronization = FieldSynchronization::Relaxed;
    }
    let mut read_synchronization = FieldSynchronization::None;
    if annotations.contains(Ptr::to(
        &mut rt::scoped(string::with_value(*ANNOTATION_CPP_ACQUIRE_LOAD.p(), rt::zeroed!(allocator<i8>))).0,
    )) {
        read_synchronization = FieldSynchronization::AcquireRelease;
    } else if annotations.contains(Ptr::to(
        &mut rt::scoped(string::with_value(*ANNOTATION_CPP_RELAXED_LOAD.p(), rt::zeroed!(allocator<i8>))).0,
    )) {
        read_synchronization = FieldSynchronization::Relaxed;
    }
    if read_synchronization != synchronization {
        {
            rt::temp!(t, MessageBuilder);
            error_with_arg::<Ptr<[i8; 65]>, [i8; 65]>(
                t.p(),
                Ptr::new(rt::literal(b"Incompatible read/write synchronization annotations for a field.\0")),
            );
            t.live();
        }
    }
    rt::scoped!(vector<ConditionalAnnotation, allocator<ConditionalAnnotation>>, conditions = vector::<ConditionalAnnotation, allocator<ConditionalAnnotation>>::new());
    let mut if_condition = rt::room!(OptionalStringBasicString);
    annotations.get_string_param(
        if_condition.p(),
        Ptr::to(&mut rt::scoped(string::with_value(*ANNOTATION_IF.p(), rt::zeroed!(allocator<i8>))).0),
    );
    let _if_condition = rt::guard(if_condition.p());
    let mut ifnot_condition = rt::room!(OptionalStringBasicString);
    annotations.get_string_param(
        ifnot_condition.p(),
        Ptr::to(&mut rt::scoped(string::with_value(*ANNOTATION_IFNOT.p(), rt::zeroed!(allocator<i8>))).0),
    );
    let _ifnot_condition = rt::guard(ifnot_condition.p());
    if __optional_storage_base::<string, __optional_destruct_base<string>>::has_value(&if_condition.base) {
        conditions.push_back_move_5(Ptr::to(
            &mut rt::scoped(ConditionalAnnotation {
                condition: string::new_copy(if_condition.deref_mut()),
                type_: ConditionalAnnotationType::Positive,
            })
            .0,
        ));
    }
    if __optional_storage_base::<string, __optional_destruct_base<string>>::has_value(&ifnot_condition.base) {
        conditions.push_back_move_5(Ptr::to(
            &mut rt::scoped(ConditionalAnnotation {
                condition: string::new_copy(ifnot_condition.deref_mut()),
                type_: ConditionalAnnotationType::Negative,
            })
            .0,
        ));
    }
    let mut custom_weak_marking: bool = annotations.contains(Ptr::to(
        &mut rt::scoped(string::with_value(*ANNOTATION_CUSTOM_WEAK_MARKING.p(), rt::zeroed!(allocator<i8>))).0,
    ));
    let deprecated_weak: bool = child_results.next_as_3::<bool>();
    if deprecated_weak {
        {
            rt::temp!(t, MessageBuilder);
            error_with_arg::<Ptr<[i8; 182]>, [i8; 182]>(t.p(), Ptr::new(rt::literal(b"The keyword 'weak' is deprecated. For a field that can contain a normal weak pointer, use type Weak<T>. For a field that should be marked in some custom way, use @customWeakMarking.\0")));
            t.live();
        }
        custom_weak_marking = true;
    }
    let const_qualified: bool = child_results.next_as_3::<bool>();
    let name: Ptr<Identifier> = child_results.next_as::<Ptr<Identifier>>();
    let optional: bool = child_results.next_as_3::<bool>();
    let index: optional_2<Ptr<Expression>> = child_results.next_as::<optional_2<Ptr<Expression>>>();
    if optional && !index.to_bool() {
        {
            rt::temp!(t, MessageBuilder);
            error_with_arg::<Ptr<[i8; 122]>, [i8; 122]>(t.p(), Ptr::new(rt::literal(b"Fields using optional specifier must also provide an expression indicating the condition for whether the field is present\0")));
            t.live();
        }
    }
    let index_info: optional_3<ClassFieldIndexInfo> = optional_3::<ClassFieldIndexInfo>::new();
    if index.to_bool() {
        if optional {
            // Internally, an optional field is just an indexed field where the count
            // is zero or one.
            index.assign_value::<ConditionalExpression>(make_node_ptr::<
                ConditionalExpression,
                Ptr<Expression>,
                Ptr<Expression>,
                _,
            >(
                *index.deref_mut(),
                rt::ok!(make_call_identifier(
                    make_node_identifier_str(c"FromConstexpr".p()),
                    Ptr::to(
                        &mut rt::scoped(
                            vector::<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>::from_initializer_list_ptr(
                                initializer_list::of(&[make_node_identifier::<BasicTypeExpression>(
                                    Ptr::to(&mut rt::scoped(vector::<string, allocator<string>>::new()).0),
                                    make_node_identifier_str(c"intptr".p()),
                                    Ptr::to(
                                        &mut rt::scoped(
                                            vector::<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>::new()
                                        )
                                        .0
                                    )
                                )
                                .cast()])
                            )
                        )
                        .0
                    ),
                    Ptr::to(
                        &mut rt::scoped(
                            vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::from_initializer_list_ptr(
                                initializer_list::of(&[
                                    make_node_integer_literal_expression(IntegerLiteral::new(1)).cast()
                                ])
                            )
                        )
                        .0
                    ),
                    Ptr::to(&mut rt::scoped(vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()).0)
                )),
                rt::ok!(make_call_identifier(
                    make_node_identifier_str(c"FromConstexpr".p()),
                    Ptr::to(
                        &mut rt::scoped(
                            vector::<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>::from_initializer_list_ptr(
                                initializer_list::of(&[make_node_identifier::<BasicTypeExpression>(
                                    Ptr::to(&mut rt::scoped(vector::<string, allocator<string>>::new()).0),
                                    make_node_identifier_str(c"intptr".p()),
                                    Ptr::to(
                                        &mut rt::scoped(
                                            vector::<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>::new()
                                        )
                                        .0
                                    )
                                )
                                .cast()])
                            )
                        )
                        .0
                    ),
                    Ptr::to(
                        &mut rt::scoped(
                            vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::from_initializer_list_ptr(
                                initializer_list::of(&[
                                    make_node_integer_literal_expression(IntegerLiteral::new(0)).cast()
                                ])
                            )
                        )
                        .0
                    ),
                    Ptr::to(&mut rt::scoped(vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()).0)
                )),
            ));
        }
        index_info.assign_value_class_field_index_info(ClassFieldIndexInfo { expr: *index.deref_mut(), optional });
    }
    let type_: Ptr<TypeExpression> = child_results.next_as::<Ptr<TypeExpression>>();
    *ret.m() = {
        OptionalParseResult::from_value(Ptr::to(
            &mut rt::scoped(ParseResult::from_class_field_expression(Ptr::to(
                &mut rt::scoped(ClassFieldExpression {
                    name_and_type: NameAndTypeExpression { name, type_ },
                    index: index_info,
                    conditions: vector::new_move(conditions.p()),
                    custom_weak_marking,
                    const_qualified,
                    synchronization,
                })
                .0,
            )))
            .0,
        ))
    };
}

pub unsafe fn make_class_field_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_class_field(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_struct_field(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let const_qualified: bool = child_results.next_as_3::<bool>();
    let name: Ptr<Identifier> = child_results.next_as::<Ptr<Identifier>>();
    let type_: Ptr<TypeExpression> = child_results.next_as::<Ptr<TypeExpression>>();
    *ret.m() = {
        OptionalParseResult::from_value(Ptr::to(
            &mut rt::scoped(ParseResult::new(StructFieldExpression {
                name_and_type: NameAndTypeExpression { name, type_ },
                const_qualified,
            }))
            .0,
        ))
    };
}

pub unsafe fn make_struct_field_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_struct_field(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_bit_field_declaration(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let name: Ptr<Identifier> = child_results.next_as::<Ptr<Identifier>>();
    let type_: Ptr<TypeExpression> = child_results.next_as::<Ptr<TypeExpression>>();
    let num_bits: i32 = child_results.next_as_3::<i32>();
    let offset: optional_2<i32> = child_results.next_as_3::<optional_2<i32>>();
    *ret.m() = {
        OptionalParseResult::from_value(Ptr::to(
            &mut rt::scoped(ParseResult::new(BitFieldDeclaration {
                name_and_type: NameAndTypeExpression { name, type_ },
                num_bits,
                offset,
            }))
            .0,
        ))
    };
}

pub unsafe fn make_bit_field_declaration_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_bit_field_declaration(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn extract_assignment_operator(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let op: Ptr<Identifier> = child_results.next_as::<Ptr<Identifier>>();
    rt::scoped!(
        OptionalStringBasicString,
        result = OptionalStringBasicString::from_value(Ptr::to(
            &mut rt::scoped(string::with_first_i8::<__wrap_iter<Ptr<i8>>>(
                op.value.begin_mut(),
                op.value.end_mut().sub(1),
                rt::zeroed!(allocator<i8>)
            ))
            .0
        ))
    );
    *ret.m() = {
        rt::temp!(t, OptionalStringBasicString);
        rt::temp!(t_2, ParseResult);
        OptionalParseResult::from_value({
            *t_2.p().m() = ParseResult::from_optional::<string>({
                t.p().construct_move_optional_move(result.p());
                t.live()
            });
            t_2.live()
        })
    };
}

pub unsafe fn extract_assignment_operator_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    extract_assignment_operator(Ptr::new(p0), Ptr::new(p1))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueGrammar {
    pub base: Grammar,
    /// Result: Expression*
    pub expression: Ptr<Symbol>,
    /// Result: std::string
    pub identifier: Symbol,
    /// Result: Identifier*
    pub name: Symbol,
    /// Result: Identifier*
    pub annotation_name: Symbol,
    /// Result: std::string
    pub intrinsic_name: Symbol,
    /// Result: std::string
    pub string_literal: Symbol,
    /// Result: std::string
    pub external_string: Symbol,
    /// Result: IntegerLiteral
    pub integer_literal: Symbol,
    /// Result: double
    pub floating_point_literal: Symbol,
    /// Result: int32_t
    pub int32_literal: Symbol,
    /// Result: AnnotationParameter
    pub annotation_parameter: Symbol,
    /// Result: AnnotationParameter
    pub annotation_parameters: Symbol,
    /// Result: Annotation
    pub annotation: Symbol,
    /// Result: std::vector<Annotation>
    pub annotations: Ptr<Symbol>,
    /// Result: std::vector<std::string>
    pub namespace_qualification: Symbol,
    /// Result: TypeList
    pub type_list: Ptr<Symbol>,
    /// Result: TypeExpression*
    pub simple_type: Symbol,
    /// Result: TypeExpression*
    pub type_: Symbol,
    /// Result: GenericParameter
    pub generic_parameter: Symbol,
    /// Result: GenericParameters
    pub generic_parameters: Symbol,
    /// Result: TypeList
    pub generic_specialization_type_list: Symbol,
    /// Result: std::optional<GenericParameters>
    pub optional_generic_parameters: Ptr<Symbol>,
    pub implicit_parameter_list: Symbol,
    pub optional_implicit_parameter_list: Ptr<Symbol>,
    /// Result: ParameterList
    pub type_list_maybe_var_args: Symbol,
    /// Result: LabelAndTypes
    pub label_parameter: Symbol,
    /// Result: TypeExpression*
    pub return_type: Symbol,
    /// Result: LabelAndTypesVector
    pub optional_label_list: Ptr<Symbol>,
    /// Result: std::vector<Statement*>
    pub optional_otherwise: Ptr<Symbol>,
    /// Result: NameAndTypeExpression
    pub name_and_type: Symbol,
    /// Result: std::optional<Expression*>
    pub optional_array_specifier: Ptr<Symbol>,
    /// Result: ClassFieldExpression
    pub class_field: Symbol,
    /// Result: StructFieldExpression
    pub struct_field: Symbol,
    /// Result: BitFieldDeclaration
    pub bit_field_declaration: Symbol,
    /// Result: ParameterList
    pub parameter_list_no_vararg: Symbol,
    /// Result: ParameterList
    pub parameter_list_allow_vararg: Symbol,
    /// Result: IncrementDecrementOperator
    pub increment_decrement_operator: Symbol,
    /// Result: Expression*
    pub identifier_expression: Symbol,
    /// Result: std::vector<Expression*>
    pub argument_list: Symbol,
    /// Result: Expression*
    pub call_expression: Symbol,
    /// Result: Expression*
    pub call_method_expression: Symbol,
    /// Result: NameAndExpression
    pub named_expression: Symbol,
    /// Result: std::vector<NameAndExpression>
    pub initializer_list: Symbol,
    /// Result: Expression*
    pub intrinsic_call_expression: Symbol,
    /// Result: Expression*
    pub new_expression: Symbol,
    /// Result: Expression*
    pub primary_expression: Symbol,
    /// Result: Expression*
    pub unary_expression: Symbol,
    /// Result: Expression*
    pub multiplicative_expression: Ptr<Symbol>,
    /// Result: Expression*
    pub additive_expression: Ptr<Symbol>,
    /// Result: Identifier*
    pub shift_operator: Symbol,
    /// Result: Expression*
    pub shift_expression: Ptr<Symbol>,
    /// Do not allow expressions like a < b > c because this is never
    /// useful and ambiguous with template parameters.
    /// Result: Expression*
    pub relational_expression: Symbol,
    /// Result: Expression*
    pub equality_expression: Ptr<Symbol>,
    /// Result: Expression*
    pub bitwise_expression: Ptr<Symbol>,
    /// Result: Expression*
    pub logical_and_expression: Symbol,
    /// Result: Expression*
    pub logical_or_expression: Symbol,
    /// Result: Expression*
    pub conditional_expression: Symbol,
    /// Result: std::optional<std::string>
    pub assignment_operator: Symbol,
    /// Result: Expression*
    pub assignment_expression: Symbol,
    /// Result: Statement*
    pub block: Symbol,
    /// Result: TryHandler*
    pub try_handler: Symbol,
    /// Result: ExpressionWithSource
    pub expression_with_source: Symbol,
    pub optional_type_specifier: Ptr<Symbol>,
    /// Result: EnumEntry
    pub enum_entry: Symbol,
    /// Result: Statement*
    pub var_declaration: Symbol,
    /// Result: Statement*
    pub var_declaration_with_initialization: Symbol,
    /// Result: Statement*
    pub atomar_statement: Symbol,
    /// Result: Statement*
    pub statement: Symbol,
    /// Result: TypeswitchCase
    pub typeswitch_case: Symbol,
    /// Result: std::optional<Statement*>
    pub optional_body: Symbol,
    /// Result: Declaration*
    pub method: Symbol,
    /// Result: std::optional<ClassBody*>
    pub optional_class_body: Symbol,
    /// Result: std::vector<Declaration*>
    pub declaration: Symbol,
    /// Result: std::vector<Declaration*>
    pub declaration_list: Symbol,
    pub file: Symbol,
}

rt::derives!(TorqueGrammar, base: Grammar);

impl TorqueGrammar {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.file.destroy();
        self.declaration_list.destroy();
        self.declaration.destroy();
        self.optional_class_body.destroy();
        self.method.destroy();
        self.optional_body.destroy();
        self.typeswitch_case.destroy();
        self.statement.destroy();
        self.atomar_statement.destroy();
        self.var_declaration_with_initialization.destroy();
        self.var_declaration.destroy();
        self.enum_entry.destroy();
        self.expression_with_source.destroy();
        self.try_handler.destroy();
        self.block.destroy();
        self.assignment_expression.destroy();
        self.assignment_operator.destroy();
        self.conditional_expression.destroy();
        self.logical_or_expression.destroy();
        self.logical_and_expression.destroy();
        self.relational_expression.destroy();
        self.shift_operator.destroy();
        self.unary_expression.destroy();
        self.primary_expression.destroy();
        self.new_expression.destroy();
        self.intrinsic_call_expression.destroy();
        self.initializer_list.destroy();
        self.named_expression.destroy();
        self.call_method_expression.destroy();
        self.call_expression.destroy();
        self.argument_list.destroy();
        self.identifier_expression.destroy();
        self.increment_decrement_operator.destroy();
        self.parameter_list_allow_vararg.destroy();
        self.parameter_list_no_vararg.destroy();
        self.bit_field_declaration.destroy();
        self.struct_field.destroy();
        self.class_field.destroy();
        self.name_and_type.destroy();
        self.return_type.destroy();
        self.label_parameter.destroy();
        self.type_list_maybe_var_args.destroy();
        self.implicit_parameter_list.destroy();
        self.generic_specialization_type_list.destroy();
        self.generic_parameters.destroy();
        self.generic_parameter.destroy();
        self.type_.destroy();
        self.simple_type.destroy();
        self.namespace_qualification.destroy();
        self.annotation.destroy();
        self.annotation_parameters.destroy();
        self.annotation_parameter.destroy();
        self.int32_literal.destroy();
        self.floating_point_literal.destroy();
        self.integer_literal.destroy();
        self.external_string.destroy();
        self.string_literal.destroy();
        self.intrinsic_name.destroy();
        self.annotation_name.destroy();
        self.name.destroy();
        self.identifier.destroy();
        Grammar::destroy(self);
    }

    #[inline]
    pub unsafe fn match_whitespace(pos: Ptr<Ptr<i8>>) -> bool {
        loop {
            if Grammar::match_char(Some(isspace), pos) {
                continue;
            }
            if Grammar::match_string(c"//".p(), pos) {
                while Grammar::match_char_2(MatchWhitespaceClosure { _empty: 0 }.to_fn(), pos) {}
                continue;
            }
            if Grammar::match_string(c"/*".p(), pos) {
                while !Grammar::match_string(c"*/".p(), pos) {
                    *pos.m() = (*pos).add(1);
                }
                continue;
            }
            return true;
        }
    }

    pub unsafe fn match_whitespace_plain(p0: *mut Ptr<i8>) -> bool { Self::match_whitespace(Ptr::new(p0)) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchWhitespaceClosure {
    pub _empty: u8,
}

impl MatchWhitespaceClosure {
    #[inline]
    pub unsafe fn __invoke(c: i8) -> bool { rt::zeroed!(Self).call(c) }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe fn(i8) -> bool> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(&self, c: i8) -> bool { c as u8 != b'\n' }
}

impl TorqueGrammar {
    #[inline]
    pub unsafe fn match_identifier(pos: Ptr<Ptr<i8>>) -> bool {
        let mut current = *pos;
        Grammar::match_string(c"_".p(), current.p());
        if !Grammar::match_char(Some(isalpha), current.p()) {
            return false;
        }
        while Grammar::match_char(Some(isalnum), current.p()) || Grammar::match_string(c"_".p(), current.p()) {}
        *pos.m() = current;
        true
    }

    pub unsafe fn match_identifier_plain(p0: *mut Ptr<i8>) -> bool { Self::match_identifier(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn match_annotation(pos: Ptr<Ptr<i8>>) -> bool {
        let mut current = *pos;
        if !Grammar::match_string(c"@".p(), current.p()) {
            return false;
        }
        if !Self::match_identifier(current.p()) {
            return false;
        }
        *pos.m() = current;
        true
    }

    pub unsafe fn match_annotation_plain(p0: *mut Ptr<i8>) -> bool { Self::match_annotation(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn match_intrinsic_name(pos: Ptr<Ptr<i8>>) -> bool {
        let mut current = *pos;
        if !Grammar::match_string(c"%".p(), current.p()) {
            return false;
        }
        if !Self::match_identifier(current.p()) {
            return false;
        }
        *pos.m() = current;
        true
    }

    pub unsafe fn match_intrinsic_name_plain(p0: *mut Ptr<i8>) -> bool { Self::match_intrinsic_name(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn match_string_literal(pos: Ptr<Ptr<i8>>) -> bool {
        let mut current = *pos;
        if Grammar::match_string(c"\"".p(), current.p()) {
            while (Grammar::match_string(c"\\".p(), current.p()) && Grammar::match_any_char(current.p()))
                || Grammar::match_char_2(TorqueGrammarMatchStringLiteralClosure { _empty: 0 }.to_fn(), current.p())
            {
            }
            if Grammar::match_string(c"\"".p(), current.p()) {
                *pos.m() = current;
                return true;
            }
        }
        current = *pos;
        if Grammar::match_string(c"'".p(), current.p()) {
            while (Grammar::match_string(c"\\".p(), current.p()) && Grammar::match_any_char(current.p()))
                || Grammar::match_char_2(TorqueGrammarMatchStringLiteralClosure_2 { _empty: 0 }.to_fn(), current.p())
            {
            }
            if Grammar::match_string(c"'".p(), current.p()) {
                *pos.m() = current;
                return true;
            }
        }
        false
    }

    pub unsafe fn match_string_literal_plain(p0: *mut Ptr<i8>) -> bool { Self::match_string_literal(Ptr::new(p0)) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueGrammarMatchStringLiteralClosure {
    pub _empty: u8,
}

impl TorqueGrammarMatchStringLiteralClosure {
    #[inline]
    pub unsafe fn __invoke(c: i8) -> bool { rt::zeroed!(Self).call(c) }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe fn(i8) -> bool> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(&self, c: i8) -> bool { c as u8 != b'"' && c as u8 != b'\n' }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueGrammarMatchStringLiteralClosure_2 {
    pub _empty: u8,
}

impl TorqueGrammarMatchStringLiteralClosure_2 {
    #[inline]
    pub unsafe fn __invoke(c: i8) -> bool { rt::zeroed!(Self).call(c) }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe fn(i8) -> bool> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(&self, c: i8) -> bool { c != 39 && c as u8 != b'\n' }
}

impl TorqueGrammar {
    #[inline]
    pub unsafe fn match_hex_literal(pos: Ptr<Ptr<i8>>) -> bool {
        let mut current = *pos;
        Grammar::match_string(c"-".p(), current.p());
        if Grammar::match_string(c"0x".p(), current.p()) && Grammar::match_char(Some(isxdigit), current.p()) {
            while Grammar::match_char(Some(isxdigit), current.p()) {}
            *pos.m() = current;
            return true;
        }
        false
    }

    pub unsafe fn match_hex_literal_plain(p0: *mut Ptr<i8>) -> bool { Self::match_hex_literal(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn match_integer_literal(pos: Ptr<Ptr<i8>>) -> bool {
        let mut current = *pos;
        let mut found_digit = false;
        Grammar::match_string(c"-".p(), current.p());
        while Grammar::match_char(Some(isdigit), current.p()) {
            found_digit = true;
        }
        if found_digit {
            *pos.m() = current;
            return true;
        }
        false
    }

    pub unsafe fn match_integer_literal_plain(p0: *mut Ptr<i8>) -> bool { Self::match_integer_literal(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn match_floating_point_literal(pos: Ptr<Ptr<i8>>) -> bool {
        let mut current = *pos;
        let mut found_digit = false;
        Grammar::match_string(c"-".p(), current.p());
        while Grammar::match_char(Some(isdigit), current.p()) {
            found_digit = true;
        }
        if !Grammar::match_string(c".".p(), current.p()) {
            return false;
        }
        while Grammar::match_char(Some(isdigit), current.p()) {
            found_digit = true;
        }
        if !found_digit {
            return false;
        }
        *pos.m() = current;
        if (Grammar::match_string(c"e".p(), current.p()) || Grammar::match_string(c"E".p(), current.p()))
            && (Grammar::match_string(c"+".p(), current.p()) || Grammar::match_string(c"-".p(), current.p()) || true)
            && Grammar::match_char(Some(isdigit), current.p())
        {
            while Grammar::match_char(Some(isdigit), current.p()) {}
            *pos.m() = current;
            return true;
        }
        true
    }

    pub unsafe fn match_floating_point_literal_plain(p0: *mut Ptr<i8>) -> bool {
        Self::match_floating_point_literal(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn make_extended_vector_if_annotation<T: Copy>(
        ret: Ptr<OptionalParseResult>,
        child_results: Ptr<ParseResultIterator>,
    ) where
        __split_buffer<T>: rt::Destroy,
        vector<T, allocator<T>>: rt::Destroy,
        ParseResultHolder<vector<T, allocator<T>>>: Id + Construct<vector<T, allocator<T>>>,
        ParseResultHolder<T>: Id,
        Ptr<T>: ConstructAtJsonObject<Ptr<T>, T>,
    {
        rt::scoped!(vector<T, allocator<T>>, l = vector::<T, allocator<T>>::new());
        {
            rt::temp!(t, vector<T, allocator<T>>);
            l.assign_move_move_2({
                child_results.next_as_2::<vector<T, allocator<T>>>(t.p());
                t.live()
            });
        }
        let enabled: bool = rt::ok!(process_if_annotation_parse_result_iterator(child_results));
        let mut x: T = child_results.next_as::<T>();
        if enabled {
            l.push_back_move_3(x.p());
        }
        *ret.m() = {
            OptionalParseResult::from_value(Ptr::to(
                &mut rt::scoped(ParseResult::new_2(Ptr::to(&mut rt::scoped(vector::new_move(l.p())).0))).0,
            ))
        };
    }

    #[inline]
    pub unsafe fn make_extended_vector_if_annotation_first<T: Copy>(
        ret: Ptr<OptionalParseResult>,
        child_results: Ptr<ParseResultIterator>,
    ) where
        __split_buffer<T>: rt::Destroy,
        vector<T, allocator<T>>: rt::Destroy,
        ParseResultHolder<T>: Id,
        Ptr<T>: ConstructAtJsonObject<Ptr<T>, T>,
        ParseResultHolder<vector<T, allocator<T>>>: Construct<vector<T, allocator<T>>>,
    {
        rt::scoped!(vector<T, allocator<T>>, l = vector::<T, allocator<T>>::new());
        let enabled: bool = rt::ok!(process_if_annotation_parse_result_iterator(child_results));
        let mut x: T = child_results.next_as::<T>();
        if enabled {
            l.push_back_move_3(x.p());
        }
        *ret.m() = {
            OptionalParseResult::from_value(Ptr::to(
                &mut rt::scoped(ParseResult::new_2(Ptr::to(&mut rt::scoped(vector::new_move(l.p())).0))).0,
            ))
        };
    }

    #[inline]
    pub unsafe fn make_extended_vector_if_annotation_ptr_no_first<T: Copy>(
        ret: Ptr<OptionalParseResult>,
        child_results: Ptr<ParseResultIterator>,
    ) where
        __split_buffer<Ptr<T>>: rt::Destroy,
        vector<Ptr<T>, allocator<Ptr<T>>>: rt::Destroy,
        ParseResultHolder<vector<Ptr<T>, allocator<Ptr<T>>>>: Id + Construct<vector<Ptr<T>, allocator<Ptr<T>>>>,
        ParseResultHolder<Ptr<T>>: Id,
        Ptr<Ptr<T>>: ConstructAtJsonObject<Ptr<T>, Ptr<T>>,
    {
        rt::scoped!(vector<Ptr<T>, allocator<Ptr<T>>>, l = vector::<Ptr<T>, allocator<Ptr<T>>>::new());
        {
            rt::temp!(t, vector<Ptr<T>, allocator<Ptr<T>>>);
            l.assign_move_move_2({
                child_results.next_as_2::<vector<Ptr<T>, allocator<Ptr<T>>>>(t.p());
                t.live()
            });
        }
        let enabled: bool = rt::ok!(process_if_annotation_parse_result_iterator(child_results));
        let x: Ptr<T> = child_results.next_as::<Ptr<T>>();
        if enabled {
            l.push_back_move_4(x);
        }
        *ret.m() = {
            OptionalParseResult::from_value(Ptr::to(
                &mut rt::scoped(ParseResult::new_2(Ptr::to(&mut rt::scoped(vector::new_move(l.p())).0))).0,
            ))
        };
    }

    #[inline]
    pub unsafe fn make_extended_vector_if_annotation_ptr_first<T: Copy>(
        ret: Ptr<OptionalParseResult>,
        child_results: Ptr<ParseResultIterator>,
    ) where
        __split_buffer<Ptr<T>>: rt::Destroy,
        vector<Ptr<T>, allocator<Ptr<T>>>: rt::Destroy,
        ParseResultHolder<Ptr<T>>: Id,
        Ptr<Ptr<T>>: ConstructAtJsonObject<Ptr<T>, Ptr<T>>,
        ParseResultHolder<vector<Ptr<T>, allocator<Ptr<T>>>>: Construct<vector<Ptr<T>, allocator<Ptr<T>>>>,
    {
        rt::scoped!(vector<Ptr<T>, allocator<Ptr<T>>>, l = vector::<Ptr<T>, allocator<Ptr<T>>>::new());
        let enabled: bool = rt::ok!(process_if_annotation_parse_result_iterator(child_results));
        let x: Ptr<T> = child_results.next_as::<Ptr<T>>();
        if enabled {
            l.push_back_move_4(x);
        }
        *ret.m() = {
            OptionalParseResult::from_value(Ptr::to(
                &mut rt::scoped(ParseResult::new_2(Ptr::to(&mut rt::scoped(vector::new_move(l.p())).0))).0,
            ))
        };
    }

    #[inline]
    pub unsafe fn list_allow_if_annotation<T: Copy>(
        &self,
        element: Ptr<Symbol>,
        separator: optional_2<Ptr<Symbol>>,
    ) -> Ptr<Symbol>
    where
        Grammar: TryOrDefault<vector<T, allocator<T>>>,
        Self: NonemptyListAllowIfAnnotation<T>,
    {
        <Grammar as TryOrDefault<vector<T, allocator<T>>>>::try_or_default(
            self,
            <Self as NonemptyListAllowIfAnnotation<T>>::nonempty_list_allow_if_annotation(self, element, separator),
        )
    }

    pub unsafe fn make_extended_vector_if_annotation_plain_bit_field_declaration_no_first(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::make_extended_vector_if_annotation::<BitFieldDeclaration>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn make_extended_vector_if_annotation_plain_bit_field_declaration_first(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::make_extended_vector_if_annotation_first::<BitFieldDeclaration>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn make_extended_vector_if_annotation_plain_declaration_no_first(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::make_extended_vector_if_annotation_ptr_no_first::<Declaration>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn make_extended_vector_if_annotation_plain_declaration_first(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::make_extended_vector_if_annotation_ptr_first::<Declaration>(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn make_extended_vector_if_annotation_enum_entry_no_first(
        ret: Ptr<OptionalParseResult>,
        child_results: Ptr<ParseResultIterator>,
    ) {
        rt::scoped!(vector<EnumEntry, allocator<EnumEntry>>, l = vector::<EnumEntry, allocator<EnumEntry>>::new());
        {
            rt::temp!(t, vector<EnumEntry, allocator<EnumEntry>>);
            l.assign_move_vector({
                child_results.next_as_2::<vector<EnumEntry, allocator<EnumEntry>>>(t.p());
                t.live()
            });
        }
        let enabled: bool = rt::ok!(process_if_annotation_parse_result_iterator(child_results));
        let mut x = rt::room!(EnumEntry);
        child_results.next_as_enum_entry(x.p());
        let _x = rt::guard(x.p());
        if enabled {
            l.push_back_move_5(x.p());
        }
        *ret.m() = {
            OptionalParseResult::from_value(Ptr::to(
                &mut rt::scoped(ParseResult::new_2(Ptr::to(&mut rt::scoped(vector::new_move(l.p())).0))).0,
            ))
        };
    }

    pub unsafe fn make_extended_vector_if_annotation_plain_enum_entry_no_first(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::make_extended_vector_if_annotation_enum_entry_no_first(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn make_extended_vector_if_annotation_enum_entry_first(
        ret: Ptr<OptionalParseResult>,
        child_results: Ptr<ParseResultIterator>,
    ) {
        rt::scoped!(vector<EnumEntry, allocator<EnumEntry>>, l = vector::<EnumEntry, allocator<EnumEntry>>::new());
        let enabled: bool = rt::ok!(process_if_annotation_parse_result_iterator(child_results));
        let mut x = rt::room!(EnumEntry);
        child_results.next_as_enum_entry(x.p());
        let _x = rt::guard(x.p());
        if enabled {
            l.push_back_move_5(x.p());
        }
        *ret.m() = {
            OptionalParseResult::from_value(Ptr::to(
                &mut rt::scoped(ParseResult::new_2(Ptr::to(&mut rt::scoped(vector::new_move(l.p())).0))).0,
            ))
        };
    }

    pub unsafe fn make_extended_vector_if_annotation_plain_enum_entry_first(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::make_extended_vector_if_annotation_enum_entry_first(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn make_extended_vector_if_annotation_plain_statement_no_first(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::make_extended_vector_if_annotation_ptr_no_first::<Statement>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn make_extended_vector_if_annotation_plain_statement_first(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::make_extended_vector_if_annotation_ptr_first::<Statement>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn make_extended_vector_if_annotation_plain_struct_field_expression_no_first(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::make_extended_vector_if_annotation::<StructFieldExpression>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn make_extended_vector_if_annotation_plain_struct_field_expression_first(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::make_extended_vector_if_annotation_first::<StructFieldExpression>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn make_extended_vector_if_annotation_plain_typeswitch_case_no_first(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::make_extended_vector_if_annotation::<TypeswitchCase>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn make_extended_vector_if_annotation_plain_typeswitch_case_first(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::make_extended_vector_if_annotation_first::<TypeswitchCase>(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn nonempty_list_allow_if_annotation_bit_field_declaration(
        &self,
        element: Ptr<Symbol>,
        separator: optional_2<Ptr<Symbol>>,
    ) -> Ptr<Symbol> {
        let list: Ptr<Symbol> = self.new_symbol(initializer_list::new());
        {
            rt::temp!(t, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            let mut t_2 = rt::room!([Ptr<Symbol>; 4]);
            rt::temp!(t_3, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            let mut t_4 = rt::room!([Ptr<Symbol>; 3]);
            rt::temp!(t_5, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_6, [Rule; 2]);
            list.assign(initializer_list::<Rule>::of(
                ({
                    *t_6.p().m() = [
                        Rule::new(
                            {
                                *t.p().m() = vector::from_initializer_list_ptr(initializer_list::of(&[
                                    self.annotations,
                                    element,
                                ]));
                                t.live()
                            },
                            Some(Self::make_extended_vector_if_annotation_plain_bit_field_declaration_first),
                        ),
                        if separator.to_bool() {
                            Rule::new(
                                {
                                    *t_3.p().m() =
                                        vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                            t_2 = [list, self.annotations, *separator.deref_mut(), element];
                                            t_2.p().raw()
                                        }));
                                    t_3.live()
                                },
                                Some(Self::make_extended_vector_if_annotation_plain_bit_field_declaration_no_first),
                            )
                        } else {
                            Rule::new(
                                {
                                    *t_5.p().m() =
                                        vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                            t_4 = [list, self.annotations, element];
                                            t_4.p().raw()
                                        }));
                                    t_5.live()
                                },
                                Some(Self::make_extended_vector_if_annotation_plain_bit_field_declaration_no_first),
                            )
                        },
                    ];
                    t_6.live()
                })
                .raw(),
            ));
        }
        list
    }

    #[inline]
    pub unsafe fn nonempty_list_allow_if_annotation_declaration(
        &self,
        element: Ptr<Symbol>,
        separator: optional_2<Ptr<Symbol>>,
    ) -> Ptr<Symbol> {
        let list: Ptr<Symbol> = self.new_symbol(initializer_list::new());
        {
            rt::temp!(t, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            let mut t_2 = rt::room!([Ptr<Symbol>; 4]);
            rt::temp!(t_3, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            let mut t_4 = rt::room!([Ptr<Symbol>; 3]);
            rt::temp!(t_5, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_6, [Rule; 2]);
            list.assign(initializer_list::<Rule>::of(
                ({
                    *t_6.p().m() = [
                        Rule::new(
                            {
                                *t.p().m() = vector::from_initializer_list_ptr(initializer_list::of(&[
                                    self.annotations,
                                    element,
                                ]));
                                t.live()
                            },
                            Some(Self::make_extended_vector_if_annotation_plain_declaration_first),
                        ),
                        if separator.to_bool() {
                            Rule::new(
                                {
                                    *t_3.p().m() =
                                        vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                            t_2 = [list, self.annotations, *separator.deref_mut(), element];
                                            t_2.p().raw()
                                        }));
                                    t_3.live()
                                },
                                Some(Self::make_extended_vector_if_annotation_plain_declaration_no_first),
                            )
                        } else {
                            Rule::new(
                                {
                                    *t_5.p().m() =
                                        vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                            t_4 = [list, self.annotations, element];
                                            t_4.p().raw()
                                        }));
                                    t_5.live()
                                },
                                Some(Self::make_extended_vector_if_annotation_plain_declaration_no_first),
                            )
                        },
                    ];
                    t_6.live()
                })
                .raw(),
            ));
        }
        list
    }

    #[inline]
    pub unsafe fn nonempty_list_allow_if_annotation_enum_entry(
        &self,
        element: Ptr<Symbol>,
        separator: optional_2<Ptr<Symbol>>,
    ) -> Ptr<Symbol> {
        let list: Ptr<Symbol> = self.new_symbol(initializer_list::new());
        {
            rt::temp!(t, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            let mut t_2 = rt::room!([Ptr<Symbol>; 4]);
            rt::temp!(t_3, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            let mut t_4 = rt::room!([Ptr<Symbol>; 3]);
            rt::temp!(t_5, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_6, [Rule; 2]);
            list.assign(initializer_list::<Rule>::of(
                ({
                    *t_6.p().m() = [
                        Rule::new(
                            {
                                *t.p().m() = vector::from_initializer_list_ptr(initializer_list::of(&[
                                    self.annotations,
                                    element,
                                ]));
                                t.live()
                            },
                            Some(Self::make_extended_vector_if_annotation_plain_enum_entry_first),
                        ),
                        if separator.to_bool() {
                            Rule::new(
                                {
                                    *t_3.p().m() =
                                        vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                            t_2 = [list, self.annotations, *separator.deref_mut(), element];
                                            t_2.p().raw()
                                        }));
                                    t_3.live()
                                },
                                Some(Self::make_extended_vector_if_annotation_plain_enum_entry_no_first),
                            )
                        } else {
                            Rule::new(
                                {
                                    *t_5.p().m() =
                                        vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                            t_4 = [list, self.annotations, element];
                                            t_4.p().raw()
                                        }));
                                    t_5.live()
                                },
                                Some(Self::make_extended_vector_if_annotation_plain_enum_entry_no_first),
                            )
                        },
                    ];
                    t_6.live()
                })
                .raw(),
            ));
        }
        list
    }

    #[inline]
    pub unsafe fn nonempty_list_allow_if_annotation_statement(
        &self,
        element: Ptr<Symbol>,
        separator: optional_2<Ptr<Symbol>>,
    ) -> Ptr<Symbol> {
        let list: Ptr<Symbol> = self.new_symbol(initializer_list::new());
        {
            rt::temp!(t, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            let mut t_2 = rt::room!([Ptr<Symbol>; 4]);
            rt::temp!(t_3, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            let mut t_4 = rt::room!([Ptr<Symbol>; 3]);
            rt::temp!(t_5, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_6, [Rule; 2]);
            list.assign(initializer_list::<Rule>::of(
                ({
                    *t_6.p().m() = [
                        Rule::new(
                            {
                                *t.p().m() = vector::from_initializer_list_ptr(initializer_list::of(&[
                                    self.annotations,
                                    element,
                                ]));
                                t.live()
                            },
                            Some(Self::make_extended_vector_if_annotation_plain_statement_first),
                        ),
                        if separator.to_bool() {
                            Rule::new(
                                {
                                    *t_3.p().m() =
                                        vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                            t_2 = [list, self.annotations, *separator.deref_mut(), element];
                                            t_2.p().raw()
                                        }));
                                    t_3.live()
                                },
                                Some(Self::make_extended_vector_if_annotation_plain_statement_no_first),
                            )
                        } else {
                            Rule::new(
                                {
                                    *t_5.p().m() =
                                        vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                            t_4 = [list, self.annotations, element];
                                            t_4.p().raw()
                                        }));
                                    t_5.live()
                                },
                                Some(Self::make_extended_vector_if_annotation_plain_statement_no_first),
                            )
                        },
                    ];
                    t_6.live()
                })
                .raw(),
            ));
        }
        list
    }

    #[inline]
    pub unsafe fn nonempty_list_allow_if_annotation_struct_field_expression(
        &self,
        element: Ptr<Symbol>,
        separator: optional_2<Ptr<Symbol>>,
    ) -> Ptr<Symbol> {
        let list: Ptr<Symbol> = self.new_symbol(initializer_list::new());
        {
            rt::temp!(t, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            let mut t_2 = rt::room!([Ptr<Symbol>; 4]);
            rt::temp!(t_3, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            let mut t_4 = rt::room!([Ptr<Symbol>; 3]);
            rt::temp!(t_5, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_6, [Rule; 2]);
            list.assign(initializer_list::<Rule>::of(
                ({
                    *t_6.p().m() = [
                        Rule::new(
                            {
                                *t.p().m() = vector::from_initializer_list_ptr(initializer_list::of(&[
                                    self.annotations,
                                    element,
                                ]));
                                t.live()
                            },
                            Some(Self::make_extended_vector_if_annotation_plain_struct_field_expression_first),
                        ),
                        if separator.to_bool() {
                            Rule::new(
                                {
                                    *t_3.p().m() =
                                        vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                            t_2 = [list, self.annotations, *separator.deref_mut(), element];
                                            t_2.p().raw()
                                        }));
                                    t_3.live()
                                },
                                Some(Self::make_extended_vector_if_annotation_plain_struct_field_expression_no_first),
                            )
                        } else {
                            Rule::new(
                                {
                                    *t_5.p().m() =
                                        vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                            t_4 = [list, self.annotations, element];
                                            t_4.p().raw()
                                        }));
                                    t_5.live()
                                },
                                Some(Self::make_extended_vector_if_annotation_plain_struct_field_expression_no_first),
                            )
                        },
                    ];
                    t_6.live()
                })
                .raw(),
            ));
        }
        list
    }

    #[inline]
    pub unsafe fn nonempty_list_allow_if_annotation_typeswitch_case(
        &self,
        element: Ptr<Symbol>,
        separator: optional_2<Ptr<Symbol>>,
    ) -> Ptr<Symbol> {
        let list: Ptr<Symbol> = self.new_symbol(initializer_list::new());
        {
            rt::temp!(t, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            let mut t_2 = rt::room!([Ptr<Symbol>; 4]);
            rt::temp!(t_3, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            let mut t_4 = rt::room!([Ptr<Symbol>; 3]);
            rt::temp!(t_5, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_6, [Rule; 2]);
            list.assign(initializer_list::<Rule>::of(
                ({
                    *t_6.p().m() = [
                        Rule::new(
                            {
                                *t.p().m() = vector::from_initializer_list_ptr(initializer_list::of(&[
                                    self.annotations,
                                    element,
                                ]));
                                t.live()
                            },
                            Some(Self::make_extended_vector_if_annotation_plain_typeswitch_case_first),
                        ),
                        if separator.to_bool() {
                            Rule::new(
                                {
                                    *t_3.p().m() =
                                        vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                            t_2 = [list, self.annotations, *separator.deref_mut(), element];
                                            t_2.p().raw()
                                        }));
                                    t_3.live()
                                },
                                Some(Self::make_extended_vector_if_annotation_plain_typeswitch_case_no_first),
                            )
                        } else {
                            Rule::new(
                                {
                                    *t_5.p().m() =
                                        vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                            t_4 = [list, self.annotations, element];
                                            t_4.p().raw()
                                        }));
                                    t_5.live()
                                },
                                Some(Self::make_extended_vector_if_annotation_plain_typeswitch_case_no_first),
                            )
                        },
                    ];
                    t_6.live()
                })
                .raw(),
            ));
        }
        list
    }

    #[inline]
    pub unsafe fn construct(&self) {
        Grammar::construct(self, self.file.p());

        self.m().expression = self.assignment_expression.p();
        self.identifier.construct(initializer_list::<Rule>::of(
            &rt::scoped([
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::<Ptr<Symbol>>::of(&[self.pattern(Some(Self::match_identifier_plain))]),
                        ))
                        .0,
                    ),
                    Some(Grammar::yield_matched_input_plain),
                ),
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::<Ptr<Symbol>>::of(&[self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c"runtime".p(), rt::zeroed!(allocator<i8>))).0,
                            ))]),
                        ))
                        .0,
                    ),
                    Some(Grammar::yield_matched_input_plain),
                ),
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::<Ptr<Symbol>>::of(&[self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c"type".p(), rt::zeroed!(allocator<i8>))).0,
                            ))]),
                        ))
                        .0,
                    ),
                    Some(Grammar::yield_matched_input_plain),
                ),
            ])
            .0,
        ));

        self.name.construct(initializer_list::<Rule>::of(
            &rt::scoped([Rule::new(
                Ptr::to(
                    &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                        initializer_list::of(&[self.identifier.p()]),
                    ))
                    .0,
                ),
                Some(make_identifier_plain),
            )])
            .0,
        ));

        self.annotation_name.construct(initializer_list::<Rule>::of(
            &rt::scoped([Rule::new(
                Ptr::to(
                    &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                        initializer_list::<Ptr<Symbol>>::of(&[self.pattern(Some(Self::match_annotation_plain))]),
                    ))
                    .0,
                ),
                Some(make_identifier_from_matched_input_plain),
            )])
            .0,
        ));

        self.intrinsic_name.construct(initializer_list::<Rule>::of(
            &rt::scoped([Rule::new(
                Ptr::to(
                    &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                        initializer_list::<Ptr<Symbol>>::of(&[self.pattern(Some(Self::match_intrinsic_name_plain))]),
                    ))
                    .0,
                ),
                Some(make_identifier_from_matched_input_plain),
            )])
            .0,
        ));

        self.string_literal.construct(initializer_list::<Rule>::of(
            &rt::scoped([Rule::new(
                Ptr::to(
                    &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                        initializer_list::<Ptr<Symbol>>::of(&[self.pattern(Some(Self::match_string_literal_plain))]),
                    ))
                    .0,
                ),
                Some(Grammar::yield_matched_input_plain),
            )])
            .0,
        ));

        self.external_string.construct(initializer_list::<Rule>::of(
            &rt::scoped([Rule::new(
                Ptr::to(
                    &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                        initializer_list::of(&[self.string_literal.p()]),
                    ))
                    .0,
                ),
                Some(string_literal_unquote_action_plain),
            )])
            .0,
        ));

        self.integer_literal.construct(initializer_list::<Rule>::of(
            &rt::scoped([
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::<Ptr<Symbol>>::of(&[
                                self.pattern(Some(Self::match_integer_literal_plain))
                            ]),
                        ))
                        .0,
                    ),
                    Some(yield_integer_literal_plain),
                ),
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::<Ptr<Symbol>>::of(&[self.pattern(Some(Self::match_hex_literal_plain))]),
                        ))
                        .0,
                    ),
                    Some(yield_integer_literal_plain),
                ),
            ])
            .0,
        ));

        self.floating_point_literal.construct(initializer_list::<Rule>::of(
            &rt::scoped([Rule::new(
                Ptr::to(
                    &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                        initializer_list::<Ptr<Symbol>>::of(&[
                            self.pattern(Some(Self::match_floating_point_literal_plain))
                        ]),
                    ))
                    .0,
                ),
                Some(yield_double_plain),
            )])
            .0,
        ));

        self.int32_literal.construct(initializer_list::<Rule>::of(
            &rt::scoped([
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::<Ptr<Symbol>>::of(&[
                                self.pattern(Some(Self::match_integer_literal_plain))
                            ]),
                        ))
                        .0,
                    ),
                    Some(yield_int32_plain),
                ),
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::<Ptr<Symbol>>::of(&[self.pattern(Some(Self::match_hex_literal_plain))]),
                        ))
                        .0,
                    ),
                    Some(yield_int32_plain),
                ),
            ])
            .0,
        ));

        self.annotation_parameter.construct(initializer_list::<Rule>::of(
            &rt::scoped([
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::of(&[self.identifier.p()]),
                        ))
                        .0,
                    ),
                    Some(make_string_annotation_parameter_plain),
                ),
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::of(&[self.int32_literal.p()]),
                        ))
                        .0,
                    ),
                    Some(make_int_annotation_parameter_plain),
                ),
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::of(&[self.external_string.p()]),
                        ))
                        .0,
                    ),
                    Some(make_string_annotation_parameter_plain),
                ),
            ])
            .0,
        ));

        self.annotation_parameters.construct(initializer_list::<Rule>::of(
            &rt::scoped([Rule::new(
                Ptr::to(
                    &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                        initializer_list::of(&[
                            self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c"(".p(), rt::zeroed!(allocator<i8>))).0,
                            )),
                            self.annotation_parameter.p(),
                            self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c")".p(), rt::zeroed!(allocator<i8>))).0,
                            )),
                        ]),
                    ))
                    .0,
                ),
                Some(default_action_plain),
            )])
            .0,
        ));

        self.annotation.construct(initializer_list::<Rule>::of(
            &rt::scoped([Rule::new(
                Ptr::to(
                    &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                        initializer_list::of(&[
                            self.annotation_name.p(),
                            self.optional::<AnnotationParameter, OptionalAnnotationParameter>(
                                self.annotation_parameters.p(),
                            ),
                        ]),
                    ))
                    .0,
                ),
                Some(make_annotation_plain),
            )])
            .0,
        ));

        self.m().annotations = self.list::<Annotation>(self.annotation.p(), optional_2::new());
        self.namespace_qualification.construct(initializer_list::<Rule>::of(
            &rt::scoped([Rule::new(
                Ptr::to(
                    &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                        initializer_list::<Ptr<Symbol>>::of(&[
                            self.check_if(self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c"::".p(), rt::zeroed!(allocator<i8>))).0,
                            ))),
                            self.list::<string>(
                                self.sequence(Ptr::to(
                                    &mut rt::scoped(
                                        vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                                            initializer_list::of(&[
                                                self.identifier.p(),
                                                self.token(Ptr::to(
                                                    &mut rt::scoped(string::with_value(
                                                        c"::".p(),
                                                        rt::zeroed!(allocator<i8>),
                                                    ))
                                                    .0,
                                                )),
                                            ]),
                                        ),
                                    )
                                    .0,
                                )),
                                optional_2::new(),
                            ),
                        ]),
                    ))
                    .0,
                ),
                Some(make_namespace_qualification_plain),
            )])
            .0,
        ));

        self.m().type_list = {
            self.list::<Ptr<TypeExpression>>(
                self.type_.p(),
                optional_2::<Ptr<Symbol>>::from_value(
                    self.token(Ptr::to(&mut rt::scoped(string::with_value(c",".p(), rt::zeroed!(allocator<i8>))).0)),
                ),
            )
        };
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            let mut t_3 = rt::room!([Ptr<Symbol>; 3]);
            rt::temp!(t_4, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_5, string);
            let mut t_6 = rt::room!([Ptr<Symbol>; 4]);
            rt::temp!(t_7, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_8, string);
            rt::temp!(t_9, string);
            rt::temp!(t_10, string);
            rt::temp!(t_11, string);
            let mut t_12 = rt::room!([Ptr<Symbol>; 6]);
            rt::temp!(t_13, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_14, string);
            rt::temp!(t_15, string);
            let mut t_16 = rt::room!([Ptr<Symbol>; 3]);
            rt::temp!(t_17, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_18, [Rule; 4]);
            self.simple_type.construct(initializer_list::<Rule>::of(
                ({
                    {
                        let a = t_18.p().cast::<Rule>();
                        *a.m() = Rule::new(
                            {
                                *t_4.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t_3 = [
                                            self.token({
                                                *t.p().m() = string::with_value(c"(".p(), rt::zeroed!(allocator<i8>));
                                                t.live()
                                            }),
                                            self.type_.p(),
                                            self.token({
                                                *t_2.p().m() = string::with_value(c")".p(), rt::zeroed!(allocator<i8>));
                                                t_2.live()
                                            }),
                                        ];
                                        t_3.p().raw()
                                    }));
                                t_4.live()
                            },
                            Some(default_action_plain),
                        );

                        *a.add(1).m() = Rule::new(
                            {
                                *t_7.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t_6 = [
                                            self.namespace_qualification.p(),
                                            self.check_if(self.token({
                                                *t_5.p().m() =
                                                    string::with_value(c"constexpr".p(), rt::zeroed!(allocator<i8>));
                                                t_5.live()
                                            })),
                                            self.identifier.p(),
                                            self.try_or_default_type_expression_vector(
                                                self.generic_specialization_type_list.p(),
                                            ),
                                        ];
                                        t_6.p().raw()
                                    }));
                                t_7.live()
                            },
                            Some(make_basic_type_expression_plain),
                        );

                        *a.add(2).m() = Rule::new(
                            {
                                *t_13.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t_12 = [
                                            self.token({
                                                *t_8.p().m() =
                                                    string::with_value(c"builtin".p(), rt::zeroed!(allocator<i8>));
                                                t_8.live()
                                            }),
                                            self.token({
                                                *t_9.p().m() = string::with_value(c"(".p(), rt::zeroed!(allocator<i8>));
                                                t_9.live()
                                            }),
                                            self.type_list,
                                            self.token({
                                                *t_10.p().m() =
                                                    string::with_value(c")".p(), rt::zeroed!(allocator<i8>));
                                                t_10.live()
                                            }),
                                            self.token({
                                                *t_11.p().m() =
                                                    string::with_value(c"=>".p(), rt::zeroed!(allocator<i8>));
                                                t_11.live()
                                            }),
                                            self.simple_type.p(),
                                        ];
                                        t_12.p().raw()
                                    }));
                                t_13.live()
                            },
                            Some(make_function_type_expression_plain),
                        );

                        *a.add(3).m() = Rule::new(
                            {
                                *t_17.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t_16 = [
                                            self.check_if(self.token({
                                                *t_14.p().m() =
                                                    string::with_value(c"const".p(), rt::zeroed!(allocator<i8>));
                                                t_14.live()
                                            })),
                                            self.token({
                                                *t_15.p().m() =
                                                    string::with_value(c"&".p(), rt::zeroed!(allocator<i8>));
                                                t_15.live()
                                            }),
                                            self.simple_type.p(),
                                        ];
                                        t_16.p().raw()
                                    }));
                                t_17.live()
                            },
                            Some(make_reference_type_expression_plain),
                        );
                    }
                    t_18.live()
                })
                .raw(),
            ));
        }

        self.type_.construct(initializer_list::<Rule>::of(
            &rt::scoped([
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::of(&[self.simple_type.p()]),
                        ))
                        .0,
                    ),
                    Some(default_action_plain),
                ),
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::of(&[
                                self.type_.p(),
                                self.token(Ptr::to(
                                    &mut rt::scoped(string::with_value(c"|".p(), rt::zeroed!(allocator<i8>))).0,
                                )),
                                self.simple_type.p(),
                            ]),
                        ))
                        .0,
                    ),
                    Some(make_union_type_expression_plain),
                ),
            ])
            .0,
        ));

        self.generic_parameter.construct(initializer_list::<Rule>::of(
            &rt::scoped([Rule::new(
                Ptr::to(
                    &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                        initializer_list::of(&[
                            self.name.p(),
                            self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c":".p(), rt::zeroed!(allocator<i8>))).0,
                            )),
                            self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c"type".p(), rt::zeroed!(allocator<i8>))).0,
                            )),
                            self.optional::<Ptr<TypeExpression>, optional_2<Ptr<TypeExpression>>>(
                                self.sequence(Ptr::to(
                                    &mut rt::scoped(
                                        vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                                            initializer_list::of(&[
                                                self.token(Ptr::to(
                                                    &mut rt::scoped(string::with_value(
                                                        c"extends".p(),
                                                        rt::zeroed!(allocator<i8>),
                                                    ))
                                                    .0,
                                                )),
                                                self.type_.p(),
                                            ]),
                                        ),
                                    )
                                    .0,
                                )),
                            ),
                        ]),
                    ))
                    .0,
                ),
                Some(make_generic_parameter_plain),
            )])
            .0,
        ));

        self.generic_parameters.construct(initializer_list::<Rule>::of(
            &rt::scoped([Rule::new(
                Ptr::to(
                    &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                        initializer_list::<Ptr<Symbol>>::of(&[
                            self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c"<".p(), rt::zeroed!(allocator<i8>))).0,
                            )),
                            self.list::<GenericParameter>(
                                self.generic_parameter.p(),
                                optional_2::<Ptr<Symbol>>::from_value(self.token(Ptr::to(
                                    &mut rt::scoped(string::with_value(c",".p(), rt::zeroed!(allocator<i8>))).0,
                                ))),
                            ),
                            self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c">".p(), rt::zeroed!(allocator<i8>))).0,
                            )),
                        ]),
                    ))
                    .0,
                ),
                Some(default_action_plain),
            )])
            .0,
        ));

        self.generic_specialization_type_list.construct(initializer_list::<Rule>::of(
            &rt::scoped([Rule::new(
                Ptr::to(
                    &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                        initializer_list::of(&[
                            self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c"<".p(), rt::zeroed!(allocator<i8>))).0,
                            )),
                            self.type_list,
                            self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c">".p(), rt::zeroed!(allocator<i8>))).0,
                            )),
                        ]),
                    ))
                    .0,
                ),
                Some(default_action_plain),
            )])
            .0,
        ));

        self.m().optional_generic_parameters = self
            .optional::<vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>, OptionalTypeExpression>(
                self.generic_parameters.p(),
            );
        self.implicit_parameter_list.construct(initializer_list::<Rule>::of(
            &rt::scoped([Rule::new(
                Ptr::to(
                    &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                        initializer_list::<Ptr<Symbol>>::of(&[
                            self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c"(".p(), rt::zeroed!(allocator<i8>))).0,
                            )),
                            self.one_of(Ptr::to(
                                &mut rt::scoped(
                                    vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(
                                        initializer_list::<string>::of(
                                            &rt::scoped([
                                                string::with_value(c"implicit".p(), rt::zeroed!(allocator<i8>)),
                                                string::with_value(c"js-implicit".p(), rt::zeroed!(allocator<i8>)),
                                            ])
                                            .0,
                                        ),
                                    ),
                                )
                                .0,
                            )),
                            self.list::<NameAndTypeExpression>(
                                self.name_and_type.p(),
                                optional_2::<Ptr<Symbol>>::from_value(self.token(Ptr::to(
                                    &mut rt::scoped(string::with_value(c",".p(), rt::zeroed!(allocator<i8>))).0,
                                ))),
                            ),
                            self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c")".p(), rt::zeroed!(allocator<i8>))).0,
                            )),
                        ]),
                    ))
                    .0,
                ),
                Some(make_implicit_parameter_list_plain),
            )])
            .0,
        ));

        self.m().optional_implicit_parameter_list =
            self.optional::<ImplicitParameters, OptionalImplicitParameters>(self.implicit_parameter_list.p());
        self.type_list_maybe_var_args.construct(initializer_list::<Rule>::of(
            &rt::scoped([
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::of(&[
                                self.optional_implicit_parameter_list,
                                self.token(Ptr::to(
                                    &mut rt::scoped(string::with_value(c"(".p(), rt::zeroed!(allocator<i8>))).0,
                                )),
                                self.list::<Ptr<TypeExpression>>(
                                    self.sequence(Ptr::to(
                                        &mut rt::scoped(
                                            vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                                                initializer_list::of(&[
                                                    self.type_.p(),
                                                    self.token(Ptr::to(
                                                        &mut rt::scoped(string::with_value(
                                                            c",".p(),
                                                            rt::zeroed!(allocator<i8>),
                                                        ))
                                                        .0,
                                                    )),
                                                ]),
                                            ),
                                        )
                                        .0,
                                    )),
                                    optional_2::new(),
                                ),
                                self.token(Ptr::to(
                                    &mut rt::scoped(string::with_value(c"...".p(), rt::zeroed!(allocator<i8>))).0,
                                )),
                                self.token(Ptr::to(
                                    &mut rt::scoped(string::with_value(c")".p(), rt::zeroed!(allocator<i8>))).0,
                                )),
                            ]),
                        ))
                        .0,
                    ),
                    Some(make_parameter_list_plain_has_varargs_no_has_explicit_parameter_names),
                ),
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::of(&[
                                self.optional_implicit_parameter_list,
                                self.token(Ptr::to(
                                    &mut rt::scoped(string::with_value(c"(".p(), rt::zeroed!(allocator<i8>))).0,
                                )),
                                self.type_list,
                                self.token(Ptr::to(
                                    &mut rt::scoped(string::with_value(c")".p(), rt::zeroed!(allocator<i8>))).0,
                                )),
                            ]),
                        ))
                        .0,
                    ),
                    Some(make_parameter_list_plain_no_has_varargs_no_has_explicit_parameter_names),
                ),
            ])
            .0,
        ));

        self.label_parameter.construct(initializer_list::<Rule>::of(
            &rt::scoped([Rule::new(
                Ptr::to(
                    &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                        initializer_list::of(&[
                            self.name.p(),
                            self.try_or_default_type_expression_vector(
                                self.sequence(Ptr::to(
                                    &mut rt::scoped(
                                        vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                                            initializer_list::of(&[
                                                self.token(Ptr::to(
                                                    &mut rt::scoped(string::with_value(
                                                        c"(".p(),
                                                        rt::zeroed!(allocator<i8>),
                                                    ))
                                                    .0,
                                                )),
                                                self.type_list,
                                                self.token(Ptr::to(
                                                    &mut rt::scoped(string::with_value(
                                                        c")".p(),
                                                        rt::zeroed!(allocator<i8>),
                                                    ))
                                                    .0,
                                                )),
                                            ]),
                                        ),
                                    )
                                    .0,
                                )),
                            ),
                        ]),
                    ))
                    .0,
                ),
                Some(make_label_and_types_plain),
            )])
            .0,
        ));

        self.return_type.construct(initializer_list::<Rule>::of(
            &rt::scoped([
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::of(&[
                                self.token(Ptr::to(
                                    &mut rt::scoped(string::with_value(c":".p(), rt::zeroed!(allocator<i8>))).0,
                                )),
                                self.type_.p(),
                            ]),
                        ))
                        .0,
                    ),
                    Some(default_action_plain),
                ),
                Rule::new(
                    Ptr::to(&mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::new()).0),
                    Some(deprecated_make_void_type_plain),
                ),
            ])
            .0,
        ));

        self.m().optional_label_list = {
            self.try_or_default_label_and_types_vector(
                self.sequence(Ptr::to(
                    &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                        initializer_list::<Ptr<Symbol>>::of(&[
                            self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c"labels".p(), rt::zeroed!(allocator<i8>))).0,
                            )),
                            self.nonempty_list_label_and_types(
                                self.label_parameter.p(),
                                optional_2::<Ptr<Symbol>>::from_value(self.token(Ptr::to(
                                    &mut rt::scoped(string::with_value(c",".p(), rt::zeroed!(allocator<i8>))).0,
                                ))),
                            ),
                        ]),
                    ))
                    .0,
                )),
            )
        };
        self.m().optional_otherwise = {
            self.try_or_default_statement_vector(
                self.sequence(Ptr::to(
                    &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                        initializer_list::<Ptr<Symbol>>::of(&[
                            self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c"otherwise".p(), rt::zeroed!(allocator<i8>))).0,
                            )),
                            self.nonempty_list_statement(
                                self.atomar_statement.p(),
                                optional_2::<Ptr<Symbol>>::from_value(self.token(Ptr::to(
                                    &mut rt::scoped(string::with_value(c",".p(), rt::zeroed!(allocator<i8>))).0,
                                ))),
                            ),
                        ]),
                    ))
                    .0,
                )),
            )
        };
        self.name_and_type.construct(initializer_list::<Rule>::of(
            &rt::scoped([Rule::new(
                Ptr::to(
                    &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                        initializer_list::of(&[
                            self.name.p(),
                            self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c":".p(), rt::zeroed!(allocator<i8>))).0,
                            )),
                            self.type_.p(),
                        ]),
                    ))
                    .0,
                ),
                Some(make_name_and_type_plain),
            )])
            .0,
        ));

        self.m().optional_array_specifier = {
            self.optional::<Ptr<Expression>, optional_2<Ptr<Expression>>>(
                self.sequence(Ptr::to(
                    &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                        initializer_list::of(&[
                            self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c"[".p(), rt::zeroed!(allocator<i8>))).0,
                            )),
                            self.expression,
                            self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c"]".p(), rt::zeroed!(allocator<i8>))).0,
                            )),
                        ]),
                    ))
                    .0,
                )),
            )
        };
        self.class_field.construct(initializer_list::<Rule>::of(
            &rt::scoped([Rule::new(
                Ptr::to(
                    &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                        initializer_list::of(&[
                            self.annotations,
                            self.check_if(self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c"weak".p(), rt::zeroed!(allocator<i8>))).0,
                            ))),
                            self.check_if(self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c"const".p(), rt::zeroed!(allocator<i8>))).0,
                            ))),
                            self.name.p(),
                            self.check_if(self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c"?".p(), rt::zeroed!(allocator<i8>))).0,
                            ))),
                            self.optional_array_specifier,
                            self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c":".p(), rt::zeroed!(allocator<i8>))).0,
                            )),
                            self.type_.p(),
                            self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c";".p(), rt::zeroed!(allocator<i8>))).0,
                            )),
                        ]),
                    ))
                    .0,
                ),
                Some(make_class_field_plain),
            )])
            .0,
        ));

        self.struct_field.construct(initializer_list::<Rule>::of(
            &rt::scoped([Rule::new(
                Ptr::to(
                    &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                        initializer_list::of(&[
                            self.check_if(self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c"const".p(), rt::zeroed!(allocator<i8>))).0,
                            ))),
                            self.name.p(),
                            self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c":".p(), rt::zeroed!(allocator<i8>))).0,
                            )),
                            self.type_.p(),
                            self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c";".p(), rt::zeroed!(allocator<i8>))).0,
                            )),
                        ]),
                    ))
                    .0,
                ),
                Some(make_struct_field_plain),
            )])
            .0,
        ));

        self.bit_field_declaration.construct(initializer_list::<Rule>::of(
            &rt::scoped([Rule::new(
                Ptr::to(
                    &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                        initializer_list::of(&[
                            self.name.p(),
                            self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c":".p(), rt::zeroed!(allocator<i8>))).0,
                            )),
                            self.type_.p(),
                            self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c":".p(), rt::zeroed!(allocator<i8>))).0,
                            )),
                            self.int32_literal.p(),
                            self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c"bit".p(), rt::zeroed!(allocator<i8>))).0,
                            )),
                            self.optional::<i32, optional_2<i32>>(
                                self.sequence(Ptr::to(
                                    &mut rt::scoped(
                                        vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                                            initializer_list::of(&[
                                                self.token(Ptr::to(
                                                    &mut rt::scoped(string::with_value(
                                                        c"at".p(),
                                                        rt::zeroed!(allocator<i8>),
                                                    ))
                                                    .0,
                                                )),
                                                self.int32_literal.p(),
                                            ]),
                                        ),
                                    )
                                    .0,
                                )),
                            ),
                            self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c";".p(), rt::zeroed!(allocator<i8>))).0,
                            )),
                        ]),
                    ))
                    .0,
                ),
                Some(make_bit_field_declaration_plain),
            )])
            .0,
        ));

        self.parameter_list_no_vararg.construct(initializer_list::<Rule>::of(
            &rt::scoped([Rule::new(
                Ptr::to(
                    &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                        initializer_list::of(&[
                            self.optional_implicit_parameter_list,
                            self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c"(".p(), rt::zeroed!(allocator<i8>))).0,
                            )),
                            self.list::<NameAndTypeExpression>(
                                self.name_and_type.p(),
                                optional_2::<Ptr<Symbol>>::from_value(self.token(Ptr::to(
                                    &mut rt::scoped(string::with_value(c",".p(), rt::zeroed!(allocator<i8>))).0,
                                ))),
                            ),
                            self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c")".p(), rt::zeroed!(allocator<i8>))).0,
                            )),
                        ]),
                    ))
                    .0,
                ),
                Some(make_parameter_list_plain_no_has_varargs_has_explicit_parameter_names),
            )])
            .0,
        ));

        self.parameter_list_allow_vararg.construct(initializer_list::<Rule>::of(
            &rt::scoped([
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::of(&[self.parameter_list_no_vararg.p()]),
                        ))
                        .0,
                    ),
                    Some(default_action_plain),
                ),
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::of(&[
                                self.optional_implicit_parameter_list,
                                self.token(Ptr::to(
                                    &mut rt::scoped(string::with_value(c"(".p(), rt::zeroed!(allocator<i8>))).0,
                                )),
                                self.list::<NameAndTypeExpression>(
                                    self.sequence(Ptr::to(
                                        &mut rt::scoped(
                                            vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                                                initializer_list::of(&[
                                                    self.name_and_type.p(),
                                                    self.token(Ptr::to(
                                                        &mut rt::scoped(string::with_value(
                                                            c",".p(),
                                                            rt::zeroed!(allocator<i8>),
                                                        ))
                                                        .0,
                                                    )),
                                                ]),
                                            ),
                                        )
                                        .0,
                                    )),
                                    optional_2::new(),
                                ),
                                self.token(Ptr::to(
                                    &mut rt::scoped(string::with_value(c"...".p(), rt::zeroed!(allocator<i8>))).0,
                                )),
                                self.identifier.p(),
                                self.token(Ptr::to(
                                    &mut rt::scoped(string::with_value(c")".p(), rt::zeroed!(allocator<i8>))).0,
                                )),
                            ]),
                        ))
                        .0,
                    ),
                    Some(make_parameter_list_plain_has_varargs_has_explicit_parameter_names),
                ),
            ])
            .0,
        ));

        self.increment_decrement_operator.construct(initializer_list::<Rule>::of(
            &rt::scoped([
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::<Ptr<Symbol>>::of(&[self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c"++".p(), rt::zeroed!(allocator<i8>))).0,
                            ))]),
                        ))
                        .0,
                    ),
                    Some(Grammar::yield_integral_constant_plain_increment),
                ),
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::<Ptr<Symbol>>::of(&[self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c"--".p(), rt::zeroed!(allocator<i8>))).0,
                            ))]),
                        ))
                        .0,
                    ),
                    Some(Grammar::yield_integral_constant_plain_decrement),
                ),
            ])
            .0,
        ));

        self.identifier_expression.construct(initializer_list::<Rule>::of(
            &rt::scoped([Rule::new(
                Ptr::to(
                    &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                        initializer_list::of(&[
                            self.namespace_qualification.p(),
                            self.name.p(),
                            self.try_or_default_type_expression_vector(self.generic_specialization_type_list.p()),
                        ]),
                    ))
                    .0,
                ),
                Some(make_identifier_expression_plain),
            )])
            .0,
        ));

        self.argument_list.construct(initializer_list::<Rule>::of(
            &rt::scoped([Rule::new(
                Ptr::to(
                    &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                        initializer_list::<Ptr<Symbol>>::of(&[
                            self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c"(".p(), rt::zeroed!(allocator<i8>))).0,
                            )),
                            self.list::<Ptr<Expression>>(
                                self.expression,
                                optional_2::<Ptr<Symbol>>::from_value(self.token(Ptr::to(
                                    &mut rt::scoped(string::with_value(c",".p(), rt::zeroed!(allocator<i8>))).0,
                                ))),
                            ),
                            self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c")".p(), rt::zeroed!(allocator<i8>))).0,
                            )),
                        ]),
                    ))
                    .0,
                ),
                Some(default_action_plain),
            )])
            .0,
        ));

        self.call_expression.construct(initializer_list::<Rule>::of(
            &rt::scoped([Rule::new(
                Ptr::to(
                    &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                        initializer_list::of(&[
                            self.identifier_expression.p(),
                            self.argument_list.p(),
                            self.optional_otherwise,
                        ]),
                    ))
                    .0,
                ),
                Some(make_call_plain),
            )])
            .0,
        ));

        self.call_method_expression.construct(initializer_list::<Rule>::of(
            &rt::scoped([Rule::new(
                Ptr::to(
                    &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                        initializer_list::of(&[
                            self.primary_expression.p(),
                            self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c".".p(), rt::zeroed!(allocator<i8>))).0,
                            )),
                            self.name.p(),
                            self.argument_list.p(),
                            self.optional_otherwise,
                        ]),
                    ))
                    .0,
                ),
                Some(make_method_call_plain),
            )])
            .0,
        ));

        self.named_expression.construct(initializer_list::<Rule>::of(
            &rt::scoped([
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::of(&[
                                self.name.p(),
                                self.token(Ptr::to(
                                    &mut rt::scoped(string::with_value(c":".p(), rt::zeroed!(allocator<i8>))).0,
                                )),
                                self.expression,
                            ]),
                        ))
                        .0,
                    ),
                    Some(make_name_and_expression_plain),
                ),
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::of(&[self.expression]),
                        ))
                        .0,
                    ),
                    Some(make_name_and_expression_from_expression_plain),
                ),
            ])
            .0,
        ));

        self.initializer_list.construct(initializer_list::<Rule>::of(
            &rt::scoped([Rule::new(
                Ptr::to(
                    &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                        initializer_list::<Ptr<Symbol>>::of(&[
                            self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c"{".p(), rt::zeroed!(allocator<i8>))).0,
                            )),
                            self.list::<NameAndExpression>(
                                self.named_expression.p(),
                                optional_2::<Ptr<Symbol>>::from_value(self.token(Ptr::to(
                                    &mut rt::scoped(string::with_value(c",".p(), rt::zeroed!(allocator<i8>))).0,
                                ))),
                            ),
                            self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c"}".p(), rt::zeroed!(allocator<i8>))).0,
                            )),
                        ]),
                    ))
                    .0,
                ),
                Some(default_action_plain),
            )])
            .0,
        ));

        self.intrinsic_call_expression.construct(initializer_list::<Rule>::of(
            &rt::scoped([Rule::new(
                Ptr::to(
                    &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                        initializer_list::of(&[
                            self.intrinsic_name.p(),
                            self.try_or_default_type_expression_vector(self.generic_specialization_type_list.p()),
                            self.argument_list.p(),
                        ]),
                    ))
                    .0,
                ),
                Some(make_intrinsic_call_expression_plain),
            )])
            .0,
        ));

        self.new_expression.construct(initializer_list::<Rule>::of(
            &rt::scoped([Rule::new(
                Ptr::to(
                    &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                        initializer_list::of(&[
                            self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c"new".p(), rt::zeroed!(allocator<i8>))).0,
                            )),
                            self.check_if(
                                self.sequence(Ptr::to(
                                    &mut rt::scoped(
                                        vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                                            initializer_list::<Ptr<Symbol>>::of(&[
                                                self.token(Ptr::to(
                                                    &mut rt::scoped(string::with_value(
                                                        c"(".p(),
                                                        rt::zeroed!(allocator<i8>),
                                                    ))
                                                    .0,
                                                )),
                                                self.token(Ptr::to(
                                                    &mut rt::scoped(string::with_value(
                                                        c"ClearPadding".p(),
                                                        rt::zeroed!(allocator<i8>),
                                                    ))
                                                    .0,
                                                )),
                                                self.token(Ptr::to(
                                                    &mut rt::scoped(string::with_value(
                                                        c")".p(),
                                                        rt::zeroed!(allocator<i8>),
                                                    ))
                                                    .0,
                                                )),
                                            ]),
                                        ),
                                    )
                                    .0,
                                )),
                            ),
                            self.simple_type.p(),
                            self.initializer_list.p(),
                        ]),
                    ))
                    .0,
                ),
                Some(make_new_expression_plain),
            )])
            .0,
        ));

        {
            let mut t = rt::room!([Ptr<Symbol>; 1]);
            rt::temp!(t_2, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            let mut t_3 = rt::room!([Ptr<Symbol>; 1]);
            rt::temp!(t_4, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            let mut t_5 = rt::room!([Ptr<Symbol>; 1]);
            rt::temp!(t_6, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            let mut t_7 = rt::room!([Ptr<Symbol>; 1]);
            rt::temp!(t_8, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_9, string);
            let mut t_10 = rt::room!([Ptr<Symbol>; 3]);
            rt::temp!(t_11, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_12, string);
            let mut t_13 = rt::room!([Ptr<Symbol>; 3]);
            rt::temp!(t_14, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_15, string);
            rt::temp!(t_16, string);
            let mut t_17 = rt::room!([Ptr<Symbol>; 4]);
            rt::temp!(t_18, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            let mut t_19 = rt::room!([Ptr<Symbol>; 1]);
            rt::temp!(t_21, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            let mut t_22 = rt::room!([Ptr<Symbol>; 1]);
            rt::temp!(t_23, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            let mut t_24 = rt::room!([Ptr<Symbol>; 1]);
            rt::temp!(t_25, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            let mut t_26 = rt::room!([Ptr<Symbol>; 2]);
            rt::temp!(t_27, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            let mut t_28 = rt::room!([Ptr<Symbol>; 1]);
            rt::temp!(t_29, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_30, string);
            rt::temp!(t_31, string);
            let mut t_32 = rt::room!([Ptr<Symbol>; 3]);
            rt::temp!(t_33, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_20, [Rule; 13]);
            self.primary_expression.construct(initializer_list::<Rule>::of(
                ({
                    {
                        let a = t_20.p().cast::<Rule>();
                        *a.m() = Rule::new(
                            {
                                *t_2.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t = [self.call_expression.p()];
                                        t.p().raw()
                                    }));
                                t_2.live()
                            },
                            Some(default_action_plain),
                        );

                        *a.add(1).m() = Rule::new(
                            {
                                *t_4.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t_3 = [self.call_method_expression.p()];
                                        t_3.p().raw()
                                    }));
                                t_4.live()
                            },
                            Some(default_action_plain),
                        );

                        *a.add(2).m() = Rule::new(
                            {
                                *t_6.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t_5 = [self.intrinsic_call_expression.p()];
                                        t_5.p().raw()
                                    }));
                                t_6.live()
                            },
                            Some(default_action_plain),
                        );

                        *a.add(3).m() = Rule::new(
                            {
                                *t_8.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t_7 = [self.identifier_expression.p()];
                                        t_7.p().raw()
                                    }));
                                t_8.live()
                            },
                            Some(default_action_plain),
                        );

                        *a.add(4).m() = Rule::new(
                            {
                                *t_11.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t_10 = [
                                            self.primary_expression.p(),
                                            self.token({
                                                *t_9.p().m() = string::with_value(c".".p(), rt::zeroed!(allocator<i8>));
                                                t_9.live()
                                            }),
                                            self.name.p(),
                                        ];
                                        t_10.p().raw()
                                    }));
                                t_11.live()
                            },
                            Some(make_field_access_expression_plain),
                        );

                        *a.add(5).m() = Rule::new(
                            {
                                *t_14.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t_13 = [
                                            self.primary_expression.p(),
                                            self.token({
                                                *t_12.p().m() =
                                                    string::with_value(c"->".p(), rt::zeroed!(allocator<i8>));
                                                t_12.live()
                                            }),
                                            self.name.p(),
                                        ];
                                        t_13.p().raw()
                                    }));
                                t_14.live()
                            },
                            Some(make_reference_field_access_expression_plain),
                        );

                        *a.add(6).m() = Rule::new(
                            {
                                *t_18.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t_17 = [
                                            self.primary_expression.p(),
                                            self.token({
                                                *t_15.p().m() =
                                                    string::with_value(c"[".p(), rt::zeroed!(allocator<i8>));
                                                t_15.live()
                                            }),
                                            self.expression,
                                            self.token({
                                                *t_16.p().m() =
                                                    string::with_value(c"]".p(), rt::zeroed!(allocator<i8>));
                                                t_16.live()
                                            }),
                                        ];
                                        t_17.p().raw()
                                    }));
                                t_18.live()
                            },
                            Some(make_element_access_expression_plain),
                        );

                        *a.add(7).m() = Rule::new(
                            {
                                *t_21.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t_19 = [self.integer_literal.p()];
                                        t_19.p().raw()
                                    }));
                                t_21.live()
                            },
                            Some(make_integer_literal_expression_plain),
                        );

                        *a.add(8).m() = Rule::new(
                            {
                                *t_23.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t_22 = [self.floating_point_literal.p()];
                                        t_22.p().raw()
                                    }));
                                t_23.live()
                            },
                            Some(make_floating_point_literal_expression_plain),
                        );

                        *a.add(9).m() = Rule::new(
                            {
                                *t_25.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t_24 = [self.string_literal.p()];
                                        t_24.p().raw()
                                    }));
                                t_25.live()
                            },
                            Some(make_string_literal_expression_plain),
                        );

                        *a.add(10).m() = Rule::new(
                            {
                                *t_27.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t_26 = [self.simple_type.p(), self.initializer_list.p()];
                                        t_26.p().raw()
                                    }));
                                t_27.live()
                            },
                            Some(make_struct_expression_plain),
                        );

                        *a.add(11).m() = Rule::new(
                            {
                                *t_29.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t_28 = [self.new_expression.p()];
                                        t_28.p().raw()
                                    }));
                                t_29.live()
                            },
                            Some(default_action_plain),
                        );

                        *a.add(12).m() = Rule::new(
                            {
                                *t_33.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t_32 = [
                                            self.token({
                                                *t_30.p().m() =
                                                    string::with_value(c"(".p(), rt::zeroed!(allocator<i8>));
                                                t_30.live()
                                            }),
                                            self.expression,
                                            self.token({
                                                *t_31.p().m() =
                                                    string::with_value(c")".p(), rt::zeroed!(allocator<i8>));
                                                t_31.live()
                                            }),
                                        ];
                                        t_32.p().raw()
                                    }));
                                t_33.live()
                            },
                            Some(default_action_plain),
                        );
                    }
                    t_20.live()
                })
                .raw(),
            ));
        }

        {
            let mut t = rt::room!([Ptr<Symbol>; 1]);
            rt::temp!(t_2, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_3, [string; 5]);
            rt::temp!(t_4, vector<string, allocator<string>>);
            let mut t_5 = rt::room!([Ptr<Symbol>; 2]);
            rt::temp!(t_6, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_7, string);
            let mut t_8 = rt::room!([Ptr<Symbol>; 2]);
            rt::temp!(t_9, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_10, string);
            let mut t_11 = rt::room!([Ptr<Symbol>; 2]);
            rt::temp!(t_12, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            let mut t_13 = rt::room!([Ptr<Symbol>; 2]);
            rt::temp!(t_14, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            let mut t_15 = rt::room!([Ptr<Symbol>; 2]);
            rt::temp!(t_16, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_17, [Rule; 6]);
            self.unary_expression.construct(initializer_list::<Rule>::of(
                ({
                    {
                        let a = t_17.p().cast::<Rule>();
                        *a.m() = Rule::new(
                            {
                                *t_2.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t = [self.primary_expression.p()];
                                        t.p().raw()
                                    }));
                                t_2.live()
                            },
                            Some(default_action_plain),
                        );

                        *a.add(1).m() = Rule::new(
                            {
                                *t_6.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t_5 = [
                                            self.one_of({
                                                *t_4.p().m() = vector::from_initializer_list_initializer_list_2(
                                                    initializer_list::<string>::of(
                                                        ({
                                                            *t_3.p().m() = [
                                                                string::with_value(
                                                                    c"+".p(),
                                                                    rt::zeroed!(allocator<i8>),
                                                                ),
                                                                string::with_value(
                                                                    c"-".p(),
                                                                    rt::zeroed!(allocator<i8>),
                                                                ),
                                                                string::with_value(
                                                                    c"!".p(),
                                                                    rt::zeroed!(allocator<i8>),
                                                                ),
                                                                string::with_value(
                                                                    c"~".p(),
                                                                    rt::zeroed!(allocator<i8>),
                                                                ),
                                                                string::with_value(
                                                                    c"&".p(),
                                                                    rt::zeroed!(allocator<i8>),
                                                                ),
                                                            ];
                                                            t_3.live()
                                                        })
                                                        .raw(),
                                                    ),
                                                );
                                                t_4.live()
                                            }),
                                            self.unary_expression.p(),
                                        ];
                                        t_5.p().raw()
                                    }));
                                t_6.live()
                            },
                            Some(make_unary_operator_plain),
                        );

                        *a.add(2).m() = Rule::new(
                            {
                                *t_9.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t_8 = [
                                            self.token({
                                                *t_7.p().m() = string::with_value(c"*".p(), rt::zeroed!(allocator<i8>));
                                                t_7.live()
                                            }),
                                            self.unary_expression.p(),
                                        ];
                                        t_8.p().raw()
                                    }));
                                t_9.live()
                            },
                            Some(make_dereference_expression_plain),
                        );

                        *a.add(3).m() = Rule::new(
                            {
                                *t_12.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t_11 = [
                                            self.token({
                                                *t_10.p().m() =
                                                    string::with_value(c"...".p(), rt::zeroed!(allocator<i8>));
                                                t_10.live()
                                            }),
                                            self.unary_expression.p(),
                                        ];
                                        t_11.p().raw()
                                    }));
                                t_12.live()
                            },
                            Some(make_spread_expression_plain),
                        );

                        *a.add(4).m() = Rule::new(
                            {
                                *t_14.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t_13 = [self.increment_decrement_operator.p(), self.unary_expression.p()];
                                        t_13.p().raw()
                                    }));
                                t_14.live()
                            },
                            Some(make_increment_decrement_expression_prefix_plain),
                        );

                        *a.add(5).m() = Rule::new(
                            {
                                *t_16.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t_15 = [self.unary_expression.p(), self.increment_decrement_operator.p()];
                                        t_15.p().raw()
                                    }));
                                t_16.live()
                            },
                            Some(make_increment_decrement_expression_postfix_plain),
                        );
                    }
                    t_17.live()
                })
                .raw(),
            ));
        }

        self.m().multiplicative_expression = {
            self.binary_operator(
                self.unary_expression.p(),
                self.one_of(Ptr::to(
                    &mut rt::scoped(vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(
                        initializer_list::<string>::of(
                            &rt::scoped([
                                string::with_value(c"*".p(), rt::zeroed!(allocator<i8>)),
                                string::with_value(c"/".p(), rt::zeroed!(allocator<i8>)),
                                string::with_value(c"%".p(), rt::zeroed!(allocator<i8>)),
                            ])
                            .0,
                        ),
                    ))
                    .0,
                )),
            )
        };
        self.m().additive_expression = {
            self.binary_operator(
                self.multiplicative_expression,
                self.one_of(Ptr::to(
                    &mut rt::scoped(vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(
                        initializer_list::<string>::of(
                            &rt::scoped([
                                string::with_value(c"+".p(), rt::zeroed!(allocator<i8>)),
                                string::with_value(c"-".p(), rt::zeroed!(allocator<i8>)),
                            ])
                            .0,
                        ),
                    ))
                    .0,
                )),
            )
        };
        self.shift_operator.construct(initializer_list::<Rule>::of(
            &rt::scoped([
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::<Ptr<Symbol>>::of(&[self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c"<<".p(), rt::zeroed!(allocator<i8>))).0,
                            ))]),
                        ))
                        .0,
                    ),
                    Some(make_identifier_from_matched_input_plain),
                ),
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::<Ptr<Symbol>>::of(&[
                                self.token(Ptr::to(
                                    &mut rt::scoped(string::with_value(c">".p(), rt::zeroed!(allocator<i8>))).0,
                                )),
                                self.token(Ptr::to(
                                    &mut rt::scoped(string::with_value(c">".p(), rt::zeroed!(allocator<i8>))).0,
                                )),
                            ]),
                        ))
                        .0,
                    ),
                    Some(make_right_shift_identifier_plain),
                ),
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::<Ptr<Symbol>>::of(&[
                                self.token(Ptr::to(
                                    &mut rt::scoped(string::with_value(c">".p(), rt::zeroed!(allocator<i8>))).0,
                                )),
                                self.token(Ptr::to(
                                    &mut rt::scoped(string::with_value(c">".p(), rt::zeroed!(allocator<i8>))).0,
                                )),
                                self.token(Ptr::to(
                                    &mut rt::scoped(string::with_value(c">".p(), rt::zeroed!(allocator<i8>))).0,
                                )),
                            ]),
                        ))
                        .0,
                    ),
                    Some(make_right_shift_identifier_plain),
                ),
            ])
            .0,
        ));

        self.m().shift_expression = self.binary_operator(self.additive_expression, self.shift_operator.p());
        self.relational_expression.construct(initializer_list::<Rule>::of(
            &rt::scoped([
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::of(&[self.shift_expression]),
                        ))
                        .0,
                    ),
                    Some(default_action_plain),
                ),
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::of(&[
                                self.shift_expression,
                                self.one_of(Ptr::to(
                                    &mut rt::scoped(
                                        vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(
                                            initializer_list::<string>::of(
                                                &rt::scoped([
                                                    string::with_value(c"<".p(), rt::zeroed!(allocator<i8>)),
                                                    string::with_value(c">".p(), rt::zeroed!(allocator<i8>)),
                                                    string::with_value(c"<=".p(), rt::zeroed!(allocator<i8>)),
                                                    string::with_value(c">=".p(), rt::zeroed!(allocator<i8>)),
                                                ])
                                                .0,
                                            ),
                                        ),
                                    )
                                    .0,
                                )),
                                self.shift_expression,
                            ]),
                        ))
                        .0,
                    ),
                    Some(make_binary_operator_plain),
                ),
            ])
            .0,
        ));

        self.m().equality_expression = {
            self.binary_operator(
                self.relational_expression.p(),
                self.one_of(Ptr::to(
                    &mut rt::scoped(vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(
                        initializer_list::<string>::of(
                            &rt::scoped([
                                string::with_value(c"==".p(), rt::zeroed!(allocator<i8>)),
                                string::with_value(c"!=".p(), rt::zeroed!(allocator<i8>)),
                            ])
                            .0,
                        ),
                    ))
                    .0,
                )),
            )
        };
        self.m().bitwise_expression = {
            self.binary_operator(
                self.equality_expression,
                self.one_of(Ptr::to(
                    &mut rt::scoped(vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(
                        initializer_list::<string>::of(
                            &rt::scoped([
                                string::with_value(c"&".p(), rt::zeroed!(allocator<i8>)),
                                string::with_value(c"|".p(), rt::zeroed!(allocator<i8>)),
                            ])
                            .0,
                        ),
                    ))
                    .0,
                )),
            )
        };
        self.logical_and_expression.construct(initializer_list::<Rule>::of(
            &rt::scoped([
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::of(&[self.bitwise_expression]),
                        ))
                        .0,
                    ),
                    Some(default_action_plain),
                ),
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::of(&[
                                self.logical_and_expression.p(),
                                self.token(Ptr::to(
                                    &mut rt::scoped(string::with_value(c"&&".p(), rt::zeroed!(allocator<i8>))).0,
                                )),
                                self.bitwise_expression,
                            ]),
                        ))
                        .0,
                    ),
                    Some(make_logical_and_expression_plain),
                ),
            ])
            .0,
        ));

        self.logical_or_expression.construct(initializer_list::<Rule>::of(
            &rt::scoped([
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::of(&[self.logical_and_expression.p()]),
                        ))
                        .0,
                    ),
                    Some(default_action_plain),
                ),
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::of(&[
                                self.logical_or_expression.p(),
                                self.token(Ptr::to(
                                    &mut rt::scoped(string::with_value(c"||".p(), rt::zeroed!(allocator<i8>))).0,
                                )),
                                self.logical_and_expression.p(),
                            ]),
                        ))
                        .0,
                    ),
                    Some(make_logical_or_expression_plain),
                ),
            ])
            .0,
        ));

        self.conditional_expression.construct(initializer_list::<Rule>::of(
            &rt::scoped([
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::of(&[self.logical_or_expression.p()]),
                        ))
                        .0,
                    ),
                    Some(default_action_plain),
                ),
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::of(&[
                                self.logical_or_expression.p(),
                                self.token(Ptr::to(
                                    &mut rt::scoped(string::with_value(c"?".p(), rt::zeroed!(allocator<i8>))).0,
                                )),
                                self.expression,
                                self.token(Ptr::to(
                                    &mut rt::scoped(string::with_value(c":".p(), rt::zeroed!(allocator<i8>))).0,
                                )),
                                self.conditional_expression.p(),
                            ]),
                        ))
                        .0,
                    ),
                    Some(make_conditional_expression_plain),
                ),
            ])
            .0,
        ));

        {
            rt::temp!(t, string);
            rt::temp!(t_2, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_3, [string; 11]);
            rt::temp!(t_4, vector<string, allocator<string>>);
            rt::temp!(t_5, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_6, [Rule; 2]);
            self.assignment_operator.construct(initializer_list::<Rule>::of(
                ({
                    *t_6.p().m() = [
                        Rule::new(
                            {
                                *t_2.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of(&[self
                                        .token({
                                            *t.p().m() = string::with_value(c"=".p(), rt::zeroed!(allocator<i8>));
                                            t.live()
                                        })]));
                                t_2.live()
                            },
                            Some(Grammar::yield_default_value_plain_string_optional),
                        ),
                        Rule::new(
                            {
                                *t_5.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of(&[self
                                        .one_of({
                                            *t_4.p().m() =
                                                vector::from_initializer_list_initializer_list_2(initializer_list::<
                                                    string,
                                                >::of(
                                                    ({
                                                        {
                                                            let a = t_3.p().cast::<string>();
                                                            *a.m() = string::with_value(
                                                                c"*=".p(),
                                                                rt::zeroed!(allocator<i8>),
                                                            );

                                                            *a.add(1).m() = string::with_value(
                                                                c"/=".p(),
                                                                rt::zeroed!(allocator<i8>),
                                                            );

                                                            *a.add(2).m() = string::with_value(
                                                                c"%=".p(),
                                                                rt::zeroed!(allocator<i8>),
                                                            );

                                                            *a.add(3).m() = string::with_value(
                                                                c"+=".p(),
                                                                rt::zeroed!(allocator<i8>),
                                                            );

                                                            *a.add(4).m() = string::with_value(
                                                                c"-=".p(),
                                                                rt::zeroed!(allocator<i8>),
                                                            );

                                                            *a.add(5).m() = string::with_value(
                                                                c"<<=".p(),
                                                                rt::zeroed!(allocator<i8>),
                                                            );

                                                            *a.add(6).m() = string::with_value(
                                                                c">>=".p(),
                                                                rt::zeroed!(allocator<i8>),
                                                            );

                                                            *a.add(7).m() = string::with_value(
                                                                c">>>=".p(),
                                                                rt::zeroed!(allocator<i8>),
                                                            );

                                                            *a.add(8).m() = string::with_value(
                                                                c"&=".p(),
                                                                rt::zeroed!(allocator<i8>),
                                                            );

                                                            *a.add(9).m() = string::with_value(
                                                                c"^=".p(),
                                                                rt::zeroed!(allocator<i8>),
                                                            );

                                                            *a.add(10).m() = string::with_value(
                                                                c"|=".p(),
                                                                rt::zeroed!(allocator<i8>),
                                                            );
                                                        }
                                                        t_3.live()
                                                    })
                                                    .raw(),
                                                ));
                                            t_4.live()
                                        })]));
                                t_5.live()
                            },
                            Some(extract_assignment_operator_plain),
                        ),
                    ];
                    t_6.live()
                })
                .raw(),
            ));
        }

        self.assignment_expression.construct(initializer_list::<Rule>::of(
            &rt::scoped([
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::of(&[self.conditional_expression.p()]),
                        ))
                        .0,
                    ),
                    Some(default_action_plain),
                ),
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::of(&[
                                self.conditional_expression.p(),
                                self.assignment_operator.p(),
                                self.assignment_expression.p(),
                            ]),
                        ))
                        .0,
                    ),
                    Some(make_assignment_expression_plain),
                ),
            ])
            .0,
        ));

        self.block.construct(initializer_list::<Rule>::of(
            &rt::scoped([Rule::new(
                Ptr::to(
                    &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                        initializer_list::<Ptr<Symbol>>::of(&[
                            self.check_if(self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c"deferred".p(), rt::zeroed!(allocator<i8>))).0,
                            ))),
                            self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c"{".p(), rt::zeroed!(allocator<i8>))).0,
                            )),
                            self.list_allow_if_annotation::<Ptr<Statement>>(self.statement.p(), optional_2::new()),
                            self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c"}".p(), rt::zeroed!(allocator<i8>))).0,
                            )),
                        ]),
                    ))
                    .0,
                ),
                Some(make_block_statement_plain),
            )])
            .0,
        ));

        self.try_handler.construct(initializer_list::<Rule>::of(
            &rt::scoped([
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::of(&[
                                self.token(Ptr::to(
                                    &mut rt::scoped(string::with_value(c"label".p(), rt::zeroed!(allocator<i8>))).0,
                                )),
                                self.name.p(),
                                self.try_or_default_parameter_list(self.parameter_list_no_vararg.p()),
                                self.block.p(),
                            ]),
                        ))
                        .0,
                    ),
                    Some(make_label_block_plain),
                ),
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::of(&[
                                self.token(Ptr::to(
                                    &mut rt::scoped(string::with_value(c"catch".p(), rt::zeroed!(allocator<i8>))).0,
                                )),
                                self.token(Ptr::to(
                                    &mut rt::scoped(string::with_value(c"(".p(), rt::zeroed!(allocator<i8>))).0,
                                )),
                                self.list::<string>(
                                    self.identifier.p(),
                                    optional_2::<Ptr<Symbol>>::from_value(self.token(Ptr::to(
                                        &mut rt::scoped(string::with_value(c",".p(), rt::zeroed!(allocator<i8>))).0,
                                    ))),
                                ),
                                self.token(Ptr::to(
                                    &mut rt::scoped(string::with_value(c")".p(), rt::zeroed!(allocator<i8>))).0,
                                )),
                                self.block.p(),
                            ]),
                        ))
                        .0,
                    ),
                    Some(make_catch_block_plain),
                ),
            ])
            .0,
        ));

        self.expression_with_source.construct(initializer_list::<Rule>::of(
            &rt::scoped([Rule::new(
                Ptr::to(
                    &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                        initializer_list::of(&[self.expression]),
                    ))
                    .0,
                ),
                Some(make_expression_with_source_plain),
            )])
            .0,
        ));

        self.m().optional_type_specifier = {
            self.optional::<Ptr<TypeExpression>, optional_2<Ptr<TypeExpression>>>(
                self.sequence(Ptr::to(
                    &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                        initializer_list::of(&[
                            self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c":".p(), rt::zeroed!(allocator<i8>))).0,
                            )),
                            self.type_.p(),
                        ]),
                    ))
                    .0,
                )),
            )
        };
        self.enum_entry.construct(initializer_list::<Rule>::of(
            &rt::scoped([Rule::new(
                Ptr::to(
                    &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                        initializer_list::of(&[self.annotations, self.name.p(), self.optional_type_specifier]),
                    ))
                    .0,
                ),
                Some(make_enum_entry_plain),
            )])
            .0,
        ));

        self.var_declaration.construct(initializer_list::<Rule>::of(
            &rt::scoped([Rule::new(
                Ptr::to(
                    &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                        initializer_list::of(&[
                            self.one_of(Ptr::to(
                                &mut rt::scoped(
                                    vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(
                                        initializer_list::<string>::of(
                                            &rt::scoped([
                                                string::with_value(c"let".p(), rt::zeroed!(allocator<i8>)),
                                                string::with_value(c"const".p(), rt::zeroed!(allocator<i8>)),
                                            ])
                                            .0,
                                        ),
                                    ),
                                )
                                .0,
                            )),
                            self.name.p(),
                            self.optional_type_specifier,
                        ]),
                    ))
                    .0,
                ),
                Some(make_var_declaration_statement_plain),
            )])
            .0,
        ));

        self.var_declaration_with_initialization.construct(initializer_list::<Rule>::of(
            &rt::scoped([Rule::new(
                Ptr::to(
                    &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                        initializer_list::of(&[
                            self.one_of(Ptr::to(
                                &mut rt::scoped(
                                    vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(
                                        initializer_list::<string>::of(
                                            &rt::scoped([
                                                string::with_value(c"let".p(), rt::zeroed!(allocator<i8>)),
                                                string::with_value(c"const".p(), rt::zeroed!(allocator<i8>)),
                                            ])
                                            .0,
                                        ),
                                    ),
                                )
                                .0,
                            )),
                            self.name.p(),
                            self.optional_type_specifier,
                            self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c"=".p(), rt::zeroed!(allocator<i8>))).0,
                            )),
                            self.expression,
                        ]),
                    ))
                    .0,
                ),
                Some(make_var_declaration_statement_plain),
            )])
            .0,
        ));

        {
            let mut t = rt::room!([Ptr<Symbol>; 1]);
            rt::temp!(t_2, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_3, string);
            let mut t_4 = rt::room!([Ptr<Symbol>; 2]);
            rt::temp!(t_5, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_6, string);
            let mut t_7 = rt::room!([Ptr<Symbol>; 2]);
            rt::temp!(t_8, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_9, string);
            let mut t_10 = rt::room!([Ptr<Symbol>; 1]);
            rt::temp!(t_11, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_12, string);
            let mut t_13 = rt::room!([Ptr<Symbol>; 1]);
            rt::temp!(t_14, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_15, string);
            let mut t_16 = rt::room!([Ptr<Symbol>; 3]);
            rt::temp!(t_17, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_18, [string; 2]);
            rt::temp!(t_19, vector<string, allocator<string>>);
            let mut t_20 = rt::room!([Ptr<Symbol>; 1]);
            rt::temp!(t_21, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_22, [Rule; 7]);
            self.atomar_statement.construct(initializer_list::<Rule>::of(
                ({
                    {
                        let a = t_22.p().cast::<Rule>();
                        *a.m() = Rule::new(
                            {
                                *t_2.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t = [self.expression];
                                        t.p().raw()
                                    }));
                                t_2.live()
                            },
                            Some(make_expression_statement_plain),
                        );

                        *a.add(1).m() = Rule::new(
                            {
                                *t_5.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t_4 = [
                                            self.token({
                                                *t_3.p().m() =
                                                    string::with_value(c"return".p(), rt::zeroed!(allocator<i8>));
                                                t_3.live()
                                            }),
                                            self.optional::<Ptr<Expression>, optional_2<Ptr<Expression>>>(
                                                self.expression,
                                            ),
                                        ];
                                        t_4.p().raw()
                                    }));
                                t_5.live()
                            },
                            Some(make_return_statement_plain),
                        );

                        *a.add(2).m() = Rule::new(
                            {
                                *t_8.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t_7 = [
                                            self.token({
                                                *t_6.p().m() =
                                                    string::with_value(c"tail".p(), rt::zeroed!(allocator<i8>));
                                                t_6.live()
                                            }),
                                            self.call_expression.p(),
                                        ];
                                        t_7.p().raw()
                                    }));
                                t_8.live()
                            },
                            Some(make_tail_call_statement_plain),
                        );

                        *a.add(3).m() = Rule::new(
                            {
                                *t_11.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t_10 = [self.token({
                                            *t_9.p().m() = string::with_value(c"break".p(), rt::zeroed!(allocator<i8>));
                                            t_9.live()
                                        })];
                                        t_10.p().raw()
                                    }));
                                t_11.live()
                            },
                            Some(make_break_statement_plain),
                        );

                        *a.add(4).m() = Rule::new(
                            {
                                *t_14.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t_13 = [self.token({
                                            *t_12.p().m() =
                                                string::with_value(c"continue".p(), rt::zeroed!(allocator<i8>));
                                            t_12.live()
                                        })];
                                        t_13.p().raw()
                                    }));
                                t_14.live()
                            },
                            Some(make_continue_statement_plain),
                        );

                        *a.add(5).m() = Rule::new(
                            {
                                *t_17.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t_16 = [
                                            self.token({
                                                *t_15.p().m() =
                                                    string::with_value(c"goto".p(), rt::zeroed!(allocator<i8>));
                                                t_15.live()
                                            }),
                                            self.name.p(),
                                            self.try_or_default_expression_vector(self.argument_list.p()),
                                        ];
                                        t_16.p().raw()
                                    }));
                                t_17.live()
                            },
                            Some(make_goto_statement_plain),
                        );

                        *a.add(6).m() = Rule::new(
                            {
                                *t_21.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t_20 = [self.one_of({
                                            *t_19.p().m() =
                                                vector::from_initializer_list_initializer_list_2(initializer_list::<
                                                    string,
                                                >::of(
                                                    ({
                                                        *t_18.p().m() = [
                                                            string::with_value(
                                                                c"debug".p(),
                                                                rt::zeroed!(allocator<i8>),
                                                            ),
                                                            string::with_value(
                                                                c"unreachable".p(),
                                                                rt::zeroed!(allocator<i8>),
                                                            ),
                                                        ];
                                                        t_18.live()
                                                    })
                                                    .raw(),
                                                ));
                                            t_19.live()
                                        })];
                                        t_20.p().raw()
                                    }));
                                t_21.live()
                            },
                            Some(make_debug_statement_plain),
                        );
                    }
                    t_22.live()
                })
                .raw(),
            ));
        }

        {
            let mut t = rt::room!([Ptr<Symbol>; 1]);
            rt::temp!(t_2, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_3, string);
            let mut t_4 = rt::room!([Ptr<Symbol>; 2]);
            rt::temp!(t_5, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_6, string);
            let mut t_7 = rt::room!([Ptr<Symbol>; 2]);
            rt::temp!(t_8, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_9, string);
            let mut t_10 = rt::room!([Ptr<Symbol>; 2]);
            rt::temp!(t_11, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_12, string);
            rt::temp!(t_13, string);
            rt::temp!(t_14, string);
            rt::temp!(t_15, string);
            rt::temp!(t_16, string);
            let mut t_17 = rt::room!([Ptr<Symbol>; 2]);
            rt::temp!(t_18, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            let mut t_19 = rt::room!([Ptr<Symbol>; 7]);
            rt::temp!(t_20, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_21, string);
            rt::temp!(t_22, string);
            rt::temp!(t_23, string);
            rt::temp!(t_24, string);
            rt::temp!(t_25, string);
            let mut t_26 = rt::room!([Ptr<Symbol>; 7]);
            rt::temp!(t_27, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_28, string);
            let mut t_29 = rt::room!([Ptr<Symbol>; 3]);
            rt::temp!(t_30, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_31, [string; 4]);
            rt::temp!(t_32, vector<string, allocator<string>>);
            rt::temp!(t_33, string);
            rt::temp!(t_34, string);
            rt::temp!(t_35, string);
            let mut t_36 = rt::room!([Ptr<Symbol>; 5]);
            rt::temp!(t_37, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_38, string);
            rt::temp!(t_39, string);
            rt::temp!(t_40, string);
            let mut t_41 = rt::room!([Ptr<Symbol>; 5]);
            rt::temp!(t_42, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_43, string);
            rt::temp!(t_44, string);
            rt::temp!(t_45, string);
            rt::temp!(t_46, string);
            rt::temp!(t_47, string);
            let mut t_48 = rt::room!([Ptr<Symbol>; 9]);
            rt::temp!(t_49, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_50, [Rule; 10]);
            self.statement.construct(initializer_list::<Rule>::of(
                ({
                    {
                        let a = t_50.p().cast::<Rule>();
                        *a.m() = Rule::new(
                            {
                                *t_2.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t = [self.block.p()];
                                        t.p().raw()
                                    }));
                                t_2.live()
                            },
                            Some(default_action_plain),
                        );

                        *a.add(1).m() = Rule::new(
                            {
                                *t_5.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t_4 = [
                                            self.atomar_statement.p(),
                                            self.token({
                                                *t_3.p().m() = string::with_value(c";".p(), rt::zeroed!(allocator<i8>));
                                                t_3.live()
                                            }),
                                        ];
                                        t_4.p().raw()
                                    }));
                                t_5.live()
                            },
                            Some(default_action_plain),
                        );

                        *a.add(2).m() = Rule::new(
                            {
                                *t_8.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t_7 = [
                                            self.var_declaration.p(),
                                            self.token({
                                                *t_6.p().m() = string::with_value(c";".p(), rt::zeroed!(allocator<i8>));
                                                t_6.live()
                                            }),
                                        ];
                                        t_7.p().raw()
                                    }));
                                t_8.live()
                            },
                            Some(default_action_plain),
                        );

                        *a.add(3).m() = Rule::new(
                            {
                                *t_11.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t_10 = [
                                            self.var_declaration_with_initialization.p(),
                                            self.token({
                                                *t_9.p().m() = string::with_value(c";".p(), rt::zeroed!(allocator<i8>));
                                                t_9.live()
                                            }),
                                        ];
                                        t_10.p().raw()
                                    }));
                                t_11.live()
                            },
                            Some(default_action_plain),
                        );

                        *a.add(4).m() = Rule::new(
                            {
                                *t_20.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t_19 = [
                                            self.token({
                                                *t_12.p().m() =
                                                    string::with_value(c"if".p(), rt::zeroed!(allocator<i8>));
                                                t_12.live()
                                            }),
                                            self.check_if(self.token({
                                                *t_13.p().m() =
                                                    string::with_value(c"constexpr".p(), rt::zeroed!(allocator<i8>));
                                                t_13.live()
                                            })),
                                            self.token({
                                                *t_14.p().m() =
                                                    string::with_value(c"(".p(), rt::zeroed!(allocator<i8>));
                                                t_14.live()
                                            }),
                                            self.expression,
                                            self.token({
                                                *t_15.p().m() =
                                                    string::with_value(c")".p(), rt::zeroed!(allocator<i8>));
                                                t_15.live()
                                            }),
                                            self.statement.p(),
                                            self.optional::<Ptr<Statement>, optional_2<Ptr<Statement>>>(self.sequence(
                                                {
                                                    *t_18.p().m() =
                                                        vector::from_initializer_list_ptr(initializer_list::<
                                                            Ptr<Symbol>,
                                                        >::of(
                                                            {
                                                            t_17 = [
                                                                self.token({
                                                                    *t_16.p().m() = string::with_value(
                                                                        c"else".p(),
                                                                        rt::zeroed!(allocator<i8>),
                                                                    );
                                                                    t_16.live()
                                                                }),
                                                                self.statement.p(),
                                                            ];
                                                            t_17.p().raw()
                                                        }
                                                        ));
                                                    t_18.live()
                                                },
                                            )),
                                        ];
                                        t_19.p().raw()
                                    }));
                                t_20.live()
                            },
                            Some(make_if_statement_plain),
                        );

                        *a.add(5).m() = Rule::new(
                            {
                                *t_27.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t_26 = [
                                            self.token({
                                                *t_21.p().m() =
                                                    string::with_value(c"typeswitch".p(), rt::zeroed!(allocator<i8>));
                                                t_21.live()
                                            }),
                                            self.token({
                                                *t_22.p().m() =
                                                    string::with_value(c"(".p(), rt::zeroed!(allocator<i8>));
                                                t_22.live()
                                            }),
                                            self.expression,
                                            self.token({
                                                *t_23.p().m() =
                                                    string::with_value(c")".p(), rt::zeroed!(allocator<i8>));
                                                t_23.live()
                                            }),
                                            self.token({
                                                *t_24.p().m() =
                                                    string::with_value(c"{".p(), rt::zeroed!(allocator<i8>));
                                                t_24.live()
                                            }),
                                            self.nonempty_list_allow_if_annotation_typeswitch_case(
                                                self.typeswitch_case.p(),
                                                optional_2::new(),
                                            ),
                                            self.token({
                                                *t_25.p().m() =
                                                    string::with_value(c"}".p(), rt::zeroed!(allocator<i8>));
                                                t_25.live()
                                            }),
                                        ];
                                        t_26.p().raw()
                                    }));
                                t_27.live()
                            },
                            Some(make_typeswitch_statement_plain),
                        );

                        *a.add(6).m() = Rule::new(
                            {
                                *t_30.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t_29 = [
                                            self.token({
                                                *t_28.p().m() =
                                                    string::with_value(c"try".p(), rt::zeroed!(allocator<i8>));
                                                t_28.live()
                                            }),
                                            self.block.p(),
                                            self.list::<Ptr<TryHandler>>(self.try_handler.p(), optional_2::new()),
                                        ];
                                        t_29.p().raw()
                                    }));
                                t_30.live()
                            },
                            Some(make_try_label_expression_plain),
                        );

                        *a.add(7).m() = Rule::new(
                            {
                                *t_37.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t_36 = [
                                            self.one_of({
                                                *t_32.p().m() = vector::from_initializer_list_initializer_list_2(
                                                    initializer_list::<string>::of(
                                                        ({
                                                            *t_31.p().m() = [
                                                                string::with_value(
                                                                    c"dcheck".p(),
                                                                    rt::zeroed!(allocator<i8>),
                                                                ),
                                                                string::with_value(
                                                                    c"check".p(),
                                                                    rt::zeroed!(allocator<i8>),
                                                                ),
                                                                string::with_value(
                                                                    c"sbxcheck".p(),
                                                                    rt::zeroed!(allocator<i8>),
                                                                ),
                                                                string::with_value(
                                                                    c"static_assert".p(),
                                                                    rt::zeroed!(allocator<i8>),
                                                                ),
                                                            ];
                                                            t_31.live()
                                                        })
                                                        .raw(),
                                                    ),
                                                );
                                                t_32.live()
                                            }),
                                            self.token({
                                                *t_33.p().m() =
                                                    string::with_value(c"(".p(), rt::zeroed!(allocator<i8>));
                                                t_33.live()
                                            }),
                                            self.expression_with_source.p(),
                                            self.token({
                                                *t_34.p().m() =
                                                    string::with_value(c")".p(), rt::zeroed!(allocator<i8>));
                                                t_34.live()
                                            }),
                                            self.token({
                                                *t_35.p().m() =
                                                    string::with_value(c";".p(), rt::zeroed!(allocator<i8>));
                                                t_35.live()
                                            }),
                                        ];
                                        t_36.p().raw()
                                    }));
                                t_37.live()
                            },
                            Some(make_assert_statement_plain),
                        );

                        *a.add(8).m() = Rule::new(
                            {
                                *t_42.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t_41 = [
                                            self.token({
                                                *t_38.p().m() =
                                                    string::with_value(c"while".p(), rt::zeroed!(allocator<i8>));
                                                t_38.live()
                                            }),
                                            self.token({
                                                *t_39.p().m() =
                                                    string::with_value(c"(".p(), rt::zeroed!(allocator<i8>));
                                                t_39.live()
                                            }),
                                            self.expression,
                                            self.token({
                                                *t_40.p().m() =
                                                    string::with_value(c")".p(), rt::zeroed!(allocator<i8>));
                                                t_40.live()
                                            }),
                                            self.statement.p(),
                                        ];
                                        t_41.p().raw()
                                    }));
                                t_42.live()
                            },
                            Some(make_while_statement_plain),
                        );

                        *a.add(9).m() = Rule::new(
                            {
                                *t_49.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t_48 = [
                                            self.token({
                                                *t_43.p().m() =
                                                    string::with_value(c"for".p(), rt::zeroed!(allocator<i8>));
                                                t_43.live()
                                            }),
                                            self.token({
                                                *t_44.p().m() =
                                                    string::with_value(c"(".p(), rt::zeroed!(allocator<i8>));
                                                t_44.live()
                                            }),
                                            self.optional::<Ptr<Statement>, optional_2<Ptr<Statement>>>(
                                                self.var_declaration_with_initialization.p(),
                                            ),
                                            self.token({
                                                *t_45.p().m() =
                                                    string::with_value(c";".p(), rt::zeroed!(allocator<i8>));
                                                t_45.live()
                                            }),
                                            self.optional::<Ptr<Expression>, optional_2<Ptr<Expression>>>(
                                                self.expression,
                                            ),
                                            self.token({
                                                *t_46.p().m() =
                                                    string::with_value(c";".p(), rt::zeroed!(allocator<i8>));
                                                t_46.live()
                                            }),
                                            self.optional::<Ptr<Expression>, optional_2<Ptr<Expression>>>(
                                                self.expression,
                                            ),
                                            self.token({
                                                *t_47.p().m() =
                                                    string::with_value(c")".p(), rt::zeroed!(allocator<i8>));
                                                t_47.live()
                                            }),
                                            self.statement.p(),
                                        ];
                                        t_48.p().raw()
                                    }));
                                t_49.live()
                            },
                            Some(make_for_loop_statement_plain),
                        );
                    }
                    t_50.live()
                })
                .raw(),
            ));
        }

        self.typeswitch_case.construct(initializer_list::<Rule>::of(
            &rt::scoped([Rule::new(
                Ptr::to(
                    &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                        initializer_list::of(&[
                            self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c"case".p(), rt::zeroed!(allocator<i8>))).0,
                            )),
                            self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c"(".p(), rt::zeroed!(allocator<i8>))).0,
                            )),
                            self.optional::<Ptr<Identifier>, optional_2<Ptr<Identifier>>>(
                                self.sequence(Ptr::to(
                                    &mut rt::scoped(
                                        vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                                            initializer_list::of(&[
                                                self.name.p(),
                                                self.token(Ptr::to(
                                                    &mut rt::scoped(string::with_value(
                                                        c":".p(),
                                                        rt::zeroed!(allocator<i8>),
                                                    ))
                                                    .0,
                                                )),
                                            ]),
                                        ),
                                    )
                                    .0,
                                )),
                            ),
                            self.type_.p(),
                            self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c")".p(), rt::zeroed!(allocator<i8>))).0,
                            )),
                            self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c":".p(), rt::zeroed!(allocator<i8>))).0,
                            )),
                            self.block.p(),
                        ]),
                    ))
                    .0,
                ),
                Some(make_typeswitch_case_plain),
            )])
            .0,
        ));

        self.optional_body.construct(initializer_list::<Rule>::of(
            &rt::scoped([
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::of(&[self.block.p()]),
                        ))
                        .0,
                    ),
                    Some(Grammar::cast_parse_result_plain_statement_optional),
                ),
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::<Ptr<Symbol>>::of(&[self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c";".p(), rt::zeroed!(allocator<i8>))).0,
                            ))]),
                        ))
                        .0,
                    ),
                    Some(Grammar::yield_default_value_plain_statement_optional),
                ),
            ])
            .0,
        ));

        self.method.construct(initializer_list::<Rule>::of(
            &rt::scoped([Rule::new(
                Ptr::to(
                    &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                        initializer_list::of(&[
                            self.check_if(self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c"transitioning".p(), rt::zeroed!(allocator<i8>))).0,
                            ))),
                            self.optional::<string, OptionalStringBasicString>(
                                self.sequence(Ptr::to(
                                    &mut rt::scoped(
                                        vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                                            initializer_list::of(&[
                                                self.token(Ptr::to(
                                                    &mut rt::scoped(string::with_value(
                                                        c"operator".p(),
                                                        rt::zeroed!(allocator<i8>),
                                                    ))
                                                    .0,
                                                )),
                                                self.external_string.p(),
                                            ]),
                                        ),
                                    )
                                    .0,
                                )),
                            ),
                            self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c"macro".p(), rt::zeroed!(allocator<i8>))).0,
                            )),
                            self.name.p(),
                            self.parameter_list_no_vararg.p(),
                            self.return_type.p(),
                            self.optional_label_list,
                            self.block.p(),
                        ]),
                    ))
                    .0,
                ),
                Some(make_method_declaration_plain),
            )])
            .0,
        ));

        self.optional_class_body.construct(initializer_list::<Rule>::of(
            &rt::scoped([
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::<Ptr<Symbol>>::of(&[
                                self.token(Ptr::to(
                                    &mut rt::scoped(string::with_value(c"{".p(), rt::zeroed!(allocator<i8>))).0,
                                )),
                                self.list::<Ptr<Declaration>>(self.method.p(), optional_2::new()),
                                self.list::<ClassFieldExpression>(self.class_field.p(), optional_2::new()),
                                self.token(Ptr::to(
                                    &mut rt::scoped(string::with_value(c"}".p(), rt::zeroed!(allocator<i8>))).0,
                                )),
                            ]),
                        ))
                        .0,
                    ),
                    Some(make_class_body_plain),
                ),
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::<Ptr<Symbol>>::of(&[self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c";".p(), rt::zeroed!(allocator<i8>))).0,
                            ))]),
                        ))
                        .0,
                    ),
                    Some(Grammar::yield_default_value_plain_class_body),
                ),
            ])
            .0,
        ));

        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            let mut t_5 = rt::room!([Ptr<Symbol>; 8]);
            rt::temp!(t_6, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_7, string);
            rt::temp!(t_8, string);
            rt::temp!(t_9, string);
            rt::temp!(t_10, string);
            let mut t_11 = rt::room!([Ptr<Symbol>; 7]);
            rt::temp!(t_12, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_13, string);
            rt::temp!(t_14, string);
            rt::temp!(t_15, [string; 2]);
            rt::temp!(t_16, vector<string, allocator<string>>);
            rt::temp!(t_17, string);
            rt::temp!(t_18, string);
            let mut t_19 = rt::room!([Ptr<Symbol>; 2]);
            rt::temp!(t_20, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            let mut t_21 = rt::room!([Ptr<Symbol>; 9]);
            rt::temp!(t_22, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_23, string);
            rt::temp!(t_24, string);
            rt::temp!(t_25, string);
            let mut t_26 = rt::room!([Ptr<Symbol>; 8]);
            rt::temp!(t_27, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_28, string);
            rt::temp!(t_29, string);
            rt::temp!(t_30, string);
            rt::temp!(t_31, string);
            rt::temp!(t_32, string);
            let mut t_33 = rt::room!([Ptr<Symbol>; 9]);
            rt::temp!(t_34, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_35, string);
            rt::temp!(t_36, string);
            rt::temp!(t_37, string);
            let mut t_38 = rt::room!([Ptr<Symbol>; 2]);
            rt::temp!(t_39, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_40, string);
            let mut t_41 = rt::room!([Ptr<Symbol>; 2]);
            rt::temp!(t_42, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_43, string);
            let mut t_44 = rt::room!([Ptr<Symbol>; 2]);
            rt::temp!(t_45, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_46, string);
            let mut t_47 = rt::room!([Ptr<Symbol>; 9]);
            rt::temp!(t_48, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_49, string);
            rt::temp!(t_50, string);
            rt::temp!(t_51, string);
            let mut t_52 = rt::room!([Ptr<Symbol>; 6]);
            rt::temp!(t_53, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_54, string);
            let mut t_55 = rt::room!([Ptr<Symbol>; 6]);
            rt::temp!(t_56, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_57, string);
            rt::temp!(t_58, string);
            rt::temp!(t_59, string);
            let mut t_60 = rt::room!([Ptr<Symbol>; 2]);
            rt::temp!(t_61, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_62, string);
            rt::temp!(t_63, string);
            let mut t_64 = rt::room!([Ptr<Symbol>; 2]);
            rt::temp!(t_65, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_66, string);
            let mut t_67 = rt::room!([Ptr<Symbol>; 12]);
            rt::temp!(t_68, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_69, string);
            rt::temp!(t_70, string);
            rt::temp!(t_71, string);
            rt::temp!(t_72, string);
            rt::temp!(t_73, string);
            let mut t_74 = rt::room!([Ptr<Symbol>; 10]);
            rt::temp!(t_75, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_76, string);
            rt::temp!(t_77, string);
            rt::temp!(t_78, string);
            rt::temp!(t_79, string);
            let mut t_80 = rt::room!([Ptr<Symbol>; 7]);
            rt::temp!(t_81, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_82, string);
            rt::temp!(t_83, string);
            let mut t_84 = rt::room!([Ptr<Symbol>; 2]);
            rt::temp!(t_85, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_86, string);
            let mut t_87 = rt::room!([Ptr<Symbol>; 10]);
            rt::temp!(t_88, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_89, string);
            rt::temp!(t_90, string);
            rt::temp!(t_91, string);
            let mut t_92 = rt::room!([Ptr<Symbol>; 9]);
            rt::temp!(t_93, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_94, string);
            let mut t_95 = rt::room!([Ptr<Symbol>; 8]);
            rt::temp!(t_96, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_97, string);
            rt::temp!(t_98, string);
            rt::temp!(t_99, string);
            let mut t_100 = rt::room!([Ptr<Symbol>; 3]);
            rt::temp!(t_101, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            let mut t_102 = rt::room!([Ptr<Symbol>; 3]);
            rt::temp!(t_103, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_104, string);
            rt::temp!(t_105, string);
            rt::temp!(t_106, string);
            let mut t_107 = rt::room!([Ptr<Symbol>; 2]);
            rt::temp!(t_108, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_109, string);
            let mut t_110 = rt::room!([Ptr<Symbol>; 2]);
            rt::temp!(t_111, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_112, string);
            rt::temp!(t_113, string);
            rt::temp!(t_114, string);
            rt::temp!(t_115, string);
            let mut t_116 = rt::room!([Ptr<Symbol>; 2]);
            rt::temp!(t_117, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_118, string);
            let mut t_119 = rt::room!([Ptr<Symbol>; 9]);
            rt::temp!(t_120, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_121, string);
            rt::temp!(t_122, string);
            rt::temp!(t_123, string);
            let mut t_124 = rt::room!([Ptr<Symbol>; 5]);
            rt::temp!(t_125, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_126, [Rule; 17]);
            self.declaration.construct(initializer_list::<Rule>::of(
                ({
                    {
                        let a = t_126.p().cast::<Rule>();
                        *a.m() = Rule::new(
                            {
                                *t_6.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t_5 = [
                                            self.annotations,
                                            self.token({
                                                *t.p().m() =
                                                    string::with_value(c"const".p(), rt::zeroed!(allocator<i8>));
                                                t.live()
                                            }),
                                            self.name.p(),
                                            self.token({
                                                *t_2.p().m() = string::with_value(c":".p(), rt::zeroed!(allocator<i8>));
                                                t_2.live()
                                            }),
                                            self.type_.p(),
                                            self.token({
                                                *t_3.p().m() = string::with_value(c"=".p(), rt::zeroed!(allocator<i8>));
                                                t_3.live()
                                            }),
                                            self.expression,
                                            self.token({
                                                *t_4.p().m() = string::with_value(c";".p(), rt::zeroed!(allocator<i8>));
                                                t_4.live()
                                            }),
                                        ];
                                        t_5.p().raw()
                                    }));
                                t_6.live()
                            },
                            Some(make_const_declaration_plain),
                        );

                        *a.add(1).m() = Rule::new(
                            {
                                *t_12.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t_11 = [
                                            self.token({
                                                *t_7.p().m() =
                                                    string::with_value(c"const".p(), rt::zeroed!(allocator<i8>));
                                                t_7.live()
                                            }),
                                            self.name.p(),
                                            self.token({
                                                *t_8.p().m() = string::with_value(c":".p(), rt::zeroed!(allocator<i8>));
                                                t_8.live()
                                            }),
                                            self.type_.p(),
                                            self.token({
                                                *t_9.p().m() =
                                                    string::with_value(c"generates".p(), rt::zeroed!(allocator<i8>));
                                                t_9.live()
                                            }),
                                            self.external_string.p(),
                                            self.token({
                                                *t_10.p().m() =
                                                    string::with_value(c";".p(), rt::zeroed!(allocator<i8>));
                                                t_10.live()
                                            }),
                                        ];
                                        t_11.p().raw()
                                    }));
                                t_12.live()
                            },
                            as_singleton_vector_make_extern_const_declaration(),
                        );

                        *a.add(2).m() = Rule::new(
                            {
                                *t_22.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t_21 = [
                                            self.annotations,
                                            self.check_if(self.token({
                                                *t_13.p().m() =
                                                    string::with_value(c"extern".p(), rt::zeroed!(allocator<i8>));
                                                t_13.live()
                                            })),
                                            self.check_if(self.token({
                                                *t_14.p().m() =
                                                    string::with_value(c"transient".p(), rt::zeroed!(allocator<i8>));
                                                t_14.live()
                                            })),
                                            self.one_of({
                                                *t_16.p().m() = vector::from_initializer_list_initializer_list_2(
                                                    initializer_list::<string>::of(
                                                        ({
                                                            *t_15.p().m() = [
                                                                string::with_value(
                                                                    c"class".p(),
                                                                    rt::zeroed!(allocator<i8>),
                                                                ),
                                                                string::with_value(
                                                                    c"shape".p(),
                                                                    rt::zeroed!(allocator<i8>),
                                                                ),
                                                            ];
                                                            t_15.live()
                                                        })
                                                        .raw(),
                                                    ),
                                                );
                                                t_16.live()
                                            }),
                                            self.name.p(),
                                            self.token({
                                                *t_17.p().m() =
                                                    string::with_value(c"extends".p(), rt::zeroed!(allocator<i8>));
                                                t_17.live()
                                            }),
                                            self.type_.p(),
                                            self.optional::<string, OptionalStringBasicString>(self.sequence({
                                                *t_20.p().m() =
                                                    vector::from_initializer_list_ptr(
                                                        initializer_list::<Ptr<Symbol>>::of({
                                                            t_19 = [
                                                                self.token({
                                                                    *t_18.p().m() = string::with_value(
                                                                        c"generates".p(),
                                                                        rt::zeroed!(allocator<i8>),
                                                                    );
                                                                    t_18.live()
                                                                }),
                                                                self.external_string.p(),
                                                            ];
                                                            t_19.p().raw()
                                                        }),
                                                    );
                                                t_20.live()
                                            })),
                                            self.optional_class_body.p(),
                                        ];
                                        t_21.p().raw()
                                    }));
                                t_22.live()
                            },
                            Some(make_class_declaration_plain),
                        );

                        *a.add(3).m() = Rule::new(
                            {
                                *t_27.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t_26 = [
                                            self.annotations,
                                            self.token({
                                                *t_23.p().m() =
                                                    string::with_value(c"struct".p(), rt::zeroed!(allocator<i8>));
                                                t_23.live()
                                            }),
                                            self.name.p(),
                                            self.try_or_default_generic_parameters(self.generic_parameters.p()),
                                            self.token({
                                                *t_24.p().m() =
                                                    string::with_value(c"{".p(), rt::zeroed!(allocator<i8>));
                                                t_24.live()
                                            }),
                                            self.list_allow_if_annotation::<Ptr<Declaration>>(
                                                self.method.p(),
                                                optional_2::new(),
                                            ),
                                            self.list_allow_if_annotation::<StructFieldExpression>(
                                                self.struct_field.p(),
                                                optional_2::new(),
                                            ),
                                            self.token({
                                                *t_25.p().m() =
                                                    string::with_value(c"}".p(), rt::zeroed!(allocator<i8>));
                                                t_25.live()
                                            }),
                                        ];
                                        t_26.p().raw()
                                    }));
                                t_27.live()
                            },
                            as_singleton_vector_make_struct_declaration(),
                        );

                        *a.add(4).m() = Rule::new(
                            {
                                *t_34.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t_33 = [
                                            self.annotations,
                                            self.token({
                                                *t_28.p().m() =
                                                    string::with_value(c"bitfield".p(), rt::zeroed!(allocator<i8>));
                                                t_28.live()
                                            }),
                                            self.token({
                                                *t_29.p().m() =
                                                    string::with_value(c"struct".p(), rt::zeroed!(allocator<i8>));
                                                t_29.live()
                                            }),
                                            self.name.p(),
                                            self.token({
                                                *t_30.p().m() =
                                                    string::with_value(c"extends".p(), rt::zeroed!(allocator<i8>));
                                                t_30.live()
                                            }),
                                            self.type_.p(),
                                            self.token({
                                                *t_31.p().m() =
                                                    string::with_value(c"{".p(), rt::zeroed!(allocator<i8>));
                                                t_31.live()
                                            }),
                                            self.list_allow_if_annotation::<BitFieldDeclaration>(
                                                self.bit_field_declaration.p(),
                                                optional_2::new(),
                                            ),
                                            self.token({
                                                *t_32.p().m() =
                                                    string::with_value(c"}".p(), rt::zeroed!(allocator<i8>));
                                                t_32.live()
                                            }),
                                        ];
                                        t_33.p().raw()
                                    }));
                                t_34.live()
                            },
                            as_singleton_vector_make_bit_field_struct_declaration(),
                        );

                        *a.add(5).m() = Rule::new(
                            {
                                *t_48.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t_47 = [
                                            self.annotations,
                                            self.check_if(self.token({
                                                *t_35.p().m() =
                                                    string::with_value(c"transient".p(), rt::zeroed!(allocator<i8>));
                                                t_35.live()
                                            })),
                                            self.token({
                                                *t_36.p().m() =
                                                    string::with_value(c"type".p(), rt::zeroed!(allocator<i8>));
                                                t_36.live()
                                            }),
                                            self.name.p(),
                                            self.try_or_default_generic_parameters(self.generic_parameters.p()),
                                            self.optional::<Ptr<TypeExpression>, optional_2<Ptr<TypeExpression>>>(
                                                self.sequence({
                                                    *t_39.p().m() =
                                                        vector::from_initializer_list_ptr(initializer_list::<
                                                            Ptr<Symbol>,
                                                        >::of(
                                                            {
                                                            t_38 = [
                                                                self.token({
                                                                    *t_37.p().m() = string::with_value(
                                                                        c"extends".p(),
                                                                        rt::zeroed!(allocator<i8>),
                                                                    );
                                                                    t_37.live()
                                                                }),
                                                                self.type_.p(),
                                                            ];
                                                            t_38.p().raw()
                                                        }
                                                        ));
                                                    t_39.live()
                                                }),
                                            ),
                                            self.optional::<string, OptionalStringBasicString>(self.sequence({
                                                *t_42.p().m() =
                                                    vector::from_initializer_list_ptr(
                                                        initializer_list::<Ptr<Symbol>>::of({
                                                            t_41 = [
                                                                self.token({
                                                                    *t_40.p().m() = string::with_value(
                                                                        c"generates".p(),
                                                                        rt::zeroed!(allocator<i8>),
                                                                    );
                                                                    t_40.live()
                                                                }),
                                                                self.external_string.p(),
                                                            ];
                                                            t_41.p().raw()
                                                        }),
                                                    );
                                                t_42.live()
                                            })),
                                            self.optional::<string, OptionalStringBasicString>(self.sequence({
                                                *t_45.p().m() =
                                                    vector::from_initializer_list_ptr(
                                                        initializer_list::<Ptr<Symbol>>::of({
                                                            t_44 = [
                                                                self.token({
                                                                    *t_43.p().m() = string::with_value(
                                                                        c"constexpr".p(),
                                                                        rt::zeroed!(allocator<i8>),
                                                                    );
                                                                    t_43.live()
                                                                }),
                                                                self.external_string.p(),
                                                            ];
                                                            t_44.p().raw()
                                                        }),
                                                    );
                                                t_45.live()
                                            })),
                                            self.token({
                                                *t_46.p().m() =
                                                    string::with_value(c";".p(), rt::zeroed!(allocator<i8>));
                                                t_46.live()
                                            }),
                                        ];
                                        t_47.p().raw()
                                    }));
                                t_48.live()
                            },
                            Some(make_abstract_type_declaration_plain),
                        );

                        *a.add(6).m() = Rule::new(
                            {
                                *t_53.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t_52 = [
                                            self.annotations,
                                            self.token({
                                                *t_49.p().m() =
                                                    string::with_value(c"type".p(), rt::zeroed!(allocator<i8>));
                                                t_49.live()
                                            }),
                                            self.name.p(),
                                            self.token({
                                                *t_50.p().m() =
                                                    string::with_value(c"=".p(), rt::zeroed!(allocator<i8>));
                                                t_50.live()
                                            }),
                                            self.type_.p(),
                                            self.token({
                                                *t_51.p().m() =
                                                    string::with_value(c";".p(), rt::zeroed!(allocator<i8>));
                                                t_51.live()
                                            }),
                                        ];
                                        t_52.p().raw()
                                    }));
                                t_53.live()
                            },
                            Some(make_type_alias_declaration_plain),
                        );

                        *a.add(7).m() = Rule::new(
                            {
                                *t_56.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t_55 = [
                                            self.token({
                                                *t_54.p().m() =
                                                    string::with_value(c"intrinsic".p(), rt::zeroed!(allocator<i8>));
                                                t_54.live()
                                            }),
                                            self.intrinsic_name.p(),
                                            self.try_or_default_generic_parameters(self.generic_parameters.p()),
                                            self.parameter_list_no_vararg.p(),
                                            self.return_type.p(),
                                            self.optional_body.p(),
                                        ];
                                        t_55.p().raw()
                                    }));
                                t_56.live()
                            },
                            as_singleton_vector_make_intrinsic_declaration(),
                        );

                        *a.add(8).m() = Rule::new(
                            {
                                *t_68.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t_67 = [
                                            self.annotations,
                                            self.token({
                                                *t_57.p().m() =
                                                    string::with_value(c"extern".p(), rt::zeroed!(allocator<i8>));
                                                t_57.live()
                                            }),
                                            self.check_if(self.token({
                                                *t_58.p().m() = string::with_value(
                                                    c"transitioning".p(),
                                                    rt::zeroed!(allocator<i8>),
                                                );
                                                t_58.live()
                                            })),
                                            self.optional::<string, OptionalStringBasicString>(self.sequence({
                                                *t_61.p().m() =
                                                    vector::from_initializer_list_ptr(
                                                        initializer_list::<Ptr<Symbol>>::of({
                                                            t_60 = [
                                                                self.token({
                                                                    *t_59.p().m() = string::with_value(
                                                                        c"operator".p(),
                                                                        rt::zeroed!(allocator<i8>),
                                                                    );
                                                                    t_59.live()
                                                                }),
                                                                self.external_string.p(),
                                                            ];
                                                            t_60.p().raw()
                                                        }),
                                                    );
                                                t_61.live()
                                            })),
                                            self.token({
                                                *t_62.p().m() =
                                                    string::with_value(c"macro".p(), rt::zeroed!(allocator<i8>));
                                                t_62.live()
                                            }),
                                            self.optional::<string, OptionalStringBasicString>(self.sequence({
                                                *t_65.p().m() =
                                                    vector::from_initializer_list_ptr(
                                                        initializer_list::<Ptr<Symbol>>::of({
                                                            t_64 = [
                                                                self.identifier.p(),
                                                                self.token({
                                                                    *t_63.p().m() = string::with_value(
                                                                        c"::".p(),
                                                                        rt::zeroed!(allocator<i8>),
                                                                    );
                                                                    t_63.live()
                                                                }),
                                                            ];
                                                            t_64.p().raw()
                                                        }),
                                                    );
                                                t_65.live()
                                            })),
                                            self.name.p(),
                                            self.try_or_default_generic_parameters(self.generic_parameters.p()),
                                            self.type_list_maybe_var_args.p(),
                                            self.return_type.p(),
                                            self.optional_label_list,
                                            self.token({
                                                *t_66.p().m() =
                                                    string::with_value(c";".p(), rt::zeroed!(allocator<i8>));
                                                t_66.live()
                                            }),
                                        ];
                                        t_67.p().raw()
                                    }));
                                t_68.live()
                            },
                            Some(make_external_macro_plain),
                        );

                        *a.add(9).m() = Rule::new(
                            {
                                *t_75.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t_74 = [
                                            self.annotations,
                                            self.token({
                                                *t_69.p().m() =
                                                    string::with_value(c"extern".p(), rt::zeroed!(allocator<i8>));
                                                t_69.live()
                                            }),
                                            self.check_if(self.token({
                                                *t_70.p().m() = string::with_value(
                                                    c"transitioning".p(),
                                                    rt::zeroed!(allocator<i8>),
                                                );
                                                t_70.live()
                                            })),
                                            self.check_if(self.token({
                                                *t_71.p().m() =
                                                    string::with_value(c"javascript".p(), rt::zeroed!(allocator<i8>));
                                                t_71.live()
                                            })),
                                            self.token({
                                                *t_72.p().m() =
                                                    string::with_value(c"builtin".p(), rt::zeroed!(allocator<i8>));
                                                t_72.live()
                                            }),
                                            self.name.p(),
                                            self.try_or_default_generic_parameters(self.generic_parameters.p()),
                                            self.type_list_maybe_var_args.p(),
                                            self.return_type.p(),
                                            self.token({
                                                *t_73.p().m() =
                                                    string::with_value(c";".p(), rt::zeroed!(allocator<i8>));
                                                t_73.live()
                                            }),
                                        ];
                                        t_74.p().raw()
                                    }));
                                t_75.live()
                            },
                            Some(make_external_builtin_plain),
                        );

                        *a.add(10).m() = Rule::new(
                            {
                                *t_81.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t_80 = [
                                            self.token({
                                                *t_76.p().m() =
                                                    string::with_value(c"extern".p(), rt::zeroed!(allocator<i8>));
                                                t_76.live()
                                            }),
                                            self.check_if(self.token({
                                                *t_77.p().m() = string::with_value(
                                                    c"transitioning".p(),
                                                    rt::zeroed!(allocator<i8>),
                                                );
                                                t_77.live()
                                            })),
                                            self.token({
                                                *t_78.p().m() =
                                                    string::with_value(c"runtime".p(), rt::zeroed!(allocator<i8>));
                                                t_78.live()
                                            }),
                                            self.name.p(),
                                            self.type_list_maybe_var_args.p(),
                                            self.return_type.p(),
                                            self.token({
                                                *t_79.p().m() =
                                                    string::with_value(c";".p(), rt::zeroed!(allocator<i8>));
                                                t_79.live()
                                            }),
                                        ];
                                        t_80.p().raw()
                                    }));
                                t_81.live()
                            },
                            as_singleton_vector_make_external_runtime(),
                        );

                        *a.add(11).m() = Rule::new(
                            {
                                *t_88.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t_87 = [
                                            self.annotations,
                                            self.check_if(self.token({
                                                *t_82.p().m() = string::with_value(
                                                    c"transitioning".p(),
                                                    rt::zeroed!(allocator<i8>),
                                                );
                                                t_82.live()
                                            })),
                                            self.optional::<string, OptionalStringBasicString>(self.sequence({
                                                *t_85.p().m() =
                                                    vector::from_initializer_list_ptr(
                                                        initializer_list::<Ptr<Symbol>>::of({
                                                            t_84 = [
                                                                self.token({
                                                                    *t_83.p().m() = string::with_value(
                                                                        c"operator".p(),
                                                                        rt::zeroed!(allocator<i8>),
                                                                    );
                                                                    t_83.live()
                                                                }),
                                                                self.external_string.p(),
                                                            ];
                                                            t_84.p().raw()
                                                        }),
                                                    );
                                                t_85.live()
                                            })),
                                            self.token({
                                                *t_86.p().m() =
                                                    string::with_value(c"macro".p(), rt::zeroed!(allocator<i8>));
                                                t_86.live()
                                            }),
                                            self.name.p(),
                                            self.try_or_default_generic_parameters(self.generic_parameters.p()),
                                            self.parameter_list_no_vararg.p(),
                                            self.return_type.p(),
                                            self.optional_label_list,
                                            self.optional_body.p(),
                                        ];
                                        t_87.p().raw()
                                    }));
                                t_88.live()
                            },
                            Some(make_torque_macro_declaration_plain),
                        );

                        *a.add(12).m() = Rule::new(
                            {
                                *t_93.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t_92 = [
                                            self.annotations,
                                            self.check_if(self.token({
                                                *t_89.p().m() = string::with_value(
                                                    c"transitioning".p(),
                                                    rt::zeroed!(allocator<i8>),
                                                );
                                                t_89.live()
                                            })),
                                            self.check_if(self.token({
                                                *t_90.p().m() =
                                                    string::with_value(c"javascript".p(), rt::zeroed!(allocator<i8>));
                                                t_90.live()
                                            })),
                                            self.token({
                                                *t_91.p().m() =
                                                    string::with_value(c"builtin".p(), rt::zeroed!(allocator<i8>));
                                                t_91.live()
                                            }),
                                            self.name.p(),
                                            self.try_or_default_generic_parameters(self.generic_parameters.p()),
                                            self.parameter_list_allow_vararg.p(),
                                            self.return_type.p(),
                                            self.optional_body.p(),
                                        ];
                                        t_92.p().raw()
                                    }));
                                t_93.live()
                            },
                            Some(make_torque_builtin_declaration_plain),
                        );

                        *a.add(13).m() = Rule::new(
                            {
                                *t_96.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t_95 = [
                                            self.annotations,
                                            self.check_if(self.token({
                                                *t_94.p().m() = string::with_value(
                                                    c"transitioning".p(),
                                                    rt::zeroed!(allocator<i8>),
                                                );
                                                t_94.live()
                                            })),
                                            self.name.p(),
                                            self.generic_specialization_type_list.p(),
                                            self.parameter_list_allow_vararg.p(),
                                            self.return_type.p(),
                                            self.optional_label_list,
                                            self.block.p(),
                                        ];
                                        t_95.p().raw()
                                    }));
                                t_96.live()
                            },
                            Some(make_specialization_declaration_plain),
                        );

                        *a.add(14).m() = Rule::new(
                            {
                                *t_103.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t_102 = [
                                            self.token({
                                                *t_97.p().m() =
                                                    string::with_value(c"#include".p(), rt::zeroed!(allocator<i8>));
                                                t_97.live()
                                            }),
                                            self.optional::<string, OptionalStringBasicString>(self.sequence({
                                                *t_101.p().m() =
                                                    vector::from_initializer_list_ptr(
                                                        initializer_list::<Ptr<Symbol>>::of({
                                                            t_100 = [
                                                                self.token({
                                                                    *t_98.p().m() = string::with_value(
                                                                        c"[".p(),
                                                                        rt::zeroed!(allocator<i8>),
                                                                    );
                                                                    t_98.live()
                                                                }),
                                                                self.external_string.p(),
                                                                self.token({
                                                                    *t_99.p().m() = string::with_value(
                                                                        c"]".p(),
                                                                        rt::zeroed!(allocator<i8>),
                                                                    );
                                                                    t_99.live()
                                                                }),
                                                            ];
                                                            t_100.p().raw()
                                                        }),
                                                    );
                                                t_101.live()
                                            })),
                                            self.external_string.p(),
                                        ];
                                        t_102.p().raw()
                                    }));
                                t_103.live()
                            },
                            as_singleton_vector_make_cpp_include_declaration(),
                        );

                        *a.add(15).m() = Rule::new(
                            {
                                *t_120.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t_119 = [
                                            self.check_if(self.token({
                                                *t_104.p().m() =
                                                    string::with_value(c"extern".p(), rt::zeroed!(allocator<i8>));
                                                t_104.live()
                                            })),
                                            self.token({
                                                *t_105.p().m() =
                                                    string::with_value(c"enum".p(), rt::zeroed!(allocator<i8>));
                                                t_105.live()
                                            }),
                                            self.name.p(),
                                            self.optional::<Ptr<TypeExpression>, optional_2<Ptr<TypeExpression>>>(
                                                self.sequence({
                                                    *t_108.p().m() =
                                                        vector::from_initializer_list_ptr(initializer_list::<
                                                            Ptr<Symbol>,
                                                        >::of(
                                                            {
                                                            t_107 = [
                                                                self.token({
                                                                    *t_106.p().m() = string::with_value(
                                                                        c"extends".p(),
                                                                        rt::zeroed!(allocator<i8>),
                                                                    );
                                                                    t_106.live()
                                                                }),
                                                                self.type_.p(),
                                                            ];
                                                            t_107.p().raw()
                                                        }
                                                        ));
                                                    t_108.live()
                                                }),
                                            ),
                                            self.optional::<string, OptionalStringBasicString>(self.sequence({
                                                *t_111.p().m() =
                                                    vector::from_initializer_list_ptr(
                                                        initializer_list::<Ptr<Symbol>>::of({
                                                            t_110 = [
                                                                self.token({
                                                                    *t_109.p().m() = string::with_value(
                                                                        c"constexpr".p(),
                                                                        rt::zeroed!(allocator<i8>),
                                                                    );
                                                                    t_109.live()
                                                                }),
                                                                self.external_string.p(),
                                                            ];
                                                            t_110.p().raw()
                                                        }),
                                                    );
                                                t_111.live()
                                            })),
                                            self.token({
                                                *t_112.p().m() =
                                                    string::with_value(c"{".p(), rt::zeroed!(allocator<i8>));
                                                t_112.live()
                                            }),
                                            self.nonempty_list_allow_if_annotation_enum_entry(
                                                self.enum_entry.p(),
                                                optional_2::<Ptr<Symbol>>::from_value(self.token({
                                                    *t_113.p().m() =
                                                        string::with_value(c",".p(), rt::zeroed!(allocator<i8>));
                                                    t_113.live()
                                                })),
                                            ),
                                            self.check_if(self.sequence({
                                                *t_117.p().m() =
                                                    vector::from_initializer_list_ptr(
                                                        initializer_list::<Ptr<Symbol>>::of({
                                                            t_116 = [
                                                                self.token({
                                                                    *t_114.p().m() = string::with_value(
                                                                        c",".p(),
                                                                        rt::zeroed!(allocator<i8>),
                                                                    );
                                                                    t_114.live()
                                                                }),
                                                                self.token({
                                                                    *t_115.p().m() = string::with_value(
                                                                        c"...".p(),
                                                                        rt::zeroed!(allocator<i8>),
                                                                    );
                                                                    t_115.live()
                                                                }),
                                                            ];
                                                            t_116.p().raw()
                                                        }),
                                                    );
                                                t_117.live()
                                            })),
                                            self.token({
                                                *t_118.p().m() =
                                                    string::with_value(c"}".p(), rt::zeroed!(allocator<i8>));
                                                t_118.live()
                                            }),
                                        ];
                                        t_119.p().raw()
                                    }));
                                t_120.live()
                            },
                            Some(make_enum_declaration_plain),
                        );

                        *a.add(16).m() = Rule::new(
                            {
                                *t_125.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t_124 = [
                                            self.token({
                                                *t_121.p().m() =
                                                    string::with_value(c"namespace".p(), rt::zeroed!(allocator<i8>));
                                                t_121.live()
                                            }),
                                            self.identifier.p(),
                                            self.token({
                                                *t_122.p().m() =
                                                    string::with_value(c"{".p(), rt::zeroed!(allocator<i8>));
                                                t_122.live()
                                            }),
                                            self.declaration_list.p(),
                                            self.token({
                                                *t_123.p().m() =
                                                    string::with_value(c"}".p(), rt::zeroed!(allocator<i8>));
                                                t_123.live()
                                            }),
                                        ];
                                        t_124.p().raw()
                                    }));
                                t_125.live()
                            },
                            as_singleton_vector_make_namespace_declaration(),
                        );
                    }
                    t_126.live()
                })
                .raw(),
            ));
        }

        self.declaration_list.construct(initializer_list::<Rule>::of(
            &rt::scoped([Rule::new(
                Ptr::to(
                    &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                        initializer_list::<Ptr<Symbol>>::of(&[self.list::<vector<
                            Ptr<Declaration>,
                            allocator<Ptr<Declaration>>,
                        >>(
                            self.declaration.p(), optional_2::new()
                        )]),
                    ))
                    .0,
                ),
                Some(concat_list_plain),
            )])
            .0,
        ));

        self.file.construct(initializer_list::<Rule>::of(
            &rt::scoped([
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::of(&[
                                self.file.p(),
                                self.token(Ptr::to(
                                    &mut rt::scoped(string::with_value(c"import".p(), rt::zeroed!(allocator<i8>))).0,
                                )),
                                self.external_string.p(),
                            ]),
                        ))
                        .0,
                    ),
                    Some(process_torque_import_declaration_plain),
                ),
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::of(&[self.file.p(), self.declaration.p()]),
                        ))
                        .0,
                    ),
                    Some(add_global_declarations_plain),
                ),
                Rule::new(
                    Ptr::to(&mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::new()).0),
                    Some(default_action_plain),
                ),
            ])
            .0,
        ));

        self.set_whitespace(Some(Self::match_whitespace_plain));
    }

    /// Result: Identifier*
    #[inline]
    pub unsafe fn one_of(&self, alternatives: Ptr<vector<string, allocator<string>>>) -> Ptr<Symbol> {
        let result: Ptr<Symbol> = self.new_symbol(initializer_list::new());
        for s in rt::each(alternatives.begin().__i, alternatives.end().__i) {
            result.add_rule(Ptr::to(
                &mut rt::scoped(Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::<Ptr<Symbol>>::of(&[self.token(s)]),
                        ))
                        .0,
                    ),
                    Some(make_identifier_from_matched_input_plain),
                ))
                .0,
            ));
        }
        result
    }

    /// Result: Expression*
    #[inline]
    pub unsafe fn binary_operator(&self, next_level: Ptr<Symbol>, op: Ptr<Symbol>) -> Ptr<Symbol> {
        let result: Ptr<Symbol> = self.new_symbol(initializer_list::new());
        result.assign(initializer_list::<Rule>::of(
            &rt::scoped([
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::of(&[next_level]),
                        ))
                        .0,
                    ),
                    Some(default_action_plain),
                ),
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::of(&[result, op, next_level]),
                        ))
                        .0,
                    ),
                    Some(make_binary_operator_plain),
                ),
            ])
            .0,
        ));
        result
    }
}

impl rt::Destroy for TorqueGrammar {
    #[inline(always)]
    unsafe fn destroy(this: *mut TorqueGrammar) { TorqueGrammar::destroy(&*this) }
}

rt::forward!(TorqueGrammar as NonemptyListAllowIfAnnotation<BitFieldDeclaration>: nonempty_list_allow_if_annotation(&self, element: Ptr<Symbol>, separator: optional_2<Ptr<Symbol>>) -> Ptr<Symbol> = Self::nonempty_list_allow_if_annotation_bit_field_declaration);
rt::forward!(TorqueGrammar as NonemptyListAllowIfAnnotation<Ptr<Declaration>>: nonempty_list_allow_if_annotation(&self, element: Ptr<Symbol>, separator: optional_2<Ptr<Symbol>>) -> Ptr<Symbol> = Self::nonempty_list_allow_if_annotation_declaration);
rt::forward!(TorqueGrammar as NonemptyListAllowIfAnnotation<Ptr<Statement>>: nonempty_list_allow_if_annotation(&self, element: Ptr<Symbol>, separator: optional_2<Ptr<Symbol>>) -> Ptr<Symbol> = Self::nonempty_list_allow_if_annotation_statement);
rt::forward!(TorqueGrammar as NonemptyListAllowIfAnnotation<StructFieldExpression>: nonempty_list_allow_if_annotation(&self, element: Ptr<Symbol>, separator: optional_2<Ptr<Symbol>>) -> Ptr<Symbol> = Self::nonempty_list_allow_if_annotation_struct_field_expression);

pub trait NonemptyListAllowIfAnnotation<T>: Sized {
    unsafe fn nonempty_list_allow_if_annotation(
        &self,
        element: Ptr<Symbol>,
        separator: optional_2<Ptr<Symbol>>,
    ) -> Ptr<Symbol>;
}

/// Adds the parsed input to {CurrentAst}
pub unsafe fn parse_torque(input: Ptr<string>) {
    rt::local!(build_flags_scope, ContextualVariableScope<BuildFlags, BuildFlags>);
    build_flags_scope.construct();
    let _build_flags_scope = rt::guard(build_flags_scope);
    {
        rt::temp!(t, TorqueGrammar);
        rt::temp!(t_2, OptionalParseResult);
        rt::ok!(
            ({
                t.p().construct();
                t.live()
            })
            .parse(t_2.p(), input)
        );
        t_2.live();
    }
}

/// The annotation argument parsers run once per V8_TQ_TYPE / V8_TQ_EXTENT_NAME
/// argument; the grammar is immutable after construction, so build it once.
pub unsafe fn annotation_grammar() -> Ptr<TorqueGrammar> {
    if ANNOTATION_GRAMMAR_GRAMMAR_GUARD.begin() {
        *ANNOTATION_GRAMMAR_GRAMMAR.p().m() = {
            let p = rt::operator_new(size_of::<TorqueGrammar>()).cast::<TorqueGrammar>();
            p.construct();
            p
        };
        ANNOTATION_GRAMMAR_GRAMMAR_GUARD.end();
    }
    *ANNOTATION_GRAMMAR_GRAMMAR.p()
}

pub static ANNOTATION_GRAMMAR_GRAMMAR: rt::Global<Ptr<TorqueGrammar>> = rt::Global::zeroed();

pub static ANNOTATION_GRAMMAR_GRAMMAR_GUARD: rt::StaticGuard = rt::StaticGuard::new();

/// Parse a standalone Torque type or expression without adding a declaration
/// to CurrentAst. Used for the Torque source in V8_TQ_* annotation arguments.
pub unsafe fn parse_torque_type_expression(input: Ptr<string>) -> Ptr<TypeExpression> {
    rt::local!(build_flags_scope, ContextualVariableScope<BuildFlags, BuildFlags>);
    build_flags_scope.construct();
    let _build_flags_scope = rt::guard(build_flags_scope);
    let grammar: Ptr<TorqueGrammar> = annotation_grammar();
    let mut result = rt::room!(OptionalParseResult);
    rt::ok!(grammar.parse_symbol(
        result.p(),
        grammar.type_.p(),
        input,
        *ContextualVariable::<CurrentSourcePosition, SourcePosition>::get()
    ));
    let _result = rt::guard(result.p());
    if !__optional_storage_base::<ParseResult, __optional_destruct_base<ParseResult>>::has_value(&result.base) {
        {
            report_error_4::<Ptr<string>, 38, _>(
                Ptr::new(rt::literal(b"cannot parse Torque type expression: \0")),
                input,
            );
            return rt::nothing();
        };
    }
    *(*result.deref_mut()).cast_move::<Ptr<TypeExpression>>()
}

pub unsafe fn parse_torque_expression(input: Ptr<string>) -> Ptr<Expression> {
    rt::local!(build_flags_scope, ContextualVariableScope<BuildFlags, BuildFlags>);
    build_flags_scope.construct();
    let _build_flags_scope = rt::guard(build_flags_scope);
    let grammar: Ptr<TorqueGrammar> = annotation_grammar();
    let mut result = rt::room!(OptionalParseResult);
    rt::ok!(grammar.parse_symbol(
        result.p(),
        grammar.expression,
        input,
        *ContextualVariable::<CurrentSourcePosition, SourcePosition>::get()
    ));
    let _result = rt::guard(result.p());
    if !__optional_storage_base::<ParseResult, __optional_destruct_base<ParseResult>>::has_value(&result.base) {
        {
            report_error_4::<Ptr<string>, 33, _>(Ptr::new(rt::literal(b"cannot parse Torque expression: \0")), input);
            return rt::nothing();
        };
    }
    *(*result.deref_mut()).cast_move::<Ptr<Expression>>()
}
