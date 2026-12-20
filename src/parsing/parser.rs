// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/parsing/parser.cc, src/parsing/parser.h

use crate::include::v8_callbacks::module_import_phase;
use crate::include::v8_extension::Extension;
use crate::include::v8_isolate::{Isolate, Isolate_UseCounterFeature};
use crate::include::v8_script::ScriptCompiler_CompileOptions;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::__Cr_unique_ptr_3dab3;
use crate::lib::__optional::optional::{
    __Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_HeritageParsingScope_0,
};
use crate::lib::__tree::{__Cr___tree_node_c55ed, __Cr_op_ne_T_T_76893};
use crate::lib::__utility::pair::{__Cr_get_T_610_04e97, __Cr_get_T_610_8d36b, __Cr_make_pair_T_T_525_9be21, pair};
use crate::lib::__vector::vector::{__Cr_vector_Declaration_57aa8, vector_JsType, vector_pair_Variable_ptr_Variable_ptr};
use crate::lib::map::map_ff67;
use crate::lib::set::set_Variable_ptr;
use crate::lib::string::string;
use crate::opaque::{HeapObjectSizeTag, InferNameTag};
use crate::src::ast::ast::{
    Assignment, AstNode, AstNodeFactory, AutoAccessorInfo, BinaryOperation, Block, BreakableStatement, CaseClause,
    ClassLiteral, ClassLiteralProperty, ClassLiteralProperty_Kind, ClassLiteralStaticElement, ConditionalChain,
    Declaration, Expression, ExpressionStatement, ForStatement, FunctionLiteral, FunctionLiteral_EagerCompileHint,
    FunctionLiteral_ParameterFlag, IterationStatement, JumpStatement, Literal, LiteralProperty, NaryOperation,
    ObjectLiteral, ObjectLiteralProperty, Property, ReturnStatement, Spread, Statement, SuperCallReference, Suspend,
    SwitchStatement, ThisExpression, TryCatchStatement, TryFinallyStatement, VariableProxy, VariableProxy_BindingMode,
    VariableProxy_UnresolvedNext, variable_proxy_binding_mode,
};
use crate::src::ast::ast_function_literal_id_reindexer::{AllowReindexScope, AstFunctionLiteralIdReindexer};
use crate::src::ast::ast_source_ranges::{
    BinaryOperationSourceRanges, BlockSourceRanges, CaseClauseSourceRanges, ConditionalChainSourceRanges,
    ConditionalSourceRanges, ExpressionSourceRanges, FunctionLiteralSourceRanges, IfStatementSourceRanges,
    IterationStatementSourceRanges, JumpStatementSourceRanges, NaryOperationSourceRanges, SourceRange, SourceRangeMap,
    SuspendSourceRanges, SwitchStatementSourceRanges, ThrowSourceRanges, TryCatchStatementSourceRanges,
    TryFinallyStatementSourceRanges, source_range_kind,
};
use crate::src::ast::ast_traversal_visitor::AstTraversalVisitor;
use crate::src::ast::ast_value_factory::{AstBigInt, AstConsString, AstRawString, AstValueFactory};
use crate::src::ast::modules::SourceTextModuleDescriptor;
use crate::src::ast::scopes::{
    ClassScope, ClassScope_HeritageParsingScope, DeclarationScope, PrivateNameScopeIterator, Scope,
    Scope_DeserializationMode, scope_deserialization_mode,
};
use crate::src::ast::source_range_ast_visitor::SourceRangeAstVisitor;
use crate::src::ast::variables::Variable;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::pointer_with_payload::PointerWithPayload_Expression_bool_1;
use crate::src::base::small_vector::{SmallVector_ExportClauseData_d8f1, SmallVector_u32_8, base_kInlineSize_ff5f3};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::threaded_list::{
    ThreadedListBase_Declaration_EmptyBase, ThreadedListBase_Declaration_EmptyBase_Iterator_,
    ThreadedListBase_Iterator_, ThreadedListBase_Parameter_EmptyBase,
    ThreadedListBase_Parameter_EmptyBase_ConstIterator, ThreadedListBase_Parameter_EmptyBase_Iterator_,
    ThreadedListBase_Variable_EmptyBase, ThreadedListBase_Variable_EmptyBase_Iterator_,
};
use crate::src::base::vector::{OneByteVector_usize, base_ArrayVector_T_243_ac2ff, base_Vector_d161b};
use crate::src::common::globals::{
    InitializationFlag, IsLexicalVariableMode, IsStaticFlag, LanguageMode, NORMAL_VARIABLE,
    ONLY_SINGLE_FUNCTION_LITERAL, PARAMETER_VARIABLE, SLOPPY_BLOCK_FUNCTION_VARIABLE, VariableKind, VariableMode,
    allocation_type, is_sloppy, is_static_flag, is_strict, kCreatedInitialized, kFunctionLiteralIdTopLevel,
    kJSArgcReceiverSlots, kNeedsInitialization, kNoSourcePosition, kRelaxedLoad, language_mode, repl_mode,
    variable_mode,
};
use crate::src::common::message_template::{MessageTemplate, message_template};
use crate::src::common::scoped_modification::ScopedModification;
use crate::src::copies::base::logging::CmpLEImpl_u32_u32;
use crate::src::copies::base::overflowing_math::{Divide_f64, ShlWithWraparound_i32};
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle, internal_direct_handle_T_Isolate_ptr_140_6c2a3, internal_handle_T_Isolate_ptr_72_3c72b,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::parked_scope::UnparkedScopeIfOnBackground;
use crate::src::logging::log::V8FileLogger;
use crate::src::numbers::conversions::{BigIntLiteralToDecimal, DoubleToInt32, DoubleToStringView, DoubleToUint32};
use crate::src::numbers::ieee754::pow;
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_31341, internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15,
    internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::code::Code;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase_FixedArray_Object};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::function_kind::{
    FunctionKind, IsArrowFunction, IsAsyncFunction, IsClassInitializerFunction, IsClassInstanceInitializerFunction,
    IsDefaultConstructor, IsDerivedConstructor, IsStatic, function_kind,
};
use crate::src::objects::function_syntax_kind::{FunctionSyntaxKind, function_syntax_kind};
use crate::src::objects::objects::UPDATE_WRITE_BARRIER;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::IsUndefined;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::{SharedStringAccessGuardIfNeeded, String_};
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, Tagged_Union_String__Undefined, internal_Tagged_c3d49};
use crate::src::objects::union::internal_Union_e13b5;
use crate::src::parsing::expression_scope::{
    ExpressionParsingScope, ExpressionScope, ParameterDeclarationParsingScope, kExpression,
};
use crate::src::parsing::func_name_inferrer::FuncNameInferrer;
use crate::src::parsing::import_attributes::ImportAttributes;
use crate::src::parsing::parse_info::ParseInfo;
use crate::src::parsing::parser_base::{
    FormalParametersBase, FunctionNameValidity, ParserBase_BlockState, ParserBase_CatchInfo,
    ParserBase_DeclarationParsingResult, ParserBase_DeclarationParsingResult_Declaration, ParserBase_ForInfo,
    ParserBase_FunctionParsingScope, ParserBase_FunctionState, ParserBase_ParameterParsingScope, ParserBase_Parser,
    ParserBase_Parser_ClassInfo, ParserBase_PreParser, kSkipFunctionNameCheck, kStatementListItem,
    parser_base_function_body_type,
};
use crate::src::parsing::pending_compilation_error_handler::PendingCompilationErrorHandler;
use crate::src::parsing::preparse_data::{ConsumedPreparseData, ConsumedPreparseData_vtable, ProducedPreparseData};
use crate::src::parsing::preparser::PreParser;
use crate::src::parsing::rewriter::Rewriter;
use crate::src::parsing::scanner::{
    Scanner, Scanner_BookmarkScope, Scanner_DebugMagicCommentLocations, Scanner_Location, Utf16CharacterStream,
};
use crate::src::parsing::token::{Token, Token_Value};
use crate::src::runtime::runtime::{Runtime, Runtime_Function, Runtime_FunctionId};
use crate::src::sandbox::sandbox_malloc::SandboxFreeDeleter;
use crate::src::strings::unicode::Utf16;
use crate::src::utils::scoped_list::ScopedList;
use crate::src::utils::utils::{ArithmeticShiftRight_i32, Modulo};
use crate::src::zone::zone::{Zone, ZoneObject};
use crate::src::zone::zone_containers::SmallZoneVector_ExportClauseData_8;
use crate::src::zone::zone_list::ZoneList;
use crate::third_party::libc__::src::src::string::to_string_i32;

impl Parser {
    /// Factory methods.
    pub unsafe fn DefaultConstructor(
        this: *mut Self,
        name: *const AstRawString,
        call_super: bool,
        pos: i32,
    ) -> *mut FunctionLiteral {
        let parameter_count: i32 = 0;
        let kind: FunctionKind =
            if call_super { function_kind::kDefaultDerivedConstructor } else { function_kind::kDefaultBaseConstructor };
        let function_scope =
            ParserBase_Parser::NewFunctionScope(this as *const ParserBase_Parser, kind, std::ptr::null_mut::<Zone>());
        Self::SetLanguageMode(this, function_scope as *mut Scope, language_mode::kStrict);
        // Set start and end position to the same value
        Scope::set_start_position(function_scope as *mut Scope, pos);
        Scope::set_end_position(function_scope as *mut Scope, pos);
        let mut body = ScopedList::<*mut Statement, *mut rt::c_void>::new(ParserBase_Parser::pointer_buffer(
            this as *mut ParserBase_Parser,
        ));
        let _body = rt::guard(&raw mut body);
        let expected_property_count: i32 = {
            rt::local!(function_state, ParserBase_FunctionState<Self, *mut BreakableStatement>);
            ParserBase_FunctionState::<Self, *mut BreakableStatement>::ctor(
                function_state,
                &raw mut (*this).base.function_state_,
                &raw mut (*this).base.scope_,
                function_scope,
            );
            let _function_state = rt::guard(function_state);
            // https://tc39.es/ecma262/#sec-runtime-semantics-classdefinitionevaluation
            //
            // 14.a
            //  ...
            //  iv. If F.[[ConstructorKind]] is DERIVED, then
            //    1. NOTE: This branch behaves similarly to constructor(...args) {
            //       super(...args); }. The most notable distinction is that while the
            //       aforementioned ECMAScript source text observably calls the
            //       @@iterator method on %Array.prototype%, this function does not.
            //    2. Let func be ! F.[[GetPrototypeOf]]().
            //    3. If IsConstructor(func) is false, throw a TypeError exception.
            //    4. Let result be ? Construct(func, args, NewTarget).
            //  ...
            if call_super {
                let super_call_ref = Self::NewSuperCallReference(this, pos);
                let call = AstNodeFactory::NewSuperCallForwardArgs(
                    ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                    super_call_ref,
                    pos,
                ) as *mut Expression;
                ScopedList::<*mut Statement, *mut rt::c_void>::Add(
                    &raw mut body,
                    &raw mut (*AstNodeFactory::NewReturnStatement(
                        ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                        call,
                        pos,
                        ReturnStatement::kFunctionLiteralReturnPosition,
                    ))
                    .base
                    .base,
                );
            }
            ParserBase_FunctionState::<Self, *mut BreakableStatement>::expected_property_count(function_state)
        };
        let function_literal = AstNodeFactory::NewFunctionLiteral(
            ParserBase_Parser::factory(this as *mut ParserBase_Parser),
            name,
            function_scope,
            &raw const body,
            expected_property_count,
            parameter_count,
            parameter_count,
            FunctionLiteral::kNoDuplicateParameters,
            function_syntax_kind::kAnonymousExpression,
            ParserBase_Parser::default_eager_compile_hint(this as *const ParserBase_Parser),
            pos,
            true,
            ParserBase_Parser::GetNextInfoId(this as *mut ParserBase_Parser),
            std::ptr::null_mut::<ProducedPreparseData>(),
        );
        function_literal
    }

    pub unsafe fn MakeAutoAccessorGetter(
        this: *mut Self,
        name_proxy: *mut VariableProxy,
        name: *const AstRawString,
        is_static: bool,
        pos: i32,
    ) -> *mut FunctionLiteral {
        let mut body = ScopedList::<*mut Statement, *mut rt::c_void>::new(ParserBase_Parser::pointer_buffer(
            this as *mut ParserBase_Parser,
        ));
        let _body = rt::guard(&raw mut body);
        let function_scope = ParserBase_Parser::NewFunctionScope(
            this as *const ParserBase_Parser,
            if is_static { function_kind::kStaticGetterFunction } else { function_kind::kGetterFunction },
            std::ptr::null_mut::<Zone>(),
        );
        Self::SetLanguageMode(this, function_scope as *mut Scope, language_mode::kStrict);
        Scope::set_start_position(function_scope as *mut Scope, pos);
        Scope::set_end_position(function_scope as *mut Scope, pos);
        {
            rt::local!(function_state, ParserBase_FunctionState<Self, *mut BreakableStatement>);
            ParserBase_FunctionState::<Self, *mut BreakableStatement>::ctor(
                function_state,
                &raw mut (*this).base.function_state_,
                &raw mut (*this).base.scope_,
                function_scope,
            );
            let _function_state = rt::guard(function_state);
            ScopedList::<*mut Statement, *mut rt::c_void>::Add(
                &raw mut body,
                AstNodeFactory::NewAutoAccessorGetterBody(
                    ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                    name_proxy,
                    pos,
                ) as *mut Statement,
            );
        }
        // TODO(42202709): Enable lazy compilation by adding custom handling in
        //                 `Parser::DoParseFunction`.
        DeclarationScope::set_force_eager_compilation(function_scope, true);
        let getter = AstNodeFactory::NewFunctionLiteral(
            ParserBase_Parser::factory(this as *mut ParserBase_Parser),
            std::ptr::null::<AstRawString>(),
            function_scope,
            &raw const body,
            0,
            0,
            0,
            FunctionLiteral::kNoDuplicateParameters,
            function_syntax_kind::kAccessorOrMethod,
            FunctionLiteral::kShouldEagerCompile,
            pos,
            true,
            ParserBase_Parser::GetNextInfoId(this as *mut ParserBase_Parser),
            std::ptr::null_mut::<ProducedPreparseData>(),
        );
        let prefix: *const AstRawString = if !name.is_null() {
            AstValueFactory::get_space_string(ParserBase_Parser::ast_value_factory(this as *const ParserBase_Parser))
        } else {
            std::ptr::null::<AstRawString>()
        };
        Self::SetFunctionName(this, getter as *mut Expression, name, prefix);
        getter
    }

    pub unsafe fn MakeAutoAccessorSetter(
        this: *mut Self,
        name_proxy: *mut VariableProxy,
        name: *const AstRawString,
        is_static: bool,
        pos: i32,
    ) -> *mut FunctionLiteral {
        let mut body = ScopedList::<*mut Statement, *mut rt::c_void>::new(ParserBase_Parser::pointer_buffer(
            this as *mut ParserBase_Parser,
        ));
        let _body = rt::guard(&raw mut body);
        let function_scope = ParserBase_Parser::NewFunctionScope(
            this as *const ParserBase_Parser,
            if is_static { function_kind::kStaticSetterFunction } else { function_kind::kSetterFunction },
            std::ptr::null_mut::<Zone>(),
        );
        Self::SetLanguageMode(this, function_scope as *mut Scope, language_mode::kStrict);
        Scope::set_start_position(function_scope as *mut Scope, pos);
        Scope::set_end_position(function_scope as *mut Scope, pos);
        DeclarationScope::DeclareParameter(
            function_scope,
            AstValueFactory::empty_string(ParserBase_Parser::ast_value_factory(this as *const ParserBase_Parser)),
            variable_mode::kTemporary,
            false,
            false,
            ParserBase_Parser::ast_value_factory(this as *const ParserBase_Parser),
            kNoSourcePosition,
        );
        {
            rt::local!(function_state, ParserBase_FunctionState<Self, *mut BreakableStatement>);
            ParserBase_FunctionState::<Self, *mut BreakableStatement>::ctor(
                function_state,
                &raw mut (*this).base.function_state_,
                &raw mut (*this).base.scope_,
                function_scope,
            );
            let _function_state = rt::guard(function_state);
            ScopedList::<*mut Statement, *mut rt::c_void>::Add(
                &raw mut body,
                AstNodeFactory::NewAutoAccessorSetterBody(
                    ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                    name_proxy,
                    pos,
                ) as *mut Statement,
            );
        }
        // TODO(42202709): Enable lazy compilation by adding custom handling in
        //                 `Parser::DoParseFunction`.
        DeclarationScope::set_force_eager_compilation(function_scope, true);
        let setter = AstNodeFactory::NewFunctionLiteral(
            ParserBase_Parser::factory(this as *mut ParserBase_Parser),
            std::ptr::null::<AstRawString>(),
            function_scope,
            &raw const body,
            0,
            1,
            0,
            FunctionLiteral::kNoDuplicateParameters,
            function_syntax_kind::kAccessorOrMethod,
            FunctionLiteral::kShouldEagerCompile,
            pos,
            true,
            ParserBase_Parser::GetNextInfoId(this as *mut ParserBase_Parser),
            std::ptr::null_mut::<ProducedPreparseData>(),
        );
        let prefix: *const AstRawString = if !name.is_null() {
            AstValueFactory::set_space_string(ParserBase_Parser::ast_value_factory(this as *const ParserBase_Parser))
        } else {
            std::ptr::null::<AstRawString>()
        };
        Self::SetFunctionName(this, setter as *mut Expression, name, prefix);
        setter
    }

    pub unsafe fn NewAutoAccessorInfo(
        this: *mut Self,
        scope: *mut ClassScope,
        class_info: *mut ParserBase_Parser_ClassInfo,
        name: *const AstRawString,
        is_static: bool,
        pos: i32,
    ) -> *mut AutoAccessorInfo {
        let accessor_storage_name_proxy = Self::CreateSyntheticContextVariableProxy(
            this,
            scope,
            class_info,
            ParserBase_Parser::AutoAccessorVariableName(
                this as *mut ParserBase_Parser,
                ParserBase_Parser::ast_value_factory(this as *const ParserBase_Parser),
                {
                    let v_1 = (*class_info).autoaccessor_count;
                    (*class_info).autoaccessor_count = v_1.wrapping_add(1);
                    v_1
                },
            ),
            is_static,
        );
        // The property value position will match the beginning of the "accessor"
        // keyword, which can be the same as the start of the parent class scope, use
        // the position of the next two characters to distinguish them.
        let getter =
            Self::MakeAutoAccessorGetter(this, accessor_storage_name_proxy, name, is_static, pos.wrapping_add(1));
        let setter =
            Self::MakeAutoAccessorSetter(this, accessor_storage_name_proxy, name, is_static, pos.wrapping_add(2));
        AstNodeFactory::NewAutoAccessorInfo(
            ParserBase_Parser::factory(this as *mut ParserBase_Parser),
            getter,
            setter,
            accessor_storage_name_proxy,
        )
    }

    pub unsafe fn NewClassLiteralPropertyWithAccessorInfo(
        this: *mut Self,
        scope: *mut ClassScope,
        class_info: *mut ParserBase_Parser_ClassInfo,
        name: *const AstRawString,
        key: *mut Expression,
        value: *mut Expression,
        is_static: bool,
        is_computed_name: bool,
        is_private: bool,
        pos: i32,
    ) -> *mut ClassLiteralProperty {
        let accessor_info = Self::NewAutoAccessorInfo(this, scope, class_info, name, is_static, pos);
        AstNodeFactory::NewClassLiteralProperty_AutoAccessorInfo_ptr(
            ParserBase_Parser::factory(this as *mut ParserBase_Parser),
            key,
            value,
            accessor_info,
            is_static,
            is_computed_name,
            is_private,
        )
    }

