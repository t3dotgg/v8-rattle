// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/parsing/parser.cc, src/parsing/parser.h

use crate::include::v8_callbacks::ModuleImportPhase;
use crate::include::v8_extension::Extension;
use crate::include::v8_isolate::UseCounterFeature;
use crate::include::v8_script::ScriptCompilerCompileOptions;
use crate::lib::map::MapAstRawString;
use crate::lib::memory::{AllocatorVariablePtrTreeNode, UniquePtrI8Array, allocator};
use crate::lib::optional::{OptionalMoveBaseHeritageParsingScope, optional, optional_2};
use crate::lib::set::SetVariable;
use crate::lib::string::basic_string;
use crate::lib::tree::{__tree_node, ne_tree_const_iterator};
use crate::lib::utility::{PairAstRawStringPtr, PairSandboxChars, make_pair, pair};
use crate::lib::vector::{VectorDeclarationParsingResultDeclaration, VectorVariablePtrPairAllocator, VectorWasmType};
use crate::opaque::{HeapObjectSizeTag, InferNameTag};
use crate::src::ast::ast::{
    Assignment, AstNode, AstNodeFactory, AutoAccessorInfo, BinaryOperation, BindingMode, Block, BreakableStatement,
    CaseClause, ClassLiteral, ClassLiteralProperty, ClassLiteralPropertyKind, ClassLiteralStaticElement,
    ConditionalChain, Declaration, EagerCompileHint, Expression, ExpressionStatement, ForStatement, FunctionLiteral,
    IterationStatement, JumpStatement, Literal, LiteralProperty, NaryOperation, Next_2, ObjectLiteral,
    ObjectLiteralProperty, OnAbruptResume, ParameterFlag, Property, ReturnStatement, Spread, Statement,
    SuperCallReference, Suspend, SwitchStatement, ThisExpression, TryCatchStatement, TryFinallyStatement,
    UnresolvedNext, VariableProxy,
};
use crate::src::ast::ast_function_literal_id_reindexer::{AllowReindexScope, AstFunctionLiteralIdReindexer};
use crate::src::ast::ast_source_ranges::{
    BinaryOperationSourceRanges, BlockSourceRanges, CaseClauseSourceRanges, ConditionalChainSourceRanges,
    ConditionalSourceRanges, ExpressionSourceRanges, FunctionLiteralSourceRanges, IfStatementSourceRanges,
    IterationStatementSourceRanges, JumpStatementSourceRanges, NaryOperationSourceRanges, SourceRange, SourceRangeKind,
    SourceRangeMap, SuspendSourceRanges, SwitchStatementSourceRanges, ThrowSourceRanges, TryCatchStatementSourceRanges,
    TryFinallyStatementSourceRanges,
};
use crate::src::ast::ast_traversal_visitor::AstTraversalVisitor;
use crate::src::ast::ast_value_factory::{AstBigInt, AstConsString, AstRawString, AstValueFactory};
use crate::src::ast::modules::SourceTextModuleDescriptor;
use crate::src::ast::scopes::{
    ClassScope, DeclarationScope, DeserializationMode, DeserializeScopeChain, HeritageParsingScope,
    PrivateNameScopeIterator, Scope,
};
use crate::src::ast::source_range_ast_visitor::SourceRangeAstVisitor;
use crate::src::ast::variables::Variable;
use crate::src::base::logging::{check, check_3, check_eq, check_not_null, unreachable};
use crate::src::base::overflowing_math::{divide_f64, shl_with_wraparound_i32};
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::pointer_with_payload::PointerWithPayloadExpression;
use crate::src::base::small_vector::{SmallVector, SmallVectorZoneAllocator};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::threaded_list::{
    ThreadedListBase, ThreadedListBaseConstIterator, ThreadedListBaseIterator,
    ThreadedListBaseParserFormalParametersParameter,
};
use crate::src::base::vector::{ConstVector, array_vector, one_byte_vector_with_length};
use crate::src::common::globals::{
    AllocationType, FUNCTION_LITERAL_ID_TOP_LEVEL, InitializationFlag, IsStaticFlag, LanguageMode, NO_SOURCE_POSITION,
    ParseRestriction, PtrComprCageBase, RELAXED_LOAD, REPLMode, VariableKind, VariableMode, is_lexical_variable_mode,
    is_sloppy, is_strict, kJSArgcReceiverSlots,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::common::ptr_compr::New;
use crate::src::common::scoped_modification::ScopedModification;
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::Call_2;
use crate::src::copies::base::small_vector::INLINE_SIZE_8;
use crate::src::execution::isolate;
use crate::src::execution::isolate::{Factory, StringTable};
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, DirectHandle_2, Handle_2, IndirectHandle, direct_handle_tagged, handle};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory;
use crate::src::heap::factory::{AllocationTypeForInPlaceInternalizableString, CanAllocateInReadOnlySpace};
use crate::src::heap::factory_base::{AllocateRawWithImmortalMap, EmptyString, FactoryBase, Isolate, ReadOnlyRoots};
use crate::src::heap::local_factory::LocalFactory;
use crate::src::heap::parked_scope::UnparkedScopeIfOnBackground;
use crate::src::logging::log::V8FileLogger;
use crate::src::numbers::conversions::{
    bigint_literal_to_decimal, double_to_int32, double_to_string_view, double_to_uint32,
};
use crate::src::numbers::ieee754::pow;
use crate::src::objects::casting::cast;
use crate::src::objects::code::Code;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::function_kind::{
    FunctionKind, is_arrow_function, is_async_function, is_class_initializer_function,
    is_class_instance_initializer_function, is_default_constructor, is_derived_constructor, is_static,
};
use crate::src::objects::function_syntax_kind::FunctionSyntaxKind;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::is_undefined_object;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::{
    EqualityType, InternalizedString, IsEqualTo, SeqOneByteString, SeqTwoByteString, SharedStringAccessGuardIfNeeded,
    String,
};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedStringUnion};
use crate::src::objects::union::Union;
use crate::src::parsing::expression_scope::{
    ExpressionParsingScope, ExpressionScope, ExpressionScopeScopeType, ParameterDeclarationParsingScope,
};
use crate::src::parsing::func_name_inferrer::FuncNameInferrer;
use crate::src::parsing::import_attributes::ImportAttributes;
use crate::src::parsing::parse_info::ParseInfo;
use crate::src::parsing::parser_base::{
    CatchInfo, DeclarationParsingResult, DeclarationParsingResultDeclaration, ForInfo, FormalParametersBase,
    FunctionBodyType, FunctionNameValidity, FunctionParsingScope, ParameterParsingScope, ParserBaseBlockState,
    ParserBaseClassInfoParser, ParserBaseFunctionState, ParserBaseParser, ParserBasePreParser,
    VariableDeclarationContext,
};
use crate::src::parsing::pending_compilation_error_handler::PendingCompilationErrorHandler;
use crate::src::parsing::preparse_data::{ConsumedPreparseData, ConsumedPreparseDataVtable, ProducedPreparseData};
use crate::src::parsing::preparser::{PreParseResult, PreParser};
use crate::src::parsing::rewriter::Rewriter;
use crate::src::parsing::scanner::{
    BookmarkScope, DebugMagicCommentLocations, Scanner, ScannerLocation, Utf16CharacterStream,
};
use crate::src::parsing::token::{Token, TokenValue};
use crate::src::runtime::runtime::{FunctionId, Runtime, RuntimeFunction};
use crate::src::sandbox::check::sbxcheck_le;
use crate::src::strings::unicode::Utf16;
use crate::src::utils::scoped_list::ScopedList;
use crate::src::utils::utils::{arithmetic_shift_right, modulo};
use crate::src::zone::zone::{Zone, ZoneObject};
use crate::src::zone::zone_containers::SmallZoneVector;
use crate::src::zone::zone_list::ZoneList;
use crate::third_party::libc__::src::src::string::to_string;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParserFormalParameters {
    pub base: FormalParametersBase,
    pub params: ThreadedListBaseParserFormalParametersParameter,
    pub duplicate_loc: ScannerLocation,
    pub strict_error_loc: ScannerLocation,
    pub strict_error_message: MessageTemplate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParserFormalParametersParameter {
    pub initializer_and_is_rest: PointerWithPayloadExpression,
    pub pattern: *mut Expression,
    pub position: i32,
    pub initializer_end_position: i32,
    pub next_parameter: *mut ParserFormalParametersParameter,
}

impl ParserFormalParametersParameter {
    #[inline]
    pub unsafe fn new(
        pattern: *mut Expression,
        initializer: *mut Expression,
        position: i32,
        initializer_end_position: i32,
        is_rest: bool,
    ) -> Self {
        Self {
            initializer_and_is_rest: PointerWithPayloadExpression::with_pointer_and_payload::<*mut Expression>(
                initializer,
                is_rest,
            ),
            pattern,
            position,
            initializer_end_position,
            next_parameter: std::ptr::null_mut::<Self>(),
        }
    }

    #[inline]
    pub unsafe fn initializer(this: *const Self) -> *mut Expression {
        (*this).initializer_and_is_rest.get_pointer::<Expression, { PointerWithPayloadExpression::POINTER_MASK }>()
    }

    #[inline]
    pub unsafe fn is_rest(this: *const Self) -> bool { (*this).initializer_and_is_rest.get_payload() }

    #[inline]
    pub unsafe fn name(this: *const Self) -> *const AstRawString {
        VariableProxy::raw_name(AstNode::as_variable_proxy((*this).pattern as *mut AstNode))
    }

    #[inline]
    pub unsafe fn next(this: *mut Self) -> *mut *mut Self { &raw mut (*this).next_parameter }
}

impl ParserFormalParameters {
    #[inline]
    pub unsafe fn set_strict_parameter_error(this: *mut Self, loc: *const ScannerLocation, message: MessageTemplate) {
        if (*this).strict_error_loc.is_valid() {
            return;
        }
        (*this).strict_error_loc = *loc;
        (*this).strict_error_message = message;
    }

    #[inline]
    pub unsafe fn has_duplicate(this: *const Self) -> bool { (*this).duplicate_loc.is_valid() }

    #[inline]
    pub unsafe fn construct(this: *mut Self, scope: *mut DeclarationScope) {
        *(this as *mut FormalParametersBase) = FormalParametersBase::new(scope);
        ThreadedListBaseParserFormalParametersParameter::construct(&raw mut (*this).params);
        (*this).duplicate_loc = ScannerLocation::invalid();
        (*this).strict_error_loc = ScannerLocation::invalid();
        (*this).strict_error_message = MessageTemplate::None;
    }
}

impl Next_2 for ParserFormalParametersParameter {
    #[inline(always)]
    unsafe fn next(this: *mut Self) -> *mut *mut ParserFormalParametersParameter {
        ParserFormalParametersParameter::next(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParserTypesParser {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Parser {
    pub base: ParserBaseParser,
    pub local_isolate: *mut LocalIsolate,
    pub info: *mut ParseInfo,
    pub scanner: Scanner,
    pub preparser_zone: Zone,
    pub reusable_preparser: *mut PreParser,
    pub mode: ParserMode,
    pub maybe_wrapped_arguments: MaybeHandle<FixedArray>,
    pub source_range_map: *mut SourceRangeMap,
    pub compile_options: ScriptCompilerCompileOptions,
    /// For next_internal_namespace_export_name().
    pub number_of_named_namespace_exports: i32,
    /// Other information which will be stored in Parser and moved to Isolate after
    /// parsing.
    pub use_counts: [i32; UseCounterFeature::UseCounterFeatureCount as usize],
    pub total_preparse_skipped: i32,
    pub allow_lazy: bool,
    pub temp_zoned: bool,
    pub consumed_preparse_data: *mut ConsumedPreparseData,
    pub preparse_data_buffer: VectorWasmType,
    /// If not NO_SOURCE_POSITION, indicates that the first function literal
    /// encountered is a dynamic function, see create_dynamic_function(). This field
    /// indicates the correct position of the ')' that closes the parameter list.
    /// After that ')' is encountered, this field is reset to NO_SOURCE_POSITION.
    pub parameters_end_pos: i32,
    pub parsing_dynamic_function_declaration: bool,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ParserMode {
    PARSE_LAZILY,
    PARSE_EAGERLY,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExportClauseData {
    pub export_name: *const AstRawString,
    pub local_name: *const AstRawString,
    pub location: ScannerLocation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamedImport {
    pub import_name: *const AstRawString,
    pub local_name: *const AstRawString,
    pub location: ScannerLocation,
}

impl NamedImport {
    #[inline]
    pub unsafe fn new(
        import_name: *const AstRawString,
        local_name: *const AstRawString,
        location: ScannerLocation,
    ) -> Self {
        Self { import_name, local_name, location }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParserTemplateLiteral {
    pub _empty: [u8; 8],
    pub cooked: ZoneList<*const AstRawString>,
    pub raw: ZoneList<*const AstRawString>,
    pub expressions: ZoneList<*mut Expression>,
    pub pos: i32,
}

impl ParserTemplateLiteral {
    #[inline]
    pub unsafe fn new(zone: *mut Zone, pos: i32) -> Self {
        Self {
            _empty: [0; 8],
            cooked: ZoneList::<*const AstRawString>::new(8, zone),
            raw: ZoneList::<*const AstRawString>::new(8, zone),
            expressions: ZoneList::<*mut Expression>::new(8, zone),
            pos,
        }
    }

    #[inline]
    pub unsafe fn cooked(this: *const Self) -> *const ZoneList<*const AstRawString> { &raw const (*this).cooked }

    #[inline]
    pub unsafe fn raw(this: *const Self) -> *const ZoneList<*const AstRawString> { &raw const (*this).raw }

    #[inline]
    pub unsafe fn expressions(this: *const Self) -> *const ZoneList<*mut Expression> { &raw const (*this).expressions }

    #[inline]
    pub unsafe fn position(this: *const Self) -> i32 { (*this).pos }

    #[inline]
    pub unsafe fn add_template_span(
        this: *mut Self,
        cooked: *const AstRawString,
        raw: *const AstRawString,
        end: i32,
        zone: *mut Zone,
    ) {
        ZoneList::<*const AstRawString>::add_2(&raw mut (*this).cooked, cooked, zone);
        ZoneList::<*const AstRawString>::add_2(&raw mut (*this).raw, raw, zone);
    }

    #[inline]
    pub unsafe fn add_expression(this: *mut Self, expression: *mut Expression, zone: *mut Zone) {
        ZoneList::<*mut Expression>::add_2(&raw mut (*this).expressions, expression, zone);
    }
}

impl Parser {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if !(*this).reusable_preparser.is_null() {
            PreParser::destroy((*this).reusable_preparser);
            rt::operator_delete((*this).reusable_preparser as *mut rt::c_void);
        }
        (*this).reusable_preparser = std::ptr::null_mut::<PreParser>();
        VectorWasmType::destroy(&raw mut (*this).preparse_data_buffer);
        Zone::destroy(&raw mut (*this).preparser_zone);
        Scanner::destroy(&raw mut (*this).scanner);
        ParserBaseParser::destroy(this as *mut ParserBaseParser);
    }

    #[inline]
    pub unsafe fn debug_magic_comment_locations(this: *const Self) -> *const DebugMagicCommentLocations {
        Scanner::debug_magic_comment_locations(&raw const (*this).scanner)
    }

    #[inline]
    pub unsafe fn allows_lazy_parsing_without_unresolved_variables(this: *const Self) -> bool {
        !ParserBaseParser::maybe_parsing_arrowhead(this as *const ParserBaseParser)
            && Scope::allows_lazy_parsing_without_unresolved_variables(
                ParserBaseParser::scope(this as *const ParserBaseParser),
                (*this).base.original_scope,
            )
    }

    #[inline]
    pub unsafe fn parse_lazily(this: *const Self) -> bool { matches!((*this).mode, ParserMode::PARSE_LAZILY) }

    #[inline]
    pub unsafe fn new_temporary(this: *mut Self, name: *const AstRawString) -> *mut Variable {
        Scope::new_temporary(ParserBaseParser::scope(this as *const ParserBaseParser), name)
    }

    #[inline]
    pub unsafe fn reusable_preparser(this: *mut Self) -> *mut PreParser {
        if (*this).reusable_preparser.is_null() {
            let p = rt::operator_new(size_of::<PreParser>()) as *mut PreParser;
            PreParser::construct(
                p,
                &raw mut (*this).preparser_zone,
                &raw mut (*this).scanner,
                (*this).base.stack_limit,
                ParserBaseParser::ast_value_factory(this as *const ParserBaseParser),
                ParserBaseParser::pending_error_handler_mut(this as *mut ParserBaseParser),
                (*this).base.runtime_call_stats,
                (*this).base.v8_file_logger,
                *ParserBaseParser::flags(this as *const ParserBaseParser),
                (*this).base.parsing_on_main_thread,
            );
            (*this).reusable_preparser = p;
            ParserBasePreParser::set_allow_eval_cache(
                (*this).reusable_preparser as *mut ParserBasePreParser,
                ParserBaseParser::allow_eval_cache(this as *const ParserBaseParser),
            );
            if ParserBaseParser::has_module_in_scope_chain(this as *const ParserBaseParser) {
                ParserBasePreParser::set_has_module_in_scope_chain(
                    (*this).reusable_preparser as *mut ParserBasePreParser,
                );
            }
            VectorWasmType::reserve_3(&raw mut (*this).preparse_data_buffer, 128);
        }
        (*this).reusable_preparser
    }

    #[inline]
    pub unsafe fn identifier_equals(
        this: *mut Self,
        identifier: *const AstRawString,
        other: *const AstRawString,
    ) -> bool {
        identifier == other
    }

    #[inline]
    pub unsafe fn has_checked_syntax(this: *mut Self) -> bool {
        DeclarationScope::has_checked_syntax(Scope::get_declaration_scope(ParserBaseParser::scope(
            this as *const ParserBaseParser,
        )))
    }

    #[inline]
    pub unsafe fn initialize_object_literal(this: *mut Self, object_literal: *mut ObjectLiteral) -> *mut ObjectLiteral {
        ObjectLiteral::calculate_emit_store(
            object_literal,
            ParserBaseParser::main_zone(this as *const ParserBaseParser),
        );
        object_literal
    }

    /// Helper functions for recursive descent.
    #[inline(always)]
    pub unsafe fn is_eval(this: *const Self, identifier: *const AstRawString) -> bool {
        identifier == AstValueFactory::eval_string(ParserBaseParser::ast_value_factory(this as *const ParserBaseParser))
    }

    #[inline(always)]
    pub unsafe fn is_arguments(this: *const Self, identifier: *const AstRawString) -> bool {
        identifier
            == AstValueFactory::arguments_string(ParserBaseParser::ast_value_factory(this as *const ParserBaseParser))
    }

    #[inline(always)]
    pub unsafe fn is_eval_or_arguments(this: *const Self, identifier: *const AstRawString) -> bool {
        Self::is_eval(this, identifier) || Self::is_arguments(this, identifier)
    }

    /// Returns true if the expression is of type "this.foo".
    #[inline(always)]
    pub unsafe fn is_this_property(expression: *mut Expression) -> bool {
        let property = AstNode::as_property(expression as *mut AstNode);
        !property.is_null() && (*Property::obj(property)).base.is_this_expression()
    }

    /// Returns true if the expression is of type "obj.#foo" or "obj?.#foo".
    #[inline(always)]
    pub unsafe fn is_private_reference(expression: *mut Expression) -> bool {
        let mut property = AstNode::as_property(expression as *mut AstNode);
        if (*expression).base.is_optional_chain() {
            let expr_inner = (*AstNode::as_optional_chain(expression as *mut AstNode)).expression();
            property = AstNode::as_property(expr_inner as *mut AstNode);
        }
        !property.is_null() && Property::is_private_reference(property)
    }

    /// This returns true if the expression is an identifier (wrapped
    /// inside a variable proxy).  We exclude the case of 'this', which
    /// has been converted to a variable proxy.
    #[inline(always)]
    pub unsafe fn is_identifier(expression: *mut Expression) -> bool {
        let operand = AstNode::as_variable_proxy(expression as *mut AstNode);
        !operand.is_null() && !VariableProxy::is_new_target(operand)
    }

    #[inline(always)]
    pub unsafe fn as_identifier(expression: *mut Expression) -> *const AstRawString {
        VariableProxy::raw_name(AstNode::as_variable_proxy(expression as *mut AstNode))
    }

    #[inline(always)]
    pub unsafe fn is_constructor(this: *const Self, identifier: *const AstRawString) -> bool {
        identifier
            == AstValueFactory::constructor_string(ParserBaseParser::ast_value_factory(this as *const ParserBaseParser))
    }

    #[inline(always)]
    pub unsafe fn is_boilerplate_property(property: *mut ObjectLiteralProperty) -> bool {
        !ObjectLiteralProperty::is_prototype(property)
    }

    #[inline(always)]
    pub unsafe fn extension(this: *const Self) -> *mut Extension { ParseInfo::extension((*this).info) }

    #[inline(always)]
    pub unsafe fn parsing_extension(this: *const Self) -> bool { !Self::extension(this).is_null() }

    #[inline(always)]
    pub unsafe fn is_native(this: *const Self, expr: *mut Expression) -> bool {
        (*expr).base.is_variable_proxy()
            && VariableProxy::raw_name(AstNode::as_variable_proxy(expr as *mut AstNode))
                == AstValueFactory::native_string(ParserBaseParser::ast_value_factory(this as *const ParserBaseParser))
    }

    #[inline(always)]
    pub unsafe fn is_array_index(string: *const AstRawString, index: *mut u32) -> bool {
        AstRawString::as_array_index(string, index)
    }

    /// Returns true if the statement is an expression statement containing
    /// a single string literal.  If a second argument is given, the literal
    /// is also compared with it and the result is true only if they are equal.
    #[inline(always)]
    pub unsafe fn is_string_literal(this: *const Self, statement: *mut Statement, arg: *const AstRawString) -> bool {
        let e_stat = AstNode::as_expression_statement(statement as *mut AstNode);
        if e_stat.is_null() {
            return false;
        }
        let literal = AstNode::as_literal((*e_stat).expression() as *mut AstNode);
        if literal.is_null() || !(*literal).is_raw_string() {
            return false;
        }
        arg.is_null() || Literal::as_raw_string(literal) == arg
    }

    #[inline(always)]
    pub unsafe fn get_default_strings(
        this: *mut Self,
        default_string: *mut *const AstRawString,
        dot_default_string: *mut *const AstRawString,
    ) {
        *default_string =
            AstValueFactory::default_string(ParserBaseParser::ast_value_factory(this as *const ParserBaseParser));
        *dot_default_string =
            AstValueFactory::dot_default_string(ParserBaseParser::ast_value_factory(this as *const ParserBaseParser));
    }

    /// Functions for encapsulating the differences between parsing and preparsing;
    /// operations interleaved with the recursive descent.
    #[inline(always)]
    pub unsafe fn push_literal_name(this: *mut Self, id: *const AstRawString) {
        FuncNameInferrer::push_literal_name(&raw mut (*this).base.fni, id);
    }

    #[inline(always)]
    pub unsafe fn push_property_name(this: *mut Self, expression: *mut Expression) {
        if Expression::is_property_name(expression) {
            FuncNameInferrer::push_literal_name(
                &raw mut (*this).base.fni,
                Literal::as_raw_property_name(AstNode::as_literal(expression as *mut AstNode)),
            );
        } else {
            FuncNameInferrer::push_literal_name(
                &raw mut (*this).base.fni,
                AstValueFactory::computed_string(ParserBaseParser::ast_value_factory(this as *const ParserBaseParser)),
            );
        }
    }

    #[inline(always)]
    pub unsafe fn push_enclosing_name(this: *mut Self, name: *const AstRawString) {
        FuncNameInferrer::push_enclosing_name(&raw mut (*this).base.fni, name);
    }

    #[inline(always)]
    pub unsafe fn add_function_for_name_inference(this: *mut Self, func_to_infer: *mut FunctionLiteral) {
        FuncNameInferrer::add_function(&raw mut (*this).base.fni, func_to_infer);
    }

    #[inline(always)]
    pub unsafe fn infer_function_name(this: *mut Self) { FuncNameInferrer::infer(&raw mut (*this).base.fni); }

    /// Generate AST node that throws a reference_error with the given type.
    #[inline(always)]
    pub unsafe fn new_throw_reference_error(this: *mut Self, message: MessageTemplate, pos: i32) -> *mut Expression {
        Self::new_throw_error(this, FunctionId::NewReferenceError, message, pos)
    }

    #[inline]
    pub unsafe fn get_raw_name_from_identifier(this: *mut Self, arg: *const AstRawString) -> *const AstRawString { arg }

    #[inline]
    pub unsafe fn as_iteration_statement(this: *mut Self, s: *mut BreakableStatement) -> *mut IterationStatement {
        AstNode::as_iteration_statement(&raw mut (*s).base.base)
    }

    #[inline]
    pub unsafe fn failure_expression(this: *mut Self) -> *mut Expression {
        AstNodeFactory::failure_expression(ParserBaseParser::factory(this as *mut ParserBaseParser)) as *mut Expression
    }

    #[inline(always)]
    pub unsafe fn is_null_ast_raw_string(subject: *const AstRawString) -> bool { subject.is_null() }

    #[inline(always)]
    pub unsafe fn is_null<T: Copy>(subject: *mut T) -> bool { subject.is_null() }

    /// Deserialize the scope chain prior to parsing in which the script is going
    /// to be executed. If the script is a top-level script, or the scope chain
    /// consists of only a native context, maybe_outer_scope_info should be an
    /// empty handle.
    ///
    /// This only deserializes the scope chain, but doesn't connect the scopes to
    /// their corresponding scope infos. Therefore, looking up variables in the
    /// deserialized scopes is not possible.
    pub unsafe fn deserialize_scope_chain<IsolateT: Copy>(
        this: *mut Self,
        isolate: *mut IsolateT,
        info: *mut ParseInfo,
        maybe_outer_scope_info: MaybeDirectHandle<ScopeInfo>,
        mode: DeserializationMode,
        script: DirectHandle<Script>,
    ) where
        Scope: DeserializeScopeChain<IsolateT>,
    {
        Self::initialize_empty_scope_chain(this, info);
        let mut outer_scope_info = DirectHandle::<ScopeInfo>::new();
        if maybe_outer_scope_info.to_handle(&raw mut outer_scope_info) {
            let mut eval_from_script = script.deref();
            let mut eval_from_scope_info = <Tagged<ScopeInfo>>::new();
            if Script::has_eval_from_scope_info(eval_from_script.arrow()) {
                if (*ParseInfo::flags(info)).is_eval() {
                    // If we're compiling the eval string itself, we skip the script created
                    // for the eval script. This eval scope will be created by the parser as
                    // an unresolved scope.
                    eval_from_script = cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(
                        SharedFunctionInfo::script(Script::eval_from_shared(eval_from_script.arrow()).arrow()),
                    );
                }
                if Script::has_eval_from_scope_info(eval_from_script.arrow()) {
                    eval_from_scope_info = cast::<TaggedObject, Tagged<ScopeInfo>, ScopeInfo, Object>(
                        Script::eval_from_scope_info(eval_from_script.arrow()),
                    );
                }
            }
            (*this).base.original_scope = <Scope as DeserializeScopeChain<IsolateT>>::deserialize_scope_chain(
                isolate,
                ParserBaseParser::zone(this as *const ParserBaseParser),
                outer_scope_info.deref(),
                ParseInfo::script_scope(info),
                ParserBaseParser::ast_value_factory(this as *const ParserBaseParser),
                mode,
                eval_from_script,
                eval_from_scope_info,
                info,
            );
            let receiver_scope = Scope::get_receiver_scope((*this).base.original_scope);
            if Scope::has_receiver_to_deserialize(receiver_scope as *const Scope) {
                DeclarationScope::deserialize_receiver(
                    receiver_scope,
                    ParserBaseParser::ast_value_factory(this as *const ParserBaseParser),
                );
            }
            if ParseInfo::has_module_in_scope_chain(info) {
                ParserBaseParser::set_has_module_in_scope_chain(this as *mut ParserBaseParser);
            }
        }
    }

    pub unsafe fn post_process_parse_result<IsolateT: Copy, T: Copy>(
        this: *mut Self,
        isolate: *mut IsolateT,
        info: *mut ParseInfo,
        literal: *mut FunctionLiteral,
    ) where
        FactoryBase<T>: EmptyString + ReadOnlyRoots + AllocateRawWithImmortalMap + Isolate<IsolateT>,
        IsolateT: Factory<T> + StringTable,
        DirectHandle<InternalizedString>: IndirectHandle<IsolateT, InternalizedString>,
        PtrComprCageBase: New<IsolateT>,
        String: IsEqualTo<u8, IsolateT, { EqualityType::NoLengthCheck as i32 }>
            + IsEqualTo<u16, IsolateT, { EqualityType::NoLengthCheck as i32 }>,
        Tagged<InternalizedString>: DirectHandle_2<IsolateT, InternalizedString>,
        T: CanAllocateInReadOnlySpace + AllocationTypeForInPlaceInternalizableString,
        Tagged<SeqOneByteString>: Handle_2<IsolateT, SeqOneByteString>,
        Tagged<SeqTwoByteString>: Handle_2<IsolateT, SeqTwoByteString>,
    {
        ParseInfo::set_literal(info, literal);
        ParseInfo::set_language_mode(info, FunctionLiteral::language_mode(literal));
        if (*ParseInfo::flags(info)).is_eval() {
            ParseInfo::set_allow_eval_cache(info, ParserBaseParser::allow_eval_cache(this as *const ParserBaseParser));
        }
        if (*ParserBaseParser::flags(this as *const ParserBaseParser)).allow_heap_allocation() {
            AstValueFactory::internalize::<IsolateT, T>(ParseInfo::ast_value_factory(info), isolate);
        }
        let scope = Scope::as_declaration_scope(FunctionLiteral::scope(literal) as *mut Scope);
        // Top-level variables in a script can be accessed by other scripts.
        if Scope::is_script_scope(scope as *const Scope) {
            let range = Scope::locals(scope as *mut Scope);
            let mut begin = <ThreadedListBase<Variable>>::begin(range);
            let end = <ThreadedListBase<Variable>>::end(range);
            while !begin.eq(end) {
                let var = *<ThreadedListBaseIterator<Variable>>::deref(&raw mut begin);
                Variable::set_is_used(var);
                if !matches!(Variable::mode(var), VariableMode::Const)
                    || (*ParserBaseParser::flags(this as *const ParserBaseParser)).is_repl_mode()
                {
                    Variable::set_maybe_assigned_2(var);
                }
                <ThreadedListBaseIterator<Variable>>::inc(&raw mut begin);
            }
        }
        let mut has_stack_overflow = false;
        if !Rewriter::rewrite(info, &raw mut has_stack_overflow) || !DeclarationScope::analyze(info) {
            // Null out the literal to indicate that something failed.
            ParseInfo::set_literal(info, std::ptr::null_mut::<FunctionLiteral>());
            if has_stack_overflow {
                // Propagate stack overflow state from Rewriter to parser.
                ParserBaseParser::set_stack_overflow(this as *mut ParserBaseParser);
            }
        }
    }

    #[inline(always)]
    pub unsafe fn is_iteration_statement(subject: *mut Statement) -> bool {
        !AstNode::as_iteration_statement(subject as *mut AstNode).is_null()
    }

    /// Non-null empty string.
    #[inline(always)]
    pub unsafe fn empty_identifier_string(this: *const Self) -> *const AstRawString {
        AstValueFactory::empty_string(ParserBaseParser::ast_value_factory(this as *const ParserBaseParser))
    }

    #[inline(always)]
    pub unsafe fn is_empty_identifier(this: *const Self, subject: *const AstRawString) -> bool {
        AstRawString::is_empty(subject)
    }

    /// Producing data during the recursive descent.
    #[inline(always)]
    pub unsafe fn get_symbol(this: *const Self) -> *const AstRawString {
        let result = Scanner::current_symbol(
            ParserBaseParser::scanner(this as *const ParserBaseParser),
            ParserBaseParser::ast_value_factory(this as *const ParserBaseParser),
        );
        result
    }

    #[inline(always)]
    pub unsafe fn get_identifier(this: *const Self) -> *const AstRawString { Self::get_symbol(this) }

    #[inline(always)]
    pub unsafe fn get_number_as_symbol(this: *const Self) -> *const AstRawString {
        let double_value = Scanner::double_value(ParserBaseParser::scanner(this as *const ParserBaseParser));
        rt::local!(array, [i8; 100]);
        let string = double_to_string_view(double_value, array_vector::<i8, 100>(array));
        AstValueFactory::get_one_byte_string(
            ParserBaseParser::ast_value_factory(this as *const ParserBaseParser),
            one_byte_vector_with_length(string.data(), string.length()),
        )
    }

    #[inline]
    pub unsafe fn this_expression(this: *mut Self) -> *mut ThisExpression {
        ParserBaseParser::use_this(this as *mut ParserBaseParser);
        AstNodeFactory::this_expression(ParserBaseParser::factory(this as *mut ParserBaseParser))
    }

    #[inline]
    pub unsafe fn new_this_expression(this: *mut Self, pos: i32) -> *mut ThisExpression {
        ParserBaseParser::use_this(this as *mut ParserBaseParser);
        AstNodeFactory::new_this_expression(ParserBaseParser::factory(this as *mut ParserBaseParser), pos)
    }

    #[inline(always)]
    pub unsafe fn expression_from_private_name(
        this: *mut Self,
        private_name_scope: *mut PrivateNameScopeIterator,
        name: *const AstRawString,
        start_position: i32,
    ) -> *mut VariableProxy {
        let proxy = AstNodeFactory::new_variable_proxy_ast_raw_string(
            AstNodeFactory::ast_node_factory(ParserBaseParser::factory(this as *mut ParserBaseParser)),
            name,
            VariableKind::NORMAL_VARIABLE,
            start_position,
        );
        PrivateNameScopeIterator::add_unresolved_private_name(private_name_scope, proxy);
        proxy
    }

    #[inline(always)]
    pub unsafe fn expression_from_identifier(
        this: *mut Self,
        name: *const AstRawString,
        start_position: i32,
        infer: StrongAlias<InferNameTag, bool>,
    ) -> *mut VariableProxy {
        if *StrongAlias::<InferNameTag, bool>::to_bool(&raw const infer) {
            FuncNameInferrer::push_variable_name(&raw mut (*this).base.fni, name);
        }
        ExpressionScope::<ParserTypesParser, Self>::new_variable::<
            FuncNameInferrer,
            AstNodeFactory,
            ParserFormalParameters,
            *mut BreakableStatement,
        >(ParserBaseParser::expression_scope(this as *const ParserBaseParser), name, start_position)
    }

    #[inline(always)]
    pub unsafe fn declare_identifier(this: *mut Self, name: *const AstRawString, start_position: i32) {
        ExpressionScope::<ParserTypesParser, Self>::declare(
            ParserBaseParser::expression_scope(this as *const ParserBaseParser),
            name,
            start_position,
        );
    }

    #[inline(always)]
    pub unsafe fn declare_catch_variable_name(
        this: *mut Self,
        scope: *mut Scope,
        name: *const AstRawString,
    ) -> *mut Variable {
        Scope::declare_catch_variable_name(scope, name)
    }

    #[inline(always)]
    pub unsafe fn new_class_property_list(this: *const Self, size: i32) -> *mut ZoneList<*mut ClassLiteralProperty> {
        Zone::make::<ZoneList<*mut ClassLiteralProperty>>(
            ParserBaseParser::zone(this as *const ParserBaseParser),
            ZoneList::<*mut ClassLiteralProperty>::new(size, ParserBaseParser::zone(this as *const ParserBaseParser)),
        )
    }

    #[inline(always)]
    pub unsafe fn new_class_static_element_list(
        this: *const Self,
        size: i32,
    ) -> *mut ZoneList<*mut ClassLiteralStaticElement> {
        Zone::make::<ZoneList<*mut ClassLiteralStaticElement>>(
            ParserBaseParser::zone(this as *const ParserBaseParser),
            ZoneList::<*mut ClassLiteralStaticElement>::new(
                size,
                ParserBaseParser::zone(this as *const ParserBaseParser),
            ),
        )
    }

    #[inline(always)]
    pub unsafe fn new_throw_statement(this: *mut Self, exception: *mut Expression, pos: i32) -> *mut Statement {
        AstNodeFactory::new_expression_statement(
            ParserBaseParser::factory(this as *mut ParserBaseParser),
            AstNodeFactory::new_throw(ParserBaseParser::factory(this as *mut ParserBaseParser), exception, pos)
                as *mut Expression,
            pos,
        ) as *mut Statement
    }

    #[inline(always)]
    pub unsafe fn add_formal_parameter(
        this: *mut Self,
        parameters: *mut ParserFormalParameters,
        pattern: *mut Expression,
        initializer: *mut Expression,
        initializer_end_position: i32,
        is_rest: bool,
    ) {
        FormalParametersBase::update_arity_and_function_length(
            parameters as *mut FormalParametersBase,
            !initializer.is_null(),
            is_rest,
        );
        let parameter = Zone::make::<ParserFormalParametersParameter>(
            Scope::zone((*parameters).base.scope as *const Scope),
            ParserFormalParametersParameter::new(
                pattern,
                initializer,
                (*Scanner::location(ParserBaseParser::scanner(this as *const ParserBaseParser))).beg_pos,
                initializer_end_position,
                is_rest,
            ),
        );
        ThreadedListBaseParserFormalParametersParameter::add(&raw mut (*parameters).params, parameter);
    }

    #[inline(always)]
    pub unsafe fn declare_formal_parameters(this: *mut Self, parameters: *mut ParserFormalParameters) {
        let is_simple = (*parameters).base.is_simple;
        let scope = (*parameters).base.scope;
        if !is_simple {
            DeclarationScope::make_parameters_non_simple(scope);
        }
        let mut begin = ThreadedListBaseParserFormalParametersParameter::begin(&raw mut (*parameters).params);
        let end = ThreadedListBaseParserFormalParametersParameter::end(&raw mut (*parameters).params);
        while !begin.eq(end) {
            let parameter = *<ThreadedListBaseIterator<ParserFormalParametersParameter>>::deref(&raw mut begin);
            let is_optional = !ParserFormalParametersParameter::initializer(parameter).is_null();
            // If the parameter list is simple, declare the parameters normally with
            // their names. If the parameter list is not simple, declare a temporary
            // for each parameter - the corresponding named variable is declared by
            // build_parameter_initialization_block.
            DeclarationScope::declare_parameter(
                scope,
                if is_simple {
                    ParserFormalParametersParameter::name(parameter)
                } else {
                    AstValueFactory::empty_string(ParserBaseParser::ast_value_factory(this as *const ParserBaseParser))
                },
                if is_simple { VariableMode::Var } else { VariableMode::Temporary },
                is_optional,
                ParserFormalParametersParameter::is_rest(parameter),
                ParserBaseParser::ast_value_factory(this as *const ParserBaseParser),
                (*parameter).position,
            );
            <ThreadedListBaseIterator<ParserFormalParametersParameter>>::inc(&raw mut begin);
        }
    }

    #[inline(always)]
    pub unsafe fn count_usage(this: *mut Self, feature: UseCounterFeature) {
        let p = (&raw mut (*this).use_counts as *mut i32).offset(feature as isize);
        *p = (*p).wrapping_add(1);
    }

    /// Returns true iff we're parsing the first function literal during
    /// create_dynamic_function().
    #[inline(always)]
    pub unsafe fn parsing_dynamic_function_declaration(this: *const Self) -> bool {
        (*this).parsing_dynamic_function_declaration
    }

    #[inline(always)]
    pub unsafe fn convert_binary_to_nary_operation_source_range(
        this: *mut Self,
        binary_op: *mut BinaryOperation,
        nary_op: *mut NaryOperation,
    ) {
        if (*this).source_range_map.is_null() {
            return;
        }
        let ranges = SourceRangeMap::find((*this).source_range_map, binary_op as *mut ZoneObject)
            as *mut BinaryOperationSourceRanges;
        if ranges.is_null() {
            return;
        }
        let range = BinaryOperationSourceRanges::get_range(ranges, SourceRangeKind::Right);
        SourceRangeMap::insert_nary_operation(
            (*this).source_range_map,
            nary_op,
            Zone::make::<NaryOperationSourceRanges>(
                ParserBaseParser::zone(this as *const ParserBaseParser),
                NaryOperationSourceRanges::new(
                    ParserBaseParser::zone(this as *const ParserBaseParser),
                    &raw const range,
                ),
            ),
        );
    }

    #[inline(always)]
    pub unsafe fn append_nary_operation_source_range(
        this: *mut Self,
        node: *mut NaryOperation,
        range: *const SourceRange,
    ) {
        if (*this).source_range_map.is_null() {
            return;
        }
        let ranges =
            SourceRangeMap::find((*this).source_range_map, node as *mut ZoneObject) as *mut NaryOperationSourceRanges;
        if ranges.is_null() {
            return;
        }
        NaryOperationSourceRanges::add_range(ranges, range);
    }

    #[inline(always)]
    pub unsafe fn record_block_source_range(this: *mut Self, node: *mut Block, continuation_position: i32) {
        if (*this).source_range_map.is_null() {
            return;
        }
        SourceRangeMap::insert(
            (*this).source_range_map,
            node,
            Zone::make::<BlockSourceRanges>(
                ParserBaseParser::zone(this as *const ParserBaseParser),
                BlockSourceRanges::new(continuation_position),
            ),
        );
    }

    #[inline(always)]
    pub unsafe fn record_case_clause_source_range(
        this: *mut Self,
        node: *mut CaseClause,
        body_range: *const SourceRange,
    ) {
        if (*this).source_range_map.is_null() {
            return;
        }
        SourceRangeMap::insert_case_clause(
            (*this).source_range_map,
            node,
            Zone::make::<CaseClauseSourceRanges>(
                ParserBaseParser::zone(this as *const ParserBaseParser),
                CaseClauseSourceRanges::new(*body_range),
            ),
        );
    }

    #[inline(always)]
    pub unsafe fn append_conditional_chain_source_range(
        this: *mut Self,
        node: *mut ConditionalChain,
        range: *const SourceRange,
    ) {
        if (*this).source_range_map.is_null() {
            return;
        }
        let mut ranges = SourceRangeMap::find((*this).source_range_map, node as *mut ZoneObject)
            as *mut ConditionalChainSourceRanges;
        if ranges.is_null() {
            SourceRangeMap::insert_conditional_chain(
                (*this).source_range_map,
                node,
                Zone::make::<ConditionalChainSourceRanges>(
                    ParserBaseParser::zone(this as *const ParserBaseParser),
                    ConditionalChainSourceRanges::new(ParserBaseParser::zone(this as *const ParserBaseParser)),
                ),
            );
        }
        ranges = SourceRangeMap::find((*this).source_range_map, node as *mut ZoneObject)
            as *mut ConditionalChainSourceRanges;
        if ranges.is_null() {
            return;
        }
        ConditionalChainSourceRanges::add_then_ranges(ranges, range);
    }

    #[inline(always)]
    pub unsafe fn append_conditional_chain_else_source_range(
        this: *mut Self,
        node: *mut ConditionalChain,
        range: *const SourceRange,
    ) {
        if (*this).source_range_map.is_null() {
            return;
        }
        let ranges = SourceRangeMap::find((*this).source_range_map, node as *mut ZoneObject)
            as *mut ConditionalChainSourceRanges;
        if ranges.is_null() {
            return;
        }
        ConditionalChainSourceRanges::add_else_range(ranges, range);
    }

    #[inline(always)]
    pub unsafe fn record_conditional_source_range(
        this: *mut Self,
        node: *mut Expression,
        then_range: *const SourceRange,
        else_range: *const SourceRange,
    ) {
        if (*this).source_range_map.is_null() {
            return;
        }
        SourceRangeMap::insert_conditional(
            (*this).source_range_map,
            AstNode::as_conditional(node as *mut AstNode),
            Zone::make::<ConditionalSourceRanges>(
                ParserBaseParser::zone(this as *const ParserBaseParser),
                ConditionalSourceRanges::new(*then_range, *else_range),
            ),
        );
    }

    #[inline(always)]
    pub unsafe fn record_function_literal_source_range(this: *mut Self, node: *mut FunctionLiteral) {
        if (*this).source_range_map.is_null() {
            return;
        }
        SourceRangeMap::insert_function_literal(
            (*this).source_range_map,
            node,
            Zone::make::<FunctionLiteralSourceRanges>(
                ParserBaseParser::zone(this as *const ParserBaseParser),
                FunctionLiteralSourceRanges::new(),
            ),
        );
    }

    #[inline(always)]
    pub unsafe fn record_binary_operation_source_range(
        this: *mut Self,
        node: *mut Expression,
        right_range: *const SourceRange,
    ) {
        if (*this).source_range_map.is_null() {
            return;
        }
        SourceRangeMap::insert_binary_operation(
            (*this).source_range_map,
            AstNode::as_binary_operation(node as *mut AstNode),
            Zone::make::<BinaryOperationSourceRanges>(
                ParserBaseParser::zone(this as *const ParserBaseParser),
                BinaryOperationSourceRanges::new(*right_range),
            ),
        );
    }

    #[inline(always)]
    pub unsafe fn record_jump_statement_source_range(
        this: *mut Self,
        node: *mut Statement,
        continuation_position: i32,
    ) {
        if (*this).source_range_map.is_null() {
            return;
        }
        SourceRangeMap::insert_jump_statement(
            (*this).source_range_map,
            node as *mut JumpStatement,
            Zone::make::<JumpStatementSourceRanges>(
                ParserBaseParser::zone(this as *const ParserBaseParser),
                JumpStatementSourceRanges::new(continuation_position),
            ),
        );
    }

    #[inline(always)]
    pub unsafe fn record_if_statement_source_range(
        this: *mut Self,
        node: *mut Statement,
        then_range: *const SourceRange,
        else_range: *const SourceRange,
    ) {
        if (*this).source_range_map.is_null() {
            return;
        }
        SourceRangeMap::insert_if_statement(
            (*this).source_range_map,
            AstNode::as_if_statement(node as *mut AstNode),
            Zone::make::<IfStatementSourceRanges>(
                ParserBaseParser::zone(this as *const ParserBaseParser),
                IfStatementSourceRanges::new(*then_range, *else_range),
            ),
        );
    }

    #[inline(always)]
    pub unsafe fn record_iteration_statement_source_range(
        this: *mut Self,
        node: *mut IterationStatement,
        body_range: *const SourceRange,
    ) {
        if (*this).source_range_map.is_null() {
            return;
        }
        SourceRangeMap::insert_iteration_statement(
            (*this).source_range_map,
            node,
            Zone::make::<IterationStatementSourceRanges>(
                ParserBaseParser::zone(this as *const ParserBaseParser),
                IterationStatementSourceRanges::new(*body_range),
            ),
        );
    }

    /// Used to record source ranges of expressions associated with optional chain:
    #[inline(always)]
    pub unsafe fn record_expression_source_range(
        this: *mut Self,
        node: *mut Expression,
        right_range: *const SourceRange,
    ) {
        if (*this).source_range_map.is_null() {
            return;
        }
        SourceRangeMap::insert_expression(
            (*this).source_range_map,
            node,
            Zone::make::<ExpressionSourceRanges>(
                ParserBaseParser::zone(this as *const ParserBaseParser),
                ExpressionSourceRanges::new(*right_range),
            ),
        );
    }

    #[inline(always)]
    pub unsafe fn record_suspend_source_range(this: *mut Self, node: *mut Expression, continuation_position: i32) {
        if (*this).source_range_map.is_null() {
            return;
        }
        SourceRangeMap::insert_suspend(
            (*this).source_range_map,
            node as *mut Suspend,
            Zone::make::<SuspendSourceRanges>(
                ParserBaseParser::zone(this as *const ParserBaseParser),
                SuspendSourceRanges::new(continuation_position),
            ),
        );
    }

    #[inline(always)]
    pub unsafe fn record_switch_statement_source_range(
        this: *mut Self,
        node: *mut Statement,
        continuation_position: i32,
    ) {
        if (*this).source_range_map.is_null() {
            return;
        }
        SourceRangeMap::insert_switch_statement(
            (*this).source_range_map,
            AstNode::as_switch_statement(node as *mut AstNode),
            Zone::make::<SwitchStatementSourceRanges>(
                ParserBaseParser::zone(this as *const ParserBaseParser),
                SwitchStatementSourceRanges::new(continuation_position),
            ),
        );
    }

    #[inline(always)]
    pub unsafe fn record_throw_source_range(this: *mut Self, node: *mut Statement, continuation_position: i32) {
        if (*this).source_range_map.is_null() {
            return;
        }
        let expr_stmt = node as *mut ExpressionStatement;
        let throw_expr = AstNode::as_throw((*expr_stmt).expression() as *mut AstNode);
        SourceRangeMap::insert_throw(
            (*this).source_range_map,
            throw_expr,
            Zone::make::<ThrowSourceRanges>(
                ParserBaseParser::zone(this as *const ParserBaseParser),
                ThrowSourceRanges::new(continuation_position),
            ),
        );
    }

    #[inline(always)]
    pub unsafe fn record_try_catch_statement_source_range(
        this: *mut Self,
        node: *mut TryCatchStatement,
        body_range: *const SourceRange,
    ) {
        if (*this).source_range_map.is_null() {
            return;
        }
        SourceRangeMap::insert_try_catch_statement(
            (*this).source_range_map,
            node,
            Zone::make::<TryCatchStatementSourceRanges>(
                ParserBaseParser::zone(this as *const ParserBaseParser),
                TryCatchStatementSourceRanges::new(*body_range),
            ),
        );
    }

    #[inline(always)]
    pub unsafe fn record_try_finally_statement_source_range(
        this: *mut Self,
        node: *mut TryFinallyStatement,
        body_range: *const SourceRange,
    ) {
        if (*this).source_range_map.is_null() {
            return;
        }
        SourceRangeMap::insert_try_finally_statement(
            (*this).source_range_map,
            node,
            Zone::make::<TryFinallyStatementSourceRanges>(
                ParserBaseParser::zone(this as *const ParserBaseParser),
                TryFinallyStatementSourceRanges::new(*body_range),
            ),
        );
    }

    #[inline(always)]
    pub unsafe fn get_embedder_compile_hint(
        this: *mut Self,
        current_compile_hint: EagerCompileHint,
        position: i32,
    ) -> EagerCompileHint {
        if matches!(current_compile_hint, EagerCompileHint::ShouldLazyCompile) {
            let callback = ParseInfo::compile_hint_callback((*this).info);
            if !callback.is_none() && rt::known(callback)(position, ParseInfo::compile_hint_callback_data((*this).info))
            {
                return EagerCompileHint::ShouldEagerCompile;
            }
        }
        current_compile_hint
    }

    #[inline]
    pub unsafe fn info(this: *const Self) -> *mut ParseInfo { (*this).info }

    #[inline]
    pub unsafe fn preparse_data_buffer(this: *mut Self) -> *mut VectorWasmType { &raw mut (*this).preparse_data_buffer }
}

impl rt::Destroy for Parser {
    #[inline(always)]
    unsafe fn destroy(this: *mut Parser) { Parser::destroy(this) }
}

pub trait HasCheckedSyntax: Sized {
    unsafe fn has_checked_syntax(this: *mut Self) -> bool;
}

impl HasCheckedSyntax for Parser {
    #[inline(always)]
    unsafe fn has_checked_syntax(this: *mut Self) -> bool { Parser::has_checked_syntax(this) }
}

pub trait IsEval<T>: Sized {
    unsafe fn is_eval(this: *const Self, identifier: T) -> bool;
}

impl IsEval<*const AstRawString> for Parser {
    #[inline(always)]
    unsafe fn is_eval(this: *const Self, identifier: *const AstRawString) -> bool { Parser::is_eval(this, identifier) }
}

pub trait IsArguments<T>: Sized {
    unsafe fn is_arguments(this: *const Self, identifier: T) -> bool;
}

impl IsArguments<*const AstRawString> for Parser {
    #[inline(always)]
    unsafe fn is_arguments(this: *const Self, identifier: *const AstRawString) -> bool {
        Parser::is_arguments(this, identifier)
    }
}

pub trait IsEvalOrArguments<T>: Sized {
    unsafe fn is_eval_or_arguments(this: *const Self, identifier: T) -> bool;
}

impl IsEvalOrArguments<*const AstRawString> for Parser {
    #[inline(always)]
    unsafe fn is_eval_or_arguments(this: *const Self, identifier: *const AstRawString) -> bool {
        Parser::is_eval_or_arguments(this, identifier)
    }
}

pub trait IsIdentifier<T>: Sized {
    unsafe fn is_identifier(expression: T) -> bool;
}

impl IsIdentifier<*mut Expression> for Parser {
    #[inline(always)]
    unsafe fn is_identifier(expression: *mut Expression) -> bool { Parser::is_identifier(expression) }
}

pub trait AsIdentifier<T, U>: Sized {
    unsafe fn as_identifier(expression: T) -> U;
}

impl AsIdentifier<*mut Expression, *const AstRawString> for Parser {
    #[inline(always)]
    unsafe fn as_identifier(expression: *mut Expression) -> *const AstRawString { Parser::as_identifier(expression) }
}

pub trait IsNull<T>: Sized {
    unsafe fn is_null(subject: T) -> bool;
}

impl IsNull<*const AstRawString> for Parser {
    #[inline(always)]
    unsafe fn is_null(subject: *const AstRawString) -> bool { Parser::is_null_ast_raw_string(subject) }
}

pub trait EmptyIdentifierString<T>: Sized {
    unsafe fn empty_identifier_string(this: *const Self) -> T;
}

impl EmptyIdentifierString<*const AstRawString> for Parser {
    #[inline(always)]
    unsafe fn empty_identifier_string(this: *const Self) -> *const AstRawString {
        Parser::empty_identifier_string(this)
    }
}

pub trait GetSymbol<T>: Sized {
    unsafe fn get_symbol(this: *const Self) -> T;
}

impl GetSymbol<*const AstRawString> for Parser {
    #[inline(always)]
    unsafe fn get_symbol(this: *const Self) -> *const AstRawString { Parser::get_symbol(this) }
}

pub trait GetIdentifier<T>: Sized {
    unsafe fn get_identifier(this: *const Self) -> T;
}

impl GetIdentifier<*const AstRawString> for Parser {
    #[inline(always)]
    unsafe fn get_identifier(this: *const Self) -> *const AstRawString { Parser::get_identifier(this) }
}

pub trait CountUsage: Sized {
    unsafe fn count_usage(this: *mut Self, feature: UseCounterFeature);
}

impl CountUsage for Parser {
    #[inline(always)]
    unsafe fn count_usage(this: *mut Self, feature: UseCounterFeature) { Parser::count_usage(this, feature) }
}

impl Parser {
    /// Factory methods.
    pub unsafe fn default_constructor(
        this: *mut Self,
        name: *const AstRawString,
        call_super: bool,
        pos: i32,
    ) -> *mut FunctionLiteral {
        let parameter_count: i32 = 0;
        let kind: FunctionKind =
            if call_super { FunctionKind::DefaultDerivedConstructor } else { FunctionKind::DefaultBaseConstructor };
        let function_scope =
            ParserBaseParser::new_function_scope(this as *const ParserBaseParser, kind, std::ptr::null_mut::<Zone>());
        Self::set_language_mode(this, function_scope as *mut Scope, LanguageMode::Strict);
        // Set start and end position to the same value
        Scope::set_start_position(function_scope as *mut Scope, pos);
        Scope::set_end_position(function_scope as *mut Scope, pos);
        rt::scoped!(
            ScopedList<*mut Statement>,
            body = <ScopedList<*mut Statement>>::new(ParserBaseParser::pointer_buffer(this as *mut ParserBaseParser))
        );
        let expected_property_count: i32 = {
            rt::object!(
                function_state = ParserBaseFunctionState::<Self, *mut BreakableStatement>::construct(
                    &raw mut (*this).base.function_state,
                    &raw mut (*this).base.scope,
                    function_scope
                )
            );
            // https://tc39.es/ecma262/#sec-runtime-semantics-classdefinitionevaluation
            //
            // 14.a
            //  ...
            //  iv. If F.[[ConstructorKind]] is DERIVED, then
            //    1. NOTE: This branch behaves similarly to constructor(...args) {
            //       super(...args); }. The most notable distinction is that while the
            //       aforementioned ECMA_SCRIPT source text observably calls the
            //       @@iterator method on %Array.prototype%, this function does not.
            //    2. Let func be ! F.[[GetPrototypeOf]]().
            //    3. If IsConstructor(func) is false, throw a TypeError exception.
            //    4. Let result be ? Construct(func, args, NewTarget).
            //  ...
            if call_super {
                let super_call_ref = Self::new_super_call_reference(this, pos);
                let call = AstNodeFactory::new_super_call_forward_args(
                    ParserBaseParser::factory(this as *mut ParserBaseParser),
                    super_call_ref,
                    pos,
                ) as *mut Expression;
                <ScopedList<*mut Statement>>::add(
                    &raw mut body,
                    &raw mut (*AstNodeFactory::new_return_statement(
                        ParserBaseParser::factory(this as *mut ParserBaseParser),
                        call,
                        pos,
                        ReturnStatement::FUNCTION_LITERAL_RETURN_POSITION,
                    ))
                    .base
                    .base,
                );
            }
            ParserBaseFunctionState::<Self, *mut BreakableStatement>::expected_property_count(function_state)
        };
        let function_literal = AstNodeFactory::new_function_literal(
            ParserBaseParser::factory(this as *mut ParserBaseParser),
            name,
            function_scope,
            &raw const body,
            expected_property_count,
            parameter_count,
            parameter_count,
            ParameterFlag::NoDuplicateParameters,
            FunctionSyntaxKind::AnonymousExpression,
            ParserBaseParser::default_eager_compile_hint(this as *const ParserBaseParser),
            pos,
            true,
            ParserBaseParser::get_next_info_id(this as *mut ParserBaseParser),
            std::ptr::null_mut::<ProducedPreparseData>(),
        );
        function_literal
    }

    pub unsafe fn make_auto_accessor_getter(
        this: *mut Self,
        name_proxy: *mut VariableProxy,
        name: *const AstRawString,
        is_static: bool,
        pos: i32,
    ) -> *mut FunctionLiteral {
        rt::scoped!(
            ScopedList<*mut Statement>,
            body = <ScopedList<*mut Statement>>::new(ParserBaseParser::pointer_buffer(this as *mut ParserBaseParser))
        );
        let function_scope = ParserBaseParser::new_function_scope(
            this as *const ParserBaseParser,
            if is_static { FunctionKind::StaticGetterFunction } else { FunctionKind::GetterFunction },
            std::ptr::null_mut::<Zone>(),
        );
        Self::set_language_mode(this, function_scope as *mut Scope, LanguageMode::Strict);
        Scope::set_start_position(function_scope as *mut Scope, pos);
        Scope::set_end_position(function_scope as *mut Scope, pos);
        {
            rt::object!(
                function_state = ParserBaseFunctionState::<Self, *mut BreakableStatement>::construct(
                    &raw mut (*this).base.function_state,
                    &raw mut (*this).base.scope,
                    function_scope
                )
            );
            <ScopedList<*mut Statement>>::add(
                &raw mut body,
                AstNodeFactory::new_auto_accessor_getter_body(
                    ParserBaseParser::factory(this as *mut ParserBaseParser),
                    name_proxy,
                    pos,
                ) as *mut Statement,
            );
        }
        // TODO(42202709): Enable lazy compilation by adding custom handling in
        //                 `Parser::do_parse_function`.
        DeclarationScope::set_force_eager_compilation(function_scope, true);
        let getter = AstNodeFactory::new_function_literal(
            ParserBaseParser::factory(this as *mut ParserBaseParser),
            std::ptr::null::<AstRawString>(),
            function_scope,
            &raw const body,
            0,
            0,
            0,
            ParameterFlag::NoDuplicateParameters,
            FunctionSyntaxKind::AccessorOrMethod,
            EagerCompileHint::ShouldEagerCompile,
            pos,
            true,
            ParserBaseParser::get_next_info_id(this as *mut ParserBaseParser),
            std::ptr::null_mut::<ProducedPreparseData>(),
        );
        let prefix: *const AstRawString = if !name.is_null() {
            AstValueFactory::get_space_string(ParserBaseParser::ast_value_factory(this as *const ParserBaseParser))
        } else {
            std::ptr::null::<AstRawString>()
        };
        Self::set_function_name(this, getter as *mut Expression, name, prefix);
        getter
    }

    pub unsafe fn make_auto_accessor_setter(
        this: *mut Self,
        name_proxy: *mut VariableProxy,
        name: *const AstRawString,
        is_static: bool,
        pos: i32,
    ) -> *mut FunctionLiteral {
        rt::scoped!(
            ScopedList<*mut Statement>,
            body = <ScopedList<*mut Statement>>::new(ParserBaseParser::pointer_buffer(this as *mut ParserBaseParser))
        );
        let function_scope = ParserBaseParser::new_function_scope(
            this as *const ParserBaseParser,
            if is_static { FunctionKind::StaticSetterFunction } else { FunctionKind::SetterFunction },
            std::ptr::null_mut::<Zone>(),
        );
        Self::set_language_mode(this, function_scope as *mut Scope, LanguageMode::Strict);
        Scope::set_start_position(function_scope as *mut Scope, pos);
        Scope::set_end_position(function_scope as *mut Scope, pos);
        DeclarationScope::declare_parameter(
            function_scope,
            AstValueFactory::empty_string(ParserBaseParser::ast_value_factory(this as *const ParserBaseParser)),
            VariableMode::Temporary,
            false,
            false,
            ParserBaseParser::ast_value_factory(this as *const ParserBaseParser),
            NO_SOURCE_POSITION,
        );
        {
            rt::object!(
                function_state = ParserBaseFunctionState::<Self, *mut BreakableStatement>::construct(
                    &raw mut (*this).base.function_state,
                    &raw mut (*this).base.scope,
                    function_scope
                )
            );
            <ScopedList<*mut Statement>>::add(
                &raw mut body,
                AstNodeFactory::new_auto_accessor_setter_body(
                    ParserBaseParser::factory(this as *mut ParserBaseParser),
                    name_proxy,
                    pos,
                ) as *mut Statement,
            );
        }
        // TODO(42202709): Enable lazy compilation by adding custom handling in
        //                 `Parser::do_parse_function`.
        DeclarationScope::set_force_eager_compilation(function_scope, true);
        let setter = AstNodeFactory::new_function_literal(
            ParserBaseParser::factory(this as *mut ParserBaseParser),
            std::ptr::null::<AstRawString>(),
            function_scope,
            &raw const body,
            0,
            1,
            0,
            ParameterFlag::NoDuplicateParameters,
            FunctionSyntaxKind::AccessorOrMethod,
            EagerCompileHint::ShouldEagerCompile,
            pos,
            true,
            ParserBaseParser::get_next_info_id(this as *mut ParserBaseParser),
            std::ptr::null_mut::<ProducedPreparseData>(),
        );
        let prefix: *const AstRawString = if !name.is_null() {
            AstValueFactory::set_space_string(ParserBaseParser::ast_value_factory(this as *const ParserBaseParser))
        } else {
            std::ptr::null::<AstRawString>()
        };
        Self::set_function_name(this, setter as *mut Expression, name, prefix);
        setter
    }

    pub unsafe fn new_auto_accessor_info(
        this: *mut Self,
        scope: *mut ClassScope,
        class_info: *mut ParserBaseClassInfoParser,
        name: *const AstRawString,
        is_static: bool,
        pos: i32,
    ) -> *mut AutoAccessorInfo {
        let accessor_storage_name_proxy = Self::create_synthetic_context_variable_proxy(
            this,
            scope,
            class_info,
            ParserBaseParser::auto_accessor_variable_name(
                this as *mut ParserBaseParser,
                ParserBaseParser::ast_value_factory(this as *const ParserBaseParser),
                {
                    let v = (*class_info).autoaccessor_count;
                    (*class_info).autoaccessor_count = v.wrapping_add(1);
                    v
                },
            ),
            is_static,
        );
        // The property value position will match the beginning of the "accessor"
        // keyword, which can be the same as the start of the parent class scope, use
        // the position of the next two characters to distinguish them.
        let getter =
            Self::make_auto_accessor_getter(this, accessor_storage_name_proxy, name, is_static, pos.wrapping_add(1));
        let setter =
            Self::make_auto_accessor_setter(this, accessor_storage_name_proxy, name, is_static, pos.wrapping_add(2));
        AstNodeFactory::new_auto_accessor_info(
            ParserBaseParser::factory(this as *mut ParserBaseParser),
            getter,
            setter,
            accessor_storage_name_proxy,
        )
    }

    pub unsafe fn new_class_literal_property_with_accessor_info(
        this: *mut Self,
        scope: *mut ClassScope,
        class_info: *mut ParserBaseClassInfoParser,
        name: *const AstRawString,
        key: *mut Expression,
        value: *mut Expression,
        is_static: bool,
        is_computed_name: bool,
        is_private: bool,
        pos: i32,
    ) -> *mut ClassLiteralProperty {
        let accessor_info = Self::new_auto_accessor_info(this, scope, class_info, name, is_static, pos);
        AstNodeFactory::new_class_literal_property_auto_accessor_info(
            ParserBaseParser::factory(this as *mut ParserBaseParser),
            key,
            value,
            accessor_info,
            is_static,
            is_computed_name,
            is_private,
        )
    }

    pub unsafe fn report_unexpected_token_at(
        this: *mut Self,
        mut location: ScannerLocation,
        token: TokenValue,
        mut message: MessageTemplate,
    ) {
        let mut arg: *const i8 = std::ptr::null::<i8>();
        match token {
            TokenValue::Eos => {
                message = MessageTemplate::UnexpectedEOS;
            }
            TokenValue::Smi | TokenValue::Number | TokenValue::BigInt => {
                message = MessageTemplate::UnexpectedTokenNumber;
            }
            TokenValue::String => {
                message = MessageTemplate::UnexpectedTokenString;
            }
            TokenValue::PrivateName | TokenValue::Identifier => {
                message = MessageTemplate::UnexpectedTokenIdentifier;
                // Use ReportMessageAt with the AstRawString parameter; skip the
                // ReportMessageAt below.
                ParserBaseParser::report_message_at::<AstRawString>(
                    this as *mut ParserBaseParser,
                    location,
                    message,
                    Self::get_identifier(this),
                );
                return;
            }
            TokenValue::Await | TokenValue::Enum => {
                message = MessageTemplate::UnexpectedReserved;
            }
            TokenValue::Let
            | TokenValue::Static
            | TokenValue::Yield
            | TokenValue::FutureStrictReservedWord => 'switch: {
                if is_strict(ParserBaseParser::language_mode(this as *mut ParserBaseParser)) {
                    message = MessageTemplate::UnexpectedStrictReserved;
                    break 'switch;
                }
                ParserBaseParser::report_message_at::<AstRawString>(
                    this as *mut ParserBaseParser,
                    location,
                    MessageTemplate::UnexpectedTokenIdentifier,
                    Self::get_identifier(this),
                );
                return;
            }
            TokenValue::TemplateSpan | TokenValue::TemplateTail => {
                message = MessageTemplate::UnexpectedTemplateString;
            }
            TokenValue::EscapedStrictReservedWord | TokenValue::EscapedKeyword => {
                message = MessageTemplate::InvalidEscapedReservedWord;
            }
            TokenValue::Illegal => {
                if Scanner::has_error(ParserBaseParser::scanner(this as *const ParserBaseParser)) {
                    message = Scanner::error(ParserBaseParser::scanner(this as *const ParserBaseParser));
                    location = *Scanner::error_location(ParserBaseParser::scanner(this as *const ParserBaseParser));
                } else {
                    message = MessageTemplate::InvalidOrUnexpectedToken;
                }
            }
            TokenValue::RegExpLiteral => {
                message = MessageTemplate::UnexpectedTokenRegExp;
            }
            _ => {
                let name = Token::string(token);
                arg = name;
            }
        }
        ParserBaseParser::report_message_at::<i8>(this as *mut ParserBaseParser, location, message, arg);
    }

    // ----------------------------------------------------------------------------
    // Implementation of Parser

    /// Returns true if we have a binary expression between two literals. In that
    /// case, *x will be changed to an expression which is the computed value.
    pub unsafe fn shortcut_literal_binary_expression(
        this: *mut Self,
        x: *mut *mut Expression,
        y: *mut Expression,
        op: TokenValue,
        pos: i32,
    ) -> bool {
        // Constant fold numeric operations.
        if Expression::is_number_literal(*x) && Expression::is_number_literal(y) {
            let x_val = (*AstNode::as_literal(*x as *mut AstNode)).as_number();
            let y_val = (*AstNode::as_literal(y as *mut AstNode)).as_number();
            match op {
                TokenValue::Add => {
                    *x = AstNodeFactory::new_number_literal(
                        ParserBaseParser::factory(this as *mut ParserBaseParser),
                        x_val + y_val,
                        pos,
                    ) as *mut Expression;
                    return true;
                }
                TokenValue::Sub => {
                    *x = AstNodeFactory::new_number_literal(
                        ParserBaseParser::factory(this as *mut ParserBaseParser),
                        x_val - y_val,
                        pos,
                    ) as *mut Expression;
                    return true;
                }
                TokenValue::Mul => {
                    *x = AstNodeFactory::new_number_literal(
                        ParserBaseParser::factory(this as *mut ParserBaseParser),
                        x_val * y_val,
                        pos,
                    ) as *mut Expression;
                    return true;
                }
                TokenValue::Div => {
                    *x = AstNodeFactory::new_number_literal(
                        ParserBaseParser::factory(this as *mut ParserBaseParser),
                        divide_f64(x_val, y_val),
                        pos,
                    ) as *mut Expression;
                    return true;
                }
                TokenValue::Mod => {
                    *x = AstNodeFactory::new_number_literal(
                        ParserBaseParser::factory(this as *mut ParserBaseParser),
                        modulo(x_val, y_val),
                        pos,
                    ) as *mut Expression;
                    return true;
                }
                TokenValue::BitOr => {
                    let value = double_to_int32(x_val) | double_to_int32(y_val);
                    *x = AstNodeFactory::new_number_literal(
                        ParserBaseParser::factory(this as *mut ParserBaseParser),
                        value as f64,
                        pos,
                    ) as *mut Expression;
                    return true;
                }
                TokenValue::BitAnd => {
                    let value = double_to_int32(x_val) & double_to_int32(y_val);
                    *x = AstNodeFactory::new_number_literal(
                        ParserBaseParser::factory(this as *mut ParserBaseParser),
                        value as f64,
                        pos,
                    ) as *mut Expression;
                    return true;
                }
                TokenValue::BitXor => {
                    let value = double_to_int32(x_val) ^ double_to_int32(y_val);
                    *x = AstNodeFactory::new_number_literal(
                        ParserBaseParser::factory(this as *mut ParserBaseParser),
                        value as f64,
                        pos,
                    ) as *mut Expression;
                    return true;
                }
                TokenValue::Shl => {
                    let value = shl_with_wraparound_i32(double_to_int32(x_val), double_to_int32(y_val));
                    *x = AstNodeFactory::new_number_literal(
                        ParserBaseParser::factory(this as *mut ParserBaseParser),
                        value as f64,
                        pos,
                    ) as *mut Expression;
                    return true;
                }
                TokenValue::Shr => {
                    let shift = (double_to_int32(y_val) & 0x1F) as u32;
                    let value = double_to_uint32(x_val) >> shift;
                    *x = AstNodeFactory::new_number_literal(
                        ParserBaseParser::factory(this as *mut ParserBaseParser),
                        value as f64,
                        pos,
                    ) as *mut Expression;
                    return true;
                }
                TokenValue::Sar => {
                    let shift = (double_to_int32(y_val) & 0x1F) as u32;
                    let value = arithmetic_shift_right(double_to_int32(x_val), shift as i32);
                    *x = AstNodeFactory::new_number_literal(
                        ParserBaseParser::factory(this as *mut ParserBaseParser),
                        value as f64,
                        pos,
                    ) as *mut Expression;
                    return true;
                }
                TokenValue::Exp => {
                    *x = AstNodeFactory::new_number_literal(
                        ParserBaseParser::factory(this as *mut ParserBaseParser),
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
        // `collapse_nary_expression`, which can't re-use this method since non-string
        // literal concatenation is not commutative.
        if matches!(op, TokenValue::Add) {
            // TODO(leszeks): We could also eagerly convert other literals to string if
            // one side of the addition is a string.
            if Self::shortcut_string_literal_append_expression(this, x, y) {
                return true;
            }
        }
        false
    }

    /// Returns true if we have two string literals passed into an add. In that
    /// case, *x will be changed to an expression which is the concatenated string.
    pub unsafe fn shortcut_string_literal_append_expression(
        this: *mut Self,
        x: *mut *mut Expression,
        y: *mut Expression,
    ) -> bool {
        if !Expression::is_string_literal(y) {
            return false;
        }
        let y_val = Literal::as_raw_string(AstNode::as_literal(y as *mut AstNode));
        // Only consider string concatenation of two strings.
        // TODO(leszeks): We could also eagerly convert other literals to string if
        // one side of the addition is a string. We'd have to be careful around
        // associativity though, in case x is the RHS-most expression of an n-ary
        // addition.
        if Expression::is_string_literal(*x) {
            let x_val = Literal::as_raw_string(AstNode::as_literal(*x as *mut AstNode));
            let cons = AstValueFactory::new_cons_string_with_str1(
                ParserBaseParser::ast_value_factory(this as *const ParserBaseParser),
                x_val,
                y_val,
            );
            *x = AstNodeFactory::new_cons_string_literal(
                ParserBaseParser::factory(this as *mut ParserBaseParser),
                cons,
                (**x).base.position(),
            ) as *mut Expression;
            return true;
        }
        if Expression::is_cons_string_literal(*x) {
            AstConsString::add_string(
                Literal::as_cons_string(AstNode::as_literal(*x as *mut AstNode)),
                ParserBaseParser::zone(this as *const ParserBaseParser),
                y_val,
            );
            Expression::clear_parenthesized(*x);
            return true;
        }
        false
    }

    pub unsafe fn collapse_conditional_chain(
        this: *mut Self,
        x: *mut *mut Expression,
        cond: *mut Expression,
        then_expression: *mut Expression,
        else_expression: *mut Expression,
        pos: i32,
        then_range: *const SourceRange,
    ) -> bool {
        if !(*x).is_null() && (**x).base.is_conditional_chain() {
            let conditional_chain = AstNode::as_conditional_chain(*x as *mut AstNode);
            if !then_expression.is_null() {
                ConditionalChain::add_chain_entry(conditional_chain, cond, then_expression, pos);
                Self::append_conditional_chain_source_range(this, conditional_chain, then_range);
            }
            if !else_expression.is_null() {
                ConditionalChain::set_else_expression(conditional_chain, else_expression);
            }
            return true;
        }
        false
    }

    pub unsafe fn append_conditional_chain_else(
        this: *mut Self,
        x: *mut *mut Expression,
        else_range: *const SourceRange,
    ) {
        if !(*x).is_null() && (**x).base.is_conditional_chain() {
            let conditional_chain = AstNode::as_conditional_chain(*x as *mut AstNode);
            Self::append_conditional_chain_else_source_range(this, conditional_chain, else_range);
        }
    }

    /// Returns true if we have a binary operation between a binary/n-ary
    /// expression (with the same operation) and a value, which can be collapsed
    /// into a single n-ary expression. In that case, *x will be changed to an
    /// n-ary expression.
    pub unsafe fn collapse_nary_expression(
        this: *mut Self,
        x: *mut *mut Expression,
        y: *mut Expression,
        op: TokenValue,
        pos: i32,
        range: *const SourceRange,
    ) -> bool {
        // Filter out unsupported ops.
        if !Token::is_binary_op(op) || matches!(op, TokenValue::Exp) {
            return false;
        }
        // Convert *x into an nary operation with the given op, returning false if
        // this is not possible.
        let nary: *mut NaryOperation;
        if (**x).base.is_binary_operation() {
            let binop = AstNode::as_binary_operation(*x as *mut AstNode);
            if BinaryOperation::op(binop) != op {
                return false;
            }
            nary = AstNodeFactory::new_nary_operation(
                ParserBaseParser::factory(this as *mut ParserBaseParser),
                op,
                BinaryOperation::left(binop),
                2,
            );
            NaryOperation::add_subsequent(nary, BinaryOperation::right(binop), (*binop).base.base.position());
            Self::convert_binary_to_nary_operation_source_range(this, binop, nary);
            *x = nary as *mut Expression;
        } else if (**x).base.is_nary_operation() {
            nary = AstNode::as_nary_operation(*x as *mut AstNode);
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
        // shortcut_literal_binary_expression, this is a special case for RHS string
        // literal concatenation since this is commutative.
        if matches!(op, TokenValue::Add) && Self::shortcut_string_literal_append_expression(this, &raw mut last, y) {
            // Append our current expression to the nary operation.
            NaryOperation::update_last(nary, last);
        } else {
            // Otherwise append our current expression to the nary operation.
            NaryOperation::add_subsequent(nary, y, pos);
        }
        Expression::clear_parenthesized(nary as *mut Expression);
        Self::append_nary_operation_source_range(this, nary, range);
        true
    }

    pub unsafe fn get_bigint_as_symbol(this: *mut Self) -> *const AstRawString {
        let literal = Scanner::bigint_literal(ParserBaseParser::scanner(this as *const ParserBaseParser));
        if *literal.index(0) != b'0' || literal.length() == 1 {
            return AstValueFactory::get_one_byte_string(
                ParserBaseParser::ast_value_factory(this as *const ParserBaseParser),
                literal,
            );
        }
        rt::scoped!(PairSandboxChars, parts = bigint_literal_to_decimal((*this).local_isolate, literal));
        let decimal = &raw mut parts.first;
        let length = &raw mut parts.second;
        AstValueFactory::get_one_byte_string(
            ParserBaseParser::ast_value_factory(this as *const ParserBaseParser),
            ConstVector::<u8>::with_data((*decimal).get(), *length as usize),
        )
    }

    /// Returns a UnaryExpression or, in one of the following cases, a Literal.
    /// ! <literal> -> true / false
    /// + <Number literal> -> <Number literal>
    /// - <Number literal> -> <Number literal with value negated>
    /// ~ <literal> -> true / false
    pub unsafe fn build_unary_expression(
        this: *mut Self,
        expression: *mut Expression,
        op: TokenValue,
        pos: i32,
    ) -> *mut Expression {
        let literal = AstNode::as_literal(expression as *mut AstNode) as *const Literal;
        if !literal.is_null() {
            if matches!(op, TokenValue::Not) {
                // Convert the literal to a boolean condition and negate it.
                return AstNodeFactory::new_boolean_literal(
                    ParserBaseParser::factory(this as *mut ParserBaseParser),
                    Literal::to_boolean_is_false(literal),
                    pos,
                ) as *mut Expression;
            } else if Expression::is_number_literal(literal as *const Expression) {
                // Compute some expressions involving only number literals.
                let value = (*literal).as_number();
                match op {
                    TokenValue::Add => return expression,
                    TokenValue::Sub => {
                        return AstNodeFactory::new_number_literal(
                            ParserBaseParser::factory(this as *mut ParserBaseParser),
                            -value,
                            pos,
                        ) as *mut Expression;
                    }
                    TokenValue::BitNot => {
                        return AstNodeFactory::new_number_literal(
                            ParserBaseParser::factory(this as *mut ParserBaseParser),
                            !double_to_int32(value) as f64,
                            pos,
                        ) as *mut Expression;
                    }
                    _ => {}
                }
            }
        }
        AstNodeFactory::new_unary_operation(
            ParserBaseParser::factory(this as *mut ParserBaseParser),
            op,
            expression,
            pos,
        ) as *mut Expression
    }

    /// Generic AST generator for throwing errors from compiled code.
    pub unsafe fn new_throw_error(
        this: *mut Self,
        id: FunctionId,
        message: MessageTemplate,
        pos: i32,
    ) -> *mut Expression {
        rt::scoped!(
            ScopedList<*mut Expression>,
            args = <ScopedList<*mut Expression>>::new(ParserBaseParser::pointer_buffer(this as *mut ParserBaseParser))
        );
        <ScopedList<*mut Expression>>::add(
            &raw mut args,
            AstNodeFactory::new_smi_literal(
                ParserBaseParser::factory(this as *mut ParserBaseParser),
                message as i32,
                pos,
            ) as *mut Expression,
        );
        let call_constructor = AstNodeFactory::new_call_runtime(
            ParserBaseParser::factory(this as *mut ParserBaseParser),
            id,
            &raw const args,
            pos,
        );
        AstNodeFactory::new_throw(
            ParserBaseParser::factory(this as *mut ParserBaseParser),
            call_constructor as *mut Expression,
            pos,
        ) as *mut Expression
    }

    pub unsafe fn new_super_property_reference(this: *mut Self, pos: i32) -> *mut Expression {
        let home_object_name: *const AstRawString = if is_static(DeclarationScope::function_kind(
            Scope::get_receiver_scope(ParserBaseParser::scope(this as *const ParserBaseParser)),
        )) {
            AstValueFactory::dot_static_home_object_string((*this).base.ast_value_factory)
        } else {
            AstValueFactory::dot_home_object_string((*this).base.ast_value_factory)
        };
        let proxy = ParserBaseParser::new_unresolved_with_begin_pos(
            this as *mut ParserBaseParser,
            home_object_name,
            pos,
            VariableKind::NORMAL_VARIABLE,
        );
        VariableProxy::set_is_home_object(proxy);
        AstNodeFactory::new_super_property_reference(
            ParserBaseParser::factory(this as *mut ParserBaseParser),
            proxy,
            pos,
        ) as *mut Expression
    }

    pub unsafe fn new_super_call_reference(this: *mut Self, pos: i32) -> *mut SuperCallReference {
        let new_target_proxy = ParserBaseParser::new_unresolved_with_begin_pos(
            this as *mut ParserBaseParser,
            AstValueFactory::dot_new_target_string(ParserBaseParser::ast_value_factory(
                this as *const ParserBaseParser,
            )),
            pos,
            VariableKind::NORMAL_VARIABLE,
        );
        let this_function_proxy = ParserBaseParser::new_unresolved_with_begin_pos(
            this as *mut ParserBaseParser,
            AstValueFactory::dot_this_function_string(ParserBaseParser::ast_value_factory(
                this as *const ParserBaseParser,
            )),
            pos,
            VariableKind::NORMAL_VARIABLE,
        );
        AstNodeFactory::new_super_call_reference(
            ParserBaseParser::factory(this as *mut ParserBaseParser),
            new_target_proxy,
            this_function_proxy,
            pos,
        )
    }

    pub unsafe fn new_target_expression(this: *mut Self, pos: i32) -> *mut Expression {
        let proxy = ParserBaseParser::new_unresolved_with_begin_pos(
            this as *mut ParserBaseParser,
            AstValueFactory::dot_new_target_string(ParserBaseParser::ast_value_factory(
                this as *const ParserBaseParser,
            )),
            pos,
            VariableKind::NORMAL_VARIABLE,
        );
        VariableProxy::set_is_new_target(proxy);
        proxy as *mut Expression
    }

    pub unsafe fn import_meta_expression(this: *mut Self, pos: i32) -> *mut Expression {
        rt::scoped!(
            ScopedList<*mut Expression>,
            args = <ScopedList<*mut Expression>>::new(ParserBaseParser::pointer_buffer(this as *mut ParserBaseParser))
        );
        if !ParserBaseParser::has_module_in_scope_chain(this as *const ParserBaseParser) {
            // When debugging, we permit import.meta invocations -- however, they will
            // never produce a non-undefined result outside of a module.
            return AstNodeFactory::new_undefined_literal(ParserBaseParser::factory(this as *mut ParserBaseParser), pos)
                as *mut Expression;
        }
        AstNodeFactory::new_call_runtime(
            ParserBaseParser::factory(this as *mut ParserBaseParser),
            FunctionId::InlineGetImportMetaObject,
            &raw const args,
            pos,
        ) as *mut Expression
    }

    pub unsafe fn expression_from_literal(this: *mut Self, token: TokenValue, pos: i32) -> *mut Expression {
        match token {
            TokenValue::NullLiteral => {
                return AstNodeFactory::new_null_literal(ParserBaseParser::factory(this as *mut ParserBaseParser), pos)
                    as *mut Expression;
            }
            TokenValue::TrueLiteral => {
                return AstNodeFactory::new_boolean_literal(
                    ParserBaseParser::factory(this as *mut ParserBaseParser),
                    true,
                    pos,
                ) as *mut Expression;
            }
            TokenValue::FalseLiteral => {
                return AstNodeFactory::new_boolean_literal(
                    ParserBaseParser::factory(this as *mut ParserBaseParser),
                    false,
                    pos,
                ) as *mut Expression;
            }
            TokenValue::Smi => {
                let value = Scanner::smi_value(ParserBaseParser::scanner(this as *const ParserBaseParser));
                return AstNodeFactory::new_smi_literal(
                    ParserBaseParser::factory(this as *mut ParserBaseParser),
                    value as i32,
                    pos,
                ) as *mut Expression;
            }
            TokenValue::Number => {
                let value = Scanner::double_value(ParserBaseParser::scanner(this as *const ParserBaseParser));
                return AstNodeFactory::new_number_literal(
                    ParserBaseParser::factory(this as *mut ParserBaseParser),
                    value,
                    pos,
                ) as *mut Expression;
            }
            TokenValue::BigInt => {
                Self::count_usage(this, UseCounterFeature::BigInt);
                return AstNodeFactory::new_bigint_literal(
                    ParserBaseParser::factory(this as *mut ParserBaseParser),
                    AstBigInt::new(Scanner::current_literal_as_c_string(
                        ParserBaseParser::scanner(this as *const ParserBaseParser),
                        ParserBaseParser::zone(this as *const ParserBaseParser),
                    )),
                    pos,
                ) as *mut Expression;
            }
            TokenValue::String => {
                return AstNodeFactory::new_string_literal(
                    ParserBaseParser::factory(this as *mut ParserBaseParser),
                    Self::get_symbol(this),
                    pos,
                ) as *mut Expression;
            }
            _ => {}
        }
        Self::failure_expression(this)
    }

    pub unsafe fn new_v8_intrinsic(
        this: *mut Self,
        name: *const AstRawString,
        args: *const ScopedList<*mut Expression>,
        pos: i32,
    ) -> *mut Expression {
        // Natives syntax is not allowed in extensions code but it might be useful
        // for debugging purposes provided that --allow-natives-syntax flag is
        // enabled.
        if Self::parsing_extension(this) {
            // The extension structures are only accessible while parsing the
            // very first time, not when reparsing because of lazy compilation.
            DeclarationScope::force_eager_compilation_mut(ParserBaseParser::get_closure_scope(
                this as *const ParserBaseParser,
            ));
        }
        if !AstRawString::is_one_byte(name) {
            // There are no two-byte named intrinsics.
            ParserBaseParser::report_message_message_template(
                this as *mut ParserBaseParser,
                MessageTemplate::NotDefined,
                name,
            );
            return Self::failure_expression(this);
        }
        let function = Runtime::function_for_name(AstRawString::raw_data(name), AstRawString::length(name));
        // Be more permissive when fuzzing. Intrinsics are not supported.
        if (*V8_FLAGS.p()).fuzzing.to_bool() {
            return Self::new_v8_runtime_function_for_fuzzing(this, function, args, pos);
        }
        if function.is_null() {
            ParserBaseParser::report_message_message_template(
                this as *mut ParserBaseParser,
                MessageTemplate::NotDefined,
                name,
            );
            return Self::failure_expression(this);
        }
        // Check that the expected number of arguments are being passed.
        if (*function).nargs != -1 && (*function).nargs as i32 != <ScopedList<*mut Expression>>::length(args) {
            ParserBaseParser::report_message(this as *mut ParserBaseParser, MessageTemplate::RuntimeWrongNumArgs);
            return Self::failure_expression(this);
        }
        AstNodeFactory::new_call_runtime_runtime_function(
            ParserBaseParser::factory(this as *mut ParserBaseParser),
            function,
            args,
            pos,
        ) as *mut Expression
    }

    /// More permissive runtime-function creation on fuzzers.
    pub unsafe fn new_v8_runtime_function_for_fuzzing(
        this: *mut Self,
        function: *const RuntimeFunction,
        args: *const ScopedList<*mut Expression>,
        pos: i32,
    ) -> *mut Expression {
        check_3!((*V8_FLAGS.p()).fuzzing, c"v8_flags.fuzzing");
        // Intrinsics are not supported for fuzzing. Only allow runtime functions
        // marked as fuzzing-safe. Also prevent later errors due to too few arguments
        // and just ignore this call.
        if function.is_null()
            || !Runtime::is_enabled_for_fuzzing((*function).function_id)
            || (*function).nargs as i32 > <ScopedList<*mut Expression>>::length(args)
        {
            return AstNodeFactory::new_undefined_literal(
                ParserBaseParser::factory(this as *mut ParserBaseParser),
                NO_SOURCE_POSITION,
            ) as *mut Expression;
        }
        // Flexible number of arguments permitted.
        if (*function).nargs == -1 {
            return AstNodeFactory::new_call_runtime_runtime_function(
                ParserBaseParser::factory(this as *mut ParserBaseParser),
                function,
                args,
                pos,
            ) as *mut Expression;
        }
        // Otherwise ignore superfluous arguments.
        rt::scoped!(
            ScopedList<*mut Expression>,
            permissive_args =
                <ScopedList<*mut Expression>>::new(ParserBaseParser::pointer_buffer(this as *mut ParserBaseParser))
        );
        let mut i: i32 = 0;
        while i < (*function).nargs as i32 {
            <ScopedList<*mut Expression>>::add(&raw mut permissive_args, *<ScopedList<*mut Expression>>::at(args, i));
            i += 1;
        }
        AstNodeFactory::new_call_runtime_runtime_function(
            ParserBaseParser::factory(this as *mut ParserBaseParser),
            function,
            &raw const permissive_args,
            pos,
        ) as *mut Expression
    }

    pub unsafe fn construct(this: *mut Self, local_isolate: *mut LocalIsolate, info: *mut ParseInfo) {
        ParserBaseParser::construct(
            this as *mut ParserBaseParser,
            ParseInfo::zone(info),
            &raw mut (*this).scanner,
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
        (*this).local_isolate = local_isolate;
        (*this).info = info;
        Scanner::construct(
            &raw mut (*this).scanner,
            ParseInfo::character_stream(info),
            *ParserBaseParser::flags(this as *const ParserBaseParser),
        );
        Zone::construct(
            &raw mut (*this).preparser_zone,
            Zone::allocator(ParseInfo::zone(info)),
            c"pre-parser-zone".as_ptr(),
        );
        (*this).reusable_preparser = std::ptr::null_mut::<PreParser>();
        (*this).mode = ParserMode::PARSE_EAGERLY;
        (*this).maybe_wrapped_arguments = MaybeHandle::<FixedArray>::new();
        (*this).source_range_map = ParseInfo::source_range_map(info);
        (*this).number_of_named_namespace_exports = 0;
        (*this).total_preparse_skipped = 0;
        (*this).consumed_preparse_data = ParseInfo::consumed_preparse_data(info);
        (*this).preparse_data_buffer = VectorWasmType::new();
        (*this).parameters_end_pos = ParseInfo::parameters_end_pos(info);
        (*this).parsing_dynamic_function_declaration = ParseInfo::parameters_end_pos(info) != NO_SOURCE_POSITION
            || matches!((*ParseInfo::flags(info)).parse_restriction(), ParseRestriction::ONLY_SINGLE_FUNCTION_LITERAL);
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
        let can_compile_lazily = (*ParserBaseParser::flags(this as *const ParserBaseParser)).allow_lazy_compile()
            && !(*ParserBaseParser::flags(this as *const ParserBaseParser)).is_eager();
        ParserBaseParser::set_default_eager_compile_hint(
            this as *mut ParserBaseParser,
            if can_compile_lazily { EagerCompileHint::ShouldLazyCompile } else { EagerCompileHint::ShouldEagerCompile },
        );
        (*this).allow_lazy = (*ParserBaseParser::flags(this as *const ParserBaseParser)).allow_lazy_compile()
            && (*ParserBaseParser::flags(this as *const ParserBaseParser)).allow_lazy_parsing()
            && ParseInfo::extension(info).is_null()
            && can_compile_lazily;
        for feature in 0..UseCounterFeature::UseCounterFeatureCount as i32 {
            *(&raw mut (*this).use_counts as *mut i32).offset(feature as isize) = 0;
        }
    }

    /// Initializes an empty scope chain for top-level scripts, or scopes which
    /// consist of only the native context.
    pub unsafe fn initialize_empty_scope_chain(this: *mut Self, info: *mut ParseInfo) {
        let script_scope = ParserBaseParser::new_script_scope(
            this as *const ParserBaseParser,
            if (*ParserBaseParser::flags(this as *const ParserBaseParser)).is_repl_mode() {
                REPLMode::Yes
            } else {
                REPLMode::No
            },
        );
        ParseInfo::set_script_scope(info, script_scope);
        (*this).base.original_scope = script_scope as *mut Scope;
    }
}

pub unsafe fn maybe_process_source_ranges(parse_info: *mut ParseInfo, root: *mut Expression, stack_limit_: usize) {
    if !ParseInfo::source_range_map(parse_info).is_null() {
        rt::object!(
            visitor = SourceRangeAstVisitor::construct(stack_limit_, root, ParseInfo::source_range_map(parse_info))
        );
        AstTraversalVisitor::<SourceRangeAstVisitor>::run(visitor as *mut AstTraversalVisitor<SourceRangeAstVisitor>);
    }
}

impl Parser {
    /// Sets the literal on |info| if parsing succeeded.
    pub unsafe fn parse_program(
        this: *mut Self,
        isolate: *mut isolate::Isolate,
        script: DirectHandle<Script>,
        info: *mut ParseInfo,
        maybe_outer_scope_info: MaybeDirectHandle<ScopeInfo>,
    ) {
        // It's OK to use the Isolate & counters here, since this function is only
        // called in the main thread.
        let mut timer = ElapsedTimer::new();
        if (*V8_FLAGS.p()).log_function_events.to_bool() {
            ElapsedTimer::start(&raw mut timer);
        }
        // Initialize parser state.
        Self::deserialize_scope_chain::<isolate::Isolate>(
            this,
            isolate,
            info,
            maybe_outer_scope_info,
            DeserializationMode::IncludingVariables,
            script,
        );
        if Script::is_wrapped(script.arrow().arrow().arrow()) {
            (*this).maybe_wrapped_arguments =
                MaybeHandle::<FixedArray>::from_handle::<FixedArray>(handle::<Tagged<FixedArray>, FixedArray>(
                    Script::wrapped_arguments(script.arrow().arrow().arrow()),
                    isolate,
                ));
        }
        Scanner::initialize(&raw mut (*this).scanner);
        rt::scoped!(optional_2<HeritageParsingScope, OptionalMoveBaseHeritageParsingScope>, heritage = optional_2::<HeritageParsingScope, OptionalMoveBaseHeritageParsingScope>::new());
        if (*ParserBaseParser::flags(this as *const ParserBaseParser)).private_name_lookup_skips_outer_class()
            && Scope::is_class_scope((*this).base.original_scope)
        {
            optional_2::<HeritageParsingScope, OptionalMoveBaseHeritageParsingScope>::emplace::<ClassScope>(
                &raw mut heritage,
                &mut Scope::as_class_scope((*this).base.original_scope),
            );
        }
        let result =
            Self::do_parse_program(this, isolate, info, Script::eval_from_position(script.arrow().arrow().arrow()));
        if (*ParserBaseParser::flags(this as *const ParserBaseParser)).allow_heap_allocation() {
            Self::handle_debug_magic_comments(this, isolate, script);
        }
        if result.is_null() {
            return;
        }
        if (*ParserBaseParser::flags(this as *const ParserBaseParser)).private_name_lookup_skips_outer_class() {
            DeclarationScope::record_needs_private_name_context_chain_recalc(FunctionLiteral::scope(result));
        }
        Scope::set_is_hoisted_in_context(
            FunctionLiteral::scope(result) as *mut Scope,
            (*ParseInfo::flags(info)).is_hoisted_in_context(),
        );
        if (*ParserBaseParser::flags(this as *const ParserBaseParser)).allow_heap_allocation() {
            maybe_process_source_ranges(info, result as *mut Expression, (*this).base.stack_limit);
        }
        Self::post_process_parse_result::<isolate::Isolate, factory::Factory>(this, isolate, info, result);
        if (*V8_FLAGS.p()).log_function_events.to_bool()
            && !(*ParserBaseParser::flags(this as *const ParserBaseParser)).is_reparse()
        {
            let ms = TimeDelta::in_milliseconds_f(&ElapsedTimer::elapsed(&raw const timer));
            let mut event_name: *const i8 = c"parse-eval".as_ptr();
            let mut start: i32 = -1;
            let mut end: i32 = -1;
            if !(*ParserBaseParser::flags(this as *const ParserBaseParser)).is_eval() {
                event_name = c"parse-script".as_ptr();
                start = 0;
                end = String::length(
                    cast::<TaggedStringUnion, Tagged<String>, String, Union<String, Undefined>>(Script::source(
                        script.arrow().arrow().arrow(),
                    ))
                    .arrow(),
                ) as i32;
            }
            if (*V8_FLAGS.p()).log.to_bool() {
                V8FileLogger::function_event_str(
                    isolate::Isolate::v8_file_logger(isolate),
                    event_name,
                    (*ParserBaseParser::flags(this as *const ParserBaseParser)).script_id(),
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

    /// Called by parse_program after setting up the scanner.
    pub unsafe fn do_parse_program(
        this: *mut Self,
        isolate: *mut isolate::Isolate,
        info: *mut ParseInfo,
        eval_from_position: i32,
    ) -> *mut FunctionLiteral {
        // Note that this function can be called from the main thread or from a
        // background thread. We should not access anything Isolate / heap dependent
        // via ParseInfo, and also not pass it forward. If not on the main thread
        // isolate will be nullptr.
        let _mode_scope = rt::scoped(ScopedModification::<ParserMode>::new(
            &raw mut (*this).mode,
            if (*this).allow_lazy { ParserMode::PARSE_LAZILY } else { ParserMode::PARSE_EAGERLY },
        ));
        ParserBaseParser::reset_info_id(this as *mut ParserBaseParser, FUNCTION_LITERAL_ID_TOP_LEVEL);
        let result: *mut FunctionLiteral;
        {
            let mut outer = (*this).base.original_scope;
            if (*ParserBaseParser::flags(this as *const ParserBaseParser)).is_eval() {
                let eval_scope = ParserBaseParser::new_eval_scope(this as *const ParserBaseParser, outer);
                DeclarationScope::set_eval_position(eval_scope, eval_from_position.max(0));
                outer = eval_scope as *mut Scope;
            } else if (*ParserBaseParser::flags(this as *const ParserBaseParser)).is_module() {
                outer =
                    ParserBaseParser::new_module_scope(this as *const ParserBaseParser, ParseInfo::script_scope(info))
                        as *mut Scope;
            }
            let scope = Scope::as_declaration_scope(outer);
            Scope::set_start_position(scope as *mut Scope, 0);
            rt::object!(
                function_state = ParserBaseFunctionState::<Self, *mut BreakableStatement>::construct(
                    &raw mut (*this).base.function_state,
                    &raw mut (*this).base.scope,
                    scope
                )
            );
            rt::scoped!(
                ScopedList<*mut Statement>,
                body =
                    <ScopedList<*mut Statement>>::new(ParserBaseParser::pointer_buffer(this as *mut ParserBaseParser))
            );
            let beg_pos = (*Scanner::location(ParserBaseParser::scanner(this as *const ParserBaseParser))).beg_pos;
            if (*ParserBaseParser::flags(this as *const ParserBaseParser)).is_module() {
                Self::prepare_generator_variables(this);
                let initial_yield =
                    Self::build_initial_yield(this, NO_SOURCE_POSITION, FunctionKind::GeneratorFunction);
                <ScopedList<*mut Statement>>::add(
                    &raw mut body,
                    AstNodeFactory::new_expression_statement(
                        ParserBaseParser::factory(this as *mut ParserBaseParser),
                        initial_yield,
                        NO_SOURCE_POSITION,
                    ) as *mut Statement,
                );
                Self::parse_module_item_list(this, &raw mut body);
                // Modules will always have an initial yield. If there are any
                // additional suspends, they are awaits, and we treat the module as a
                // ModuleWithTopLevelAwait.
                if ParserBaseFunctionState::<Self, *mut BreakableStatement>::suspend_count(function_state) > 1 {
                    DeclarationScope::set_module_has_toplevel_await(scope);
                }
                if !ParserBaseParser::has_error(this as *const ParserBaseParser)
                    && !SourceTextModuleDescriptor::validate(
                        ParserBaseParser::module(this as *const ParserBaseParser),
                        Scope::as_module_scope(ParserBaseParser::scope(this as *const ParserBaseParser)),
                        ParserBaseParser::pending_error_handler_mut(this as *mut ParserBaseParser),
                        ParserBaseParser::zone(this as *const ParserBaseParser),
                    )
                {
                    Scanner::set_parser_error(ParserBaseParser::scanner(this as *const ParserBaseParser));
                }
            } else if ParseInfo::is_wrapped_as_function(info) {
                Self::parse_wrapped(
                    this,
                    isolate,
                    info,
                    &raw mut body,
                    scope,
                    ParserBaseParser::zone(this as *const ParserBaseParser),
                );
            } else if (*ParserBaseParser::flags(this as *const ParserBaseParser)).is_repl_mode() {
                Self::parse_repl_program(this, info, &raw mut body, scope);
            } else {
                // Don't count the mode in the use counters--give the program a chance
                // to enable script-wide strict mode below.
                Scope::set_language_mode(
                    ParserBaseParser::scope(this as *const ParserBaseParser),
                    ParseInfo::language_mode(info),
                );
                ParserBaseParser::parse_statement_list(this as *mut ParserBaseParser, &raw mut body, TokenValue::Eos);
            }
            // The parser will peek but not consume Eos.  Our scope logically goes all
            // the way to the Eos, though.
            Scope::set_end_position(
                scope as *mut Scope,
                ParserBaseParser::peek_position(this as *const ParserBaseParser),
            );
            if is_strict(ParserBaseParser::language_mode(this as *mut ParserBaseParser)) {
                ParserBaseParser::check_strict_octal_literal(
                    this as *mut ParserBaseParser,
                    beg_pos,
                    ParserBaseParser::end_position(this as *const ParserBaseParser),
                );
            }
            if is_sloppy(ParserBaseParser::language_mode(this as *mut ParserBaseParser)) {
                // TODO(littledan): Function bindings on the global object that modify
                // pre-existing bindings should be made writable, enumerable and
                // nonconfigurable if possible, whereas this code will leave attributes
                // unchanged if the property already exists.
                Self::insert_sloppy_block_function_var_bindings(this, scope);
            }
            // Internalize the ast strings in the case of eval so we can check for
            // conflicting var declarations with outer scope-info-backed scopes.
            if (*ParserBaseParser::flags(this as *const ParserBaseParser)).allow_heap_allocation() {
                if (*ParserBaseParser::flags(this as *const ParserBaseParser)).is_eval() {
                    AstValueFactory::internalize::<isolate::Isolate, factory::Factory>(
                        ParseInfo::ast_value_factory(info),
                        isolate,
                    );
                }
                ParserBaseParser::check_conflicting_var_declarations(this as *mut ParserBaseParser, scope);
            }
            // For sloppy eval though, we clear dynamic variables created for toplevel
            // var to avoid resolving to a variable when the variable and proxy are in
            // the same eval execution. The variable is not available on subsequent lazy
            // executions of functions in the eval, so this avoids inner functions from
            // looking up different variables during eager and lazy compilation.
            if (*ParserBaseParser::flags(this as *const ParserBaseParser)).is_eval() {
                Scope::remove_dynamic(outer);
            }
            if matches!(
                (*ParserBaseParser::flags(this as *const ParserBaseParser)).parse_restriction(),
                ParseRestriction::ONLY_SINGLE_FUNCTION_LITERAL
            ) {
                if <ScopedList<*mut Statement>>::length(&raw const body) != 1
                    || !(**<ScopedList<*mut Statement>>::at_mut(&raw mut body, 0)).base.is_expression_statement()
                    || !(*(*AstNode::as_expression_statement(
                        *<ScopedList<*mut Statement>>::at_mut(&raw mut body, 0) as *mut AstNode
                    ))
                    .expression())
                    .base
                    .is_function_literal()
                {
                    ParserBaseParser::report_message(
                        this as *mut ParserBaseParser,
                        MessageTemplate::SingleFunctionLiteral,
                    );
                }
            }
            let parameter_count: i32 = 0;
            result = AstNodeFactory::new_script_or_eval_function_literal(
                ParserBaseParser::factory(this as *mut ParserBaseParser),
                scope,
                &raw const body,
                ParserBaseFunctionState::<Self, *mut BreakableStatement>::expected_property_count(function_state),
                parameter_count,
            );
            FunctionLiteral::set_suspend_count(
                result,
                ParserBaseFunctionState::<Self, *mut BreakableStatement>::suspend_count(function_state),
            );
        }
        ParseInfo::set_max_info_id(info, ParserBaseParser::get_last_info_id(this as *const ParserBaseParser));
        if ParserBaseParser::has_error(this as *const ParserBaseParser) {
            return std::ptr::null_mut::<FunctionLiteral>();
        }
        Self::record_function_literal_source_range(this, result);
        result
    }

    pub unsafe fn prepare_wrapped_arguments(
        this: *mut Self,
        isolate: *mut isolate::Isolate,
        info: *mut ParseInfo,
        zone: *mut Zone,
    ) -> *mut ZoneList<*const AstRawString> {
        let arguments = DirectHandle::<FixedArray>::from_handle((*this).maybe_wrapped_arguments.to_handle_checked());
        let arguments_length = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            arguments.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        sbxcheck_le!(
            arguments_length,
            (Code::MAX_ARGUMENTS - kJSArgcReceiverSlots) as u32,
            c"arguments_length <= static_cast<uint32_t>(Code::kMaxArguments - kJSArgcReceiverSlots)"
        );
        let arguments_for_wrapped_function = Zone::make::<ZoneList<*const AstRawString>>(
            zone,
            ZoneList::<*const AstRawString>::new(arguments_length as i32, zone),
        );
        for i in 0..arguments_length {
            let argument_string = AstValueFactory::get_string(
                ParserBaseParser::ast_value_factory(this as *const ParserBaseParser),
                cast::<TaggedObject, Tagged<String>, String, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                    arguments.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                )),
                &rt::scoped(SharedStringAccessGuardIfNeeded::with_isolate(isolate)).0,
            );
            ZoneList::<*const AstRawString>::add_2(arguments_for_wrapped_function, argument_string, zone);
        }
        arguments_for_wrapped_function
    }

    /// Parse with the script as if the source is implicitly wrapped in a function.
    /// We manually construct the AST and scopes for a top-level function and the
    /// function wrapper.
    pub unsafe fn parse_wrapped(
        this: *mut Self,
        isolate: *mut isolate::Isolate,
        info: *mut ParseInfo,
        body: *mut ScopedList<*mut Statement>,
        outer_scope: *mut DeclarationScope,
        zone: *mut Zone,
    ) {
        let _mode_scope =
            rt::scoped(ScopedModification::<ParserMode>::new(&raw mut (*this).mode, ParserMode::PARSE_EAGERLY));
        // Set function and block state for the outer eval scope.
        rt::object!(
            function_state = ParserBaseFunctionState::<Self, *mut BreakableStatement>::construct(
                &raw mut (*this).base.function_state,
                &raw mut (*this).base.scope,
                outer_scope
            )
        );
        let function_name: *const AstRawString = std::ptr::null::<AstRawString>();
        let location = ScannerLocation::with_b(0, 0);
        let arguments_for_wrapped_function = Self::prepare_wrapped_arguments(this, isolate, info, zone);
        let function_literal = Self::parse_function_literal(
            this,
            function_name,
            location,
            FunctionNameValidity::SkipFunctionNameCheck,
            FunctionKind::NormalFunction,
            NO_SOURCE_POSITION,
            FunctionSyntaxKind::Wrapped,
            LanguageMode::Sloppy,
            arguments_for_wrapped_function,
        );
        let return_statement = &raw mut (*AstNodeFactory::new_return_statement(
            ParserBaseParser::factory(this as *mut ParserBaseParser),
            function_literal as *mut Expression,
            NO_SOURCE_POSITION,
            ReturnStatement::FUNCTION_LITERAL_RETURN_POSITION,
        ))
        .base
        .base;
        <ScopedList<*mut Statement>>::add(body, return_statement);
    }

    pub unsafe fn parse_repl_program(
        this: *mut Self,
        info: *mut ParseInfo,
        body: *mut ScopedList<*mut Statement>,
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
        Scope::set_language_mode(
            ParserBaseParser::scope(this as *const ParserBaseParser),
            ParseInfo::language_mode(info),
        );
        Self::prepare_generator_variables(this);
        let block: *mut Block = {
            rt::scoped!(
                ScopedList<*mut Statement>,
                statements =
                    <ScopedList<*mut Statement>>::new(ParserBaseParser::pointer_buffer(this as *mut ParserBaseParser))
            );
            ParserBaseParser::parse_statement_list(this as *mut ParserBaseParser, &raw mut statements, TokenValue::Eos);
            AstNodeFactory::new_block_bool_statement(
                ParserBaseParser::factory(this as *mut ParserBaseParser),
                true,
                &raw const statements,
            )
        };
        if ParserBaseParser::has_error(this as *const ParserBaseParser) {
            return;
        }
        let mut has_stack_overflow = false;
        let mut maybe_result =
            Rewriter::rewrite_body(info, scope as *mut Scope, Block::statements(block), &raw mut has_stack_overflow);
        if !maybe_result.to_bool() {
            if has_stack_overflow {
                // Propagate stack overflow state from Rewriter to parser.
                ParserBaseParser::set_stack_overflow(this as *mut ParserBaseParser);
            }
            return;
        }
        let result_value: *mut Expression =
            if !(*optional::<*mut VariableProxy>::deref_mut(&raw mut maybe_result)).is_null() {
                *optional::<*mut VariableProxy>::deref_mut(&raw mut maybe_result) as *mut Expression
            } else {
                AstNodeFactory::new_undefined_literal(
                    ParserBaseParser::factory(this as *mut ParserBaseParser),
                    NO_SOURCE_POSITION,
                ) as *mut Expression
            };
        let wrapped_result_value = Self::wrap_repl_result(this, result_value);
        ZoneList::<*mut Statement>::add_2(
            Block::statements(block),
            &raw mut (*AstNodeFactory::new_async_return_statement(
                ParserBaseParser::factory(this as *mut ParserBaseParser),
                wrapped_result_value,
                NO_SOURCE_POSITION,
                ReturnStatement::FUNCTION_LITERAL_RETURN_POSITION,
            ))
            .base
            .base,
            ParserBaseParser::zone(this as *const ParserBaseParser),
        );
        <ScopedList<*mut Statement>>::add(body, &raw mut (*block).base.base);
    }

    pub unsafe fn wrap_repl_result(this: *mut Self, value: *mut Expression) -> *mut Expression {
        // REPL scripts additionally wrap the ".result" variable in an
        // object literal:
        //
        //     return %_AsyncFunctionResolve(
        //               .generator_object, {__proto__: null, .repl_result: .result});
        //
        // Should ".result" be a resolved promise itself, the async return
        // would chain the promises and return the resolve value instead of
        // the promise.

        let property_name = AstNodeFactory::new_string_literal(
            ParserBaseParser::factory(this as *mut ParserBaseParser),
            AstValueFactory::dot_repl_result_string(ParserBaseParser::ast_value_factory(
                this as *const ParserBaseParser,
            )),
            NO_SOURCE_POSITION,
        );
        let property = AstNodeFactory::new_object_literal_property(
            ParserBaseParser::factory(this as *mut ParserBaseParser),
            property_name as *mut Expression,
            value,
            true,
        );
        let proto_name = AstNodeFactory::new_string_literal(
            ParserBaseParser::factory(this as *mut ParserBaseParser),
            AstValueFactory::proto_string(ParserBaseParser::ast_value_factory(this as *const ParserBaseParser)),
            NO_SOURCE_POSITION,
        );
        let prototype = AstNodeFactory::new_object_literal_property(
            ParserBaseParser::factory(this as *mut ParserBaseParser),
            proto_name as *mut Expression,
            AstNodeFactory::new_null_literal(
                ParserBaseParser::factory(this as *mut ParserBaseParser),
                NO_SOURCE_POSITION,
            ) as *mut Expression,
            false,
        );
        rt::scoped!(
            ScopedList<*mut ObjectLiteralProperty>,
            properties = <ScopedList<*mut ObjectLiteralProperty>>::new(ParserBaseParser::pointer_buffer(
                this as *mut ParserBaseParser
            ))
        );
        <ScopedList<*mut ObjectLiteralProperty>>::add(&raw mut properties, property);
        <ScopedList<*mut ObjectLiteralProperty>>::add(&raw mut properties, prototype);
        &raw mut (*AstNodeFactory::new_object_literal(
            ParserBaseParser::factory(this as *mut ParserBaseParser),
            &raw const properties,
            false as u32,
            NO_SOURCE_POSITION,
            false,
            std::ptr::null_mut::<Variable>(),
        ))
        .base
        .base
        .base
    }

    /// Sets the literal on |info| if parsing succeeded.
    pub unsafe fn parse_function(
        this: *mut Self,
        isolate: *mut isolate::Isolate,
        info: *mut ParseInfo,
        shared_info: DirectHandle<SharedFunctionInfo>,
    ) {
        // It's OK to use the Isolate & counters here, since this function is only
        // called in the main thread.
        let mut timer = ElapsedTimer::new();
        if (*V8_FLAGS.p()).log_function_events.to_bool() {
            ElapsedTimer::start(&raw mut timer);
        }
        let mut maybe_outer_scope_info = MaybeDirectHandle::<ScopeInfo>::new();
        if SharedFunctionInfo::has_outer_scope_info(shared_info.arrow().arrow().arrow()) {
            maybe_outer_scope_info = MaybeDirectHandle::<ScopeInfo>::from_direct_handle(direct_handle_tagged::<
                Tagged<ScopeInfo>,
                ScopeInfo,
            >(
                SharedFunctionInfo::get_outer_scope_info(shared_info.arrow().arrow().arrow()),
                isolate,
            ));
        }
        let start_position = SharedFunctionInfo::start_position(shared_info.arrow().arrow().arrow());
        let end_position = SharedFunctionInfo::end_position(shared_info.arrow().arrow().arrow());
        let script = DirectHandle::<Script>::with_object(
            cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
                shared_info.arrow().arrow().arrow(),
            )),
            isolate,
        );
        Self::deserialize_scope_chain::<isolate::Isolate>(
            this,
            isolate,
            info,
            maybe_outer_scope_info,
            DeserializationMode::IncludingVariables,
            script,
        );
        if SharedFunctionInfo::is_wrapped(shared_info.arrow().arrow().arrow()) {
            (*this).maybe_wrapped_arguments =
                MaybeHandle::<FixedArray>::from_handle::<FixedArray>(handle::<Tagged<FixedArray>, FixedArray>(
                    Script::wrapped_arguments(script.arrow().arrow().arrow()),
                    isolate,
                ));
        }
        let function_literal_id =
            SharedFunctionInfo::function_literal_id(shared_info.arrow().arrow().arrow(), RELAXED_LOAD);
        // Initialize parser state.
        ParseInfo::set_function_name(
            info,
            AstValueFactory::get_string(
                ParserBaseParser::ast_value_factory(this as *const ParserBaseParser),
                SharedFunctionInfo::name(shared_info.arrow().arrow().arrow()),
                &rt::scoped(SharedStringAccessGuardIfNeeded::with_isolate(isolate)).0,
            ),
        );
        Scanner::initialize(&raw mut (*this).scanner);
        let function_kind = (*ParserBaseParser::flags(this as *const ParserBaseParser)).function_kind();
        rt::scoped!(optional_2<HeritageParsingScope, OptionalMoveBaseHeritageParsingScope>, heritage = optional_2::<HeritageParsingScope, OptionalMoveBaseHeritageParsingScope>::new());
        if SharedFunctionInfo::private_name_lookup_skips_outer_class(shared_info.arrow().arrow().arrow())
            && Scope::is_class_scope((*this).base.original_scope)
        {
            // If the function skips the outer class and the outer scope is a class, the
            // function is in heritage position. Otherwise the function scope's skip bit
            // will be correctly inherited from the outer scope.
            optional_2::<HeritageParsingScope, OptionalMoveBaseHeritageParsingScope>::emplace::<ClassScope>(
                &raw mut heritage,
                &mut Scope::as_class_scope((*this).base.original_scope),
            );
        }
        let result: *mut FunctionLiteral;
        if is_class_initializer_function(function_kind) {
            // Reparsing of class member initializer functions has to be handled
            // specially because they require reparsing of the whole class body,
            // function start/end positions correspond to the class literal body
            // positions.
            result = Self::parse_class_for_member_initialization(
                this,
                function_kind,
                start_position,
                function_literal_id,
                end_position,
                ParseInfo::function_name(info),
            );
            ParseInfo::set_max_info_id(info, ParserBaseParser::get_last_info_id(this as *const ParserBaseParser));
        } else {
            result = Self::do_parse_function(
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
        maybe_process_source_ranges(info, result as *mut Expression, (*this).base.stack_limit);
        Self::post_process_parse_result::<isolate::Isolate, factory::Factory>(this, isolate, info, result);
        if (*V8_FLAGS.p()).log_function_events.to_bool() {
            let ms = TimeDelta::in_milliseconds_f(&ElapsedTimer::elapsed(&raw const timer));
            // We should already be internalized by now, so the debug name will be
            // available.
            let function_scope = FunctionLiteral::scope(result);
            rt::scoped!(
                UniquePtrI8Array,
                function_name = SharedFunctionInfo::debug_name_c_str(shared_info.arrow().arrow().arrow())
            );
            if (*V8_FLAGS.p()).log.to_bool() {
                V8FileLogger::function_event_str(
                    isolate::Isolate::v8_file_logger(isolate),
                    c"parse-function".as_ptr(),
                    (*ParserBaseParser::flags(this as *const ParserBaseParser)).script_id(),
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

    pub unsafe fn do_parse_function(
        this: *mut Self,
        isolate: *mut isolate::Isolate,
        info: *mut ParseInfo,
        start_position: i32,
        end_position: i32,
        function_literal_id: i32,
        raw_name: *const AstRawString,
    ) -> *mut FunctionLiteral {
        FuncNameInferrer::push_enclosing_name(&raw mut (*this).base.fni, raw_name);
        ParserBaseParser::reset_info_id(this as *mut ParserBaseParser, function_literal_id.wrapping_sub(1));
        let _mode_scope =
            rt::scoped(ScopedModification::<ParserMode>::new(&raw mut (*this).mode, ParserMode::PARSE_EAGERLY));
        // Place holder for the result.
        let mut result: *mut FunctionLiteral = std::ptr::null_mut::<FunctionLiteral>();
        {
            // Parse the function literal.
            let outer = (*this).base.original_scope;
            let outer_function = Scope::get_closure_scope_mut(outer);
            rt::object!(
                function_state = ParserBaseFunctionState::<Self, *mut BreakableStatement>::construct(
                    &raw mut (*this).base.function_state,
                    &raw mut (*this).base.scope,
                    outer_function
                )
            );
            let _block_state = rt::scoped(ParserBaseBlockState::<Self>::new(&raw mut (*this).base.scope, outer));
            let kind = (*ParserBaseParser::flags(this as *const ParserBaseParser)).function_kind();
            if is_arrow_function(kind) {
                if is_async_function(kind) {
                    if !ParserBaseParser::check(this as *mut ParserBaseParser, TokenValue::Async) {
                        check!(ParserBaseParser::stack_overflow(this as *const ParserBaseParser), c"stack_overflow()");
                        return std::ptr::null_mut::<FunctionLiteral>();
                    }
                    if !(ParserBaseParser::peek_any_identifier(this as *mut ParserBaseParser)
                        || matches!(ParserBaseParser::peek(this as *mut ParserBaseParser), TokenValue::LeftParen))
                    {
                        check!(ParserBaseParser::stack_overflow(this as *const ParserBaseParser), c"stack_overflow()");
                        return std::ptr::null_mut::<FunctionLiteral>();
                    }
                }
                check_eq!(
                    function_literal_id,
                    ParserBaseParser::get_next_info_id(this as *mut ParserBaseParser),
                    c"function_literal_id == GetNextInfoId()"
                );
                // TODO(adamk): We should construct this scope from the ScopeInfo.
                let scope = ParserBaseParser::new_function_scope(
                    this as *const ParserBaseParser,
                    kind,
                    std::ptr::null_mut::<Zone>(),
                );
                DeclarationScope::set_has_checked_syntax(scope, true);
                // This bit only needs to be explicitly set because we're
                // not passing the ScopeInfo to the Scope constructor.
                Self::set_language_mode(this, scope as *mut Scope, ParseInfo::language_mode(info));
                Scope::set_start_position(scope as *mut Scope, start_position);
                rt::local!(formals = ParserFormalParameters::construct(scope));
                {
                    rt::object!(
                        formals_scope = ParameterDeclarationParsingScope::<ParserTypesParser, Self>::construct(this)
                    );
                    // Parsing patterns as variable reference expression creates
                    // new_unresolved references in current scope. Enter arrow function
                    // scope for formal parameter parsing.
                    rt::object!(
                        inner_function_state = ParserBaseFunctionState::<Self, *mut BreakableStatement>::construct(
                            &raw mut (*this).base.function_state,
                            &raw mut (*this).base.scope,
                            scope
                        )
                    );
                    if ParserBaseParser::check(this as *mut ParserBaseParser, TokenValue::LeftParen) {
                        // '(' StrictFormalParameters ')'
                        ParserBaseParser::parse_formal_parameter_list(this as *mut ParserBaseParser, formals);
                        ParserBaseParser::expect(this as *mut ParserBaseParser, TokenValue::RightParen);
                    } else {
                        // BindingIdentifier
                        let _parameter_parsing_scope =
                            rt::scoped(ParameterParsingScope::<Self, ParserFormalParameters>::new::<
                                FuncNameInferrer,
                                AstNodeFactory,
                                ParserTypesParser,
                                *mut BreakableStatement,
                            >(
                                ParserBaseParser::impl_(this as *mut ParserBaseParser), formals
                            ));
                        ParserBaseParser::parse_formal_parameter(this as *mut ParserBaseParser, formals);
                        Self::declare_formal_parameters(this, formals);
                    }
                    (*formals).duplicate_loc =
                        *ParameterDeclarationParsingScope::<ParserTypesParser, Self>::duplicate_location(formals_scope);
                }
                // It doesn't really matter what value we pass here for
                // could_be_immediately_invoked since we already introduced an eager
                // compilation scope above.
                let could_be_immediately_invoked = false;
                let expression = ParserBaseParser::parse_arrow_function_literal(
                    this as *mut ParserBaseParser,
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
                if (*Scanner::location(ParserBaseParser::scanner(this as *const ParserBaseParser))).end_pos
                    == end_position
                {
                    // The pre-parser saw an arrow function here, so the full parser
                    // must produce a FunctionLiteral.
                    result = AstNode::as_function_literal(expression as *mut AstNode);
                }
            } else if is_default_constructor(kind) {
                result = Self::default_constructor(this, raw_name, is_derived_constructor(kind), start_position);
            } else {
                let arguments_for_wrapped_function: *mut ZoneList<*const AstRawString> =
                    if ParseInfo::is_wrapped_as_function(info) {
                        Self::prepare_wrapped_arguments(
                            this,
                            isolate,
                            info,
                            ParserBaseParser::zone(this as *const ParserBaseParser),
                        )
                    } else {
                        std::ptr::null_mut::<ZoneList<*const AstRawString>>()
                    };
                result = Self::parse_function_literal(
                    this,
                    raw_name,
                    ScannerLocation::invalid(),
                    FunctionNameValidity::SkipFunctionNameCheck,
                    kind,
                    NO_SOURCE_POSITION,
                    (*ParserBaseParser::flags(this as *const ParserBaseParser)).function_syntax_kind(),
                    ParseInfo::language_mode(info),
                    arguments_for_wrapped_function,
                );
            }
            if ParserBaseParser::has_error(this as *const ParserBaseParser) {
                return std::ptr::null_mut::<FunctionLiteral>();
            }
            if (*ParserBaseParser::flags(this as *const ParserBaseParser)).private_name_lookup_skips_outer_class() {
                DeclarationScope::record_needs_private_name_context_chain_recalc(FunctionLiteral::scope(result));
            }
            FunctionLiteral::set_requires_instance_members_initializer(
                result,
                (*ParserBaseParser::flags(this as *const ParserBaseParser)).requires_instance_members_initializer(),
            );
            FunctionLiteral::set_class_scope_has_private_brand(
                result,
                (*ParserBaseParser::flags(this as *const ParserBaseParser)).class_scope_has_private_brand(),
            );
            FunctionLiteral::set_has_static_private_methods_or_accessors(
                result,
                (*ParserBaseParser::flags(this as *const ParserBaseParser)).has_static_private_methods_or_accessors(),
            );
        }
        ParseInfo::set_max_info_id(info, ParserBaseParser::get_last_info_id(this as *const ParserBaseParser));
        result
    }

    pub unsafe fn parse_class_for_member_initialization(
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
        let nearest_decl_scope = Scope::get_declaration_scope((*this).base.original_scope);
        let enclosing_kind: FunctionKind =
            if (*ParserBaseParser::flags(this as *const ParserBaseParser)).class_initializer_allows_await() {
                FunctionKind::AsyncGeneratorFunction
            } else {
                FunctionKind::GeneratorFunction
            };
        rt::object!(
            function_state = ParserBaseFunctionState::<Self, *mut BreakableStatement>::construct_with_kind(
                &raw mut (*this).base.function_state,
                &raw mut (*this).base.scope,
                nearest_decl_scope,
                enclosing_kind
            )
        );
        // We preparse the class members that are not fields with initializers
        // in order to collect the function literal ids.
        let _mode_scope = rt::scoped(ScopedModification::<ParserMode>::new(
            &raw mut (*this).mode,
            if (*this).allow_lazy { ParserMode::PARSE_LAZILY } else { ParserMode::PARSE_EAGERLY },
        ));
        rt::object!(ExpressionParsingScope<ParserTypesParser, Self>, no_expression_scope = ExpressionParsingScope::<ParserTypesParser, Self>::construct::<FuncNameInferrer, AstNodeFactory, ParserFormalParameters, *mut BreakableStatement>(ParserBaseParser::impl_(this as *mut ParserBaseParser), ExpressionScopeScopeType::Expression));
        // Reparse the whole class body to build member initializer functions.
        let initializer: *mut FunctionLiteral = {
            let is_anonymous = Self::is_empty_identifier(this, class_name);
            let _block_state =
                rt::scoped(ParserBaseBlockState::<Self>::new(&raw mut (*this).base.scope, (*this).base.original_scope));
            ParserBaseParser::raise_language_mode(this as *mut ParserBaseParser, LanguageMode::Strict);
            let _object_literal_scope_state = rt::scoped(ParserBaseBlockState::<Self>::new(
                &raw mut (*this).base.object_literal_scope,
                std::ptr::null_mut::<Scope>(),
            ));
            let mut class_info = ParserBaseClassInfoParser::new(this as *mut ParserBaseParser);
            class_info.set_is_anonymous(is_anonymous);
            // Create an arbitrary non-Null expression to indicate that the class
            // extends something. Doing so unconditionally is fine because:
            //  - the fact whether the class extends something affects parsing of
            //    'super' expressions which cause parse-time syntax_error if the class
            //    is not a derived one. However, all such errors must have been
            //    reported during initial parse of the class declaration.
            //  - "extends" clause affects class constructor's FunctionKind, but here
            //    we are interested only in the member initializer functions and thus
            //    we can ignore the constructor function details.
            //
            // Given all the above we can simplify things and for the purpose of class
            // member initializers reparsing don't bother propagating the existence of
            // the "extends" clause through scope serialization/deserialization.
            class_info.extends = AstNodeFactory::new_null_literal(
                ParserBaseParser::factory(this as *mut ParserBaseParser),
                NO_SOURCE_POSITION,
            ) as *mut Expression;
            // Note that we don't recheck class_name for strict-reserved words or eval
            // because all such checks have already been done during initial paring and
            // respective SyntaxErrors must have been thrown if necessary.

            // Class initializers don't care about position of the class token.
            let class_token_pos = NO_SOURCE_POSITION;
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

            if matches!(initializer_kind, FunctionKind::ClassMembersInitializerFunctionPrecededByStatic) {
                ParserBaseClassInfoParser::ensure_static_elements_scope::<
                    FuncNameInferrer,
                    AstNodeFactory,
                    ParserTypesParser,
                    ParserFormalParameters,
                    *mut BreakableStatement,
                >(&raw mut class_info, this as *mut ParserBaseParser, NO_SOURCE_POSITION, -1);
            } else if matches!(initializer_kind, FunctionKind::ClassStaticInitializerFunctionPrecededByMember) {
                ParserBaseClassInfoParser::ensure_instance_members_scope::<
                    FuncNameInferrer,
                    AstNodeFactory,
                    ParserTypesParser,
                    ParserFormalParameters,
                    *mut BreakableStatement,
                >(&raw mut class_info, this as *mut ParserBaseParser, NO_SOURCE_POSITION, -1);
            }
            ParserBaseParser::reset_info_id(this as *mut ParserBaseParser, initializer_id.wrapping_sub(1));
            ParserBaseParser::parse_class_literal_body(
                this as *mut ParserBaseParser,
                &raw mut class_info,
                class_name,
                class_token_pos,
                TokenValue::Eos,
            );
            if is_class_instance_initializer_function(initializer_kind) {
                Self::create_instance_members_initializer(this, class_name, &raw mut class_info)
            } else {
                Self::create_static_elements_initializer(this, class_name, &raw mut class_info)
            }
        };
        if ParserBaseParser::has_error(this as *const ParserBaseParser) {
            return std::ptr::null_mut::<FunctionLiteral>();
        }
        if (*ParserBaseParser::flags(this as *const ParserBaseParser)).private_name_lookup_skips_outer_class() {
            DeclarationScope::record_needs_private_name_context_chain_recalc(FunctionLiteral::scope(initializer));
        }
        ExpressionParsingScope::<ParserTypesParser, Self>::validate_expression(no_expression_scope);
        initializer
    }

    pub unsafe fn parse_module_item(this: *mut Self) -> *mut Statement {
        // https://tc39.es/ecma262/#prod-ModuleItem
        // ModuleItem :
        //    ImportDeclaration
        //    ExportDeclaration
        //    StatementListItem

        let next = ParserBaseParser::peek(this as *mut ParserBaseParser);
        if matches!(next, TokenValue::Export) {
            return Self::parse_export_declaration(this);
        }
        if matches!(next, TokenValue::Import) {
            // We must be careful not to parse a dynamic import expression as an import
            // declaration. Same for import.meta expressions.
            let peek_ahead = ParserBaseParser::peek_ahead(this as *mut ParserBaseParser);
            if !matches!(peek_ahead, TokenValue::LeftParen | TokenValue::Period) {
                Self::parse_import_declaration(this);
                return AstNodeFactory::empty_statement(ParserBaseParser::factory(this as *mut ParserBaseParser))
                    as *mut Statement;
            }
        }
        ParserBaseParser::parse_statement_list_item::<*mut Statement, *mut Expression>(this as *mut ParserBaseParser)
    }

    pub unsafe fn parse_module_item_list(this: *mut Self, body: *mut ScopedList<*mut Statement>) {
        // https://tc39.es/ecma262/#prod-Module
        // Module :
        //    ModuleBody?
        //
        // https://tc39.es/ecma262/#prod-ModuleItemList
        // ModuleBody :
        //    ModuleItem*

        while !matches!(ParserBaseParser::peek(this as *mut ParserBaseParser), TokenValue::Eos) {
            let stat = Self::parse_module_item(this);
            if stat.is_null() {
                return;
            }
            if (*stat).base.is_empty_statement() {
                continue;
            }
            <ScopedList<*mut Statement>>::add(body, stat);
        }
    }

    pub unsafe fn parse_module_specifier(this: *mut Self) -> *const AstRawString {
        // ModuleSpecifier :
        //    StringLiteral

        ParserBaseParser::expect(this as *mut ParserBaseParser, TokenValue::String);
        Self::get_symbol(this)
    }

    pub unsafe fn parse_export_clause(
        ret: *mut SmallZoneVector<ExportClauseData, 8>,
        this: *mut Self,
        reserved_loc: *mut ScannerLocation,
        string_literal_local_name_loc: *mut ScannerLocation,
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
        SmallZoneVector::<ExportClauseData, 8>::construct::<{ INLINE_SIZE_8 }>(
            ret,
            ParserBaseParser::zone(this as *const ParserBaseParser),
        );
        ParserBaseParser::expect(this as *mut ParserBaseParser, TokenValue::LeftBrace);
        let mut name_tok = TokenValue::TemplateSpan;
        while !matches!(
            {
                name_tok = ParserBaseParser::peek(this as *mut ParserBaseParser);
                name_tok
            },
            TokenValue::RightBrace
        ) {
            let local_name = Self::parse_export_specifier_name(this);
            if !(*string_literal_local_name_loc).is_valid() && matches!(name_tok, TokenValue::String) {
                // Keep track of the first string literal local name exported for error
                // reporting. These must be followed by a 'from' clause.
                *string_literal_local_name_loc =
                    *Scanner::location(ParserBaseParser::scanner(this as *const ParserBaseParser));
            } else if !(*reserved_loc).is_valid()
                && !Token::is_valid_identifier(
                    name_tok,
                    LanguageMode::Strict,
                    false,
                    (*ParserBaseParser::flags(this as *const ParserBaseParser)).is_module(),
                )
            {
                // Keep track of the first reserved word encountered in case our
                // caller needs to report an error.
                *reserved_loc = *Scanner::location(ParserBaseParser::scanner(this as *const ParserBaseParser));
            }
            let mut location = *Scanner::location(ParserBaseParser::scanner(this as *const ParserBaseParser));
            let export_name: *const AstRawString;
            if ParserBaseParser::check_contextual_keyword(
                this as *mut ParserBaseParser,
                AstValueFactory::as_string(ParserBaseParser::ast_value_factory(this as *const ParserBaseParser)),
            ) {
                export_name = Self::parse_export_specifier_name(this);
                // Set the location to the whole "a as b" string, so that it makes sense
                // both for errors due to "a" and for errors due to "b".
                location.end_pos =
                    (*Scanner::location(ParserBaseParser::scanner(this as *const ParserBaseParser))).end_pos;
            } else {
                export_name = local_name;
            }
            SmallVectorZoneAllocator::<ExportClauseData, 8>::push_back(
                ret as *mut SmallVectorZoneAllocator<ExportClauseData, 8>,
                ExportClauseData { export_name, local_name, location },
            );
            if matches!(ParserBaseParser::peek(this as *mut ParserBaseParser), TokenValue::RightBrace) {
                break;
            }
            if !ParserBaseParser::check(this as *mut ParserBaseParser, TokenValue::Comma) {
                ParserBaseParser::report_unexpected_token(
                    this as *mut ParserBaseParser,
                    ParserBaseParser::next(this as *mut ParserBaseParser),
                );
                break;
            }
        }
        ParserBaseParser::expect(this as *mut ParserBaseParser, TokenValue::RightBrace);
    }

    pub unsafe fn parse_export_specifier_name(this: *mut Self) -> *const AstRawString {
        let next = ParserBaseParser::next(this as *mut ParserBaseParser);
        // IdentifierName
        if Token::is_property_name(next) {
            return Self::get_symbol(this);
        }
        // ModuleExportName
        if matches!(next, TokenValue::String) {
            let export_name = Self::get_symbol(this);
            if AstRawString::is_one_byte(export_name) {
                return export_name;
            }
            if !Utf16::has_unpaired_surrogate(
                AstRawString::raw_data(export_name) as *const u16,
                AstRawString::length(export_name) as usize,
            ) {
                return export_name;
            }
            ParserBaseParser::report_message(this as *mut ParserBaseParser, MessageTemplate::InvalidModuleExportName);
            return Self::empty_identifier_string(this);
        }
        ParserBaseParser::report_unexpected_token(this as *mut ParserBaseParser, next);
        Self::empty_identifier_string(this)
    }

    pub unsafe fn parse_named_imports(this: *mut Self, pos: i32) -> *mut ZoneList<*const NamedImport> {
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

        ParserBaseParser::expect(this as *mut ParserBaseParser, TokenValue::LeftBrace);
        let result = Zone::make::<ZoneList<*const NamedImport>>(
            ParserBaseParser::zone(this as *const ParserBaseParser),
            ZoneList::<*const NamedImport>::new(1, ParserBaseParser::zone(this as *const ParserBaseParser)),
        );
        while !matches!(ParserBaseParser::peek(this as *mut ParserBaseParser), TokenValue::RightBrace) {
            let import_name = Self::parse_export_specifier_name(this);
            let mut local_name = import_name;
            let location = *Scanner::location(ParserBaseParser::scanner(this as *const ParserBaseParser));
            // In the presence of 'as', the left-side of the 'as' can
            // be any IdentifierName. But without 'as', it must be a valid
            // BindingIdentifier.
            if ParserBaseParser::check_contextual_keyword(
                this as *mut ParserBaseParser,
                AstValueFactory::as_string(ParserBaseParser::ast_value_factory(this as *const ParserBaseParser)),
            ) {
                local_name =
                    ParserBaseParser::parse_property_name::<*const AstRawString>(this as *mut ParserBaseParser);
            }
            if !Token::is_valid_identifier(
                Scanner::current_token(ParserBaseParser::scanner(this as *const ParserBaseParser)),
                LanguageMode::Strict,
                false,
                (*ParserBaseParser::flags(this as *const ParserBaseParser)).is_module(),
            ) {
                ParserBaseParser::report_message(this as *mut ParserBaseParser, MessageTemplate::UnexpectedReserved);
                return std::ptr::null_mut::<ZoneList<*const NamedImport>>();
            } else if Self::is_eval_or_arguments(this, local_name) {
                ParserBaseParser::report_message(this as *mut ParserBaseParser, MessageTemplate::StrictEvalArguments);
                return std::ptr::null_mut::<ZoneList<*const NamedImport>>();
            }
            Self::declare_unbound_variable(
                this,
                local_name,
                VariableMode::Const,
                InitializationFlag::NeedsInitialization,
                ParserBaseParser::position(this as *const ParserBaseParser),
            );
            let import = Zone::make::<NamedImport>(
                ParserBaseParser::zone(this as *const ParserBaseParser),
                NamedImport::new(import_name, local_name, location),
            );
            ZoneList::<*const NamedImport>::add_2(
                result,
                import,
                ParserBaseParser::zone(this as *const ParserBaseParser),
            );
            if matches!(ParserBaseParser::peek(this as *mut ParserBaseParser), TokenValue::RightBrace) {
                break;
            }
            ParserBaseParser::expect(this as *mut ParserBaseParser, TokenValue::Comma);
        }
        ParserBaseParser::expect(this as *mut ParserBaseParser, TokenValue::RightBrace);
        result
    }

    pub unsafe fn parse_import_with_or_assert_clause(this: *mut Self) -> *mut ImportAttributes {
        // WithClause :
        //    with '{' '}'
        //    with '{' WithEntries ','? '}'

        // WithEntries :
        //    LiteralPropertyName
        //    LiteralPropertyName ':' StringLiteral , WithEntries

        let import_attributes = Zone::make_zone::<ImportAttributes>(
            ParserBaseParser::zone(this as *const ParserBaseParser),
            ParserBaseParser::zone(this as *const ParserBaseParser),
        );
        if (*V8_FLAGS.p()).harmony_import_attributes.to_bool()
            && ParserBaseParser::check(this as *mut ParserBaseParser, TokenValue::With)
        {
            // 'with' keyword consumed
        } else {
            return import_attributes;
        }
        ParserBaseParser::expect(this as *mut ParserBaseParser, TokenValue::LeftBrace);
        while !matches!(ParserBaseParser::peek(this as *mut ParserBaseParser), TokenValue::RightBrace) {
            let attribute_key: *const AstRawString =
                if ParserBaseParser::check(this as *mut ParserBaseParser, TokenValue::String) {
                    Self::get_symbol(this)
                } else {
                    ParserBaseParser::parse_property_name::<*const AstRawString>(this as *mut ParserBaseParser)
                };
            let mut location = *Scanner::location(ParserBaseParser::scanner(this as *const ParserBaseParser));
            ParserBaseParser::expect(this as *mut ParserBaseParser, TokenValue::Colon);
            ParserBaseParser::expect(this as *mut ParserBaseParser, TokenValue::String);
            let attribute_value = Self::get_symbol(this);
            // Set the location to the whole "key: 'value'"" string, so that it makes
            // sense both for errors due to the key and errors due to the value.
            location.end_pos = (*Scanner::location(ParserBaseParser::scanner(this as *const ParserBaseParser))).end_pos;
            let result = MapAstRawString::insert::<PairAstRawStringPtr, (), ()>(
                import_attributes as *mut MapAstRawString,
                &mut make_pair::<*const AstRawString, pair<*const AstRawString, ScannerLocation>>(
                    attribute_key,
                    make_pair::<*const AstRawString, ScannerLocation>(attribute_value, location),
                ),
            );
            if !result.second {
                // It is a syntax error if two WithEntries have the same key.
                ParserBaseParser::report_message_at::<AstRawString>(
                    this as *mut ParserBaseParser,
                    location,
                    MessageTemplate::ImportAttributesDuplicateKey,
                    attribute_key,
                );
                break;
            }
            if matches!(ParserBaseParser::peek(this as *mut ParserBaseParser), TokenValue::RightBrace) {
                break;
            }
            if !ParserBaseParser::check(this as *mut ParserBaseParser, TokenValue::Comma) {
                ParserBaseParser::report_unexpected_token(
                    this as *mut ParserBaseParser,
                    ParserBaseParser::next(this as *mut ParserBaseParser),
                );
                break;
            }
        }
        ParserBaseParser::expect(this as *mut ParserBaseParser, TokenValue::RightBrace);
        import_attributes
    }

    pub unsafe fn parse_import_declaration(this: *mut Self) {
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

        let pos = ParserBaseParser::peek_position(this as *const ParserBaseParser);
        ParserBaseParser::expect(this as *mut ParserBaseParser, TokenValue::Import);
        let tok = ParserBaseParser::peek(this as *mut ParserBaseParser);
        // 'import' ModuleSpecifier ';'
        if matches!(tok, TokenValue::String) {
            let specifier_loc = *Scanner::peek_location(ParserBaseParser::scanner(this as *const ParserBaseParser));
            let module_specifier = Self::parse_module_specifier(this);
            let import_attributes = Self::parse_import_with_or_assert_clause(this) as *const ImportAttributes;
            ParserBaseParser::expect_semicolon(this as *mut ParserBaseParser);
            SourceTextModuleDescriptor::add_empty_import(
                ParserBaseParser::module(this as *const ParserBaseParser),
                module_specifier,
                import_attributes,
                specifier_loc,
                ParserBaseParser::zone(this as *const ParserBaseParser),
            );
            return;
        }
        // Parse ImportedDefaultBinding or 'source' ImportedBinding if present.
        let mut import_default_binding: *const AstRawString = std::ptr::null::<AstRawString>();
        let mut import_default_binding_loc = ScannerLocation::new();
        let mut import_phase = ModuleImportPhase::Evaluation;
        if !matches!(tok, TokenValue::Mul | TokenValue::LeftBrace) {
            if (*V8_FLAGS.p()).js_source_phase_imports.to_bool()
                && ParserBaseParser::peek_contextual_keyword(
                    this as *mut ParserBaseParser,
                    AstValueFactory::source_string(ParserBaseParser::ast_value_factory(
                        this as *const ParserBaseParser,
                    )),
                )
                && Token::is_any_identifier(ParserBaseParser::peek_ahead(this as *mut ParserBaseParser))
                && matches!(ParserBaseParser::peek_ahead_ahead(this as *mut ParserBaseParser), TokenValue::Identifier)
            {
                ParserBaseParser::consume(this as *mut ParserBaseParser, TokenValue::Identifier);
                import_phase = ModuleImportPhase::Source;
            } else if (*V8_FLAGS.p()).js_defer_import_eval.to_bool()
                && ParserBaseParser::peek_contextual_keyword(
                    this as *mut ParserBaseParser,
                    AstValueFactory::defer_string(ParserBaseParser::ast_value_factory(this as *const ParserBaseParser)),
                )
                && matches!(ParserBaseParser::peek_ahead(this as *mut ParserBaseParser), TokenValue::Mul)
                && matches!(ParserBaseParser::peek_ahead_ahead(this as *mut ParserBaseParser), TokenValue::Identifier)
            {
                ParserBaseParser::consume(this as *mut ParserBaseParser, TokenValue::Identifier);
                import_phase = ModuleImportPhase::Defer;
            }
            // 'import defer' is only allowed with namespaced import
            if !matches!(import_phase, ModuleImportPhase::Defer) {
                import_default_binding = ParserBaseParser::parse_non_restricted_identifier::<*const AstRawString>(
                    this as *mut ParserBaseParser,
                );
                import_default_binding_loc =
                    *Scanner::location(ParserBaseParser::scanner(this as *const ParserBaseParser));
                Self::declare_unbound_variable(
                    this,
                    import_default_binding,
                    VariableMode::Const,
                    InitializationFlag::NeedsInitialization,
                    pos,
                );
            }
        }
        // Parse NameSpaceImport or NamedImports if present.
        let mut module_namespace_binding: *const AstRawString = std::ptr::null::<AstRawString>();
        let mut module_namespace_binding_loc = ScannerLocation::new();
        let mut named_imports: *const ZoneList<*const NamedImport> = std::ptr::null::<ZoneList<*const NamedImport>>();
        if !matches!(import_phase, ModuleImportPhase::Source)
            && (import_default_binding.is_null()
                || ParserBaseParser::check(this as *mut ParserBaseParser, TokenValue::Comma))
        {
            match ParserBaseParser::peek(this as *mut ParserBaseParser) {
                TokenValue::Mul => {
                    ParserBaseParser::consume(this as *mut ParserBaseParser, TokenValue::Mul);
                    ParserBaseParser::expect_contextual_keyword(
                        this as *mut ParserBaseParser,
                        AstValueFactory::as_string(ParserBaseParser::ast_value_factory(
                            this as *const ParserBaseParser,
                        )),
                        std::ptr::null::<i8>(),
                        -1,
                    );
                    module_namespace_binding = ParserBaseParser::parse_non_restricted_identifier::<*const AstRawString>(
                        this as *mut ParserBaseParser,
                    );
                    module_namespace_binding_loc =
                        *Scanner::location(ParserBaseParser::scanner(this as *const ParserBaseParser));
                    Self::declare_unbound_variable(
                        this,
                        module_namespace_binding,
                        VariableMode::Const,
                        InitializationFlag::CreatedInitialized,
                        pos,
                    );
                }
                TokenValue::LeftBrace => {
                    if matches!(import_phase, ModuleImportPhase::Defer) {
                        ParserBaseParser::report_unexpected_token(
                            this as *mut ParserBaseParser,
                            Scanner::current_token(ParserBaseParser::scanner(this as *const ParserBaseParser)),
                        );
                        return;
                    }
                    named_imports = Self::parse_named_imports(this, pos);
                }
                _ => {
                    ParserBaseParser::report_unexpected_token(
                        this as *mut ParserBaseParser,
                        Scanner::current_token(ParserBaseParser::scanner(this as *const ParserBaseParser)),
                    );
                    return;
                }
            }
        }
        ParserBaseParser::expect_contextual_keyword(
            this as *mut ParserBaseParser,
            AstValueFactory::from_string(ParserBaseParser::ast_value_factory(this as *const ParserBaseParser)),
            std::ptr::null::<i8>(),
            -1,
        );
        let specifier_loc = *Scanner::peek_location(ParserBaseParser::scanner(this as *const ParserBaseParser));
        let module_specifier = Self::parse_module_specifier(this);
        // TODO(42204365): Enable import attributes with source phase import once
        // specified.
        let import_attributes = if !matches!(import_phase, ModuleImportPhase::Source) {
            Self::parse_import_with_or_assert_clause(this)
        } else {
            Zone::make_zone::<ImportAttributes>(
                ParserBaseParser::zone(this as *const ParserBaseParser),
                ParserBaseParser::zone(this as *const ParserBaseParser),
            )
        } as *const ImportAttributes;
        ParserBaseParser::expect_semicolon(this as *mut ParserBaseParser);
        // Now that we have all the information, we can make the appropriate
        // declarations.

        // TODO(neis): Would prefer to call declare_variable for each case below rather
        // than above and in parse_named_imports, but then a possible error message
        // would point to the wrong location.  Maybe have a DeclareAt version of
        // Declare that takes a location?

        if !module_namespace_binding.is_null() {
            SourceTextModuleDescriptor::add_star_import(
                ParserBaseParser::module(this as *const ParserBaseParser),
                module_namespace_binding,
                module_specifier,
                import_phase,
                import_attributes,
                module_namespace_binding_loc,
                specifier_loc,
                ParserBaseParser::zone(this as *const ParserBaseParser),
            );
        }
        if !import_default_binding.is_null() {
            SourceTextModuleDescriptor::add_import(
                ParserBaseParser::module(this as *const ParserBaseParser),
                AstValueFactory::default_string(ParserBaseParser::ast_value_factory(this as *const ParserBaseParser)),
                import_default_binding,
                module_specifier,
                import_phase,
                import_attributes,
                import_default_binding_loc,
                specifier_loc,
                ParserBaseParser::zone(this as *const ParserBaseParser),
            );
        }
        if !named_imports.is_null() {
            if ZoneList::<*const NamedImport>::length(named_imports) == 0 {
                SourceTextModuleDescriptor::add_empty_import(
                    ParserBaseParser::module(this as *const ParserBaseParser),
                    module_specifier,
                    import_attributes,
                    specifier_loc,
                    ParserBaseParser::zone(this as *const ParserBaseParser),
                );
            } else {
                for import in rt::values(
                    ZoneList::<*const NamedImport>::begin_const(named_imports),
                    ZoneList::<*const NamedImport>::end_const(named_imports),
                ) {
                    SourceTextModuleDescriptor::add_import(
                        ParserBaseParser::module(this as *const ParserBaseParser),
                        (*import).import_name,
                        (*import).local_name,
                        module_specifier,
                        import_phase,
                        import_attributes,
                        (*import).location,
                        specifier_loc,
                        ParserBaseParser::zone(this as *const ParserBaseParser),
                    );
                }
            }
        }
    }

    pub unsafe fn parse_export_default(this: *mut Self) -> *mut Statement {
        //  Supports the following productions, starting after the 'default' token:
        //    'export' 'default' HoistableDeclaration
        //    'export' 'default' ClassDeclaration
        //    'export' 'default' AssignmentExpression[In] ';'

        ParserBaseParser::expect(this as *mut ParserBaseParser, TokenValue::Default);
        let default_loc = *Scanner::location(ParserBaseParser::scanner(this as *const ParserBaseParser));
        let mut local_names =
            ZoneList::<*const AstRawString>::new(1, ParserBaseParser::zone(this as *const ParserBaseParser));
        let mut result: *mut Statement = std::ptr::null_mut::<Statement>();
        let on = ParserBaseParser::peek(this as *mut ParserBaseParser);
        match on {
            TokenValue::Function => {
                result = ParserBaseParser::parse_hoistable_declaration::<*mut Statement>(
                    this as *mut ParserBaseParser,
                    &raw mut local_names,
                    true,
                );
            }
            TokenValue::Class => {
                ParserBaseParser::consume(this as *mut ParserBaseParser, TokenValue::Class);
                result = ParserBaseParser::parse_class_declaration(
                    this as *mut ParserBaseParser,
                    &raw mut local_names,
                    true,
                );
            }
            _ => 'switch: {
                if on == TokenValue::Async {
                    if matches!(ParserBaseParser::peek_ahead(this as *mut ParserBaseParser), TokenValue::Function)
                        && !Scanner::has_line_terminator_after_next(ParserBaseParser::scanner(
                            this as *const ParserBaseParser,
                        ))
                    {
                        ParserBaseParser::consume(this as *mut ParserBaseParser, TokenValue::Async);
                        result = ParserBaseParser::parse_async_function_declaration::<*mut Statement>(
                            this as *mut ParserBaseParser,
                            &raw mut local_names,
                            true,
                        );
                        break 'switch;
                    }
                }
                let pos = ParserBaseParser::position(this as *const ParserBaseParser);
                let value =
                    ParserBaseParser::parse_assignment_expression::<*mut Expression>(this as *mut ParserBaseParser);
                Self::set_function_name(
                    this,
                    value,
                    AstValueFactory::default_string(ParserBaseParser::ast_value_factory(
                        this as *const ParserBaseParser,
                    )),
                    std::ptr::null::<AstRawString>(),
                );
                let local_name = AstValueFactory::dot_default_string(ParserBaseParser::ast_value_factory(
                    this as *const ParserBaseParser,
                ));
                ZoneList::<*const AstRawString>::add_2(
                    &raw mut local_names,
                    local_name,
                    ParserBaseParser::zone(this as *const ParserBaseParser),
                );
                // It's fine to declare this as VariableMode::kConst because the user has
                // no way of writing to it.
                let proxy = Self::declare_bound_variable(this, local_name, VariableMode::Const, pos);
                Variable::set_initializer_position(
                    VariableProxy::var(proxy),
                    ParserBaseParser::position(this as *const ParserBaseParser),
                );
                let assignment = AstNodeFactory::new_assignment(
                    ParserBaseParser::factory(this as *mut ParserBaseParser),
                    TokenValue::Init,
                    proxy as *mut Expression,
                    value,
                    NO_SOURCE_POSITION,
                );
                result = &raw mut (*Self::ignore_completion(
                    this,
                    AstNodeFactory::new_expression_statement(
                        ParserBaseParser::factory(this as *mut ParserBaseParser),
                        assignment as *mut Expression,
                        NO_SOURCE_POSITION,
                    ) as *mut Statement,
                ))
                .base
                .base;
                ParserBaseParser::expect_semicolon(this as *mut ParserBaseParser);
            }
        }
        if !result.is_null() {
            SourceTextModuleDescriptor::add_export(
                ParserBaseParser::module(this as *const ParserBaseParser),
                *ZoneList::<*const AstRawString>::first(&raw const local_names),
                AstValueFactory::default_string(ParserBaseParser::ast_value_factory(this as *const ParserBaseParser)),
                default_loc,
                ParserBaseParser::zone(this as *const ParserBaseParser),
            );
        }
        result
    }

    /// Generate the next internal variable name for binding an exported namespace
    /// object (used to implement the "export * as" syntax).
    pub unsafe fn next_internal_namespace_export_name(this: *mut Self) -> *const AstRawString {
        let prefix: *const i8 = c".ns-export".as_ptr();
        rt::object!(basic_string<i8>, s = <basic_string<i8>>::construct_with_s(prefix, rt::zeroed!(allocator<i8>)));
        {
            rt::temp!(t, basic_string<i8>);
            to_string(t.p(), {
                let v = (*this).number_of_named_namespace_exports;
                (*this).number_of_named_namespace_exports = v.wrapping_add(1);
                v
            });
            <basic_string<i8>>::append(s, t.live());
        }
        AstValueFactory::get_one_byte_string_str(
            ParserBaseParser::ast_value_factory(this as *const ParserBaseParser),
            <basic_string<i8>>::c_str(s),
        )
    }

    pub unsafe fn parse_export_star(this: *mut Self) {
        let pos = ParserBaseParser::position(this as *const ParserBaseParser);
        ParserBaseParser::consume(this as *mut ParserBaseParser, TokenValue::Mul);
        if !ParserBaseParser::peek_contextual_keyword(
            this as *mut ParserBaseParser,
            AstValueFactory::as_string(ParserBaseParser::ast_value_factory(this as *const ParserBaseParser)),
        ) {
            // 'export' '*' 'from' ModuleSpecifier ';'
            let loc = *Scanner::location(ParserBaseParser::scanner(this as *const ParserBaseParser));
            ParserBaseParser::expect_contextual_keyword(
                this as *mut ParserBaseParser,
                AstValueFactory::from_string(ParserBaseParser::ast_value_factory(this as *const ParserBaseParser)),
                std::ptr::null::<i8>(),
                -1,
            );
            let specifier_loc = *Scanner::peek_location(ParserBaseParser::scanner(this as *const ParserBaseParser));
            let module_specifier = Self::parse_module_specifier(this);
            let import_attributes = Self::parse_import_with_or_assert_clause(this) as *const ImportAttributes;
            ParserBaseParser::expect_semicolon(this as *mut ParserBaseParser);
            SourceTextModuleDescriptor::add_star_export(
                ParserBaseParser::module(this as *const ParserBaseParser),
                module_specifier,
                import_attributes,
                loc,
                specifier_loc,
                ParserBaseParser::zone(this as *const ParserBaseParser),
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

        ParserBaseParser::expect_contextual_keyword(
            this as *mut ParserBaseParser,
            AstValueFactory::as_string(ParserBaseParser::ast_value_factory(this as *const ParserBaseParser)),
            std::ptr::null::<i8>(),
            -1,
        );
        let export_name = Self::parse_export_specifier_name(this);
        let export_name_loc = *Scanner::location(ParserBaseParser::scanner(this as *const ParserBaseParser));
        let local_name = Self::next_internal_namespace_export_name(this);
        let local_name_loc = ScannerLocation::invalid();
        Self::declare_unbound_variable(
            this,
            local_name,
            VariableMode::Const,
            InitializationFlag::CreatedInitialized,
            pos,
        );
        ParserBaseParser::expect_contextual_keyword(
            this as *mut ParserBaseParser,
            AstValueFactory::from_string(ParserBaseParser::ast_value_factory(this as *const ParserBaseParser)),
            std::ptr::null::<i8>(),
            -1,
        );
        let specifier_loc = *Scanner::peek_location(ParserBaseParser::scanner(this as *const ParserBaseParser));
        let module_specifier = Self::parse_module_specifier(this);
        let import_attributes = Self::parse_import_with_or_assert_clause(this) as *const ImportAttributes;
        ParserBaseParser::expect_semicolon(this as *mut ParserBaseParser);
        SourceTextModuleDescriptor::add_star_import(
            ParserBaseParser::module(this as *const ParserBaseParser),
            local_name,
            module_specifier,
            ModuleImportPhase::Evaluation,
            import_attributes,
            local_name_loc,
            specifier_loc,
            ParserBaseParser::zone(this as *const ParserBaseParser),
        );
        SourceTextModuleDescriptor::add_export(
            ParserBaseParser::module(this as *const ParserBaseParser),
            local_name,
            export_name,
            export_name_loc,
            ParserBaseParser::zone(this as *const ParserBaseParser),
        );
    }

    pub unsafe fn parse_export_declaration(this: *mut Self) -> *mut Statement {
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
        //    'export' 'default' ... (handled in parse_export_default)
        //
        // ModuleExportName :
        //   StringLiteral

        ParserBaseParser::expect(this as *mut ParserBaseParser, TokenValue::Export);
        let mut result: *mut Statement = std::ptr::null_mut::<Statement>();
        let mut names =
            ZoneList::<*const AstRawString>::new(1, ParserBaseParser::zone(this as *const ParserBaseParser));
        let mut loc = *Scanner::peek_location(ParserBaseParser::scanner(this as *const ParserBaseParser));
        let on = ParserBaseParser::peek(this as *mut ParserBaseParser);
        match on {
            TokenValue::Default => return Self::parse_export_default(this),
            TokenValue::Mul => {
                Self::parse_export_star(this);
                return AstNodeFactory::empty_statement(ParserBaseParser::factory(this as *mut ParserBaseParser))
                    as *mut Statement;
            }
            TokenValue::LeftBrace => {
                // There are two cases here:
                //
                // 'export' ExportClause ';'
                // and
                // 'export' ExportClause FromClause ';'
                //
                // In the first case, the exported identifiers in ExportClause must
                // not be reserved words, while in the latter they may be. We
                // pass in a location that gets filled with the first reserved word
                // encountered, and then throw a syntax_error if we are in the
                // non-FromClause case.
                let mut reserved_loc = ScannerLocation::invalid();
                let mut string_literal_local_name_loc = ScannerLocation::invalid();
                rt::local!(SmallZoneVector<ExportClauseData, 8>, export_data = Self::parse_export_clause(this, &raw mut reserved_loc, &raw mut string_literal_local_name_loc));
                if ParserBaseParser::check_contextual_keyword(
                    this as *mut ParserBaseParser,
                    AstValueFactory::from_string(ParserBaseParser::ast_value_factory(this as *const ParserBaseParser)),
                ) {
                    let specifier_loc =
                        *Scanner::peek_location(ParserBaseParser::scanner(this as *const ParserBaseParser));
                    let module_specifier = Self::parse_module_specifier(this);
                    let import_attributes = Self::parse_import_with_or_assert_clause(this) as *const ImportAttributes;
                    ParserBaseParser::expect_semicolon(this as *mut ParserBaseParser);
                    if SmallVectorZoneAllocator::<ExportClauseData, 8>::empty(
                        export_data as *const SmallVectorZoneAllocator<ExportClauseData, 8>,
                    ) {
                        SourceTextModuleDescriptor::add_empty_import(
                            ParserBaseParser::module(this as *const ParserBaseParser),
                            module_specifier,
                            import_attributes,
                            specifier_loc,
                            ParserBaseParser::zone(this as *const ParserBaseParser),
                        );
                    } else {
                        for data in rt::each(
                            SmallVectorZoneAllocator::<ExportClauseData, 8>::begin(
                                export_data as *mut SmallVectorZoneAllocator<ExportClauseData, 8>,
                            ),
                            SmallVectorZoneAllocator::<ExportClauseData, 8>::end(
                                export_data as *mut SmallVectorZoneAllocator<ExportClauseData, 8>,
                            ),
                        ) {
                            SourceTextModuleDescriptor::add_export_ast_raw_string(
                                ParserBaseParser::module(this as *const ParserBaseParser),
                                (*data).local_name,
                                (*data).export_name,
                                module_specifier,
                                import_attributes,
                                (*data).location,
                                specifier_loc,
                                ParserBaseParser::zone(this as *const ParserBaseParser),
                            );
                        }
                    }
                } else {
                    if reserved_loc.is_valid() {
                        // No FromClause, so reserved words are invalid in ExportClause.
                        ParserBaseParser::report_message_at_parser(
                            this as *mut ParserBaseParser,
                            reserved_loc,
                            MessageTemplate::UnexpectedReserved,
                        );
                        return std::ptr::null_mut::<Statement>();
                    } else if string_literal_local_name_loc.is_valid() {
                        ParserBaseParser::report_message_at_parser(
                            this as *mut ParserBaseParser,
                            string_literal_local_name_loc,
                            MessageTemplate::ModuleExportNameWithoutFromClause,
                        );
                        return std::ptr::null_mut::<Statement>();
                    }
                    ParserBaseParser::expect_semicolon(this as *mut ParserBaseParser);
                    for data in rt::each(
                        SmallVectorZoneAllocator::<ExportClauseData, 8>::begin(
                            export_data as *mut SmallVectorZoneAllocator<ExportClauseData, 8>,
                        ),
                        SmallVectorZoneAllocator::<ExportClauseData, 8>::end(
                            export_data as *mut SmallVectorZoneAllocator<ExportClauseData, 8>,
                        ),
                    ) {
                        SourceTextModuleDescriptor::add_export(
                            ParserBaseParser::module(this as *const ParserBaseParser),
                            (*data).local_name,
                            (*data).export_name,
                            (*data).location,
                            ParserBaseParser::zone(this as *const ParserBaseParser),
                        );
                    }
                }
                return AstNodeFactory::empty_statement(ParserBaseParser::factory(this as *mut ParserBaseParser))
                    as *mut Statement;
            }
            TokenValue::Function => {
                result = ParserBaseParser::parse_hoistable_declaration::<*mut Statement>(
                    this as *mut ParserBaseParser,
                    &raw mut names,
                    false,
                );
            }
            TokenValue::Class => {
                ParserBaseParser::consume(this as *mut ParserBaseParser, TokenValue::Class);
                result =
                    ParserBaseParser::parse_class_declaration(this as *mut ParserBaseParser, &raw mut names, false);
            }
            TokenValue::Var | TokenValue::Let | TokenValue::Const => {
                result = ParserBaseParser::parse_variable_statement::<*mut Statement, *mut Expression>(
                    this as *mut ParserBaseParser,
                    VariableDeclarationContext::StatementListItem,
                    &raw mut names,
                );
            }
            _ => 'switch: {
                if on == TokenValue::Async {
                    ParserBaseParser::consume(this as *mut ParserBaseParser, TokenValue::Async);
                    if matches!(ParserBaseParser::peek(this as *mut ParserBaseParser), TokenValue::Function)
                        && !Scanner::has_line_terminator_before_next(ParserBaseParser::scanner(
                            this as *const ParserBaseParser,
                        ))
                    {
                        result = ParserBaseParser::parse_async_function_declaration::<*mut Statement>(
                            this as *mut ParserBaseParser,
                            &raw mut names,
                            false,
                        );
                        break 'switch;
                    }
                }
                ParserBaseParser::report_unexpected_token(
                    this as *mut ParserBaseParser,
                    Scanner::current_token(ParserBaseParser::scanner(this as *const ParserBaseParser)),
                );
                return std::ptr::null_mut::<Statement>();
            }
        }
        loc.end_pos = (*Scanner::location(ParserBaseParser::scanner(this as *const ParserBaseParser))).end_pos;
        let descriptor = ParserBaseParser::module(this as *const ParserBaseParser);
        for name in rt::values(
            ZoneList::<*const AstRawString>::begin(&raw mut names),
            ZoneList::<*const AstRawString>::end(&raw mut names),
        ) {
            SourceTextModuleDescriptor::add_export(
                descriptor,
                name,
                name,
                loc,
                ParserBaseParser::zone(this as *const ParserBaseParser),
            );
        }
        result
    }

    pub unsafe fn declare_unbound_variable(
        this: *mut Self,
        name: *const AstRawString,
        mode: VariableMode,
        init: InitializationFlag,
        pos: i32,
    ) {
        let mut was_added = false;
        Self::declare_variable(
            this,
            name,
            VariableKind::NORMAL_VARIABLE,
            mode,
            init,
            ParserBaseParser::scope(this as *const ParserBaseParser),
            &raw mut was_added,
            pos,
            ParserBaseParser::end_position(this as *const ParserBaseParser),
        );
        // The variable will be added to the declarations list, but since we are not
        // binding it to anything, we can simply ignore it here.
    }

    pub unsafe fn declare_bound_variable(
        this: *mut Self,
        name: *const AstRawString,
        mode: VariableMode,
        pos: i32,
    ) -> *mut VariableProxy {
        let proxy = AstNodeFactory::new_variable_proxy_ast_raw_string(
            ParserBaseParser::factory(this as *mut ParserBaseParser),
            name,
            VariableKind::NORMAL_VARIABLE,
            ParserBaseParser::position(this as *const ParserBaseParser),
        );
        let mut was_added = false;
        let var = Self::declare_variable(
            this,
            name,
            VariableKind::NORMAL_VARIABLE,
            mode,
            Variable::default_initialization_flag(mode),
            ParserBaseParser::scope(this as *const ParserBaseParser),
            &raw mut was_added,
            pos,
            ParserBaseParser::end_position(this as *const ParserBaseParser),
        );
        VariableProxy::bind_to(proxy, var, BindingMode::MarkUse);
        proxy
    }

    pub unsafe fn declare_and_bind_variable(
        this: *mut Self,
        proxy: *mut VariableProxy,
        kind: VariableKind,
        mode: VariableMode,
        scope: *mut Scope,
        was_added: *mut bool,
        initializer_position: i32,
        binding_mode: BindingMode,
    ) {
        let var = Self::declare_variable(
            this,
            VariableProxy::raw_name(proxy),
            kind,
            mode,
            Variable::default_initialization_flag(mode),
            scope,
            was_added,
            (*proxy).base.base.position(),
            NO_SOURCE_POSITION,
        );
        Variable::set_initializer_position(var, initializer_position);
        VariableProxy::bind_to(proxy, var, binding_mode);
    }

    pub unsafe fn declare_variable(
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
        let declaration: *mut Declaration = if matches!(mode, VariableMode::Var) && !Scope::is_declaration_scope(scope)
        {
            &raw mut (*AstNodeFactory::new_nested_variable_declaration(
                ParserBaseParser::factory(this as *mut ParserBaseParser),
                scope,
                begin,
            ))
            .base
            .base
        } else {
            AstNodeFactory::new_variable_declaration(ParserBaseParser::factory(this as *mut ParserBaseParser), begin)
                as *mut Declaration
        };
        Self::declare(this, declaration, name, kind, mode, init, scope, was_added, begin, end);
        Declaration::var(declaration)
    }

    pub unsafe fn declare(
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
        Scope::declare_variable(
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
            let loc = ScannerLocation::with_b(
                var_begin_pos,
                if var_end_pos != NO_SOURCE_POSITION { var_end_pos } else { var_begin_pos.wrapping_add(1) },
            );
            if matches!(variable_kind, VariableKind::PARAMETER_VARIABLE) {
                ParserBaseParser::report_message_at_parser(
                    this as *mut ParserBaseParser,
                    loc,
                    MessageTemplate::ParamDupe,
                );
            } else {
                ParserBaseParser::report_message_at::<AstRawString>(
                    this as *mut ParserBaseParser,
                    loc,
                    MessageTemplate::VarRedeclaration,
                    Variable::raw_name(Declaration::var(declaration)),
                );
            }
        } else if sloppy_mode_block_scope_function_redefinition {
            let p = &raw mut (*this).use_counts[22];
            *p = (*p).wrapping_add(1);
        }
    }
}

pub trait BuildInitializationBlock<T, U>: Sized {
    unsafe fn build_initialization_block(this: *mut Self, parsing_result: *mut DeclarationParsingResult<Self, T>) -> U;
}

impl Parser {
    pub unsafe fn build_initialization_block(
        this: *mut Self,
        parsing_result: *mut DeclarationParsingResult<Self, *mut Expression>,
    ) -> *mut Statement {
        rt::scoped!(
            ScopedList<*mut Statement>,
            statements =
                <ScopedList<*mut Statement>>::new(ParserBaseParser::pointer_buffer(this as *mut ParserBaseParser))
        );
        for declaration in rt::each(
            VectorDeclarationParsingResultDeclaration::begin(&raw mut (*parsing_result).declarations).__i,
            VectorDeclarationParsingResultDeclaration::end(&raw mut (*parsing_result).declarations).__i,
        ) {
            if (*declaration).initializer.is_null() {
                continue;
            }
            Self::initialize_variables(this, &raw mut statements, (*parsing_result).descriptor.kind, declaration);
        }
        &raw mut (*AstNodeFactory::new_block_bool_statement(
            ParserBaseParser::factory(this as *mut ParserBaseParser),
            true,
            &raw const statements,
        ))
        .base
        .base
    }
}

impl BuildInitializationBlock<*mut Expression, *mut Statement> for Parser {
    #[inline(always)]
    unsafe fn build_initialization_block(
        this: *mut Self,
        parsing_result: *mut DeclarationParsingResult<Parser, *mut Expression>,
    ) -> *mut Statement {
        Parser::build_initialization_block(this, parsing_result)
    }
}

impl Parser {
    pub unsafe fn declare_function(
        this: *mut Self,
        variable_name: *const AstRawString,
        function: *mut FunctionLiteral,
        mode: VariableMode,
        kind: VariableKind,
        beg_pos: i32,
        end_pos: i32,
        names: *mut ZoneList<*const AstRawString>,
    ) -> *mut Statement {
        let declaration = AstNodeFactory::new_function_declaration(
            ParserBaseParser::factory(this as *mut ParserBaseParser),
            function,
            beg_pos,
        ) as *mut Declaration;
        let mut was_added = false;
        Self::declare(
            this,
            declaration,
            variable_name,
            kind,
            mode,
            InitializationFlag::CreatedInitialized,
            ParserBaseParser::scope(this as *const ParserBaseParser),
            &raw mut was_added,
            beg_pos,
            NO_SOURCE_POSITION,
        );
        if (*ParseInfo::flags(Self::info(this))).coverage_enabled() {
            // Force the function to be allocated when collecting source coverage, so
            // that even dead functions get source coverage data.
            Variable::set_is_used(Declaration::var(declaration));
        }
        if !names.is_null() {
            ZoneList::<*const AstRawString>::add_2(
                names,
                variable_name,
                ParserBaseParser::zone(this as *const ParserBaseParser),
            );
        }
        if matches!(kind, VariableKind::SLOPPY_BLOCK_FUNCTION_VARIABLE) {
            let init: TokenValue = if ParserBaseParser::loop_nesting_depth(this as *const ParserBaseParser) > 0 {
                TokenValue::Assign
            } else {
                TokenValue::Init
            };
            let statement = AstNodeFactory::new_sloppy_block_function_statement(
                ParserBaseParser::factory(this as *mut ParserBaseParser),
                end_pos,
                Declaration::var(declaration),
                init,
            );
            DeclarationScope::declare_sloppy_block_function(
                ParserBaseParser::get_declaration_scope(this as *const ParserBaseParser),
                statement,
            );
            return statement as *mut Statement;
        }
        AstNodeFactory::empty_statement(ParserBaseParser::factory(this as *mut ParserBaseParser)) as *mut Statement
    }

    pub unsafe fn declare_class(
        this: *mut Self,
        variable_name: *const AstRawString,
        value: *mut Expression,
        names: *mut ZoneList<*const AstRawString>,
        class_token_pos: i32,
        end_pos: i32,
    ) -> *mut Statement {
        let proxy = Self::declare_bound_variable(this, variable_name, VariableMode::Let, class_token_pos);
        Variable::set_initializer_position(VariableProxy::var(proxy), end_pos);
        if !names.is_null() {
            ZoneList::<*const AstRawString>::add_2(
                names,
                variable_name,
                ParserBaseParser::zone(this as *const ParserBaseParser),
            );
        }
        let assignment = AstNodeFactory::new_assignment(
            ParserBaseParser::factory(this as *mut ParserBaseParser),
            TokenValue::Init,
            proxy as *mut Expression,
            value,
            class_token_pos,
        );
        &raw mut (*Self::ignore_completion(
            this,
            AstNodeFactory::new_expression_statement(
                ParserBaseParser::factory(this as *mut ParserBaseParser),
                assignment as *mut Expression,
                NO_SOURCE_POSITION,
            ) as *mut Statement,
        ))
        .base
        .base
    }

    pub unsafe fn declare_native(this: *mut Self, name: *const AstRawString, pos: i32) -> *mut Statement {
        // Make sure that the function containing the native declaration
        // isn't lazily compiled. The extension structures are only
        // accessible while parsing the first time not when reparsing
        // because of lazy compilation.
        DeclarationScope::force_eager_compilation_mut(ParserBaseParser::get_closure_scope(
            this as *const ParserBaseParser,
        ));
        // TODO(1240846): It's weird that native function declarations are
        // introduced dynamically when we meet their declarations, whereas
        // other functions are set up when entering the surrounding scope.
        let proxy = Self::declare_bound_variable(this, name, VariableMode::Var, pos);
        let lit = AstNodeFactory::new_native_function_literal(
            ParserBaseParser::factory(this as *mut ParserBaseParser),
            name,
            Self::extension(this),
            NO_SOURCE_POSITION,
        );
        AstNodeFactory::new_expression_statement(
            ParserBaseParser::factory(this as *mut ParserBaseParser),
            AstNodeFactory::new_assignment(
                ParserBaseParser::factory(this as *mut ParserBaseParser),
                TokenValue::Init,
                proxy as *mut Expression,
                lit as *mut Expression,
                NO_SOURCE_POSITION,
            ) as *mut Expression,
            pos,
        ) as *mut Statement
    }

    pub unsafe fn ignore_completion(this: *mut Self, statement: *mut Statement) -> *mut Block {
        let block = AstNodeFactory::new_block(ParserBaseParser::factory(this as *mut ParserBaseParser), 1, true);
        ZoneList::<*mut Statement>::add_2(
            Block::statements(block),
            statement,
            ParserBaseParser::zone(this as *const ParserBaseParser),
        );
        block
    }

    pub unsafe fn rewrite_switch_statement(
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
            AstNodeFactory::new_block(ParserBaseParser::factory(this as *mut ParserBaseParser), 2, false);
        let tag = SwitchStatement::tag(switch_statement);
        let tag_variable = Self::new_temporary(
            this,
            AstValueFactory::dot_switch_tag_string(ParserBaseParser::ast_value_factory(
                this as *const ParserBaseParser,
            )),
        );
        let tag_assign = AstNodeFactory::new_assignment(
            ParserBaseParser::factory(this as *mut ParserBaseParser),
            TokenValue::Assign,
            AstNodeFactory::new_variable_proxy(
                ParserBaseParser::factory(this as *mut ParserBaseParser),
                tag_variable,
                NO_SOURCE_POSITION,
            ) as *mut Expression,
            tag,
            (*tag).base.position(),
        );
        // Wrap with ignore_completion so the tag isn't returned as the completion
        // value, in case the switch statements don't have a value.
        let tag_statement = &raw mut (*Self::ignore_completion(
            this,
            AstNodeFactory::new_expression_statement(
                ParserBaseParser::factory(this as *mut ParserBaseParser),
                tag_assign as *mut Expression,
                NO_SOURCE_POSITION,
            ) as *mut Statement,
        ))
        .base
        .base;
        ZoneList::<*mut Statement>::add_2(
            Block::statements(switch_block),
            tag_statement,
            ParserBaseParser::zone(this as *const ParserBaseParser),
        );
        SwitchStatement::set_tag(
            switch_statement,
            AstNodeFactory::new_variable_proxy(
                ParserBaseParser::factory(this as *mut ParserBaseParser),
                tag_variable,
                NO_SOURCE_POSITION,
            ) as *mut Expression,
        );
        let cases_block = AstNodeFactory::new_block(ParserBaseParser::factory(this as *mut ParserBaseParser), 1, false);
        ZoneList::<*mut Statement>::add_2(
            Block::statements(cases_block),
            &raw mut (*switch_statement).base.base,
            ParserBaseParser::zone(this as *const ParserBaseParser),
        );
        Block::set_scope(cases_block, scope);
        ZoneList::<*mut Statement>::add_2(
            Block::statements(switch_block),
            &raw mut (*cases_block).base.base,
            ParserBaseParser::zone(this as *const ParserBaseParser),
        );
        &raw mut (*switch_block).base.base
    }

    pub unsafe fn initialize_variables(
        this: *mut Self,
        statements: *mut ScopedList<*mut Statement>,
        kind: VariableKind,
        declaration: *const DeclarationParsingResultDeclaration<Self, *mut Expression>,
    ) {
        if ParserBaseParser::has_error(this as *const ParserBaseParser) {
            return;
        }
        let mut pos = (*declaration).value_beg_pos;
        if pos == NO_SOURCE_POSITION {
            pos = (*(*declaration).initializer).base.position();
        }
        let assignment = AstNodeFactory::new_assignment(
            ParserBaseParser::factory(this as *mut ParserBaseParser),
            TokenValue::Init,
            (*declaration).pattern,
            (*declaration).initializer,
            pos,
        );
        <ScopedList<*mut Statement>>::add(
            statements,
            AstNodeFactory::new_expression_statement(
                ParserBaseParser::factory(this as *mut ParserBaseParser),
                assignment as *mut Expression,
                pos,
            ) as *mut Statement,
        );
    }

    pub unsafe fn rewrite_catch_pattern(
        this: *mut Self,
        catch_info: *mut CatchInfo<Self, *mut Expression>,
    ) -> *mut Block {
        let decl = DeclarationParsingResultDeclaration::<Self, *mut Expression>::new(
            (*catch_info).pattern,
            AstNodeFactory::new_variable_proxy(
                ParserBaseParser::factory(this as *mut ParserBaseParser),
                (*catch_info).variable,
                NO_SOURCE_POSITION,
            ) as *mut Expression,
        );
        rt::scoped!(
            ScopedList<*mut Statement>,
            init_statements =
                <ScopedList<*mut Statement>>::new(ParserBaseParser::pointer_buffer(this as *mut ParserBaseParser))
        );
        Self::initialize_variables(this, &raw mut init_statements, VariableKind::NORMAL_VARIABLE, &raw const decl);
        AstNodeFactory::new_block_bool_statement(
            ParserBaseParser::factory(this as *mut ParserBaseParser),
            true,
            &raw const init_statements,
        )
    }

    pub unsafe fn report_var_redeclaration_in(this: *mut Self, name: *const AstRawString, scope: *mut Scope) {
        let range = Scope::declarations(scope);
        let mut begin = <ThreadedListBase<Declaration>>::begin(range);
        let end = <ThreadedListBase<Declaration>>::end(range);
        while !begin.eq(end) {
            let decl = *<ThreadedListBaseIterator<Declaration>>::deref(&raw mut begin);
            if Variable::raw_name(Declaration::var(decl)) == name {
                let position = (*decl).base.position();
                let location: ScannerLocation = if position == NO_SOURCE_POSITION {
                    ScannerLocation::invalid()
                } else {
                    ScannerLocation::with_b(position, position.wrapping_add(AstRawString::length(name)))
                };
                ParserBaseParser::report_message_at::<AstRawString>(
                    this as *mut ParserBaseParser,
                    location,
                    MessageTemplate::VarRedeclaration,
                    name,
                );
                return;
            }
            <ThreadedListBaseIterator<Declaration>>::inc(&raw mut begin);
        }
        unreachable!()
    }

    pub unsafe fn rewrite_try_statement(
        this: *mut Self,
        mut try_block: *mut Block,
        mut catch_block: *mut Block,
        catch_range: *const SourceRange,
        finally_block: *mut Block,
        finally_range: *const SourceRange,
        catch_info: *const CatchInfo<Self, *mut Expression>,
        pos: i32,
    ) -> *mut Statement {
        // Simplify the AST nodes by converting:
        //   'try B0 catch B1 finally B2'
        // to:
        //   'try { try B0 catch B1 } finally B2'

        if !catch_block.is_null() && !finally_block.is_null() {
            // If we have both, create an inner try/catch.
            let statement = AstNodeFactory::new_try_catch_statement(
                ParserBaseParser::factory(this as *mut ParserBaseParser),
                try_block,
                (*catch_info).scope,
                catch_block,
                NO_SOURCE_POSITION,
            );
            Self::record_try_catch_statement_source_range(this, statement, catch_range);
            try_block = AstNodeFactory::new_block(ParserBaseParser::factory(this as *mut ParserBaseParser), 1, false);
            ZoneList::<*mut Statement>::add_2(
                Block::statements(try_block),
                &raw mut (*statement).base.base,
                ParserBaseParser::zone(this as *const ParserBaseParser),
            );
            catch_block = std::ptr::null_mut::<Block>(); // Clear to indicate it's been handled.
        }
        if !catch_block.is_null() {
            let stmt = AstNodeFactory::new_try_catch_statement(
                ParserBaseParser::factory(this as *mut ParserBaseParser),
                try_block,
                (*catch_info).scope,
                catch_block,
                pos,
            );
            Self::record_try_catch_statement_source_range(this, stmt, catch_range);
            &raw mut (*stmt).base.base
        } else {
            let stmt = AstNodeFactory::new_try_finally_statement(
                ParserBaseParser::factory(this as *mut ParserBaseParser),
                try_block,
                finally_block,
                pos,
            );
            Self::record_try_finally_statement_source_range(this, stmt, finally_range);
            &raw mut (*stmt).base.base
        }
    }

    pub unsafe fn parse_generator_function_body(
        this: *mut Self,
        pos: i32,
        kind: FunctionKind,
        body: *mut ScopedList<*mut Statement>,
    ) {
        // For ES6 Generators, we just prepend the initial yield.
        let initial_yield = Self::build_initial_yield(this, pos, kind);
        <ScopedList<*mut Statement>>::add(
            body,
            AstNodeFactory::new_expression_statement(
                ParserBaseParser::factory(this as *mut ParserBaseParser),
                initial_yield,
                NO_SOURCE_POSITION,
            ) as *mut Statement,
        );
        ParserBaseParser::parse_statement_list(this as *mut ParserBaseParser, body, TokenValue::RightBrace);
    }

    pub unsafe fn parse_async_generator_function_body(
        this: *mut Self,
        pos: i32,
        kind: FunctionKind,
        body: *mut ScopedList<*mut Statement>,
    ) {
        let initial_yield = Self::build_initial_yield(this, pos, kind);
        <ScopedList<*mut Statement>>::add(
            body,
            AstNodeFactory::new_expression_statement(
                ParserBaseParser::factory(this as *mut ParserBaseParser),
                initial_yield,
                NO_SOURCE_POSITION,
            ) as *mut Statement,
        );
        ParserBaseParser::parse_statement_list(this as *mut ParserBaseParser, body, TokenValue::RightBrace);
    }

    pub unsafe fn declare_function_name_var(
        this: *mut Self,
        function_name: *const AstRawString,
        function_syntax_kind: FunctionSyntaxKind,
        function_scope: *mut DeclarationScope,
    ) {
        if matches!(function_syntax_kind, FunctionSyntaxKind::NamedExpression)
            && Scope::lookup_local(function_scope as *mut Scope, function_name).is_null()
        {
            DeclarationScope::declare_function_var(function_scope, function_name, std::ptr::null_mut::<Scope>());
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
    pub unsafe fn rewrite_for_var_in_legacy(
        this: *mut Self,
        for_info: *const ForInfo<Self, *mut Expression>,
    ) -> *mut Block {
        let decl = VectorDeclarationParsingResultDeclaration::index_const(
            &raw const (*for_info).parsing_result.declarations,
            0,
        );
        if !is_lexical_variable_mode((*for_info).parsing_result.descriptor.mode)
            && !(*decl).initializer.is_null()
            && (*(*decl).pattern).base.is_variable_proxy()
        {
            let p = &raw mut (*this).use_counts[23];
            *p = (*p).wrapping_add(1);
            let name = VariableProxy::raw_name(AstNode::as_variable_proxy((*decl).pattern as *mut AstNode));
            let single_var = ParserBaseParser::new_unresolved(this as *mut ParserBaseParser, name);
            VariableProxy::set_is_assigned(single_var);
            let init_block =
                AstNodeFactory::new_block(ParserBaseParser::factory(this as *mut ParserBaseParser), 2, true);
            ZoneList::<*mut Statement>::add_2(
                Block::statements(init_block),
                AstNodeFactory::new_expression_statement(
                    ParserBaseParser::factory(this as *mut ParserBaseParser),
                    AstNodeFactory::new_assignment(
                        ParserBaseParser::factory(this as *mut ParserBaseParser),
                        TokenValue::Assign,
                        single_var as *mut Expression,
                        (*decl).initializer,
                        (*decl).value_beg_pos,
                    ) as *mut Expression,
                    NO_SOURCE_POSITION,
                ) as *mut Statement,
                ParserBaseParser::zone(this as *const ParserBaseParser),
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
    pub unsafe fn desugar_binding_in_for_each_statement(
        this: *mut Self,
        for_info: *mut ForInfo<Self, *mut Expression>,
        body_block: *mut *mut Block,
        each_variable: *mut *mut Expression,
    ) {
        let decl =
            VectorDeclarationParsingResultDeclaration::index(&raw mut (*for_info).parsing_result.declarations, 0);
        let temp = Self::new_temporary(
            this,
            AstValueFactory::dot_for_string(ParserBaseParser::ast_value_factory(this as *const ParserBaseParser)),
        );
        rt::scoped!(
            ScopedList<*mut Statement>,
            each_initialization_statements =
                <ScopedList<*mut Statement>>::new(ParserBaseParser::pointer_buffer(this as *mut ParserBaseParser))
        );
        (*decl).initializer = AstNodeFactory::new_variable_proxy(
            ParserBaseParser::factory(this as *mut ParserBaseParser),
            temp,
            (*for_info).position,
        ) as *mut Expression;
        Self::initialize_variables(this, &raw mut each_initialization_statements, VariableKind::NORMAL_VARIABLE, decl);
        *body_block = AstNodeFactory::new_block(ParserBaseParser::factory(this as *mut ParserBaseParser), 3, false);
        ZoneList::<*mut Statement>::add_2(
            Block::statements(*body_block),
            &raw mut (*AstNodeFactory::new_block_bool_statement(
                ParserBaseParser::factory(this as *mut ParserBaseParser),
                true,
                &raw const each_initialization_statements,
            ))
            .base
            .base,
            ParserBaseParser::zone(this as *const ParserBaseParser),
        );
        *each_variable = AstNodeFactory::new_variable_proxy(
            ParserBaseParser::factory(this as *mut ParserBaseParser),
            temp,
            (*for_info).position,
        ) as *mut Expression;
    }

    /// Create a TDZ for any lexically-bound names in for in/of statements.
    pub unsafe fn create_for_each_statement_tdz(
        this: *mut Self,
        mut init_block: *mut Block,
        for_info: *const ForInfo<Self, *mut Expression>,
    ) -> *mut Block {
        if is_lexical_variable_mode((*for_info).parsing_result.descriptor.mode) {
            init_block = AstNodeFactory::new_block(ParserBaseParser::factory(this as *mut ParserBaseParser), 1, false);
            for bound_name in rt::values(
                ZoneList::<*const AstRawString>::begin_const(&raw const (*for_info).bound_names),
                ZoneList::<*const AstRawString>::end_const(&raw const (*for_info).bound_names),
            ) {
                // TODO(adamk): This needs to be some sort of special
                // INTERNAL variable that's invisible to the debugger
                // but visible to everything else.
                let tdz_proxy = Self::declare_bound_variable(this, bound_name, VariableMode::Let, NO_SOURCE_POSITION);
                Variable::set_initializer_position(
                    VariableProxy::var(tdz_proxy),
                    ParserBaseParser::position(this as *const ParserBaseParser),
                );
            }
        }
        init_block
    }

    pub unsafe fn desugar_let_bindings_in_for_statement(
        this: *mut Self,
        loop_: *mut ForStatement,
        init: *mut Statement,
        cond: *mut Expression,
        next: *mut Statement,
        body: *mut Statement,
        inner_scope: *mut Scope,
        for_info: *const ForInfo<Self, *mut Expression>,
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
        // blocks whose ignore_completion_value flag is set.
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

        rt::scoped!(
            ScopedList<*mut Variable>,
            temps = <ScopedList<*mut Variable>>::new(ParserBaseParser::pointer_buffer(this as *mut ParserBaseParser))
        );
        let outer_block = AstNodeFactory::new_block(
            ParserBaseParser::factory(this as *mut ParserBaseParser),
            ZoneList::<*const AstRawString>::length(&raw const (*for_info).bound_names).wrapping_add(4),
            false,
        );
        // Add statement: let x = i.
        ZoneList::<*mut Statement>::add_2(
            Block::statements(outer_block),
            init,
            ParserBaseParser::zone(this as *const ParserBaseParser),
        );
        let temp_name =
            AstValueFactory::dot_for_string(ParserBaseParser::ast_value_factory(this as *const ParserBaseParser));
        // For each let variable x:
        //   make statement: temp_x = x.
        for bound_name in rt::values(
            ZoneList::<*const AstRawString>::begin_const(&raw const (*for_info).bound_names),
            ZoneList::<*const AstRawString>::end_const(&raw const (*for_info).bound_names),
        ) {
            let proxy = ParserBaseParser::new_unresolved(this as *mut ParserBaseParser, bound_name);
            let temp = Self::new_temporary(this, temp_name);
            let temp_proxy = AstNodeFactory::new_variable_proxy(
                ParserBaseParser::factory(this as *mut ParserBaseParser),
                temp,
                NO_SOURCE_POSITION,
            );
            let assignment = AstNodeFactory::new_assignment(
                ParserBaseParser::factory(this as *mut ParserBaseParser),
                TokenValue::Assign,
                temp_proxy as *mut Expression,
                proxy as *mut Expression,
                NO_SOURCE_POSITION,
            );
            let assignment_statement = AstNodeFactory::new_expression_statement(
                ParserBaseParser::factory(this as *mut ParserBaseParser),
                assignment as *mut Expression,
                NO_SOURCE_POSITION,
            ) as *mut Statement;
            ZoneList::<*mut Statement>::add_2(
                Block::statements(outer_block),
                assignment_statement,
                ParserBaseParser::zone(this as *const ParserBaseParser),
            );
            <ScopedList<*mut Variable>>::add(&raw mut temps, temp);
        }
        let mut first: *mut Variable = std::ptr::null_mut::<Variable>();
        // Make statement: first = 1.
        if !next.is_null() {
            first = Self::new_temporary(this, temp_name);
            let first_proxy = AstNodeFactory::new_variable_proxy(
                ParserBaseParser::factory(this as *mut ParserBaseParser),
                first,
                NO_SOURCE_POSITION,
            );
            let const1 = AstNodeFactory::new_smi_literal(
                ParserBaseParser::factory(this as *mut ParserBaseParser),
                1,
                NO_SOURCE_POSITION,
            ) as *mut Expression;
            let assignment = AstNodeFactory::new_assignment(
                ParserBaseParser::factory(this as *mut ParserBaseParser),
                TokenValue::Assign,
                first_proxy as *mut Expression,
                const1,
                NO_SOURCE_POSITION,
            );
            let assignment_statement = AstNodeFactory::new_expression_statement(
                ParserBaseParser::factory(this as *mut ParserBaseParser),
                assignment as *mut Expression,
                NO_SOURCE_POSITION,
            ) as *mut Statement;
            ZoneList::<*mut Statement>::add_2(
                Block::statements(outer_block),
                assignment_statement,
                ParserBaseParser::zone(this as *const ParserBaseParser),
            );
        }
        // make statement: undefined;
        ZoneList::<*mut Statement>::add_2(
            Block::statements(outer_block),
            AstNodeFactory::new_expression_statement(
                ParserBaseParser::factory(this as *mut ParserBaseParser),
                AstNodeFactory::new_undefined_literal(
                    ParserBaseParser::factory(this as *mut ParserBaseParser),
                    NO_SOURCE_POSITION,
                ) as *mut Expression,
                NO_SOURCE_POSITION,
            ) as *mut Statement,
            ParserBaseParser::zone(this as *const ParserBaseParser),
        );
        // Make statement: outer: for (;;)
        // Note that we don't actually create the label, or set this loop up as an
        // explicit break target, instead handing it directly to those nodes that
        // need to know about it. This should be safe because we don't run any code
        // in this function that looks up break targets.
        let outer_loop = AstNodeFactory::new_for_statement(
            ParserBaseParser::factory(this as *mut ParserBaseParser),
            NO_SOURCE_POSITION,
        );
        ZoneList::<*mut Statement>::add_2(
            Block::statements(outer_block),
            &raw mut (*outer_loop).base.base.base,
            ParserBaseParser::zone(this as *const ParserBaseParser),
        );
        Block::set_scope(outer_block, ParserBaseParser::scope(this as *const ParserBaseParser));
        let inner_block = AstNodeFactory::new_block(ParserBaseParser::factory(this as *mut ParserBaseParser), 3, false);
        {
            let _block_state = rt::scoped(ParserBaseBlockState::<Self>::new(&raw mut (*this).base.scope, inner_scope));
            let ignore_completion_block = AstNodeFactory::new_block(
                ParserBaseParser::factory(this as *mut ParserBaseParser),
                ZoneList::<*const AstRawString>::length(&raw const (*for_info).bound_names).wrapping_add(3),
                true,
            );
            rt::scoped!(
                ScopedList<*mut Variable>,
                inner_vars =
                    <ScopedList<*mut Variable>>::new(ParserBaseParser::pointer_buffer(this as *mut ParserBaseParser))
            );
            // For each let variable x:
            //    make statement: let x = temp_x.
            let mut i: i32 = 0;
            while i < ZoneList::<*const AstRawString>::length(&raw const (*for_info).bound_names) {
                let proxy = Self::declare_bound_variable(
                    this,
                    *ZoneList::<*const AstRawString>::index(&raw const (*for_info).bound_names, i),
                    VariableMode::Let,
                    NO_SOURCE_POSITION,
                );
                <ScopedList<*mut Variable>>::add(&raw mut inner_vars, VariableProxy::var(proxy));
                let temp_proxy = AstNodeFactory::new_variable_proxy(
                    ParserBaseParser::factory(this as *mut ParserBaseParser),
                    *<ScopedList<*mut Variable>>::at_mut(&raw mut temps, i),
                    NO_SOURCE_POSITION,
                );
                let assignment = AstNodeFactory::new_assignment(
                    ParserBaseParser::factory(this as *mut ParserBaseParser),
                    TokenValue::Init,
                    proxy as *mut Expression,
                    temp_proxy as *mut Expression,
                    NO_SOURCE_POSITION,
                );
                let assignment_statement = AstNodeFactory::new_expression_statement(
                    ParserBaseParser::factory(this as *mut ParserBaseParser),
                    assignment as *mut Expression,
                    NO_SOURCE_POSITION,
                ) as *mut Statement;
                let declaration_pos = (*for_info).parsing_result.descriptor.declaration_pos;
                Variable::set_initializer_position(VariableProxy::var(proxy), declaration_pos);
                ZoneList::<*mut Statement>::add_2(
                    Block::statements(ignore_completion_block),
                    assignment_statement,
                    ParserBaseParser::zone(this as *const ParserBaseParser),
                );
                i += 1;
            }
            // Make statement: if (first == 1) { first = 0; } else { next; }
            if !next.is_null() {
                // Make compare expression: first == 1.
                let const1 = AstNodeFactory::new_smi_literal(
                    ParserBaseParser::factory(this as *mut ParserBaseParser),
                    1,
                    NO_SOURCE_POSITION,
                ) as *mut Expression;
                let first_proxy = AstNodeFactory::new_variable_proxy(
                    ParserBaseParser::factory(this as *mut ParserBaseParser),
                    first,
                    NO_SOURCE_POSITION,
                );
                let compare = AstNodeFactory::new_compare_operation(
                    ParserBaseParser::factory(this as *mut ParserBaseParser),
                    TokenValue::Eq,
                    first_proxy as *mut Expression,
                    const1,
                    NO_SOURCE_POSITION,
                ) as *mut Expression;
                // Make statement: first = 0.
                let first_proxy = AstNodeFactory::new_variable_proxy(
                    ParserBaseParser::factory(this as *mut ParserBaseParser),
                    first,
                    NO_SOURCE_POSITION,
                );
                let const0 = AstNodeFactory::new_smi_literal(
                    ParserBaseParser::factory(this as *mut ParserBaseParser),
                    0,
                    NO_SOURCE_POSITION,
                ) as *mut Expression;
                let assignment = AstNodeFactory::new_assignment(
                    ParserBaseParser::factory(this as *mut ParserBaseParser),
                    TokenValue::Assign,
                    first_proxy as *mut Expression,
                    const0,
                    NO_SOURCE_POSITION,
                );
                let clear_first = AstNodeFactory::new_expression_statement(
                    ParserBaseParser::factory(this as *mut ParserBaseParser),
                    assignment as *mut Expression,
                    NO_SOURCE_POSITION,
                ) as *mut Statement;
                let clear_first_or_next = AstNodeFactory::new_if_statement(
                    ParserBaseParser::factory(this as *mut ParserBaseParser),
                    compare,
                    clear_first,
                    next,
                    NO_SOURCE_POSITION,
                ) as *mut Statement;
                ZoneList::<*mut Statement>::add_2(
                    Block::statements(ignore_completion_block),
                    clear_first_or_next,
                    ParserBaseParser::zone(this as *const ParserBaseParser),
                );
            }
            let flag = Self::new_temporary(this, temp_name);
            // Make statement: flag = 1.
            let flag_proxy = AstNodeFactory::new_variable_proxy(
                ParserBaseParser::factory(this as *mut ParserBaseParser),
                flag,
                NO_SOURCE_POSITION,
            );
            let const1 = AstNodeFactory::new_smi_literal(
                ParserBaseParser::factory(this as *mut ParserBaseParser),
                1,
                NO_SOURCE_POSITION,
            ) as *mut Expression;
            let assignment = AstNodeFactory::new_assignment(
                ParserBaseParser::factory(this as *mut ParserBaseParser),
                TokenValue::Assign,
                flag_proxy as *mut Expression,
                const1,
                NO_SOURCE_POSITION,
            );
            let assignment_statement = AstNodeFactory::new_expression_statement(
                ParserBaseParser::factory(this as *mut ParserBaseParser),
                assignment as *mut Expression,
                NO_SOURCE_POSITION,
            ) as *mut Statement;
            ZoneList::<*mut Statement>::add_2(
                Block::statements(ignore_completion_block),
                assignment_statement,
                ParserBaseParser::zone(this as *const ParserBaseParser),
            );
            // Make statement: if (!cond) break.
            if !cond.is_null() {
                let stop = &raw mut (*AstNodeFactory::new_break_statement(
                    ParserBaseParser::factory(this as *mut ParserBaseParser),
                    &raw mut (*outer_loop).base.base,
                    NO_SOURCE_POSITION,
                ))
                .base
                .base;
                let noop = AstNodeFactory::empty_statement(ParserBaseParser::factory(this as *mut ParserBaseParser))
                    as *mut Statement;
                ZoneList::<*mut Statement>::add_2(
                    Block::statements(ignore_completion_block),
                    AstNodeFactory::new_if_statement(
                        ParserBaseParser::factory(this as *mut ParserBaseParser),
                        cond,
                        noop,
                        stop,
                        (*cond).base.position(),
                    ) as *mut Statement,
                    ParserBaseParser::zone(this as *const ParserBaseParser),
                );
            }
            ZoneList::<*mut Statement>::add_2(
                Block::statements(inner_block),
                &raw mut (*ignore_completion_block).base.base,
                ParserBaseParser::zone(this as *const ParserBaseParser),
            );
            // Make cond expression for main loop: flag == 1.
            let const1 = AstNodeFactory::new_smi_literal(
                ParserBaseParser::factory(this as *mut ParserBaseParser),
                1,
                NO_SOURCE_POSITION,
            ) as *mut Expression;
            let flag_proxy = AstNodeFactory::new_variable_proxy(
                ParserBaseParser::factory(this as *mut ParserBaseParser),
                flag,
                NO_SOURCE_POSITION,
            );
            let flag_cond = AstNodeFactory::new_compare_operation(
                ParserBaseParser::factory(this as *mut ParserBaseParser),
                TokenValue::Eq,
                flag_proxy as *mut Expression,
                const1,
                NO_SOURCE_POSITION,
            ) as *mut Expression;
            // Create chain of expressions "flag = 0, temp_x = x, ..."
            // Make expression: flag = 0.
            let flag_proxy = AstNodeFactory::new_variable_proxy(
                ParserBaseParser::factory(this as *mut ParserBaseParser),
                flag,
                NO_SOURCE_POSITION,
            );
            let const0 = AstNodeFactory::new_smi_literal(
                ParserBaseParser::factory(this as *mut ParserBaseParser),
                0,
                NO_SOURCE_POSITION,
            ) as *mut Expression;
            let mut compound_next = AstNodeFactory::new_assignment(
                ParserBaseParser::factory(this as *mut ParserBaseParser),
                TokenValue::Assign,
                flag_proxy as *mut Expression,
                const0,
                NO_SOURCE_POSITION,
            ) as *mut Expression;
            // Make the comma-separated list of temp_x = x assignments.
            let inner_var_proxy_pos =
                (*Scanner::location(ParserBaseParser::scanner(this as *const ParserBaseParser))).beg_pos;
            let mut i: i32 = 0;
            while i < ZoneList::<*const AstRawString>::length(&raw const (*for_info).bound_names) {
                let temp_proxy = AstNodeFactory::new_variable_proxy(
                    ParserBaseParser::factory(this as *mut ParserBaseParser),
                    *<ScopedList<*mut Variable>>::at_mut(&raw mut temps, i),
                    NO_SOURCE_POSITION,
                );
                let proxy = AstNodeFactory::new_variable_proxy(
                    ParserBaseParser::factory(this as *mut ParserBaseParser),
                    *<ScopedList<*mut Variable>>::at_mut(&raw mut inner_vars, i),
                    inner_var_proxy_pos,
                );
                let assignment = AstNodeFactory::new_assignment(
                    ParserBaseParser::factory(this as *mut ParserBaseParser),
                    TokenValue::Assign,
                    temp_proxy as *mut Expression,
                    proxy as *mut Expression,
                    NO_SOURCE_POSITION,
                );
                compound_next = AstNodeFactory::new_binary_operation(
                    ParserBaseParser::factory(this as *mut ParserBaseParser),
                    TokenValue::Comma,
                    compound_next,
                    assignment as *mut Expression,
                    NO_SOURCE_POSITION,
                ) as *mut Expression;
                i += 1;
            }
            let compound_next_statement = AstNodeFactory::new_expression_statement(
                ParserBaseParser::factory(this as *mut ParserBaseParser),
                compound_next,
                NO_SOURCE_POSITION,
            ) as *mut Statement;
            // Make statement: labels: for (; flag == 1; flag = 0, temp_x = x)
            // Note that we reuse the original loop node, which retains its labels
            // and ensures that any break or continue statements in body point to
            // the right place.
            ForStatement::initialize(
                loop_,
                std::ptr::null_mut::<Statement>(),
                flag_cond,
                compound_next_statement,
                body,
            );
            ZoneList::<*mut Statement>::add_2(
                Block::statements(inner_block),
                &raw mut (*loop_).base.base.base,
                ParserBaseParser::zone(this as *const ParserBaseParser),
            );
            // Make statement: {{if (flag == 1) break;}}
            // Make compare expression: flag == 1.
            let const1 = AstNodeFactory::new_smi_literal(
                ParserBaseParser::factory(this as *mut ParserBaseParser),
                1,
                NO_SOURCE_POSITION,
            ) as *mut Expression;
            let flag_proxy = AstNodeFactory::new_variable_proxy(
                ParserBaseParser::factory(this as *mut ParserBaseParser),
                flag,
                NO_SOURCE_POSITION,
            );
            let compare = AstNodeFactory::new_compare_operation(
                ParserBaseParser::factory(this as *mut ParserBaseParser),
                TokenValue::Eq,
                flag_proxy as *mut Expression,
                const1,
                NO_SOURCE_POSITION,
            ) as *mut Expression;
            let stop = &raw mut (*AstNodeFactory::new_break_statement(
                ParserBaseParser::factory(this as *mut ParserBaseParser),
                &raw mut (*outer_loop).base.base,
                NO_SOURCE_POSITION,
            ))
            .base
            .base;
            let empty = AstNodeFactory::empty_statement(ParserBaseParser::factory(this as *mut ParserBaseParser))
                as *mut Statement;
            let if_flag_break = AstNodeFactory::new_if_statement(
                ParserBaseParser::factory(this as *mut ParserBaseParser),
                compare,
                stop,
                empty,
                NO_SOURCE_POSITION,
            ) as *mut Statement;
            ZoneList::<*mut Statement>::add_2(
                Block::statements(inner_block),
                &raw mut (*Self::ignore_completion(this, if_flag_break)).base.base,
                ParserBaseParser::zone(this as *const ParserBaseParser),
            );
            Block::set_scope(inner_block, inner_scope);
        }
        ForStatement::initialize(
            outer_loop,
            std::ptr::null_mut::<Statement>(),
            std::ptr::null_mut::<Expression>(),
            std::ptr::null_mut::<Statement>(),
            &raw mut (*inner_block).base.base,
        );
        &raw mut (*outer_block).base.base
    }
}

pub trait ValidateDuplicate<T>: Sized {
    unsafe fn validate_duplicate(this: *const Self, preparser: *mut T);
}

impl ParserFormalParameters {
    pub unsafe fn validate_duplicate(this: *const Self, parser: *mut Parser) {
        if Self::has_duplicate(this) {
            ParserBaseParser::report_message_at_parser(
                parser as *mut ParserBaseParser,
                (*this).duplicate_loc,
                MessageTemplate::ParamDupe,
            );
        }
    }
}

impl ValidateDuplicate<Parser> for ParserFormalParameters {
    #[inline(always)]
    unsafe fn validate_duplicate(this: *const Self, parser: *mut Parser) {
        ParserFormalParameters::validate_duplicate(this, parser)
    }
}

pub trait ValidateStrictMode<T>: Sized {
    unsafe fn validate_strict_mode(this: *const Self, parser: *mut T);
}

impl ParserFormalParameters {
    pub unsafe fn validate_strict_mode(this: *const Self, parser: *mut Parser) {
        if (*this).strict_error_loc.is_valid() {
            ParserBaseParser::report_message_at_parser(
                parser as *mut ParserBaseParser,
                (*this).strict_error_loc,
                (*this).strict_error_message,
            );
        }
    }
}

impl ValidateStrictMode<Parser> for ParserFormalParameters {
    #[inline(always)]
    unsafe fn validate_strict_mode(this: *const Self, parser: *mut Parser) {
        ParserFormalParameters::validate_strict_mode(this, parser)
    }
}

impl Parser {
    pub unsafe fn add_arrow_function_formal_parameters(
        this: *mut Self,
        parameters: *mut ParserFormalParameters,
        mut expr: *mut Expression,
        end_pos: i32,
    ) {
        // ArrowFunctionFormals ::
        //    Nary(Token::Comma, VariableProxy*, Tail)
        //    Binary(Token::Comma, NonTailArrowFunctionFormals, Tail)
        //    Tail
        // NonTailArrowFunctionFormals ::
        //    Binary(Token::Comma, NonTailArrowFunctionFormals, VariableProxy)
        //    VariableProxy
        // Tail ::
        //    VariableProxy
        //    Spread(VariableProxy)
        //
        // We need to visit the parameters in left-to-right order
        //

        // For the Nary case, we simply visit the parameters in a loop.
        if (*expr).base.is_nary_operation() {
            let nary = AstNode::as_nary_operation(expr as *mut AstNode);
            // The classifier has already run, so we know that the expression is a valid
            // arrow function formals production.
            // Each op position is the end position of the *previous* expr, with the
            // second (i.e. first "subsequent") op position being the end position of
            // the first child expression.
            let mut next = NaryOperation::first(nary);
            let mut i: usize = 0;
            while i < NaryOperation::subsequent_length(nary) {
                Self::add_arrow_function_formal_parameters(
                    this,
                    parameters,
                    next,
                    NaryOperation::subsequent_op_position(nary, i),
                );
                next = NaryOperation::subsequent(nary, i);
                i += 1;
            }
            Self::add_arrow_function_formal_parameters(this, parameters, next, end_pos);
            return;
        }
        // For the binary case, we recurse on the left-hand side of binary comma
        // expressions.
        if (*expr).base.is_binary_operation() {
            let binop = AstNode::as_binary_operation(expr as *mut AstNode);
            // The classifier has already run, so we know that the expression is a valid
            // arrow function formals production.
            let left = BinaryOperation::left(binop);
            let right = BinaryOperation::right(binop);
            let comma_pos = (*binop).base.base.position();
            Self::add_arrow_function_formal_parameters(this, parameters, left, comma_pos);
            // LHS of comma expression should be unparenthesized.
            expr = right;
        }
        // Only the right-most expression may be a rest parameter.
        let is_rest = (*expr).base.is_spread();
        if is_rest {
            expr = Spread::expression(AstNode::as_spread(expr as *mut AstNode));
            (*parameters).base.has_rest = true;
        }
        let mut initializer: *mut Expression = std::ptr::null_mut::<Expression>();
        if (*expr).base.is_assignment() {
            let assignment = AstNode::as_assignment(expr as *mut AstNode);
            initializer = Assignment::value(assignment);
            expr = Assignment::target(assignment);
        }
        Self::add_formal_parameter(this, parameters, expr, initializer, end_pos, is_rest);
    }

    pub unsafe fn declare_arrow_function_formal_parameters(
        this: *mut Self,
        parameters: *mut ParserFormalParameters,
        expr: *mut Expression,
        params_loc: *const ScannerLocation,
    ) {
        if (*expr).base.is_empty_parentheses() || ParserBaseParser::has_error(this as *const ParserBaseParser) {
            return;
        }
        Self::add_arrow_function_formal_parameters(this, parameters, expr, (*params_loc).end_pos);
        // receiver
        if (*parameters).base.arity.wrapping_add(1) > Code::MAX_ARGUMENTS {
            ParserBaseParser::report_message_at_parser(
                this as *mut ParserBaseParser,
                *params_loc,
                MessageTemplate::MalformedArrowFunParamList,
            );
            return;
        }
        Self::declare_formal_parameters(this, parameters);
    }

    pub unsafe fn reindex_arrow_function_formal_parameters(
        this: *mut Self,
        parameters: *mut ParserFormalParameters,
        scope: *const AllowReindexScope,
    ) {
        // Make space for the arrow function above the formal parameters.
        rt::object!(reindexer = AstFunctionLiteralIdReindexer::construct((*this).base.stack_limit, 1));
        let mut begin = ThreadedListBaseParserFormalParametersParameter::begin(&raw mut (*parameters).params);
        let end = ThreadedListBaseParserFormalParametersParameter::end(&raw mut (*parameters).params);
        while !begin.eq(end) {
            let p = *<ThreadedListBaseIterator<ParserFormalParametersParameter>>::deref(&raw mut begin);
            if !(*p).pattern.is_null() {
                AstFunctionLiteralIdReindexer::reindex(reindexer, (*p).pattern, scope);
            }
            if !ParserFormalParametersParameter::initializer(p).is_null() {
                AstFunctionLiteralIdReindexer::reindex(
                    reindexer,
                    ParserFormalParametersParameter::initializer(p),
                    scope,
                );
            }
            if AstTraversalVisitor::<AstFunctionLiteralIdReindexer>::has_stack_overflow(
                reindexer as *const AstTraversalVisitor<AstFunctionLiteralIdReindexer>,
            ) {
                AstTraversalVisitor::<AstFunctionLiteralIdReindexer>::clear_stack_overflow(
                    reindexer as *mut AstTraversalVisitor<AstFunctionLiteralIdReindexer>,
                );
                ParserBaseParser::set_stack_overflow(this as *mut ParserBaseParser);
                return;
            }
            <ThreadedListBaseIterator<ParserFormalParametersParameter>>::inc(&raw mut begin);
        }
    }

    pub unsafe fn reindex_computed_member_name(
        this: *mut Self,
        computed_name: *mut Expression,
        scope: *const AllowReindexScope,
    ) {
        // Make space for the member initializer function above the computed property
        // name.
        rt::object!(reindexer = AstFunctionLiteralIdReindexer::construct((*this).base.stack_limit, 1));
        AstFunctionLiteralIdReindexer::reindex(reindexer, computed_name, scope);
        if AstTraversalVisitor::<AstFunctionLiteralIdReindexer>::has_stack_overflow(
            reindexer as *const AstTraversalVisitor<AstFunctionLiteralIdReindexer>,
        ) {
            AstTraversalVisitor::<AstFunctionLiteralIdReindexer>::clear_stack_overflow(
                reindexer as *mut AstTraversalVisitor<AstFunctionLiteralIdReindexer>,
            );
            ParserBaseParser::set_stack_overflow(this as *mut ParserBaseParser);
        }
    }

    pub unsafe fn prepare_generator_variables(this: *mut Self) {
        // Calling a generator returns a generator object.  That object is stored
        // in a temporary variable, a definition that is used by "yield"
        // expressions.
        DeclarationScope::declare_generator_object_var(
            ParserBaseFunctionState::<Self, *mut BreakableStatement>::scope((*this).base.function_state),
            AstValueFactory::dot_generator_object_string(ParserBaseParser::ast_value_factory(
                this as *const ParserBaseParser,
            )),
        );
    }

    pub unsafe fn parse_function_literal(
        this: *mut Self,
        mut function_name: *const AstRawString,
        function_name_location: ScannerLocation,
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

        let is_wrapped = matches!(function_syntax_kind, FunctionSyntaxKind::Wrapped);
        let pos: i32 = if function_token_pos == NO_SOURCE_POSITION {
            ParserBaseParser::peek_position(this as *const ParserBaseParser)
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
                AstValueFactory::empty_string(ParserBaseParser::ast_value_factory(this as *const ParserBaseParser));
        }
        let compile_hint_position = ParserBaseParser::peek_position(this as *const ParserBaseParser);
        let mut eager_compile_hint: EagerCompileHint =
            if ParserBaseFunctionState::<Self, *mut BreakableStatement>::next_function_is_likely_called(
                (*this).base.function_state,
            ) || is_wrapped
                || (*this).parsing_dynamic_function_declaration
                || ((*ParseInfo::flags(Self::info(this))).compile_hints_magic_enabled()
                    && Scanner::saw_magic_comment_compile_hints_all(ParserBaseParser::scanner(
                        this as *const ParserBaseParser,
                    )))
                || ((*ParseInfo::flags(Self::info(this))).compile_hints_per_function_magic_enabled()
                    && Scanner::has_per_function_compile_hint(
                        ParserBaseParser::scanner(this as *const ParserBaseParser),
                        compile_hint_position,
                    ))
            {
                EagerCompileHint::ShouldEagerCompile
            } else {
                ParserBaseParser::default_eager_compile_hint(this as *const ParserBaseParser)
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
        eager_compile_hint = Self::get_embedder_compile_hint(this, eager_compile_hint, compile_hint_position);
        let is_lazy = matches!(eager_compile_hint, EagerCompileHint::ShouldLazyCompile);
        let is_top_level = Self::allows_lazy_parsing_without_unresolved_variables(this);
        let is_eager_top_level_function = !is_lazy && is_top_level;
        let mut timer = ElapsedTimer::new();
        if (*V8_FLAGS.p()).log_function_events.to_bool() {
            ElapsedTimer::start(&raw mut timer);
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
            && Utf16CharacterStream::can_be_cloned_for_parallel_access(Scanner::stream(ParserBaseParser::scanner(
                this as *const ParserBaseParser,
            )));
        // If parallel compile tasks are enabled, and this isn't a re-parse, enable
        // parallel compile for the subset of functions as defined by flags.
        let mut should_post_parallel_task = can_post_parallel_task
            && !(*ParserBaseParser::flags(this as *const ParserBaseParser)).is_reparse()
            && ((is_eager_top_level_function
                && (*ParserBaseParser::flags(this as *const ParserBaseParser))
                    .post_parallel_compile_tasks_for_eager_toplevel())
                || (is_lazy
                    && (*ParserBaseParser::flags(this as *const ParserBaseParser))
                        .post_parallel_compile_tasks_for_lazy()));
        // Determine whether we should lazy parse the inner function. This will be
        // when either the function is lazy by inspection, or when we force it to be
        // preparsed now so that we can then post a parallel full parse & compile task
        // for it.
        let should_preparse = can_preparse && (is_lazy || should_post_parallel_task);
        rt::scoped!(
            ScopedList<*mut Statement>,
            body = <ScopedList<*mut Statement>>::new(ParserBaseParser::pointer_buffer(this as *mut ParserBaseParser))
        );
        let mut expected_property_count: i32 = 0;
        let mut suspend_count: i32 = -1;
        let mut num_parameters: i32 = -1;
        let mut function_length: i32 = -1;
        let mut has_duplicate_parameters = false;
        let function_literal_id = ParserBaseParser::get_next_info_id(this as *mut ParserBaseParser);
        let mut produced_preparse_data: *mut ProducedPreparseData = std::ptr::null_mut::<ProducedPreparseData>();
        // Inner functions will be parsed using a temporary Zone. After parsing, we
        // will migrate unresolved variable into a Scope in the main Zone.
        let parse_zone: *mut Zone = if should_preparse {
            &raw mut (*this).preparser_zone
        } else {
            ParserBaseParser::zone(this as *const ParserBaseParser)
        };
        // This Scope lives in the main zone. We'll migrate data into that zone later.
        let scope = ParserBaseParser::new_function_scope(this as *const ParserBaseParser, kind, parse_zone);
        Self::set_language_mode(this, scope as *mut Scope, language_mode);
        if matches!(function_syntax_kind, FunctionSyntaxKind::Declaration) {
            if (*ParserBaseParser::flags(this as *const ParserBaseParser)).is_reparse()
                && !(*ParserBaseParser::flags(this as *const ParserBaseParser)).is_toplevel()
                && Scope::outer_scope(scope as *const Scope) == (*this).base.original_scope
            {
                Scope::set_is_hoisted_in_context(
                    scope as *mut Scope,
                    (*ParserBaseParser::flags(this as *const ParserBaseParser)).is_hoisted_in_context(),
                );
            } else {
                Scope::set_is_hoisted_in_context(scope as *mut Scope, true);
            }
        }
        if is_wrapped {
            Scope::set_is_wrapped_function(scope as *mut Scope);
        }
        if !is_wrapped && !ParserBaseParser::check(this as *mut ParserBaseParser, TokenValue::LeftParen) {
            ParserBaseParser::report_unexpected_token(
                this as *mut ParserBaseParser,
                ParserBaseParser::next(this as *mut ParserBaseParser),
            );
            return std::ptr::null_mut::<FunctionLiteral>();
        }
        Scope::set_start_position(scope as *mut Scope, ParserBaseParser::position(this as *const ParserBaseParser));
        // Eager or lazy parse? If is_lazy_top_level_function, we'll parse
        // lazily. We'll call skip_function, which may decide to
        // abort lazy parsing if it suspects that wasn't a good idea. If so (in
        // which case the parser is expected to have backtracked), or if we didn't
        // try to lazy parse in the first place, we'll have to parse eagerly.
        let did_preparse_successfully = should_preparse
            && Self::skip_function(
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
                ParserBaseParser::consume(this as *mut ParserBaseParser, TokenValue::LeftParen);
            }
            should_post_parallel_task = false;
            Self::parse_function_statement(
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
                check!(ParserBaseParser::has_error(this as *const ParserBaseParser), c"has_error()");
                return std::ptr::null_mut::<FunctionLiteral>();
            }
        }
        if (*V8_FLAGS.p()).log_function_events.to_bool() {
            let ms = TimeDelta::in_milliseconds_f(&ElapsedTimer::elapsed(&raw const timer));
            let event_name: *const i8 = if should_preparse {
                if is_top_level { c"preparse-no-resolution".as_ptr() } else { c"preparse-resolution".as_ptr() }
            } else {
                c"full-parse".as_ptr()
            };
            V8FileLogger::function_event_str(
                (*this).base.v8_file_logger,
                event_name,
                (*ParserBaseParser::flags(this as *const ParserBaseParser)).script_id(),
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
        ParserBaseParser::check_function_name::<*const AstRawString>(
            this as *mut ParserBaseParser,
            language_mode,
            function_name,
            function_name_validity,
            &raw const function_name_location,
        );
        if is_strict(language_mode) {
            ParserBaseParser::check_strict_octal_literal(
                this as *mut ParserBaseParser,
                Scope::start_position(scope as *const Scope),
                Scope::end_position(scope as *const Scope),
            );
        }
        let duplicate_parameters: ParameterFlag = if has_duplicate_parameters {
            ParameterFlag::HasDuplicateParameters
        } else {
            ParameterFlag::NoDuplicateParameters
        };
        // Note that the FunctionLiteral needs to be created in the main Zone again.
        let function_literal = AstNodeFactory::new_function_literal(
            ParserBaseParser::factory(this as *mut ParserBaseParser),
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
        Self::record_function_literal_source_range(this, function_literal);
        if should_post_parallel_task && !ParserBaseParser::has_error(this as *const ParserBaseParser) {
            FunctionLiteral::set_should_parallel_compile(function_literal);
        }
        if should_infer_name {
            FuncNameInferrer::add_function(&raw mut (*this).base.fni, function_literal);
        }
        function_literal
    }

    /// Skip over a lazy function, either using cached data if we have it, or
    /// by parsing the function with PreParser. Consumes the ending }.
    /// In case the preparser detects an error it cannot identify, it resets the
    /// scanner- and preparser state to the initial one, before PreParsing the
    /// function.
    /// skip_function returns true if it correctly parsed the function, including
    /// cases where we detect an error. It returns false, if we needed to stop
    /// parsing or could not identify an error correctly, meaning the caller needs
    /// to fully reparse. In this case it resets the scanner and preparser state.
    pub unsafe fn skip_function(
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
        rt::object!(
            function_state = ParserBaseFunctionState::<Self, *mut BreakableStatement>::construct(
                &raw mut (*this).base.function_state,
                &raw mut (*this).base.scope,
                function_scope
            )
        );
        DeclarationScope::set_zone(function_scope, &raw mut (*this).preparser_zone);
        // FIXME(marja): There are 2 ways to skip functions now. Unify them.
        if !(*this).consumed_preparse_data.is_null() {
            let mut end_position: i32 = 0;
            let mut language_mode = LanguageMode::Sloppy;
            let mut num_inner_infos: i32 = 0;
            let mut uses_super_property = false;
            if ParserBaseParser::stack_overflow(this as *const ParserBaseParser) {
                return true;
            }
            {
                rt::object!(unparked_scope = UnparkedScopeIfOnBackground::construct((*this).local_isolate));
                *produced_preparse_data = ((**((*this).consumed_preparse_data
                    as *const *const ConsumedPreparseDataVtable))
                    .get_data_for_skippable_function)(
                    (*this).consumed_preparse_data,
                    ParserBaseParser::main_zone(this as *const ParserBaseParser),
                    Scope::start_position(function_scope as *const Scope),
                    &raw mut end_position,
                    num_parameters,
                    function_length,
                    &raw mut num_inner_infos,
                    &raw mut uses_super_property,
                    &raw mut language_mode,
                );
            }
            Scope::set_must_use_preparse_data(Scope::outer_scope(function_scope as *const Scope));
            DeclarationScope::set_is_skipped_function(function_scope, true);
            Scope::set_end_position(function_scope as *mut Scope, end_position);
            Scanner::seek_forward(
                ParserBaseParser::scanner(this as *const ParserBaseParser),
                end_position.wrapping_sub(1),
            );
            ParserBaseParser::expect(this as *mut ParserBaseParser, TokenValue::RightBrace);
            Self::set_language_mode(this, function_scope as *mut Scope, language_mode);
            if uses_super_property {
                DeclarationScope::record_super_property_usage(function_scope);
            }
            ParserBaseParser::skip_infos(this as *mut ParserBaseParser, num_inner_infos);
            DeclarationScope::reset_after_preparsing(function_scope, (*this).base.ast_value_factory, false);
            return true;
        }
        let mut bookmark = BookmarkScope::new(ParserBaseParser::scanner(this as *const ParserBaseParser));
        BookmarkScope::set(&raw mut bookmark, Scope::start_position(function_scope as *const Scope) as usize);
        let mut unresolved_private_tail = ThreadedListBaseIterator::<VariableProxy, UnresolvedNext>::new();
        rt::local!(private_name_scope_iter = PrivateNameScopeIterator::construct(function_scope as *mut Scope));
        if !PrivateNameScopeIterator::done(private_name_scope_iter) {
            unresolved_private_tail = ClassScope::get_unresolved_private_name_tail(
                PrivateNameScopeIterator::get_scope(private_name_scope_iter),
            );
        }
        // With no cached data, we partially parse the function, without building an
        // AST. This gathers the data needed to build a lazy function.
        ParserBasePreParser::set_max_drift(
            Self::reusable_preparser(this) as *mut ParserBasePreParser,
            ParserBaseParser::max_drift(this as *const ParserBaseParser),
        );
        let result = PreParser::pre_parse_function(
            Self::reusable_preparser(this),
            function_literal_id,
            function_name,
            kind,
            function_syntax_kind,
            function_scope,
            &raw mut (*this).use_counts as *mut i32,
            produced_preparse_data,
        );
        if matches!(result, PreParseResult::PreParseStackOverflow) {
            // Propagate stack overflow.
            ParserBaseParser::set_stack_overflow(this as *mut ParserBaseParser);
        } else if PendingCompilationErrorHandler::has_error_unidentifiable_by_preparser(
            ParserBaseParser::pending_error_handler_mut(this as *mut ParserBaseParser),
        ) {
            // Make sure we don't re-preparse inner functions of the aborted function.
            // The error might be in an inner function.
            (*this).allow_lazy = false;
            (*this).mode = ParserMode::PARSE_EAGERLY;
            // If we encounter an error that the preparser can not identify we reset to
            // the state before preparsing. The caller may then fully parse the function
            // to identify the actual error.
            BookmarkScope::apply(&raw mut bookmark);
            if !PrivateNameScopeIterator::done(private_name_scope_iter) {
                ClassScope::reset_unresolved_private_name_tail(
                    PrivateNameScopeIterator::get_scope(private_name_scope_iter),
                    unresolved_private_tail,
                );
            }
            DeclarationScope::reset_after_preparsing(function_scope, (*this).base.ast_value_factory, true);
            PendingCompilationErrorHandler::clear_unidentifiable_error(ParserBaseParser::pending_error_handler_mut(
                this as *mut ParserBaseParser,
            ));
            return false;
        } else if !PendingCompilationErrorHandler::has_pending_error(ParserBaseParser::pending_error_handler_mut(
            this as *mut ParserBaseParser,
        )) {
            ParserBaseParser::set_allow_eval_cache(
                this as *mut ParserBaseParser,
                ParserBasePreParser::allow_eval_cache(Self::reusable_preparser(this) as *const ParserBasePreParser),
            );
            let logger = PreParser::logger(Self::reusable_preparser(this));
            Scope::set_end_position(function_scope as *mut Scope, (*logger).end());
            ParserBaseParser::expect(this as *mut ParserBaseParser, TokenValue::RightBrace);
            (*this).total_preparse_skipped = (*this).total_preparse_skipped.wrapping_add(
                Scope::end_position(function_scope as *const Scope)
                    .wrapping_sub(Scope::start_position(function_scope as *const Scope)),
            );
            *num_parameters = (*logger).num_parameters();
            *function_length = (*logger).function_length();
            ParserBaseParser::skip_infos(this as *mut ParserBaseParser, (*logger).num_inner_infos());
            if !PrivateNameScopeIterator::done(private_name_scope_iter) {
                ClassScope::migrate_unresolved_private_name_tail(
                    PrivateNameScopeIterator::get_scope(private_name_scope_iter),
                    ParserBaseParser::factory(this as *mut ParserBaseParser),
                    unresolved_private_tail,
                );
            }
            DeclarationScope::analyze_partially(
                function_scope,
                this,
                ParserBaseParser::factory(this as *mut ParserBaseParser),
                ParserBaseParser::maybe_parsing_arrowhead(this as *const ParserBaseParser),
            );
        }
        true
    }

    pub unsafe fn build_parameter_initialization_block(
        this: *mut Self,
        parameters: *const ParserFormalParameters,
    ) -> *mut Block {
        rt::scoped!(
            ScopedList<*mut Statement>,
            init_statements =
                <ScopedList<*mut Statement>>::new(ParserBaseParser::pointer_buffer(this as *mut ParserBaseParser))
        );
        let mut index: i32 = 0;
        let mut begin = ThreadedListBaseParserFormalParametersParameter::begin_const(&raw const (*parameters).params);
        let end = ThreadedListBaseParserFormalParametersParameter::end_const(&raw const (*parameters).params);
        while !begin.eq(end) {
            {
                let parameter = begin.deref();
                let mut initial_value = AstNodeFactory::new_variable_proxy(
                    ParserBaseParser::factory(this as *mut ParserBaseParser),
                    DeclarationScope::parameter((*parameters).base.scope, index),
                    NO_SOURCE_POSITION,
                ) as *mut Expression;
                if !ParserFormalParametersParameter::initializer(parameter).is_null() {
                    // IS_UNDEFINED($param) ? initializer : $param

                    let condition = AstNodeFactory::new_compare_operation(
                        ParserBaseParser::factory(this as *mut ParserBaseParser),
                        TokenValue::EqStrict,
                        AstNodeFactory::new_variable_proxy(
                            ParserBaseParser::factory(this as *mut ParserBaseParser),
                            DeclarationScope::parameter((*parameters).base.scope, index),
                            NO_SOURCE_POSITION,
                        ) as *mut Expression,
                        AstNodeFactory::new_undefined_literal(
                            ParserBaseParser::factory(this as *mut ParserBaseParser),
                            NO_SOURCE_POSITION,
                        ) as *mut Expression,
                        NO_SOURCE_POSITION,
                    );
                    initial_value = AstNodeFactory::new_conditional(
                        ParserBaseParser::factory(this as *mut ParserBaseParser),
                        condition as *mut Expression,
                        ParserFormalParametersParameter::initializer(parameter),
                        initial_value,
                        NO_SOURCE_POSITION,
                    ) as *mut Expression;
                }
                let _block_state = rt::scoped(ParserBaseBlockState::<Self>::new(
                    &raw mut (*this).base.scope,
                    Scope::as_declaration_scope(ParserBaseParser::scope(this as *const ParserBaseParser)) as *mut Scope,
                ));
                let decl = DeclarationParsingResultDeclaration::<Self, *mut Expression>::new(
                    (*parameter).pattern,
                    initial_value,
                );
                Self::initialize_variables(
                    this,
                    &raw mut init_statements,
                    VariableKind::PARAMETER_VARIABLE,
                    &raw const decl,
                );
                index = index.wrapping_add(1);
            }
            <ThreadedListBaseConstIterator<ParserFormalParametersParameter>>::inc(&raw mut begin);
        }
        AstNodeFactory::new_parameter_initialization_block(
            ParserBaseParser::factory(this as *mut ParserBaseParser),
            &raw const init_statements,
        )
    }

    pub unsafe fn build_initial_yield(this: *mut Self, pos: i32, kind: FunctionKind) -> *mut Expression {
        let yield_result = AstNodeFactory::new_variable_proxy(
            ParserBaseParser::factory(this as *mut ParserBaseParser),
            DeclarationScope::generator_object_var(ParserBaseFunctionState::<Self, *mut BreakableStatement>::scope(
                (*this).base.function_state,
            )),
            NO_SOURCE_POSITION,
        ) as *mut Expression;
        // The position of the yield is important for reporting the exception
        // caused by calling the .throw method on a generator suspended at the
        // initial yield (i.e. right after generator instantiation).
        ParserBaseFunctionState::<Self, *mut BreakableStatement>::add_suspend((*this).base.function_state);
        AstNodeFactory::new_yield(
            ParserBaseParser::factory(this as *mut ParserBaseParser),
            yield_result,
            Scope::start_position(ParserBaseParser::scope(this as *const ParserBaseParser)),
            OnAbruptResume::OnExceptionThrow,
        ) as *mut Expression
    }

    pub unsafe fn parse_function_statement(
        this: *mut Self,
        body: *mut ScopedList<*mut Statement>,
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
        let _function_parsing_scope = rt::scoped(<FunctionParsingScope<Self>>::new::<
            FuncNameInferrer,
            AstNodeFactory,
            ParserFormalParameters,
            *mut BreakableStatement,
        >(this));
        let _mode_scope = rt::scoped(ScopedModification::<ParserMode>::new(
            &raw mut (*this).mode,
            if (*this).allow_lazy { ParserMode::PARSE_LAZILY } else { ParserMode::PARSE_EAGERLY },
        ));
        rt::object!(
            function_state = ParserBaseFunctionState::<Self, *mut BreakableStatement>::construct(
                &raw mut (*this).base.function_state,
                &raw mut (*this).base.scope,
                function_scope
            )
        );
        let is_wrapped = matches!(function_syntax_kind, FunctionSyntaxKind::Wrapped);
        let expected_parameters_end_pos = (*this).parameters_end_pos;
        if (*this).parsing_dynamic_function_declaration {
            // This is the first function encountered in a create_dynamic_function eval.
            (*this).parameters_end_pos = NO_SOURCE_POSITION;
            (*this).parsing_dynamic_function_declaration = false;
            // The function name should have been ignored, giving us the empty string
            // here.
        }
        rt::local!(formals = ParserFormalParameters::construct(function_scope));
        {
            rt::object!(formals_scope = ParameterDeclarationParsingScope::<ParserTypesParser, Self>::construct(this));
            if is_wrapped {
                // For a function implicitly wrapped in function header and footer, the
                // function arguments are provided separately to the source, and are
                // declared directly here.
                for arg in rt::values(
                    ZoneList::<*const AstRawString>::begin(arguments_for_wrapped_function),
                    ZoneList::<*const AstRawString>::end(arguments_for_wrapped_function),
                ) {
                    let is_rest = false;
                    let argument = Self::expression_from_identifier(
                        this,
                        arg,
                        NO_SOURCE_POSITION,
                        StrongAlias::<InferNameTag, bool>::from_move(true),
                    ) as *mut Expression;
                    Self::add_formal_parameter(
                        this,
                        formals,
                        argument,
                        std::ptr::null_mut::<Expression>(),
                        NO_SOURCE_POSITION,
                        is_rest,
                    );
                }
                Self::declare_formal_parameters(this, formals);
            } else {
                // For a regular function, the function arguments are parsed from source.
                ParserBaseParser::parse_formal_parameter_list(this as *mut ParserBaseParser, formals);
                if expected_parameters_end_pos != NO_SOURCE_POSITION {
                    // Check for '(' or ')' shenanigans in the parameter string for dynamic
                    // functions.
                    let position = ParserBaseParser::peek_position(this as *const ParserBaseParser);
                    if position < expected_parameters_end_pos {
                        ParserBaseParser::report_message_at_parser(
                            this as *mut ParserBaseParser,
                            ScannerLocation::with_b(position, position + 1),
                            MessageTemplate::ArgStringTerminatesParametersEarly,
                        );
                        return;
                    } else if position > expected_parameters_end_pos {
                        ParserBaseParser::report_message_at_parser(
                            this as *mut ParserBaseParser,
                            ScannerLocation::with_b(
                                expected_parameters_end_pos.wrapping_sub(2),
                                expected_parameters_end_pos,
                            ),
                            MessageTemplate::UnexpectedEndOfArgString,
                        );
                        return;
                    }
                }
                ParserBaseParser::expect(this as *mut ParserBaseParser, TokenValue::RightParen);
                let formals_end_position = ParserBaseParser::end_position(this as *const ParserBaseParser);
                ParserBaseParser::check_arity_restrictions(
                    this as *mut ParserBaseParser,
                    (*formals).base.arity,
                    kind,
                    (*formals).base.has_rest,
                    Scope::start_position(function_scope as *const Scope),
                    formals_end_position,
                );
                ParserBaseParser::expect(this as *mut ParserBaseParser, TokenValue::LeftBrace);
            }
            (*formals).duplicate_loc =
                *ParameterDeclarationParsingScope::<ParserTypesParser, Self>::duplicate_location(formals_scope);
        }
        *num_parameters = FormalParametersBase::num_parameters(formals as *const FormalParametersBase);
        *function_length = (*formals).base.function_length;
        ParserBaseParser::parse_function_body(
            this as *mut ParserBaseParser,
            body,
            function_name,
            pos,
            formals,
            kind,
            function_syntax_kind,
            FunctionBodyType::Block,
        );
        *has_duplicate_parameters = ParserFormalParameters::has_duplicate(formals);
        *expected_property_count =
            ParserBaseFunctionState::<Self, *mut BreakableStatement>::expected_property_count(function_state);
        *suspend_count = ParserBaseFunctionState::<Self, *mut BreakableStatement>::suspend_count(function_state);
    }

    pub unsafe fn declare_class_variable(
        this: *mut Self,
        scope: *mut ClassScope,
        name: *const AstRawString,
        class_info: *mut ParserBaseClassInfoParser,
        class_token_pos: i32,
    ) {
        // Declare a special class variable for anonymous classes with the dot
        // if we need to save it for static private method access.
        let class_variable = ClassScope::declare_class_variable(
            scope,
            ParserBaseParser::ast_value_factory(this as *const ParserBaseParser),
            name,
            class_token_pos,
        );
        let declaration = AstNodeFactory::new_variable_declaration(
            ParserBaseParser::factory(this as *mut ParserBaseParser),
            class_token_pos,
        ) as *mut Declaration;
        <ThreadedListBase<Declaration>>::add(Scope::declarations(scope as *mut Scope), declaration);
        Declaration::set_var(declaration, class_variable);
    }

    pub unsafe fn create_synthetic_context_variable_proxy(
        this: *mut Self,
        scope: *mut ClassScope,
        class_info: *mut ParserBaseClassInfoParser,
        name: *const AstRawString,
        is_static: bool,
    ) -> *mut VariableProxy {
        if Scope::from_scope_info(scope as *const Scope) {
            let declaration_scope: *mut DeclarationScope =
                if is_static { (*class_info).static_elements_scope } else { (*class_info).instance_members_scope };
            return Scope::new_unresolved(
                declaration_scope as *mut Scope,
                AstNodeFactory::ast_node_factory(ParserBaseParser::factory(this as *mut ParserBaseParser)),
                name,
                ParserBaseParser::position(this as *const ParserBaseParser),
                VariableKind::NORMAL_VARIABLE,
            );
        }
        let proxy = Self::declare_bound_variable(this, name, VariableMode::Const, NO_SOURCE_POSITION);
        Variable::force_context_allocation(VariableProxy::var(proxy));
        proxy
    }

    pub unsafe fn create_private_name_variable(
        this: *mut Self,
        scope: *mut ClassScope,
        mode: VariableMode,
        is_static_flag: IsStaticFlag,
        name: *const AstRawString,
    ) -> *mut VariableProxy {
        let begin = ParserBaseParser::position(this as *const ParserBaseParser);
        let end = ParserBaseParser::end_position(this as *const ParserBaseParser);
        let mut was_added = false;
        let var = ClassScope::declare_private_name(scope, name, mode, is_static_flag, &raw mut was_added);
        if !was_added {
            let loc = ScannerLocation::with_b(begin, end);
            ParserBaseParser::report_message_at::<AstRawString>(
                this as *mut ParserBaseParser,
                loc,
                MessageTemplate::VarRedeclaration,
                Variable::raw_name(var),
            );
        }
        AstNodeFactory::new_variable_proxy(ParserBaseParser::factory(this as *mut ParserBaseParser), var, begin)
    }

    pub unsafe fn add_instance_field_or_static_element(
        this: *mut Self,
        property: *mut ClassLiteralProperty,
        class_info: *mut ParserBaseClassInfoParser,
        is_static: bool,
    ) {
        if is_static {
            ZoneList::<*mut ClassLiteralStaticElement>::add_2(
                (*class_info).static_elements,
                AstNodeFactory::new_class_literal_static_element(
                    ParserBaseParser::factory(this as *mut ParserBaseParser),
                    property,
                ),
                ParserBaseParser::zone(this as *const ParserBaseParser),
            );
            return;
        }
        ZoneList::<*mut ClassLiteralProperty>::add_2(
            (*class_info).instance_fields,
            property,
            ParserBaseParser::zone(this as *const ParserBaseParser),
        );
    }

    pub unsafe fn declare_public_class_field(
        this: *mut Self,
        scope: *mut ClassScope,
        property: *mut ClassLiteralProperty,
        is_static: bool,
        is_computed_name: bool,
        class_info: *mut ParserBaseClassInfoParser,
    ) {
        Self::add_instance_field_or_static_element(this, property, class_info, is_static);
        if is_computed_name {
            // We create a synthetic variable name here so that scope
            // analysis doesn't dedupe the vars.
            let name = ParserBaseParser::class_field_variable_name(
                this as *mut ParserBaseParser,
                ParserBaseParser::ast_value_factory(this as *const ParserBaseParser),
                (*class_info).computed_field_count,
            );
            let proxy = Self::create_synthetic_context_variable_proxy(this, scope, class_info, name, is_static);
            ClassLiteralProperty::set_computed_name_proxy(property, proxy);
            ZoneList::<*mut ClassLiteralProperty>::add_2(
                (*class_info).public_members,
                property,
                ParserBaseParser::zone(this as *const ParserBaseParser),
            );
        }
    }

    pub unsafe fn declare_private_class_member(
        this: *mut Self,
        scope: *mut ClassScope,
        property_name: *const AstRawString,
        property: *mut ClassLiteralProperty,
        kind: ClassLiteralPropertyKind,
        is_static: bool,
        class_info: *mut ParserBaseClassInfoParser,
    ) {
        if matches!(kind, ClassLiteralPropertyKind::FIELD | ClassLiteralPropertyKind::AUTO_ACCESSOR) {
            Self::add_instance_field_or_static_element(this, property, class_info, is_static);
        }
        ZoneList::<*mut ClassLiteralProperty>::add_2(
            (*class_info).private_members,
            property,
            ParserBaseParser::zone(this as *const ParserBaseParser),
        );
        let proxy: *mut VariableProxy;
        if Scope::from_scope_info(scope as *const Scope) {
            rt::local!(private_name_scope_iter = PrivateNameScopeIterator::construct(scope as *mut Scope));
            proxy = Self::expression_from_private_name(
                this,
                private_name_scope_iter,
                property_name,
                ParserBaseParser::position(this as *const ParserBaseParser),
            );
        } else {
            proxy = Self::create_private_name_variable(
                this,
                scope,
                ParserBaseParser::get_variable_mode(this as *mut ParserBaseParser, kind),
                if is_static { IsStaticFlag::Static } else { IsStaticFlag::NotStatic },
                property_name,
            );
            let mut pos = (*(*property).base.value()).base.position();
            if pos == NO_SOURCE_POSITION {
                pos = (*(*property).base.key()).base.position();
            }
            Variable::set_initializer_position(VariableProxy::var(proxy), pos);
        }
        ClassLiteralProperty::set_private_name_proxy(property, proxy);
    }

    /// This method declares a property of the given class.  It updates the
    /// following fields of class_info, as appropriate:
    ///   - constructor
    ///   - properties
    pub unsafe fn declare_public_class_method(
        this: *mut Self,
        class_name: *const AstRawString,
        property: *mut ClassLiteralProperty,
        is_constructor: bool,
        class_info: *mut ParserBaseClassInfoParser,
    ) {
        if is_constructor {
            (*class_info).constructor = AstNode::as_function_literal((*property).base.value() as *mut AstNode);
            FunctionLiteral::set_raw_name(
                (*class_info).constructor,
                if !class_name.is_null() {
                    AstValueFactory::new_cons_string_with_str(
                        ParserBaseParser::ast_value_factory(this as *const ParserBaseParser),
                        class_name,
                    )
                } else {
                    std::ptr::null_mut::<AstConsString>()
                },
            );
            return;
        }
        ZoneList::<*mut ClassLiteralProperty>::add_2(
            (*class_info).public_members,
            property,
            ParserBaseParser::zone(this as *const ParserBaseParser),
        );
    }

    pub unsafe fn add_class_static_block(
        this: *mut Self,
        block: *mut Block,
        class_info: *mut ParserBaseClassInfoParser,
    ) {
        ZoneList::<*mut ClassLiteralStaticElement>::add_2(
            (*class_info).static_elements,
            AstNodeFactory::new_class_literal_static_element_block(
                ParserBaseParser::factory(this as *mut ParserBaseParser),
                block,
            ),
            ParserBaseParser::zone(this as *const ParserBaseParser),
        );
    }

    pub unsafe fn create_initializer_function(
        this: *mut Self,
        class_name: *const AstRawString,
        scope: *mut DeclarationScope,
        function_literal_id: i32,
        initializer_stmt: *mut Statement,
    ) -> *mut FunctionLiteral {
        // function() { .. class fields initializer .. }
        rt::scoped!(
            ScopedList<*mut Statement>,
            statements =
                <ScopedList<*mut Statement>>::new(ParserBaseParser::pointer_buffer(this as *mut ParserBaseParser))
        );
        <ScopedList<*mut Statement>>::add(&raw mut statements, initializer_stmt);
        let result = AstNodeFactory::new_function_literal(
            ParserBaseParser::factory(this as *mut ParserBaseParser),
            class_name,
            scope,
            &raw const statements,
            0,
            0,
            0,
            ParameterFlag::NoDuplicateParameters,
            FunctionSyntaxKind::AccessorOrMethod,
            EagerCompileHint::ShouldEagerCompile,
            Scope::start_position(scope as *const Scope),
            false,
            function_literal_id,
            std::ptr::null_mut::<ProducedPreparseData>(),
        );
        Self::record_function_literal_source_range(this, result);
        result
    }

    pub unsafe fn create_static_elements_initializer(
        this: *mut Self,
        name: *const AstRawString,
        class_info: *mut ParserBaseClassInfoParser,
    ) -> *mut FunctionLiteral {
        Self::create_initializer_function(
            this,
            name,
            (*class_info).static_elements_scope,
            (*class_info).static_elements_function_id,
            AstNodeFactory::new_initialize_class_static_elements_statement(
                ParserBaseParser::factory(this as *mut ParserBaseParser),
                (*class_info).static_elements,
                NO_SOURCE_POSITION,
            ) as *mut Statement,
        )
    }

    pub unsafe fn create_instance_members_initializer(
        this: *mut Self,
        name: *const AstRawString,
        class_info: *mut ParserBaseClassInfoParser,
    ) -> *mut FunctionLiteral {
        Self::create_initializer_function(
            this,
            name,
            (*class_info).instance_members_scope,
            (*class_info).instance_members_function_id,
            AstNodeFactory::new_initialize_class_members_statement(
                ParserBaseParser::factory(this as *mut ParserBaseParser),
                (*class_info).instance_fields,
                NO_SOURCE_POSITION,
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
    pub unsafe fn rewrite_class_literal(
        this: *mut Self,
        block_scope: *mut ClassScope,
        name: *const AstRawString,
        class_info: *mut ParserBaseClassInfoParser,
        pos: i32,
    ) -> *mut Expression {
        let has_extends = !(*class_info).extends.is_null();
        let has_default_constructor = (*class_info).constructor.is_null();
        let end_pos = Scope::end_position(block_scope as *const Scope);
        if has_default_constructor {
            (*class_info).constructor = Self::default_constructor(this, name, has_extends, pos);
        }
        if !Self::is_empty_identifier(this, name) {
            Variable::set_initializer_position(ClassScope::class_variable(block_scope), end_pos);
        }
        let mut static_initializer: *mut FunctionLiteral = std::ptr::null_mut::<FunctionLiteral>();
        if ParserBaseClassInfoParser::has_static_elements(class_info) {
            static_initializer = Self::create_static_elements_initializer(this, name, class_info);
        }
        let mut instance_members_initializer_function: *mut FunctionLiteral = std::ptr::null_mut::<FunctionLiteral>();
        if ParserBaseClassInfoParser::has_instance_members(class_info) {
            instance_members_initializer_function = Self::create_instance_members_initializer(this, name, class_info);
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
        let class_literal = AstNodeFactory::new_class_literal(
            ParserBaseParser::factory(this as *mut ParserBaseParser),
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
        Self::add_function_for_name_inference(this, (*class_info).constructor);
        class_literal as *mut Expression
    }

    /// Insert initializer statements for var-bindings shadowing parameter bindings
    /// from a non-simple parameter list.
    pub unsafe fn insert_shadowing_var_binding_initializers(this: *mut Self, inner_block: *mut Block) {
        // For each var-binding that shadows a parameter, insert an assignment
        // initializing the variable with the parameter.
        let inner_scope = Block::scope(inner_block);
        let function_scope = Scope::outer_scope(inner_scope);
        let _block_state = rt::scoped(ParserBaseBlockState::<Self>::new(&raw mut (*this).base.scope, inner_scope));
        // According to https://tc39.es/ecma262/#sec-functiondeclarationinstantiation
        // If a variable's name conflicts with the names of both parameters and
        // functions, no bindings should be created for it. A set is used here
        // to record such variables.
        rt::object!(hoisted_func_vars = SetVariable::construct());
        rt::scoped!(VectorVariablePtrPairAllocator, var_param_bindings = VectorVariablePtrPairAllocator::new());
        let range = Scope::declarations(inner_scope);
        let mut begin = <ThreadedListBase<Declaration>>::begin(range);
        let end = <ThreadedListBase<Declaration>>::end(range);
        while !begin.eq(end) {
            'next: {
                let decl = *<ThreadedListBaseIterator<Declaration>>::deref(&raw mut begin);
                if !(*decl).base.is_variable_declaration() {
                    SetVariable::insert_move_move_2::<
                        __tree_node<*mut Variable, *mut Variable>,
                        (),
                        (),
                        AllocatorVariablePtrTreeNode,
                    >(hoisted_func_vars, &mut Declaration::var(decl));
                    break 'next;
                } else if !matches!(Variable::mode(Declaration::var(decl)), VariableMode::Var) {
                    break 'next;
                }
                let name = Variable::raw_name(Declaration::var(decl));
                let parameter = Scope::lookup_local(function_scope, name);
                if parameter.is_null() {
                    break 'next;
                }
                VectorVariablePtrPairAllocator::push_back_move_move(
                    &raw mut var_param_bindings,
                    pair::<*mut Variable, *mut Variable>::with_u1(Declaration::var(decl), parameter),
                );
            }
            <ThreadedListBaseIterator<Declaration>>::inc(&raw mut begin);
        }
        for decl in rt::values(
            VectorVariablePtrPairAllocator::begin(&raw mut var_param_bindings).__i,
            VectorVariablePtrPairAllocator::end(&raw mut var_param_bindings).__i,
        ) {
            if ne_tree_const_iterator::<*mut Variable, __tree_node<*mut Variable, *mut Variable>>(
                SetVariable::find::<__tree_node<*mut Variable, *mut Variable>, (), ()>(
                    hoisted_func_vars,
                    &raw const decl.first,
                ),
                SetVariable::end(hoisted_func_vars),
            ) {
                continue;
            }
            let name = Variable::raw_name(decl.first);
            let to = ParserBaseParser::new_unresolved(this as *mut ParserBaseParser, name);
            VariableProxy::set_is_assigned(to);
            let from = AstNodeFactory::new_variable_proxy(
                ParserBaseParser::factory(this as *mut ParserBaseParser),
                decl.second,
                NO_SOURCE_POSITION,
            );
            let assignment = AstNodeFactory::new_assignment(
                ParserBaseParser::factory(this as *mut ParserBaseParser),
                TokenValue::Assign,
                to as *mut Expression,
                from as *mut Expression,
                NO_SOURCE_POSITION,
            ) as *mut Expression;
            let statement = AstNodeFactory::new_expression_statement(
                ParserBaseParser::factory(this as *mut ParserBaseParser),
                assignment,
                NO_SOURCE_POSITION,
            ) as *mut Statement;
            ZoneList::<*mut Statement>::insert_at(
                Block::statements(inner_block),
                0,
                &raw const statement,
                ParserBaseParser::zone(this as *const ParserBaseParser),
            );
        }
    }

    /// Implement sloppy block-scoped functions, ES2015 Annex B 3.3
    pub unsafe fn insert_sloppy_block_function_var_bindings(this: *mut Self, scope: *mut DeclarationScope) {
        // For the outermost eval scope, we cannot hoist during parsing: let
        // declarations in the surrounding scope may prevent hoisting, but the
        // information is unaccessible during parsing. In this case, we hoist later in
        // DeclarationScope::Analyze.
        if Scope::is_eval_scope(scope as *const Scope)
            && Scope::outer_scope(scope as *const Scope) == (*this).base.original_scope
        {
            return;
        }
        DeclarationScope::hoist_sloppy_block_functions(scope, ParserBaseParser::factory(this as *mut ParserBaseParser));
    }

    // ----------------------------------------------------------------------------
    // Parser support

    pub unsafe fn handle_debug_magic_comments(
        this: *mut Self,
        isolate: *mut isolate::Isolate,
        script: DirectHandle<Script>,
    ) {
        // On the main thread, the scanned source is the script source.
        let source = DirectHandle::<String>::with_object(
            cast::<TaggedStringUnion, Tagged<String>, String, Union<String, Undefined>>(Script::source(
                script.arrow().arrow().arrow(),
            )),
            isolate,
        );
        Self::set_debug_magic_comment_fields(
            isolate,
            script,
            source,
            Scanner::debug_magic_comment_locations(&raw const (*this).scanner),
        );
    }

    /// Sets the debug magic comment fields of {script} to the values in {source}
    /// at the given locations: the source map URL is a substring of {source}, the
    /// source URL and debug ID are sequential copies. Locations that are empty,
    /// invalid or out of bounds are ignored.
    pub unsafe fn set_debug_magic_comment_fields(
        isolate: *mut isolate::Isolate,
        script: DirectHandle<Script>,
        mut source: DirectHandle<String>,
        locations: *const DebugMagicCommentLocations,
    ) {
        source = String::flatten_isolate_string_direct_handle(isolate, source, AllocationType::Young);
        let is_valid = SetDebugMagicCommentFieldsClosure { source: &raw mut source };
        if SetDebugMagicCommentFieldsClosure::call(&raw const is_valid, (*locations).source_url) {
            // The source URL is used as the script name (e.g. in stack traces,
            // profiles and heap snapshots), so it is a sequential copy rather than a
            // substring of the source.
            let source_url = DirectHandle::<String>::from_handle(factory::Factory::new_copied_substring(
                isolate::Isolate::factory(isolate),
                source,
                (*locations).source_url.beg_pos as u32,
                (*locations).source_url.length() as u32,
            ));
            Script::set_source_url(
                script.arrow().arrow().arrow(),
                TaggedStringUnion::from_tagged::<String>(source_url.deref()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        // The API can provide a source map URL and the API should take precedence.
        // Let's make sure we do not override the API with the magic comment.
        if is_undefined_object(Script::source_mapping_url(script.arrow().arrow().arrow()))
            && SetDebugMagicCommentFieldsClosure::call(&raw const is_valid, (*locations).source_mapping_url)
        {
            // The source map URL can be arbitrarily large (e.g. an inline source map),
            // so it is a substring of the source rather than a copy.
            let source_mapping_url = factory::Factory::new_sub_string_direct_handle(
                isolate::Isolate::factory(isolate),
                source,
                (*locations).source_mapping_url.beg_pos as u32,
                (*locations).source_mapping_url.end_pos as u32,
            );
            Script::set_source_mapping_url(
                script.arrow().arrow().arrow(),
                TaggedObject::from_tagged_impl(source_mapping_url.deref().base.base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        if SetDebugMagicCommentFieldsClosure::call(&raw const is_valid, (*locations).debug_id) {
            // Debug IDs are short, so they are copied like the source URL.
            let debug_id = DirectHandle::<String>::from_handle(factory::Factory::new_copied_substring(
                isolate::Isolate::factory(isolate),
                source,
                (*locations).debug_id.beg_pos as u32,
                (*locations).debug_id.length() as u32,
            ));
            Script::set_debug_id(
                script.arrow().arrow().arrow(),
                TaggedStringUnion::from_tagged::<String>(debug_id.deref()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetDebugMagicCommentFieldsClosure {
    pub source: *mut DirectHandle<String>,
}

impl SetDebugMagicCommentFieldsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, location: ScannerLocation) -> bool {
        location.is_valid()
            && location.length() != 0
            && location.end_pos as u32 <= String::length((*(*this).source).arrow().arrow().arrow())
    }
}

impl Parser {
    /// Move statistics to Isolate
    pub unsafe fn update_statistics(this: *mut Self, isolate: *mut isolate::Isolate, script: DirectHandle<Script>) {
        check_not_null!(isolate, c"(isolate) != nullptr");
        // Move statistics to Isolate.
        for feature in 0..UseCounterFeature::UseCounterFeatureCount as i32 {
            if *(&raw mut (*this).use_counts as *mut i32).offset(feature as isize) > 0 {
                isolate::Isolate::count_usage(isolate, UseCounterFeature::use_counter_feature(feature as u32));
            }
        }
        if Scanner::found_html_comment(&raw const (*this).scanner) {
            isolate::Isolate::count_usage(isolate, UseCounterFeature::HtmlComment);
            if Script::line_offset(script.arrow().arrow().arrow()) == 0
                && Script::column_offset(script.arrow().arrow().arrow()) == 0
            {
                isolate::Isolate::count_usage(isolate, UseCounterFeature::HtmlCommentInExternalScript);
            }
        }
        if Scanner::saw_magic_comment_compile_hints_all(&raw const (*this).scanner) {
            isolate::Isolate::count_usage(isolate, UseCounterFeature::CompileHintsMagicAll);
        }
        if Scanner::saw_source_mapping_url_magic_comment_at_sign(&raw const (*this).scanner) {
            isolate::Isolate::count_usage(isolate, UseCounterFeature::SourceMappingUrlMagicCommentAtSign);
        }
    }

    pub unsafe fn update_statistics_script(
        this: *mut Self,
        script: DirectHandle<Script>,
        use_counts: *mut SmallVector<UseCounterFeature, 8>,
        preparse_skipped: *mut i32,
    ) {
        // Move statistics to Isolate.
        for feature in 0..UseCounterFeature::UseCounterFeatureCount as i32 {
            if *(&raw mut (*this).use_counts as *mut i32).offset(feature as isize) > 0 {
                <SmallVector<UseCounterFeature, 8>>::emplace_back(
                    use_counts,
                    &mut UseCounterFeature::use_counter_feature(feature as u32),
                );
            }
        }
        if Scanner::found_html_comment(&raw const (*this).scanner) {
            <SmallVector<UseCounterFeature, 8>>::emplace_back(use_counts, &mut UseCounterFeature::HtmlComment);
            if Script::line_offset(script.arrow().arrow().arrow()) == 0
                && Script::column_offset(script.arrow().arrow().arrow()) == 0
            {
                <SmallVector<UseCounterFeature, 8>>::emplace_back(
                    use_counts,
                    &mut UseCounterFeature::HtmlCommentInExternalScript,
                );
            }
        }
        if Scanner::saw_magic_comment_compile_hints_all(&raw const (*this).scanner) {
            <SmallVector<UseCounterFeature, 8>>::emplace_back(use_counts, &mut UseCounterFeature::CompileHintsMagicAll);
        }
        if Scanner::saw_source_mapping_url_magic_comment_at_sign(&raw const (*this).scanner) {
            <SmallVector<UseCounterFeature, 8>>::emplace_back(
                use_counts,
                &mut UseCounterFeature::SourceMappingUrlMagicCommentAtSign,
            );
        }
        *preparse_skipped = (*this).total_preparse_skipped;
    }

    /// Sets the literal on |info| if parsing succeeded.
    pub unsafe fn parse_on_background(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        info: *mut ParseInfo,
        script: DirectHandle<Script>,
        start_position: i32,
        end_position: i32,
        function_literal_id: i32,
    ) {
        (*this).base.parsing_on_main_thread = false;
        let mut result: *mut FunctionLiteral = std::ptr::null_mut::<FunctionLiteral>();
        // We can park the isolate while parsing, it doesn't need to allocate or
        // access the main thread.
        let eval_from_position: i32 = if (*ParserBaseParser::flags(this as *const ParserBaseParser)).is_toplevel() {
            Script::eval_from_position(script.arrow().arrow().arrow())
        } else {
            0
        };
        LocalIsolate::park_if_on_background_and_execute::<ParseOnBackgroundClosure>(
            isolate,
            ParseOnBackgroundClosure {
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
        Self::post_process_parse_result::<LocalIsolate, LocalFactory>(this, isolate, info, result);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseOnBackgroundClosure {
    pub this_: *mut Parser,
    pub start_position: i32,
    pub end_position: i32,
    pub function_literal_id: i32,
    pub info: *mut ParseInfo,
    pub eval_from_position: i32,
    pub result: *mut *mut FunctionLiteral,
}

impl ParseOnBackgroundClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        Scanner::initialize(&raw mut (*(*this).this_).scanner);
        // When streaming, we don't know the length of the source until we have
        // parsed it. The raw data can be UTF-8, so we wouldn't know the source
        // length until we have decoded it anyway even if we knew the raw data
        // length (which we don't). We work around this by storing all the scopes
        // which need their end position set at the end of the script (the top scope
        // and possible eval scopes) and set their end position after we know the
        // script length.
        if (*ParserBaseParser::flags((*this).this_ as *const ParserBaseParser)).is_toplevel() {
            *(*this).result = Parser::do_parse_program(
                (*this).this_,
                /* isolate = */ std::ptr::null_mut::<isolate::Isolate>(),
                (*this).info,
                (*this).eval_from_position,
            );
        } else {
            rt::scoped!(optional_2<HeritageParsingScope, OptionalMoveBaseHeritageParsingScope>, heritage = optional_2::<HeritageParsingScope, OptionalMoveBaseHeritageParsingScope>::new());
            if (*ParserBaseParser::flags((*this).this_ as *const ParserBaseParser))
                .private_name_lookup_skips_outer_class()
                && Scope::is_class_scope((*(*this).this_).base.original_scope)
            {
                // If the function skips the outer class and the outer scope is a class,
                // the function is in heritage position. Otherwise the function scope's
                // skip bit will be correctly inherited from the outer scope.
                optional_2::<HeritageParsingScope, OptionalMoveBaseHeritageParsingScope>::emplace::<ClassScope>(
                    &raw mut heritage,
                    &mut Scope::as_class_scope((*(*this).this_).base.original_scope),
                );
            }
            *(*this).result = Parser::do_parse_function(
                (*this).this_,
                /* isolate = */ std::ptr::null_mut::<isolate::Isolate>(),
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
        maybe_process_source_ranges(
            (*this).info,
            *(*this).result as *mut Expression,
            (*(*this).this_).base.stack_limit,
        );
    }
}

impl Call_2 for ParseOnBackgroundClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) { ParseOnBackgroundClosure::call(this) }
}

impl Parser {
    pub unsafe fn open_template_literal(this: *mut Self, pos: i32) -> *mut ParserTemplateLiteral {
        Zone::make::<ParserTemplateLiteral>(
            ParserBaseParser::zone(this as *const ParserBaseParser),
            ParserTemplateLiteral::new(ParserBaseParser::zone(this as *const ParserBaseParser), pos),
        )
    }

    /// "should_cook" means that the span can be "cooked": in tagged template
    /// literals, both the raw and "cooked" representations are available to user
    /// code ("cooked" meaning that escape sequences are converted to their
    /// interpreted values). Invalid escape sequences cause the cooked span
    /// to be represented by undefined, instead of being a syntax error.
    /// "tail" indicates that this span is the last in the literal.
    pub unsafe fn add_template_span(
        this: *mut Self,
        state: *mut *mut ParserTemplateLiteral,
        should_cook: bool,
        tail: bool,
    ) {
        let end = (*Scanner::location(ParserBaseParser::scanner(this as *const ParserBaseParser)))
            .end_pos
            .wrapping_sub(if tail { 1 } else { 2 });
        let raw = Scanner::current_raw_symbol(
            ParserBaseParser::scanner(this as *const ParserBaseParser),
            ParserBaseParser::ast_value_factory(this as *const ParserBaseParser),
        );
        if should_cook {
            let cooked = Scanner::current_symbol(
                ParserBaseParser::scanner(this as *const ParserBaseParser),
                ParserBaseParser::ast_value_factory(this as *const ParserBaseParser),
            );
            ParserTemplateLiteral::add_template_span(
                *state,
                cooked,
                raw,
                end,
                ParserBaseParser::zone(this as *const ParserBaseParser),
            );
        } else {
            ParserTemplateLiteral::add_template_span(
                *state,
                std::ptr::null::<AstRawString>(),
                raw,
                end,
                ParserBaseParser::zone(this as *const ParserBaseParser),
            );
        }
    }

    pub unsafe fn add_template_expression(
        this: *mut Self,
        state: *mut *mut ParserTemplateLiteral,
        expression: *mut Expression,
    ) {
        ParserTemplateLiteral::add_expression(
            *state,
            expression,
            ParserBaseParser::zone(this as *const ParserBaseParser),
        );
    }

    pub unsafe fn close_template_literal(
        this: *mut Self,
        state: *mut *mut ParserTemplateLiteral,
        start: i32,
        tag: *mut Expression,
    ) -> *mut Expression {
        let lit = *state;
        let pos = ParserTemplateLiteral::position(lit);
        let cooked_strings = ParserTemplateLiteral::cooked(lit);
        let raw_strings = ParserTemplateLiteral::raw(lit);
        let expressions = ParserTemplateLiteral::expressions(lit);
        if tag.is_null() {
            if ZoneList::<*const AstRawString>::length(cooked_strings) == 1 {
                return AstNodeFactory::new_string_literal(
                    ParserBaseParser::factory(this as *mut ParserBaseParser),
                    *ZoneList::<*const AstRawString>::first(cooked_strings),
                    pos,
                ) as *mut Expression;
            }
            AstNodeFactory::new_template_literal(
                ParserBaseParser::factory(this as *mut ParserBaseParser),
                cooked_strings,
                expressions,
                pos,
            ) as *mut Expression
        } else {
            // GetTemplateObject
            let template_object = AstNodeFactory::new_get_template_object(
                ParserBaseParser::factory(this as *mut ParserBaseParser),
                cooked_strings,
                raw_strings,
                pos,
            ) as *mut Expression;
            // Call TagFn
            rt::scoped!(
                ScopedList<*mut Expression>,
                call_args =
                    <ScopedList<*mut Expression>>::new(ParserBaseParser::pointer_buffer(this as *mut ParserBaseParser))
            );
            <ScopedList<*mut Expression>>::add(&raw mut call_args, template_object);
            <ScopedList<*mut Expression>>::add_all(
                &raw mut call_args,
                ZoneList::<*mut Expression>::to_const_vector(expressions),
            );
            &raw mut (*AstNodeFactory::new_tagged_template(
                ParserBaseParser::factory(this as *mut ParserBaseParser),
                tag,
                &raw const call_args,
                pos,
            ))
            .base
            .base
        }
    }
}

pub trait SetLanguageMode: Sized {
    unsafe fn set_language_mode(this: *mut Self, scope: *mut Scope, mode: LanguageMode);
}

impl Parser {
    pub unsafe fn set_language_mode(this: *mut Self, scope: *mut Scope, mode: LanguageMode) {
        let mut feature = UseCounterFeature::UseAsm;
        if is_sloppy(mode) {
            feature = UseCounterFeature::SloppyMode;
        } else if is_strict(mode) {
            feature = UseCounterFeature::StrictMode;
        } else {
            unreachable!();
        }
        let p = (&raw mut (*this).use_counts as *mut i32).offset(feature as isize);
        *p = (*p).wrapping_add(1);
        Scope::set_language_mode(scope, mode);
    }
}

impl SetLanguageMode for Parser {
    #[inline(always)]
    unsafe fn set_language_mode(this: *mut Self, scope: *mut Scope, mode: LanguageMode) {
        Parser::set_language_mode(this, scope, mode)
    }
}

impl Parser {
    pub unsafe fn expression_list_to_expression(
        this: *mut Self,
        args: *const ScopedList<*mut Expression>,
    ) -> *mut Expression {
        let expr = *<ScopedList<*mut Expression>>::at(args, 0);
        if <ScopedList<*mut Expression>>::length(args) == 1 {
            return expr;
        }
        if <ScopedList<*mut Expression>>::length(args) == 2 {
            return AstNodeFactory::new_binary_operation(
                ParserBaseParser::factory(this as *mut ParserBaseParser),
                TokenValue::Comma,
                expr,
                *<ScopedList<*mut Expression>>::at(args, 1),
                (**<ScopedList<*mut Expression>>::at(args, 1)).base.position(),
            ) as *mut Expression;
        }
        let result = AstNodeFactory::new_nary_operation(
            ParserBaseParser::factory(this as *mut ParserBaseParser),
            TokenValue::Comma,
            expr,
            <ScopedList<*mut Expression>>::length(args).wrapping_sub(1) as usize,
        );
        let mut i: i32 = 1;
        while i < <ScopedList<*mut Expression>>::length(args) {
            NaryOperation::add_subsequent(
                result,
                *<ScopedList<*mut Expression>>::at(args, i),
                (**<ScopedList<*mut Expression>>::at(args, i)).base.position(),
            );
            i += 1;
        }
        result as *mut Expression
    }

    pub unsafe fn set_function_name_from_property_name(
        this: *mut Self,
        property: *mut LiteralProperty,
        mut name: *const AstRawString,
        mut prefix: *const AstRawString,
    ) {
        if ParserBaseParser::has_error(this as *const ParserBaseParser) {
            return;
        }
        // Ensure that the function we are going to create has shared name iff
        // we are not going to set it later.
        if LiteralProperty::needs_set_function_name(property) {
            name = std::ptr::null::<AstRawString>();
            prefix = std::ptr::null::<AstRawString>();
        } else {
            // If the property value is an anonymous function or an anonymous class or
            // a concise method or an accessor function which doesn't require the name
            // to be set then the shared name must be provided.
        }
        let value = (*property).value();
        Self::set_function_name(this, value, name, prefix);
    }

    pub unsafe fn set_function_name_from_property_name_object_literal_property(
        this: *mut Self,
        property: *mut ObjectLiteralProperty,
        name: *const AstRawString,
        prefix: *const AstRawString,
    ) {
        // Ignore "__proto__" as a name when it's being used to set the [[Prototype]]
        // of an object literal.
        // See
        // https://tc39.es/ecma262/#sec-__proto__-property-names-in-object-initializers.
        if ObjectLiteralProperty::is_prototype(property) || ParserBaseParser::has_error(this as *const ParserBaseParser)
        {
            return;
        }
        Self::set_function_name_from_property_name(this, property as *mut LiteralProperty, name, prefix);
    }

    pub unsafe fn set_function_name_from_identifier_ref(
        this: *mut Self,
        value: *mut Expression,
        identifier: *mut Expression,
    ) {
        if !(*identifier).base.is_variable_proxy() {
            return;
        }
        // IsIdentifierRef of parenthesized expressions is false.
        if (*identifier).is_parenthesized() {
            return;
        }
        Self::set_function_name(
            this,
            value,
            VariableProxy::raw_name(AstNode::as_variable_proxy(identifier as *mut AstNode)),
            std::ptr::null::<AstRawString>(),
        );
    }

    pub unsafe fn set_function_name(
        this: *mut Self,
        value: *mut Expression,
        name: *const AstRawString,
        prefix: *const AstRawString,
    ) {
        if !Expression::is_anonymous_function_definition(value)
            && !Expression::is_concise_method_definition(value)
            && !Expression::is_accessor_function_definition(value)
        {
            return;
        }
        let mut function = AstNode::as_function_literal(value as *mut AstNode);
        if (*value).base.is_class_literal() {
            function = ClassLiteral::constructor(AstNode::as_class_literal(value as *mut AstNode));
        }
        if !function.is_null() {
            let mut cons_name: *mut AstConsString = std::ptr::null_mut::<AstConsString>();
            if !name.is_null() {
                if !prefix.is_null() {
                    cons_name = AstValueFactory::new_cons_string_with_str1(
                        ParserBaseParser::ast_value_factory(this as *const ParserBaseParser),
                        prefix,
                        name,
                    );
                } else {
                    cons_name = AstValueFactory::new_cons_string_with_str(
                        ParserBaseParser::ast_value_factory(this as *const ParserBaseParser),
                        name,
                    );
                }
            }
            FunctionLiteral::set_raw_name(function, cons_name);
        }
    }
}