    pub unsafe fn ReportUnexpectedTokenAt(
        this: *mut Self,
        mut location: Scanner_Location,
        token: Token_Value,
        mut message: MessageTemplate,
    ) {
        let mut arg: *const i8 = std::ptr::null::<i8>();
        match token {
            Token::kEos => {
                message = message_template::kUnexpectedEOS;
            }
            Token::kSmi | Token::kNumber | Token::kBigInt => {
                message = message_template::kUnexpectedTokenNumber;
            }
            Token::kString => {
                message = message_template::kUnexpectedTokenString;
            }
            Token::kPrivateName | Token::kIdentifier => {
                message = message_template::kUnexpectedTokenIdentifier;
                // Use ReportMessageAt with the AstRawString parameter; skip the
                // ReportMessageAt below.
                ParserBase_Parser::internal_ReportMessageAt_const_AstRawString_ptr_Location_MessageTemplate_AstRawString_ptr_ref_1_ec334(this as *mut ParserBase_Parser, location, message, Self::GetIdentifier(this));
                return;
            }
            Token::kAwait | Token::kEnum => {
                message = message_template::kUnexpectedReserved;
            }
            Token::kLet | Token::kStatic | Token::kYield | Token::kFutureStrictReservedWord => 'switch: {
                if is_strict(ParserBase_Parser::language_mode(this as *mut ParserBase_Parser)) {
                    message = message_template::kUnexpectedStrictReserved;
                    break 'switch;
                }
                ParserBase_Parser::internal_ReportMessageAt_const_AstRawString_ptr_Location_MessageTemplate_AstRawString_ptr_ref_1_ec334(this as *mut ParserBase_Parser, location, message_template::kUnexpectedTokenIdentifier, Self::GetIdentifier(this));
                return;
            }
            Token::kTemplateSpan | Token::kTemplateTail => {
                message = message_template::kUnexpectedTemplateString;
            }
            Token::kEscapedStrictReservedWord | Token::kEscapedKeyword => {
                message = message_template::kInvalidEscapedReservedWord;
            }
            Token::kIllegal => {
                if Scanner::has_error(ParserBase_Parser::scanner(this as *const ParserBase_Parser)) {
                    message = Scanner::error(ParserBase_Parser::scanner(this as *const ParserBase_Parser));
                    location = *Scanner::error_location(ParserBase_Parser::scanner(this as *const ParserBase_Parser));
                } else {
                    message = message_template::kInvalidOrUnexpectedToken;
                }
            }
            Token::kRegExpLiteral => {
                message = message_template::kUnexpectedTokenRegExp;
            }
            _ => {
                let name = Token::String_(token);
                arg = name;
            }
        }
        ParserBase_Parser::internal_ReportMessageAt_const_i8_ptr_Location_MessageTemplate_i8_ptr_ref_1246_6a403(
            this as *mut ParserBase_Parser,
            location,
            message,
            arg,
        );
    }

    // ----------------------------------------------------------------------------
    // Implementation of Parser

    /// Returns true if we have a binary expression between two literals. In that
    /// case, *x will be changed to an expression which is the computed value.
    pub unsafe fn ShortcutLiteralBinaryExpression(
        this: *mut Self,
        x: *mut *mut Expression,
        y: *mut Expression,
        op: Token_Value,
        pos: i32,
    ) -> bool {
        // Constant fold numeric operations.
        if Expression::IsNumberLiteral(*x) && Expression::IsNumberLiteral(y) {
            let x_val = (*AstNode::AsLiteral(*x as *mut AstNode)).AsNumber();
            let y_val = (*AstNode::AsLiteral(y as *mut AstNode)).AsNumber();
            match op {
                Token::kAdd => {
                    *x = AstNodeFactory::NewNumberLiteral(
                        ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                        x_val + y_val,
                        pos,
                    ) as *mut Expression;
                    return true;
                }
                Token::kSub => {
                    *x = AstNodeFactory::NewNumberLiteral(
                        ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                        x_val - y_val,
                        pos,
                    ) as *mut Expression;
                    return true;
                }
                Token::kMul => {
                    *x = AstNodeFactory::NewNumberLiteral(
                        ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                        x_val * y_val,
                        pos,
                    ) as *mut Expression;
                    return true;
                }
                Token::kDiv => {
                    *x = AstNodeFactory::NewNumberLiteral(
                        ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                        Divide_f64(x_val, y_val),
                        pos,
                    ) as *mut Expression;
                    return true;
                }
                Token::kMod => {
                    *x = AstNodeFactory::NewNumberLiteral(
                        ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                        Modulo(x_val, y_val),
                        pos,
                    ) as *mut Expression;
                    return true;
                }
                Token::kBitOr => {
                    let value = DoubleToInt32(x_val) | DoubleToInt32(y_val);
                    *x = AstNodeFactory::NewNumberLiteral(
                        ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                        value as f64,
                        pos,
                    ) as *mut Expression;
                    return true;
                }
                Token::kBitAnd => {
                    let value = DoubleToInt32(x_val) & DoubleToInt32(y_val);
                    *x = AstNodeFactory::NewNumberLiteral(
                        ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                        value as f64,
                        pos,
                    ) as *mut Expression;
                    return true;
                }
                Token::kBitXor => {
                    let value = DoubleToInt32(x_val) ^ DoubleToInt32(y_val);
                    *x = AstNodeFactory::NewNumberLiteral(
                        ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                        value as f64,
                        pos,
                    ) as *mut Expression;
                    return true;
                }
                Token::kShl => {
                    let value = ShlWithWraparound_i32(DoubleToInt32(x_val), DoubleToInt32(y_val));
                    *x = AstNodeFactory::NewNumberLiteral(
                        ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                        value as f64,
                        pos,
                    ) as *mut Expression;
                    return true;
                }
                Token::kShr => {
                    let shift = (DoubleToInt32(y_val) & 0x1F) as u32;
                    let value = DoubleToUint32(x_val).wrapping_shr(shift);
                    *x = AstNodeFactory::NewNumberLiteral(
                        ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                        value as f64,
                        pos,
                    ) as *mut Expression;
                    return true;
                }
                Token::kSar => {
                    let shift = (DoubleToInt32(y_val) & 0x1F) as u32;
                    let value = ArithmeticShiftRight_i32(DoubleToInt32(x_val), shift as i32);
                    *x = AstNodeFactory::NewNumberLiteral(
                        ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                        value as f64,
                        pos,
                    ) as *mut Expression;
                    return true;
                }
                Token::kExp => {
                    *x = AstNodeFactory::NewNumberLiteral(
                        ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                        pow(x_val, y_val),
                        pos,
                    ) as *mut Expression;
                    return true;
                }
                _ => {}
            }
        }
        // Constant fold string concatenation:
        //   "abc" + "def" -> "abcdef"
        // Note that this only works for folding into the LHS of a left-associative
        // binary expression. String concatenation folding on the RHS is handled by
        // `CollapseNaryExpression`, which can't re-use this method since non-string
        // literal concatenation is not commutative.
        if op == Token::kAdd {
            // TODO(leszeks): We could also eagerly convert other literals to string if
            // one side of the addition is a string.
            if Self::ShortcutStringLiteralAppendExpression(this, x, y) {
                return true;
            }
        }
        false
    }

    /// Returns true if we have two string literals passed into an add. In that
    /// case, *x will be changed to an expression which is the concatenated string.
    pub unsafe fn ShortcutStringLiteralAppendExpression(
        this: *mut Self,
        x: *mut *mut Expression,
        y: *mut Expression,
    ) -> bool {
        if !Expression::IsStringLiteral(y) {
            return false;
        }
        let y_val = Literal::AsRawString(AstNode::AsLiteral(y as *mut AstNode));
        // Only consider string concatenation of two strings.
        // TODO(leszeks): We could also eagerly convert other literals to string if
        // one side of the addition is a string. We'd have to be careful around
        // associativity though, in case x is the RHS-most expression of an n-ary
        // addition.
        if Expression::IsStringLiteral(*x) {
            let x_val = Literal::AsRawString(AstNode::AsLiteral(*x as *mut AstNode));
            let cons = AstValueFactory::NewConsString_AstRawString_ptr_AstRawString_ptr(
                ParserBase_Parser::ast_value_factory(this as *const ParserBase_Parser),
                x_val,
                y_val,
            );
            *x = AstNodeFactory::NewConsStringLiteral(
                ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                cons,
                (**x).base.position(),
            ) as *mut Expression;
            return true;
        }
        if Expression::IsConsStringLiteral(*x) {
            AstConsString::AddString(
                Literal::AsConsString(AstNode::AsLiteral(*x as *mut AstNode)),
                ParserBase_Parser::zone(this as *const ParserBase_Parser),
                y_val,
            );
            Expression::clear_parenthesized(*x);
            return true;
        }
        false
    }

    pub unsafe fn CollapseConditionalChain(
        this: *mut Self,
        x: *mut *mut Expression,
        cond: *mut Expression,
        then_expression: *mut Expression,
        else_expression: *mut Expression,
        pos: i32,
        then_range: *const SourceRange,
    ) -> bool {
        if !(*x).is_null() && (**x).base.IsConditionalChain() {
            let conditional_chain = AstNode::AsConditionalChain(*x as *mut AstNode);
            if !then_expression.is_null() {
                ConditionalChain::AddChainEntry(conditional_chain, cond, then_expression, pos);
                Self::AppendConditionalChainSourceRange(this, conditional_chain, then_range);
            }
            if !else_expression.is_null() {
                ConditionalChain::set_else_expression(conditional_chain, else_expression);
            }
            return true;
        }
        false
    }

    pub unsafe fn AppendConditionalChainElse(this: *mut Self, x: *mut *mut Expression, else_range: *const SourceRange) {
        if !(*x).is_null() && (**x).base.IsConditionalChain() {
            let conditional_chain = AstNode::AsConditionalChain(*x as *mut AstNode);
            Self::AppendConditionalChainElseSourceRange(this, conditional_chain, else_range);
        }
    }

    /// Returns true if we have a binary operation between a binary/n-ary
    /// expression (with the same operation) and a value, which can be collapsed
    /// into a single n-ary expression. In that case, *x will be changed to an
    /// n-ary expression.
    pub unsafe fn CollapseNaryExpression(
        this: *mut Self,
        x: *mut *mut Expression,
        y: *mut Expression,
        op: Token_Value,
        pos: i32,
        range: *const SourceRange,
    ) -> bool {
        // Filter out unsupported ops.
        if !Token::IsBinaryOp(op) || op == Token::kExp {
            return false;
        }
        // Convert *x into an nary operation with the given op, returning false if
        // this is not possible.
        let nary: *mut NaryOperation;
        if (**x).base.IsBinaryOperation() {
            let binop = AstNode::AsBinaryOperation(*x as *mut AstNode);
            if BinaryOperation::op(binop) != op {
                return false;
            }
            nary = AstNodeFactory::NewNaryOperation(
                ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                op,
                BinaryOperation::left(binop),
                2,
            );
            NaryOperation::AddSubsequent(nary, BinaryOperation::right(binop), (*binop).base.base.position());
            Self::ConvertBinaryToNaryOperationSourceRange(this, binop, nary);
            *x = nary as *mut Expression;
        } else if (**x).base.IsNaryOperation() {
            nary = AstNode::AsNaryOperation(*x as *mut AstNode);
            if NaryOperation::op(nary) != op {
                return false;
            }
        } else {
            return false;
        }
        let mut last = NaryOperation::last(nary);
        // Try to shortcut sequential string literal appends:
        //  expr + "abc" + "def" -> expr + "abcdef"
        // Folding on the LHS of expr is handled by the more general
        // ShortcutLiteralBinaryExpression, this is a special case for RHS string
        // literal concatenation since this is commutative.
        if op == Token::kAdd && Self::ShortcutStringLiteralAppendExpression(this, &raw mut last, y) {
            // Append our current expression to the nary operation.
            NaryOperation::UpdateLast(nary, last);
        } else {
            // Otherwise append our current expression to the nary operation.
            NaryOperation::AddSubsequent(nary, y, pos);
        }
        Expression::clear_parenthesized(nary as *mut Expression);
        Self::AppendNaryOperationSourceRange(this, nary, range);
        true
    }

    pub unsafe fn GetBigIntAsSymbol(this: *mut Self) -> *const AstRawString {
        let literal = Scanner::BigIntLiteral(ParserBase_Parser::scanner(this as *const ParserBase_Parser));
        if *literal.op_index(0) != b'0' || literal.length() == 1 {
            return AstValueFactory::GetOneByteString_Vector_const_u8(
                ParserBase_Parser::ast_value_factory(this as *const ParserBase_Parser),
                literal,
            );
        }
        let mut parts = BigIntLiteralToDecimal((*this).local_isolate_, literal);
        let _parts = rt::guard(&raw mut parts);
        let decimal = __Cr_get_T_610_8d36b::<__Cr_unique_ptr_3dab3<u8, SandboxFreeDeleter>, u32>(&raw mut parts);
        let length = __Cr_get_T_610_04e97::<__Cr_unique_ptr_3dab3<u8, SandboxFreeDeleter>, u32>(&raw mut parts);
        AstValueFactory::GetOneByteString_Vector_const_u8(
            ParserBase_Parser::ast_value_factory(this as *const ParserBase_Parser),
            base_Vector_d161b::<u8>::new_T_usize((*decimal).get(), *length as usize),
        )
    }

    /// Returns a UnaryExpression or, in one of the following cases, a Literal.
    /// ! <literal> -> true / false
    /// + <Number literal> -> <Number literal>
    /// - <Number literal> -> <Number literal with value negated>
    /// ~ <literal> -> true / false
    pub unsafe fn BuildUnaryExpression(
        this: *mut Self,
        expression: *mut Expression,
        op: Token_Value,
        pos: i32,
    ) -> *mut Expression {
        let literal = AstNode::AsLiteral(expression as *mut AstNode) as *const Literal;
        if !literal.is_null() {
            if op == Token::kNot {
                // Convert the literal to a boolean condition and negate it.
                return AstNodeFactory::NewBooleanLiteral(
                    ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                    Literal::ToBooleanIsFalse(literal),
                    pos,
                ) as *mut Expression;
            } else if Expression::IsNumberLiteral(literal as *const Expression) {
                // Compute some expressions involving only number literals.
                let value = (*literal).AsNumber();
                match op {
                    Token::kAdd => return expression,
                    Token::kSub => {
                        return AstNodeFactory::NewNumberLiteral(
                            ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                            -value,
                            pos,
                        ) as *mut Expression;
                    }
                    Token::kBitNot => {
                        return AstNodeFactory::NewNumberLiteral(
                            ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                            !DoubleToInt32(value) as f64,
                            pos,
                        ) as *mut Expression;
                    }
                    _ => {}
                }
            }
        }
        AstNodeFactory::NewUnaryOperation(
            ParserBase_Parser::factory(this as *mut ParserBase_Parser),
            op,
            expression,
            pos,
        ) as *mut Expression
    }

    /// Generic AST generator for throwing errors from compiled code.
    pub unsafe fn NewThrowError(
        this: *mut Self,
        id: Runtime_FunctionId,
        message: MessageTemplate,
        pos: i32,
    ) -> *mut Expression {
        let mut args = ScopedList::<*mut Expression, *mut rt::c_void>::new(ParserBase_Parser::pointer_buffer(
            this as *mut ParserBase_Parser,
        ));
        let _args = rt::guard(&raw mut args);
        ScopedList::<*mut Expression, *mut rt::c_void>::Add(
            &raw mut args,
            AstNodeFactory::NewSmiLiteral(ParserBase_Parser::factory(this as *mut ParserBase_Parser), message, pos)
                as *mut Expression,
        );
        let call_constructor = AstNodeFactory::NewCallRuntime(
            ParserBase_Parser::factory(this as *mut ParserBase_Parser),
            id,
            &raw const args,
            pos,
        );
        AstNodeFactory::NewThrow(
            ParserBase_Parser::factory(this as *mut ParserBase_Parser),
            call_constructor as *mut Expression,
            pos,
        ) as *mut Expression
    }

    pub unsafe fn NewSuperPropertyReference(this: *mut Self, pos: i32) -> *mut Expression {
        let home_object_name: *const AstRawString = if IsStatic(DeclarationScope::function_kind(
            Scope::GetReceiverScope(ParserBase_Parser::scope(this as *const ParserBase_Parser)),
        )) {
            AstValueFactory::dot_static_home_object_string((*this).base.ast_value_factory_)
        } else {
            AstValueFactory::dot_home_object_string((*this).base.ast_value_factory_)
        };
        let proxy = ParserBase_Parser::NewUnresolved_i32(
            this as *mut ParserBase_Parser,
            home_object_name,
            pos,
            NORMAL_VARIABLE,
        );
        VariableProxy::set_is_home_object(proxy);
        AstNodeFactory::NewSuperPropertyReference(
            ParserBase_Parser::factory(this as *mut ParserBase_Parser),
            proxy,
            pos,
        ) as *mut Expression
    }

    pub unsafe fn NewSuperCallReference(this: *mut Self, pos: i32) -> *mut SuperCallReference {
        let new_target_proxy = ParserBase_Parser::NewUnresolved_i32(
            this as *mut ParserBase_Parser,
            AstValueFactory::dot_new_target_string(ParserBase_Parser::ast_value_factory(
                this as *const ParserBase_Parser,
            )),
            pos,
            NORMAL_VARIABLE,
        );
        let this_function_proxy = ParserBase_Parser::NewUnresolved_i32(
            this as *mut ParserBase_Parser,
            AstValueFactory::dot_this_function_string(ParserBase_Parser::ast_value_factory(
                this as *const ParserBase_Parser,
            )),
            pos,
            NORMAL_VARIABLE,
        );
        AstNodeFactory::NewSuperCallReference(
            ParserBase_Parser::factory(this as *mut ParserBase_Parser),
            new_target_proxy,
            this_function_proxy,
            pos,
        )
    }

    pub unsafe fn NewTargetExpression(this: *mut Self, pos: i32) -> *mut Expression {
        let proxy = ParserBase_Parser::NewUnresolved_i32(
            this as *mut ParserBase_Parser,
            AstValueFactory::dot_new_target_string(ParserBase_Parser::ast_value_factory(
                this as *const ParserBase_Parser,
            )),
            pos,
            NORMAL_VARIABLE,
        );
        VariableProxy::set_is_new_target(proxy);
        proxy as *mut Expression
    }

    pub unsafe fn ImportMetaExpression(this: *mut Self, pos: i32) -> *mut Expression {
        let mut args = ScopedList::<*mut Expression, *mut rt::c_void>::new(ParserBase_Parser::pointer_buffer(
            this as *mut ParserBase_Parser,
        ));
        let _args = rt::guard(&raw mut args);
        if !ParserBase_Parser::has_module_in_scope_chain(this as *const ParserBase_Parser) {
            // When debugging, we permit import.meta invocations -- however, they will
            // never produce a non-undefined result outside of a module.
            return AstNodeFactory::NewUndefinedLiteral(ParserBase_Parser::factory(this as *mut ParserBase_Parser), pos)
                as *mut Expression;
        }
        AstNodeFactory::NewCallRuntime(
            ParserBase_Parser::factory(this as *mut ParserBase_Parser),
            Runtime::kInlineGetImportMetaObject,
            &raw const args,
            pos,
        ) as *mut Expression
    }

    pub unsafe fn ExpressionFromLiteral(this: *mut Self, token: Token_Value, pos: i32) -> *mut Expression {
        match token {
            Token::kNullLiteral => {
                return AstNodeFactory::NewNullLiteral(ParserBase_Parser::factory(this as *mut ParserBase_Parser), pos)
                    as *mut Expression;
            }
            Token::kTrueLiteral => {
                return AstNodeFactory::NewBooleanLiteral(
                    ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                    true,
                    pos,
                ) as *mut Expression;
            }
            Token::kFalseLiteral => {
                return AstNodeFactory::NewBooleanLiteral(
                    ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                    false,
                    pos,
                ) as *mut Expression;
            }
            Token::kSmi => {
                let value = Scanner::smi_value(ParserBase_Parser::scanner(this as *const ParserBase_Parser));
                return AstNodeFactory::NewSmiLiteral(
                    ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                    value as i32,
                    pos,
                ) as *mut Expression;
            }
            Token::kNumber => {
                let value = Scanner::DoubleValue(ParserBase_Parser::scanner(this as *const ParserBase_Parser));
                return AstNodeFactory::NewNumberLiteral(
                    ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                    value,
                    pos,
                ) as *mut Expression;
            }
            Token::kBigInt => {
                Self::CountUsage(this, Isolate::kBigInt);
                return AstNodeFactory::NewBigIntLiteral(
                    ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                    AstBigInt::new(Scanner::CurrentLiteralAsCString(
                        ParserBase_Parser::scanner(this as *const ParserBase_Parser),
                        ParserBase_Parser::zone(this as *const ParserBase_Parser),
                    )),
                    pos,
                ) as *mut Expression;
            }
            Token::kString => {
                return AstNodeFactory::NewStringLiteral(
                    ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                    Self::GetSymbol(this),
                    pos,
                ) as *mut Expression;
            }
            _ => {}
        }
        Self::FailureExpression(this)
    }

    pub unsafe fn NewV8Intrinsic(
        this: *mut Self,
        name: *const AstRawString,
        args: *const ScopedList<*mut Expression, *mut rt::c_void>,
        pos: i32,
    ) -> *mut Expression {
        // Natives syntax is not allowed in extensions code but it might be useful
        // for debugging purposes provided that --allow-natives-syntax flag is
        // enabled.
        if Self::ParsingExtension(this) {
            // The extension structures are only accessible while parsing the
            // very first time, not when reparsing because of lazy compilation.
            DeclarationScope::ForceEagerCompilation(ParserBase_Parser::GetClosureScope(
                this as *const ParserBase_Parser,
            ));
        }
        if !AstRawString::is_one_byte(name) {
            // There are no two-byte named intrinsics.
            ParserBase_Parser::internal_ReportMessage_const_AstRawString_ptr_MessageTemplate_AstRawString_ptr_ref_1241_550df(this as *mut ParserBase_Parser, message_template::kNotDefined, name);
            return Self::FailureExpression(this);
        }
        let function = Runtime::FunctionForName(AstRawString::raw_data(name), AstRawString::length(name));
        // Be more permissive when fuzzing. Intrinsics are not supported.
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Self::NewV8RuntimeFunctionForFuzzing(this, function, args, pos);
        }
        if function.is_null() {
            ParserBase_Parser::internal_ReportMessage_const_AstRawString_ptr_MessageTemplate_AstRawString_ptr_ref_1241_550df(this as *mut ParserBase_Parser, message_template::kNotDefined, name);
            return Self::FailureExpression(this);
        }
        // Check that the expected number of arguments are being passed.
        if (*function).nargs != -1
            && (*function).nargs as i32 != ScopedList::<*mut Expression, *mut rt::c_void>::length(args)
        {
            ParserBase_Parser::internal_ReportMessage_MessageTemplate_1241_bfab2(
                this as *mut ParserBase_Parser,
                message_template::kRuntimeWrongNumArgs,
            );
            return Self::FailureExpression(this);
        }
        AstNodeFactory::NewCallRuntime_Function_ptr(
            ParserBase_Parser::factory(this as *mut ParserBase_Parser),
            function,
            args,
            pos,
        ) as *mut Expression
    }

    /// More permissive runtime-function creation on fuzzers.
    pub unsafe fn NewV8RuntimeFunctionForFuzzing(
        this: *mut Self,
        function: *const Runtime_Function,
        args: *const ScopedList<*mut Expression, *mut rt::c_void>,
        pos: i32,
    ) -> *mut Expression {
        rt::check!((*v8_flags.p()).fuzzing.to_bool(), V8_Fatal, c"v8_flags.fuzzing");
        // Intrinsics are not supported for fuzzing. Only allow runtime functions
        // marked as fuzzing-safe. Also prevent later errors due to too few arguments
        // and just ignore this call.
        if function.is_null()
            || !Runtime::IsEnabledForFuzzing((*function).function_id)
            || (*function).nargs as i32 > ScopedList::<*mut Expression, *mut rt::c_void>::length(args)
        {
            return AstNodeFactory::NewUndefinedLiteral(
                ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                kNoSourcePosition,
            ) as *mut Expression;
        }
        // Flexible number of arguments permitted.
        if (*function).nargs == -1 {
            return AstNodeFactory::NewCallRuntime_Function_ptr(
                ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                function,
                args,
                pos,
            ) as *mut Expression;
        }
        // Otherwise ignore superfluous arguments.
        let mut permissive_args = ScopedList::<*mut Expression, *mut rt::c_void>::new(
            ParserBase_Parser::pointer_buffer(this as *mut ParserBase_Parser),
        );
        let _permissive_args = rt::guard(&raw mut permissive_args);
        let mut i: i32 = 0;
        while i < (*function).nargs as i32 {
            ScopedList::<*mut Expression, *mut rt::c_void>::Add(
                &raw mut permissive_args,
                *ScopedList::<*mut Expression, *mut rt::c_void>::at_const(args, i),
            );
            i = i.wrapping_add(1);
        }
        AstNodeFactory::NewCallRuntime_Function_ptr(
            ParserBase_Parser::factory(this as *mut ParserBase_Parser),
            function,
            &raw const permissive_args,
            pos,
        ) as *mut Expression
    }

    pub unsafe fn ctor(this: *mut Self, local_isolate: *mut LocalIsolate, info: *mut ParseInfo) {
        ParserBase_Parser::internal_ctor_Zone_ptr_Scanner_ptr_usize_AstValueFactory_ptr__edce4(
            this as *mut ParserBase_Parser,
            ParseInfo::zone(info),
            &raw mut (*this).scanner_,
            ParseInfo::stack_limit(info),
            ParseInfo::ast_value_factory(info),
            ParseInfo::pending_error_handler(info),
            ParseInfo::runtime_call_stats(info),
            ParseInfo::v8_file_logger(info),
            *ParseInfo::flags(info),
            true,
            (*ParseInfo::flags(info)).compile_hints_magic_enabled(),
            (*ParseInfo::flags(info)).compile_hints_per_function_magic_enabled(),
        );
        (*this).local_isolate_ = local_isolate;
        (*this).info_ = info;
        Scanner::ctor(
            &raw mut (*this).scanner_,
            ParseInfo::character_stream(info),
            *ParserBase_Parser::flags(this as *const ParserBase_Parser),
        );
        Zone::ctor(
            &raw mut (*this).preparser_zone_,
            Zone::allocator(ParseInfo::zone(info)),
            c"pre-parser-zone".as_ptr(),
        );
        (*this).reusable_preparser_ = std::ptr::null_mut::<PreParser>();
        (*this).mode_ = Self::PARSE_EAGERLY;
        (*this).maybe_wrapped_arguments_ = MaybeHandle::<FixedArray>::new();
        (*this).source_range_map_ = ParseInfo::source_range_map(info);
        (*this).number_of_named_namespace_exports_ = 0;
        (*this).total_preparse_skipped_ = 0;
        (*this).consumed_preparse_data_ = ParseInfo::consumed_preparse_data(info);
        (*this).preparse_data_buffer_ = vector_JsType::new();
        (*this).parameters_end_pos_ = ParseInfo::parameters_end_pos(info);
        (*this).parsing_dynamic_function_declaration_ = ParseInfo::parameters_end_pos(info) != kNoSourcePosition
            || (*ParseInfo::flags(info)).parse_restriction() == ONLY_SINGLE_FUNCTION_LITERAL;
        // Even though we were passed ParseInfo, we should not store it in
        // Parser - this makes sure that Isolate is not accidentally accessed via
        // ParseInfo during background parsing.
        // Determine if functions can be lazily compiled. This is necessary to
        // allow some of our builtin JS files to be lazily compiled. These
        // builtins cannot be handled lazily by the parser, since we have to know
        // if a function uses the special natives syntax, which is something the
        // parser records.
        // If the debugger requests compilation for break points, we cannot be
        // aggressive about lazy compilation, because it might trigger compilation
        // of functions without an outer context when setting a breakpoint through
        // Debug::FindSharedFunctionInfoInScript
        // We also compile eagerly for kProduceExhaustiveCodeCache.
        let can_compile_lazily = (*ParserBase_Parser::flags(this as *const ParserBase_Parser)).allow_lazy_compile()
            && !(*ParserBase_Parser::flags(this as *const ParserBase_Parser)).is_eager();
        ParserBase_Parser::set_default_eager_compile_hint(
            this as *mut ParserBase_Parser,
            if can_compile_lazily { FunctionLiteral::kShouldLazyCompile } else { FunctionLiteral::kShouldEagerCompile },
        );
        (*this).allow_lazy_ = (*ParserBase_Parser::flags(this as *const ParserBase_Parser)).allow_lazy_compile()
            && (*ParserBase_Parser::flags(this as *const ParserBase_Parser)).allow_lazy_parsing()
            && ParseInfo::extension(info).is_null()
            && can_compile_lazily;
        for feature in 0..Isolate::kUseCounterFeatureCount as i32 {
            *(&raw mut (*this).use_counts_ as *mut i32).offset(feature as isize) = 0;
        }
    }

    /// Initializes an empty scope chain for top-level scripts, or scopes which
    /// consist of only the native context.
    pub unsafe fn InitializeEmptyScopeChain(this: *mut Self, info: *mut ParseInfo) {
        let script_scope = ParserBase_Parser::NewScriptScope(
            this as *const ParserBase_Parser,
            if (*ParserBase_Parser::flags(this as *const ParserBase_Parser)).is_repl_mode() {
                repl_mode::kYes
            } else {
                repl_mode::kNo
            },
        );
        ParseInfo::set_script_scope(info, script_scope);
        (*this).base.original_scope_ = script_scope as *mut Scope;
    }

    /// Deserialize the scope chain prior to parsing in which the script is going
    /// to be executed. If the script is a top-level script, or the scope chain
    /// consists of only a native context, maybe_outer_scope_info should be an
    /// empty handle.
    ///
    /// This only deserializes the scope chain, but doesn't connect the scopes to
    /// their corresponding scope infos. Therefore, looking up variables in the
    /// deserialized scopes is not possible.
    pub unsafe fn DeserializeScopeChain_Isolate(
        this: *mut Self,
        isolate: *mut crate::src::execution::isolate::Isolate,
        info: *mut ParseInfo,
        maybe_outer_scope_info: MaybeDirectHandle<ScopeInfo>,
        mode: Scope_DeserializationMode,
        script: DirectHandle<Script>,
    ) {
        Self::InitializeEmptyScopeChain(this, info);
        let mut outer_scope_info = DirectHandle::<ScopeInfo>::new();
        if maybe_outer_scope_info.internal_ToHandle_T_const_282_87837(&raw mut outer_scope_info) {
            let mut eval_from_script = script.internal_op_deref_const_6bcd5();
            let mut eval_from_scope_info = internal_Tagged_c3d49::<ScopeInfo, Tagged_HeapObject>::new();
            if Script::has_eval_from_scope_info(eval_from_script.op_arrow()) {
                if (*ParseInfo::flags(info)).is_eval() {
                    // If we're compiling the eval string itself, we skip the script created
                    // for the eval script. This eval scope will be created by the parser as
                    // an unresolved scope.
                    eval_from_script = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                        SharedFunctionInfo::script(Script::eval_from_shared(eval_from_script.op_arrow()).op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    );
                }
                if Script::has_eval_from_scope_info(eval_from_script.op_arrow()) {
                    eval_from_scope_info = internal_Cast_Tagged_Object_SourceLocation_520_19179::<ScopeInfo>(
                        Script::eval_from_scope_info(eval_from_script.op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    );
                }
            }
            (*this).base.original_scope_ = Scope::DeserializeScopeChain_Isolate(
                isolate,
                ParserBase_Parser::zone(this as *const ParserBase_Parser),
                outer_scope_info.internal_op_deref_const_6bcd5(),
                ParseInfo::script_scope(info),
                ParserBase_Parser::ast_value_factory(this as *const ParserBase_Parser),
                mode,
                eval_from_script,
                eval_from_scope_info,
                info,
            );
            let receiver_scope = Scope::GetReceiverScope((*this).base.original_scope_);
            if Scope::HasReceiverToDeserialize(receiver_scope as *const Scope) {
                DeclarationScope::DeserializeReceiver(
                    receiver_scope,
                    ParserBase_Parser::ast_value_factory(this as *const ParserBase_Parser),
                );
            }
            if ParseInfo::has_module_in_scope_chain(info) {
                ParserBase_Parser::set_has_module_in_scope_chain(this as *mut ParserBase_Parser);
            }
        }
    }

    pub unsafe fn DeserializeScopeChain_LocalIsolate(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        info: *mut ParseInfo,
        maybe_outer_scope_info: MaybeDirectHandle<ScopeInfo>,
        mode: Scope_DeserializationMode,
        script: DirectHandle<Script>,
    ) {
        Self::InitializeEmptyScopeChain(this, info);
        let mut outer_scope_info = DirectHandle::<ScopeInfo>::new();
        if maybe_outer_scope_info.internal_ToHandle_T_const_282_87837(&raw mut outer_scope_info) {
            let mut eval_from_script = script.internal_op_deref_const_6bcd5();
            let mut eval_from_scope_info = internal_Tagged_c3d49::<ScopeInfo, Tagged_HeapObject>::new();
            if Script::has_eval_from_scope_info(eval_from_script.op_arrow()) {
                if (*ParseInfo::flags(info)).is_eval() {
                    // If we're compiling the eval string itself, we skip the script created
                    // for the eval script. This eval scope will be created by the parser as
                    // an unresolved scope.
                    eval_from_script = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                        SharedFunctionInfo::script(Script::eval_from_shared(eval_from_script.op_arrow()).op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    );
                }
                if Script::has_eval_from_scope_info(eval_from_script.op_arrow()) {
                    eval_from_scope_info = internal_Cast_Tagged_Object_SourceLocation_520_19179::<ScopeInfo>(
                        Script::eval_from_scope_info(eval_from_script.op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    );
                }
            }
            (*this).base.original_scope_ = Scope::DeserializeScopeChain_LocalIsolate(
                isolate,
                ParserBase_Parser::zone(this as *const ParserBase_Parser),
                outer_scope_info.internal_op_deref_const_6bcd5(),
                ParseInfo::script_scope(info),
                ParserBase_Parser::ast_value_factory(this as *const ParserBase_Parser),
                mode,
                eval_from_script,
                eval_from_scope_info,
                info,
            );
            let receiver_scope = Scope::GetReceiverScope((*this).base.original_scope_);
            if Scope::HasReceiverToDeserialize(receiver_scope as *const Scope) {
                DeclarationScope::DeserializeReceiver(
                    receiver_scope,
                    ParserBase_Parser::ast_value_factory(this as *const ParserBase_Parser),
                );
            }
            if ParseInfo::has_module_in_scope_chain(info) {
                ParserBase_Parser::set_has_module_in_scope_chain(this as *mut ParserBase_Parser);
            }
        }
    }
}

pub unsafe fn MaybeProcessSourceRanges(parse_info: *mut ParseInfo, root: *mut Expression, stack_limit_: usize) {
    if !ParseInfo::source_range_map(parse_info).is_null() {
        rt::local!(visitor, SourceRangeAstVisitor);
        SourceRangeAstVisitor::ctor(visitor, stack_limit_, root, ParseInfo::source_range_map(parse_info));
        let _visitor = rt::guard(visitor);
        AstTraversalVisitor::<SourceRangeAstVisitor>::Run(visitor as *mut AstTraversalVisitor<SourceRangeAstVisitor>);
    }
}

impl Parser {
    /// Sets the literal on |info| if parsing succeeded.
    pub unsafe fn ParseProgram(
        this: *mut Self,
        isolate: *mut crate::src::execution::isolate::Isolate,
        script: DirectHandle<Script>,
        info: *mut ParseInfo,
        maybe_outer_scope_info: MaybeDirectHandle<ScopeInfo>,
    ) {
        // It's OK to use the Isolate & counters here, since this function is only
        // called in the main thread.
        let mut timer = ElapsedTimer::new();
        if (*v8_flags.p()).log_function_events.to_bool() {
            ElapsedTimer::Start(&raw mut timer);
        }
        // Initialize parser state.
        Self::DeserializeScopeChain_Isolate(
            this,
            isolate,
            info,
            maybe_outer_scope_info,
            scope_deserialization_mode::kIncludingVariables,
            script,
        );
        if Script::is_wrapped(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            (*this).maybe_wrapped_arguments_ = MaybeHandle::<FixedArray>::new_T_39::<FixedArray>(
                internal_handle_T_Isolate_ptr_72_3c72b::<FixedArray>(
                    Script::wrapped_arguments(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    isolate,
                ),
            );
        }
        Scanner::Initialize(&raw mut (*this).scanner_);
        let mut heritage = __Cr_optional_695cf::<
            ClassScope_HeritageParsingScope,
            __optional_move_base_HeritageParsingScope_0,
        >::__Cr_new_5e35f();
        let _heritage = rt::guard(&raw mut heritage);
        if (*ParserBase_Parser::flags(this as *const ParserBase_Parser)).private_name_lookup_skips_outer_class()
            && Scope::is_class_scope((*this).base.original_scope_)
        {
            __Cr_optional_695cf::<ClassScope_HeritageParsingScope, __optional_move_base_HeritageParsingScope_0>::emplace_ClassScope_ptr_0(&raw mut heritage, &mut Scope::AsClassScope((*this).base.original_scope_));
        }
        let result = Self::DoParseProgram(
            this,
            isolate,
            info,
            Script::eval_from_position(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        if (*ParserBase_Parser::flags(this as *const ParserBase_Parser)).allow_heap_allocation() {
            Self::HandleDebugMagicComments(this, isolate, script);
        }
        if result.is_null() {
            return;
        }
        if (*ParserBase_Parser::flags(this as *const ParserBase_Parser)).private_name_lookup_skips_outer_class() {
            DeclarationScope::RecordNeedsPrivateNameContextChainRecalc(FunctionLiteral::scope(result));
        }
        Scope::set_is_hoisted_in_context(
            FunctionLiteral::scope(result) as *mut Scope,
            (*ParseInfo::flags(info)).is_hoisted_in_context(),
        );
        if (*ParserBase_Parser::flags(this as *const ParserBase_Parser)).allow_heap_allocation() {
            MaybeProcessSourceRanges(info, result as *mut Expression, (*this).base.stack_limit_);
        }
        Self::PostProcessParseResult_Isolate(this, isolate, info, result);
        if (*v8_flags.p()).log_function_events.to_bool()
            && !(*ParserBase_Parser::flags(this as *const ParserBase_Parser)).is_reparse()
        {
            let ms = TimeDelta::InMillisecondsF(&ElapsedTimer::Elapsed(&raw const timer));
            let mut event_name: *const i8 = c"parse-eval".as_ptr();
            let mut start: i32 = -1;
            let mut end: i32 = -1;
            if !(*ParserBase_Parser::flags(this as *const ParserBase_Parser)).is_eval() {
                event_name = c"parse-script".as_ptr();
                start = 0;
                end = String_::length(
                    internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<String_, Undefined>, String_>(
                        Script::source(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                ) as i32;
            }
            if (*v8_flags.p()).log.to_bool() {
                V8FileLogger::FunctionEvent_i8_ptr(
                    crate::src::execution::isolate::Isolate::v8_file_logger(isolate),
                    event_name,
                    (*ParserBase_Parser::flags(this as *const ParserBase_Parser)).script_id(),
                    ms,
                    start,
                    end,
                    rt::EMPTY.as_ptr(),
                    0,
                    true,
                );
            }
        }
    }

    /// Called by ParseProgram after setting up the scanner.
    pub unsafe fn DoParseProgram(
        this: *mut Self,
        isolate: *mut crate::src::execution::isolate::Isolate,
        info: *mut ParseInfo,
        eval_from_position: i32,
    ) -> *mut FunctionLiteral {
        // Note that this function can be called from the main thread or from a
        // background thread. We should not access anything Isolate / heap dependent
        // via ParseInfo, and also not pass it forward. If not on the main thread
        // isolate will be nullptr.
        let _mode_scope = rt::scoped(ScopedModification::<Parser_Mode>::new(
            &raw mut (*this).mode_,
            if (*this).allow_lazy_ { Self::PARSE_LAZILY } else { Self::PARSE_EAGERLY },
        ));
        ParserBase_Parser::ResetInfoId(this as *mut ParserBase_Parser, kFunctionLiteralIdTopLevel);
        let result: *mut FunctionLiteral;
        {
            let mut outer = (*this).base.original_scope_;
            if (*ParserBase_Parser::flags(this as *const ParserBase_Parser)).is_eval() {
                let eval_scope = ParserBase_Parser::NewEvalScope(this as *const ParserBase_Parser, outer);
                DeclarationScope::set_eval_position(eval_scope, eval_from_position.max(0));
                outer = eval_scope as *mut Scope;
            } else if (*ParserBase_Parser::flags(this as *const ParserBase_Parser)).is_module() {
                outer =
                    ParserBase_Parser::NewModuleScope(this as *const ParserBase_Parser, ParseInfo::script_scope(info))
                        as *mut Scope;
            }
            let scope = Scope::AsDeclarationScope(outer);
            Scope::set_start_position(scope as *mut Scope, 0);
            rt::local!(function_state, ParserBase_FunctionState<Self, *mut BreakableStatement>);
            ParserBase_FunctionState::<Self, *mut BreakableStatement>::ctor(
                function_state,
                &raw mut (*this).base.function_state_,
                &raw mut (*this).base.scope_,
                scope,
            );
            let _function_state = rt::guard(function_state);
            let mut body = ScopedList::<*mut Statement, *mut rt::c_void>::new(ParserBase_Parser::pointer_buffer(
                this as *mut ParserBase_Parser,
            ));
            let _body = rt::guard(&raw mut body);
            let beg_pos = (*Scanner::location(ParserBase_Parser::scanner(this as *const ParserBase_Parser))).beg_pos;
            if (*ParserBase_Parser::flags(this as *const ParserBase_Parser)).is_module() {
                Self::PrepareGeneratorVariables(this);
                let initial_yield = Self::BuildInitialYield(this, kNoSourcePosition, function_kind::kGeneratorFunction);
                ScopedList::<*mut Statement, *mut rt::c_void>::Add(
                    &raw mut body,
                    AstNodeFactory::NewExpressionStatement(
                        ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                        initial_yield,
                        kNoSourcePosition,
                    ) as *mut Statement,
                );
                Self::ParseModuleItemList(this, &raw mut body);
                // Modules will always have an initial yield. If there are any
                // additional suspends, they are awaits, and we treat the module as a
                // ModuleWithTopLevelAwait.
                if ParserBase_FunctionState::<Self, *mut BreakableStatement>::suspend_count(function_state) > 1 {
                    DeclarationScope::set_module_has_toplevel_await(scope);
                }
                if !ParserBase_Parser::has_error(this as *const ParserBase_Parser)
                    && !SourceTextModuleDescriptor::Validate(
                        ParserBase_Parser::module(this as *const ParserBase_Parser),
                        Scope::AsModuleScope(ParserBase_Parser::scope(this as *const ParserBase_Parser)),
                        ParserBase_Parser::pending_error_handler(this as *mut ParserBase_Parser),
                        ParserBase_Parser::zone(this as *const ParserBase_Parser),
                    )
                {
                    Scanner::set_parser_error(ParserBase_Parser::scanner(this as *const ParserBase_Parser));
                }
            } else if ParseInfo::is_wrapped_as_function(info) {
                Self::ParseWrapped(
                    this,
                    isolate,
                    info,
                    &raw mut body,
                    scope,
                    ParserBase_Parser::zone(this as *const ParserBase_Parser),
                );
            } else if (*ParserBase_Parser::flags(this as *const ParserBase_Parser)).is_repl_mode() {
                Self::ParseREPLProgram(this, info, &raw mut body, scope);
            } else {
                // Don't count the mode in the use counters--give the program a chance
                // to enable script-wide strict mode below.
                Scope::SetLanguageMode(
                    ParserBase_Parser::scope(this as *const ParserBase_Parser),
                    ParseInfo::language_mode(info),
                );
                ParserBase_Parser::ParseStatementList_ScopedList_Statement_ptr_void_ptr_ptr(
                    this as *mut ParserBase_Parser,
                    &raw mut body,
                    Token::kEos,
                );
            }
            // The parser will peek but not consume kEos.  Our scope logically goes all
            // the way to the kEos, though.
            Scope::set_end_position(
                scope as *mut Scope,
                ParserBase_Parser::peek_position(this as *const ParserBase_Parser),
            );
            if is_strict(ParserBase_Parser::language_mode(this as *mut ParserBase_Parser)) {
                ParserBase_Parser::internal_CheckStrictOctalLiteral_i32_i32_730b1(
                    this as *mut ParserBase_Parser,
                    beg_pos,
                    ParserBase_Parser::end_position(this as *const ParserBase_Parser),
                );
            }
            if is_sloppy(ParserBase_Parser::language_mode(this as *mut ParserBase_Parser)) {
                // TODO(littledan): Function bindings on the global object that modify
                // pre-existing bindings should be made writable, enumerable and
                // nonconfigurable if possible, whereas this code will leave attributes
                // unchanged if the property already exists.
                Self::InsertSloppyBlockFunctionVarBindings(this, scope);
            }
            // Internalize the ast strings in the case of eval so we can check for
            // conflicting var declarations with outer scope-info-backed scopes.
            if (*ParserBase_Parser::flags(this as *const ParserBase_Parser)).allow_heap_allocation() {
                if (*ParserBase_Parser::flags(this as *const ParserBase_Parser)).is_eval() {
                    AstValueFactory::Internalize_Isolate(ParseInfo::ast_value_factory(info), isolate);
                }
                ParserBase_Parser::internal_CheckConflictingVarDeclarations_DeclarationScope_ptr_3517d(
                    this as *mut ParserBase_Parser,
                    scope,
                );
            }
            // For sloppy eval though, we clear dynamic variables created for toplevel
            // var to avoid resolving to a variable when the variable and proxy are in
            // the same eval execution. The variable is not available on subsequent lazy
            // executions of functions in the eval, so this avoids inner functions from
            // looking up different variables during eager and lazy compilation.
            if (*ParserBase_Parser::flags(this as *const ParserBase_Parser)).is_eval() {
                Scope::RemoveDynamic(outer);
            }
            if (*ParserBase_Parser::flags(this as *const ParserBase_Parser)).parse_restriction()
                == ONLY_SINGLE_FUNCTION_LITERAL
            {
                if ScopedList::<*mut Statement, *mut rt::c_void>::length(&raw const body) != 1
                    || !(**ScopedList::<*mut Statement, *mut rt::c_void>::internal_at_i32_54f6f(&raw mut body, 0))
                        .base
                        .IsExpressionStatement()
                    || !(*(*AstNode::AsExpressionStatement(
                        *ScopedList::<*mut Statement, *mut rt::c_void>::internal_at_i32_54f6f(&raw mut body, 0)
                            as *mut AstNode,
                    ))
                    .expression())
                    .base
                    .IsFunctionLiteral()
                {
                    ParserBase_Parser::internal_ReportMessage_MessageTemplate_1241_bfab2(
                        this as *mut ParserBase_Parser,
                        message_template::kSingleFunctionLiteral,
                    );
                }
            }
            let parameter_count: i32 = 0;
            result = AstNodeFactory::NewScriptOrEvalFunctionLiteral(
                ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                scope,
                &raw const body,
                ParserBase_FunctionState::<Self, *mut BreakableStatement>::expected_property_count(function_state),
                parameter_count,
            );
            FunctionLiteral::set_suspend_count(
                result,
                ParserBase_FunctionState::<Self, *mut BreakableStatement>::suspend_count(function_state),
            );
        }
        ParseInfo::set_max_info_id(info, ParserBase_Parser::GetLastInfoId(this as *const ParserBase_Parser));
        if ParserBase_Parser::has_error(this as *const ParserBase_Parser) {
            return std::ptr::null_mut::<FunctionLiteral>();
        }
        Self::RecordFunctionLiteralSourceRange(this, result);
        result
    }

    pub unsafe fn PostProcessParseResult_Isolate(
        this: *mut Self,
        isolate: *mut crate::src::execution::isolate::Isolate,
        info: *mut ParseInfo,
        literal: *mut FunctionLiteral,
    ) {
        ParseInfo::set_literal(info, literal);
        ParseInfo::set_language_mode(info, FunctionLiteral::language_mode(literal));
        if (*ParseInfo::flags(info)).is_eval() {
            ParseInfo::set_allow_eval_cache(
                info,
                ParserBase_Parser::allow_eval_cache(this as *const ParserBase_Parser),
            );
        }
        if (*ParserBase_Parser::flags(this as *const ParserBase_Parser)).allow_heap_allocation() {
            AstValueFactory::Internalize_Isolate(ParseInfo::ast_value_factory(info), isolate);
        }
        let scope = Scope::AsDeclarationScope(FunctionLiteral::scope(literal) as *mut Scope);
        // Top-level variables in a script can be accessed by other scripts.
        if Scope::is_script_scope(scope as *const Scope) {
            let range_1 = Scope::locals(scope as *mut Scope);
            let mut begin_1 = ThreadedListBase_Variable_EmptyBase::base_begin_1acd5(range_1);
            let end_1 = ThreadedListBase_Variable_EmptyBase::end(range_1);
            while !begin_1.op_eq(end_1) {
                let var = *ThreadedListBase_Variable_EmptyBase_Iterator_::op_deref(&raw mut begin_1);
                Variable::set_is_used(var);
                if Variable::mode(var) != variable_mode::kConst
                    || (*ParserBase_Parser::flags(this as *const ParserBase_Parser)).is_repl_mode()
                {
                    Variable::SetMaybeAssigned(var);
                }
                ThreadedListBase_Variable_EmptyBase_Iterator_::base_op_inc_b3c1c(&raw mut begin_1);
            }
        }
        let mut has_stack_overflow = false;
        if !Rewriter::Rewrite(info, &raw mut has_stack_overflow) || !DeclarationScope::Analyze(info) {
            // Null out the literal to indicate that something failed.
            ParseInfo::set_literal(info, std::ptr::null_mut::<FunctionLiteral>());
            if has_stack_overflow {
                // Propagate stack overflow state from Rewriter to parser.
                ParserBase_Parser::set_stack_overflow(this as *mut ParserBase_Parser);
            }
        }
    }

    pub unsafe fn PostProcessParseResult_LocalIsolate(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        info: *mut ParseInfo,
        literal: *mut FunctionLiteral,
    ) {
        ParseInfo::set_literal(info, literal);
        ParseInfo::set_language_mode(info, FunctionLiteral::language_mode(literal));
        if (*ParseInfo::flags(info)).is_eval() {
            ParseInfo::set_allow_eval_cache(
                info,
                ParserBase_Parser::allow_eval_cache(this as *const ParserBase_Parser),
            );
        }
        if (*ParserBase_Parser::flags(this as *const ParserBase_Parser)).allow_heap_allocation() {
            AstValueFactory::Internalize_LocalIsolate(ParseInfo::ast_value_factory(info), isolate);
        }
        let scope = Scope::AsDeclarationScope(FunctionLiteral::scope(literal) as *mut Scope);
        // Top-level variables in a script can be accessed by other scripts.
        if Scope::is_script_scope(scope as *const Scope) {
            let range_1 = Scope::locals(scope as *mut Scope);
            let mut begin_1 = ThreadedListBase_Variable_EmptyBase::base_begin_1acd5(range_1);
            let end_1 = ThreadedListBase_Variable_EmptyBase::end(range_1);
            while !begin_1.op_eq(end_1) {
                let var = *ThreadedListBase_Variable_EmptyBase_Iterator_::op_deref(&raw mut begin_1);
                Variable::set_is_used(var);
                if Variable::mode(var) != variable_mode::kConst
                    || (*ParserBase_Parser::flags(this as *const ParserBase_Parser)).is_repl_mode()
                {
                    Variable::SetMaybeAssigned(var);
                }
                ThreadedListBase_Variable_EmptyBase_Iterator_::base_op_inc_b3c1c(&raw mut begin_1);
            }
        }
        let mut has_stack_overflow = false;
        if !Rewriter::Rewrite(info, &raw mut has_stack_overflow) || !DeclarationScope::Analyze(info) {
            // Null out the literal to indicate that something failed.
            ParseInfo::set_literal(info, std::ptr::null_mut::<FunctionLiteral>());
            if has_stack_overflow {
                // Propagate stack overflow state from Rewriter to parser.
                ParserBase_Parser::set_stack_overflow(this as *mut ParserBase_Parser);
            }
        }
    }

    pub unsafe fn PrepareWrappedArguments(
        this: *mut Self,
        isolate: *mut crate::src::execution::isolate::Isolate,
        info: *mut ParseInfo,
        zone: *mut Zone,
    ) -> *mut ZoneList<*const AstRawString> {
        let arguments =
            DirectHandle::<FixedArray>::internal_new_T_674_f08ef((*this).maybe_wrapped_arguments_.ToHandleChecked());
        let arguments_length = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            arguments.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        ));
        let _cmp = CmpLEImpl_u32_u32(arguments_length, (Code::kMaxArguments - kJSArgcReceiverSlots) as u32);
        rt::check!(
            _cmp,
            V8_Fatal,
            c"arguments_length <= static_cast<uint32_t>(Code::kMaxArguments - kJSArgcReceiverSlots)"
        );
        let arguments_for_wrapped_function = Zone::internal_New_T_102_41a51::<ZoneList<*const AstRawString>>(
            zone,
            ZoneList::<*const AstRawString>::new_i32(arguments_length as i32, zone),
        );
        for i in 0..arguments_length {
            let argument_string = AstValueFactory::GetString(
                ParserBase_Parser::ast_value_factory(this as *const ParserBase_Parser),
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                    TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                        arguments.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                &rt::scoped(SharedStringAccessGuardIfNeeded::new_Isolate_ptr(isolate)).0,
            );
            ZoneList::<*const AstRawString>::internal_Add_T_Zone_ptr_6ae47(
                arguments_for_wrapped_function,
                argument_string,
                zone,
            );
        }
        arguments_for_wrapped_function
    }

    /// Parse with the script as if the source is implicitly wrapped in a function.
    /// We manually construct the AST and scopes for a top-level function and the
    /// function wrapper.
    pub unsafe fn ParseWrapped(
        this: *mut Self,
        isolate: *mut crate::src::execution::isolate::Isolate,
        info: *mut ParseInfo,
        body: *mut ScopedList<*mut Statement, *mut rt::c_void>,
        outer_scope: *mut DeclarationScope,
        zone: *mut Zone,
    ) {
        let _mode_scope =
            rt::scoped(ScopedModification::<Parser_Mode>::new(&raw mut (*this).mode_, Self::PARSE_EAGERLY));
        // Set function and block state for the outer eval scope.
        rt::local!(function_state, ParserBase_FunctionState<Self, *mut BreakableStatement>);
        ParserBase_FunctionState::<Self, *mut BreakableStatement>::ctor(
            function_state,
            &raw mut (*this).base.function_state_,
            &raw mut (*this).base.scope_,
            outer_scope,
        );
        let _function_state = rt::guard(function_state);
        let function_name: *const AstRawString = std::ptr::null::<AstRawString>();
        let location = Scanner_Location::new_i32(0, 0);
        let arguments_for_wrapped_function = Self::PrepareWrappedArguments(this, isolate, info, zone);
        let function_literal = Self::ParseFunctionLiteral(
            this,
            function_name,
            location,
            kSkipFunctionNameCheck,
            function_kind::kNormalFunction,
            kNoSourcePosition,
            function_syntax_kind::kWrapped,
            language_mode::kSloppy,
            arguments_for_wrapped_function,
        );
        let return_statement = &raw mut (*AstNodeFactory::NewReturnStatement(
            ParserBase_Parser::factory(this as *mut ParserBase_Parser),
            function_literal as *mut Expression,
            kNoSourcePosition,
            ReturnStatement::kFunctionLiteralReturnPosition,
        ))
        .base
        .base;
        ScopedList::<*mut Statement, *mut rt::c_void>::Add(body, return_statement);
    }

    pub unsafe fn ParseREPLProgram(
        this: *mut Self,
        info: *mut ParseInfo,
        body: *mut ScopedList<*mut Statement, *mut rt::c_void>,
        scope: *mut DeclarationScope,
    ) {
        // REPL scripts are handled nearly the same way as the body of an async
        // function. The difference is the value used to resolve the async
        // promise.
        // For a REPL script this is the completion value of the
        // script instead of the expression of some "return" statement. The
        // completion value of the script is obtained by manually invoking
        // the {Rewriter} which will return a VariableProxy referencing the
        // result.
        Scope::SetLanguageMode(
            ParserBase_Parser::scope(this as *const ParserBase_Parser),
            ParseInfo::language_mode(info),
        );
        Self::PrepareGeneratorVariables(this);
        let block: *mut Block = {
            let mut statements = ScopedList::<*mut Statement, *mut rt::c_void>::new(ParserBase_Parser::pointer_buffer(
                this as *mut ParserBase_Parser,
            ));
            let _statements = rt::guard(&raw mut statements);
            ParserBase_Parser::ParseStatementList_ScopedList_Statement_ptr_void_ptr_ptr(
                this as *mut ParserBase_Parser,
                &raw mut statements,
                Token::kEos,
            );
            AstNodeFactory::NewBlock_bool_ScopedList_Statement_ptr_void_ptr_ref(
                ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                true,
                &raw const statements,
            )
        };
        if ParserBase_Parser::has_error(this as *const ParserBase_Parser) {
            return;
        }
        let mut has_stack_overflow = false;
        let mut maybe_result =
            Rewriter::RewriteBody(info, scope as *mut Scope, Block::statements(block), &raw mut has_stack_overflow);
        if !maybe_result.__Cr_to_bool_const_b2e93() {
            if has_stack_overflow {
                // Propagate stack overflow state from Rewriter to parser.
                ParserBase_Parser::set_stack_overflow(this as *mut ParserBase_Parser);
            }
            return;
        }
        let result_value: *mut Expression =
            if !(*__Cr_optional_15d95::<*mut VariableProxy>::__Cr_op_deref_67575(&raw mut maybe_result)).is_null() {
                *__Cr_optional_15d95::<*mut VariableProxy>::__Cr_op_deref_67575(&raw mut maybe_result)
                    as *mut Expression
            } else {
                AstNodeFactory::NewUndefinedLiteral(
                    ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                    kNoSourcePosition,
                ) as *mut Expression
            };
        let wrapped_result_value = Self::WrapREPLResult(this, result_value);
        ZoneList::<*mut Statement>::internal_Add_T_Zone_ptr_6ae47(
            Block::statements(block),
            &raw mut (*AstNodeFactory::NewAsyncReturnStatement(
                ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                wrapped_result_value,
                kNoSourcePosition,
                ReturnStatement::kFunctionLiteralReturnPosition,
            ))
            .base
            .base,
            ParserBase_Parser::zone(this as *const ParserBase_Parser),
        );
        ScopedList::<*mut Statement, *mut rt::c_void>::Add(body, &raw mut (*block).base.base);
    }

    pub unsafe fn WrapREPLResult(this: *mut Self, value: *mut Expression) -> *mut Expression {
        // REPL scripts additionally wrap the ".result" variable in an
        // object literal:
        //
        //     return %_AsyncFunctionResolve(
        //               .generator_object, {__proto__: null, .repl_result: .result});
        //
        // Should ".result" be a resolved promise itself, the async return
        // would chain the promises and return the resolve value instead of
        // the promise.

        let property_name = AstNodeFactory::NewStringLiteral(
            ParserBase_Parser::factory(this as *mut ParserBase_Parser),
            AstValueFactory::dot_repl_result_string(ParserBase_Parser::ast_value_factory(
                this as *const ParserBase_Parser,
            )),
            kNoSourcePosition,
        );
        let property = AstNodeFactory::NewObjectLiteralProperty(
            ParserBase_Parser::factory(this as *mut ParserBase_Parser),
            property_name as *mut Expression,
            value,
            true,
        );
        let proto_name = AstNodeFactory::NewStringLiteral(
            ParserBase_Parser::factory(this as *mut ParserBase_Parser),
            AstValueFactory::proto_string(ParserBase_Parser::ast_value_factory(this as *const ParserBase_Parser)),
            kNoSourcePosition,
        );
        let prototype = AstNodeFactory::NewObjectLiteralProperty(
            ParserBase_Parser::factory(this as *mut ParserBase_Parser),
            proto_name as *mut Expression,
            AstNodeFactory::NewNullLiteral(
                ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                kNoSourcePosition,
            ) as *mut Expression,
            false,
        );
        let mut properties = ScopedList::<*mut ObjectLiteralProperty, *mut rt::c_void>::new(
            ParserBase_Parser::pointer_buffer(this as *mut ParserBase_Parser),
        );
        let _properties = rt::guard(&raw mut properties);
        ScopedList::<*mut ObjectLiteralProperty, *mut rt::c_void>::Add(&raw mut properties, property);
        ScopedList::<*mut ObjectLiteralProperty, *mut rt::c_void>::Add(&raw mut properties, prototype);
        &raw mut (*AstNodeFactory::NewObjectLiteral(
            ParserBase_Parser::factory(this as *mut ParserBase_Parser),
            &raw const properties,
            false as u32,
            kNoSourcePosition,
            false,
            std::ptr::null_mut::<Variable>(),
        ))
        .base
        .base
        .base
    }

    /// Sets the literal on |info| if parsing succeeded.
    pub unsafe fn ParseFunction(
        this: *mut Self,
        isolate: *mut crate::src::execution::isolate::Isolate,
        info: *mut ParseInfo,
        shared_info: DirectHandle<SharedFunctionInfo>,
    ) {
        // It's OK to use the Isolate & counters here, since this function is only
        // called in the main thread.
        let mut timer = ElapsedTimer::new();
        if (*v8_flags.p()).log_function_events.to_bool() {
            ElapsedTimer::Start(&raw mut timer);
        }
        let mut maybe_outer_scope_info = MaybeDirectHandle::<ScopeInfo>::new();
        if SharedFunctionInfo::HasOuterScopeInfo(shared_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            maybe_outer_scope_info = MaybeDirectHandle::<ScopeInfo>::new_T_259::<ScopeInfo>(
                internal_direct_handle_T_Isolate_ptr_140_6c2a3::<ScopeInfo>(
                    SharedFunctionInfo::GetOuterScopeInfo(
                        shared_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    ),
                    isolate,
                ),
            );
        }
        let start_position =
            SharedFunctionInfo::StartPosition(shared_info.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let end_position =
            SharedFunctionInfo::EndPosition(shared_info.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let script = DirectHandle::<Script>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                SharedFunctionInfo::script(shared_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        Self::DeserializeScopeChain_Isolate(
            this,
            isolate,
            info,
            maybe_outer_scope_info,
            scope_deserialization_mode::kIncludingVariables,
            script,
        );
        if SharedFunctionInfo::is_wrapped(shared_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            (*this).maybe_wrapped_arguments_ = MaybeHandle::<FixedArray>::new_T_39::<FixedArray>(
                internal_handle_T_Isolate_ptr_72_3c72b::<FixedArray>(
                    Script::wrapped_arguments(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    isolate,
                ),
            );
        }
        let function_literal_id = SharedFunctionInfo::function_literal_id(
            shared_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            kRelaxedLoad,
        );
        // Initialize parser state.
        ParseInfo::set_function_name(
            info,
            AstValueFactory::GetString(
                ParserBase_Parser::ast_value_factory(this as *const ParserBase_Parser),
                SharedFunctionInfo::Name(shared_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                &rt::scoped(SharedStringAccessGuardIfNeeded::new_Isolate_ptr(isolate)).0,
            ),
        );
        Scanner::Initialize(&raw mut (*this).scanner_);
        let function_kind = (*ParserBase_Parser::flags(this as *const ParserBase_Parser)).function_kind();
        let mut heritage = __Cr_optional_695cf::<
            ClassScope_HeritageParsingScope,
            __optional_move_base_HeritageParsingScope_0,
        >::__Cr_new_5e35f();
        let _heritage = rt::guard(&raw mut heritage);
        if SharedFunctionInfo::private_name_lookup_skips_outer_class(
            shared_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        ) && Scope::is_class_scope((*this).base.original_scope_)
        {
            // If the function skips the outer class and the outer scope is a class, the
            // function is in heritage position. Otherwise the function scope's skip bit
            // will be correctly inherited from the outer scope.
            __Cr_optional_695cf::<ClassScope_HeritageParsingScope, __optional_move_base_HeritageParsingScope_0>::emplace_ClassScope_ptr_0(&raw mut heritage, &mut Scope::AsClassScope((*this).base.original_scope_));
        }
        let result: *mut FunctionLiteral;
        if IsClassInitializerFunction(function_kind) {
            // Reparsing of class member initializer functions has to be handled
            // specially because they require reparsing of the whole class body,
            // function start/end positions correspond to the class literal body
            // positions.
            result = Self::ParseClassForMemberInitialization(
                this,
                function_kind,
                start_position,
                function_literal_id,
                end_position,
                ParseInfo::function_name(info),
            );
            ParseInfo::set_max_info_id(info, ParserBase_Parser::GetLastInfoId(this as *const ParserBase_Parser));
        } else {
            result = Self::DoParseFunction(
                this,
                isolate,
                info,
                start_position,
                end_position,
                function_literal_id,
                ParseInfo::function_name(info),
            );
        }
        if result.is_null() {
            return;
        }
        Scope::set_is_hoisted_in_context(
            FunctionLiteral::scope(result) as *mut Scope,
            (*ParseInfo::flags(info)).is_hoisted_in_context(),
        );
        MaybeProcessSourceRanges(info, result as *mut Expression, (*this).base.stack_limit_);
        Self::PostProcessParseResult_Isolate(this, isolate, info, result);
        if (*v8_flags.p()).log_function_events.to_bool() {
            let ms = TimeDelta::InMillisecondsF(&ElapsedTimer::Elapsed(&raw const timer));
            // We should already be internalized by now, so the debug name will be
            // available.
            let function_scope = FunctionLiteral::scope(result);
            let mut function_name =
                SharedFunctionInfo::DebugNameCStr(shared_info.op_arrow().internal_op_arrow_const_e867b().op_arrow());
            let _function_name = rt::guard(&raw mut function_name);
            if (*v8_flags.p()).log.to_bool() {
                V8FileLogger::FunctionEvent_i8_ptr(
                    crate::src::execution::isolate::Isolate::v8_file_logger(isolate),
                    c"parse-function".as_ptr(),
                    (*ParserBase_Parser::flags(this as *const ParserBase_Parser)).script_id(),
                    ms,
                    Scope::start_position(function_scope as *const Scope),
                    Scope::end_position(function_scope as *const Scope),
                    function_name.get(),
                    rt::strlen(function_name.get()),
                    true,
                );
            }
        }
    }

    pub unsafe fn DoParseFunction(
        this: *mut Self,
        isolate: *mut crate::src::execution::isolate::Isolate,
        info: *mut ParseInfo,
        start_position: i32,
        end_position: i32,
        function_literal_id: i32,
        raw_name: *const AstRawString,
    ) -> *mut FunctionLiteral {
        FuncNameInferrer::PushEnclosingName(&raw mut (*this).base.fni_, raw_name);
        ParserBase_Parser::ResetInfoId(this as *mut ParserBase_Parser, function_literal_id.wrapping_sub(1));
        let _mode_scope =
            rt::scoped(ScopedModification::<Parser_Mode>::new(&raw mut (*this).mode_, Self::PARSE_EAGERLY));
        // Place holder for the result.
        let mut result: *mut FunctionLiteral = std::ptr::null_mut::<FunctionLiteral>();
        {
            // Parse the function literal.
            let outer = (*this).base.original_scope_;
            let outer_function = Scope::GetClosureScope(outer);
            rt::local!(function_state, ParserBase_FunctionState<Self, *mut BreakableStatement>);
            ParserBase_FunctionState::<Self, *mut BreakableStatement>::ctor(
                function_state,
                &raw mut (*this).base.function_state_,
                &raw mut (*this).base.scope_,
                outer_function,
            );
            let _function_state = rt::guard(function_state);
            let _block_state =
                rt::scoped(ParserBase_BlockState::<Self>::new_Scope_ptr_ptr(&raw mut (*this).base.scope_, outer));
            let kind = (*ParserBase_Parser::flags(this as *const ParserBase_Parser)).function_kind();
            if IsArrowFunction(kind) {
                if IsAsyncFunction(kind) {
                    if !ParserBase_Parser::Check(this as *mut ParserBase_Parser, Token::kAsync) {
                        rt::check!(
                            ParserBase_Parser::stack_overflow(this as *const ParserBase_Parser),
                            V8_Fatal,
                            c"stack_overflow()"
                        );
                        return std::ptr::null_mut::<FunctionLiteral>();
                    }
                    if !(ParserBase_Parser::peek_any_identifier(this as *mut ParserBase_Parser)
                        || ParserBase_Parser::peek(this as *mut ParserBase_Parser) == Token::kLeftParen)
                    {
                        rt::check!(
                            ParserBase_Parser::stack_overflow(this as *const ParserBase_Parser),
                            V8_Fatal,
                            c"stack_overflow()"
                        );
                        return std::ptr::null_mut::<FunctionLiteral>();
                    }
                }
                let _cmp = base_CmpEQImpl_T_T_424_52daf(
                    function_literal_id,
                    ParserBase_Parser::GetNextInfoId(this as *mut ParserBase_Parser),
                );
                rt::check!(_cmp, V8_Fatal, c"function_literal_id == GetNextInfoId()");
                // TODO(adamk): We should construct this scope from the ScopeInfo.
                let scope = ParserBase_Parser::NewFunctionScope(
                    this as *const ParserBase_Parser,
                    kind,
                    std::ptr::null_mut::<Zone>(),
                );
                DeclarationScope::set_has_checked_syntax(scope, true);
                // This bit only needs to be explicitly set because we're
                // not passing the ScopeInfo to the Scope constructor.
                Self::SetLanguageMode(this, scope as *mut Scope, ParseInfo::language_mode(info));
                Scope::set_start_position(scope as *mut Scope, start_position);
                rt::local!(formals, ParserFormalParameters);
                ParserFormalParameters::ctor(formals, scope);
                {
                    rt::local!(formals_scope, ParameterDeclarationParsingScope<ParserTypes_Parser, Self>);
                    ParameterDeclarationParsingScope::<ParserTypes_Parser, Self>::ctor(formals_scope, this);
                    let _formals_scope = rt::guard(formals_scope);
                    // Parsing patterns as variable reference expression creates
                    // NewUnresolved references in current scope. Enter arrow function
                    // scope for formal parameter parsing.
                    rt::local!(inner_function_state, ParserBase_FunctionState<Self, *mut BreakableStatement>);
                    ParserBase_FunctionState::<Self, *mut BreakableStatement>::ctor(
                        inner_function_state,
                        &raw mut (*this).base.function_state_,
                        &raw mut (*this).base.scope_,
                        scope,
                    );
                    let _inner_function_state = rt::guard(inner_function_state);
                    if ParserBase_Parser::Check(this as *mut ParserBase_Parser, Token::kLeftParen) {
                        // '(' StrictFormalParameters ')'
                        ParserBase_Parser::ParseFormalParameterList(this as *mut ParserBase_Parser, formals);
                        ParserBase_Parser::internal_Expect_Value_7bf6b(
                            this as *mut ParserBase_Parser,
                            Token::kRightParen,
                        );
                    } else {
                        // BindingIdentifier
                        let _parameter_parsing_scope =
                            rt::scoped(ParserBase_ParameterParsingScope::<Self, ParserFormalParameters>::new(
                                ParserBase_Parser::impl_(this as *mut ParserBase_Parser),
                                formals,
                            ));
                        ParserBase_Parser::ParseFormalParameter(this as *mut ParserBase_Parser, formals);
                        Self::DeclareFormalParameters(this, formals);
                    }
                    (*formals).duplicate_loc =
                        *ParameterDeclarationParsingScope::<ParserTypes_Parser, Self>::duplicate_location(
                            formals_scope,
                        );
                }
                // It doesn't really matter what value we pass here for
                // could_be_immediately_invoked since we already introduced an eager
                // compilation scope above.
                let could_be_immediately_invoked = false;
                let expression = ParserBase_Parser::ParseArrowFunctionLiteral(
                    this as *mut ParserBase_Parser,
                    formals,
                    function_literal_id,
                    could_be_immediately_invoked,
                );
                // Scanning must end at the same position that was recorded
                // previously. If not, parsing has been interrupted due to a stack
                // overflow, at which point the partially parsed arrow function
                // concise body happens to be a valid expression. This is a problem
                // only for arrow functions with single expression bodies, since there
                // is no end token such as "}" for normal functions.
                if (*Scanner::location(ParserBase_Parser::scanner(this as *const ParserBase_Parser))).end_pos
                    == end_position
                {
                    // The pre-parser saw an arrow function here, so the full parser
                    // must produce a FunctionLiteral.
                    result = AstNode::AsFunctionLiteral(expression as *mut AstNode);
                }
            } else if IsDefaultConstructor(kind) {
                result = Self::DefaultConstructor(this, raw_name, IsDerivedConstructor(kind), start_position);
            } else {
                let arguments_for_wrapped_function: *mut ZoneList<*const AstRawString> =
                    if ParseInfo::is_wrapped_as_function(info) {
                        Self::PrepareWrappedArguments(
                            this,
                            isolate,
                            info,
                            ParserBase_Parser::zone(this as *const ParserBase_Parser),
                        )
                    } else {
                        std::ptr::null_mut::<ZoneList<*const AstRawString>>()
                    };
                result = Self::ParseFunctionLiteral(
                    this,
                    raw_name,
                    Scanner_Location::invalid(),
                    kSkipFunctionNameCheck,
                    kind,
                    kNoSourcePosition,
                    (*ParserBase_Parser::flags(this as *const ParserBase_Parser)).function_syntax_kind(),
                    ParseInfo::language_mode(info),
                    arguments_for_wrapped_function,
                );
            }
            if ParserBase_Parser::has_error(this as *const ParserBase_Parser) {
                return std::ptr::null_mut::<FunctionLiteral>();
            }
            if (*ParserBase_Parser::flags(this as *const ParserBase_Parser)).private_name_lookup_skips_outer_class() {
                DeclarationScope::RecordNeedsPrivateNameContextChainRecalc(FunctionLiteral::scope(result));
            }
            FunctionLiteral::set_requires_instance_members_initializer(
                result,
                (*ParserBase_Parser::flags(this as *const ParserBase_Parser)).requires_instance_members_initializer(),
            );
            FunctionLiteral::set_class_scope_has_private_brand(
                result,
                (*ParserBase_Parser::flags(this as *const ParserBase_Parser)).class_scope_has_private_brand(),
            );
            FunctionLiteral::set_has_static_private_methods_or_accessors(
                result,
                (*ParserBase_Parser::flags(this as *const ParserBase_Parser)).has_static_private_methods_or_accessors(),
            );
        }
        ParseInfo::set_max_info_id(info, ParserBase_Parser::GetLastInfoId(this as *const ParserBase_Parser));
        result
    }

    pub unsafe fn ParseClassForMemberInitialization(
        this: *mut Self,
        initializer_kind: FunctionKind,
        initializer_pos: i32,
        initializer_id: i32,
        initializer_end_pos: i32,
        class_name: *const AstRawString,
    ) -> *mut FunctionLiteral {
        // When the function is a class members initializer function, we record the
        // source range of the entire class body as its positions in its SFI, so at
        // this point the scanner should be rewound to the position of the class
        // token.
        // Insert a FunctionState with the closest outer Declaration scope.
        // The immediate enclosing function scope may have been elided from the
        // ScopeInfo chain if it did not allocate a context. Since class bodies are
        // always strict mode, 'yield' is never a valid identifier in computed
        // property names, so we can unconditionally enable generator mode; whether
        // 'await' is a keyword is recorded on the initializer SharedFunctionInfo.
        let nearest_decl_scope = Scope::GetDeclarationScope((*this).base.original_scope_);
        let enclosing_kind: FunctionKind =
            if (*ParserBase_Parser::flags(this as *const ParserBase_Parser)).class_initializer_allows_await() {
                function_kind::kAsyncGeneratorFunction
            } else {
                function_kind::kGeneratorFunction
            };
        rt::local!(function_state, ParserBase_FunctionState<Self, *mut BreakableStatement>);
        ParserBase_FunctionState::<Self, *mut BreakableStatement>::ctor_FunctionKind(
            function_state,
            &raw mut (*this).base.function_state_,
            &raw mut (*this).base.scope_,
            nearest_decl_scope,
            enclosing_kind,
        );
        let _function_state = rt::guard(function_state);
        // We preparse the class members that are not fields with initializers
        // in order to collect the function literal ids.
        let _mode_scope = rt::scoped(ScopedModification::<Parser_Mode>::new(
            &raw mut (*this).mode_,
            if (*this).allow_lazy_ { Self::PARSE_LAZILY } else { Self::PARSE_EAGERLY },
        ));
        rt::local!(no_expression_scope, ExpressionParsingScope<ParserTypes_Parser, Self>);
        ExpressionParsingScope::<ParserTypes_Parser, Self>::ctor(
            no_expression_scope,
            ParserBase_Parser::impl_(this as *mut ParserBase_Parser),
            kExpression,
        );
        let _no_expression_scope = rt::guard(no_expression_scope);
        // Reparse the whole class body to build member initializer functions.
        let initializer: *mut FunctionLiteral = {
            let is_anonymous = Self::IsEmptyIdentifier(this, class_name);
            let _block_state = rt::scoped(ParserBase_BlockState::<Self>::new_Scope_ptr_ptr(
                &raw mut (*this).base.scope_,
                (*this).base.original_scope_,
            ));
            ParserBase_Parser::internal_RaiseLanguageMode_LanguageMode_96333(
                this as *mut ParserBase_Parser,
                language_mode::kStrict,
            );
            let _object_literal_scope_state = rt::scoped(ParserBase_BlockState::<Self>::new_Scope_ptr_ptr(
                &raw mut (*this).base.object_literal_scope_,
                std::ptr::null_mut::<Scope>(),
            ));
            let mut class_info = ParserBase_Parser_ClassInfo::new(this as *mut ParserBase_Parser);
            class_info.set_is_anonymous(is_anonymous);
            // Create an arbitrary non-Null expression to indicate that the class
            // extends something. Doing so unconditionally is fine because:
            //  - the fact whether the class extends something affects parsing of
            //    'super' expressions which cause parse-time SyntaxError if the class
            //    is not a derived one. However, all such errors must have been
            //    reported during initial parse of the class declaration.
            //  - "extends" clause affects class constructor's FunctionKind, but here
            //    we are interested only in the member initializer functions and thus
            //    we can ignore the constructor function details.
            //
            // Given all the above we can simplify things and for the purpose of class
            // member initializers reparsing don't bother propagating the existence of
            // the "extends" clause through scope serialization/deserialization.
            class_info.extends = AstNodeFactory::NewNullLiteral(
                ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                kNoSourcePosition,
            ) as *mut Expression;
            // Note that we don't recheck class_name for strict-reserved words or eval
            // because all such checks have already been done during initial paring and
            // respective SyntaxErrors must have been thrown if necessary.

            // Class initializers don't care about position of the class token.
            let class_token_pos = kNoSourcePosition;
            // Class members for instance and static fields can be intertwined. For
            // example, in `class { a; static {}; b; static {} }` (where `a` and `b` are
            // instance fields, and `static {}` are static initialization blocks), the
            // initial parse might assign function literal IDs as follows:
            //   - Instance members initializer (for `a` and `b`): ID 1
            //   - Static members initializer (for `static {}` blocks): ID 2
            //
            // When we reparse a specific initializer (e.g., the static members
            // initializer, ID 2), we must ensure that the scope for the "other" kind of
            // initializer (e.g., the instance members initializer, ID 1) is
            // pre-allocated if it lexically precedes the current one.
            //
            // If the instance scope (ID 1) is not pre-allocated:
            // 1. The parser processes the first `static {}` block. It allocates the
            //    static scope with the correct ID (ID 2), as that is the next available
            //    ID after skipping.
            // 2. The parser continues and encounters `b`. Since no instance scope
            //    exists yet, it lazily allocates one.
            // 3. This new instance scope takes the *next* available ID, which is ID 3.
            //    However, ID 3 might not exist (overrunning the range) or might belong
            //    to a subsequent function, causing a shift/mismatch.
            //
            // Pre-allocating the preceding scope (ID 1) ensures it exists before the
            // parser encounters `b`, preventing the incorrect allocation of a new ID.

            if initializer_kind == function_kind::kClassMembersInitializerFunctionPrecededByStatic {
                ParserBase_Parser_ClassInfo::EnsureStaticElementsScope::<
                    FuncNameInferrer,
                    AstNodeFactory,
                    ParserTypes_Parser,
                    ParserFormalParameters,
                    *mut BreakableStatement,
                >(&raw mut class_info, this as *mut ParserBase_Parser, kNoSourcePosition, -1);
            } else if initializer_kind == function_kind::kClassStaticInitializerFunctionPrecededByMember {
                ParserBase_Parser_ClassInfo::EnsureInstanceMembersScope::<
                    FuncNameInferrer,
                    AstNodeFactory,
                    ParserTypes_Parser,
                    ParserFormalParameters,
                    *mut BreakableStatement,
                >(&raw mut class_info, this as *mut ParserBase_Parser, kNoSourcePosition, -1);
            }
            ParserBase_Parser::ResetInfoId(this as *mut ParserBase_Parser, initializer_id.wrapping_sub(1));
            ParserBase_Parser::ParseClassLiteralBody(
                this as *mut ParserBase_Parser,
                &raw mut class_info,
                class_name,
                class_token_pos,
                Token::kEos,
            );
            if IsClassInstanceInitializerFunction(initializer_kind) {
                Self::CreateInstanceMembersInitializer(this, class_name, &raw mut class_info)
            } else {
                Self::CreateStaticElementsInitializer(this, class_name, &raw mut class_info)
            }
        };
        if ParserBase_Parser::has_error(this as *const ParserBase_Parser) {
            return std::ptr::null_mut::<FunctionLiteral>();
        }
        if (*ParserBase_Parser::flags(this as *const ParserBase_Parser)).private_name_lookup_skips_outer_class() {
            DeclarationScope::RecordNeedsPrivateNameContextChainRecalc(FunctionLiteral::scope(initializer));
        }
        ExpressionParsingScope::<ParserTypes_Parser, Self>::internal_ValidateExpression_35b13(no_expression_scope);
        initializer
    }

    pub unsafe fn ParseModuleItem(this: *mut Self) -> *mut Statement {
        // https://tc39.es/ecma262/#prod-ModuleItem
        // ModuleItem :
        //    ImportDeclaration
        //    ExportDeclaration
        //    StatementListItem

        let next = ParserBase_Parser::peek(this as *mut ParserBase_Parser);
        if next == Token::kExport {
            return Self::ParseExportDeclaration(this);
        }
        if next == Token::kImport {
            // We must be careful not to parse a dynamic import expression as an import
            // declaration. Same for import.meta expressions.
            let peek_ahead = ParserBase_Parser::PeekAhead(this as *mut ParserBase_Parser);
            if peek_ahead != Token::kLeftParen && peek_ahead != Token::kPeriod {
                Self::ParseImportDeclaration(this);
                return AstNodeFactory::EmptyStatement(ParserBase_Parser::factory(this as *mut ParserBase_Parser))
                    as *mut Statement;
            }
        }
        ParserBase_Parser::internal_ParseStatementListItem_46090(this as *mut ParserBase_Parser)
    }

    pub unsafe fn ParseModuleItemList(this: *mut Self, body: *mut ScopedList<*mut Statement, *mut rt::c_void>) {
        // https://tc39.es/ecma262/#prod-Module
        // Module :
        //    ModuleBody?
        //
        // https://tc39.es/ecma262/#prod-ModuleItemList
        // ModuleBody :
        //    ModuleItem*

        while ParserBase_Parser::peek(this as *mut ParserBase_Parser) != Token::kEos {
            let stat = Self::ParseModuleItem(this);
            if stat.is_null() {
                return;
            }
            if (*stat).base.IsEmptyStatement() {
                continue;
            }
            ScopedList::<*mut Statement, *mut rt::c_void>::Add(body, stat);
        }
    }

    pub unsafe fn ParseModuleSpecifier(this: *mut Self) -> *const AstRawString {
        // ModuleSpecifier :
        //    StringLiteral

        ParserBase_Parser::internal_Expect_Value_7bf6b(this as *mut ParserBase_Parser, Token::kString);
        Self::GetSymbol(this)
    }

    pub unsafe fn ParseExportClause(
        ret: *mut SmallZoneVector_ExportClauseData_8,
        this: *mut Self,
        reserved_loc: *mut Scanner_Location,
        string_literal_local_name_loc: *mut Scanner_Location,
    ) {
        // ExportClause :
        //   '{' '}'
        //   '{' ExportsList '}'
        //   '{' ExportsList ',' '}'
        //
        // ExportsList :
        //   ExportSpecifier
        //   ExportsList ',' ExportSpecifier
        //
        // ExportSpecifier :
        //   IdentifierName
        //   IdentifierName 'as' IdentifierName
        //   IdentifierName 'as' ModuleExportName
        //   ModuleExportName
        //   ModuleExportName 'as' ModuleExportName
        //
        // ModuleExportName :
        //   StringLiteral
        SmallZoneVector_ExportClauseData_8::ctor::<{ base_kInlineSize_ff5f3 }>(
            ret,
            ParserBase_Parser::zone(this as *const ParserBase_Parser),
        );
        ParserBase_Parser::internal_Expect_Value_7bf6b(this as *mut ParserBase_Parser, Token::kLeftBrace);
        let mut name_tok: Token_Value = 0;
        while {
            name_tok = ParserBase_Parser::peek(this as *mut ParserBase_Parser);
            name_tok
        } != Token::kRightBrace
        {
            let local_name = Self::ParseExportSpecifierName(this);
            if !(*string_literal_local_name_loc).IsValid() && name_tok == Token::kString {
                // Keep track of the first string literal local name exported for error
                // reporting. These must be followed by a 'from' clause.
                *string_literal_local_name_loc =
                    *Scanner::location(ParserBase_Parser::scanner(this as *const ParserBase_Parser));
            } else if !(*reserved_loc).IsValid()
                && !Token::IsValidIdentifier(
                    name_tok,
                    language_mode::kStrict,
                    false,
                    (*ParserBase_Parser::flags(this as *const ParserBase_Parser)).is_module(),
                )
            {
                // Keep track of the first reserved word encountered in case our
                // caller needs to report an error.
                *reserved_loc = *Scanner::location(ParserBase_Parser::scanner(this as *const ParserBase_Parser));
            }
            let mut location = *Scanner::location(ParserBase_Parser::scanner(this as *const ParserBase_Parser));
            let export_name: *const AstRawString;
            if ParserBase_Parser::CheckContextualKeyword(
                this as *mut ParserBase_Parser,
                AstValueFactory::as_string(ParserBase_Parser::ast_value_factory(this as *const ParserBase_Parser)),
            ) {
                export_name = Self::ParseExportSpecifierName(this);
                // Set the location to the whole "a as b" string, so that it makes sense
                // both for errors due to "a" and for errors due to "b".
                location.end_pos =
                    (*Scanner::location(ParserBase_Parser::scanner(this as *const ParserBase_Parser))).end_pos;
            } else {
                export_name = local_name;
            }
            SmallVector_ExportClauseData_d8f1::push_back(
                ret as *mut SmallVector_ExportClauseData_d8f1,
                Parser_ExportClauseData { export_name, local_name, location },
            );
            if ParserBase_Parser::peek(this as *mut ParserBase_Parser) == Token::kRightBrace {
                break;
            }
            if !ParserBase_Parser::Check(this as *mut ParserBase_Parser, Token::kComma) {
                ParserBase_Parser::internal_ReportUnexpectedToken_Value_e5b43(
                    this as *mut ParserBase_Parser,
                    ParserBase_Parser::Next(this as *mut ParserBase_Parser),
                );
                break;
            }
        }
        ParserBase_Parser::internal_Expect_Value_7bf6b(this as *mut ParserBase_Parser, Token::kRightBrace);
    }

    pub unsafe fn ParseExportSpecifierName(this: *mut Self) -> *const AstRawString {
        let next = ParserBase_Parser::Next(this as *mut ParserBase_Parser);
        // IdentifierName
        if Token::IsPropertyName(next) {
            return Self::GetSymbol(this);
        }
        // ModuleExportName
        if next == Token::kString {
            let export_name = Self::GetSymbol(this);
            if AstRawString::is_one_byte(export_name) {
                return export_name;
            }
            if !Utf16::HasUnpairedSurrogate(
                AstRawString::raw_data(export_name) as *const u16,
                AstRawString::length(export_name) as usize,
            ) {
                return export_name;
            }
            ParserBase_Parser::internal_ReportMessage_MessageTemplate_1241_bfab2(
                this as *mut ParserBase_Parser,
                message_template::kInvalidModuleExportName,
            );
            return Self::EmptyIdentifierString(this);
        }
        ParserBase_Parser::internal_ReportUnexpectedToken_Value_e5b43(this as *mut ParserBase_Parser, next);
        Self::EmptyIdentifierString(this)
    }

    pub unsafe fn ParseNamedImports(this: *mut Self, pos: i32) -> *mut ZoneList<*const Parser_NamedImport> {
        // NamedImports :
        //   '{' '}'
        //   '{' ImportsList '}'
        //   '{' ImportsList ',' '}'
        //
        // ImportsList :
        //   ImportSpecifier
        //   ImportsList ',' ImportSpecifier
        //
        // ImportSpecifier :
        //   BindingIdentifier
        //   IdentifierName 'as' BindingIdentifier
        //   ModuleExportName 'as' BindingIdentifier

        ParserBase_Parser::internal_Expect_Value_7bf6b(this as *mut ParserBase_Parser, Token::kLeftBrace);
        let result = Zone::internal_New_T_102_41a51::<ZoneList<*const Parser_NamedImport>>(
            ParserBase_Parser::zone(this as *const ParserBase_Parser),
            ZoneList::<*const Parser_NamedImport>::new_i32(
                1,
                ParserBase_Parser::zone(this as *const ParserBase_Parser),
            ),
        );
        while ParserBase_Parser::peek(this as *mut ParserBase_Parser) != Token::kRightBrace {
            let import_name = Self::ParseExportSpecifierName(this);
            let mut local_name = import_name;
            let location = *Scanner::location(ParserBase_Parser::scanner(this as *const ParserBase_Parser));
            // In the presence of 'as', the left-side of the 'as' can
            // be any IdentifierName. But without 'as', it must be a valid
            // BindingIdentifier.
            if ParserBase_Parser::CheckContextualKeyword(
                this as *mut ParserBase_Parser,
                AstValueFactory::as_string(ParserBase_Parser::ast_value_factory(this as *const ParserBase_Parser)),
            ) {
                local_name = ParserBase_Parser::internal_ParsePropertyName_d3c38(this as *mut ParserBase_Parser);
            }
            if !Token::IsValidIdentifier(
                Scanner::current_token(ParserBase_Parser::scanner(this as *const ParserBase_Parser)),
                language_mode::kStrict,
                false,
                (*ParserBase_Parser::flags(this as *const ParserBase_Parser)).is_module(),
            ) {
                ParserBase_Parser::internal_ReportMessage_MessageTemplate_1241_bfab2(
                    this as *mut ParserBase_Parser,
                    message_template::kUnexpectedReserved,
                );
                return std::ptr::null_mut::<ZoneList<*const Parser_NamedImport>>();
            } else if Self::IsEvalOrArguments(this, local_name) {
                ParserBase_Parser::internal_ReportMessage_MessageTemplate_1241_bfab2(
                    this as *mut ParserBase_Parser,
                    message_template::kStrictEvalArguments,
                );
                return std::ptr::null_mut::<ZoneList<*const Parser_NamedImport>>();
            }
            Self::DeclareUnboundVariable(
                this,
                local_name,
                variable_mode::kConst,
                kNeedsInitialization,
                ParserBase_Parser::position(this as *const ParserBase_Parser),
            );
            let import = Zone::internal_New_T_102_41a51::<Parser_NamedImport>(
                ParserBase_Parser::zone(this as *const ParserBase_Parser),
                Parser_NamedImport::new(import_name, local_name, location),
            );
            ZoneList::<*const Parser_NamedImport>::internal_Add_T_Zone_ptr_6ae47(
                result,
                import,
                ParserBase_Parser::zone(this as *const ParserBase_Parser),
            );
            if ParserBase_Parser::peek(this as *mut ParserBase_Parser) == Token::kRightBrace {
                break;
            }
            ParserBase_Parser::internal_Expect_Value_7bf6b(this as *mut ParserBase_Parser, Token::kComma);
        }
        ParserBase_Parser::internal_Expect_Value_7bf6b(this as *mut ParserBase_Parser, Token::kRightBrace);
        result
    }

    pub unsafe fn ParseImportWithOrAssertClause(this: *mut Self) -> *mut ImportAttributes {
        // WithClause :
        //    with '{' '}'
        //    with '{' WithEntries ','? '}'

        // WithEntries :
        //    LiteralPropertyName
        //    LiteralPropertyName ':' StringLiteral , WithEntries

        let import_attributes = Zone::New_ImportAttributes(
            ParserBase_Parser::zone(this as *const ParserBase_Parser),
            ParserBase_Parser::zone(this as *const ParserBase_Parser),
        );
        if (*v8_flags.p()).harmony_import_attributes.to_bool()
            && ParserBase_Parser::Check(this as *mut ParserBase_Parser, Token::kWith)
        {
            // 'with' keyword consumed
        } else {
            return import_attributes;
        }
        ParserBase_Parser::internal_Expect_Value_7bf6b(this as *mut ParserBase_Parser, Token::kLeftBrace);
        while ParserBase_Parser::peek(this as *mut ParserBase_Parser) != Token::kRightBrace {
            let attribute_key: *const AstRawString =
                if ParserBase_Parser::Check(this as *mut ParserBase_Parser, Token::kString) {
                    Self::GetSymbol(this)
                } else {
                    ParserBase_Parser::internal_ParsePropertyName_d3c38(this as *mut ParserBase_Parser)
                };
            let mut location = *Scanner::location(ParserBase_Parser::scanner(this as *const ParserBase_Parser));
            ParserBase_Parser::internal_Expect_Value_7bf6b(this as *mut ParserBase_Parser, Token::kColon);
            ParserBase_Parser::internal_Expect_Value_7bf6b(this as *mut ParserBase_Parser, Token::kString);
            let attribute_value = Self::GetSymbol(this);
            // Set the location to the whole "key: 'value'"" string, so that it makes
            // sense both for errors due to the key and errors due to the value.
            location.end_pos =
                (*Scanner::location(ParserBase_Parser::scanner(this as *const ParserBase_Parser))).end_pos;
            let result = map_ff67::insert_9560(
                import_attributes as *mut map_ff67,
                &mut __Cr_make_pair_T_T_525_9be21::<*const AstRawString, pair<*const AstRawString, Scanner_Location>>(
                    attribute_key,
                    __Cr_make_pair_T_T_525_9be21::<*const AstRawString, Scanner_Location>(attribute_value, location),
                ),
            );
            if !result.second {
                // It is a syntax error if two WithEntries have the same key.
                ParserBase_Parser::internal_ReportMessageAt_const_AstRawString_ptr_Location_MessageTemplate_AstRawString_ptr_ref_1_ec334(this as *mut ParserBase_Parser, location, message_template::kImportAttributesDuplicateKey, attribute_key);
                break;
            }
            if ParserBase_Parser::peek(this as *mut ParserBase_Parser) == Token::kRightBrace {
                break;
            }
            if !ParserBase_Parser::Check(this as *mut ParserBase_Parser, Token::kComma) {
                ParserBase_Parser::internal_ReportUnexpectedToken_Value_e5b43(
                    this as *mut ParserBase_Parser,
                    ParserBase_Parser::Next(this as *mut ParserBase_Parser),
                );
                break;
            }
        }
        ParserBase_Parser::internal_Expect_Value_7bf6b(this as *mut ParserBase_Parser, Token::kRightBrace);
        import_attributes
    }

    pub unsafe fn ParseImportDeclaration(this: *mut Self) {
        // ImportDeclaration :
        //   'import' ImportClause 'from' ModuleSpecifier ';'
        //   'import' ModuleSpecifier ';'
        //   'import' ImportClause 'from' ModuleSpecifier [no LineTerminator here]
        //       AssertClause ';'
        //   'import' ModuleSpecifier [no LineTerminator here] AssertClause';'
        //   'import' 'source' ImportedBinding 'from' ModuleSpecifier ';'
        //   'import' 'defer'  NameSpaceImport FromClause WithClause_opt ';'
        //
        // ImportClause :
        //   ImportedDefaultBinding
        //   NameSpaceImport
        //   NamedImports
        //   ImportedDefaultBinding ',' NameSpaceImport
        //   ImportedDefaultBinding ',' NamedImports
        //
        // NameSpaceImport :
        //   '*' 'as' ImportedBinding

        let pos = ParserBase_Parser::peek_position(this as *const ParserBase_Parser);
        ParserBase_Parser::internal_Expect_Value_7bf6b(this as *mut ParserBase_Parser, Token::kImport);
        let tok = ParserBase_Parser::peek(this as *mut ParserBase_Parser);
        // 'import' ModuleSpecifier ';'
        if tok == Token::kString {
            let specifier_loc = *Scanner::peek_location(ParserBase_Parser::scanner(this as *const ParserBase_Parser));
            let module_specifier = Self::ParseModuleSpecifier(this);
            let import_attributes = Self::ParseImportWithOrAssertClause(this) as *const ImportAttributes;
            ParserBase_Parser::internal_ExpectSemicolon_5b45a(this as *mut ParserBase_Parser);
            SourceTextModuleDescriptor::AddEmptyImport(
                ParserBase_Parser::module(this as *const ParserBase_Parser),
                module_specifier,
                import_attributes,
                specifier_loc,
                ParserBase_Parser::zone(this as *const ParserBase_Parser),
            );
            return;
        }
        // Parse ImportedDefaultBinding or 'source' ImportedBinding if present.
        let mut import_default_binding: *const AstRawString = std::ptr::null::<AstRawString>();
        let mut import_default_binding_loc = Scanner_Location::new();
        let mut import_phase = module_import_phase::kEvaluation;
        if tok != Token::kMul && tok != Token::kLeftBrace {
            if (*v8_flags.p()).js_source_phase_imports.to_bool()
                && ParserBase_Parser::PeekContextualKeyword(
                    this as *mut ParserBase_Parser,
                    AstValueFactory::source_string(ParserBase_Parser::ast_value_factory(
                        this as *const ParserBase_Parser,
                    )),
                )
                && Token::IsAnyIdentifier(ParserBase_Parser::PeekAhead(this as *mut ParserBase_Parser))
                && ParserBase_Parser::PeekAheadAhead(this as *mut ParserBase_Parser) == Token::kIdentifier
            {
                ParserBase_Parser::Consume(this as *mut ParserBase_Parser, Token::kIdentifier);
                import_phase = module_import_phase::kSource;
            } else if (*v8_flags.p()).js_defer_import_eval.to_bool()
                && ParserBase_Parser::PeekContextualKeyword(
                    this as *mut ParserBase_Parser,
                    AstValueFactory::defer_string(ParserBase_Parser::ast_value_factory(
                        this as *const ParserBase_Parser,
                    )),
                )
                && ParserBase_Parser::PeekAhead(this as *mut ParserBase_Parser) == Token::kMul
                && ParserBase_Parser::PeekAheadAhead(this as *mut ParserBase_Parser) == Token::kIdentifier
            {
                ParserBase_Parser::Consume(this as *mut ParserBase_Parser, Token::kIdentifier);
                import_phase = module_import_phase::kDefer;
            }
            // 'import defer' is only allowed with namespaced import
            if import_phase != module_import_phase::kDefer {
                import_default_binding =
                    ParserBase_Parser::internal_ParseNonRestrictedIdentifier_a049b(this as *mut ParserBase_Parser);
                import_default_binding_loc =
                    *Scanner::location(ParserBase_Parser::scanner(this as *const ParserBase_Parser));
                Self::DeclareUnboundVariable(
                    this,
                    import_default_binding,
                    variable_mode::kConst,
                    kNeedsInitialization,
                    pos,
                );
            }
        }
        // Parse NameSpaceImport or NamedImports if present.
        let mut module_namespace_binding: *const AstRawString = std::ptr::null::<AstRawString>();
        let mut module_namespace_binding_loc = Scanner_Location::new();
        let mut named_imports: *const ZoneList<*const Parser_NamedImport> =
            std::ptr::null::<ZoneList<*const Parser_NamedImport>>();
        if import_phase != module_import_phase::kSource
            && (import_default_binding.is_null()
                || ParserBase_Parser::Check(this as *mut ParserBase_Parser, Token::kComma))
        {
            match ParserBase_Parser::peek(this as *mut ParserBase_Parser) {
                Token::kMul => {
                    ParserBase_Parser::Consume(this as *mut ParserBase_Parser, Token::kMul);
                    ParserBase_Parser::internal_ExpectContextualKeyword_AstRawString_ptr_i8_ptr_i32_1edcb(
                        this as *mut ParserBase_Parser,
                        AstValueFactory::as_string(ParserBase_Parser::ast_value_factory(
                            this as *const ParserBase_Parser,
                        )),
                        std::ptr::null::<i8>(),
                        -1,
                    );
                    module_namespace_binding =
                        ParserBase_Parser::internal_ParseNonRestrictedIdentifier_a049b(this as *mut ParserBase_Parser);
                    module_namespace_binding_loc =
                        *Scanner::location(ParserBase_Parser::scanner(this as *const ParserBase_Parser));
                    Self::DeclareUnboundVariable(
                        this,
                        module_namespace_binding,
                        variable_mode::kConst,
                        kCreatedInitialized,
                        pos,
                    );
                }
                Token::kLeftBrace => {
                    if import_phase == module_import_phase::kDefer {
                        ParserBase_Parser::internal_ReportUnexpectedToken_Value_e5b43(
                            this as *mut ParserBase_Parser,
                            Scanner::current_token(ParserBase_Parser::scanner(this as *const ParserBase_Parser)),
                        );
                        return;
                    }
                    named_imports = Self::ParseNamedImports(this, pos);
                }
                _ => {
                    ParserBase_Parser::internal_ReportUnexpectedToken_Value_e5b43(
                        this as *mut ParserBase_Parser,
                        Scanner::current_token(ParserBase_Parser::scanner(this as *const ParserBase_Parser)),
                    );
                    return;
                }
            }
        }
        ParserBase_Parser::internal_ExpectContextualKeyword_AstRawString_ptr_i8_ptr_i32_1edcb(
            this as *mut ParserBase_Parser,
            AstValueFactory::from_string(ParserBase_Parser::ast_value_factory(this as *const ParserBase_Parser)),
            std::ptr::null::<i8>(),
            -1,
        );
        let specifier_loc = *Scanner::peek_location(ParserBase_Parser::scanner(this as *const ParserBase_Parser));
        let module_specifier = Self::ParseModuleSpecifier(this);
        // TODO(42204365): Enable import attributes with source phase import once
        // specified.
        let import_attributes = if import_phase != module_import_phase::kSource {
            Self::ParseImportWithOrAssertClause(this)
        } else {
            Zone::New_ImportAttributes(
                ParserBase_Parser::zone(this as *const ParserBase_Parser),
                ParserBase_Parser::zone(this as *const ParserBase_Parser),
            )
        } as *const ImportAttributes;
        ParserBase_Parser::internal_ExpectSemicolon_5b45a(this as *mut ParserBase_Parser);
        // Now that we have all the information, we can make the appropriate
        // declarations.

        // TODO(neis): Would prefer to call DeclareVariable for each case below rather
        // than above and in ParseNamedImports, but then a possible error message
        // would point to the wrong location.  Maybe have a DeclareAt version of
        // Declare that takes a location?

        if !module_namespace_binding.is_null() {
            SourceTextModuleDescriptor::AddStarImport(
                ParserBase_Parser::module(this as *const ParserBase_Parser),
                module_namespace_binding,
                module_specifier,
                import_phase,
                import_attributes,
                module_namespace_binding_loc,
                specifier_loc,
                ParserBase_Parser::zone(this as *const ParserBase_Parser),
            );
        }
        if !import_default_binding.is_null() {
            SourceTextModuleDescriptor::AddImport(
                ParserBase_Parser::module(this as *const ParserBase_Parser),
                AstValueFactory::default_string(ParserBase_Parser::ast_value_factory(this as *const ParserBase_Parser)),
                import_default_binding,
                module_specifier,
                import_phase,
                import_attributes,
                import_default_binding_loc,
                specifier_loc,
                ParserBase_Parser::zone(this as *const ParserBase_Parser),
            );
        }
        if !named_imports.is_null() {
            if ZoneList::<*const Parser_NamedImport>::length(named_imports) == 0 {
                SourceTextModuleDescriptor::AddEmptyImport(
                    ParserBase_Parser::module(this as *const ParserBase_Parser),
                    module_specifier,
                    import_attributes,
                    specifier_loc,
                    ParserBase_Parser::zone(this as *const ParserBase_Parser),
                );
            } else {
                for import in rt::values(
                    ZoneList::<*const Parser_NamedImport>::begin_const(named_imports),
                    ZoneList::<*const Parser_NamedImport>::end_const(named_imports),
                ) {
                    SourceTextModuleDescriptor::AddImport(
                        ParserBase_Parser::module(this as *const ParserBase_Parser),
                        (*import).import_name,
                        (*import).local_name,
                        module_specifier,
                        import_phase,
                        import_attributes,
                        (*import).location,
                        specifier_loc,
                        ParserBase_Parser::zone(this as *const ParserBase_Parser),
                    );
                }
            }
        }
    }

    pub unsafe fn ParseExportDefault(this: *mut Self) -> *mut Statement {
        //  Supports the following productions, starting after the 'default' token:
        //    'export' 'default' HoistableDeclaration
        //    'export' 'default' ClassDeclaration
        //    'export' 'default' AssignmentExpression[In] ';'

        ParserBase_Parser::internal_Expect_Value_7bf6b(this as *mut ParserBase_Parser, Token::kDefault);
        let default_loc = *Scanner::location(ParserBase_Parser::scanner(this as *const ParserBase_Parser));
        let mut local_names =
            ZoneList::<*const AstRawString>::new_i32(1, ParserBase_Parser::zone(this as *const ParserBase_Parser));
        let mut result: *mut Statement = std::ptr::null_mut::<Statement>();
        let on_1 = ParserBase_Parser::peek(this as *mut ParserBase_Parser);
        match on_1 {
            Token::kFunction => {
                result = ParserBase_Parser::internal_ParseHoistableDeclaration_ZoneList_const_AstRawString_ptr_ptr_bool_eb3ef(this as *mut ParserBase_Parser, &raw mut local_names, true);
            }
            Token::kClass => {
                ParserBase_Parser::Consume(this as *mut ParserBase_Parser, Token::kClass);
                result =
                    ParserBase_Parser::internal_ParseClassDeclaration_ZoneList_const_AstRawString_ptr_ptr_bool_a4eca(
                        this as *mut ParserBase_Parser,
                        &raw mut local_names,
                        true,
                    );
            }
            _ => 'switch: {
                if on_1 == Token::kAsync {
                    if ParserBase_Parser::PeekAhead(this as *mut ParserBase_Parser) == Token::kFunction
                        && !Scanner::HasLineTerminatorAfterNext(ParserBase_Parser::scanner(
                            this as *const ParserBase_Parser,
                        ))
                    {
                        ParserBase_Parser::Consume(this as *mut ParserBase_Parser, Token::kAsync);
                        result = ParserBase_Parser::internal_ParseAsyncFunctionDeclaration_ZoneList_const_AstRawString_ptr_ptr_bool_338f6(this as *mut ParserBase_Parser, &raw mut local_names, true);
                        break 'switch;
                    }
                }
                let pos = ParserBase_Parser::position(this as *const ParserBase_Parser);
                let value = ParserBase_Parser::internal_ParseAssignmentExpression_5f8e8(this as *mut ParserBase_Parser);
                Self::SetFunctionName(
                    this,
                    value,
                    AstValueFactory::default_string(ParserBase_Parser::ast_value_factory(
                        this as *const ParserBase_Parser,
                    )),
                    std::ptr::null::<AstRawString>(),
                );
                let local_name = AstValueFactory::dot_default_string(ParserBase_Parser::ast_value_factory(
                    this as *const ParserBase_Parser,
                ));
                ZoneList::<*const AstRawString>::internal_Add_T_Zone_ptr_6ae47(
                    &raw mut local_names,
                    local_name,
                    ParserBase_Parser::zone(this as *const ParserBase_Parser),
                );
                // It's fine to declare this as VariableMode::kConst because the user has
                // no way of writing to it.
                let proxy = Self::DeclareBoundVariable(this, local_name, variable_mode::kConst, pos);
                Variable::set_initializer_position(
                    VariableProxy::var(proxy),
                    ParserBase_Parser::position(this as *const ParserBase_Parser),
                );
                let assignment = AstNodeFactory::NewAssignment(
                    ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                    Token::kInit,
                    proxy as *mut Expression,
                    value,
                    kNoSourcePosition,
                );
                result = &raw mut (*Self::IgnoreCompletion(
                    this,
                    AstNodeFactory::NewExpressionStatement(
                        ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                        assignment as *mut Expression,
                        kNoSourcePosition,
                    ) as *mut Statement,
                ))
                .base
                .base;
                ParserBase_Parser::internal_ExpectSemicolon_5b45a(this as *mut ParserBase_Parser);
            }
        }
        if !result.is_null() {
            SourceTextModuleDescriptor::AddExport(
                ParserBase_Parser::module(this as *const ParserBase_Parser),
                *ZoneList::<*const AstRawString>::first(&raw const local_names),
                AstValueFactory::default_string(ParserBase_Parser::ast_value_factory(this as *const ParserBase_Parser)),
                default_loc,
                ParserBase_Parser::zone(this as *const ParserBase_Parser),
            );
        }
        result
    }

    /// Generate the next internal variable name for binding an exported namespace
    /// object (used to implement the "export * as" syntax).
    pub unsafe fn NextInternalNamespaceExportName(this: *mut Self) -> *const AstRawString {
        let prefix: *const i8 = c".ns-export".as_ptr();
        rt::local!(s, string);
        string::ctor_0(s, prefix, rt::zeroed!(allocator<i8>));
        let _s = rt::guard(s);
        {
            rt::temp!(t_1, string);
            to_string_i32(t_1.p(), {
                let v_2 = (*this).number_of_named_namespace_exports_;
                (*this).number_of_named_namespace_exports_ = v_2.wrapping_add(1);
                v_2
            });
            string::append_string_ref(s, t_1.live());
        }
        AstValueFactory::GetOneByteString(
            ParserBase_Parser::ast_value_factory(this as *const ParserBase_Parser),
            string::__Cr_c_str_const_e0295(s),
        )
    }

    pub unsafe fn ParseExportStar(this: *mut Self) {
        let pos = ParserBase_Parser::position(this as *const ParserBase_Parser);
        ParserBase_Parser::Consume(this as *mut ParserBase_Parser, Token::kMul);
        if !ParserBase_Parser::PeekContextualKeyword(
            this as *mut ParserBase_Parser,
            AstValueFactory::as_string(ParserBase_Parser::ast_value_factory(this as *const ParserBase_Parser)),
        ) {
            // 'export' '*' 'from' ModuleSpecifier ';'
            let loc = *Scanner::location(ParserBase_Parser::scanner(this as *const ParserBase_Parser));
            ParserBase_Parser::internal_ExpectContextualKeyword_AstRawString_ptr_i8_ptr_i32_1edcb(
                this as *mut ParserBase_Parser,
                AstValueFactory::from_string(ParserBase_Parser::ast_value_factory(this as *const ParserBase_Parser)),
                std::ptr::null::<i8>(),
                -1,
            );
            let specifier_loc = *Scanner::peek_location(ParserBase_Parser::scanner(this as *const ParserBase_Parser));
            let module_specifier = Self::ParseModuleSpecifier(this);
            let import_attributes = Self::ParseImportWithOrAssertClause(this) as *const ImportAttributes;
            ParserBase_Parser::internal_ExpectSemicolon_5b45a(this as *mut ParserBase_Parser);
            SourceTextModuleDescriptor::AddStarExport(
                ParserBase_Parser::module(this as *const ParserBase_Parser),
                module_specifier,
                import_attributes,
                loc,
                specifier_loc,
                ParserBase_Parser::zone(this as *const ParserBase_Parser),
            );
            return;
        }
        // 'export' '*' 'as' IdentifierName 'from' ModuleSpecifier ';'
        //
        // Desugaring:
        //   export * as x from "...";
        // ~>
        //   import * as .x from "..."; export {.x as x};
        //
        // Note that the desugared internal namespace export name (.x above) will
        // never conflict with a string literal export name, as literal string export
        // names in local name positions (i.e. left of 'as' or in a clause without
        // 'as') are disallowed without a following 'from' clause.
        //
        // TODO(olivf): Investigate if the private local name is still needed.
        // Re-exports of namespaces are now special exports which are resolved to the
        // imported module's special namespace binding cell.

        ParserBase_Parser::internal_ExpectContextualKeyword_AstRawString_ptr_i8_ptr_i32_1edcb(
            this as *mut ParserBase_Parser,
            AstValueFactory::as_string(ParserBase_Parser::ast_value_factory(this as *const ParserBase_Parser)),
            std::ptr::null::<i8>(),
            -1,
        );
        let export_name = Self::ParseExportSpecifierName(this);
        let export_name_loc = *Scanner::location(ParserBase_Parser::scanner(this as *const ParserBase_Parser));
        let local_name = Self::NextInternalNamespaceExportName(this);
        let local_name_loc = Scanner_Location::invalid();
        Self::DeclareUnboundVariable(this, local_name, variable_mode::kConst, kCreatedInitialized, pos);
        ParserBase_Parser::internal_ExpectContextualKeyword_AstRawString_ptr_i8_ptr_i32_1edcb(
            this as *mut ParserBase_Parser,
            AstValueFactory::from_string(ParserBase_Parser::ast_value_factory(this as *const ParserBase_Parser)),
            std::ptr::null::<i8>(),
            -1,
        );
        let specifier_loc = *Scanner::peek_location(ParserBase_Parser::scanner(this as *const ParserBase_Parser));
        let module_specifier = Self::ParseModuleSpecifier(this);
        let import_attributes = Self::ParseImportWithOrAssertClause(this) as *const ImportAttributes;
        ParserBase_Parser::internal_ExpectSemicolon_5b45a(this as *mut ParserBase_Parser);
        SourceTextModuleDescriptor::AddStarImport(
            ParserBase_Parser::module(this as *const ParserBase_Parser),
            local_name,
            module_specifier,
            module_import_phase::kEvaluation,
            import_attributes,
            local_name_loc,
            specifier_loc,
            ParserBase_Parser::zone(this as *const ParserBase_Parser),
        );
        SourceTextModuleDescriptor::AddExport(
            ParserBase_Parser::module(this as *const ParserBase_Parser),
            local_name,
            export_name,
            export_name_loc,
            ParserBase_Parser::zone(this as *const ParserBase_Parser),
        );
    }

    pub unsafe fn ParseExportDeclaration(this: *mut Self) -> *mut Statement {
        // ExportDeclaration:
        //    'export' '*' 'from' ModuleSpecifier ';'
        //    'export' '*' 'from' ModuleSpecifier [no LineTerminator here]
        //        AssertClause ';'
        //    'export' '*' 'as' IdentifierName 'from' ModuleSpecifier ';'
        //    'export' '*' 'as' IdentifierName 'from' ModuleSpecifier
        //        [no LineTerminator here] AssertClause ';'
        //    'export' '*' 'as' ModuleExportName 'from' ModuleSpecifier ';'
        //    'export' '*' 'as' ModuleExportName 'from' ModuleSpecifier ';'
        //        [no LineTerminator here] AssertClause ';'
        //    'export' ExportClause ('from' ModuleSpecifier)? ';'
        //    'export' ExportClause ('from' ModuleSpecifier [no LineTerminator here]
        //        AssertClause)? ';'
        //    'export' VariableStatement
        //    'export' Declaration
        //    'export' 'default' ... (handled in ParseExportDefault)
        //
        // ModuleExportName :
        //   StringLiteral

        ParserBase_Parser::internal_Expect_Value_7bf6b(this as *mut ParserBase_Parser, Token::kExport);
        let mut result: *mut Statement = std::ptr::null_mut::<Statement>();
        let mut names =
            ZoneList::<*const AstRawString>::new_i32(1, ParserBase_Parser::zone(this as *const ParserBase_Parser));
        let mut loc = *Scanner::peek_location(ParserBase_Parser::scanner(this as *const ParserBase_Parser));
        let on_1 = ParserBase_Parser::peek(this as *mut ParserBase_Parser);
        match on_1 {
            Token::kDefault => return Self::ParseExportDefault(this),
            Token::kMul => {
                Self::ParseExportStar(this);
                return AstNodeFactory::EmptyStatement(ParserBase_Parser::factory(this as *mut ParserBase_Parser))
                    as *mut Statement;
            }
            Token::kLeftBrace => {
                // There are two cases here:
                //
                // 'export' ExportClause ';'
                // and
                // 'export' ExportClause FromClause ';'
                //
                // In the first case, the exported identifiers in ExportClause must
                // not be reserved words, while in the latter they may be. We
                // pass in a location that gets filled with the first reserved word
                // encountered, and then throw a SyntaxError if we are in the
                // non-FromClause case.
                let mut reserved_loc = Scanner_Location::invalid();
                let mut string_literal_local_name_loc = Scanner_Location::invalid();
                rt::local!(export_data, SmallZoneVector_ExportClauseData_8);
                Self::ParseExportClause(
                    export_data,
                    this,
                    &raw mut reserved_loc,
                    &raw mut string_literal_local_name_loc,
                );
                if ParserBase_Parser::CheckContextualKeyword(
                    this as *mut ParserBase_Parser,
                    AstValueFactory::from_string(ParserBase_Parser::ast_value_factory(
                        this as *const ParserBase_Parser,
                    )),
                ) {
                    let specifier_loc =
                        *Scanner::peek_location(ParserBase_Parser::scanner(this as *const ParserBase_Parser));
                    let module_specifier = Self::ParseModuleSpecifier(this);
                    let import_attributes = Self::ParseImportWithOrAssertClause(this) as *const ImportAttributes;
                    ParserBase_Parser::internal_ExpectSemicolon_5b45a(this as *mut ParserBase_Parser);
                    if SmallVector_ExportClauseData_d8f1::empty(export_data as *const SmallVector_ExportClauseData_d8f1)
                    {
                        SourceTextModuleDescriptor::AddEmptyImport(
                            ParserBase_Parser::module(this as *const ParserBase_Parser),
                            module_specifier,
                            import_attributes,
                            specifier_loc,
                            ParserBase_Parser::zone(this as *const ParserBase_Parser),
                        );
                    } else {
                        for data in rt::each(
                            SmallVector_ExportClauseData_d8f1::begin(
                                export_data as *mut SmallVector_ExportClauseData_d8f1,
                            ),
                            SmallVector_ExportClauseData_d8f1::end(
                                export_data as *mut SmallVector_ExportClauseData_d8f1,
                            ),
                        ) {
                            SourceTextModuleDescriptor::AddExport_AstRawString_ptr(
                                ParserBase_Parser::module(this as *const ParserBase_Parser),
                                (*data).local_name,
                                (*data).export_name,
                                module_specifier,
                                import_attributes,
                                (*data).location,
                                specifier_loc,
                                ParserBase_Parser::zone(this as *const ParserBase_Parser),
                            );
                        }
                    }
                } else {
                    if reserved_loc.IsValid() {
                        // No FromClause, so reserved words are invalid in ExportClause.
                        ParserBase_Parser::internal_ReportMessageAt_Location_MessageTemplate_1246_e3ae4(
                            this as *mut ParserBase_Parser,
                            reserved_loc,
                            message_template::kUnexpectedReserved,
                        );
                        return std::ptr::null_mut::<Statement>();
                    } else if string_literal_local_name_loc.IsValid() {
                        ParserBase_Parser::internal_ReportMessageAt_Location_MessageTemplate_1246_e3ae4(
                            this as *mut ParserBase_Parser,
                            string_literal_local_name_loc,
                            message_template::kModuleExportNameWithoutFromClause,
                        );
                        return std::ptr::null_mut::<Statement>();
                    }
                    ParserBase_Parser::internal_ExpectSemicolon_5b45a(this as *mut ParserBase_Parser);
                    for data in rt::each(
                        SmallVector_ExportClauseData_d8f1::begin(export_data as *mut SmallVector_ExportClauseData_d8f1),
                        SmallVector_ExportClauseData_d8f1::end(export_data as *mut SmallVector_ExportClauseData_d8f1),
                    ) {
                        SourceTextModuleDescriptor::AddExport(
                            ParserBase_Parser::module(this as *const ParserBase_Parser),
                            (*data).local_name,
                            (*data).export_name,
                            (*data).location,
                            ParserBase_Parser::zone(this as *const ParserBase_Parser),
                        );
                    }
                }
                return AstNodeFactory::EmptyStatement(ParserBase_Parser::factory(this as *mut ParserBase_Parser))
                    as *mut Statement;
            }
            Token::kFunction => {
                result = ParserBase_Parser::internal_ParseHoistableDeclaration_ZoneList_const_AstRawString_ptr_ptr_bool_eb3ef(this as *mut ParserBase_Parser, &raw mut names, false);
            }
            Token::kClass => {
                ParserBase_Parser::Consume(this as *mut ParserBase_Parser, Token::kClass);
                result =
                    ParserBase_Parser::internal_ParseClassDeclaration_ZoneList_const_AstRawString_ptr_ptr_bool_a4eca(
                        this as *mut ParserBase_Parser,
                        &raw mut names,
                        false,
                    );
            }
            Token::kVar | Token::kLet | Token::kConst => {
                result = ParserBase_Parser::internal_ParseVariableStatement_VariableDeclarationContext_ZoneList_const_AstRa_bb4d1(this as *mut ParserBase_Parser, kStatementListItem, &raw mut names);
            }
            _ => 'switch: {
                if on_1 == Token::kAsync {
                    ParserBase_Parser::Consume(this as *mut ParserBase_Parser, Token::kAsync);
                    if ParserBase_Parser::peek(this as *mut ParserBase_Parser) == Token::kFunction
                        && !Scanner::HasLineTerminatorBeforeNext(ParserBase_Parser::scanner(
                            this as *const ParserBase_Parser,
                        ))
                    {
                        result = ParserBase_Parser::internal_ParseAsyncFunctionDeclaration_ZoneList_const_AstRawString_ptr_ptr_bool_338f6(this as *mut ParserBase_Parser, &raw mut names, false);
                        break 'switch;
                    }
                }
                ParserBase_Parser::internal_ReportUnexpectedToken_Value_e5b43(
                    this as *mut ParserBase_Parser,
                    Scanner::current_token(ParserBase_Parser::scanner(this as *const ParserBase_Parser)),
                );
                return std::ptr::null_mut::<Statement>();
            }
        }
        loc.end_pos = (*Scanner::location(ParserBase_Parser::scanner(this as *const ParserBase_Parser))).end_pos;
        let descriptor = ParserBase_Parser::module(this as *const ParserBase_Parser);
        for name in rt::values(
            ZoneList::<*const AstRawString>::begin(&raw mut names),
            ZoneList::<*const AstRawString>::end(&raw mut names),
        ) {
            SourceTextModuleDescriptor::AddExport(
                descriptor,
                name,
                name,
                loc,
                ParserBase_Parser::zone(this as *const ParserBase_Parser),
            );
        }
        result
    }

    pub unsafe fn DeclareUnboundVariable(
        this: *mut Self,
        name: *const AstRawString,
        mode: VariableMode,
        init: InitializationFlag,
        pos: i32,
    ) {
        let mut was_added = false;
        Self::DeclareVariable(
            this,
            name,
            NORMAL_VARIABLE,
            mode,
            init,
            ParserBase_Parser::scope(this as *const ParserBase_Parser),
            &raw mut was_added,
            pos,
            ParserBase_Parser::end_position(this as *const ParserBase_Parser),
        );
        // The variable will be added to the declarations list, but since we are not
        // binding it to anything, we can simply ignore it here.
    }

    pub unsafe fn DeclareBoundVariable(
        this: *mut Self,
        name: *const AstRawString,
        mode: VariableMode,
        pos: i32,
    ) -> *mut VariableProxy {
        let proxy = AstNodeFactory::NewVariableProxy_AstRawString_ptr(
            ParserBase_Parser::factory(this as *mut ParserBase_Parser),
            name,
            NORMAL_VARIABLE,
            ParserBase_Parser::position(this as *const ParserBase_Parser),
        );
        let mut was_added = false;
        let var = Self::DeclareVariable(
            this,
            name,
            NORMAL_VARIABLE,
            mode,
            Variable::DefaultInitializationFlag(mode),
            ParserBase_Parser::scope(this as *const ParserBase_Parser),
            &raw mut was_added,
            pos,
            ParserBase_Parser::end_position(this as *const ParserBase_Parser),
        );
        VariableProxy::BindTo(proxy, var, variable_proxy_binding_mode::kMarkUse);
        proxy
    }

    pub unsafe fn DeclareAndBindVariable(
        this: *mut Self,
        proxy: *mut VariableProxy,
        kind: VariableKind,
        mode: VariableMode,
        scope: *mut Scope,
        was_added: *mut bool,
        initializer_position: i32,
        binding_mode: VariableProxy_BindingMode,
    ) {
        let var = Self::DeclareVariable(
            this,
            VariableProxy::raw_name(proxy),
            kind,
            mode,
            Variable::DefaultInitializationFlag(mode),
            scope,
            was_added,
            (*proxy).base.base.position(),
            kNoSourcePosition,
        );
        Variable::set_initializer_position(var, initializer_position);
        VariableProxy::BindTo(proxy, var, binding_mode);
    }

    pub unsafe fn DeclareVariable(
        this: *mut Self,
        name: *const AstRawString,
        kind: VariableKind,
        mode: VariableMode,
        init: InitializationFlag,
        scope: *mut Scope,
        was_added: *mut bool,
        begin: i32,
        end: i32,
    ) -> *mut Variable {
        let declaration: *mut Declaration = if mode == variable_mode::kVar && !Scope::is_declaration_scope(scope) {
            &raw mut (*AstNodeFactory::NewNestedVariableDeclaration(
                ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                scope,
                begin,
            ))
            .base
            .base
        } else {
            AstNodeFactory::NewVariableDeclaration(ParserBase_Parser::factory(this as *mut ParserBase_Parser), begin)
                as *mut Declaration
        };
        Self::Declare(this, declaration, name, kind, mode, init, scope, was_added, begin, end);
        Declaration::var(declaration)
    }

    pub unsafe fn Declare(
        this: *mut Self,
        declaration: *mut Declaration,
        name: *const AstRawString,
        variable_kind: VariableKind,
        mode: VariableMode,
        init: InitializationFlag,
        scope: *mut Scope,
        was_added: *mut bool,
        var_begin_pos: i32,
        var_end_pos: i32,
    ) {
        let mut local_ok = true;
        let mut sloppy_mode_block_scope_function_redefinition = false;
        Scope::DeclareVariable(
            scope,
            declaration,
            name,
            var_begin_pos,
            mode,
            variable_kind,
            init,
            was_added,
            &raw mut sloppy_mode_block_scope_function_redefinition,
            &raw mut local_ok,
        );
        if !local_ok {
            // If we only have the start position of a proxy, we can't highlight the
            // whole variable name.  Pretend its length is 1 so that we highlight at
            // least the first character.
            let loc = Scanner_Location::new_i32(
                var_begin_pos,
                if var_end_pos != kNoSourcePosition { var_end_pos } else { var_begin_pos.wrapping_add(1) },
            );
            if variable_kind == PARAMETER_VARIABLE {
                ParserBase_Parser::internal_ReportMessageAt_Location_MessageTemplate_1246_e3ae4(
                    this as *mut ParserBase_Parser,
                    loc,
                    message_template::kParamDupe,
                );
            } else {
                ParserBase_Parser::internal_ReportMessageAt_const_AstRawString_ptr_Location_MessageTemplate_AstRawString_ptr_ref_1_ec334(this as *mut ParserBase_Parser, loc, message_template::kVarRedeclaration, Variable::raw_name(Declaration::var(declaration)));
            }
        } else if sloppy_mode_block_scope_function_redefinition {
            let p_1 = &raw mut (*this).use_counts_[22];
            *p_1 = (*p_1).wrapping_add(1);
        }
    }

    pub unsafe fn BuildInitializationBlock(
        this: *mut Self,
        parsing_result: *mut ParserBase_DeclarationParsingResult<Self, *mut Expression>,
    ) -> *mut Statement {
        let mut statements = ScopedList::<*mut Statement, *mut rt::c_void>::new(ParserBase_Parser::pointer_buffer(
            this as *mut ParserBase_Parser,
        ));
        let _statements = rt::guard(&raw mut statements);
        for declaration in rt::each(
            __Cr_vector_Declaration_57aa8::begin(&raw mut (*parsing_result).declarations).__i_,
            __Cr_vector_Declaration_57aa8::end(&raw mut (*parsing_result).declarations).__i_,
        ) {
            if (*declaration).initializer.is_null() {
                continue;
            }
            Self::InitializeVariables(this, &raw mut statements, (*parsing_result).descriptor.kind, declaration);
        }
        &raw mut (*AstNodeFactory::NewBlock_bool_ScopedList_Statement_ptr_void_ptr_ref(
            ParserBase_Parser::factory(this as *mut ParserBase_Parser),
            true,
            &raw const statements,
        ))
        .base
        .base
    }

    pub unsafe fn DeclareFunction(
        this: *mut Self,
        variable_name: *const AstRawString,
        function: *mut FunctionLiteral,
        mode: VariableMode,
        kind: VariableKind,
        beg_pos: i32,
        end_pos: i32,
        names: *mut ZoneList<*const AstRawString>,
    ) -> *mut Statement {
        let declaration = AstNodeFactory::NewFunctionDeclaration(
            ParserBase_Parser::factory(this as *mut ParserBase_Parser),
            function,
            beg_pos,
        ) as *mut Declaration;
        let mut was_added = false;
        Self::Declare(
            this,
            declaration,
            variable_name,
            kind,
            mode,
            kCreatedInitialized,
            ParserBase_Parser::scope(this as *const ParserBase_Parser),
            &raw mut was_added,
            beg_pos,
            kNoSourcePosition,
        );
        if (*ParseInfo::flags(Self::info(this))).coverage_enabled() {
            // Force the function to be allocated when collecting source coverage, so
            // that even dead functions get source coverage data.
            Variable::set_is_used(Declaration::var(declaration));
        }
        if !names.is_null() {
            ZoneList::<*const AstRawString>::internal_Add_T_Zone_ptr_6ae47(
                names,
                variable_name,
                ParserBase_Parser::zone(this as *const ParserBase_Parser),
            );
        }
        if kind == SLOPPY_BLOCK_FUNCTION_VARIABLE {
            let init: Token_Value = if ParserBase_Parser::loop_nesting_depth(this as *const ParserBase_Parser) > 0 {
                Token::kAssign
            } else {
                Token::kInit
            };
            let statement = AstNodeFactory::NewSloppyBlockFunctionStatement(
                ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                end_pos,
                Declaration::var(declaration),
                init,
            );
            DeclarationScope::DeclareSloppyBlockFunction(
                ParserBase_Parser::GetDeclarationScope(this as *const ParserBase_Parser),
                statement,
            );
            return statement as *mut Statement;
        }
        AstNodeFactory::EmptyStatement(ParserBase_Parser::factory(this as *mut ParserBase_Parser)) as *mut Statement
    }

    pub unsafe fn DeclareClass(
        this: *mut Self,
        variable_name: *const AstRawString,
        value: *mut Expression,
        names: *mut ZoneList<*const AstRawString>,
        class_token_pos: i32,
        end_pos: i32,
    ) -> *mut Statement {
        let proxy = Self::DeclareBoundVariable(this, variable_name, variable_mode::kLet, class_token_pos);
        Variable::set_initializer_position(VariableProxy::var(proxy), end_pos);
        if !names.is_null() {
            ZoneList::<*const AstRawString>::internal_Add_T_Zone_ptr_6ae47(
                names,
                variable_name,
                ParserBase_Parser::zone(this as *const ParserBase_Parser),
            );
        }
        let assignment = AstNodeFactory::NewAssignment(
            ParserBase_Parser::factory(this as *mut ParserBase_Parser),
            Token::kInit,
            proxy as *mut Expression,
            value,
            class_token_pos,
        );
        &raw mut (*Self::IgnoreCompletion(
            this,
            AstNodeFactory::NewExpressionStatement(
                ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                assignment as *mut Expression,
                kNoSourcePosition,
            ) as *mut Statement,
        ))
        .base
        .base
    }

    pub unsafe fn DeclareNative(this: *mut Self, name: *const AstRawString, pos: i32) -> *mut Statement {
        // Make sure that the function containing the native declaration
        // isn't lazily compiled. The extension structures are only
        // accessible while parsing the first time not when reparsing
        // because of lazy compilation.
        DeclarationScope::ForceEagerCompilation(ParserBase_Parser::GetClosureScope(this as *const ParserBase_Parser));
        // TODO(1240846): It's weird that native function declarations are
        // introduced dynamically when we meet their declarations, whereas
        // other functions are set up when entering the surrounding scope.
        let proxy = Self::DeclareBoundVariable(this, name, variable_mode::kVar, pos);
        let lit = AstNodeFactory::NewNativeFunctionLiteral(
            ParserBase_Parser::factory(this as *mut ParserBase_Parser),
            name,
            Self::extension(this),
            kNoSourcePosition,
        );
        AstNodeFactory::NewExpressionStatement(
            ParserBase_Parser::factory(this as *mut ParserBase_Parser),
            AstNodeFactory::NewAssignment(
                ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                Token::kInit,
                proxy as *mut Expression,
                lit as *mut Expression,
                kNoSourcePosition,
            ) as *mut Expression,
            pos,
        ) as *mut Statement
    }

    pub unsafe fn IgnoreCompletion(this: *mut Self, statement: *mut Statement) -> *mut Block {
        let block = AstNodeFactory::NewBlock(ParserBase_Parser::factory(this as *mut ParserBase_Parser), 1, true);
        ZoneList::<*mut Statement>::internal_Add_T_Zone_ptr_6ae47(
            Block::statements(block),
            statement,
            ParserBase_Parser::zone(this as *const ParserBase_Parser),
        );
        block
    }

    pub unsafe fn RewriteSwitchStatement(
        this: *mut Self,
        switch_statement: *mut SwitchStatement,
        scope: *mut Scope,
    ) -> *mut Statement {
        // In order to get the CaseClauses to execute in their own lexical scope,
        // but without requiring downstream code to have special scope handling
        // code for switch statements, desugar into blocks as follows:
        // {  // To group the statements--harmless to evaluate Expression in scope
        //   .tag_variable = Expression;
        //   {  // To give CaseClauses a scope
        //     switch (.tag_variable) { CaseClause* }
        //   }
        // }
        let switch_block =
            AstNodeFactory::NewBlock(ParserBase_Parser::factory(this as *mut ParserBase_Parser), 2, false);
        let tag = SwitchStatement::tag(switch_statement);
        let tag_variable = Self::NewTemporary(
            this,
            AstValueFactory::dot_switch_tag_string(ParserBase_Parser::ast_value_factory(
                this as *const ParserBase_Parser,
            )),
        );
        let tag_assign = AstNodeFactory::NewAssignment(
            ParserBase_Parser::factory(this as *mut ParserBase_Parser),
            Token::kAssign,
            AstNodeFactory::NewVariableProxy(
                ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                tag_variable,
                kNoSourcePosition,
            ) as *mut Expression,
            tag,
            (*tag).base.position(),
        );
        // Wrap with IgnoreCompletion so the tag isn't returned as the completion
        // value, in case the switch statements don't have a value.
        let tag_statement = &raw mut (*Self::IgnoreCompletion(
            this,
            AstNodeFactory::NewExpressionStatement(
                ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                tag_assign as *mut Expression,
                kNoSourcePosition,
            ) as *mut Statement,
        ))
        .base
        .base;
        ZoneList::<*mut Statement>::internal_Add_T_Zone_ptr_6ae47(
            Block::statements(switch_block),
            tag_statement,
            ParserBase_Parser::zone(this as *const ParserBase_Parser),
        );
        SwitchStatement::set_tag(
            switch_statement,
            AstNodeFactory::NewVariableProxy(
                ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                tag_variable,
                kNoSourcePosition,
            ) as *mut Expression,
        );
        let cases_block =
            AstNodeFactory::NewBlock(ParserBase_Parser::factory(this as *mut ParserBase_Parser), 1, false);
        ZoneList::<*mut Statement>::internal_Add_T_Zone_ptr_6ae47(
            Block::statements(cases_block),
            &raw mut (*switch_statement).base.base,
            ParserBase_Parser::zone(this as *const ParserBase_Parser),
        );
        Block::set_scope(cases_block, scope);
        ZoneList::<*mut Statement>::internal_Add_T_Zone_ptr_6ae47(
            Block::statements(switch_block),
            &raw mut (*cases_block).base.base,
            ParserBase_Parser::zone(this as *const ParserBase_Parser),
        );
        &raw mut (*switch_block).base.base
    }

    pub unsafe fn InitializeVariables(
        this: *mut Self,
        statements: *mut ScopedList<*mut Statement, *mut rt::c_void>,
        kind: VariableKind,
        declaration: *const ParserBase_DeclarationParsingResult_Declaration<Self, *mut Expression>,
    ) {
        if ParserBase_Parser::has_error(this as *const ParserBase_Parser) {
            return;
        }
        let mut pos = (*declaration).value_beg_pos;
        if pos == kNoSourcePosition {
            pos = (*(*declaration).initializer).base.position();
        }
        let assignment = AstNodeFactory::NewAssignment(
            ParserBase_Parser::factory(this as *mut ParserBase_Parser),
            Token::kInit,
            (*declaration).pattern,
            (*declaration).initializer,
            pos,
        );
        ScopedList::<*mut Statement, *mut rt::c_void>::Add(
            statements,
            AstNodeFactory::NewExpressionStatement(
                ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                assignment as *mut Expression,
                pos,
            ) as *mut Statement,
        );
    }

    pub unsafe fn RewriteCatchPattern(
        this: *mut Self,
        catch_info: *mut ParserBase_CatchInfo<Self, *mut Expression>,
    ) -> *mut Block {
        let decl = ParserBase_DeclarationParsingResult_Declaration::<Self, *mut Expression>::new(
            (*catch_info).pattern,
            AstNodeFactory::NewVariableProxy(
                ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                (*catch_info).variable,
                kNoSourcePosition,
            ) as *mut Expression,
        );
        let mut init_statements = ScopedList::<*mut Statement, *mut rt::c_void>::new(
            ParserBase_Parser::pointer_buffer(this as *mut ParserBase_Parser),
        );
        let _init_statements = rt::guard(&raw mut init_statements);
        Self::InitializeVariables(this, &raw mut init_statements, NORMAL_VARIABLE, &raw const decl);
        AstNodeFactory::NewBlock_bool_ScopedList_Statement_ptr_void_ptr_ref(
            ParserBase_Parser::factory(this as *mut ParserBase_Parser),
            true,
            &raw const init_statements,
        )
    }

    pub unsafe fn ReportVarRedeclarationIn(this: *mut Self, name: *const AstRawString, scope: *mut Scope) {
        let range_1 = Scope::declarations(scope);
        let mut begin_1 = ThreadedListBase_Declaration_EmptyBase::base_begin_1acd5(range_1);
        let end_1 = ThreadedListBase_Declaration_EmptyBase::end(range_1);
        while !begin_1.op_eq(end_1) {
            let decl = *ThreadedListBase_Declaration_EmptyBase_Iterator_::op_deref(&raw mut begin_1);
            if Variable::raw_name(Declaration::var(decl)) == name {
                let position = (*decl).base.position();
                let location: Scanner_Location = if position == kNoSourcePosition {
                    Scanner_Location::invalid()
                } else {
                    Scanner_Location::new_i32(position, position.wrapping_add(AstRawString::length(name)))
                };
                ParserBase_Parser::internal_ReportMessageAt_const_AstRawString_ptr_Location_MessageTemplate_AstRawString_ptr_ref_1_ec334(this as *mut ParserBase_Parser, location, message_template::kVarRedeclaration, name);
                return;
            }
            ThreadedListBase_Declaration_EmptyBase_Iterator_::base_op_inc_7d594(&raw mut begin_1);
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn RewriteTryStatement(
        this: *mut Self,
        mut try_block: *mut Block,
        mut catch_block: *mut Block,
        catch_range: *const SourceRange,
        finally_block: *mut Block,
        finally_range: *const SourceRange,
        catch_info: *const ParserBase_CatchInfo<Self, *mut Expression>,
        pos: i32,
    ) -> *mut Statement {
        // Simplify the AST nodes by converting:
        //   'try B0 catch B1 finally B2'
        // to:
        //   'try { try B0 catch B1 } finally B2'

        if !catch_block.is_null() && !finally_block.is_null() {
            // If we have both, create an inner try/catch.
            let statement = AstNodeFactory::NewTryCatchStatement(
                ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                try_block,
                (*catch_info).scope,
                catch_block,
                kNoSourcePosition,
            );
            Self::RecordTryCatchStatementSourceRange(this, statement, catch_range);
            try_block = AstNodeFactory::NewBlock(ParserBase_Parser::factory(this as *mut ParserBase_Parser), 1, false);
            ZoneList::<*mut Statement>::internal_Add_T_Zone_ptr_6ae47(
                Block::statements(try_block),
                &raw mut (*statement).base.base,
                ParserBase_Parser::zone(this as *const ParserBase_Parser),
            );
            catch_block = std::ptr::null_mut::<Block>(); // Clear to indicate it's been handled.
        }
        if !catch_block.is_null() {
            let stmt = AstNodeFactory::NewTryCatchStatement(
                ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                try_block,
                (*catch_info).scope,
                catch_block,
                pos,
            );
            Self::RecordTryCatchStatementSourceRange(this, stmt, catch_range);
            &raw mut (*stmt).base.base
        } else {
            let stmt = AstNodeFactory::NewTryFinallyStatement(
                ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                try_block,
                finally_block,
                pos,
            );
            Self::RecordTryFinallyStatementSourceRange(this, stmt, finally_range);
            &raw mut (*stmt).base.base
        }
    }

    pub unsafe fn ParseGeneratorFunctionBody(
        this: *mut Self,
        pos: i32,
        kind: FunctionKind,
        body: *mut ScopedList<*mut Statement, *mut rt::c_void>,
    ) {
        // For ES6 Generators, we just prepend the initial yield.
        let initial_yield = Self::BuildInitialYield(this, pos, kind);
        ScopedList::<*mut Statement, *mut rt::c_void>::Add(
            body,
            AstNodeFactory::NewExpressionStatement(
                ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                initial_yield,
                kNoSourcePosition,
            ) as *mut Statement,
        );
        ParserBase_Parser::ParseStatementList_ScopedList_Statement_ptr_void_ptr_ptr(
            this as *mut ParserBase_Parser,
            body,
            Token::kRightBrace,
        );
    }

    pub unsafe fn ParseAsyncGeneratorFunctionBody(
        this: *mut Self,
        pos: i32,
        kind: FunctionKind,
        body: *mut ScopedList<*mut Statement, *mut rt::c_void>,
    ) {
        let initial_yield = Self::BuildInitialYield(this, pos, kind);
        ScopedList::<*mut Statement, *mut rt::c_void>::Add(
            body,
            AstNodeFactory::NewExpressionStatement(
                ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                initial_yield,
                kNoSourcePosition,
            ) as *mut Statement,
        );
        ParserBase_Parser::ParseStatementList_ScopedList_Statement_ptr_void_ptr_ptr(
            this as *mut ParserBase_Parser,
            body,
            Token::kRightBrace,
        );
    }

    pub unsafe fn DeclareFunctionNameVar(
        this: *mut Self,
        function_name: *const AstRawString,
        function_syntax_kind: FunctionSyntaxKind,
        function_scope: *mut DeclarationScope,
    ) {
        if function_syntax_kind == function_syntax_kind::kNamedExpression
            && Scope::LookupLocal(function_scope as *mut Scope, function_name).is_null()
        {
            DeclarationScope::DeclareFunctionVar(function_scope, function_name, std::ptr::null_mut::<Scope>());
        }
    }

    /// Special case for legacy for
    ///
    ///    for (var x = initializer in enumerable) body
    ///
    /// An initialization block of the form
    ///
    ///    {
    ///      x = initializer;
    ///    }
    ///
    /// is returned in this case.  It has reserved space for two statements,
    /// so that (later on during parsing), the equivalent of
    ///
    ///   for (x in enumerable) body
    ///
    /// is added as a second statement to it.
    pub unsafe fn RewriteForVarInLegacy(
        this: *mut Self,
        for_info: *const ParserBase_ForInfo<Self, *mut Expression>,
    ) -> *mut Block {
        let decl = __Cr_vector_Declaration_57aa8::op_index_const(&raw const (*for_info).parsing_result.declarations, 0);
        if !IsLexicalVariableMode((*for_info).parsing_result.descriptor.mode)
            && !(*decl).initializer.is_null()
            && (*(*decl).pattern).base.IsVariableProxy()
        {
            let p_1 = &raw mut (*this).use_counts_[23];
            *p_1 = (*p_1).wrapping_add(1);
            let name = VariableProxy::raw_name(AstNode::AsVariableProxy((*decl).pattern as *mut AstNode));
            let single_var = ParserBase_Parser::NewUnresolved(this as *mut ParserBase_Parser, name);
            VariableProxy::set_is_assigned(single_var);
            let init_block =
                AstNodeFactory::NewBlock(ParserBase_Parser::factory(this as *mut ParserBase_Parser), 2, true);
            ZoneList::<*mut Statement>::internal_Add_T_Zone_ptr_6ae47(
                Block::statements(init_block),
                AstNodeFactory::NewExpressionStatement(
                    ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                    AstNodeFactory::NewAssignment(
                        ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                        Token::kAssign,
                        single_var as *mut Expression,
                        (*decl).initializer,
                        (*decl).value_beg_pos,
                    ) as *mut Expression,
                    kNoSourcePosition,
                ) as *mut Statement,
                ParserBase_Parser::zone(this as *const ParserBase_Parser),
            );
            return init_block;
        }
        std::ptr::null_mut::<Block>()
    }

    /// Rewrite a for-in/of statement of the form
    ///
    ///   for (let/const/var x in/of e) b
    ///
    /// into
    ///
    ///   {
    ///     var temp;
    ///     for (temp in/of e) {
    ///       let/const/var x = temp;
    ///       b;
    ///     }
    ///     let x;  // for TDZ
    ///   }
    pub unsafe fn DesugarBindingInForEachStatement(
        this: *mut Self,
        for_info: *mut ParserBase_ForInfo<Self, *mut Expression>,
        body_block: *mut *mut Block,
        each_variable: *mut *mut Expression,
    ) {
        let decl = __Cr_vector_Declaration_57aa8::op_index(&raw mut (*for_info).parsing_result.declarations, 0);
        let temp = Self::NewTemporary(
            this,
            AstValueFactory::dot_for_string(ParserBase_Parser::ast_value_factory(this as *const ParserBase_Parser)),
        );
        let mut each_initialization_statements = ScopedList::<*mut Statement, *mut rt::c_void>::new(
            ParserBase_Parser::pointer_buffer(this as *mut ParserBase_Parser),
        );
        let _each_initialization_statements = rt::guard(&raw mut each_initialization_statements);
        (*decl).initializer = AstNodeFactory::NewVariableProxy(
            ParserBase_Parser::factory(this as *mut ParserBase_Parser),
            temp,
            (*for_info).position,
        ) as *mut Expression;
        Self::InitializeVariables(this, &raw mut each_initialization_statements, NORMAL_VARIABLE, decl);
        *body_block = AstNodeFactory::NewBlock(ParserBase_Parser::factory(this as *mut ParserBase_Parser), 3, false);
        ZoneList::<*mut Statement>::internal_Add_T_Zone_ptr_6ae47(
            Block::statements(*body_block),
            &raw mut (*AstNodeFactory::NewBlock_bool_ScopedList_Statement_ptr_void_ptr_ref(
                ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                true,
                &raw const each_initialization_statements,
            ))
            .base
            .base,
            ParserBase_Parser::zone(this as *const ParserBase_Parser),
        );
        *each_variable = AstNodeFactory::NewVariableProxy(
            ParserBase_Parser::factory(this as *mut ParserBase_Parser),
            temp,
            (*for_info).position,
        ) as *mut Expression;
    }

    /// Create a TDZ for any lexically-bound names in for in/of statements.
    pub unsafe fn CreateForEachStatementTDZ(
        this: *mut Self,
        mut init_block: *mut Block,
        for_info: *const ParserBase_ForInfo<Self, *mut Expression>,
    ) -> *mut Block {
        if IsLexicalVariableMode((*for_info).parsing_result.descriptor.mode) {
            init_block = AstNodeFactory::NewBlock(ParserBase_Parser::factory(this as *mut ParserBase_Parser), 1, false);
            for bound_name in rt::values(
                ZoneList::<*const AstRawString>::begin_const(&raw const (*for_info).bound_names),
                ZoneList::<*const AstRawString>::end_const(&raw const (*for_info).bound_names),
            ) {
                // TODO(adamk): This needs to be some sort of special
                // INTERNAL variable that's invisible to the debugger
                // but visible to everything else.
                let tdz_proxy = Self::DeclareBoundVariable(this, bound_name, variable_mode::kLet, kNoSourcePosition);
                Variable::set_initializer_position(
                    VariableProxy::var(tdz_proxy),
                    ParserBase_Parser::position(this as *const ParserBase_Parser),
                );
            }
        }
        init_block
    }

    pub unsafe fn DesugarLetBindingsInForStatement(
        this: *mut Self,
        loop_: *mut ForStatement,
        init: *mut Statement,
        cond: *mut Expression,
        next: *mut Statement,
        body: *mut Statement,
        inner_scope: *mut Scope,
        for_info: *const ParserBase_ForInfo<Self, *mut Expression>,
    ) -> *mut Statement {
        // ES6 13.7.4.8 specifies that on each loop iteration the let variables are
        // copied into a new environment.  Moreover, the "next" statement must be
        // evaluated not in the environment of the just completed iteration but in
        // that of the upcoming one.  We achieve this with the following desugaring.
        // Extra care is needed to preserve the completion value of the original loop.
        //
        // We are given a for statement of the form
        //
        //  labels: for (let x = i; cond; next) body
        //
        // and rewrite it as follows.  Here we write {{ ... }} for init-blocks, ie.,
        // blocks whose ignore_completion_value_ flag is set.
        //
        //  {
        //    let x = i;
        //    temp_x = x;
        //    first = 1;
        //    undefined;
        //    outer: for (;;) {
        //      let x = temp_x;
        //      {{ if (first == 1) {
        //           first = 0;
        //         } else {
        //           next;
        //         }
        //         flag = 1;
        //         if (!cond) break;
        //      }}
        //      labels: for (; flag == 1; flag = 0, temp_x = x) {
        //        body
        //      }
        //      {{ if (flag == 1)  // Body used break.
        //           break;
        //      }}
        //    }
        //  }

        let mut temps = ScopedList::<*mut Variable, *mut rt::c_void>::new(ParserBase_Parser::pointer_buffer(
            this as *mut ParserBase_Parser,
        ));
        let _temps = rt::guard(&raw mut temps);
        let outer_block = AstNodeFactory::NewBlock(
            ParserBase_Parser::factory(this as *mut ParserBase_Parser),
            ZoneList::<*const AstRawString>::length(&raw const (*for_info).bound_names).wrapping_add(4),
            false,
        );
        // Add statement: let x = i.
        ZoneList::<*mut Statement>::internal_Add_T_Zone_ptr_6ae47(
            Block::statements(outer_block),
            init,
            ParserBase_Parser::zone(this as *const ParserBase_Parser),
        );
        let temp_name =
            AstValueFactory::dot_for_string(ParserBase_Parser::ast_value_factory(this as *const ParserBase_Parser));
        // For each let variable x:
        //   make statement: temp_x = x.
        for bound_name in rt::values(
            ZoneList::<*const AstRawString>::begin_const(&raw const (*for_info).bound_names),
            ZoneList::<*const AstRawString>::end_const(&raw const (*for_info).bound_names),
        ) {
            let proxy = ParserBase_Parser::NewUnresolved(this as *mut ParserBase_Parser, bound_name);
            let temp = Self::NewTemporary(this, temp_name);
            let temp_proxy = AstNodeFactory::NewVariableProxy(
                ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                temp,
                kNoSourcePosition,
            );
            let assignment = AstNodeFactory::NewAssignment(
                ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                Token::kAssign,
                temp_proxy as *mut Expression,
                proxy as *mut Expression,
                kNoSourcePosition,
            );
            let assignment_statement = AstNodeFactory::NewExpressionStatement(
                ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                assignment as *mut Expression,
                kNoSourcePosition,
            ) as *mut Statement;
            ZoneList::<*mut Statement>::internal_Add_T_Zone_ptr_6ae47(
                Block::statements(outer_block),
                assignment_statement,
                ParserBase_Parser::zone(this as *const ParserBase_Parser),
            );
            ScopedList::<*mut Variable, *mut rt::c_void>::Add(&raw mut temps, temp);
        }
        let mut first: *mut Variable = std::ptr::null_mut::<Variable>();
        // Make statement: first = 1.
        if !next.is_null() {
            first = Self::NewTemporary(this, temp_name);
            let first_proxy = AstNodeFactory::NewVariableProxy(
                ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                first,
                kNoSourcePosition,
            );
            let const1 = AstNodeFactory::NewSmiLiteral(
                ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                1,
                kNoSourcePosition,
            ) as *mut Expression;
            let assignment = AstNodeFactory::NewAssignment(
                ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                Token::kAssign,
                first_proxy as *mut Expression,
                const1,
                kNoSourcePosition,
            );
            let assignment_statement = AstNodeFactory::NewExpressionStatement(
                ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                assignment as *mut Expression,
                kNoSourcePosition,
            ) as *mut Statement;
            ZoneList::<*mut Statement>::internal_Add_T_Zone_ptr_6ae47(
                Block::statements(outer_block),
                assignment_statement,
                ParserBase_Parser::zone(this as *const ParserBase_Parser),
            );
        }
        // make statement: undefined;
        ZoneList::<*mut Statement>::internal_Add_T_Zone_ptr_6ae47(
            Block::statements(outer_block),
            AstNodeFactory::NewExpressionStatement(
                ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                AstNodeFactory::NewUndefinedLiteral(
                    ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                    kNoSourcePosition,
                ) as *mut Expression,
                kNoSourcePosition,
            ) as *mut Statement,
            ParserBase_Parser::zone(this as *const ParserBase_Parser),
        );
        // Make statement: outer: for (;;)
        // Note that we don't actually create the label, or set this loop up as an
        // explicit break target, instead handing it directly to those nodes that
        // need to know about it. This should be safe because we don't run any code
        // in this function that looks up break targets.
        let outer_loop = AstNodeFactory::NewForStatement(
            ParserBase_Parser::factory(this as *mut ParserBase_Parser),
            kNoSourcePosition,
        );
        ZoneList::<*mut Statement>::internal_Add_T_Zone_ptr_6ae47(
            Block::statements(outer_block),
            &raw mut (*outer_loop).base.base.base,
            ParserBase_Parser::zone(this as *const ParserBase_Parser),
        );
        Block::set_scope(outer_block, ParserBase_Parser::scope(this as *const ParserBase_Parser));
        let inner_block =
            AstNodeFactory::NewBlock(ParserBase_Parser::factory(this as *mut ParserBase_Parser), 3, false);
        {
            let _block_state =
                rt::scoped(ParserBase_BlockState::<Self>::new_Scope_ptr_ptr(&raw mut (*this).base.scope_, inner_scope));
            let ignore_completion_block = AstNodeFactory::NewBlock(
                ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                ZoneList::<*const AstRawString>::length(&raw const (*for_info).bound_names).wrapping_add(3),
                true,
            );
            let mut inner_vars = ScopedList::<*mut Variable, *mut rt::c_void>::new(ParserBase_Parser::pointer_buffer(
                this as *mut ParserBase_Parser,
            ));
            let _inner_vars = rt::guard(&raw mut inner_vars);
            // For each let variable x:
            //    make statement: let x = temp_x.
            let mut i: i32 = 0;
            while i < ZoneList::<*const AstRawString>::length(&raw const (*for_info).bound_names) {
                let proxy = Self::DeclareBoundVariable(
                    this,
                    *ZoneList::<*const AstRawString>::op_index(&raw const (*for_info).bound_names, i),
                    variable_mode::kLet,
                    kNoSourcePosition,
                );
                ScopedList::<*mut Variable, *mut rt::c_void>::Add(&raw mut inner_vars, VariableProxy::var(proxy));
                let temp_proxy = AstNodeFactory::NewVariableProxy(
                    ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                    *ScopedList::<*mut Variable, *mut rt::c_void>::internal_at_i32_54f6f(&raw mut temps, i),
                    kNoSourcePosition,
                );
                let assignment = AstNodeFactory::NewAssignment(
                    ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                    Token::kInit,
                    proxy as *mut Expression,
                    temp_proxy as *mut Expression,
                    kNoSourcePosition,
                );
                let assignment_statement = AstNodeFactory::NewExpressionStatement(
                    ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                    assignment as *mut Expression,
                    kNoSourcePosition,
                ) as *mut Statement;
                let declaration_pos = (*for_info).parsing_result.descriptor.declaration_pos;
                Variable::set_initializer_position(VariableProxy::var(proxy), declaration_pos);
                ZoneList::<*mut Statement>::internal_Add_T_Zone_ptr_6ae47(
                    Block::statements(ignore_completion_block),
                    assignment_statement,
                    ParserBase_Parser::zone(this as *const ParserBase_Parser),
                );
                i = i.wrapping_add(1);
            }
            // Make statement: if (first == 1) { first = 0; } else { next; }
            if !next.is_null() {
                // Make compare expression: first == 1.
                let const1 = AstNodeFactory::NewSmiLiteral(
                    ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                    1,
                    kNoSourcePosition,
                ) as *mut Expression;
                let first_proxy = AstNodeFactory::NewVariableProxy(
                    ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                    first,
                    kNoSourcePosition,
                );
                let compare = AstNodeFactory::NewCompareOperation(
                    ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                    Token::kEq,
                    first_proxy as *mut Expression,
                    const1,
                    kNoSourcePosition,
                ) as *mut Expression;
                // Make statement: first = 0.
                let first_proxy = AstNodeFactory::NewVariableProxy(
                    ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                    first,
                    kNoSourcePosition,
                );
                let const0 = AstNodeFactory::NewSmiLiteral(
                    ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                    0,
                    kNoSourcePosition,
                ) as *mut Expression;
                let assignment = AstNodeFactory::NewAssignment(
                    ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                    Token::kAssign,
                    first_proxy as *mut Expression,
                    const0,
                    kNoSourcePosition,
                );
                let clear_first = AstNodeFactory::NewExpressionStatement(
                    ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                    assignment as *mut Expression,
                    kNoSourcePosition,
                ) as *mut Statement;
                let clear_first_or_next = AstNodeFactory::NewIfStatement(
                    ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                    compare,
                    clear_first,
                    next,
                    kNoSourcePosition,
                ) as *mut Statement;
                ZoneList::<*mut Statement>::internal_Add_T_Zone_ptr_6ae47(
                    Block::statements(ignore_completion_block),
                    clear_first_or_next,
                    ParserBase_Parser::zone(this as *const ParserBase_Parser),
                );
            }
            let flag = Self::NewTemporary(this, temp_name);
            // Make statement: flag = 1.
            let flag_proxy = AstNodeFactory::NewVariableProxy(
                ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                flag,
                kNoSourcePosition,
            );
            let const1 = AstNodeFactory::NewSmiLiteral(
                ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                1,
                kNoSourcePosition,
            ) as *mut Expression;
            let assignment = AstNodeFactory::NewAssignment(
                ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                Token::kAssign,
                flag_proxy as *mut Expression,
                const1,
                kNoSourcePosition,
            );
            let assignment_statement = AstNodeFactory::NewExpressionStatement(
                ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                assignment as *mut Expression,
                kNoSourcePosition,
            ) as *mut Statement;
            ZoneList::<*mut Statement>::internal_Add_T_Zone_ptr_6ae47(
                Block::statements(ignore_completion_block),
                assignment_statement,
                ParserBase_Parser::zone(this as *const ParserBase_Parser),
            );
            // Make statement: if (!cond) break.
            if !cond.is_null() {
                let stop = &raw mut (*AstNodeFactory::NewBreakStatement(
                    ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                    &raw mut (*outer_loop).base.base,
                    kNoSourcePosition,
                ))
                .base
                .base;
                let noop = AstNodeFactory::EmptyStatement(ParserBase_Parser::factory(this as *mut ParserBase_Parser))
                    as *mut Statement;
                ZoneList::<*mut Statement>::internal_Add_T_Zone_ptr_6ae47(
                    Block::statements(ignore_completion_block),
                    AstNodeFactory::NewIfStatement(
                        ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                        cond,
                        noop,
                        stop,
                        (*cond).base.position(),
                    ) as *mut Statement,
                    ParserBase_Parser::zone(this as *const ParserBase_Parser),
                );
            }
            ZoneList::<*mut Statement>::internal_Add_T_Zone_ptr_6ae47(
                Block::statements(inner_block),
                &raw mut (*ignore_completion_block).base.base,
                ParserBase_Parser::zone(this as *const ParserBase_Parser),
            );
            // Make cond expression for main loop: flag == 1.
            let const1 = AstNodeFactory::NewSmiLiteral(
                ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                1,
                kNoSourcePosition,
            ) as *mut Expression;
            let flag_proxy = AstNodeFactory::NewVariableProxy(
                ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                flag,
                kNoSourcePosition,
            );
            let flag_cond = AstNodeFactory::NewCompareOperation(
                ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                Token::kEq,
                flag_proxy as *mut Expression,
                const1,
                kNoSourcePosition,
            ) as *mut Expression;
            // Create chain of expressions "flag = 0, temp_x = x, ..."
            // Make expression: flag = 0.
            let flag_proxy = AstNodeFactory::NewVariableProxy(
                ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                flag,
                kNoSourcePosition,
            );
            let const0 = AstNodeFactory::NewSmiLiteral(
                ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                0,
                kNoSourcePosition,
            ) as *mut Expression;
            let mut compound_next = AstNodeFactory::NewAssignment(
                ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                Token::kAssign,
                flag_proxy as *mut Expression,
                const0,
                kNoSourcePosition,
            ) as *mut Expression;
            // Make the comma-separated list of temp_x = x assignments.
            let inner_var_proxy_pos =
                (*Scanner::location(ParserBase_Parser::scanner(this as *const ParserBase_Parser))).beg_pos;
            let mut i: i32 = 0;
            while i < ZoneList::<*const AstRawString>::length(&raw const (*for_info).bound_names) {
                let temp_proxy = AstNodeFactory::NewVariableProxy(
                    ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                    *ScopedList::<*mut Variable, *mut rt::c_void>::internal_at_i32_54f6f(&raw mut temps, i),
                    kNoSourcePosition,
                );
                let proxy = AstNodeFactory::NewVariableProxy(
                    ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                    *ScopedList::<*mut Variable, *mut rt::c_void>::internal_at_i32_54f6f(&raw mut inner_vars, i),
                    inner_var_proxy_pos,
                );
                let assignment = AstNodeFactory::NewAssignment(
                    ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                    Token::kAssign,
                    temp_proxy as *mut Expression,
                    proxy as *mut Expression,
                    kNoSourcePosition,
                );
                compound_next = AstNodeFactory::NewBinaryOperation(
                    ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                    Token::kComma,
                    compound_next,
                    assignment as *mut Expression,
                    kNoSourcePosition,
                ) as *mut Expression;
                i = i.wrapping_add(1);
            }
            let compound_next_statement = AstNodeFactory::NewExpressionStatement(
                ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                compound_next,
                kNoSourcePosition,
            ) as *mut Statement;
            // Make statement: labels: for (; flag == 1; flag = 0, temp_x = x)
            // Note that we reuse the original loop node, which retains its labels
            // and ensures that any break or continue statements in body point to
            // the right place.
            ForStatement::Initialize(
                loop_,
                std::ptr::null_mut::<Statement>(),
                flag_cond,
                compound_next_statement,
                body,
            );
            ZoneList::<*mut Statement>::internal_Add_T_Zone_ptr_6ae47(
                Block::statements(inner_block),
                &raw mut (*loop_).base.base.base,
                ParserBase_Parser::zone(this as *const ParserBase_Parser),
            );
            // Make statement: {{if (flag == 1) break;}}
            // Make compare expression: flag == 1.
            let const1 = AstNodeFactory::NewSmiLiteral(
                ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                1,
                kNoSourcePosition,
            ) as *mut Expression;
            let flag_proxy = AstNodeFactory::NewVariableProxy(
                ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                flag,
                kNoSourcePosition,
            );
            let compare = AstNodeFactory::NewCompareOperation(
                ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                Token::kEq,
                flag_proxy as *mut Expression,
                const1,
                kNoSourcePosition,
            ) as *mut Expression;
            let stop = &raw mut (*AstNodeFactory::NewBreakStatement(
                ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                &raw mut (*outer_loop).base.base,
                kNoSourcePosition,
            ))
            .base
            .base;
            let empty = AstNodeFactory::EmptyStatement(ParserBase_Parser::factory(this as *mut ParserBase_Parser))
                as *mut Statement;
            let if_flag_break = AstNodeFactory::NewIfStatement(
                ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                compare,
                stop,
                empty,
                kNoSourcePosition,
            ) as *mut Statement;
            ZoneList::<*mut Statement>::internal_Add_T_Zone_ptr_6ae47(
                Block::statements(inner_block),
                &raw mut (*Self::IgnoreCompletion(this, if_flag_break)).base.base,
                ParserBase_Parser::zone(this as *const ParserBase_Parser),
            );
            Block::set_scope(inner_block, inner_scope);
        }
        ForStatement::Initialize(
            outer_loop,
            std::ptr::null_mut::<Statement>(),
            std::ptr::null_mut::<Expression>(),
            std::ptr::null_mut::<Statement>(),
            &raw mut (*inner_block).base.base,
        );
        &raw mut (*outer_block).base.base
    }
}

impl ParserFormalParameters {
    pub unsafe fn ValidateDuplicate(this: *const Self, parser: *mut Parser) {
        if Self::has_duplicate(this) {
            ParserBase_Parser::internal_ReportMessageAt_Location_MessageTemplate_1246_e3ae4(
                parser as *mut ParserBase_Parser,
                (*this).duplicate_loc,
                message_template::kParamDupe,
            );
        }
    }

    pub unsafe fn ValidateStrictMode(this: *const Self, parser: *mut Parser) {
        if (*this).strict_error_loc.IsValid() {
            ParserBase_Parser::internal_ReportMessageAt_Location_MessageTemplate_1246_e3ae4(
                parser as *mut ParserBase_Parser,
                (*this).strict_error_loc,
                (*this).strict_error_message,
            );
        }
    }
}

impl Parser {
    pub unsafe fn AddArrowFunctionFormalParameters(
        this: *mut Self,
        parameters: *mut ParserFormalParameters,
        mut expr: *mut Expression,
        end_pos: i32,
    ) {
        // ArrowFunctionFormals ::
        //    Nary(Token::kComma, VariableProxy*, Tail)
        //    Binary(Token::kComma, NonTailArrowFunctionFormals, Tail)
        //    Tail
        // NonTailArrowFunctionFormals ::
        //    Binary(Token::kComma, NonTailArrowFunctionFormals, VariableProxy)
        //    VariableProxy
        // Tail ::
        //    VariableProxy
        //    Spread(VariableProxy)
        //
        // We need to visit the parameters in left-to-right order
        //

        // For the Nary case, we simply visit the parameters in a loop.
        if (*expr).base.IsNaryOperation() {
            let nary = AstNode::AsNaryOperation(expr as *mut AstNode);
            // The classifier has already run, so we know that the expression is a valid
            // arrow function formals production.
            // Each op position is the end position of the *previous* expr, with the
            // second (i.e. first "subsequent") op position being the end position of
            // the first child expression.
            let mut next = NaryOperation::first(nary);
            let mut i: usize = 0;
            while i < NaryOperation::subsequent_length(nary) {
                Self::AddArrowFunctionFormalParameters(
                    this,
                    parameters,
                    next,
                    NaryOperation::subsequent_op_position(nary, i),
                );
                next = NaryOperation::subsequent(nary, i);
                i = i.wrapping_add(1);
            }
            Self::AddArrowFunctionFormalParameters(this, parameters, next, end_pos);
            return;
        }
        // For the binary case, we recurse on the left-hand side of binary comma
        // expressions.
        if (*expr).base.IsBinaryOperation() {
            let binop = AstNode::AsBinaryOperation(expr as *mut AstNode);
            // The classifier has already run, so we know that the expression is a valid
            // arrow function formals production.
            let left = BinaryOperation::left(binop);
            let right = BinaryOperation::right(binop);
            let comma_pos = (*binop).base.base.position();
            Self::AddArrowFunctionFormalParameters(this, parameters, left, comma_pos);
            // LHS of comma expression should be unparenthesized.
            expr = right;
        }
        // Only the right-most expression may be a rest parameter.
        let is_rest = (*expr).base.IsSpread();
        if is_rest {
            expr = Spread::expression(AstNode::AsSpread(expr as *mut AstNode));
            (*parameters).base.has_rest = true;
        }
        let mut initializer: *mut Expression = std::ptr::null_mut::<Expression>();
        if (*expr).base.IsAssignment() {
            let assignment = AstNode::AsAssignment(expr as *mut AstNode);
            initializer = Assignment::value(assignment);
            expr = Assignment::target(assignment);
        }
        Self::AddFormalParameter(this, parameters, expr, initializer, end_pos, is_rest);
    }

    pub unsafe fn DeclareArrowFunctionFormalParameters(
        this: *mut Self,
        parameters: *mut ParserFormalParameters,
        expr: *mut Expression,
        params_loc: *const Scanner_Location,
    ) {
        if (*expr).base.IsEmptyParentheses() || ParserBase_Parser::has_error(this as *const ParserBase_Parser) {
            return;
        }
        Self::AddArrowFunctionFormalParameters(this, parameters, expr, (*params_loc).end_pos);
        // receiver
        if (*parameters).base.arity.wrapping_add(1) > Code::kMaxArguments {
            ParserBase_Parser::internal_ReportMessageAt_Location_MessageTemplate_1246_e3ae4(
                this as *mut ParserBase_Parser,
                *params_loc,
                message_template::kMalformedArrowFunParamList,
            );
            return;
        }
        Self::DeclareFormalParameters(this, parameters);
    }

    pub unsafe fn ReindexArrowFunctionFormalParameters(
        this: *mut Self,
        parameters: *mut ParserFormalParameters,
        scope: *const AllowReindexScope,
    ) {
        // Make space for the arrow function above the formal parameters.
        rt::local!(reindexer, AstFunctionLiteralIdReindexer);
        AstFunctionLiteralIdReindexer::ctor(reindexer, (*this).base.stack_limit_, 1);
        let _reindexer = rt::guard(reindexer);
        let mut begin_1 = ThreadedListBase_Parameter_EmptyBase::base_begin_1acd5(&raw mut (*parameters).params);
        let end_1 = ThreadedListBase_Parameter_EmptyBase::end(&raw mut (*parameters).params);
        while !begin_1.op_eq(end_1) {
            let p = *ThreadedListBase_Parameter_EmptyBase_Iterator_::op_deref(&raw mut begin_1);
            if !(*p).pattern.is_null() {
                AstFunctionLiteralIdReindexer::Reindex(reindexer, (*p).pattern, scope);
            }
            if !ParserFormalParameters_Parameter::initializer(p).is_null() {
                AstFunctionLiteralIdReindexer::Reindex(
                    reindexer,
                    ParserFormalParameters_Parameter::initializer(p),
                    scope,
                );
            }
            if AstTraversalVisitor::<AstFunctionLiteralIdReindexer>::HasStackOverflow(
                reindexer as *const AstTraversalVisitor<AstFunctionLiteralIdReindexer>,
            ) {
                AstTraversalVisitor::<AstFunctionLiteralIdReindexer>::ClearStackOverflow(
                    reindexer as *mut AstTraversalVisitor<AstFunctionLiteralIdReindexer>,
                );
                ParserBase_Parser::set_stack_overflow(this as *mut ParserBase_Parser);
                return;
            }
            ThreadedListBase_Parameter_EmptyBase_Iterator_::base_op_inc_bd89a(&raw mut begin_1);
        }
    }

    pub unsafe fn ReindexComputedMemberName(
        this: *mut Self,
        computed_name: *mut Expression,
        scope: *const AllowReindexScope,
    ) {
        // Make space for the member initializer function above the computed property
        // name.
        rt::local!(reindexer, AstFunctionLiteralIdReindexer);
        AstFunctionLiteralIdReindexer::ctor(reindexer, (*this).base.stack_limit_, 1);
        let _reindexer = rt::guard(reindexer);
        AstFunctionLiteralIdReindexer::Reindex(reindexer, computed_name, scope);
        if AstTraversalVisitor::<AstFunctionLiteralIdReindexer>::HasStackOverflow(
            reindexer as *const AstTraversalVisitor<AstFunctionLiteralIdReindexer>,
        ) {
            AstTraversalVisitor::<AstFunctionLiteralIdReindexer>::ClearStackOverflow(
                reindexer as *mut AstTraversalVisitor<AstFunctionLiteralIdReindexer>,
            );
            ParserBase_Parser::set_stack_overflow(this as *mut ParserBase_Parser);
        }
    }

    pub unsafe fn PrepareGeneratorVariables(this: *mut Self) {
        // Calling a generator returns a generator object.  That object is stored
        // in a temporary variable, a definition that is used by "yield"
        // expressions.
        DeclarationScope::DeclareGeneratorObjectVar(
            ParserBase_FunctionState::<Self, *mut BreakableStatement>::scope((*this).base.function_state_),
            AstValueFactory::dot_generator_object_string(ParserBase_Parser::ast_value_factory(
                this as *const ParserBase_Parser,
            )),
        );
    }

    pub unsafe fn ParseFunctionLiteral(
        this: *mut Self,
        mut function_name: *const AstRawString,
        function_name_location: Scanner_Location,
        function_name_validity: FunctionNameValidity,
        kind: FunctionKind,
        function_token_pos: i32,
        function_syntax_kind: FunctionSyntaxKind,
        mut language_mode: LanguageMode,
        arguments_for_wrapped_function: *mut ZoneList<*const AstRawString>,
    ) -> *mut FunctionLiteral {
        // Function ::
        //   '(' FormalParameterList? ')' '{' FunctionBody '}'
        //
        // Getter ::
        //   '(' ')' '{' FunctionBody '}'
        //
        // Setter ::
        //   '(' PropertySetParameterList ')' '{' FunctionBody '}'

        let is_wrapped = function_syntax_kind == function_syntax_kind::kWrapped;
        let pos: i32 = if function_token_pos == kNoSourcePosition {
            ParserBase_Parser::peek_position(this as *const ParserBase_Parser)
        } else {
            function_token_pos
        };
        // Anonymous functions were passed either the empty symbol or a null
        // handle as the function name.  Remember if we were passed a non-empty
        // handle to decide whether to invoke function name inference.
        let should_infer_name = function_name.is_null();
        // We want a non-null handle as the function name by default. We will handle
        // the "function does not have a shared name" case later.
        if should_infer_name {
            function_name =
                AstValueFactory::empty_string(ParserBase_Parser::ast_value_factory(this as *const ParserBase_Parser));
        }
        let compile_hint_position = ParserBase_Parser::peek_position(this as *const ParserBase_Parser);
        let mut eager_compile_hint: FunctionLiteral_EagerCompileHint =
            if ParserBase_FunctionState::<Self, *mut BreakableStatement>::next_function_is_likely_called(
                (*this).base.function_state_,
            ) || is_wrapped
                || (*this).parsing_dynamic_function_declaration_
                || ((*ParseInfo::flags(Self::info(this))).compile_hints_magic_enabled()
                    && Scanner::SawMagicCommentCompileHintsAll(ParserBase_Parser::scanner(
                        this as *const ParserBase_Parser,
                    )))
                || ((*ParseInfo::flags(Self::info(this))).compile_hints_per_function_magic_enabled()
                    && Scanner::HasPerFunctionCompileHint(
                        ParserBase_Parser::scanner(this as *const ParserBase_Parser),
                        compile_hint_position,
                    ))
            {
                FunctionLiteral::kShouldEagerCompile
            } else {
                ParserBase_Parser::default_eager_compile_hint(this as *const ParserBase_Parser)
            };
        // Determine if the function can be parsed lazily. Lazy parsing is
        // different from lazy compilation; we need to parse more eagerly than we
        // compile.

        // We can only parse lazily if we also compile lazily. The heuristics for lazy
        // compilation are:
        // - It must not have been prohibited by the caller to Parse (some callers
        //   need a full AST).
        // - The outer scope must allow lazy compilation of inner functions.
        // - The function mustn't be a function expression with an open parenthesis
        //   before; we consider that a hint that the function will be called
        //   immediately, and it would be a waste of time to make it lazily
        //   compiled.
        // These are all things we can know at this point, without looking at the
        // function itself.

        // We separate between lazy parsing top level functions and lazy parsing inner
        // functions, because the latter needs to do more work. In particular, we need
        // to track unresolved variables to distinguish between these cases:
        // (function foo() {
        //   bar = function() { return 1; }
        //  })();
        // and
        // (function foo() {
        //   var a = 1;
        //   bar = function() { return a; }
        //  })();

        // Now foo will be parsed eagerly and compiled eagerly (optimization: assume
        // parenthesis before the function means that it will be called
        // immediately). bar can be parsed lazily, but we need to parse it in a mode
        // that tracks unresolved variables.
        eager_compile_hint = Self::GetEmbedderCompileHint(this, eager_compile_hint, compile_hint_position);
        let is_lazy = eager_compile_hint == FunctionLiteral::kShouldLazyCompile;
        let is_top_level = Self::AllowsLazyParsingWithoutUnresolvedVariables(this);
        let is_eager_top_level_function = !is_lazy && is_top_level;
        let mut timer = ElapsedTimer::new();
        if (*v8_flags.p()).log_function_events.to_bool() {
            ElapsedTimer::Start(&raw mut timer);
        }
        // Determine whether we can lazy parse the inner function. Lazy compilation
        // has to be enabled, which is either forced by overall parse flags or via a
        // ScopedModification.
        let can_preparse = Self::parse_lazily(this);
        // Determine whether we can post any parallel compile tasks. Preparsing must
        // be possible, there has to be a dispatcher, and the character stream must be
        // cloneable.
        let can_post_parallel_task = can_preparse
            && !ParseInfo::dispatcher(Self::info(this)).is_null()
            && Utf16CharacterStream::can_be_cloned_for_parallel_access(Scanner::stream(ParserBase_Parser::scanner(
                this as *const ParserBase_Parser,
            )));
        // If parallel compile tasks are enabled, and this isn't a re-parse, enable
        // parallel compile for the subset of functions as defined by flags.
        let mut should_post_parallel_task = can_post_parallel_task
            && !(*ParserBase_Parser::flags(this as *const ParserBase_Parser)).is_reparse()
            && ((is_eager_top_level_function
                && (*ParserBase_Parser::flags(this as *const ParserBase_Parser))
                    .post_parallel_compile_tasks_for_eager_toplevel())
                || (is_lazy
                    && (*ParserBase_Parser::flags(this as *const ParserBase_Parser))
                        .post_parallel_compile_tasks_for_lazy()));
        // Determine whether we should lazy parse the inner function. This will be
        // when either the function is lazy by inspection, or when we force it to be
        // preparsed now so that we can then post a parallel full parse & compile task
        // for it.
        let should_preparse = can_preparse && (is_lazy || should_post_parallel_task);
        let mut body = ScopedList::<*mut Statement, *mut rt::c_void>::new(ParserBase_Parser::pointer_buffer(
            this as *mut ParserBase_Parser,
        ));
        let _body = rt::guard(&raw mut body);
        let mut expected_property_count: i32 = 0;
        let mut suspend_count: i32 = -1;
        let mut num_parameters: i32 = -1;
        let mut function_length: i32 = -1;
        let mut has_duplicate_parameters = false;
        let function_literal_id = ParserBase_Parser::GetNextInfoId(this as *mut ParserBase_Parser);
        let mut produced_preparse_data: *mut ProducedPreparseData = std::ptr::null_mut::<ProducedPreparseData>();
        // Inner functions will be parsed using a temporary Zone. After parsing, we
        // will migrate unresolved variable into a Scope in the main Zone.
        let parse_zone: *mut Zone = if should_preparse {
            &raw mut (*this).preparser_zone_
        } else {
            ParserBase_Parser::zone(this as *const ParserBase_Parser)
        };
        // This Scope lives in the main zone. We'll migrate data into that zone later.
        let scope = ParserBase_Parser::NewFunctionScope(this as *const ParserBase_Parser, kind, parse_zone);
        Self::SetLanguageMode(this, scope as *mut Scope, language_mode);
        if function_syntax_kind == function_syntax_kind::kDeclaration {
            if (*ParserBase_Parser::flags(this as *const ParserBase_Parser)).is_reparse()
                && !(*ParserBase_Parser::flags(this as *const ParserBase_Parser)).is_toplevel()
                && Scope::outer_scope(scope as *const Scope) == (*this).base.original_scope_
            {
                Scope::set_is_hoisted_in_context(
                    scope as *mut Scope,
                    (*ParserBase_Parser::flags(this as *const ParserBase_Parser)).is_hoisted_in_context(),
                );
            } else {
                Scope::set_is_hoisted_in_context(scope as *mut Scope, true);
            }
        }
        if is_wrapped {
            Scope::set_is_wrapped_function(scope as *mut Scope);
        }
        if !is_wrapped && !ParserBase_Parser::Check(this as *mut ParserBase_Parser, Token::kLeftParen) {
            ParserBase_Parser::internal_ReportUnexpectedToken_Value_e5b43(
                this as *mut ParserBase_Parser,
                ParserBase_Parser::Next(this as *mut ParserBase_Parser),
            );
            return std::ptr::null_mut::<FunctionLiteral>();
        }
        Scope::set_start_position(scope as *mut Scope, ParserBase_Parser::position(this as *const ParserBase_Parser));
        // Eager or lazy parse? If is_lazy_top_level_function, we'll parse
        // lazily. We'll call SkipFunction, which may decide to
        // abort lazy parsing if it suspects that wasn't a good idea. If so (in
        // which case the parser is expected to have backtracked), or if we didn't
        // try to lazy parse in the first place, we'll have to parse eagerly.
        let did_preparse_successfully = should_preparse
            && Self::SkipFunction(
                this,
                function_literal_id,
                function_name,
                kind,
                function_syntax_kind,
                scope,
                &raw mut num_parameters,
                &raw mut function_length,
                &raw mut produced_preparse_data,
            );
        if !did_preparse_successfully {
            // If skipping aborted, it rewound the scanner until before the lparen.
            // Consume it in that case.
            if should_preparse {
                ParserBase_Parser::Consume(this as *mut ParserBase_Parser, Token::kLeftParen);
            }
            should_post_parallel_task = false;
            Self::ParseFunction_ScopedList_Statement_ptr_void_ptr_ptr(
                this,
                &raw mut body,
                function_name,
                pos,
                kind,
                function_syntax_kind,
                scope,
                &raw mut num_parameters,
                &raw mut function_length,
                &raw mut has_duplicate_parameters,
                &raw mut expected_property_count,
                &raw mut suspend_count,
                arguments_for_wrapped_function,
            );
            if should_preparse {
                rt::check!(ParserBase_Parser::has_error(this as *const ParserBase_Parser), V8_Fatal, c"has_error()");
                return std::ptr::null_mut::<FunctionLiteral>();
            }
        }
        if (*v8_flags.p()).log_function_events.to_bool() {
            let ms = TimeDelta::InMillisecondsF(&ElapsedTimer::Elapsed(&raw const timer));
            let event_name: *const i8 = if should_preparse {
                if is_top_level { c"preparse-no-resolution".as_ptr() } else { c"preparse-resolution".as_ptr() }
            } else {
                c"full-parse".as_ptr()
            };
            V8FileLogger::FunctionEvent_i8_ptr(
                (*this).base.v8_file_logger_,
                event_name,
                (*ParserBase_Parser::flags(this as *const ParserBase_Parser)).script_id(),
                ms,
                Scope::start_position(scope as *const Scope),
                Scope::end_position(scope as *const Scope),
                AstRawString::raw_data(function_name) as *const i8,
                AstRawString::byte_length(function_name) as usize,
                AstRawString::is_one_byte(function_name),
            );
        }
        // Validate function name. We can do this only after parsing the function,
        // since the function can declare itself strict.
        language_mode = Scope::language_mode(scope as *const Scope);
        ParserBase_Parser::CheckFunctionName(
            this as *mut ParserBase_Parser,
            language_mode,
            function_name,
            function_name_validity,
            &raw const function_name_location,
        );
        if is_strict(language_mode) {
            ParserBase_Parser::internal_CheckStrictOctalLiteral_i32_i32_730b1(
                this as *mut ParserBase_Parser,
                Scope::start_position(scope as *const Scope),
                Scope::end_position(scope as *const Scope),
            );
        }
        let duplicate_parameters: FunctionLiteral_ParameterFlag = if has_duplicate_parameters {
            FunctionLiteral::kHasDuplicateParameters
        } else {
            FunctionLiteral::kNoDuplicateParameters
        };
        // Note that the FunctionLiteral needs to be created in the main Zone again.
        let function_literal = AstNodeFactory::NewFunctionLiteral(
            ParserBase_Parser::factory(this as *mut ParserBase_Parser),
            function_name,
            scope,
            &raw const body,
            expected_property_count,
            num_parameters,
            function_length,
            duplicate_parameters,
            function_syntax_kind,
            eager_compile_hint,
            pos,
            true,
            function_literal_id,
            produced_preparse_data,
        );
        FunctionLiteral::set_function_token_position(function_literal, function_token_pos);
        FunctionLiteral::set_suspend_count(function_literal, suspend_count);
        Self::RecordFunctionLiteralSourceRange(this, function_literal);
        if should_post_parallel_task && !ParserBase_Parser::has_error(this as *const ParserBase_Parser) {
            FunctionLiteral::set_should_parallel_compile(function_literal);
        }
        if should_infer_name {
            FuncNameInferrer::AddFunction(&raw mut (*this).base.fni_, function_literal);
        }
        function_literal
    }

    /// Skip over a lazy function, either using cached data if we have it, or
    /// by parsing the function with PreParser. Consumes the ending }.
    /// In case the preparser detects an error it cannot identify, it resets the
    /// scanner- and preparser state to the initial one, before PreParsing the
    /// function.
    /// SkipFunction returns true if it correctly parsed the function, including
    /// cases where we detect an error. It returns false, if we needed to stop
    /// parsing or could not identify an error correctly, meaning the caller needs
    /// to fully reparse. In this case it resets the scanner and preparser state.
    pub unsafe fn SkipFunction(
        this: *mut Self,
        function_literal_id: i32,
        function_name: *const AstRawString,
        kind: FunctionKind,
        function_syntax_kind: FunctionSyntaxKind,
        function_scope: *mut DeclarationScope,
        num_parameters: *mut i32,
        function_length: *mut i32,
        produced_preparse_data: *mut *mut ProducedPreparseData,
    ) -> bool {
        rt::local!(function_state, ParserBase_FunctionState<Self, *mut BreakableStatement>);
        ParserBase_FunctionState::<Self, *mut BreakableStatement>::ctor(
            function_state,
            &raw mut (*this).base.function_state_,
            &raw mut (*this).base.scope_,
            function_scope,
        );
        let _function_state = rt::guard(function_state);
        DeclarationScope::set_zone(function_scope, &raw mut (*this).preparser_zone_);
        // FIXME(marja): There are 2 ways to skip functions now. Unify them.
        if !(*this).consumed_preparse_data_.is_null() {
            let mut end_position: i32 = 0;
            let mut language_mode = false;
            let mut num_inner_infos: i32 = 0;
            let mut uses_super_property = false;
            if ParserBase_Parser::stack_overflow(this as *const ParserBase_Parser) {
                return true;
            }
            {
                rt::local!(unparked_scope, UnparkedScopeIfOnBackground);
                UnparkedScopeIfOnBackground::ctor_LocalIsolate_ptr(unparked_scope, (*this).local_isolate_);
                let _unparked_scope = rt::guard(unparked_scope);
                *produced_preparse_data = ((**((*this).consumed_preparse_data_
                    as *const *const ConsumedPreparseData_vtable))
                    .GetDataForSkippableFunction)(
                    (*this).consumed_preparse_data_,
                    ParserBase_Parser::main_zone(this as *const ParserBase_Parser),
                    Scope::start_position(function_scope as *const Scope),
                    &raw mut end_position,
                    num_parameters,
                    function_length,
                    &raw mut num_inner_infos,
                    &raw mut uses_super_property,
                    &raw mut language_mode,
                );
            }
            Scope::SetMustUsePreparseData(Scope::outer_scope(function_scope as *const Scope));
            DeclarationScope::set_is_skipped_function(function_scope, true);
            Scope::set_end_position(function_scope as *mut Scope, end_position);
            Scanner::SeekForward(
                ParserBase_Parser::scanner(this as *const ParserBase_Parser),
                end_position.wrapping_sub(1),
            );
            ParserBase_Parser::internal_Expect_Value_7bf6b(this as *mut ParserBase_Parser, Token::kRightBrace);
            Self::SetLanguageMode(this, function_scope as *mut Scope, language_mode);
            if uses_super_property {
                DeclarationScope::RecordSuperPropertyUsage(function_scope);
            }
            ParserBase_Parser::SkipInfos(this as *mut ParserBase_Parser, num_inner_infos);
            DeclarationScope::ResetAfterPreparsing(function_scope, (*this).base.ast_value_factory_, false);
            return true;
        }
        let mut bookmark = Scanner_BookmarkScope::new(ParserBase_Parser::scanner(this as *const ParserBase_Parser));
        Scanner_BookmarkScope::Set(&raw mut bookmark, Scope::start_position(function_scope as *const Scope) as usize);
        let mut unresolved_private_tail =
            ThreadedListBase_Iterator_::<VariableProxy, VariableProxy_UnresolvedNext>::new();
        rt::local!(private_name_scope_iter, PrivateNameScopeIterator);
        PrivateNameScopeIterator::ctor(private_name_scope_iter, function_scope as *mut Scope);
        if !PrivateNameScopeIterator::Done(private_name_scope_iter) {
            unresolved_private_tail =
                ClassScope::GetUnresolvedPrivateNameTail(PrivateNameScopeIterator::GetScope(private_name_scope_iter));
        }
        // With no cached data, we partially parse the function, without building an
        // AST. This gathers the data needed to build a lazy function.
        ParserBase_PreParser::set_max_drift(
            Self::reusable_preparser(this) as *mut ParserBase_PreParser,
            ParserBase_Parser::max_drift(this as *const ParserBase_Parser),
        );
        let result = PreParser::PreParseFunction(
            Self::reusable_preparser(this),
            function_literal_id,
            function_name,
            kind,
            function_syntax_kind,
            function_scope,
            &raw mut (*this).use_counts_ as *mut i32,
            produced_preparse_data,
        );
        if result == PreParser::kPreParseStackOverflow {
            // Propagate stack overflow.
            ParserBase_Parser::set_stack_overflow(this as *mut ParserBase_Parser);
        } else if PendingCompilationErrorHandler::has_error_unidentifiable_by_preparser(
            ParserBase_Parser::pending_error_handler(this as *mut ParserBase_Parser),
        ) {
            // Make sure we don't re-preparse inner functions of the aborted function.
            // The error might be in an inner function.
            (*this).allow_lazy_ = false;
            (*this).mode_ = Self::PARSE_EAGERLY;
            // If we encounter an error that the preparser can not identify we reset to
            // the state before preparsing. The caller may then fully parse the function
            // to identify the actual error.
            Scanner_BookmarkScope::Apply(&raw mut bookmark);
            if !PrivateNameScopeIterator::Done(private_name_scope_iter) {
                ClassScope::ResetUnresolvedPrivateNameTail(
                    PrivateNameScopeIterator::GetScope(private_name_scope_iter),
                    unresolved_private_tail,
                );
            }
            DeclarationScope::ResetAfterPreparsing(function_scope, (*this).base.ast_value_factory_, true);
            PendingCompilationErrorHandler::clear_unidentifiable_error(ParserBase_Parser::pending_error_handler(
                this as *mut ParserBase_Parser,
            ));
            return false;
        } else if !PendingCompilationErrorHandler::has_pending_error(ParserBase_Parser::pending_error_handler(
            this as *mut ParserBase_Parser,
        )) {
            ParserBase_Parser::set_allow_eval_cache(
                this as *mut ParserBase_Parser,
                ParserBase_PreParser::allow_eval_cache(Self::reusable_preparser(this) as *const ParserBase_PreParser),
            );
            let logger = PreParser::logger(Self::reusable_preparser(this));
            Scope::set_end_position(function_scope as *mut Scope, (*logger).end());
            ParserBase_Parser::internal_Expect_Value_7bf6b(this as *mut ParserBase_Parser, Token::kRightBrace);
            (*this).total_preparse_skipped_ = (*this).total_preparse_skipped_.wrapping_add(
                Scope::end_position(function_scope as *const Scope)
                    .wrapping_sub(Scope::start_position(function_scope as *const Scope)),
            );
            *num_parameters = (*logger).num_parameters();
            *function_length = (*logger).function_length();
            ParserBase_Parser::SkipInfos(this as *mut ParserBase_Parser, (*logger).num_inner_infos());
            if !PrivateNameScopeIterator::Done(private_name_scope_iter) {
                ClassScope::MigrateUnresolvedPrivateNameTail(
                    PrivateNameScopeIterator::GetScope(private_name_scope_iter),
                    ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                    unresolved_private_tail,
                );
            }
            DeclarationScope::AnalyzePartially(
                function_scope,
                this,
                ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                ParserBase_Parser::MaybeParsingArrowhead(this as *const ParserBase_Parser),
            );
        }
        true
    }

    pub unsafe fn BuildParameterInitializationBlock(
        this: *mut Self,
        parameters: *const ParserFormalParameters,
    ) -> *mut Block {
        let mut init_statements = ScopedList::<*mut Statement, *mut rt::c_void>::new(
            ParserBase_Parser::pointer_buffer(this as *mut ParserBase_Parser),
        );
        let _init_statements = rt::guard(&raw mut init_statements);
        let mut index: i32 = 0;
        let mut begin_1 = ThreadedListBase_Parameter_EmptyBase::begin_const(&raw const (*parameters).params);
        let end_1 = ThreadedListBase_Parameter_EmptyBase::end_const(&raw const (*parameters).params);
        while !begin_1.op_eq(end_1) {
            {
                let parameter = begin_1.op_deref();
                let mut initial_value = AstNodeFactory::NewVariableProxy(
                    ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                    DeclarationScope::parameter((*parameters).base.scope, index),
                    kNoSourcePosition,
                ) as *mut Expression;
                if !ParserFormalParameters_Parameter::initializer(parameter).is_null() {
                    // IS_UNDEFINED($param) ? initializer : $param

                    let condition = AstNodeFactory::NewCompareOperation(
                        ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                        Token::kEqStrict,
                        AstNodeFactory::NewVariableProxy(
                            ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                            DeclarationScope::parameter((*parameters).base.scope, index),
                            kNoSourcePosition,
                        ) as *mut Expression,
                        AstNodeFactory::NewUndefinedLiteral(
                            ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                            kNoSourcePosition,
                        ) as *mut Expression,
                        kNoSourcePosition,
                    );
                    initial_value = AstNodeFactory::NewConditional(
                        ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                        condition as *mut Expression,
                        ParserFormalParameters_Parameter::initializer(parameter),
                        initial_value,
                        kNoSourcePosition,
                    ) as *mut Expression;
                }
                let _block_state = rt::scoped(ParserBase_BlockState::<Self>::new_Scope_ptr_ptr(
                    &raw mut (*this).base.scope_,
                    Scope::AsDeclarationScope(ParserBase_Parser::scope(this as *const ParserBase_Parser)) as *mut Scope,
                ));
                let decl = ParserBase_DeclarationParsingResult_Declaration::<Self, *mut Expression>::new(
                    (*parameter).pattern,
                    initial_value,
                );
                Self::InitializeVariables(this, &raw mut init_statements, PARAMETER_VARIABLE, &raw const decl);
                index = index.wrapping_add(1);
            }
            ThreadedListBase_Parameter_EmptyBase_ConstIterator::base_op_inc_b028b(&raw mut begin_1);
        }
        AstNodeFactory::NewParameterInitializationBlock(
            ParserBase_Parser::factory(this as *mut ParserBase_Parser),
            &raw const init_statements,
        )
    }

    pub unsafe fn BuildInitialYield(this: *mut Self, pos: i32, kind: FunctionKind) -> *mut Expression {
        let yield_result = AstNodeFactory::NewVariableProxy(
            ParserBase_Parser::factory(this as *mut ParserBase_Parser),
            DeclarationScope::generator_object_var(ParserBase_FunctionState::<Self, *mut BreakableStatement>::scope(
                (*this).base.function_state_,
            )),
            kNoSourcePosition,
        ) as *mut Expression;
        // The position of the yield is important for reporting the exception
        // caused by calling the .throw method on a generator suspended at the
        // initial yield (i.e. right after generator instantiation).
        ParserBase_FunctionState::<Self, *mut BreakableStatement>::AddSuspend((*this).base.function_state_);
        AstNodeFactory::NewYield(
            ParserBase_Parser::factory(this as *mut ParserBase_Parser),
            yield_result,
            Scope::start_position(ParserBase_Parser::scope(this as *const ParserBase_Parser)),
            Suspend::kOnExceptionThrow,
        ) as *mut Expression
    }

    pub unsafe fn ParseFunction_ScopedList_Statement_ptr_void_ptr_ptr(
        this: *mut Self,
        body: *mut ScopedList<*mut Statement, *mut rt::c_void>,
        function_name: *const AstRawString,
        pos: i32,
        kind: FunctionKind,
        function_syntax_kind: FunctionSyntaxKind,
        function_scope: *mut DeclarationScope,
        num_parameters: *mut i32,
        function_length: *mut i32,
        has_duplicate_parameters: *mut bool,
        expected_property_count: *mut i32,
        suspend_count: *mut i32,
        arguments_for_wrapped_function: *mut ZoneList<*const AstRawString>,
    ) {
        let _function_parsing_scope =
            rt::scoped(ParserBase_FunctionParsingScope::<Self, ParserTypes_Parser>::new(this));
        let _mode_scope = rt::scoped(ScopedModification::<Parser_Mode>::new(
            &raw mut (*this).mode_,
            if (*this).allow_lazy_ { Self::PARSE_LAZILY } else { Self::PARSE_EAGERLY },
        ));
        rt::local!(function_state, ParserBase_FunctionState<Self, *mut BreakableStatement>);
        ParserBase_FunctionState::<Self, *mut BreakableStatement>::ctor(
            function_state,
            &raw mut (*this).base.function_state_,
            &raw mut (*this).base.scope_,
            function_scope,
        );
        let _function_state = rt::guard(function_state);
        let is_wrapped = function_syntax_kind == function_syntax_kind::kWrapped;
        let expected_parameters_end_pos = (*this).parameters_end_pos_;
        if (*this).parsing_dynamic_function_declaration_ {
            // This is the first function encountered in a CreateDynamicFunction eval.
            (*this).parameters_end_pos_ = kNoSourcePosition;
            (*this).parsing_dynamic_function_declaration_ = false;
            // The function name should have been ignored, giving us the empty string
            // here.
        }
        rt::local!(formals, ParserFormalParameters);
        ParserFormalParameters::ctor(formals, function_scope);
        {
            rt::local!(formals_scope, ParameterDeclarationParsingScope<ParserTypes_Parser, Self>);
            ParameterDeclarationParsingScope::<ParserTypes_Parser, Self>::ctor(formals_scope, this);
            let _formals_scope = rt::guard(formals_scope);
            if is_wrapped {
                // For a function implicitly wrapped in function header and footer, the
                // function arguments are provided separately to the source, and are
                // declared directly here.
                for arg in rt::values(
                    ZoneList::<*const AstRawString>::begin(arguments_for_wrapped_function),
                    ZoneList::<*const AstRawString>::end(arguments_for_wrapped_function),
                ) {
                    let is_rest = false;
                    let argument = Self::ExpressionFromIdentifier(
                        this,
                        arg,
                        kNoSourcePosition,
                        StrongAlias::<InferNameTag, bool>::base_new_T_68e01(true),
                    ) as *mut Expression;
                    Self::AddFormalParameter(
                        this,
                        formals,
                        argument,
                        std::ptr::null_mut::<Expression>(),
                        kNoSourcePosition,
                        is_rest,
                    );
                }
                Self::DeclareFormalParameters(this, formals);
            } else {
                // For a regular function, the function arguments are parsed from source.
                ParserBase_Parser::ParseFormalParameterList(this as *mut ParserBase_Parser, formals);
                if expected_parameters_end_pos != kNoSourcePosition {
                    // Check for '(' or ')' shenanigans in the parameter string for dynamic
                    // functions.
                    let position = ParserBase_Parser::peek_position(this as *const ParserBase_Parser);
                    if position < expected_parameters_end_pos {
                        ParserBase_Parser::internal_ReportMessageAt_Location_MessageTemplate_1246_e3ae4(
                            this as *mut ParserBase_Parser,
                            Scanner_Location::new_i32(position, position.wrapping_add(1)),
                            message_template::kArgStringTerminatesParametersEarly,
                        );
                        return;
                    } else if position > expected_parameters_end_pos {
                        ParserBase_Parser::internal_ReportMessageAt_Location_MessageTemplate_1246_e3ae4(
                            this as *mut ParserBase_Parser,
                            Scanner_Location::new_i32(
                                expected_parameters_end_pos.wrapping_sub(2),
                                expected_parameters_end_pos,
                            ),
                            message_template::kUnexpectedEndOfArgString,
                        );
                        return;
                    }
                }
                ParserBase_Parser::internal_Expect_Value_7bf6b(this as *mut ParserBase_Parser, Token::kRightParen);
                let formals_end_position = ParserBase_Parser::end_position(this as *const ParserBase_Parser);
                ParserBase_Parser::internal_CheckArityRestrictions_i32_FunctionKind_bool_i32_i32_fc8dd(
                    this as *mut ParserBase_Parser,
                    (*formals).base.arity,
                    kind,
                    (*formals).base.has_rest,
                    Scope::start_position(function_scope as *const Scope),
                    formals_end_position,
                );
                ParserBase_Parser::internal_Expect_Value_7bf6b(this as *mut ParserBase_Parser, Token::kLeftBrace);
            }
            (*formals).duplicate_loc =
                *ParameterDeclarationParsingScope::<ParserTypes_Parser, Self>::duplicate_location(formals_scope);
        }
        *num_parameters = FormalParametersBase::num_parameters(formals as *const FormalParametersBase);
        *function_length = (*formals).base.function_length;
        ParserBase_Parser::ParseFunctionBody(
            this as *mut ParserBase_Parser,
            body,
            function_name,
            pos,
            formals,
            kind,
            function_syntax_kind,
            parser_base_function_body_type::kBlock,
        );
        *has_duplicate_parameters = ParserFormalParameters::has_duplicate(formals);
        *expected_property_count =
            ParserBase_FunctionState::<Self, *mut BreakableStatement>::expected_property_count(function_state);
        *suspend_count = ParserBase_FunctionState::<Self, *mut BreakableStatement>::suspend_count(function_state);
    }

    pub unsafe fn DeclareClassVariable(
        this: *mut Self,
        scope: *mut ClassScope,
        name: *const AstRawString,
        class_info: *mut ParserBase_Parser_ClassInfo,
        class_token_pos: i32,
    ) {
        // Declare a special class variable for anonymous classes with the dot
        // if we need to save it for static private method access.
        let class_variable = ClassScope::DeclareClassVariable(
            scope,
            ParserBase_Parser::ast_value_factory(this as *const ParserBase_Parser),
            name,
            class_token_pos,
        );
        let declaration = AstNodeFactory::NewVariableDeclaration(
            ParserBase_Parser::factory(this as *mut ParserBase_Parser),
            class_token_pos,
        ) as *mut Declaration;
        ThreadedListBase_Declaration_EmptyBase::Add_Declaration_ptr(
            Scope::declarations(scope as *mut Scope),
            declaration,
        );
        Declaration::set_var(declaration, class_variable);
    }

    pub unsafe fn CreateSyntheticContextVariableProxy(
        this: *mut Self,
        scope: *mut ClassScope,
        class_info: *mut ParserBase_Parser_ClassInfo,
        name: *const AstRawString,
        is_static: bool,
    ) -> *mut VariableProxy {
        if Scope::from_scope_info(scope as *const Scope) {
            let declaration_scope: *mut DeclarationScope =
                if is_static { (*class_info).static_elements_scope } else { (*class_info).instance_members_scope };
            return Scope::NewUnresolved(
                declaration_scope as *mut Scope,
                AstNodeFactory::ast_node_factory(ParserBase_Parser::factory(this as *mut ParserBase_Parser)),
                name,
                ParserBase_Parser::position(this as *const ParserBase_Parser),
                NORMAL_VARIABLE,
            );
        }
        let proxy = Self::DeclareBoundVariable(this, name, variable_mode::kConst, kNoSourcePosition);
        Variable::ForceContextAllocation(VariableProxy::var(proxy));
        proxy
    }

    pub unsafe fn CreatePrivateNameVariable(
        this: *mut Self,
        scope: *mut ClassScope,
        mode: VariableMode,
        is_static_flag: IsStaticFlag,
        name: *const AstRawString,
    ) -> *mut VariableProxy {
        let begin = ParserBase_Parser::position(this as *const ParserBase_Parser);
        let end = ParserBase_Parser::end_position(this as *const ParserBase_Parser);
        let mut was_added = false;
        let var = ClassScope::DeclarePrivateName(scope, name, mode, is_static_flag, &raw mut was_added);
        if !was_added {
            let loc = Scanner_Location::new_i32(begin, end);
            ParserBase_Parser::internal_ReportMessageAt_const_AstRawString_ptr_Location_MessageTemplate_AstRawString_ptr_ref_1_ec334(this as *mut ParserBase_Parser, loc, message_template::kVarRedeclaration, Variable::raw_name(var));
        }
        AstNodeFactory::NewVariableProxy(ParserBase_Parser::factory(this as *mut ParserBase_Parser), var, begin)
    }

    pub unsafe fn AddInstanceFieldOrStaticElement(
        this: *mut Self,
        property: *mut ClassLiteralProperty,
        class_info: *mut ParserBase_Parser_ClassInfo,
        is_static: bool,
    ) {
        if is_static {
            ZoneList::<*mut ClassLiteralStaticElement>::internal_Add_T_Zone_ptr_6ae47(
                (*class_info).static_elements,
                AstNodeFactory::NewClassLiteralStaticElement_ClassLiteralProperty_ptr(
                    ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                    property,
                ),
                ParserBase_Parser::zone(this as *const ParserBase_Parser),
            );
            return;
        }
        ZoneList::<*mut ClassLiteralProperty>::internal_Add_T_Zone_ptr_6ae47(
            (*class_info).instance_fields,
            property,
            ParserBase_Parser::zone(this as *const ParserBase_Parser),
        );
    }

    pub unsafe fn DeclarePublicClassField(
        this: *mut Self,
        scope: *mut ClassScope,
        property: *mut ClassLiteralProperty,
        is_static: bool,
        is_computed_name: bool,
        class_info: *mut ParserBase_Parser_ClassInfo,
    ) {
        Self::AddInstanceFieldOrStaticElement(this, property, class_info, is_static);
        if is_computed_name {
            // We create a synthetic variable name here so that scope
            // analysis doesn't dedupe the vars.
            let name = ParserBase_Parser::ClassFieldVariableName(
                this as *mut ParserBase_Parser,
                ParserBase_Parser::ast_value_factory(this as *const ParserBase_Parser),
                (*class_info).computed_field_count,
            );
            let proxy = Self::CreateSyntheticContextVariableProxy(this, scope, class_info, name, is_static);
            ClassLiteralProperty::set_computed_name_proxy(property, proxy);
            ZoneList::<*mut ClassLiteralProperty>::internal_Add_T_Zone_ptr_6ae47(
                (*class_info).public_members,
                property,
                ParserBase_Parser::zone(this as *const ParserBase_Parser),
            );
        }
    }

    pub unsafe fn DeclarePrivateClassMember(
        this: *mut Self,
        scope: *mut ClassScope,
        property_name: *const AstRawString,
        property: *mut ClassLiteralProperty,
        kind: ClassLiteralProperty_Kind,
        is_static: bool,
        class_info: *mut ParserBase_Parser_ClassInfo,
    ) {
        if kind == ClassLiteralProperty::FIELD || kind == ClassLiteralProperty::AUTO_ACCESSOR {
            Self::AddInstanceFieldOrStaticElement(this, property, class_info, is_static);
        }
        ZoneList::<*mut ClassLiteralProperty>::internal_Add_T_Zone_ptr_6ae47(
            (*class_info).private_members,
            property,
            ParserBase_Parser::zone(this as *const ParserBase_Parser),
        );
        let proxy: *mut VariableProxy;
        if Scope::from_scope_info(scope as *const Scope) {
            rt::local!(private_name_scope_iter, PrivateNameScopeIterator);
            PrivateNameScopeIterator::ctor(private_name_scope_iter, scope as *mut Scope);
            proxy = Self::ExpressionFromPrivateName(
                this,
                private_name_scope_iter,
                property_name,
                ParserBase_Parser::position(this as *const ParserBase_Parser),
            );
        } else {
            proxy = Self::CreatePrivateNameVariable(
                this,
                scope,
                ParserBase_Parser::GetVariableMode(this as *mut ParserBase_Parser, kind),
                if is_static { is_static_flag::kStatic } else { is_static_flag::kNotStatic },
                property_name,
            );
            let mut pos = (*(*property).base.value()).base.position();
            if pos == kNoSourcePosition {
                pos = (*(*property).base.key()).base.position();
            }
            Variable::set_initializer_position(VariableProxy::var(proxy), pos);
        }
        ClassLiteralProperty::SetPrivateNameProxy(property, proxy);
    }

    /// This method declares a property of the given class.  It updates the
    /// following fields of class_info, as appropriate:
    ///   - constructor
    ///   - properties
    pub unsafe fn DeclarePublicClassMethod(
        this: *mut Self,
        class_name: *const AstRawString,
        property: *mut ClassLiteralProperty,
        is_constructor: bool,
        class_info: *mut ParserBase_Parser_ClassInfo,
    ) {
        if is_constructor {
            (*class_info).constructor = AstNode::AsFunctionLiteral((*property).base.value() as *mut AstNode);
            FunctionLiteral::set_raw_name(
                (*class_info).constructor,
                if !class_name.is_null() {
                    AstValueFactory::NewConsString_AstRawString_ptr(
                        ParserBase_Parser::ast_value_factory(this as *const ParserBase_Parser),
                        class_name,
                    )
                } else {
                    std::ptr::null_mut::<AstConsString>()
                },
            );
            return;
        }
        ZoneList::<*mut ClassLiteralProperty>::internal_Add_T_Zone_ptr_6ae47(
            (*class_info).public_members,
            property,
            ParserBase_Parser::zone(this as *const ParserBase_Parser),
        );
    }

    pub unsafe fn AddClassStaticBlock(
        this: *mut Self,
        block: *mut Block,
        class_info: *mut ParserBase_Parser_ClassInfo,
    ) {
        ZoneList::<*mut ClassLiteralStaticElement>::internal_Add_T_Zone_ptr_6ae47(
            (*class_info).static_elements,
            AstNodeFactory::NewClassLiteralStaticElement(
                ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                block,
            ),
            ParserBase_Parser::zone(this as *const ParserBase_Parser),
        );
    }

    pub unsafe fn CreateInitializerFunction(
        this: *mut Self,
        class_name: *const AstRawString,
        scope: *mut DeclarationScope,
        function_literal_id: i32,
        initializer_stmt: *mut Statement,
    ) -> *mut FunctionLiteral {
        // function() { .. class fields initializer .. }
        let mut statements = ScopedList::<*mut Statement, *mut rt::c_void>::new(ParserBase_Parser::pointer_buffer(
            this as *mut ParserBase_Parser,
        ));
        let _statements = rt::guard(&raw mut statements);
        ScopedList::<*mut Statement, *mut rt::c_void>::Add(&raw mut statements, initializer_stmt);
        let result = AstNodeFactory::NewFunctionLiteral(
            ParserBase_Parser::factory(this as *mut ParserBase_Parser),
            class_name,
            scope,
            &raw const statements,
            0,
            0,
            0,
            FunctionLiteral::kNoDuplicateParameters,
            function_syntax_kind::kAccessorOrMethod,
            FunctionLiteral::kShouldEagerCompile,
            Scope::start_position(scope as *const Scope),
            false,
            function_literal_id,
            std::ptr::null_mut::<ProducedPreparseData>(),
        );
        Self::RecordFunctionLiteralSourceRange(this, result);
        result
    }

    pub unsafe fn CreateStaticElementsInitializer(
        this: *mut Self,
        name: *const AstRawString,
        class_info: *mut ParserBase_Parser_ClassInfo,
    ) -> *mut FunctionLiteral {
        Self::CreateInitializerFunction(
            this,
            name,
            (*class_info).static_elements_scope,
            (*class_info).static_elements_function_id,
            AstNodeFactory::NewInitializeClassStaticElementsStatement(
                ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                (*class_info).static_elements,
                kNoSourcePosition,
            ) as *mut Statement,
        )
    }

    pub unsafe fn CreateInstanceMembersInitializer(
        this: *mut Self,
        name: *const AstRawString,
        class_info: *mut ParserBase_Parser_ClassInfo,
    ) -> *mut FunctionLiteral {
        Self::CreateInitializerFunction(
            this,
            name,
            (*class_info).instance_members_scope,
            (*class_info).instance_members_function_id,
            AstNodeFactory::NewInitializeClassMembersStatement(
                ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                (*class_info).instance_fields,
                kNoSourcePosition,
            ) as *mut Statement,
        )
    }

    /// This method generates a ClassLiteral AST node.
    /// It uses the following fields of class_info:
    ///   - constructor (if missing, it updates it with a default constructor)
    ///   - proxy
    ///   - extends
    ///   - properties
    ///   - has_static_computed_names
    pub unsafe fn RewriteClassLiteral(
        this: *mut Self,
        block_scope: *mut ClassScope,
        name: *const AstRawString,
        class_info: *mut ParserBase_Parser_ClassInfo,
        pos: i32,
    ) -> *mut Expression {
        let has_extends = !(*class_info).extends.is_null();
        let has_default_constructor = (*class_info).constructor.is_null();
        let end_pos = Scope::end_position(block_scope as *const Scope);
        if has_default_constructor {
            (*class_info).constructor = Self::DefaultConstructor(this, name, has_extends, pos);
        }
        if !Self::IsEmptyIdentifier(this, name) {
            Variable::set_initializer_position(ClassScope::class_variable(block_scope), end_pos);
        }
        let mut static_initializer: *mut FunctionLiteral = std::ptr::null_mut::<FunctionLiteral>();
        if ParserBase_Parser_ClassInfo::has_static_elements(class_info) {
            static_initializer = Self::CreateStaticElementsInitializer(this, name, class_info);
        }
        let mut instance_members_initializer_function: *mut FunctionLiteral = std::ptr::null_mut::<FunctionLiteral>();
        if ParserBase_Parser_ClassInfo::has_instance_members(class_info) {
            instance_members_initializer_function = Self::CreateInstanceMembersInitializer(this, name, class_info);
            FunctionLiteral::set_requires_instance_members_initializer((*class_info).constructor, true);
            FunctionLiteral::add_expected_properties(
                (*class_info).constructor,
                ZoneList::<*mut ClassLiteralProperty>::length((*class_info).instance_fields),
            );
        }
        if (*class_info).requires_brand() {
            FunctionLiteral::set_class_scope_has_private_brand((*class_info).constructor, true);
        }
        if (*class_info).has_static_private_methods_or_accessors() {
            FunctionLiteral::set_has_static_private_methods_or_accessors((*class_info).constructor, true);
        }
        let class_literal = AstNodeFactory::NewClassLiteral(
            ParserBase_Parser::factory(this as *mut ParserBase_Parser),
            block_scope,
            (*class_info).extends,
            (*class_info).constructor,
            (*class_info).public_members,
            (*class_info).private_members,
            static_initializer,
            instance_members_initializer_function,
            pos,
            end_pos,
            (*class_info).has_static_computed_names(),
            (*class_info).is_anonymous(),
            (*class_info).home_object_variable,
            (*class_info).static_home_object_variable,
        );
        Self::AddFunctionForNameInference(this, (*class_info).constructor);
        class_literal as *mut Expression
    }

    /// Insert initializer statements for var-bindings shadowing parameter bindings
    /// from a non-simple parameter list.
    pub unsafe fn InsertShadowingVarBindingInitializers(this: *mut Self, inner_block: *mut Block) {
        // For each var-binding that shadows a parameter, insert an assignment
        // initializing the variable with the parameter.
        let inner_scope = Block::scope(inner_block);
        let function_scope = Scope::outer_scope(inner_scope);
        let _block_state =
            rt::scoped(ParserBase_BlockState::<Self>::new_Scope_ptr_ptr(&raw mut (*this).base.scope_, inner_scope));
        // According to https://tc39.es/ecma262/#sec-functiondeclarationinstantiation
        // If a variable's name conflicts with the names of both parameters and
        // functions, no bindings should be created for it. A set is used here
        // to record such variables.
        rt::local!(hoisted_func_vars, set_Variable_ptr);
        set_Variable_ptr::ctor(hoisted_func_vars);
        let _hoisted_func_vars = rt::guard(hoisted_func_vars);
        let mut var_param_bindings = vector_pair_Variable_ptr_Variable_ptr::new();
        let _var_param_bindings = rt::guard(&raw mut var_param_bindings);
        let range_1 = Scope::declarations(inner_scope);
        let mut begin_1 = ThreadedListBase_Declaration_EmptyBase::base_begin_1acd5(range_1);
        let end_1 = ThreadedListBase_Declaration_EmptyBase::end(range_1);
        while !begin_1.op_eq(end_1) {
            'next: {
                let decl = *ThreadedListBase_Declaration_EmptyBase_Iterator_::op_deref(&raw mut begin_1);
                if !(*decl).base.IsVariableDeclaration() {
                    set_Variable_ptr::__Cr_insert_T_c100b(hoisted_func_vars, &mut Declaration::var(decl));
                    break 'next;
                } else if Variable::mode(Declaration::var(decl)) != variable_mode::kVar {
                    break 'next;
                }
                let name = Variable::raw_name(Declaration::var(decl));
                let parameter = Scope::LookupLocal(function_scope, name);
                if parameter.is_null() {
                    break 'next;
                }
                vector_pair_Variable_ptr_Variable_ptr::__Cr_push_back_T_780bf(
                    &raw mut var_param_bindings,
                    pair::<*mut Variable, *mut Variable>::__Cr_new_T_T_155_a811d(Declaration::var(decl), parameter),
                );
            }
            ThreadedListBase_Declaration_EmptyBase_Iterator_::base_op_inc_7d594(&raw mut begin_1);
        }
        for decl in rt::values(
            vector_pair_Variable_ptr_Variable_ptr::begin(&raw mut var_param_bindings).__i_,
            vector_pair_Variable_ptr_Variable_ptr::end(&raw mut var_param_bindings).__i_,
        ) {
            if __Cr_op_ne_T_T_76893::<*mut Variable, __Cr___tree_node_c55ed<*mut Variable, *mut Variable>>(
                set_Variable_ptr::__Cr_find_T_1d1a9(hoisted_func_vars, &raw const decl.first),
                set_Variable_ptr::__Cr_end_f4c17::<__Cr___tree_node_c55ed<*mut Variable, *mut Variable>>(
                    hoisted_func_vars,
                ),
            ) {
                continue;
            }
            let name = Variable::raw_name(decl.first);
            let to = ParserBase_Parser::NewUnresolved(this as *mut ParserBase_Parser, name);
            VariableProxy::set_is_assigned(to);
            let from = AstNodeFactory::NewVariableProxy(
                ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                decl.second,
                kNoSourcePosition,
            );
            let assignment = AstNodeFactory::NewAssignment(
                ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                Token::kAssign,
                to as *mut Expression,
                from as *mut Expression,
                kNoSourcePosition,
            ) as *mut Expression;
            let statement = AstNodeFactory::NewExpressionStatement(
                ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                assignment,
                kNoSourcePosition,
            ) as *mut Statement;
            ZoneList::<*mut Statement>::InsertAt(
                Block::statements(inner_block),
                0,
                &raw const statement,
                ParserBase_Parser::zone(this as *const ParserBase_Parser),
            );
        }
    }

    /// Implement sloppy block-scoped functions, ES2015 Annex B 3.3
    pub unsafe fn InsertSloppyBlockFunctionVarBindings(this: *mut Self, scope: *mut DeclarationScope) {
        // For the outermost eval scope, we cannot hoist during parsing: let
        // declarations in the surrounding scope may prevent hoisting, but the
        // information is unaccessible during parsing. In this case, we hoist later in
        // DeclarationScope::Analyze.
        if Scope::is_eval_scope(scope as *const Scope)
            && Scope::outer_scope(scope as *const Scope) == (*this).base.original_scope_
        {
            return;
        }
        DeclarationScope::HoistSloppyBlockFunctions(scope, ParserBase_Parser::factory(this as *mut ParserBase_Parser));
    }

    // ----------------------------------------------------------------------------
    // Parser support

    pub unsafe fn HandleDebugMagicComments(
        this: *mut Self,
        isolate: *mut crate::src::execution::isolate::Isolate,
        script: DirectHandle<Script>,
    ) {
        // On the main thread, the scanned source is the script source.
        let source = DirectHandle::<String_>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<String_, Undefined>, String_>(
                Script::source(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        Self::SetDebugMagicCommentFields(
            isolate,
            script,
            source,
            Scanner::debug_magic_comment_locations(&raw const (*this).scanner_),
        );
    }

    /// Sets the debug magic comment fields of {script} to the values in {source}
    /// at the given locations: the source map URL is a substring of {source}, the
    /// source URL and debug ID are sequential copies. Locations that are empty,
    /// invalid or out of bounds are ignored.
    pub unsafe fn SetDebugMagicCommentFields(
        isolate: *mut crate::src::execution::isolate::Isolate,
        script: DirectHandle<Script>,
        mut source: DirectHandle<String_>,
        locations: *const Scanner_DebugMagicCommentLocations,
    ) {
        source = String_::Flatten_String__DirectHandle(isolate, source, allocation_type::kYoung);
        let is_valid = Parser_SetDebugMagicCommentFields_Lambda { source: &raw mut source };
        if Parser_SetDebugMagicCommentFields_Lambda::call(&raw const is_valid, (*locations).source_url) {
            // The source URL is used as the script name (e.g. in stack traces,
            // profiles and heap snapshots), so it is a sequential copy rather than a
            // substring of the source.
            let source_url = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::NewCopiedSubstring(
                crate::src::execution::isolate::Isolate::factory(isolate),
                source,
                (*locations).source_url.beg_pos as u32,
                (*locations).source_url.length() as u32,
            ));
            Script::set_source_url(
                script.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                Tagged_Union_String__Undefined::internal_new_T_674_418ab::<String_>(
                    source_url.internal_op_deref_const_6bcd5(),
                ),
                UPDATE_WRITE_BARRIER,
            );
        }
        // The API can provide a source map URL and the API should take precedence.
        // Let's make sure we do not override the API with the magic comment.
        if IsUndefined(Script::source_mapping_url(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()))
            && Parser_SetDebugMagicCommentFields_Lambda::call(&raw const is_valid, (*locations).source_mapping_url)
        {
            // The source map URL can be arbitrarily large (e.g. an inline source map),
            // so it is a substring of the source rather than a copy.
            let source_mapping_url = Factory::NewSubString_String__DirectHandle(
                crate::src::execution::isolate::Isolate::factory(isolate),
                source,
                (*locations).source_mapping_url.beg_pos as u32,
                (*locations).source_mapping_url.end_pos as u32,
            );
            Script::set_source_mapping_url(
                script.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                Tagged_Object::new_TaggedImpl_1_usize(source_mapping_url.internal_op_deref_const_6bcd5().base.base),
                UPDATE_WRITE_BARRIER,
            );
        }
        if Parser_SetDebugMagicCommentFields_Lambda::call(&raw const is_valid, (*locations).debug_id) {
            // Debug IDs are short, so they are copied like the source URL.
            let debug_id = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::NewCopiedSubstring(
                crate::src::execution::isolate::Isolate::factory(isolate),
                source,
                (*locations).debug_id.beg_pos as u32,
                (*locations).debug_id.length() as u32,
            ));
            Script::set_debug_id(
                script.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                Tagged_Union_String__Undefined::internal_new_T_674_418ab::<String_>(
                    debug_id.internal_op_deref_const_6bcd5(),
                ),
                UPDATE_WRITE_BARRIER,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Parser_SetDebugMagicCommentFields_Lambda {
    pub source: *mut DirectHandle<String_>,
}

impl Parser_SetDebugMagicCommentFields_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, location: Scanner_Location) -> bool {
        location.IsValid()
            && location.length() != 0
            && location.end_pos as u32
                <= String_::length((*(*this).source).op_arrow().internal_op_arrow_const_e867b().op_arrow())
    }
}

impl Parser {
    /// Move statistics to Isolate
    pub unsafe fn UpdateStatistics(
        this: *mut Self,
        isolate: *mut crate::src::execution::isolate::Isolate,
        script: DirectHandle<Script>,
    ) {
        rt::check!(!isolate.is_null(), V8_Fatal, c"(isolate) != nullptr");
        // Move statistics to Isolate.
        for feature in 0..Isolate::kUseCounterFeatureCount as i32 {
            if *(&raw mut (*this).use_counts_ as *mut i32).offset(feature as isize) > 0 {
                crate::src::execution::isolate::Isolate::CountUsage(isolate, feature as Isolate_UseCounterFeature);
            }
        }
        if Scanner::FoundHtmlComment(&raw const (*this).scanner_) {
            crate::src::execution::isolate::Isolate::CountUsage(isolate, Isolate::kHtmlComment);
            if Script::line_offset(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()) == 0
                && Script::column_offset(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()) == 0
            {
                crate::src::execution::isolate::Isolate::CountUsage(isolate, Isolate::kHtmlCommentInExternalScript);
            }
        }
        if Scanner::SawMagicCommentCompileHintsAll(&raw const (*this).scanner_) {
            crate::src::execution::isolate::Isolate::CountUsage(isolate, Isolate::kCompileHintsMagicAll);
        }
        if Scanner::SawSourceMappingUrlMagicCommentAtSign(&raw const (*this).scanner_) {
            crate::src::execution::isolate::Isolate::CountUsage(isolate, Isolate::kSourceMappingUrlMagicCommentAtSign);
        }
    }

    pub unsafe fn UpdateStatistics_DirectHandle_Script(
        this: *mut Self,
        script: DirectHandle<Script>,
        use_counts: *mut SmallVector_u32_8,
        preparse_skipped: *mut i32,
    ) {
        // Move statistics to Isolate.
        for feature in 0..Isolate::kUseCounterFeatureCount as i32 {
            if *(&raw mut (*this).use_counts_ as *mut i32).offset(feature as isize) > 0 {
                SmallVector_u32_8::base_emplace_back_T_219_b70d1(
                    use_counts,
                    &mut (feature as Isolate_UseCounterFeature),
                );
            }
        }
        if Scanner::FoundHtmlComment(&raw const (*this).scanner_) {
            SmallVector_u32_8::base_emplace_back_T_219_b70d1(use_counts, &mut Isolate::kHtmlComment);
            if Script::line_offset(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()) == 0
                && Script::column_offset(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()) == 0
            {
                SmallVector_u32_8::base_emplace_back_T_219_b70d1(
                    use_counts,
                    &mut Isolate::kHtmlCommentInExternalScript,
                );
            }
        }
        if Scanner::SawMagicCommentCompileHintsAll(&raw const (*this).scanner_) {
            SmallVector_u32_8::base_emplace_back_T_219_b70d1(use_counts, &mut Isolate::kCompileHintsMagicAll);
        }
        if Scanner::SawSourceMappingUrlMagicCommentAtSign(&raw const (*this).scanner_) {
            SmallVector_u32_8::base_emplace_back_T_219_b70d1(
                use_counts,
                &mut Isolate::kSourceMappingUrlMagicCommentAtSign,
            );
        }
        *preparse_skipped = (*this).total_preparse_skipped_;
    }

    /// Sets the literal on |info| if parsing succeeded.
    pub unsafe fn ParseOnBackground(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        info: *mut ParseInfo,
        script: DirectHandle<Script>,
        start_position: i32,
        end_position: i32,
        function_literal_id: i32,
    ) {
        (*this).base.parsing_on_main_thread_ = false;
        let mut result: *mut FunctionLiteral = std::ptr::null_mut::<FunctionLiteral>();
        // We can park the isolate while parsing, it doesn't need to allocate or
        // access the main thread.
        let eval_from_position: i32 = if (*ParserBase_Parser::flags(this as *const ParserBase_Parser)).is_toplevel() {
            Script::eval_from_position(script.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        } else {
            0
        };
        LocalIsolate::internal_ParkIfOnBackgroundAndExecute_Lambda_Lambda_58_60b44(
            isolate,
            Parser_ParseOnBackground_Lambda {
                this_: this,
                start_position,
                end_position,
                function_literal_id,
                info,
                eval_from_position,
                result: &raw mut result,
            },
        );
        // We need to unpark by now though, to be able to internalize.
        if result.is_null() {
            return;
        }
        Self::PostProcessParseResult_LocalIsolate(this, isolate, info, result);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Parser_ParseOnBackground_Lambda {
    pub this_: *mut Parser,
    pub start_position: i32,
    pub end_position: i32,
    pub function_literal_id: i32,
    pub info: *mut ParseInfo,
    pub eval_from_position: i32,
    pub result: *mut *mut FunctionLiteral,
}

impl Parser_ParseOnBackground_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        Scanner::Initialize(&raw mut (*(*this).this_).scanner_);
        // When streaming, we don't know the length of the source until we have
        // parsed it. The raw data can be UTF-8, so we wouldn't know the source
        // length until we have decoded it anyway even if we knew the raw data
        // length (which we don't). We work around this by storing all the scopes
        // which need their end position set at the end of the script (the top scope
        // and possible eval scopes) and set their end position after we know the
        // script length.
        if (*ParserBase_Parser::flags((*this).this_ as *const ParserBase_Parser)).is_toplevel() {
            *(*this).result = Parser::DoParseProgram(
                (*this).this_,
                /* isolate = */ std::ptr::null_mut::<crate::src::execution::isolate::Isolate>(),
                (*this).info,
                (*this).eval_from_position,
            );
        } else {
            let mut heritage = __Cr_optional_695cf::<
                ClassScope_HeritageParsingScope,
                __optional_move_base_HeritageParsingScope_0,
            >::__Cr_new_5e35f();
            let _heritage = rt::guard(&raw mut heritage);
            if (*ParserBase_Parser::flags((*this).this_ as *const ParserBase_Parser))
                .private_name_lookup_skips_outer_class()
                && Scope::is_class_scope((*(*this).this_).base.original_scope_)
            {
                // If the function skips the outer class and the outer scope is a class,
                // the function is in heritage position. Otherwise the function scope's
                // skip bit will be correctly inherited from the outer scope.
                __Cr_optional_695cf::<ClassScope_HeritageParsingScope, __optional_move_base_HeritageParsingScope_0>::emplace_ClassScope_ptr_0(&raw mut heritage, &mut Scope::AsClassScope((*(*this).this_).base.original_scope_));
            }
            *(*this).result = Parser::DoParseFunction(
                (*this).this_,
                /* isolate = */ std::ptr::null_mut::<crate::src::execution::isolate::Isolate>(),
                (*this).info,
                (*this).start_position,
                (*this).end_position,
                (*this).function_literal_id,
                ParseInfo::function_name((*this).info),
            );
        }
        if (*(*this).result).is_null() {
            return;
        }
        Scope::set_is_hoisted_in_context(
            FunctionLiteral::scope(*(*this).result) as *mut Scope,
            (*ParseInfo::flags((*this).info)).is_hoisted_in_context(),
        );
        MaybeProcessSourceRanges((*this).info, *(*this).result as *mut Expression, (*(*this).this_).base.stack_limit_);
    }
}

impl Parser {
    pub unsafe fn OpenTemplateLiteral(this: *mut Self, pos: i32) -> *mut Parser_TemplateLiteral {
        Zone::internal_New_T_102_41a51::<Parser_TemplateLiteral>(
            ParserBase_Parser::zone(this as *const ParserBase_Parser),
            Parser_TemplateLiteral::new(ParserBase_Parser::zone(this as *const ParserBase_Parser), pos),
        )
    }

    /// "should_cook" means that the span can be "cooked": in tagged template
    /// literals, both the raw and "cooked" representations are available to user
    /// code ("cooked" meaning that escape sequences are converted to their
    /// interpreted values). Invalid escape sequences cause the cooked span
    /// to be represented by undefined, instead of being a syntax error.
    /// "tail" indicates that this span is the last in the literal.
    pub unsafe fn AddTemplateSpan(
        this: *mut Self,
        state: *mut *mut Parser_TemplateLiteral,
        should_cook: bool,
        tail: bool,
    ) {
        let end = (*Scanner::location(ParserBase_Parser::scanner(this as *const ParserBase_Parser)))
            .end_pos
            .wrapping_sub(if tail { 1 } else { 2 });
        let raw = Scanner::CurrentRawSymbol(
            ParserBase_Parser::scanner(this as *const ParserBase_Parser),
            ParserBase_Parser::ast_value_factory(this as *const ParserBase_Parser),
        );
        if should_cook {
            let cooked = Scanner::CurrentSymbol(
                ParserBase_Parser::scanner(this as *const ParserBase_Parser),
                ParserBase_Parser::ast_value_factory(this as *const ParserBase_Parser),
            );
            Parser_TemplateLiteral::AddTemplateSpan(
                *state,
                cooked,
                raw,
                end,
                ParserBase_Parser::zone(this as *const ParserBase_Parser),
            );
        } else {
            Parser_TemplateLiteral::AddTemplateSpan(
                *state,
                std::ptr::null::<AstRawString>(),
                raw,
                end,
                ParserBase_Parser::zone(this as *const ParserBase_Parser),
            );
        }
    }

    pub unsafe fn AddTemplateExpression(
        this: *mut Self,
        state: *mut *mut Parser_TemplateLiteral,
        expression: *mut Expression,
    ) {
        Parser_TemplateLiteral::AddExpression(
            *state,
            expression,
            ParserBase_Parser::zone(this as *const ParserBase_Parser),
        );
    }

    pub unsafe fn CloseTemplateLiteral(
        this: *mut Self,
        state: *mut *mut Parser_TemplateLiteral,
        start: i32,
        tag: *mut Expression,
    ) -> *mut Expression {
        let lit = *state;
        let pos = Parser_TemplateLiteral::position(lit);
        let cooked_strings = Parser_TemplateLiteral::cooked(lit);
        let raw_strings = Parser_TemplateLiteral::raw(lit);
        let expressions = Parser_TemplateLiteral::expressions(lit);
        if tag.is_null() {
            if ZoneList::<*const AstRawString>::length(cooked_strings) == 1 {
                return AstNodeFactory::NewStringLiteral(
                    ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                    *ZoneList::<*const AstRawString>::first(cooked_strings),
                    pos,
                ) as *mut Expression;
            }
            AstNodeFactory::NewTemplateLiteral(
                ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                cooked_strings,
                expressions,
                pos,
            ) as *mut Expression
        } else {
            // GetTemplateObject
            let template_object = AstNodeFactory::NewGetTemplateObject(
                ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                cooked_strings,
                raw_strings,
                pos,
            ) as *mut Expression;
            // Call TagFn
            let mut call_args = ScopedList::<*mut Expression, *mut rt::c_void>::new(ParserBase_Parser::pointer_buffer(
                this as *mut ParserBase_Parser,
            ));
            let _call_args = rt::guard(&raw mut call_args);
            ScopedList::<*mut Expression, *mut rt::c_void>::Add(&raw mut call_args, template_object);
            ScopedList::<*mut Expression, *mut rt::c_void>::AddAll(
                &raw mut call_args,
                ZoneList::<*mut Expression>::ToConstVector(expressions),
            );
            &raw mut (*AstNodeFactory::NewTaggedTemplate(
                ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                tag,
                &raw const call_args,
                pos,
            ))
            .base
            .base
        }
    }

    pub unsafe fn SetLanguageMode(this: *mut Self, scope: *mut Scope, mode: LanguageMode) {
        let feature: Isolate_UseCounterFeature = if is_sloppy(mode) {
            Isolate::kSloppyMode
        } else if is_strict(mode) {
            Isolate::kStrictMode
        } else {
            rt::fatal!(V8_Fatal, c"unreachable code")
        };
        let p_1 = (&raw mut (*this).use_counts_ as *mut i32).offset(feature as isize);
        *p_1 = (*p_1).wrapping_add(1);
        Scope::SetLanguageMode(scope, mode);
    }

    pub unsafe fn ExpressionListToExpression(
        this: *mut Self,
        args: *const ScopedList<*mut Expression, *mut rt::c_void>,
    ) -> *mut Expression {
        let expr = *ScopedList::<*mut Expression, *mut rt::c_void>::at_const(args, 0);
        if ScopedList::<*mut Expression, *mut rt::c_void>::length(args) == 1 {
            return expr;
        }
        if ScopedList::<*mut Expression, *mut rt::c_void>::length(args) == 2 {
            return AstNodeFactory::NewBinaryOperation(
                ParserBase_Parser::factory(this as *mut ParserBase_Parser),
                Token::kComma,
                expr,
                *ScopedList::<*mut Expression, *mut rt::c_void>::at_const(args, 1),
                (**ScopedList::<*mut Expression, *mut rt::c_void>::at_const(args, 1)).base.position(),
            ) as *mut Expression;
        }
        let result = AstNodeFactory::NewNaryOperation(
            ParserBase_Parser::factory(this as *mut ParserBase_Parser),
            Token::kComma,
            expr,
            ScopedList::<*mut Expression, *mut rt::c_void>::length(args).wrapping_sub(1) as usize,
        );
        let mut i: i32 = 1;
        while i < ScopedList::<*mut Expression, *mut rt::c_void>::length(args) {
            NaryOperation::AddSubsequent(
                result,
                *ScopedList::<*mut Expression, *mut rt::c_void>::at_const(args, i),
                (**ScopedList::<*mut Expression, *mut rt::c_void>::at_const(args, i)).base.position(),
            );
            i = i.wrapping_add(1);
        }
        result as *mut Expression
    }

    pub unsafe fn SetFunctionNameFromPropertyName(
        this: *mut Self,
        property: *mut LiteralProperty,
        mut name: *const AstRawString,
        mut prefix: *const AstRawString,
    ) {
        if ParserBase_Parser::has_error(this as *const ParserBase_Parser) {
            return;
        }
        // Ensure that the function we are going to create has shared name iff
        // we are not going to set it later.
        if LiteralProperty::NeedsSetFunctionName(property) {
            name = std::ptr::null::<AstRawString>();
            prefix = std::ptr::null::<AstRawString>();
        } else {
            // If the property value is an anonymous function or an anonymous class or
            // a concise method or an accessor function which doesn't require the name
            // to be set then the shared name must be provided.
        }
        let value = (*property).value();
        Self::SetFunctionName(this, value, name, prefix);
    }

    pub unsafe fn SetFunctionNameFromPropertyName_ObjectLiteralProperty_ptr(
        this: *mut Self,
        property: *mut ObjectLiteralProperty,
        name: *const AstRawString,
        prefix: *const AstRawString,
    ) {
        // Ignore "__proto__" as a name when it's being used to set the [[Prototype]]
        // of an object literal.
        // See
        // https://tc39.es/ecma262/#sec-__proto__-property-names-in-object-initializers.
        if ObjectLiteralProperty::IsPrototype(property)
            || ParserBase_Parser::has_error(this as *const ParserBase_Parser)
        {
            return;
        }
        Self::SetFunctionNameFromPropertyName(this, property as *mut LiteralProperty, name, prefix);
    }

    pub unsafe fn SetFunctionNameFromIdentifierRef(
        this: *mut Self,
        value: *mut Expression,
        identifier: *mut Expression,
    ) {
        if !(*identifier).base.IsVariableProxy() {
            return;
        }
        // IsIdentifierRef of parenthesized expressions is false.
        if (*identifier).is_parenthesized() {
            return;
        }
        Self::SetFunctionName(
            this,
            value,
            VariableProxy::raw_name(AstNode::AsVariableProxy(identifier as *mut AstNode)),
            std::ptr::null::<AstRawString>(),
        );
    }

    pub unsafe fn SetFunctionName(
        this: *mut Self,
        value: *mut Expression,
        name: *const AstRawString,
        prefix: *const AstRawString,
    ) {
        if !Expression::IsAnonymousFunctionDefinition(value)
            && !Expression::IsConciseMethodDefinition(value)
            && !Expression::IsAccessorFunctionDefinition(value)
        {
            return;
        }
        let mut function = AstNode::AsFunctionLiteral(value as *mut AstNode);
        if (*value).base.IsClassLiteral() {
            function = ClassLiteral::constructor(AstNode::AsClassLiteral(value as *mut AstNode));
        }
        if !function.is_null() {
            let mut cons_name: *mut AstConsString = std::ptr::null_mut::<AstConsString>();
            if !name.is_null() {
                if !prefix.is_null() {
                    cons_name = AstValueFactory::NewConsString_AstRawString_ptr_AstRawString_ptr(
                        ParserBase_Parser::ast_value_factory(this as *const ParserBase_Parser),
                        prefix,
                        name,
                    );
                } else {
                    cons_name = AstValueFactory::NewConsString_AstRawString_ptr(
                        ParserBase_Parser::ast_value_factory(this as *const ParserBase_Parser),
                        name,
                    );
                }
            }
            FunctionLiteral::set_raw_name(function, cons_name);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParserFormalParameters {
    pub base: FormalParametersBase,
    pub params: ThreadedListBase_Parameter_EmptyBase,
    pub duplicate_loc: Scanner_Location,
    pub strict_error_loc: Scanner_Location,
    pub strict_error_message: MessageTemplate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParserFormalParameters_Parameter {
    pub initializer_and_is_rest: PointerWithPayload_Expression_bool_1,
    pub pattern: *mut Expression,
    pub position: i32,
    pub initializer_end_position: i32,
    pub next_parameter: *mut ParserFormalParameters_Parameter,
}

impl ParserFormalParameters_Parameter {
    #[inline]
    pub unsafe fn new(
        pattern: *mut Expression,
        initializer: *mut Expression,
        position: i32,
        initializer_end_position: i32,
        is_rest: bool,
    ) -> Self {
        Self {
            initializer_and_is_rest: PointerWithPayload_Expression_bool_1::new_T_bool(initializer, is_rest),
            pattern,
            position,
            initializer_end_position,
            next_parameter: std::ptr::null_mut::<Self>(),
        }
    }

    #[inline]
    pub unsafe fn initializer(this: *const Self) -> *mut Expression {
        (*this).initializer_and_is_rest.base_GetPointer_const_a1739::<Expression, { PointerWithPayload_Expression_bool_1::base_kPointerMask_3b20c }>()
    }

    #[inline]
    pub unsafe fn is_rest(this: *const Self) -> bool { (*this).initializer_and_is_rest.base_GetPayload_const_90605() }

    #[inline]
    pub unsafe fn name(this: *const Self) -> *const AstRawString {
        VariableProxy::raw_name(AstNode::AsVariableProxy((*this).pattern as *mut AstNode))
    }

    #[inline]
    pub unsafe fn next(this: *mut Self) -> *mut *mut Self { &raw mut (*this).next_parameter }
}

impl ParserFormalParameters {
    #[inline]
    pub unsafe fn set_strict_parameter_error(this: *mut Self, loc: *const Scanner_Location, message: MessageTemplate) {
        if (*this).strict_error_loc.IsValid() {
            return;
        }
        (*this).strict_error_loc = *loc;
        (*this).strict_error_message = message;
    }

    #[inline]
    pub unsafe fn has_duplicate(this: *const Self) -> bool { (*this).duplicate_loc.IsValid() }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, scope: *mut DeclarationScope) {
        *(this as *mut FormalParametersBase) = FormalParametersBase::new(scope);
        ThreadedListBase_Parameter_EmptyBase::ctor(&raw mut (*this).params);
        (*this).duplicate_loc = Scanner_Location::invalid();
        (*this).strict_error_loc = Scanner_Location::invalid();
        (*this).strict_error_message = message_template::kNone;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParserTypes_Parser {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Parser {
    pub base: ParserBase_Parser,
    pub local_isolate_: *mut LocalIsolate,
    pub info_: *mut ParseInfo,
    pub scanner_: Scanner,
    pub preparser_zone_: Zone,
    pub reusable_preparser_: *mut PreParser,
    pub mode_: Parser_Mode,
    pub maybe_wrapped_arguments_: MaybeHandle<FixedArray>,
    pub source_range_map_: *mut SourceRangeMap,
    pub compile_options_: ScriptCompiler_CompileOptions,
    /// For NextInternalNamespaceExportName().
    pub number_of_named_namespace_exports_: i32,
    /// Other information which will be stored in Parser and moved to Isolate after
    /// parsing.
    pub use_counts_: [i32; Isolate::kUseCounterFeatureCount as usize],
    pub total_preparse_skipped_: i32,
    pub allow_lazy_: bool,
    pub temp_zoned_: bool,
    pub consumed_preparse_data_: *mut ConsumedPreparseData,
    pub preparse_data_buffer_: vector_JsType,
    /// If not kNoSourcePosition, indicates that the first function literal
    /// encountered is a dynamic function, see CreateDynamicFunction(). This field
    /// indicates the correct position of the ')' that closes the parameter list.
    /// After that ')' is encountered, this field is reset to kNoSourcePosition.
    pub parameters_end_pos_: i32,
    pub parsing_dynamic_function_declaration_: bool,
}

impl rt::Destroy for Parser {
    #[inline(always)]
    unsafe fn destroy(this: *mut Parser) { Parser::dtor(this) }
}

impl Parser {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).reusable_preparser_.is_null() {
            PreParser::dtor((*this).reusable_preparser_);
            rt::operator_delete((*this).reusable_preparser_ as *mut rt::c_void);
        }
        (*this).reusable_preparser_ = std::ptr::null_mut::<PreParser>();
        vector_JsType::__Cr_dtor_6810b(&raw mut (*this).preparse_data_buffer_);
        Zone::dtor(&raw mut (*this).preparser_zone_);
        Scanner::dtor(&raw mut (*this).scanner_);
        ParserBase_Parser::internal_dtor_0c72a(this as *mut ParserBase_Parser);
    }

    #[inline]
    pub unsafe fn debug_magic_comment_locations(this: *const Self) -> *const Scanner_DebugMagicCommentLocations {
        Scanner::debug_magic_comment_locations(&raw const (*this).scanner_)
    }

    #[inline]
    pub unsafe fn AllowsLazyParsingWithoutUnresolvedVariables(this: *const Self) -> bool {
        !ParserBase_Parser::MaybeParsingArrowhead(this as *const ParserBase_Parser)
            && Scope::AllowsLazyParsingWithoutUnresolvedVariables(
                ParserBase_Parser::scope(this as *const ParserBase_Parser),
                (*this).base.original_scope_,
            )
    }

    #[inline]
    pub unsafe fn parse_lazily(this: *const Self) -> bool { (*this).mode_ == Self::PARSE_LAZILY }
}

pub type Parser_Mode = u32;
impl Parser {
    pub const PARSE_LAZILY: Parser_Mode = 0;
    pub const PARSE_EAGERLY: Parser_Mode = 1;

    #[inline]
    pub unsafe fn NewTemporary(this: *mut Self, name: *const AstRawString) -> *mut Variable {
        Scope::NewTemporary(ParserBase_Parser::scope(this as *const ParserBase_Parser), name)
    }

    #[inline]
    pub unsafe fn reusable_preparser(this: *mut Self) -> *mut PreParser {
        if (*this).reusable_preparser_.is_null() {
            let p_1 = rt::operator_new(size_of::<PreParser>()) as *mut PreParser;
            PreParser::ctor(
                p_1,
                &raw mut (*this).preparser_zone_,
                &raw mut (*this).scanner_,
                (*this).base.stack_limit_,
                ParserBase_Parser::ast_value_factory(this as *const ParserBase_Parser),
                ParserBase_Parser::pending_error_handler(this as *mut ParserBase_Parser),
                (*this).base.runtime_call_stats_,
                (*this).base.v8_file_logger_,
                *ParserBase_Parser::flags(this as *const ParserBase_Parser),
                (*this).base.parsing_on_main_thread_,
            );
            (*this).reusable_preparser_ = p_1;
            ParserBase_PreParser::set_allow_eval_cache(
                (*this).reusable_preparser_ as *mut ParserBase_PreParser,
                ParserBase_Parser::allow_eval_cache(this as *const ParserBase_Parser),
            );
            if ParserBase_Parser::has_module_in_scope_chain(this as *const ParserBase_Parser) {
                ParserBase_PreParser::set_has_module_in_scope_chain(
                    (*this).reusable_preparser_ as *mut ParserBase_PreParser,
                );
            }
            vector_JsType::__Cr_reserve_usize_4df19(&raw mut (*this).preparse_data_buffer_, 128);
        }
        (*this).reusable_preparser_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Parser_ExportClauseData {
    pub export_name: *const AstRawString,
    pub local_name: *const AstRawString,
    pub location: Scanner_Location,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Parser_NamedImport {
    pub import_name: *const AstRawString,
    pub local_name: *const AstRawString,
    pub location: Scanner_Location,
}

impl Parser_NamedImport {
    #[inline]
    pub unsafe fn new(
        import_name: *const AstRawString,
        local_name: *const AstRawString,
        location: Scanner_Location,
    ) -> Self {
        Self { import_name, local_name, location }
    }
}

impl Parser {
    #[inline]
    pub unsafe fn IdentifierEquals(
        this: *mut Self,
        identifier: *const AstRawString,
        other: *const AstRawString,
    ) -> bool {
        identifier == other
    }

    #[inline]
    pub unsafe fn HasCheckedSyntax(this: *mut Self) -> bool {
        DeclarationScope::has_checked_syntax(Scope::GetDeclarationScope(ParserBase_Parser::scope(
            this as *const ParserBase_Parser,
        )))
    }

    #[inline]
    pub unsafe fn InitializeObjectLiteral(this: *mut Self, object_literal: *mut ObjectLiteral) -> *mut ObjectLiteral {
        ObjectLiteral::CalculateEmitStore(
            object_literal,
            ParserBase_Parser::main_zone(this as *const ParserBase_Parser),
        );
        object_literal
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Parser_TemplateLiteral {
    pub _empty: [u8; 8],
    pub cooked_: ZoneList<*const AstRawString>,
    pub raw_: ZoneList<*const AstRawString>,
    pub expressions_: ZoneList<*mut Expression>,
    pub pos_: i32,
}

impl Parser_TemplateLiteral {
    #[inline]
    pub unsafe fn new(zone: *mut Zone, pos: i32) -> Self {
        Self {
            _empty: [0; 8],
            cooked_: ZoneList::<*const AstRawString>::new_i32(8, zone),
            raw_: ZoneList::<*const AstRawString>::new_i32(8, zone),
            expressions_: ZoneList::<*mut Expression>::new_i32(8, zone),
            pos_: pos,
        }
    }

    #[inline]
    pub unsafe fn cooked(this: *const Self) -> *const ZoneList<*const AstRawString> { &raw const (*this).cooked_ }

    #[inline]
    pub unsafe fn raw(this: *const Self) -> *const ZoneList<*const AstRawString> { &raw const (*this).raw_ }

    #[inline]
    pub unsafe fn expressions(this: *const Self) -> *const ZoneList<*mut Expression> { &raw const (*this).expressions_ }

    #[inline]
    pub unsafe fn position(this: *const Self) -> i32 { (*this).pos_ }

    #[inline]
    pub unsafe fn AddTemplateSpan(
        this: *mut Self,
        cooked: *const AstRawString,
        raw: *const AstRawString,
        end: i32,
        zone: *mut Zone,
    ) {
        ZoneList::<*const AstRawString>::internal_Add_T_Zone_ptr_6ae47(&raw mut (*this).cooked_, cooked, zone);
        ZoneList::<*const AstRawString>::internal_Add_T_Zone_ptr_6ae47(&raw mut (*this).raw_, raw, zone);
    }

    #[inline]
    pub unsafe fn AddExpression(this: *mut Self, expression: *mut Expression, zone: *mut Zone) {
        ZoneList::<*mut Expression>::internal_Add_T_Zone_ptr_6ae47(&raw mut (*this).expressions_, expression, zone);
    }
}

impl Parser {
    /// Helper functions for recursive descent.
    #[inline(always)]
    pub unsafe fn IsEval(this: *const Self, identifier: *const AstRawString) -> bool {
        identifier
            == AstValueFactory::eval_string(ParserBase_Parser::ast_value_factory(this as *const ParserBase_Parser))
    }

    #[inline(always)]
    pub unsafe fn IsArguments(this: *const Self, identifier: *const AstRawString) -> bool {
        identifier
            == AstValueFactory::arguments_string(ParserBase_Parser::ast_value_factory(this as *const ParserBase_Parser))
    }

    #[inline(always)]
    pub unsafe fn IsEvalOrArguments(this: *const Self, identifier: *const AstRawString) -> bool {
        Self::IsEval(this, identifier) || Self::IsArguments(this, identifier)
    }

    /// Returns true if the expression is of type "this.foo".
    #[inline(always)]
    pub unsafe fn IsThisProperty(expression: *mut Expression) -> bool {
        let property = AstNode::AsProperty(expression as *mut AstNode);
        !property.is_null() && (*Property::obj(property)).base.IsThisExpression()
    }

    /// Returns true if the expression is of type "obj.#foo" or "obj?.#foo".
    #[inline(always)]
    pub unsafe fn IsPrivateReference(expression: *mut Expression) -> bool {
        let mut property = AstNode::AsProperty(expression as *mut AstNode);
        if (*expression).base.IsOptionalChain() {
            let expr_inner = (*AstNode::AsOptionalChain(expression as *mut AstNode)).expression();
            property = AstNode::AsProperty(expr_inner as *mut AstNode);
        }
        !property.is_null() && Property::IsPrivateReference(property)
    }

    /// This returns true if the expression is an identifier (wrapped
    /// inside a variable proxy).  We exclude the case of 'this', which
    /// has been converted to a variable proxy.
    #[inline(always)]
    pub unsafe fn IsIdentifier(expression: *mut Expression) -> bool {
        let operand = AstNode::AsVariableProxy(expression as *mut AstNode);
        !operand.is_null() && !VariableProxy::is_new_target(operand)
    }

    #[inline(always)]
    pub unsafe fn AsIdentifier(expression: *mut Expression) -> *const AstRawString {
        VariableProxy::raw_name(AstNode::AsVariableProxy(expression as *mut AstNode))
    }

    #[inline(always)]
    pub unsafe fn IsConstructor(this: *const Self, identifier: *const AstRawString) -> bool {
        identifier
            == AstValueFactory::constructor_string(ParserBase_Parser::ast_value_factory(
                this as *const ParserBase_Parser,
            ))
    }

    #[inline(always)]
    pub unsafe fn IsBoilerplateProperty(property: *mut ObjectLiteralProperty) -> bool {
        !ObjectLiteralProperty::IsPrototype(property)
    }

    #[inline(always)]
    pub unsafe fn extension(this: *const Self) -> *mut Extension { ParseInfo::extension((*this).info_) }

    #[inline(always)]
    pub unsafe fn ParsingExtension(this: *const Self) -> bool { !Self::extension(this).is_null() }

    #[inline(always)]
    pub unsafe fn IsNative(this: *const Self, expr: *mut Expression) -> bool {
        (*expr).base.IsVariableProxy()
            && VariableProxy::raw_name(AstNode::AsVariableProxy(expr as *mut AstNode))
                == AstValueFactory::native_string(ParserBase_Parser::ast_value_factory(
                    this as *const ParserBase_Parser,
                ))
    }

    #[inline(always)]
    pub unsafe fn IsArrayIndex(string: *const AstRawString, index: *mut u32) -> bool {
        AstRawString::AsArrayIndex(string, index)
    }

    /// Returns true if the statement is an expression statement containing
    /// a single string literal.  If a second argument is given, the literal
    /// is also compared with it and the result is true only if they are equal.
    #[inline(always)]
    pub unsafe fn IsStringLiteral(this: *const Self, statement: *mut Statement, arg: *const AstRawString) -> bool {
        let e_stat = AstNode::AsExpressionStatement(statement as *mut AstNode);
        if e_stat.is_null() {
            return false;
        }
        let literal = AstNode::AsLiteral((*e_stat).expression() as *mut AstNode);
        if literal.is_null() || !(*literal).IsRawString() {
            return false;
        }
        arg.is_null() || Literal::AsRawString(literal) == arg
    }

    #[inline(always)]
    pub unsafe fn GetDefaultStrings(
        this: *mut Self,
        default_string: *mut *const AstRawString,
        dot_default_string: *mut *const AstRawString,
    ) {
        *default_string =
            AstValueFactory::default_string(ParserBase_Parser::ast_value_factory(this as *const ParserBase_Parser));
        *dot_default_string =
            AstValueFactory::dot_default_string(ParserBase_Parser::ast_value_factory(this as *const ParserBase_Parser));
    }

    /// Functions for encapsulating the differences between parsing and preparsing;
    /// operations interleaved with the recursive descent.
    #[inline(always)]
    pub unsafe fn PushLiteralName(this: *mut Self, id: *const AstRawString) {
        FuncNameInferrer::PushLiteralName(&raw mut (*this).base.fni_, id);
    }

    #[inline(always)]
    pub unsafe fn PushPropertyName(this: *mut Self, expression: *mut Expression) {
        if Expression::IsPropertyName(expression) {
            FuncNameInferrer::PushLiteralName(
                &raw mut (*this).base.fni_,
                Literal::AsRawPropertyName(AstNode::AsLiteral(expression as *mut AstNode)),
            );
        } else {
            FuncNameInferrer::PushLiteralName(
                &raw mut (*this).base.fni_,
                AstValueFactory::computed_string(ParserBase_Parser::ast_value_factory(
                    this as *const ParserBase_Parser,
                )),
            );
        }
    }

    #[inline(always)]
    pub unsafe fn PushEnclosingName(this: *mut Self, name: *const AstRawString) {
        FuncNameInferrer::PushEnclosingName(&raw mut (*this).base.fni_, name);
    }

    #[inline(always)]
    pub unsafe fn AddFunctionForNameInference(this: *mut Self, func_to_infer: *mut FunctionLiteral) {
        FuncNameInferrer::AddFunction(&raw mut (*this).base.fni_, func_to_infer);
    }

    #[inline(always)]
    pub unsafe fn InferFunctionName(this: *mut Self) { FuncNameInferrer::Infer(&raw mut (*this).base.fni_); }

    /// Generate AST node that throws a ReferenceError with the given type.
    #[inline(always)]
    pub unsafe fn NewThrowReferenceError(this: *mut Self, message: MessageTemplate, pos: i32) -> *mut Expression {
        Self::NewThrowError(this, Runtime::kNewReferenceError, message, pos)
    }

    #[inline]
    pub unsafe fn GetRawNameFromIdentifier(this: *mut Self, arg: *const AstRawString) -> *const AstRawString { arg }

    #[inline]
    pub unsafe fn AsIterationStatement(this: *mut Self, s: *mut BreakableStatement) -> *mut IterationStatement {
        AstNode::AsIterationStatement(&raw mut (*s).base.base)
    }

    #[inline]
    pub unsafe fn FailureExpression(this: *mut Self) -> *mut Expression {
        AstNodeFactory::FailureExpression(ParserBase_Parser::factory(this as *mut ParserBase_Parser)) as *mut Expression
    }

    #[inline(always)]
    pub unsafe fn IsNull_const_AstRawString_ptr(subject: *const AstRawString) -> bool { subject.is_null() }

    #[inline(always)]
    pub unsafe fn IsNull<T: Copy>(subject: *mut T) -> bool { subject.is_null() }

    #[inline(always)]
    pub unsafe fn IsIterationStatement(subject: *mut Statement) -> bool {
        !AstNode::AsIterationStatement(subject as *mut AstNode).is_null()
    }

    /// Non-null empty string.
    #[inline(always)]
    pub unsafe fn EmptyIdentifierString(this: *const Self) -> *const AstRawString {
        AstValueFactory::empty_string(ParserBase_Parser::ast_value_factory(this as *const ParserBase_Parser))
    }

    #[inline(always)]
    pub unsafe fn IsEmptyIdentifier(this: *const Self, subject: *const AstRawString) -> bool {
        AstRawString::IsEmpty(subject)
    }

    /// Producing data during the recursive descent.
    #[inline(always)]
    pub unsafe fn GetSymbol(this: *const Self) -> *const AstRawString {
        let result = Scanner::CurrentSymbol(
            ParserBase_Parser::scanner(this as *const ParserBase_Parser),
            ParserBase_Parser::ast_value_factory(this as *const ParserBase_Parser),
        );
        result
    }

    #[inline(always)]
    pub unsafe fn GetIdentifier(this: *const Self) -> *const AstRawString { Self::GetSymbol(this) }

    #[inline(always)]
    pub unsafe fn GetNumberAsSymbol(this: *const Self) -> *const AstRawString {
        let double_value = Scanner::DoubleValue(ParserBase_Parser::scanner(this as *const ParserBase_Parser));
        rt::local!(array, [i8; 100]);
        let string = DoubleToStringView(double_value, base_ArrayVector_T_243_ac2ff::<i8, 100>(array));
        AstValueFactory::GetOneByteString_Vector_const_u8(
            ParserBase_Parser::ast_value_factory(this as *const ParserBase_Parser),
            OneByteVector_usize(string.data(), string.length()),
        )
    }

    #[inline]
    pub unsafe fn ThisExpression(this: *mut Self) -> *mut ThisExpression {
        ParserBase_Parser::UseThis(this as *mut ParserBase_Parser);
        AstNodeFactory::ThisExpression(ParserBase_Parser::factory(this as *mut ParserBase_Parser))
    }

    #[inline]
    pub unsafe fn NewThisExpression(this: *mut Self, pos: i32) -> *mut ThisExpression {
        ParserBase_Parser::UseThis(this as *mut ParserBase_Parser);
        AstNodeFactory::NewThisExpression(ParserBase_Parser::factory(this as *mut ParserBase_Parser), pos)
    }

    #[inline(always)]
    pub unsafe fn ExpressionFromPrivateName(
        this: *mut Self,
        private_name_scope: *mut PrivateNameScopeIterator,
        name: *const AstRawString,
        start_position: i32,
    ) -> *mut VariableProxy {
        let proxy = AstNodeFactory::NewVariableProxy_AstRawString_ptr(
            AstNodeFactory::ast_node_factory(ParserBase_Parser::factory(this as *mut ParserBase_Parser)),
            name,
            NORMAL_VARIABLE,
            start_position,
        );
        PrivateNameScopeIterator::AddUnresolvedPrivateName(private_name_scope, proxy);
        proxy
    }

    #[inline(always)]
    pub unsafe fn ExpressionFromIdentifier(
        this: *mut Self,
        name: *const AstRawString,
        start_position: i32,
        infer: StrongAlias<InferNameTag, bool>,
    ) -> *mut VariableProxy {
        if *StrongAlias::<InferNameTag, bool>::to_bool_ref(&raw const infer) {
            FuncNameInferrer::PushVariableName(&raw mut (*this).base.fni_, name);
        }
        ExpressionScope::<ParserTypes_Parser, Self>::internal_NewVariable_AstRawString_ptr_i32_8d6cb(
            ParserBase_Parser::expression_scope(this as *const ParserBase_Parser),
            name,
            start_position,
        )
    }

    #[inline(always)]
    pub unsafe fn DeclareIdentifier(this: *mut Self, name: *const AstRawString, start_position: i32) {
        ExpressionScope::<ParserTypes_Parser, Self>::internal_Declare_AstRawString_ptr_i32_5d4fb(
            ParserBase_Parser::expression_scope(this as *const ParserBase_Parser),
            name,
            start_position,
        );
    }

    #[inline(always)]
    pub unsafe fn DeclareCatchVariableName(
        this: *mut Self,
        scope: *mut Scope,
        name: *const AstRawString,
    ) -> *mut Variable {
        Scope::DeclareCatchVariableName(scope, name)
    }

    #[inline(always)]
    pub unsafe fn NewClassPropertyList(this: *const Self, size: i32) -> *mut ZoneList<*mut ClassLiteralProperty> {
        Zone::internal_New_T_102_41a51::<ZoneList<*mut ClassLiteralProperty>>(
            ParserBase_Parser::zone(this as *const ParserBase_Parser),
            ZoneList::<*mut ClassLiteralProperty>::new_i32(
                size,
                ParserBase_Parser::zone(this as *const ParserBase_Parser),
            ),
        )
    }

    #[inline(always)]
    pub unsafe fn NewClassStaticElementList(
        this: *const Self,
        size: i32,
    ) -> *mut ZoneList<*mut ClassLiteralStaticElement> {
        Zone::internal_New_T_102_41a51::<ZoneList<*mut ClassLiteralStaticElement>>(
            ParserBase_Parser::zone(this as *const ParserBase_Parser),
            ZoneList::<*mut ClassLiteralStaticElement>::new_i32(
                size,
                ParserBase_Parser::zone(this as *const ParserBase_Parser),
            ),
        )
    }

    #[inline(always)]
    pub unsafe fn NewThrowStatement(this: *mut Self, exception: *mut Expression, pos: i32) -> *mut Statement {
        AstNodeFactory::NewExpressionStatement(
            ParserBase_Parser::factory(this as *mut ParserBase_Parser),
            AstNodeFactory::NewThrow(ParserBase_Parser::factory(this as *mut ParserBase_Parser), exception, pos)
                as *mut Expression,
            pos,
        ) as *mut Statement
    }

    #[inline(always)]
    pub unsafe fn AddFormalParameter(
        this: *mut Self,
        parameters: *mut ParserFormalParameters,
        pattern: *mut Expression,
        initializer: *mut Expression,
        initializer_end_position: i32,
        is_rest: bool,
    ) {
        FormalParametersBase::UpdateArityAndFunctionLength(
            parameters as *mut FormalParametersBase,
            !initializer.is_null(),
            is_rest,
        );
        let parameter = Zone::internal_New_T_102_41a51::<ParserFormalParameters_Parameter>(
            Scope::zone((*parameters).base.scope as *const Scope),
            ParserFormalParameters_Parameter::new(
                pattern,
                initializer,
                (*Scanner::location(ParserBase_Parser::scanner(this as *const ParserBase_Parser))).beg_pos,
                initializer_end_position,
                is_rest,
            ),
        );
        ThreadedListBase_Parameter_EmptyBase::Add_Parameter_ptr(&raw mut (*parameters).params, parameter);
    }

    #[inline(always)]
    pub unsafe fn DeclareFormalParameters(this: *mut Self, parameters: *mut ParserFormalParameters) {
        let is_simple = (*parameters).base.is_simple;
        let scope = (*parameters).base.scope;
        if !is_simple {
            DeclarationScope::MakeParametersNonSimple(scope);
        }
        let mut begin_1 = ThreadedListBase_Parameter_EmptyBase::base_begin_1acd5(&raw mut (*parameters).params);
        let end_1 = ThreadedListBase_Parameter_EmptyBase::end(&raw mut (*parameters).params);
        while !begin_1.op_eq(end_1) {
            let parameter = *ThreadedListBase_Parameter_EmptyBase_Iterator_::op_deref(&raw mut begin_1);
            let is_optional = !ParserFormalParameters_Parameter::initializer(parameter).is_null();
            // If the parameter list is simple, declare the parameters normally with
            // their names. If the parameter list is not simple, declare a temporary
            // for each parameter - the corresponding named variable is declared by
            // BuildParameterInitializationBlock.
            DeclarationScope::DeclareParameter(
                scope,
                if is_simple {
                    ParserFormalParameters_Parameter::name(parameter)
                } else {
                    AstValueFactory::empty_string(ParserBase_Parser::ast_value_factory(
                        this as *const ParserBase_Parser,
                    ))
                },
                if is_simple { variable_mode::kVar } else { variable_mode::kTemporary },
                is_optional,
                ParserFormalParameters_Parameter::is_rest(parameter),
                ParserBase_Parser::ast_value_factory(this as *const ParserBase_Parser),
                (*parameter).position,
            );
            ThreadedListBase_Parameter_EmptyBase_Iterator_::base_op_inc_bd89a(&raw mut begin_1);
        }
    }

    #[inline(always)]
    pub unsafe fn CountUsage(this: *mut Self, feature: Isolate_UseCounterFeature) {
        let p_1 = (&raw mut (*this).use_counts_ as *mut i32).offset(feature as isize);
        *p_1 = (*p_1).wrapping_add(1);
    }

    /// Returns true iff we're parsing the first function literal during
    /// CreateDynamicFunction().
    #[inline(always)]
    pub unsafe fn ParsingDynamicFunctionDeclaration(this: *const Self) -> bool {
        (*this).parsing_dynamic_function_declaration_
    }

    #[inline(always)]
    pub unsafe fn ConvertBinaryToNaryOperationSourceRange(
        this: *mut Self,
        binary_op: *mut BinaryOperation,
        nary_op: *mut NaryOperation,
    ) {
        if (*this).source_range_map_.is_null() {
            return;
        }
        let ranges = SourceRangeMap::Find((*this).source_range_map_, binary_op as *mut ZoneObject)
            as *mut BinaryOperationSourceRanges;
        if ranges.is_null() {
            return;
        }
        let range = BinaryOperationSourceRanges::GetRange(ranges, source_range_kind::kRight);
        SourceRangeMap::Insert_NaryOperation_ptr(
            (*this).source_range_map_,
            nary_op,
            Zone::internal_New_T_102_41a51::<NaryOperationSourceRanges>(
                ParserBase_Parser::zone(this as *const ParserBase_Parser),
                NaryOperationSourceRanges::new(
                    ParserBase_Parser::zone(this as *const ParserBase_Parser),
                    &raw const range,
                ),
            ),
        );
    }

    #[inline(always)]
    pub unsafe fn AppendNaryOperationSourceRange(this: *mut Self, node: *mut NaryOperation, range: *const SourceRange) {
        if (*this).source_range_map_.is_null() {
            return;
        }
        let ranges =
            SourceRangeMap::Find((*this).source_range_map_, node as *mut ZoneObject) as *mut NaryOperationSourceRanges;
        if ranges.is_null() {
            return;
        }
        NaryOperationSourceRanges::AddRange(ranges, range);
    }

    #[inline(always)]
    pub unsafe fn RecordBlockSourceRange(this: *mut Self, node: *mut Block, continuation_position: i32) {
        if (*this).source_range_map_.is_null() {
            return;
        }
        SourceRangeMap::Insert(
            (*this).source_range_map_,
            node,
            Zone::internal_New_T_102_41a51::<BlockSourceRanges>(
                ParserBase_Parser::zone(this as *const ParserBase_Parser),
                BlockSourceRanges::new(continuation_position),
            ),
        );
    }

    #[inline(always)]
    pub unsafe fn RecordCaseClauseSourceRange(this: *mut Self, node: *mut CaseClause, body_range: *const SourceRange) {
        if (*this).source_range_map_.is_null() {
            return;
        }
        SourceRangeMap::Insert_CaseClause_ptr(
            (*this).source_range_map_,
            node,
            Zone::internal_New_T_102_41a51::<CaseClauseSourceRanges>(
                ParserBase_Parser::zone(this as *const ParserBase_Parser),
                CaseClauseSourceRanges::new(*body_range),
            ),
        );
    }

    #[inline(always)]
    pub unsafe fn AppendConditionalChainSourceRange(
        this: *mut Self,
        node: *mut ConditionalChain,
        range: *const SourceRange,
    ) {
        if (*this).source_range_map_.is_null() {
            return;
        }
        let mut ranges = SourceRangeMap::Find((*this).source_range_map_, node as *mut ZoneObject)
            as *mut ConditionalChainSourceRanges;
        if ranges.is_null() {
            SourceRangeMap::Insert_ConditionalChain_ptr(
                (*this).source_range_map_,
                node,
                Zone::internal_New_T_102_41a51::<ConditionalChainSourceRanges>(
                    ParserBase_Parser::zone(this as *const ParserBase_Parser),
                    ConditionalChainSourceRanges::new(ParserBase_Parser::zone(this as *const ParserBase_Parser)),
                ),
            );
        }
        ranges = SourceRangeMap::Find((*this).source_range_map_, node as *mut ZoneObject)
            as *mut ConditionalChainSourceRanges;
        if ranges.is_null() {
            return;
        }
        ConditionalChainSourceRanges::AddThenRanges(ranges, range);
    }

    #[inline(always)]
    pub unsafe fn AppendConditionalChainElseSourceRange(
        this: *mut Self,
        node: *mut ConditionalChain,
        range: *const SourceRange,
    ) {
        if (*this).source_range_map_.is_null() {
            return;
        }
        let ranges = SourceRangeMap::Find((*this).source_range_map_, node as *mut ZoneObject)
            as *mut ConditionalChainSourceRanges;
        if ranges.is_null() {
            return;
        }
        ConditionalChainSourceRanges::AddElseRange(ranges, range);
    }

    #[inline(always)]
    pub unsafe fn RecordConditionalSourceRange(
        this: *mut Self,
        node: *mut Expression,
        then_range: *const SourceRange,
        else_range: *const SourceRange,
    ) {
        if (*this).source_range_map_.is_null() {
            return;
        }
        SourceRangeMap::Insert_Conditional_ptr(
            (*this).source_range_map_,
            AstNode::AsConditional(node as *mut AstNode),
            Zone::internal_New_T_102_41a51::<ConditionalSourceRanges>(
                ParserBase_Parser::zone(this as *const ParserBase_Parser),
                ConditionalSourceRanges::new(*then_range, *else_range),
            ),
        );
    }

    #[inline(always)]
    pub unsafe fn RecordFunctionLiteralSourceRange(this: *mut Self, node: *mut FunctionLiteral) {
        if (*this).source_range_map_.is_null() {
            return;
        }
        SourceRangeMap::Insert_FunctionLiteral_ptr(
            (*this).source_range_map_,
            node,
            Zone::internal_New_T_102_41a51::<FunctionLiteralSourceRanges>(
                ParserBase_Parser::zone(this as *const ParserBase_Parser),
                FunctionLiteralSourceRanges::new(),
            ),
        );
    }

    #[inline(always)]
    pub unsafe fn RecordBinaryOperationSourceRange(
        this: *mut Self,
        node: *mut Expression,
        right_range: *const SourceRange,
    ) {
        if (*this).source_range_map_.is_null() {
            return;
        }
        SourceRangeMap::Insert_BinaryOperation_ptr(
            (*this).source_range_map_,
            AstNode::AsBinaryOperation(node as *mut AstNode),
            Zone::internal_New_T_102_41a51::<BinaryOperationSourceRanges>(
                ParserBase_Parser::zone(this as *const ParserBase_Parser),
                BinaryOperationSourceRanges::new(*right_range),
            ),
        );
    }

    #[inline(always)]
    pub unsafe fn RecordJumpStatementSourceRange(this: *mut Self, node: *mut Statement, continuation_position: i32) {
        if (*this).source_range_map_.is_null() {
            return;
        }
        SourceRangeMap::Insert_JumpStatement_ptr(
            (*this).source_range_map_,
            node as *mut JumpStatement,
            Zone::internal_New_T_102_41a51::<JumpStatementSourceRanges>(
                ParserBase_Parser::zone(this as *const ParserBase_Parser),
                JumpStatementSourceRanges::new(continuation_position),
            ),
        );
    }

    #[inline(always)]
    pub unsafe fn RecordIfStatementSourceRange(
        this: *mut Self,
        node: *mut Statement,
        then_range: *const SourceRange,
        else_range: *const SourceRange,
    ) {
        if (*this).source_range_map_.is_null() {
            return;
        }
        SourceRangeMap::Insert_IfStatement_ptr(
            (*this).source_range_map_,
            AstNode::AsIfStatement(node as *mut AstNode),
            Zone::internal_New_T_102_41a51::<IfStatementSourceRanges>(
                ParserBase_Parser::zone(this as *const ParserBase_Parser),
                IfStatementSourceRanges::new(*then_range, *else_range),
            ),
        );
    }

    #[inline(always)]
    pub unsafe fn RecordIterationStatementSourceRange(
        this: *mut Self,
        node: *mut IterationStatement,
        body_range: *const SourceRange,
    ) {
        if (*this).source_range_map_.is_null() {
            return;
        }
        SourceRangeMap::Insert_IterationStatement_ptr(
            (*this).source_range_map_,
            node,
            Zone::internal_New_T_102_41a51::<IterationStatementSourceRanges>(
                ParserBase_Parser::zone(this as *const ParserBase_Parser),
                IterationStatementSourceRanges::new(*body_range),
            ),
        );
    }

    /// Used to record source ranges of expressions associated with optional chain:
    #[inline(always)]
    pub unsafe fn RecordExpressionSourceRange(this: *mut Self, node: *mut Expression, right_range: *const SourceRange) {
        if (*this).source_range_map_.is_null() {
            return;
        }
        SourceRangeMap::Insert_Expression_ptr(
            (*this).source_range_map_,
            node,
            Zone::internal_New_T_102_41a51::<ExpressionSourceRanges>(
                ParserBase_Parser::zone(this as *const ParserBase_Parser),
                ExpressionSourceRanges::new(*right_range),
            ),
        );
    }

    #[inline(always)]
    pub unsafe fn RecordSuspendSourceRange(this: *mut Self, node: *mut Expression, continuation_position: i32) {
        if (*this).source_range_map_.is_null() {
            return;
        }
        SourceRangeMap::Insert_Suspend_ptr(
            (*this).source_range_map_,
            node as *mut Suspend,
            Zone::internal_New_T_102_41a51::<SuspendSourceRanges>(
                ParserBase_Parser::zone(this as *const ParserBase_Parser),
                SuspendSourceRanges::new(continuation_position),
            ),
        );
    }

    #[inline(always)]
    pub unsafe fn RecordSwitchStatementSourceRange(this: *mut Self, node: *mut Statement, continuation_position: i32) {
        if (*this).source_range_map_.is_null() {
            return;
        }
        SourceRangeMap::Insert_SwitchStatement_ptr(
            (*this).source_range_map_,
            AstNode::AsSwitchStatement(node as *mut AstNode),
            Zone::internal_New_T_102_41a51::<SwitchStatementSourceRanges>(
                ParserBase_Parser::zone(this as *const ParserBase_Parser),
                SwitchStatementSourceRanges::new(continuation_position),
            ),
        );
    }

    #[inline(always)]
    pub unsafe fn RecordThrowSourceRange(this: *mut Self, node: *mut Statement, continuation_position: i32) {
        if (*this).source_range_map_.is_null() {
            return;
        }
        let expr_stmt = node as *mut ExpressionStatement;
        let throw_expr = AstNode::AsThrow((*expr_stmt).expression() as *mut AstNode);
        SourceRangeMap::Insert_Throw_ptr(
            (*this).source_range_map_,
            throw_expr,
            Zone::internal_New_T_102_41a51::<ThrowSourceRanges>(
                ParserBase_Parser::zone(this as *const ParserBase_Parser),
                ThrowSourceRanges::new(continuation_position),
            ),
        );
    }

    #[inline(always)]
    pub unsafe fn RecordTryCatchStatementSourceRange(
        this: *mut Self,
        node: *mut TryCatchStatement,
        body_range: *const SourceRange,
    ) {
        if (*this).source_range_map_.is_null() {
            return;
        }
        SourceRangeMap::Insert_TryCatchStatement_ptr(
            (*this).source_range_map_,
            node,
            Zone::internal_New_T_102_41a51::<TryCatchStatementSourceRanges>(
                ParserBase_Parser::zone(this as *const ParserBase_Parser),
                TryCatchStatementSourceRanges::new(*body_range),
            ),
        );
    }

    #[inline(always)]
    pub unsafe fn RecordTryFinallyStatementSourceRange(
        this: *mut Self,
        node: *mut TryFinallyStatement,
        body_range: *const SourceRange,
    ) {
        if (*this).source_range_map_.is_null() {
            return;
        }
        SourceRangeMap::Insert_TryFinallyStatement_ptr(
            (*this).source_range_map_,
            node,
            Zone::internal_New_T_102_41a51::<TryFinallyStatementSourceRanges>(
                ParserBase_Parser::zone(this as *const ParserBase_Parser),
                TryFinallyStatementSourceRanges::new(*body_range),
            ),
        );
    }

    #[inline(always)]
    pub unsafe fn GetEmbedderCompileHint(
        this: *mut Self,
        current_compile_hint: FunctionLiteral_EagerCompileHint,
        position: i32,
    ) -> FunctionLiteral_EagerCompileHint {
        if current_compile_hint == FunctionLiteral::kShouldLazyCompile {
            let callback = ParseInfo::compile_hint_callback((*this).info_);
            if !callback.is_none()
                && rt::known(callback)(position, ParseInfo::compile_hint_callback_data((*this).info_))
            {
                return FunctionLiteral::kShouldEagerCompile;
            }
        }
        current_compile_hint
    }

    #[inline]
    pub unsafe fn info(this: *const Self) -> *mut ParseInfo { (*this).info_ }

    #[inline]
    pub unsafe fn preparse_data_buffer(this: *mut Self) -> *mut vector_JsType { &raw mut (*this).preparse_data_buffer_ }
}
