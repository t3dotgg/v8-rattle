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
use crate::lib::memory::{DefaultDeleteArray, SandboxChars, UniquePtrArray, allocator};
use crate::lib::optional::OptionalHeritageParsingScope;
use crate::lib::set::SetVariable;
use crate::lib::string::string;
use crate::lib::tree::ne_tree_const_iterator;
use crate::lib::utility::{make_pair, pair};
use crate::lib::vector::{VectorVariable, vector};
use crate::src::ast::ast::{
    AstNodeFactory, AutoAccessorInfo, BinaryOperation, BindingMode, Block, BreakableStatement, CaseClause,
    ClassLiteralProperty, ClassLiteralPropertyKind, ClassLiteralStaticElement, ConditionalChain, Declaration,
    EagerCompileHint, Expression, ExpressionStatement, ForStatement, FunctionLiteral, IterationStatement,
    LiteralProperty, NaryOperation, ObjectLiteral, ObjectLiteralProperty, OnAbruptResume, ParameterFlag,
    ReturnStatement, Statement, SuperCallReference, SwitchStatement, ThisExpression, TryCatchStatement,
    TryFinallyStatement, UnresolvedNext, VariableProxy,
};
use crate::src::ast::ast_function_literal_id_reindexer::{AllowReindexScope, AstFunctionLiteralIdReindexer};
use crate::src::ast::ast_source_ranges::{
    BinaryOperationSourceRanges, BlockSourceRanges, CaseClauseSourceRanges, ConditionalChainSourceRanges,
    ConditionalSourceRanges, ExpressionSourceRanges, FunctionLiteralSourceRanges, IfStatementSourceRanges,
    IterationStatementSourceRanges, JumpStatementSourceRanges, NaryOperationSourceRanges, SourceRange, SourceRangeKind,
    SourceRangeMap, SuspendSourceRanges, SwitchStatementSourceRanges, ThrowSourceRanges, TryCatchStatementSourceRanges,
    TryFinallyStatementSourceRanges,
};
use crate::src::ast::ast_value_factory::{AstBigInt, AstConsString, AstRawString, AstValueFactory, Internalize};
use crate::src::ast::scopes::{
    ClassScope, DeclarationScope, DeserializationMode, FreeVariables, FreeVariablesReference, PrivateNameScopeIterator,
    Scope,
};
use crate::src::ast::source_range_ast_visitor::SourceRangeAstVisitor;
use crate::src::ast::variables::Variable;
use crate::src::base::logging::{check, check_3, check_eq, check_not_null, unreachable};
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::pointer_with_payload::PointerWithPayload;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::InferName;
use crate::src::base::threaded_list::{ThreadedListBase, ThreadedListBaseIterator, ThreadedListTraits};
use crate::src::base::vector::{Vector, array_vector, one_byte_vector_with_length};
use crate::src::common::globals::{
    AllocationType, FUNCTION_LITERAL_ID_TOP_LEVEL, InitializationFlag, IsStaticFlag, LanguageMode, NO_SOURCE_POSITION,
    ParseRestriction, RELAXED_LOAD, REPLMode, VariableKind, VariableMode, is_lexical_variable_mode, is_sloppy,
    is_strict, kJSArgcReceiverSlots,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::common::scoped_modification::ScopedModification;
use crate::src::copies::base::overflowing_math::{divide_f64, shl_with_wraparound_i32};
use crate::src::copies::base::small_vector::INLINE_SIZE_8;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle_2, direct_handle_tagged, handle};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::parked_scope::UnparkedScopeIfOnBackground;
use crate::src::numbers::conversions::{
    bigint_literal_to_decimal, double_to_int32, double_to_string_view, double_to_uint32,
};
use crate::src::numbers::ieee754::pow;
use crate::src::objects::casting::cast;
use crate::src::objects::code::Code;
use crate::src::objects::fixed_array::FixedArray;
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
use crate::src::objects::string::{SharedStringAccessGuardIfNeeded, String};
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedUnion};
use crate::src::objects::union::Union;
use crate::src::parsing::expression_scope::{
    ExpressionParsingScope, ExpressionScopeScopeType, ParameterDeclarationParsingScope,
};
use crate::src::parsing::func_name_inferrer::FuncNameInferrer;
use crate::src::parsing::import_attributes::ImportAttributes;
use crate::src::parsing::parallel_preparser::{ParallelPreparser, PreparsedFunctionStart};
use crate::src::parsing::parse_info::ParseInfo;
use crate::src::parsing::parser_base::{
    CatchInfo, ClassInfoParser, DeclarationParsingResult, DeclarationParsingResultDeclaration, ForInfo,
    FormalParametersBase, FunctionBodyType, FunctionNameValidity, FunctionParsingScope, ParameterParsingScope,
    ParserBaseBlockState, ParserBaseFunctionState, ParserBaseParser, VariableDeclarationContext,
};
use crate::src::parsing::preparse_data::{ConsumedPreparseData, ProducedPreparseData};
use crate::src::parsing::preparser::{PreParseResult, PreParser};
use crate::src::parsing::rewriter::Rewriter;
use crate::src::parsing::scanner::{BookmarkScope, DebugMagicCommentLocations, Scanner, ScannerLocation};
use crate::src::parsing::token::{Token, TokenValue};
use crate::src::runtime::runtime::{FunctionId, Runtime, RuntimeFunction};
use crate::src::sandbox::check::sbxcheck_le;
use crate::src::strings::unicode::Utf16;
use crate::src::utils::scoped_list::ScopedList;
use crate::src::utils::utils::{arithmetic_shift_right, modulo};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::SmallZoneVector;
use crate::src::zone::zone_list::ZoneList;
use crate::third_party::libc__::src::src::string::to_string;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    src::ast::ast::ObjectLiteralPropertyKind, src::common::globals::ScopeType,
    src::common::globals::is_immutable_lexical_or_private_variable_mode,
    src::objects::function_kind::is_async_generator_function,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParserFormalParameters {
    pub base: FormalParametersBase,
    pub params: ThreadedListBase<ParserFormalParametersParameter, ThreadedListTraits<ParserFormalParametersParameter>>,
    pub duplicate_loc: ScannerLocation,
    pub strict_error_loc: ScannerLocation,
    pub strict_error_message: MessageTemplate,
}

rt::derives!(ParserFormalParameters, base: FormalParametersBase);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParserFormalParametersParameter {
    pub initializer_and_is_rest: PointerWithPayload<Expression, bool, 1>,
    pub pattern: Ptr<Expression>,
    pub position: i32,
    pub initializer_end_position: i32,
    pub next_parameter: Ptr<ParserFormalParametersParameter>,
}

impl ParserFormalParametersParameter {
    #[inline]
    pub unsafe fn new(
        pattern: Ptr<Expression>,
        initializer: Ptr<Expression>,
        position: i32,
        initializer_end_position: i32,
        is_rest: bool,
    ) -> Self {
        Self {
            initializer_and_is_rest: PointerWithPayload::with_pointer_and_payload(initializer, is_rest),
            pattern,
            position,
            initializer_end_position,
            next_parameter: Ptr::null(),
        }
    }

    #[inline]
    pub unsafe fn initializer(&self) -> Ptr<Expression> {
        self.initializer_and_is_rest
            .get_pointer::<Expression, { PointerWithPayload::<Expression, bool, 1>::POINTER_MASK }>()
    }

    #[inline]
    pub unsafe fn is_rest(&self) -> bool { self.initializer_and_is_rest.get_payload() }

    #[inline]
    // DCHECK(is_simple());
    pub unsafe fn name(&self) -> Ptr<AstRawString> { self.pattern.as_variable_proxy_mut().raw_name() }

    #[inline]
    pub unsafe fn next(&self) -> Ptr<Ptr<Self>> { self.next_parameter.p() }
}

impl ParserFormalParameters {
    #[inline]
    pub unsafe fn set_strict_parameter_error(&self, loc: Ptr<ScannerLocation>, message: MessageTemplate) {
        if self.strict_error_loc.is_valid() {
            return;
        }
        self.m().strict_error_loc = *loc;
        self.m().strict_error_message = message;
    }

    #[inline]
    pub unsafe fn has_duplicate(&self) -> bool { self.duplicate_loc.is_valid() }

    #[inline]
    pub unsafe fn construct(&self, scope: Ptr<DeclarationScope>) {
        *self.p().cast::<FormalParametersBase>().m() = FormalParametersBase::new(scope);
        self.params.construct();
        self.m().duplicate_loc = ScannerLocation::invalid();
        self.m().strict_error_loc = ScannerLocation::invalid();
        self.m().strict_error_message = MessageTemplate::None;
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
    pub local_isolate: Ptr<LocalIsolate>,
    pub info: Ptr<ParseInfo>,
    pub scanner: Scanner,
    pub preparser_zone: Zone,
    pub reusable_preparser: Ptr<PreParser>,
    pub mode: ParserMode,
    pub maybe_wrapped_arguments: MaybeHandle<FixedArray>,
    pub source_range_map: Ptr<SourceRangeMap>,
    pub compile_options: ScriptCompilerCompileOptions,
    /// For next_internal_namespace_export_name().
    pub number_of_named_namespace_exports: i32,
    /// Other information which will be stored in Parser and moved to Isolate after
    /// parsing.
    pub use_counts: [i32; UseCounterFeature::UseCounterFeatureCount as usize],
    pub total_preparse_skipped: i32,
    pub allow_lazy: bool,
    pub temp_zoned: bool,
    pub consumed_preparse_data: Ptr<ConsumedPreparseData>,
    /// Only while others work for it.
    pub parallel_preparser: Ptr<ParallelPreparser>,
    pub preparse_data_buffer: vector<u8, allocator<u8>>,
    /// If not NO_SOURCE_POSITION, indicates that the first function literal
    /// encountered is a dynamic function, see create_dynamic_function(). This field
    /// indicates the correct position of the ')' that closes the parameter list.
    /// After that ')' is encountered, this field is reset to NO_SOURCE_POSITION.
    pub parameters_end_pos: i32,
    pub parsing_dynamic_function_declaration: bool,
}

rt::derives!(Parser, base: ParserBaseParser);

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ParserMode {
    PARSE_LAZILY,
    PARSE_EAGERLY,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExportClauseData {
    pub export_name: Ptr<AstRawString>,
    pub local_name: Ptr<AstRawString>,
    pub location: ScannerLocation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamedImport {
    pub import_name: Ptr<AstRawString>,
    pub local_name: Ptr<AstRawString>,
    pub location: ScannerLocation,
}

impl NamedImport {
    #[inline]
    pub unsafe fn new(
        import_name: Ptr<AstRawString>,
        local_name: Ptr<AstRawString>,
        location: ScannerLocation,
    ) -> Self {
        Self { import_name, local_name, location }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParserTemplateLiteral {
    pub _empty: [u8; 8],
    pub cooked: ZoneList<Ptr<AstRawString>>,
    pub raw: ZoneList<Ptr<AstRawString>>,
    pub expressions: ZoneList<Ptr<Expression>>,
    pub pos: i32,
}

impl ParserTemplateLiteral {
    #[inline]
    pub unsafe fn new(zone: Ptr<Zone>, pos: i32) -> Self {
        Self {
            _empty: [0; 8],
            cooked: ZoneList::new(8, zone),
            raw: ZoneList::new(8, zone),
            expressions: ZoneList::new(8, zone),
            pos,
        }
    }

    #[inline]
    pub unsafe fn cooked(&self) -> Ptr<ZoneList<Ptr<AstRawString>>> { self.cooked.p() }

    #[inline]
    pub unsafe fn raw(&self) -> Ptr<ZoneList<Ptr<AstRawString>>> { self.raw.p() }

    #[inline]
    pub unsafe fn expressions(&self) -> Ptr<ZoneList<Ptr<Expression>>> { self.expressions.p() }

    #[inline]
    pub unsafe fn position(&self) -> i32 { self.pos }

    #[inline]
    pub unsafe fn add_template_span(
        &self,
        cooked: Ptr<AstRawString>,
        raw: Ptr<AstRawString>,
        end: i32,
        zone: Ptr<Zone>,
    ) {
        rt::dcheck!(!raw.is_null());
        self.cooked.add_2(cooked, zone);
        self.raw.add_2(raw, zone);
    }

    #[inline]
    pub unsafe fn add_expression(&self, expression: Ptr<Expression>, zone: Ptr<Zone>) {
        self.expressions.add_2(expression, zone);
    }
}

impl Parser {
    #[inline]
    pub unsafe fn destroy(&self) {
        if !self.reusable_preparser.is_null() {
            self.reusable_preparser.destroy();
            rt::operator_delete(self.reusable_preparser.cast::<rt::c_void>());
        }
        self.m().reusable_preparser = Ptr::null();
        self.preparse_data_buffer.destroy();
        self.preparser_zone.destroy();
        self.scanner.destroy();
        ParserBaseParser::destroy(self);
    }

    #[inline]
    pub unsafe fn debug_magic_comment_locations(&self) -> Ptr<DebugMagicCommentLocations> {
        self.scanner.debug_magic_comment_locations()
    }

    #[inline]
    pub unsafe fn allows_lazy_parsing_without_unresolved_variables(&self) -> bool {
        !self.maybe_parsing_arrowhead()
            && self.scope().allows_lazy_parsing_without_unresolved_variables(self.original_scope)
    }

    /// Classes that are parsed need a list of their methods.
    #[inline(always)]
    pub unsafe fn skip_methods_of_other_threads(max_count: i32, has_extends: bool) -> i32 { 0 }

    #[inline]
    pub unsafe fn parse_lazily(&self) -> bool { matches!(self.mode, ParserMode::PARSE_LAZILY) }

    #[inline]
    pub unsafe fn new_temporary(&self, name: Ptr<AstRawString>) -> Ptr<Variable> { self.scope().new_temporary(name) }

    #[inline]
    pub unsafe fn reusable_preparser(&self) -> Ptr<PreParser> {
        if self.reusable_preparser.is_null() {
            let p = rt::operator_new(size_of::<PreParser>()).cast::<PreParser>();
            p.construct(
                self.preparser_zone.p(),
                self.scanner.p(),
                self.stack_limit,
                self.ast_value_factory(),
                self.pending_error_handler_mut(),
                self.runtime_call_stats,
                self.v8_file_logger,
                *self.flags(),
                self.parsing_on_main_thread,
            );
            self.m().reusable_preparser = p;
            self.reusable_preparser.set_allow_eval_cache(self.allow_eval_cache());
            self.reusable_preparser.set_parallel_preparser(self.parallel_preparser);
            if self.has_module_in_scope_chain() {
                self.reusable_preparser.set_has_module_in_scope_chain();
            }
            self.preparse_data_buffer.reserve(128);
        }
        self.reusable_preparser
    }

    #[inline]
    pub unsafe fn identifier_equals(&self, identifier: Ptr<AstRawString>, other: Ptr<AstRawString>) -> bool {
        identifier == other
    }

    #[inline]
    pub unsafe fn has_checked_syntax(&self) -> bool { self.scope().get_declaration_scope().has_checked_syntax() }

    #[inline]
    pub unsafe fn initialize_object_literal(&self, object_literal: Ptr<ObjectLiteral>) -> Ptr<ObjectLiteral> {
        object_literal.calculate_emit_store(self.main_zone());
        object_literal
    }

    /// Helper functions for recursive descent.
    #[inline(always)]
    pub unsafe fn is_eval(&self, identifier: Ptr<AstRawString>) -> bool {
        identifier == self.ast_value_factory().eval_string()
    }

    #[inline(always)]
    pub unsafe fn is_arguments(&self, identifier: Ptr<AstRawString>) -> bool {
        identifier == self.ast_value_factory().arguments_string()
    }

    #[inline(always)]
    pub unsafe fn is_eval_or_arguments(&self, identifier: Ptr<AstRawString>) -> bool {
        self.is_eval(identifier) || self.is_arguments(identifier)
    }

    /// Returns true if the expression is of type "this.foo".
    #[inline(always)]
    pub unsafe fn is_this_property(expression: Ptr<Expression>) -> bool {
        rt::dcheck!(!expression.is_null());
        let property = expression.as_property();
        !property.is_null() && property.obj().is_this_expression()
    }

    /// Returns true if the expression is of type "obj.#foo" or "obj?.#foo".
    #[inline(always)]
    pub unsafe fn is_private_reference(expression: Ptr<Expression>) -> bool {
        rt::dcheck!(!expression.is_null());
        let mut property = expression.as_property();
        if expression.is_optional_chain() {
            let expr_inner = expression.as_optional_chain().expression();
            property = expr_inner.as_property();
        }
        !property.is_null() && property.is_private_reference()
    }

    /// This returns true if the expression is an identifier (wrapped
    /// inside a variable proxy).  We exclude the case of 'this', which
    /// has been converted to a variable proxy.
    #[inline(always)]
    pub unsafe fn is_identifier(expression: Ptr<Expression>) -> bool {
        let operand = expression.as_variable_proxy_mut();
        !operand.is_null() && !operand.is_new_target()
    }

    #[inline(always)]
    // DCHECK(is_identifier(expression));
    pub unsafe fn as_identifier(expression: Ptr<Expression>) -> Ptr<AstRawString> {
        expression.as_variable_proxy_mut().raw_name()
    }

    #[inline(always)]
    pub unsafe fn is_constructor(&self, identifier: Ptr<AstRawString>) -> bool {
        identifier == self.ast_value_factory().constructor_string()
    }

    #[inline(always)]
    pub unsafe fn is_boilerplate_property(property: Ptr<ObjectLiteralProperty>) -> bool { !property.is_prototype() }

    #[inline(always)]
    pub unsafe fn extension(&self) -> Ptr<Extension> { self.info.extension() }

    #[inline(always)]
    pub unsafe fn parsing_extension(&self) -> bool { !self.extension().is_null() }

    #[inline(always)]
    // DCHECK_NOT_NULL(expr);
    pub unsafe fn is_native(&self, expr: Ptr<Expression>) -> bool {
        expr.is_variable_proxy() && expr.as_variable_proxy_mut().raw_name() == self.ast_value_factory().native_string()
    }

    #[inline(always)]
    pub unsafe fn is_array_index(string: Ptr<AstRawString>, index: Ptr<u32>) -> bool { string.as_array_index(index) }

    /// Returns true if the statement is an expression statement containing
    /// a single string literal.  If a second argument is given, the literal
    /// is also compared with it and the result is true only if they are equal.
    #[inline(always)]
    pub unsafe fn is_string_literal(&self, statement: Ptr<Statement>, arg: Ptr<AstRawString>) -> bool {
        let e_stat = statement.as_expression_statement();
        if e_stat.is_null() {
            return false;
        }
        let literal = e_stat.expression().as_literal_mut();
        if literal.is_null() || !literal.is_raw_string() {
            return false;
        }
        arg.is_null() || literal.as_raw_string() == arg
    }

    #[inline(always)]
    pub unsafe fn get_default_strings(
        &self,
        default_string: Ptr<Ptr<AstRawString>>,
        dot_default_string: Ptr<Ptr<AstRawString>>,
    ) {
        *default_string.m() = self.ast_value_factory().default_string();
        *dot_default_string.m() = self.ast_value_factory().dot_default_string();
    }

    /// Functions for encapsulating the differences between parsing and preparsing;
    /// operations interleaved with the recursive descent.
    #[inline(always)]
    pub unsafe fn push_literal_name(&self, id: Ptr<AstRawString>) { self.fni.push_literal_name(id); }

    #[inline(always)]
    pub unsafe fn push_property_name(&self, expression: Ptr<Expression>) {
        if expression.is_property_name() {
            self.fni.push_literal_name(expression.as_literal_mut().as_raw_property_name());
        } else {
            self.fni.push_literal_name(self.ast_value_factory().computed_string());
        }
    }

    #[inline(always)]
    pub unsafe fn push_enclosing_name(&self, name: Ptr<AstRawString>) { self.fni.push_enclosing_name(name); }

    #[inline(always)]
    pub unsafe fn add_function_for_name_inference(&self, func_to_infer: Ptr<FunctionLiteral>) {
        self.fni.add_function(func_to_infer);
    }

    #[inline(always)]
    pub unsafe fn infer_function_name(&self) { self.fni.infer(); }

    /// Generate AST node that throws a reference_error with the given type.
    #[inline(always)]
    pub unsafe fn new_throw_reference_error(&self, message: MessageTemplate, pos: i32) -> Ptr<Expression> {
        self.new_throw_error(FunctionId::NewReferenceError, message, pos)
    }

    #[inline]
    pub unsafe fn get_raw_name_from_identifier(&self, arg: Ptr<AstRawString>) -> Ptr<AstRawString> { arg }

    #[inline]
    pub unsafe fn as_iteration_statement(&self, s: Ptr<BreakableStatement>) -> Ptr<IterationStatement> {
        s.as_iteration_statement()
    }

    #[inline]
    pub unsafe fn failure_expression(&self) -> Ptr<Expression> { self.factory().failure_expression().cast() }

    #[inline(always)]
    pub unsafe fn is_null<T: Copy>(subject: Ptr<T>) -> bool { subject.is_null() }

    /// Deserialize the scope chain prior to parsing in which the script is going
    /// to be executed. If the script is a top-level script, or the scope chain
    /// consists of only a native context, maybe_outer_scope_info should be an
    /// empty handle.
    ///
    /// This only deserializes the scope chain, but doesn't connect the scopes to
    /// their corresponding scope infos. Therefore, looking up variables in the
    /// deserialized scopes is not possible.
    pub unsafe fn deserialize_scope_chain<IsolateT: Copy>(
        &self,
        isolate: Ptr<IsolateT>,
        info: Ptr<ParseInfo>,
        maybe_outer_scope_info: MaybeDirectHandle<ScopeInfo>,
        mode: DeserializationMode,
        script: DirectHandle<Script>,
    ) where
        Scope: DeserializeScopeChain<IsolateT>,
    {
        self.initialize_empty_scope_chain(info);
        let mut outer_scope_info = <DirectHandle<ScopeInfo>>::new();
        if maybe_outer_scope_info.to_handle(outer_scope_info.p()) {
            // DCHECK_EQ(base::ThreadId::Current(), isolate->thread_id());
            let mut eval_from_script = script.deref();
            let mut eval_from_scope_info = <Tagged<ScopeInfo>>::new();
            if eval_from_script.has_eval_from_scope_info() {
                if info.flags().is_eval() {
                    // If we're compiling the eval string itself, we skip the script created
                    // for the eval script. This eval scope will be created by the parser as
                    // an unresolved scope.
                    eval_from_script =
                        cast::<Script, HeapObject, _, Tagged<Script>>(eval_from_script.eval_from_shared().script());
                }
                if eval_from_script.has_eval_from_scope_info() {
                    eval_from_scope_info =
                        cast::<ScopeInfo, Object, _, Tagged<ScopeInfo>>(eval_from_script.eval_from_scope_info());
                }
            }
            self.m().original_scope = <Scope as DeserializeScopeChain<IsolateT>>::deserialize_scope_chain(
                isolate,
                self.zone(),
                outer_scope_info.deref(),
                info.script_scope(),
                self.ast_value_factory(),
                mode,
                eval_from_script,
                eval_from_scope_info,
                info,
            );
            let receiver_scope = self.original_scope.get_receiver_scope();
            if receiver_scope.has_receiver_to_deserialize() {
                receiver_scope.deserialize_receiver(self.ast_value_factory());
            }
            if info.has_module_in_scope_chain() {
                self.set_has_module_in_scope_chain();
            }
        }
    }

    pub unsafe fn post_process_parse_result<IsolateT: Copy>(
        &self,
        isolate: Ptr<IsolateT>,
        info: Ptr<ParseInfo>,
        literal: Ptr<FunctionLiteral>,
    ) where
        AstRawString: Internalize<IsolateT>,
    {
        // DCHECK_NOT_NULL(literal);
        info.set_literal(literal);
        info.set_language_mode(literal.language_mode());
        if info.flags().is_eval() {
            info.set_allow_eval_cache(self.allow_eval_cache());
        }
        if self.flags().allow_heap_allocation() {
            info.ast_value_factory().internalize(isolate);
        }
        let scope = literal.scope().as_declaration_scope_mut();
        // Top-level variables in a script can be accessed by other scripts.
        if scope.is_script_scope() {
            let range = scope.locals();
            let begin = range.begin_mut();
            let end = range.end_mut();
            while !begin.eq(end) {
                let var = *begin.deref();
                var.set_is_used();
                if !matches!(var.mode(), VariableMode::Const) || self.flags().is_repl_mode() {
                    var.set_maybe_assigned_2();
                }
                begin.inc();
            }
        }
        let mut has_stack_overflow = false;
        if !Rewriter::rewrite(info, has_stack_overflow.p()) || !DeclarationScope::analyze(info) {
            // Null out the literal to indicate that something failed.
            info.set_literal(Ptr::null());
            if has_stack_overflow {
                // Propagate stack overflow state from Rewriter to parser.
                self.set_stack_overflow();
            }
        }
    }

    #[inline(always)]
    pub unsafe fn is_iteration_statement(subject: Ptr<Statement>) -> bool {
        !subject.as_iteration_statement().is_null()
    }

    /// Non-null empty string.
    #[inline(always)]
    pub unsafe fn empty_identifier_string(&self) -> Ptr<AstRawString> { self.ast_value_factory().empty_string() }

    #[inline(always)]
    // DCHECK_NOT_NULL(subject);
    pub unsafe fn is_empty_identifier(&self, subject: Ptr<AstRawString>) -> bool { subject.is_empty() }

    /// Producing data during the recursive descent.
    #[inline(always)]
    pub unsafe fn get_symbol(&self) -> Ptr<AstRawString> {
        let result = self.scanner().current_symbol(self.ast_value_factory());
        rt::dcheck!(!result.is_null());
        result
    }

    #[inline(always)]
    pub unsafe fn get_identifier(&self) -> Ptr<AstRawString> { self.get_symbol() }

    #[inline(always)]
    pub unsafe fn get_number_as_symbol(&self) -> Ptr<AstRawString> {
        let double_value = self.scanner().double_value();
        rt::local!(array, [i8; 100]);
        let string = double_to_string_view(double_value, array_vector(array));
        self.ast_value_factory().get_one_byte_string(one_byte_vector_with_length(string.data(), string.length()))
    }

    #[inline]
    pub unsafe fn this_expression(&self) -> Ptr<ThisExpression> {
        self.use_this();
        self.factory().this_expression()
    }

    #[inline]
    pub unsafe fn new_this_expression(&self, pos: i32) -> Ptr<ThisExpression> {
        self.use_this();
        self.factory().new_this_expression(pos)
    }

    #[inline(always)]
    pub unsafe fn expression_from_private_name(
        &self,
        private_name_scope: Ptr<PrivateNameScopeIterator>,
        name: Ptr<AstRawString>,
        start_position: i32,
    ) -> Ptr<VariableProxy> {
        let proxy = self.factory().ast_node_factory().new_variable_proxy_ast_raw_string(
            name,
            VariableKind::NORMAL_VARIABLE,
            start_position,
        );
        private_name_scope.add_unresolved_private_name(proxy);
        proxy
    }

    #[inline(always)]
    pub unsafe fn expression_from_identifier(
        &self,
        name: Ptr<AstRawString>,
        start_position: i32,
        infer: InferName,
    ) -> Ptr<VariableProxy> {
        if *infer.to_ref() {
            self.fni.push_variable_name(name);
        }
        self.expression_scope()
            .new_variable::<FuncNameInferrer, AstNodeFactory, ParserFormalParameters, Ptr<BreakableStatement>>(
                name,
                start_position,
            )
    }

    #[inline(always)]
    pub unsafe fn declare_identifier(&self, name: Ptr<AstRawString>, start_position: i32) {
        self.expression_scope().declare(name, start_position);
    }

    #[inline(always)]
    pub unsafe fn declare_catch_variable_name(&self, scope: Ptr<Scope>, name: Ptr<AstRawString>) -> Ptr<Variable> {
        scope.declare_catch_variable_name(name)
    }

    #[inline(always)]
    pub unsafe fn new_class_property_list(&self, size: i32) -> Ptr<ZoneList<Ptr<ClassLiteralProperty>>> {
        self.zone().make(ZoneList::<Ptr<ClassLiteralProperty>>::new(size, self.zone()))
    }

    #[inline(always)]
    pub unsafe fn new_class_static_element_list(&self, size: i32) -> Ptr<ZoneList<Ptr<ClassLiteralStaticElement>>> {
        self.zone().make(ZoneList::<Ptr<ClassLiteralStaticElement>>::new(size, self.zone()))
    }

    #[inline(always)]
    pub unsafe fn new_throw_statement(&self, exception: Ptr<Expression>, pos: i32) -> Ptr<Statement> {
        self.factory().new_expression_statement(self.factory().new_throw(exception, pos).cast(), pos).cast()
    }

    #[inline(always)]
    pub unsafe fn add_formal_parameter(
        &self,
        parameters: Ptr<ParserFormalParameters>,
        pattern: Ptr<Expression>,
        initializer: Ptr<Expression>,
        initializer_end_position: i32,
        is_rest: bool,
    ) {
        parameters.update_arity_and_function_length(!initializer.is_null(), is_rest);
        let parameter = parameters.scope.zone().make(ParserFormalParametersParameter::new(
            pattern,
            initializer,
            self.scanner().location().beg_pos,
            initializer_end_position,
            is_rest,
        ));
        parameters.params.add(parameter);
    }

    #[inline(always)]
    pub unsafe fn declare_formal_parameters(&self, parameters: Ptr<ParserFormalParameters>) {
        let is_simple = parameters.is_simple;
        let scope = parameters.scope;
        if !is_simple {
            scope.make_parameters_non_simple();
        }
        let begin = parameters.params.begin_mut();
        let end = parameters.params.end_mut();
        while !begin.eq(end) {
            let parameter = *begin.deref();
            let is_optional = !parameter.initializer().is_null();
            // If the parameter list is simple, declare the parameters normally with
            // their names. If the parameter list is not simple, declare a temporary
            // for each parameter - the corresponding named variable is declared by
            // build_parameter_initialization_block.
            scope.declare_parameter(
                if is_simple { parameter.name() } else { self.ast_value_factory().empty_string() },
                if is_simple { VariableMode::Var } else { VariableMode::Temporary },
                is_optional,
                parameter.is_rest(),
                self.ast_value_factory(),
                parameter.position,
            );
            begin.inc();
        }
    }

    #[inline(always)]
    pub unsafe fn count_usage(&self, feature: UseCounterFeature) {
        let p = self.use_counts.p().cast::<i32>().offset(feature as isize);
        *p.m() = (*p).wrapping_add(1);
    }

    /// Returns true iff we're parsing the first function literal during
    /// create_dynamic_function().
    #[inline(always)]
    pub unsafe fn parsing_dynamic_function_declaration(&self) -> bool { self.parsing_dynamic_function_declaration }

    #[inline(always)]
    pub unsafe fn convert_binary_to_nary_operation_source_range(
        &self,
        binary_op: Ptr<BinaryOperation>,
        nary_op: Ptr<NaryOperation>,
    ) {
        if self.source_range_map.is_null() {
            return;
        }
        rt::dcheck!(self.source_range_map.find(nary_op.cast()).is_null());
        let ranges = self.source_range_map.find(binary_op.cast()).cast::<BinaryOperationSourceRanges>();
        if ranges.is_null() {
            return;
        }
        let range = ranges.get_range(SourceRangeKind::Right);
        self.source_range_map
            .insert_nary_operation(nary_op, self.zone().make(NaryOperationSourceRanges::new(self.zone(), range.p())));
    }

    #[inline(always)]
    pub unsafe fn append_nary_operation_source_range(&self, node: Ptr<NaryOperation>, range: Ptr<SourceRange>) {
        if self.source_range_map.is_null() {
            return;
        }
        let ranges = self.source_range_map.find(node.cast()).cast::<NaryOperationSourceRanges>();
        if ranges.is_null() {
            return;
        }
        ranges.add_range(range);
        // DCHECK_EQ(node->subsequent_length(), ranges->range_count());
    }

    #[inline(always)]
    pub unsafe fn record_block_source_range(&self, node: Ptr<Block>, continuation_position: i32) {
        if self.source_range_map.is_null() {
            return;
        }
        self.source_range_map.insert(node, self.zone().make(BlockSourceRanges::new(continuation_position)));
    }

    #[inline(always)]
    pub unsafe fn record_case_clause_source_range(&self, node: Ptr<CaseClause>, body_range: Ptr<SourceRange>) {
        if self.source_range_map.is_null() {
            return;
        }
        self.source_range_map.insert_case_clause(node, self.zone().make(CaseClauseSourceRanges::new(*body_range)));
    }

    #[inline(always)]
    pub unsafe fn append_conditional_chain_source_range(&self, node: Ptr<ConditionalChain>, range: Ptr<SourceRange>) {
        if self.source_range_map.is_null() {
            return;
        }
        let mut ranges = self.source_range_map.find(node.cast()).cast::<ConditionalChainSourceRanges>();
        if ranges.is_null() {
            self.source_range_map
                .insert_conditional_chain(node, self.zone().make(ConditionalChainSourceRanges::new(self.zone())));
        }
        ranges = self.source_range_map.find(node.cast()).cast();
        if ranges.is_null() {
            return;
        }
        ranges.add_then_ranges(range);
        // DCHECK_EQ(node->conditional_chain_length(), ranges->range_count());
    }

    #[inline(always)]
    pub unsafe fn append_conditional_chain_else_source_range(
        &self,
        node: Ptr<ConditionalChain>,
        range: Ptr<SourceRange>,
    ) {
        if self.source_range_map.is_null() {
            return;
        }
        let ranges = self.source_range_map.find(node.cast()).cast::<ConditionalChainSourceRanges>();
        if ranges.is_null() {
            return;
        }
        ranges.add_else_range(range);
    }

    #[inline(always)]
    pub unsafe fn record_conditional_source_range(
        &self,
        node: Ptr<Expression>,
        then_range: Ptr<SourceRange>,
        else_range: Ptr<SourceRange>,
    ) {
        if self.source_range_map.is_null() {
            return;
        }
        self.source_range_map.insert_conditional(
            node.as_conditional(),
            self.zone().make(ConditionalSourceRanges::new(*then_range, *else_range)),
        );
    }

    #[inline(always)]
    pub unsafe fn record_function_literal_source_range(&self, node: Ptr<FunctionLiteral>) {
        if self.source_range_map.is_null() {
            return;
        }
        self.source_range_map.insert_function_literal(node, self.zone().make(FunctionLiteralSourceRanges::new()));
    }

    #[inline(always)]
    pub unsafe fn record_binary_operation_source_range(&self, node: Ptr<Expression>, right_range: Ptr<SourceRange>) {
        if self.source_range_map.is_null() {
            return;
        }
        self.source_range_map.insert_binary_operation(
            node.as_binary_operation(),
            self.zone().make(BinaryOperationSourceRanges::new(*right_range)),
        );
    }

    #[inline(always)]
    pub unsafe fn record_jump_statement_source_range(&self, node: Ptr<Statement>, continuation_position: i32) {
        if self.source_range_map.is_null() {
            return;
        }
        self.source_range_map.insert_jump_statement(
            node.cast(),
            self.zone().make(JumpStatementSourceRanges::new(continuation_position)),
        );
    }

    #[inline(always)]
    pub unsafe fn record_if_statement_source_range(
        &self,
        node: Ptr<Statement>,
        then_range: Ptr<SourceRange>,
        else_range: Ptr<SourceRange>,
    ) {
        if self.source_range_map.is_null() {
            return;
        }
        self.source_range_map.insert_if_statement(
            node.as_if_statement(),
            self.zone().make(IfStatementSourceRanges::new(*then_range, *else_range)),
        );
    }

    #[inline(always)]
    pub unsafe fn record_iteration_statement_source_range(
        &self,
        node: Ptr<IterationStatement>,
        body_range: Ptr<SourceRange>,
    ) {
        if self.source_range_map.is_null() {
            return;
        }
        self.source_range_map
            .insert_iteration_statement(node, self.zone().make(IterationStatementSourceRanges::new(*body_range)));
    }

    /// Used to record source ranges of expressions associated with optional chain:
    #[inline(always)]
    pub unsafe fn record_expression_source_range(&self, node: Ptr<Expression>, right_range: Ptr<SourceRange>) {
        if self.source_range_map.is_null() {
            return;
        }
        self.source_range_map.insert_expression(node, self.zone().make(ExpressionSourceRanges::new(*right_range)));
    }

    #[inline(always)]
    pub unsafe fn record_suspend_source_range(&self, node: Ptr<Expression>, continuation_position: i32) {
        if self.source_range_map.is_null() {
            return;
        }
        self.source_range_map
            .insert_suspend(node.cast(), self.zone().make(SuspendSourceRanges::new(continuation_position)));
    }

    #[inline(always)]
    pub unsafe fn record_switch_statement_source_range(&self, node: Ptr<Statement>, continuation_position: i32) {
        if self.source_range_map.is_null() {
            return;
        }
        self.source_range_map.insert_switch_statement(
            node.as_switch_statement(),
            self.zone().make(SwitchStatementSourceRanges::new(continuation_position)),
        );
    }

    #[inline(always)]
    pub unsafe fn record_throw_source_range(&self, node: Ptr<Statement>, continuation_position: i32) {
        if self.source_range_map.is_null() {
            return;
        }
        let expr_stmt = node.cast::<ExpressionStatement>();
        let throw_expr = expr_stmt.expression().as_throw();
        self.source_range_map.insert_throw(throw_expr, self.zone().make(ThrowSourceRanges::new(continuation_position)));
    }

    #[inline(always)]
    pub unsafe fn record_try_catch_statement_source_range(
        &self,
        node: Ptr<TryCatchStatement>,
        body_range: Ptr<SourceRange>,
    ) {
        if self.source_range_map.is_null() {
            return;
        }
        self.source_range_map
            .insert_try_catch_statement(node, self.zone().make(TryCatchStatementSourceRanges::new(*body_range)));
    }

    #[inline(always)]
    pub unsafe fn record_try_finally_statement_source_range(
        &self,
        node: Ptr<TryFinallyStatement>,
        body_range: Ptr<SourceRange>,
    ) {
        if self.source_range_map.is_null() {
            return;
        }
        self.source_range_map
            .insert_try_finally_statement(node, self.zone().make(TryFinallyStatementSourceRanges::new(*body_range)));
    }

    #[inline(always)]
    pub unsafe fn get_embedder_compile_hint(
        &self,
        current_compile_hint: EagerCompileHint,
        position: i32,
    ) -> EagerCompileHint {
        if matches!(current_compile_hint, EagerCompileHint::ShouldLazyCompile) {
            let callback = self.info.compile_hint_callback();
            if callback.is_some() && rt::known(callback)(position, self.info.compile_hint_callback_data().raw()) {
                return EagerCompileHint::ShouldEagerCompile;
            }
        }
        current_compile_hint
    }

    #[inline]
    pub unsafe fn info(&self) -> Ptr<ParseInfo> { self.info }

    #[inline]
    pub unsafe fn free_variables(&self) -> Ptr<FreeVariables> { self.reusable_preparser().free_variables() }

    #[inline]
    pub unsafe fn preparse_data_buffer(&self) -> Ptr<vector<u8, allocator<u8>>> { self.preparse_data_buffer.p() }
}

impl rt::Destroy for Parser {
    #[inline(always)]
    unsafe fn destroy(this: *mut Parser) { Parser::destroy(&*this) }
}

impl Parser {
    /// Factory methods.
    pub unsafe fn default_constructor(
        &self,
        name: Ptr<AstRawString>,
        call_super: bool,
        pos: i32,
    ) -> Ptr<FunctionLiteral> {
        let parameter_count: i32 = 0;
        let kind: FunctionKind =
            if call_super { FunctionKind::DefaultDerivedConstructor } else { FunctionKind::DefaultBaseConstructor };
        let function_scope = self.new_function_scope(kind, Ptr::null());
        self.set_language_mode(function_scope.cast(), LanguageMode::Strict);
        // Set start and end position to the same value
        function_scope.set_start_position(pos);
        function_scope.set_end_position(pos);
        rt::scoped!(ScopedList<Ptr<Statement>>, body = <ScopedList<Ptr<Statement>>>::new(self.pointer_buffer()));
        let expected_property_count: i32 = {
            rt::object!(
                function_state = ParserBaseFunctionState::<Self, Ptr<BreakableStatement>>::construct(
                    self.function_state.p(),
                    self.scope.p(),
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
            //       aforementioned ECMAScript source text observably calls the
            //       @@iterator method on %Array.prototype%, this function does not.
            //    2. Let func be ! F.[[GetPrototypeOf]]().
            //    3. If IsConstructor(func) is false, throw a TypeError exception.
            //    4. Let result be ? Construct(func, args, NewTarget).
            //  ...
            if call_super {
                let super_call_ref = self.new_super_call_reference(pos);
                let call = self.factory().new_super_call_forward_args(super_call_ref, pos).cast::<Expression>();
                body.add(
                    self.factory()
                        .new_return_statement(call, pos, ReturnStatement::FUNCTION_LITERAL_RETURN_POSITION)
                        .base
                        .base
                        .p(),
                );
            }
            function_state.expected_property_count()
        };
        let function_literal = self.factory().new_function_literal(
            name,
            function_scope,
            body.p(),
            expected_property_count,
            parameter_count,
            parameter_count,
            ParameterFlag::NoDuplicateParameters,
            FunctionSyntaxKind::AnonymousExpression,
            self.default_eager_compile_hint(),
            pos,
            true,
            self.get_next_info_id(),
            Ptr::null(),
        );
        function_literal
    }

    pub unsafe fn make_auto_accessor_getter(
        &self,
        name_proxy: Ptr<VariableProxy>,
        name: Ptr<AstRawString>,
        is_static: bool,
        pos: i32,
    ) -> Ptr<FunctionLiteral> {
        rt::scoped!(ScopedList<Ptr<Statement>>, body = <ScopedList<Ptr<Statement>>>::new(self.pointer_buffer()));
        let function_scope = self.new_function_scope(
            if is_static { FunctionKind::StaticGetterFunction } else { FunctionKind::GetterFunction },
            Ptr::null(),
        );
        self.set_language_mode(function_scope.cast(), LanguageMode::Strict);
        function_scope.set_start_position(pos);
        function_scope.set_end_position(pos);
        {
            rt::object!(
                function_state = ParserBaseFunctionState::<Self, Ptr<BreakableStatement>>::construct(
                    self.function_state.p(),
                    self.scope.p(),
                    function_scope
                )
            );
            body.add(self.factory().new_auto_accessor_getter_body(name_proxy, pos).cast());
        }
        // TODO(42202709): Enable lazy compilation by adding custom handling in
        //                 `Parser::do_parse_function`.
        function_scope.set_force_eager_compilation(true);
        let getter = self.factory().new_function_literal(
            Ptr::null(),
            function_scope,
            body.p(),
            0,
            0,
            0,
            ParameterFlag::NoDuplicateParameters,
            FunctionSyntaxKind::AccessorOrMethod,
            EagerCompileHint::ShouldEagerCompile,
            pos,
            true,
            self.get_next_info_id(),
            Ptr::null(),
        );
        let prefix: Ptr<AstRawString> =
            if !name.is_null() { self.ast_value_factory().get_space_string() } else { Ptr::null() };
        self.set_function_name(getter.cast(), name, prefix);
        getter
    }

    pub unsafe fn make_auto_accessor_setter(
        &self,
        name_proxy: Ptr<VariableProxy>,
        name: Ptr<AstRawString>,
        is_static: bool,
        pos: i32,
    ) -> Ptr<FunctionLiteral> {
        rt::scoped!(ScopedList<Ptr<Statement>>, body = <ScopedList<Ptr<Statement>>>::new(self.pointer_buffer()));
        let function_scope = self.new_function_scope(
            if is_static { FunctionKind::StaticSetterFunction } else { FunctionKind::SetterFunction },
            Ptr::null(),
        );
        self.set_language_mode(function_scope.cast(), LanguageMode::Strict);
        function_scope.set_start_position(pos);
        function_scope.set_end_position(pos);
        function_scope.declare_parameter(
            self.ast_value_factory().empty_string(),
            VariableMode::Temporary,
            false,
            false,
            self.ast_value_factory(),
            NO_SOURCE_POSITION,
        );
        {
            rt::object!(
                function_state = ParserBaseFunctionState::<Self, Ptr<BreakableStatement>>::construct(
                    self.function_state.p(),
                    self.scope.p(),
                    function_scope
                )
            );
            body.add(self.factory().new_auto_accessor_setter_body(name_proxy, pos).cast());
        }
        // TODO(42202709): Enable lazy compilation by adding custom handling in
        //                 `Parser::do_parse_function`.
        function_scope.set_force_eager_compilation(true);
        let setter = self.factory().new_function_literal(
            Ptr::null(),
            function_scope,
            body.p(),
            0,
            1,
            0,
            ParameterFlag::NoDuplicateParameters,
            FunctionSyntaxKind::AccessorOrMethod,
            EagerCompileHint::ShouldEagerCompile,
            pos,
            true,
            self.get_next_info_id(),
            Ptr::null(),
        );
        let prefix: Ptr<AstRawString> =
            if !name.is_null() { self.ast_value_factory().set_space_string() } else { Ptr::null() };
        self.set_function_name(setter.cast(), name, prefix);
        setter
    }

    pub unsafe fn new_auto_accessor_info(
        &self,
        scope: Ptr<ClassScope>,
        class_info: Ptr<ClassInfoParser>,
        name: Ptr<AstRawString>,
        is_static: bool,
        pos: i32,
    ) -> Ptr<AutoAccessorInfo> {
        let accessor_storage_name_proxy = self.create_synthetic_context_variable_proxy(
            scope,
            class_info,
            self.auto_accessor_variable_name(self.ast_value_factory(), {
                let v = class_info.autoaccessor_count;
                class_info.m().autoaccessor_count = v.wrapping_add(1);
                v
            }),
            is_static,
        );
        // The property value position will match the beginning of the "accessor"
        // keyword, which can be the same as the start of the parent class scope, use
        // the position of the next two characters to distinguish them.
        let getter = self.make_auto_accessor_getter(accessor_storage_name_proxy, name, is_static, pos.wrapping_add(1));
        let setter = self.make_auto_accessor_setter(accessor_storage_name_proxy, name, is_static, pos.wrapping_add(2));
        self.factory().new_auto_accessor_info(getter, setter, accessor_storage_name_proxy)
    }

    pub unsafe fn new_class_literal_property_with_accessor_info(
        &self,
        scope: Ptr<ClassScope>,
        class_info: Ptr<ClassInfoParser>,
        name: Ptr<AstRawString>,
        key: Ptr<Expression>,
        value: Ptr<Expression>,
        is_static: bool,
        is_computed_name: bool,
        is_private: bool,
        pos: i32,
    ) -> Ptr<ClassLiteralProperty> {
        let accessor_info = self.new_auto_accessor_info(scope, class_info, name, is_static, pos);
        self.factory().new_class_literal_property_auto_accessor_info(
            key,
            value,
            accessor_info,
            is_static,
            is_computed_name,
            is_private,
        )
    }

    pub unsafe fn report_unexpected_token_at(
        &self,
        mut location: ScannerLocation,
        token: TokenValue,
        mut message: MessageTemplate,
    ) {
        let mut arg: Ptr<i8> = Ptr::null();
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
                self.report_message_at::<AstRawString>(location, message, self.get_identifier());
                return;
            }
            TokenValue::Await | TokenValue::Enum => {
                message = MessageTemplate::UnexpectedReserved;
            }
            TokenValue::Let
            | TokenValue::Static
            | TokenValue::Yield
            | TokenValue::FutureStrictReservedWord => 'switch: {
                if is_strict(self.language_mode()) {
                    message = MessageTemplate::UnexpectedStrictReserved;
                    break 'switch;
                }
                self.report_message_at::<AstRawString>(
                    location,
                    MessageTemplate::UnexpectedTokenIdentifier,
                    self.get_identifier(),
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
                if self.scanner().has_error() {
                    message = self.scanner().error();
                    location = *self.scanner().error_location();
                } else {
                    message = MessageTemplate::InvalidOrUnexpectedToken;
                }
            }
            TokenValue::RegExpLiteral => {
                message = MessageTemplate::UnexpectedTokenRegExp;
            }
            _ => {
                let name = Token::string(token);
                rt::dcheck!(!name.is_null());
                arg = name;
            }
        }
        self.report_message_at::<i8>(location, message, arg);
    }

    // ----------------------------------------------------------------------------
    // Implementation of Parser

    /// Returns true if we have a binary expression between two literals. In that
    /// case, *x will be changed to an expression which is the computed value.
    pub unsafe fn shortcut_literal_binary_expression(
        &self,
        x: Ptr<Ptr<Expression>>,
        y: Ptr<Expression>,
        op: TokenValue,
        pos: i32,
    ) -> bool {
        // Constant fold numeric operations.
        if (*x).is_number_literal() && y.is_number_literal() {
            let x_val = (*x).as_literal_mut().as_number();
            let y_val = y.as_literal_mut().as_number();
            match op {
                TokenValue::Add => {
                    *x.m() = self.factory().new_number_literal(x_val + y_val, pos).cast();
                    return true;
                }
                TokenValue::Sub => {
                    *x.m() = self.factory().new_number_literal(x_val - y_val, pos).cast();
                    return true;
                }
                TokenValue::Mul => {
                    *x.m() = self.factory().new_number_literal(x_val * y_val, pos).cast();
                    return true;
                }
                TokenValue::Div => {
                    *x.m() = self.factory().new_number_literal(divide_f64(x_val, y_val), pos).cast();
                    return true;
                }
                TokenValue::Mod => {
                    *x.m() = self.factory().new_number_literal(modulo(x_val, y_val), pos).cast();
                    return true;
                }
                TokenValue::BitOr => {
                    let value = double_to_int32(x_val) | double_to_int32(y_val);
                    *x.m() = self.factory().new_number_literal(value as f64, pos).cast();
                    return true;
                }
                TokenValue::BitAnd => {
                    let value = double_to_int32(x_val) & double_to_int32(y_val);
                    *x.m() = self.factory().new_number_literal(value as f64, pos).cast();
                    return true;
                }
                TokenValue::BitXor => {
                    let value = double_to_int32(x_val) ^ double_to_int32(y_val);
                    *x.m() = self.factory().new_number_literal(value as f64, pos).cast();
                    return true;
                }
                TokenValue::Shl => {
                    let value = shl_with_wraparound_i32(double_to_int32(x_val), double_to_int32(y_val));
                    *x.m() = self.factory().new_number_literal(value as f64, pos).cast();
                    return true;
                }
                TokenValue::Shr => {
                    let shift = (double_to_int32(y_val) & 0x1F) as u32;
                    let value = double_to_uint32(x_val) >> shift;
                    *x.m() = self.factory().new_number_literal(value as f64, pos).cast();
                    return true;
                }
                TokenValue::Sar => {
                    let shift = (double_to_int32(y_val) & 0x1F) as u32;
                    let value = arithmetic_shift_right(double_to_int32(x_val), shift as i32);
                    *x.m() = self.factory().new_number_literal(value as f64, pos).cast();
                    return true;
                }
                TokenValue::Exp => {
                    *x.m() = self.factory().new_number_literal(pow(x_val, y_val), pos).cast();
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
            if self.shortcut_string_literal_append_expression(x, y) {
                return true;
            }
        }
        false
    }

    /// Returns true if we have two string literals passed into an add. In that
    /// case, *x will be changed to an expression which is the concatenated string.
    pub unsafe fn shortcut_string_literal_append_expression(
        &self,
        x: Ptr<Ptr<Expression>>,
        y: Ptr<Expression>,
    ) -> bool {
        if !y.is_string_literal() {
            return false;
        }
        let y_val = y.as_literal_mut().as_raw_string();
        // Only consider string concatenation of two strings.
        // TODO(leszeks): We could also eagerly convert other literals to string if
        // one side of the addition is a string. We'd have to be careful around
        // associativity though, in case x is the RHS-most expression of an n-ary
        // addition.
        if (*x).is_string_literal() {
            let x_val = (*x).as_literal_mut().as_raw_string();
            let cons = self.ast_value_factory().new_cons_string_with_str1(x_val, y_val);
            *x.m() = self.factory().new_cons_string_literal(cons, (*x).position()).cast();
            return true;
        }
        if (*x).is_cons_string_literal() {
            (*x).as_literal_mut().as_cons_string().add_string(self.zone(), y_val);
            (*x).clear_parenthesized();
            return true;
        }
        false
    }

    pub unsafe fn collapse_conditional_chain(
        &self,
        x: Ptr<Ptr<Expression>>,
        cond: Ptr<Expression>,
        then_expression: Ptr<Expression>,
        else_expression: Ptr<Expression>,
        pos: i32,
        then_range: Ptr<SourceRange>,
    ) -> bool {
        if !(*x).is_null() && (*x).is_conditional_chain() {
            let conditional_chain = (*x).as_conditional_chain();
            if !then_expression.is_null() {
                conditional_chain.add_chain_entry(cond, then_expression, pos);
                self.append_conditional_chain_source_range(conditional_chain, then_range);
            }
            if !else_expression.is_null() {
                conditional_chain.set_else_expression(else_expression);
                rt::dcheck!(conditional_chain.conditional_chain_length() > 1);
            }
            return true;
        }
        false
    }

    pub unsafe fn append_conditional_chain_else(&self, x: Ptr<Ptr<Expression>>, else_range: Ptr<SourceRange>) {
        if !(*x).is_null() && (*x).is_conditional_chain() {
            let conditional_chain = (*x).as_conditional_chain();
            self.append_conditional_chain_else_source_range(conditional_chain, else_range);
        }
    }

    /// Returns true if we have a binary operation between a binary/n-ary
    /// expression (with the same operation) and a value, which can be collapsed
    /// into a single n-ary expression. In that case, *x will be changed to an
    /// n-ary expression.
    pub unsafe fn collapse_nary_expression(
        &self,
        x: Ptr<Ptr<Expression>>,
        y: Ptr<Expression>,
        op: TokenValue,
        pos: i32,
        range: Ptr<SourceRange>,
    ) -> bool {
        // Filter out unsupported ops.
        if !Token::is_binary_op(op) || matches!(op, TokenValue::Exp) {
            return false;
        }
        // Convert *x into an nary operation with the given op, returning false if
        // this is not possible.
        let nary: Ptr<NaryOperation>;
        if (*x).is_binary_operation() {
            let binop = (*x).as_binary_operation();
            if binop.op() != op {
                return false;
            }
            nary = self.factory().new_nary_operation(op, binop.left(), 2);
            nary.add_subsequent(binop.right(), binop.position());
            self.convert_binary_to_nary_operation_source_range(binop, nary);
            *x.m() = nary.cast();
        } else if (*x).is_nary_operation() {
            nary = (*x).as_nary_operation();
            if nary.op() != op {
                return false;
            }
        } else {
            return false;
        }
        let mut last = nary.last();
        // Try to shortcut sequential string literal appends:
        //  expr + "abc" + "def" -> expr + "abcdef"
        // Folding on the LHS of expr is handled by the more general
        // shortcut_literal_binary_expression, this is a special case for RHS string
        // literal concatenation since this is commutative.
        if matches!(op, TokenValue::Add) && self.shortcut_string_literal_append_expression(last.p(), y) {
            // Append our current expression to the nary operation.
            nary.update_last(last);
        } else {
            // Otherwise append our current expression to the nary operation.
            nary.add_subsequent(y, pos);
        }
        nary.clear_parenthesized();
        self.append_nary_operation_source_range(nary, range);
        true
    }

    pub unsafe fn get_bigint_as_symbol(&self) -> Ptr<AstRawString> {
        let literal = self.scanner().bigint_literal();
        if *literal.index(0) != b'0' || literal.length() == 1 {
            return self.ast_value_factory().get_one_byte_string(literal);
        }
        rt::scoped!(pair<SandboxChars, u32>, parts = bigint_literal_to_decimal(self.local_isolate, literal));
        let decimal = parts.first.p();
        let length = parts.second.p();
        self.ast_value_factory().get_one_byte_string(Vector::with_data(decimal.get(), *length as usize))
    }

    /// Returns a UnaryExpression or, in one of the following cases, a Literal.
    /// ! <literal> -> true / false
    /// + <Number literal> -> <Number literal>
    /// - <Number literal> -> <Number literal with value negated>
    /// ~ <literal> -> true / false
    pub unsafe fn build_unary_expression(
        &self,
        expression: Ptr<Expression>,
        op: TokenValue,
        pos: i32,
    ) -> Ptr<Expression> {
        rt::dcheck!(!expression.is_null());
        let literal = expression.as_literal_mut();
        if !literal.is_null() {
            if matches!(op, TokenValue::Not) {
                // Convert the literal to a boolean condition and negate it.
                return self.factory().new_boolean_literal(literal.to_boolean_is_false(), pos).cast();
            } else if literal.is_number_literal() {
                // Compute some expressions involving only number literals.
                let value = literal.as_number();
                match op {
                    TokenValue::Add => return expression,
                    TokenValue::Sub => return self.factory().new_number_literal(-value, pos).cast(),
                    TokenValue::BitNot => {
                        return self.factory().new_number_literal(!double_to_int32(value) as f64, pos).cast();
                    }
                    _ => {}
                }
            }
        }
        self.factory().new_unary_operation(op, expression, pos).cast()
    }

    /// Generic AST generator for throwing errors from compiled code.
    pub unsafe fn new_throw_error(&self, id: FunctionId, message: MessageTemplate, pos: i32) -> Ptr<Expression> {
        rt::scoped!(ScopedList<Ptr<Expression>>, args = <ScopedList<Ptr<Expression>>>::new(self.pointer_buffer()));
        args.add(self.factory().new_smi_literal(message as i32, pos).cast());
        let call_constructor = self.factory().new_call_runtime(id, args.p(), pos);
        self.factory().new_throw(call_constructor.cast(), pos).cast()
    }

    pub unsafe fn new_super_property_reference(&self, pos: i32) -> Ptr<Expression> {
        let home_object_name: Ptr<AstRawString> = if is_static(self.scope().get_receiver_scope().function_kind()) {
            self.ast_value_factory.dot_static_home_object_string()
        } else {
            self.ast_value_factory.dot_home_object_string()
        };
        let proxy = self.new_unresolved_with_begin_pos(home_object_name, pos, VariableKind::NORMAL_VARIABLE);
        proxy.set_is_home_object();
        self.factory().new_super_property_reference(proxy, pos).cast()
    }

    pub unsafe fn new_super_call_reference(&self, pos: i32) -> Ptr<SuperCallReference> {
        let new_target_proxy = self.new_unresolved_with_begin_pos(
            self.ast_value_factory().dot_new_target_string(),
            pos,
            VariableKind::NORMAL_VARIABLE,
        );
        let this_function_proxy = self.new_unresolved_with_begin_pos(
            self.ast_value_factory().dot_this_function_string(),
            pos,
            VariableKind::NORMAL_VARIABLE,
        );
        self.factory().new_super_call_reference(new_target_proxy, this_function_proxy, pos)
    }

    pub unsafe fn new_target_expression(&self, pos: i32) -> Ptr<Expression> {
        let proxy = self.new_unresolved_with_begin_pos(
            self.ast_value_factory().dot_new_target_string(),
            pos,
            VariableKind::NORMAL_VARIABLE,
        );
        proxy.set_is_new_target();
        proxy.cast()
    }

    pub unsafe fn import_meta_expression(&self, pos: i32) -> Ptr<Expression> {
        rt::scoped!(ScopedList<Ptr<Expression>>, args = <ScopedList<Ptr<Expression>>>::new(self.pointer_buffer()));
        if !self.has_module_in_scope_chain() {
            // DCHECK(is_parsing_while_debugging());
            // When debugging, we permit import.meta invocations -- however, they will
            // never produce a non-undefined result outside of a module.
            return self.factory().new_undefined_literal(pos).cast();
        }
        self.factory().new_call_runtime(FunctionId::InlineGetImportMetaObject, args.p(), pos).cast()
    }

    pub unsafe fn expression_from_literal(&self, token: TokenValue, pos: i32) -> Ptr<Expression> {
        match token {
            TokenValue::NullLiteral => return self.factory().new_null_literal(pos).cast(),
            TokenValue::TrueLiteral => return self.factory().new_boolean_literal(true, pos).cast(),
            TokenValue::FalseLiteral => return self.factory().new_boolean_literal(false, pos).cast(),
            TokenValue::Smi => {
                let value = self.scanner().smi_value();
                return self.factory().new_smi_literal(value as i32, pos).cast();
            }
            TokenValue::Number => {
                let value = self.scanner().double_value();
                return self.factory().new_number_literal(value, pos).cast();
            }
            TokenValue::BigInt => {
                self.count_usage(UseCounterFeature::BigInt);
                return self
                    .factory()
                    .new_bigint_literal(AstBigInt::new(self.scanner().current_literal_as_c_string(self.zone())), pos)
                    .cast();
            }
            TokenValue::String => return self.factory().new_string_literal(self.get_symbol(), pos).cast(),
            // DCHECK(false);
            _ => {}
        }
        self.failure_expression()
    }

    pub unsafe fn new_v8_intrinsic(
        &self,
        name: Ptr<AstRawString>,
        args: Ptr<ScopedList<Ptr<Expression>>>,
        pos: i32,
    ) -> Ptr<Expression> {
        // Natives syntax is not allowed in extensions code but it might be useful
        // for debugging purposes provided that --allow-natives-syntax flag is
        // enabled.
        if self.parsing_extension() {
            // The extension structures are only accessible while parsing the
            // very first time, not when reparsing because of lazy compilation.
            self.get_closure_scope().force_eager_compilation_mut();
        }
        if !name.is_one_byte() {
            // There are no two-byte named intrinsics.
            self.report_message_message_template(MessageTemplate::NotDefined, name);
            return self.failure_expression();
        }
        let function = Runtime::function_for_name(name.raw_data(), name.length());
        // Be more permissive when fuzzing. Intrinsics are not supported.
        if V8_FLAGS.fuzzing.to_value() {
            return self.new_v8_runtime_function_for_fuzzing(function, args, pos);
        }
        if function.is_null() {
            self.report_message_message_template(MessageTemplate::NotDefined, name);
            return self.failure_expression();
        }
        // Check that the expected number of arguments are being passed.
        if function.nargs != -1 && function.nargs as i32 != args.length() {
            self.report_message(MessageTemplate::RuntimeWrongNumArgs);
            return self.failure_expression();
        }
        self.factory().new_call_runtime_runtime_function(function, args, pos).cast()
    }

    /// More permissive runtime-function creation on fuzzers.
    pub unsafe fn new_v8_runtime_function_for_fuzzing(
        &self,
        function: Ptr<RuntimeFunction>,
        args: Ptr<ScopedList<Ptr<Expression>>>,
        pos: i32,
    ) -> Ptr<Expression> {
        check_3!(V8_FLAGS.fuzzing, c"v8_flags.fuzzing");
        // Intrinsics are not supported for fuzzing. Only allow runtime functions
        // marked as fuzzing-safe. Also prevent later errors due to too few arguments
        // and just ignore this call.
        if function.is_null()
            || !Runtime::is_enabled_for_fuzzing(function.function_id)
            || function.nargs as i32 > args.length()
        {
            return self.factory().new_undefined_literal(NO_SOURCE_POSITION).cast();
        }
        // Flexible number of arguments permitted.
        if function.nargs == -1 {
            return self.factory().new_call_runtime_runtime_function(function, args, pos).cast();
        }
        // Otherwise ignore superfluous arguments.
        rt::scoped!(
            ScopedList<Ptr<Expression>>,
            permissive_args = <ScopedList<Ptr<Expression>>>::new(self.pointer_buffer())
        );
        let mut i: i32 = 0;
        while i < function.nargs as i32 {
            permissive_args.add(*args.at(i));
            i += 1;
        }
        self.factory().new_call_runtime_runtime_function(function, permissive_args.p(), pos).cast()
    }

    pub unsafe fn construct(&self, local_isolate: Ptr<LocalIsolate>, info: Ptr<ParseInfo>) {
        ParserBaseParser::construct(
            self,
            info.zone(),
            self.scanner.p(),
            info.stack_limit(),
            info.ast_value_factory(),
            info.pending_error_handler(),
            info.runtime_call_stats(),
            info.v8_file_logger(),
            *info.flags(),
            true,
            info.flags().compile_hints_magic_enabled(),
            info.flags().compile_hints_per_function_magic_enabled(),
        );
        self.m().local_isolate = local_isolate;
        self.m().info = info;
        self.scanner.construct(info.character_stream(), *self.flags());
        self.preparser_zone.construct(info.zone().allocator(), c"pre-parser-zone".p());
        self.m().reusable_preparser = Ptr::null();
        self.m().mode = ParserMode::PARSE_EAGERLY;
        self.m().maybe_wrapped_arguments = MaybeHandle::<FixedArray>::new();
        self.m().source_range_map = info.source_range_map();
        self.m().number_of_named_namespace_exports = 0;
        self.m().total_preparse_skipped = 0;
        self.m().consumed_preparse_data = info.consumed_preparse_data();
        self.m().parallel_preparser = Ptr::null();
        self.m().preparse_data_buffer = vector::<u8, allocator<u8>>::new();
        self.m().parameters_end_pos = info.parameters_end_pos();
        self.m().parsing_dynamic_function_declaration = info.parameters_end_pos() != NO_SOURCE_POSITION
            || matches!(info.flags().parse_restriction(), ParseRestriction::ONLY_SINGLE_FUNCTION_LITERAL);
        // Even though we were passed ParseInfo, we should not store it in
        // Parser - this makes sure that Isolate is not accidentally accessed via
        // ParseInfo during background parsing.
        rt::dcheck!(!info.character_stream().is_null());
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
        let can_compile_lazily = self.flags().allow_lazy_compile() && !self.flags().is_eager();
        self.set_default_eager_compile_hint(if can_compile_lazily {
            EagerCompileHint::ShouldLazyCompile
        } else {
            EagerCompileHint::ShouldEagerCompile
        });
        self.m().allow_lazy = self.flags().allow_lazy_compile()
            && self.flags().allow_lazy_parsing()
            && info.extension().is_null()
            && can_compile_lazily;
        for feature in 0..UseCounterFeature::UseCounterFeatureCount as i32 {
            *self.use_counts.p().cast::<i32>().offset(feature as isize).m() = 0;
        }
    }

    /// Initializes an empty scope chain for top-level scripts, or scopes which
    /// consist of only the native context.
    pub unsafe fn initialize_empty_scope_chain(&self, info: Ptr<ParseInfo>) {
        rt::dcheck!(self.original_scope.is_null());
        rt::dcheck!(info.script_scope().is_null());
        let script_scope =
            self.new_script_scope(if self.flags().is_repl_mode() { REPLMode::Yes } else { REPLMode::No });
        info.set_script_scope(script_scope);
        self.m().original_scope = script_scope.cast();
    }
}

pub trait DeserializeScopeChain<IsolateT>: Sized {
    unsafe fn deserialize_scope_chain(
        isolate: Ptr<IsolateT>,
        zone: Ptr<Zone>,
        scope_info: Tagged<ScopeInfo>,
        script_scope: Ptr<DeclarationScope>,
        ast_value_factory: Ptr<AstValueFactory>,
        deserialization_mode: DeserializationMode,
        script: Tagged<Script>,
        eval_outer_info: Tagged<ScopeInfo>,
        parse_info: Ptr<ParseInfo>,
    ) -> Ptr<Scope>;
}

pub unsafe fn maybe_process_source_ranges(parse_info: Ptr<ParseInfo>, root: Ptr<Expression>, stack_limit_: usize) {
    if !parse_info.source_range_map().is_null() {
        rt::object!(visitor = SourceRangeAstVisitor::construct(stack_limit_, root, parse_info.source_range_map()));
        visitor.run();
    }
}

impl Parser {
    /// Sets the literal on |info| if parsing succeeded.
    pub unsafe fn parse_program(
        &self,
        isolate: Ptr<Isolate>,
        script: DirectHandle<Script>,
        info: Ptr<ParseInfo>,
        maybe_outer_scope_info: MaybeDirectHandle<ScopeInfo>,
    ) {
        // DCHECK_EQ(script->id(), flags().script_id());
        // It's OK to use the Isolate & counters here, since this function is only
        // called in the main thread.
        rt::dcheck!(self.parsing_on_main_thread);
        let timer = ElapsedTimer::new();
        if V8_FLAGS.log_function_events.to_value() {
            timer.start();
        }
        // Initialize parser state.
        self.deserialize_scope_chain(
            isolate,
            info,
            maybe_outer_scope_info,
            DeserializationMode::IncludingVariables,
            script,
        );
        // DCHECK_EQ(script->is_wrapped(), info->is_wrapped_as_function());
        if script.is_wrapped() {
            self.m().maybe_wrapped_arguments = MaybeHandle::<FixedArray>::from_handle(
                handle::<_, Handle_2<FixedArray>>(script.wrapped_arguments(), isolate),
            );
        }
        self.scanner.initialize();
        rt::scoped!(OptionalHeritageParsingScope, heritage = OptionalHeritageParsingScope::new());
        if self.flags().private_name_lookup_skips_outer_class() && self.original_scope.is_class_scope() {
            heritage.emplace_with_arg_2::<Ptr<ClassScope>, Ptr<ClassScope>>(Ptr::to(
                &mut self.original_scope.as_class_scope_mut(),
            ));
        }
        self.start_parallel_preparser(info, TaggedObject::from_tagged_impl(script.source().base.base));
        let result = self.do_parse_program(isolate, info, script.eval_from_position());
        rt::dcheck!(self.parallel_preparser.is_null());
        if self.flags().allow_heap_allocation() {
            self.handle_debug_magic_comments(isolate, script);
        }
        if result.is_null() {
            return;
        }
        if self.flags().private_name_lookup_skips_outer_class() {
            result.scope().record_needs_private_name_context_chain_recalc();
        }
        result.scope().set_is_hoisted_in_context(info.flags().is_hoisted_in_context());
        if self.flags().allow_heap_allocation() {
            maybe_process_source_ranges(info, result.cast(), self.stack_limit);
        }
        self.post_process_parse_result(isolate, info, result);
        if V8_FLAGS.log_function_events.to_value() && !self.flags().is_reparse() {
            let ms = timer.elapsed().in_milliseconds_f();
            let mut event_name = c"parse-eval".p();
            let mut start: i32 = -1;
            let mut end: i32 = -1;
            if !self.flags().is_eval() {
                event_name = c"parse-script".p();
                start = 0;
                end = cast::<String, Union<String, Undefined>, _, Tagged<String>>(script.source()).length() as i32;
            }
            if V8_FLAGS.log.to_value() {
                isolate.v8_file_logger().function_event_str(
                    event_name,
                    self.flags().script_id(),
                    ms,
                    start,
                    end,
                    Ptr::new(rt::EMPTY.as_ptr()),
                    0,
                    true,
                );
            }
        }
    }

    /// Called by parse_program after setting up the scanner.
    pub unsafe fn do_parse_program(
        &self,
        isolate: Ptr<Isolate>,
        info: Ptr<ParseInfo>,
        eval_from_position: i32,
    ) -> Ptr<FunctionLiteral> {
        // Note that this function can be called from the main thread or from a
        // background thread. We should not access anything Isolate / heap dependent
        // via ParseInfo, and also not pass it forward. If not on the main thread
        // isolate will be nullptr.
        rt::dcheck!(self.parsing_on_main_thread == !isolate.is_null());
        rt::dcheck!(self.scope.is_null());
        let _mode_scope = rt::scoped(ScopedModification::<ParserMode>::new(
            self.mode.p(),
            if self.allow_lazy { ParserMode::PARSE_LAZILY } else { ParserMode::PARSE_EAGERLY },
        ));
        self.reset_info_id(FUNCTION_LITERAL_ID_TOP_LEVEL);
        let result: Ptr<FunctionLiteral>;
        {
            let mut outer = self.original_scope;
            rt::dcheck!(!outer.is_null());
            if self.flags().is_eval() {
                let eval_scope = self.new_eval_scope(outer);
                eval_scope.set_eval_position(eval_from_position.max(0));
                outer = eval_scope.cast();
            } else if self.flags().is_module() {
                rt::dcheck!(outer == info.script_scope().cast());
                outer = self.new_module_scope(info.script_scope()).cast();
            }
            let scope = outer.as_declaration_scope_mut();
            scope.set_start_position(0);
            rt::object!(
                function_state = ParserBaseFunctionState::<Self, Ptr<BreakableStatement>>::construct(
                    self.function_state.p(),
                    self.scope.p(),
                    scope
                )
            );
            rt::scoped!(ScopedList<Ptr<Statement>>, body = <ScopedList<Ptr<Statement>>>::new(self.pointer_buffer()));
            let beg_pos = self.scanner().location().beg_pos;
            if self.flags().is_module() {
                // DCHECK(flags().is_module());
                self.prepare_generator_variables();
                let initial_yield = self.build_initial_yield(NO_SOURCE_POSITION, FunctionKind::GeneratorFunction);
                body.add(self.factory().new_expression_statement(initial_yield, NO_SOURCE_POSITION).cast());
                self.parse_module_item_list(body.p());
                // Modules will always have an initial yield. If there are any
                // additional suspends, they are awaits, and we treat the module as a
                // ModuleWithTopLevelAwait.
                if function_state.suspend_count() > 1 {
                    scope.set_module_has_toplevel_await();
                }
                if !self.has_error()
                    && !self.module().validate(
                        self.scope().as_module_scope_mut(),
                        self.pending_error_handler_mut(),
                        self.zone(),
                    )
                {
                    self.scanner().set_parser_error();
                }
            } else if info.is_wrapped_as_function() {
                rt::dcheck!(self.parsing_on_main_thread);
                self.parse_wrapped(isolate, info, body.p(), scope, self.zone());
            } else if self.flags().is_repl_mode() {
                self.parse_repl_program(info, body.p(), scope);
            } else {
                // Don't count the mode in the use counters--give the program a chance
                // to enable script-wide strict mode below.
                self.scope().set_language_mode(info.language_mode());
                self.parse_statement_list(body.p(), TokenValue::Eos);
            }
            self.stop_parallel_preparser();
            // The parser will peek but not consume Eos.  Our scope logically goes all
            // the way to the Eos, though.
            scope.set_end_position(self.peek_position());
            if is_strict(self.language_mode()) {
                self.check_strict_octal_literal(beg_pos, self.end_position());
            }
            if is_sloppy(self.language_mode()) {
                // TODO(littledan): Function bindings on the global object that modify
                // pre-existing bindings should be made writable, enumerable and
                // nonconfigurable if possible, whereas this code will leave attributes
                // unchanged if the property already exists.
                self.insert_sloppy_block_function_var_bindings(scope);
            }
            // Internalize the ast strings in the case of eval so we can check for
            // conflicting var declarations with outer scope-info-backed scopes.
            if self.flags().allow_heap_allocation() {
                if self.flags().is_eval() {
                    rt::dcheck!(self.parsing_on_main_thread);
                    rt::dcheck!(!isolate.main_thread_local_heap().is_parked());
                    info.ast_value_factory().internalize(isolate);
                }
                self.check_conflicting_var_declarations(scope);
            }
            // For sloppy eval though, we clear dynamic variables created for toplevel
            // var to avoid resolving to a variable when the variable and proxy are in
            // the same eval execution. The variable is not available on subsequent lazy
            // executions of functions in the eval, so this avoids inner functions from
            // looking up different variables during eager and lazy compilation.
            if self.flags().is_eval() {
                outer.remove_dynamic();
            }
            if matches!(self.flags().parse_restriction(), ParseRestriction::ONLY_SINGLE_FUNCTION_LITERAL) {
                if body.length() != 1
                    || !(*body.at_mut(0)).is_expression_statement()
                    || !(*body.at_mut(0)).as_expression_statement().expression().is_function_literal()
                {
                    self.report_message(MessageTemplate::SingleFunctionLiteral);
                }
            }
            let parameter_count: i32 = 0;
            result = self.factory().new_script_or_eval_function_literal(
                scope,
                body.p(),
                function_state.expected_property_count(),
                parameter_count,
            );
            result.set_suspend_count(function_state.suspend_count());
        }
        info.set_max_info_id(self.get_last_info_id());
        if self.has_error() {
            return Ptr::null();
        }
        self.record_function_literal_source_range(result);
        result
    }

    pub unsafe fn prepare_wrapped_arguments(
        &self,
        isolate: Ptr<Isolate>,
        info: Ptr<ParseInfo>,
        zone: Ptr<Zone>,
    ) -> Ptr<ZoneList<Ptr<AstRawString>>> {
        rt::dcheck!(self.parsing_on_main_thread);
        rt::dcheck!(!isolate.is_null());
        let arguments = <DirectHandle<FixedArray>>::from_handle(self.maybe_wrapped_arguments.to_handle_checked());
        let arguments_length = *Ptr::to(&mut arguments.ulength()).value_move();
        sbxcheck_le!(
            arguments_length,
            (Code::MAX_ARGUMENTS - kJSArgcReceiverSlots) as u32,
            c"arguments_length <= static_cast<uint32_t>(Code::kMaxArguments - kJSArgcReceiverSlots)"
        );
        let arguments_for_wrapped_function =
            zone.make(ZoneList::<Ptr<AstRawString>>::new(arguments_length as i32, zone));
        for i in 0..arguments_length {
            let argument_string = self.ast_value_factory().get_string(
                cast::<String, Object, _, _>(arguments.get(i)),
                Ptr::to(&mut rt::scoped(SharedStringAccessGuardIfNeeded::with_isolate(isolate)).0),
            );
            (*arguments_for_wrapped_function).add_2(argument_string, zone);
        }
        arguments_for_wrapped_function
    }

    /// Parse with the script as if the source is implicitly wrapped in a function.
    /// We manually construct the AST and scopes for a top-level function and the
    /// function wrapper.
    pub unsafe fn parse_wrapped(
        &self,
        isolate: Ptr<Isolate>,
        info: Ptr<ParseInfo>,
        body: Ptr<ScopedList<Ptr<Statement>>>,
        outer_scope: Ptr<DeclarationScope>,
        zone: Ptr<Zone>,
    ) {
        rt::dcheck!(self.parsing_on_main_thread);
        rt::dcheck!(info.is_wrapped_as_function());
        let _mode_scope = rt::scoped(ScopedModification::new(self.mode.p(), ParserMode::PARSE_EAGERLY));
        // Set function and block state for the outer eval scope.
        rt::dcheck!(Scope::is_eval_scope(&*outer_scope));
        rt::object!(
            function_state = ParserBaseFunctionState::<Self, Ptr<BreakableStatement>>::construct(
                self.function_state.p(),
                self.scope.p(),
                outer_scope
            )
        );
        let function_name: Ptr<AstRawString> = Ptr::null();
        let location = ScannerLocation::with_beg_pos(0, 0);
        let arguments_for_wrapped_function = self.prepare_wrapped_arguments(isolate, info, zone);
        let function_literal = self.parse_function_literal(
            function_name,
            location,
            FunctionNameValidity::SkipFunctionNameCheck,
            FunctionKind::NormalFunction,
            NO_SOURCE_POSITION,
            FunctionSyntaxKind::Wrapped,
            LanguageMode::Sloppy,
            arguments_for_wrapped_function,
        );
        let return_statement = self
            .factory()
            .new_return_statement(
                function_literal.cast(),
                NO_SOURCE_POSITION,
                ReturnStatement::FUNCTION_LITERAL_RETURN_POSITION,
            )
            .base
            .base
            .p();
        (*body).add(return_statement);
    }

    pub unsafe fn parse_repl_program(
        &self,
        info: Ptr<ParseInfo>,
        body: Ptr<ScopedList<Ptr<Statement>>>,
        scope: Ptr<DeclarationScope>,
    ) {
        // REPL scripts are handled nearly the same way as the body of an async
        // function. The difference is the value used to resolve the async
        // promise.
        // For a REPL script this is the completion value of the
        // script instead of the expression of some "return" statement. The
        // completion value of the script is obtained by manually invoking
        // the {Rewriter} which will return a VariableProxy referencing the
        // result.
        // DCHECK(flags().is_repl_mode());
        self.scope().set_language_mode(info.language_mode());
        self.prepare_generator_variables();
        let block: Ptr<Block> = {
            rt::scoped!(
                ScopedList<Ptr<Statement>>,
                statements = <ScopedList<Ptr<Statement>>>::new(self.pointer_buffer())
            );
            self.parse_statement_list(statements.p(), TokenValue::Eos);
            self.factory().new_block_bool_statement(true, statements.p())
        };
        if self.has_error() {
            return;
        }
        let mut has_stack_overflow = false;
        let maybe_result = Rewriter::rewrite_body(info, scope.cast(), block.statements(), has_stack_overflow.p());
        if !maybe_result.to_bool() {
            if has_stack_overflow {
                // Propagate stack overflow state from Rewriter to parser.
                self.set_stack_overflow();
            }
            return;
        }
        let result_value: Ptr<Expression> = if !(*maybe_result.deref_mut()).is_null() {
            (*maybe_result.deref_mut()).cast()
        } else {
            self.factory().new_undefined_literal(NO_SOURCE_POSITION).cast()
        };
        let wrapped_result_value = self.wrap_repl_result(result_value);
        (*block.statements()).add_2(
            self.factory()
                .new_async_return_statement(
                    wrapped_result_value,
                    NO_SOURCE_POSITION,
                    ReturnStatement::FUNCTION_LITERAL_RETURN_POSITION,
                )
                .base
                .base
                .p(),
            self.zone(),
        );
        rt::dcheck!(!info.pending_error_handler().stack_overflow());
        (*body).add(block.base.base.p());
    }

    pub unsafe fn wrap_repl_result(&self, value: Ptr<Expression>) -> Ptr<Expression> {
        // REPL scripts additionally wrap the ".result" variable in an
        // object literal:
        //
        //     return %_AsyncFunctionResolve(
        //               .generator_object, {__proto__: null, .repl_result: .result});
        //
        // Should ".result" be a resolved promise itself, the async return
        // would chain the promises and return the resolve value instead of
        // the promise.

        let property_name =
            self.factory().new_string_literal(self.ast_value_factory().dot_repl_result_string(), NO_SOURCE_POSITION);
        let property = self.factory().new_object_literal_property(property_name.cast(), value, true);
        let proto_name = self.factory().new_string_literal(self.ast_value_factory().proto_string(), NO_SOURCE_POSITION);
        let prototype = self.factory().new_object_literal_property(
            proto_name.cast(),
            self.factory().new_null_literal(NO_SOURCE_POSITION).cast(),
            false,
        );
        rt::scoped!(
            ScopedList<Ptr<ObjectLiteralProperty>>,
            properties = <ScopedList<Ptr<ObjectLiteralProperty>>>::new(self.pointer_buffer())
        );
        properties.add(property);
        properties.add(prototype);
        self.factory()
            .new_object_literal(properties.p(), false as u32, NO_SOURCE_POSITION, false, Ptr::null())
            .base
            .base
            .base
            .p()
    }

    /// Sets the literal on |info| if parsing succeeded.
    pub unsafe fn parse_function(
        &self,
        isolate: Ptr<Isolate>,
        info: Ptr<ParseInfo>,
        shared_info: DirectHandle<SharedFunctionInfo>,
    ) {
        // It's OK to use the Isolate & counters here, since this function is only
        // called in the main thread.
        rt::dcheck!(self.parsing_on_main_thread);
        let timer = ElapsedTimer::new();
        if V8_FLAGS.log_function_events.to_value() {
            timer.start();
        }
        let mut maybe_outer_scope_info = MaybeDirectHandle::<ScopeInfo>::new();
        if shared_info.has_outer_scope_info() {
            maybe_outer_scope_info =
                MaybeDirectHandle::from_direct_handle(direct_handle_tagged::<ScopeInfo, _, Handle_2<ScopeInfo>>(
                    shared_info.get_outer_scope_info(),
                    isolate,
                ));
        }
        let start_position = shared_info.start_position();
        let end_position = shared_info.end_position();
        let script = <DirectHandle<Script>>::with_object(
            cast::<Script, HeapObject, _, Tagged<Script>>(shared_info.script()),
            isolate,
        );
        self.deserialize_scope_chain(
            isolate,
            info,
            maybe_outer_scope_info,
            DeserializationMode::IncludingVariables,
            script,
        );
        // DCHECK_EQ(factory()->zone(), info->zone());
        if shared_info.is_wrapped() {
            self.m().maybe_wrapped_arguments = MaybeHandle::<FixedArray>::from_handle(
                handle::<_, Handle_2<FixedArray>>(script.wrapped_arguments(), isolate),
            );
        }
        let function_literal_id = shared_info.function_literal_id(RELAXED_LOAD);
        // Initialize parser state.
        info.set_function_name(self.ast_value_factory().get_string(
            shared_info.name(),
            Ptr::to(&mut rt::scoped(SharedStringAccessGuardIfNeeded::with_isolate(isolate)).0),
        ));
        self.scanner.initialize();
        let function_kind = self.flags().function_kind();
        rt::scoped!(OptionalHeritageParsingScope, heritage = OptionalHeritageParsingScope::new());
        if shared_info.private_name_lookup_skips_outer_class() && self.original_scope.is_class_scope() {
            // If the function skips the outer class and the outer scope is a class, the
            // function is in heritage position. Otherwise the function scope's skip bit
            // will be correctly inherited from the outer scope.
            heritage.emplace_with_arg_2::<Ptr<ClassScope>, Ptr<ClassScope>>(Ptr::to(
                &mut self.original_scope.as_class_scope_mut(),
            ));
        }
        let result: Ptr<FunctionLiteral>;
        if is_class_initializer_function(function_kind) {
            // Reparsing of class member initializer functions has to be handled
            // specially because they require reparsing of the whole class body,
            // function start/end positions correspond to the class literal body
            // positions.
            result = self.parse_class_for_member_initialization(
                function_kind,
                start_position,
                function_literal_id,
                end_position,
                info.function_name(),
            );
            info.set_max_info_id(self.get_last_info_id());
        } else {
            result = self.do_parse_function(
                isolate,
                info,
                start_position,
                end_position,
                function_literal_id,
                info.function_name(),
            );
        }
        if result.is_null() {
            return;
        }
        result.scope().set_is_hoisted_in_context(info.flags().is_hoisted_in_context());
        maybe_process_source_ranges(info, result.cast(), self.stack_limit);
        self.post_process_parse_result(isolate, info, result);
        if V8_FLAGS.log_function_events.to_value() {
            let ms = timer.elapsed().in_milliseconds_f();
            // We should already be internalized by now, so the debug name will be
            // available.
            let function_scope = result.scope();
            rt::scoped!(
                UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
                function_name = shared_info.debug_name_c_str()
            );
            if V8_FLAGS.log.to_value() {
                isolate.v8_file_logger().function_event_str(
                    c"parse-function".p(),
                    self.flags().script_id(),
                    ms,
                    function_scope.start_position(),
                    function_scope.end_position(),
                    function_name.get(),
                    rt::strlen(function_name.get()),
                    true,
                );
            }
        }
    }

    pub unsafe fn do_parse_function(
        &self,
        isolate: Ptr<Isolate>,
        info: Ptr<ParseInfo>,
        start_position: i32,
        end_position: i32,
        function_literal_id: i32,
        raw_name: Ptr<AstRawString>,
    ) -> Ptr<FunctionLiteral> {
        rt::dcheck!(self.parsing_on_main_thread == !isolate.is_null());
        rt::dcheck!(!raw_name.is_null());
        rt::dcheck!(self.scope.is_null());
        // DCHECK(ast_value_factory());
        self.fni.push_enclosing_name(raw_name);
        self.reset_info_id(function_literal_id.wrapping_sub(1));
        let _mode_scope = rt::scoped(ScopedModification::new(self.mode.p(), ParserMode::PARSE_EAGERLY));
        // Place holder for the result.
        let mut result: Ptr<FunctionLiteral> = Ptr::null();
        {
            // Parse the function literal.
            let outer = self.original_scope;
            let outer_function = outer.get_closure_scope_mut();
            rt::dcheck!(!outer.is_null());
            rt::object!(
                function_state = ParserBaseFunctionState::<Self, Ptr<BreakableStatement>>::construct(
                    self.function_state.p(),
                    self.scope.p(),
                    outer_function
                )
            );
            let _block_state = rt::scoped(ParserBaseBlockState::<Self>::new(self.scope.p(), outer));
            rt::dcheck!(is_sloppy(outer.language_mode()) || is_strict(info.language_mode()));
            let kind = self.flags().function_kind();
            // DCHECK_IMPLIES(is_concise_method(kind) || is_accessor_function(kind), flags().function_syntax_kind() ==
            //     FunctionSyntaxKind::AccessorOrMethod);
            if is_arrow_function(kind) {
                if is_async_function(kind) {
                    // DCHECK(!scanner()->has_line_terminator_after_next());
                    if !self.check(TokenValue::Async) {
                        check!(self.stack_overflow(), c"stack_overflow()");
                        return Ptr::null();
                    }
                    if !(self.peek_any_identifier() || matches!(self.peek(), TokenValue::LeftParen)) {
                        check!(self.stack_overflow(), c"stack_overflow()");
                        return Ptr::null();
                    }
                }
                check_eq!(function_literal_id, self.get_next_info_id(), c"function_literal_id == GetNextInfoId()");
                // TODO(adamk): We should construct this scope from the ScopeInfo.
                let scope = self.new_function_scope(kind, Ptr::null());
                scope.set_has_checked_syntax(true);
                // This bit only needs to be explicitly set because we're
                // not passing the ScopeInfo to the Scope constructor.
                self.set_language_mode(scope.cast(), info.language_mode());
                scope.set_start_position(start_position);
                rt::local!(formals = ParserFormalParameters::construct(scope));
                {
                    rt::object!(
                        formals_scope =
                            ParameterDeclarationParsingScope::<ParserTypesParser, Self>::construct(self.p())
                    );
                    // Parsing patterns as variable reference expression creates
                    // new_unresolved references in current scope. Enter arrow function
                    // scope for formal parameter parsing.
                    rt::object!(
                        inner_function_state = ParserBaseFunctionState::<Self, Ptr<BreakableStatement>>::construct(
                            self.function_state.p(),
                            self.scope.p(),
                            scope
                        )
                    );
                    if self.check(TokenValue::LeftParen) {
                        // '(' StrictFormalParameters ')'
                        self.parse_formal_parameter_list(formals);
                        self.expect(TokenValue::RightParen);
                    } else {
                        // BindingIdentifier
                        let _parameter_parsing_scope = rt::scoped(
                            ParameterParsingScope::<Self, ParserFormalParameters>::new(self.impl_(), formals),
                        );
                        self.parse_formal_parameter(formals);
                        self.declare_formal_parameters(formals);
                    }
                    formals.m().duplicate_loc = *formals_scope.duplicate_location();
                }
                // The functions inside of this one can be skipped, but not this one.
                let _inner_mode_scope = rt::scoped(ScopedModification::<ParserMode>::new(
                    self.mode.p(),
                    if self.allow_lazy { ParserMode::PARSE_LAZILY } else { ParserMode::PARSE_EAGERLY },
                ));
                let could_be_immediately_invoked = true;
                let expression =
                    self.parse_arrow_function_literal(formals, function_literal_id, could_be_immediately_invoked);
                // Scanning must end at the same position that was recorded
                // previously. If not, parsing has been interrupted due to a stack
                // overflow, at which point the partially parsed arrow function
                // concise body happens to be a valid expression. This is a problem
                // only for arrow functions with single expression bodies, since there
                // is no end token such as "}" for normal functions.
                if self.scanner().location().end_pos == end_position {
                    // The pre-parser saw an arrow function here, so the full parser
                    // must produce a FunctionLiteral.
                    rt::dcheck!(expression.base.is_function_literal());
                    result = expression.as_function_literal_mut();
                }
            } else if is_default_constructor(kind) {
                // DCHECK_EQ(scope(), outer);
                result = self.default_constructor(raw_name, is_derived_constructor(kind), start_position);
            } else {
                let arguments_for_wrapped_function: Ptr<ZoneList<Ptr<AstRawString>>> = if info.is_wrapped_as_function()
                {
                    self.prepare_wrapped_arguments(isolate, info, self.zone())
                } else {
                    Ptr::null()
                };
                result = self.parse_function_literal(
                    raw_name,
                    ScannerLocation::invalid(),
                    FunctionNameValidity::SkipFunctionNameCheck,
                    kind,
                    NO_SOURCE_POSITION,
                    self.flags().function_syntax_kind(),
                    info.language_mode(),
                    arguments_for_wrapped_function,
                );
            }
            if self.has_error() {
                return Ptr::null();
            }
            if self.flags().private_name_lookup_skips_outer_class() {
                result.scope().record_needs_private_name_context_chain_recalc();
            }
            result.set_requires_instance_members_initializer(self.flags().requires_instance_members_initializer());
            result.set_class_scope_has_private_brand(self.flags().class_scope_has_private_brand());
            result.set_has_static_private_methods_or_accessors(self.flags().has_static_private_methods_or_accessors());
        }
        info.set_max_info_id(self.get_last_info_id());
        rt::dcheck!(result.is_null() || function_literal_id == result.function_literal_id());
        result
    }

    pub unsafe fn parse_class_for_member_initialization(
        &self,
        initializer_kind: FunctionKind,
        initializer_pos: i32,
        initializer_id: i32,
        initializer_end_pos: i32,
        class_name: Ptr<AstRawString>,
    ) -> Ptr<FunctionLiteral> {
        // When the function is a class members initializer function, we record the
        // source range of the entire class body as its positions in its SFI, so at
        // this point the scanner should be rewound to the position of the class
        // token.
        // DCHECK_EQ(peek_position(), initializer_pos);
        // Insert a FunctionState with the closest outer Declaration scope.
        // The immediate enclosing function scope may have been elided from the
        // ScopeInfo chain if it did not allocate a context. Since class bodies are
        // always strict mode, 'yield' is never a valid identifier in computed
        // property names, so we can unconditionally enable generator mode; whether
        // 'await' is a keyword is recorded on the initializer SharedFunctionInfo.
        let nearest_decl_scope = self.original_scope.get_declaration_scope();
        rt::dcheck!(!nearest_decl_scope.is_null());
        let enclosing_kind: FunctionKind = if self.flags().class_initializer_allows_await() {
            FunctionKind::AsyncGeneratorFunction
        } else {
            FunctionKind::GeneratorFunction
        };
        rt::object!(
            function_state = ParserBaseFunctionState::<Self, Ptr<BreakableStatement>>::construct_with_kind(
                self.function_state.p(),
                self.scope.p(),
                nearest_decl_scope,
                enclosing_kind
            )
        );
        // We preparse the class members that are not fields with initializers
        // in order to collect the function literal ids.
        let _mode_scope = rt::scoped(ScopedModification::<ParserMode>::new(
            self.mode.p(),
            if self.allow_lazy { ParserMode::PARSE_LAZILY } else { ParserMode::PARSE_EAGERLY },
        ));
        rt::object!(ExpressionParsingScope<ParserTypesParser, Self>, no_expression_scope = ExpressionParsingScope::<ParserTypesParser, Self>::construct::<FuncNameInferrer, AstNodeFactory, ParserFormalParameters, Ptr<BreakableStatement>>(self.impl_(), ExpressionScopeScopeType::Expression));
        // Reparse the whole class body to build member initializer functions.
        let initializer: Ptr<FunctionLiteral> = {
            let is_anonymous = self.is_empty_identifier(class_name);
            let _block_state = rt::scoped(ParserBaseBlockState::<Self>::new(self.scope.p(), self.original_scope));
            self.raise_language_mode(LanguageMode::Strict);
            let _object_literal_scope_state =
                rt::scoped(ParserBaseBlockState::<Self>::new(self.object_literal_scope.p(), Ptr::null()));
            let mut class_info = ClassInfoParser::new(self.p().cast());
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
            class_info.extends = self.factory().new_null_literal(NO_SOURCE_POSITION).cast();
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
                class_info.ensure_static_elements_scope::<FuncNameInferrer, AstNodeFactory, ParserTypesParser, ParserFormalParameters, Ptr<BreakableStatement>>(self.p().cast(), NO_SOURCE_POSITION, -1);
            } else if matches!(initializer_kind, FunctionKind::ClassStaticInitializerFunctionPrecededByMember) {
                class_info.ensure_instance_members_scope::<FuncNameInferrer, AstNodeFactory, ParserTypesParser, ParserFormalParameters, Ptr<BreakableStatement>>(self.p().cast(), NO_SOURCE_POSITION, -1);
            }
            self.reset_info_id(initializer_id.wrapping_sub(1));
            self.parse_class_literal_body(class_info.p(), class_name, class_token_pos, TokenValue::Eos);
            if is_class_instance_initializer_function(initializer_kind) {
                self.create_instance_members_initializer(class_name, class_info.p())
            } else {
                self.create_static_elements_initializer(class_name, class_info.p())
            }
        };
        if self.has_error() {
            return Ptr::null();
        }
        if self.flags().private_name_lookup_skips_outer_class() {
            initializer.scope().record_needs_private_name_context_chain_recalc();
        }
        rt::dcheck!(is_class_initializer_function(initializer_kind));
        no_expression_scope.validate_expression();
        rt::dcheck!(initializer.kind() == initializer_kind);
        rt::dcheck!(initializer.function_literal_id() == initializer_id);
        rt::dcheck!(initializer.end_position() == initializer_end_pos);
        initializer
    }

    pub unsafe fn parse_module_item(&self) -> Ptr<Statement> {
        // https://tc39.es/ecma262/#prod-ModuleItem
        // ModuleItem :
        //    ImportDeclaration
        //    ExportDeclaration
        //    StatementListItem

        let next = self.peek();
        if matches!(next, TokenValue::Export) {
            return self.parse_export_declaration();
        }
        if matches!(next, TokenValue::Import) {
            // We must be careful not to parse a dynamic import expression as an import
            // declaration. Same for import.meta expressions.
            let peek_ahead = self.peek_ahead();
            if !matches!(peek_ahead, TokenValue::LeftParen | TokenValue::Period) {
                self.parse_import_declaration();
                return self.factory().empty_statement().cast();
            }
        }
        self.parse_statement_list_item::<Ptr<Statement>>()
    }

    pub unsafe fn parse_module_item_list(&self, body: Ptr<ScopedList<Ptr<Statement>>>) {
        // https://tc39.es/ecma262/#prod-Module
        // Module :
        //    ModuleBody?
        //
        // https://tc39.es/ecma262/#prod-ModuleItemList
        // ModuleBody :
        //    ModuleItem*

        // DCHECK(scope()->is_module_scope());
        while !matches!(self.peek(), TokenValue::Eos) {
            let stat = self.parse_module_item();
            if stat.is_null() {
                return;
            }
            if stat.is_empty_statement() {
                continue;
            }
            (*body).add(stat);
        }
    }

    pub unsafe fn parse_module_specifier(&self) -> Ptr<AstRawString> {
        // ModuleSpecifier :
        //    StringLiteral

        self.expect(TokenValue::String);
        self.get_symbol()
    }

    pub unsafe fn parse_export_clause(
        &self,
        ret: Ptr<SmallZoneVector<ExportClauseData, 8>>,
        reserved_loc: Ptr<ScannerLocation>,
        string_literal_local_name_loc: Ptr<ScannerLocation>,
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
        ret.construct::<{ INLINE_SIZE_8 }>(self.zone());
        self.expect(TokenValue::LeftBrace);
        let mut name_tok = TokenValue::TemplateSpan;
        while !matches!(
            {
                name_tok = self.peek();
                name_tok
            },
            TokenValue::RightBrace
        ) {
            let local_name = self.parse_export_specifier_name();
            if !string_literal_local_name_loc.is_valid() && matches!(name_tok, TokenValue::String) {
                // Keep track of the first string literal local name exported for error
                // reporting. These must be followed by a 'from' clause.
                *string_literal_local_name_loc.m() = *self.scanner().location();
            } else if !reserved_loc.is_valid()
                && !Token::is_valid_identifier(name_tok, LanguageMode::Strict, false, self.flags().is_module())
            {
                // Keep track of the first reserved word encountered in case our
                // caller needs to report an error.
                *reserved_loc.m() = *self.scanner().location();
            }
            let mut location = *self.scanner().location();
            let export_name: Ptr<AstRawString>;
            if self.check_contextual_keyword(self.ast_value_factory().as_string()) {
                export_name = self.parse_export_specifier_name();
                // Set the location to the whole "a as b" string, so that it makes sense
                // both for errors due to "a" and for errors due to "b".
                location.end_pos = self.scanner().location().end_pos;
            } else {
                export_name = local_name;
            }
            ret.push_back(ExportClauseData { export_name, local_name, location });
            if matches!(self.peek(), TokenValue::RightBrace) {
                break;
            }
            if !self.check(TokenValue::Comma) {
                self.report_unexpected_token(self.next());
                break;
            }
        }
        self.expect(TokenValue::RightBrace);
    }

    pub unsafe fn parse_export_specifier_name(&self) -> Ptr<AstRawString> {
        let next = self.next();
        // IdentifierName
        if Token::is_property_name(next) {
            return self.get_symbol();
        }
        // ModuleExportName
        if matches!(next, TokenValue::String) {
            let export_name = self.get_symbol();
            if export_name.is_one_byte() {
                return export_name;
            }
            if !Utf16::has_unpaired_surrogate(export_name.raw_data().cast(), export_name.length() as usize) {
                return export_name;
            }
            self.report_message(MessageTemplate::InvalidModuleExportName);
            return self.empty_identifier_string();
        }
        self.report_unexpected_token(next);
        self.empty_identifier_string()
    }

    pub unsafe fn parse_named_imports(&self, pos: i32) -> Ptr<ZoneList<Ptr<NamedImport>>> {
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

        self.expect(TokenValue::LeftBrace);
        let result = self.zone().make(ZoneList::<Ptr<NamedImport>>::new(1, self.zone()));
        while !matches!(self.peek(), TokenValue::RightBrace) {
            let import_name = self.parse_export_specifier_name();
            let mut local_name = import_name;
            let location = *self.scanner().location();
            // In the presence of 'as', the left-side of the 'as' can
            // be any IdentifierName. But without 'as', it must be a valid
            // BindingIdentifier.
            if self.check_contextual_keyword(self.ast_value_factory().as_string()) {
                local_name = self.parse_property_name();
            }
            if !Token::is_valid_identifier(
                self.scanner().current_token(),
                LanguageMode::Strict,
                false,
                self.flags().is_module(),
            ) {
                self.report_message(MessageTemplate::UnexpectedReserved);
                return Ptr::null();
            } else if self.is_eval_or_arguments(local_name) {
                self.report_message(MessageTemplate::StrictEvalArguments);
                return Ptr::null();
            }
            self.declare_unbound_variable(
                local_name,
                VariableMode::Const,
                InitializationFlag::NeedsInitialization,
                self.position(),
            );
            let import = self.zone().make(NamedImport::new(import_name, local_name, location));
            (*result).add_2(import, self.zone());
            if matches!(self.peek(), TokenValue::RightBrace) {
                break;
            }
            self.expect(TokenValue::Comma);
        }
        self.expect(TokenValue::RightBrace);
        result
    }

    pub unsafe fn parse_import_with_or_assert_clause(&self) -> Ptr<ImportAttributes> {
        // WithClause :
        //    with '{' '}'
        //    with '{' WithEntries ','? '}'

        // WithEntries :
        //    LiteralPropertyName
        //    LiteralPropertyName ':' StringLiteral , WithEntries

        let import_attributes = self.zone().make_import_attributes(self.zone());
        if V8_FLAGS.harmony_import_attributes.to_value() && self.check(TokenValue::With) {
            // 'with' keyword consumed
        } else {
            return import_attributes;
        }
        self.expect(TokenValue::LeftBrace);
        while !matches!(self.peek(), TokenValue::RightBrace) {
            let attribute_key: Ptr<AstRawString> =
                if self.check(TokenValue::String) { self.get_symbol() } else { self.parse_property_name() };
            let mut location = *self.scanner().location();
            self.expect(TokenValue::Colon);
            self.expect(TokenValue::String);
            let attribute_value = self.get_symbol();
            // Set the location to the whole "key: 'value'"" string, so that it makes
            // sense both for errors due to the key and errors due to the value.
            location.end_pos = self.scanner().location().end_pos;
            let result = MapAstRawString::insert_pair(
                &*import_attributes,
                Ptr::to(&mut make_pair::<
                    Ptr<Ptr<AstRawString>>,
                    pair<Ptr<AstRawString>, ScannerLocation>,
                    _,
                    _,
                    Ptr<AstRawString>,
                    pair<Ptr<AstRawString>, ScannerLocation>,
                >(
                    attribute_key,
                    make_pair::<Ptr<Ptr<AstRawString>>, Ptr<ScannerLocation>, _, _, Ptr<AstRawString>, ScannerLocation>(
                        attribute_value,
                        location,
                    ),
                )),
            );
            if !result.second {
                // It is a syntax error if two WithEntries have the same key.
                self.report_message_at::<AstRawString>(
                    location,
                    MessageTemplate::ImportAttributesDuplicateKey,
                    attribute_key,
                );
                break;
            }
            if matches!(self.peek(), TokenValue::RightBrace) {
                break;
            }
            if !self.check(TokenValue::Comma) {
                self.report_unexpected_token(self.next());
                break;
            }
        }
        self.expect(TokenValue::RightBrace);
        import_attributes
    }

    pub unsafe fn parse_import_declaration(&self) {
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

        let pos = self.peek_position();
        self.expect(TokenValue::Import);
        let tok = self.peek();
        // 'import' ModuleSpecifier ';'
        if matches!(tok, TokenValue::String) {
            let specifier_loc = *self.scanner().peek_location();
            let module_specifier = self.parse_module_specifier();
            let import_attributes = self.parse_import_with_or_assert_clause();
            self.expect_semicolon();
            self.module().add_empty_import(module_specifier, import_attributes, specifier_loc, self.zone());
            return;
        }
        // Parse ImportedDefaultBinding or 'source' ImportedBinding if present.
        let mut import_default_binding: Ptr<AstRawString> = Ptr::null();
        let mut import_default_binding_loc = ScannerLocation::new();
        let mut import_phase = ModuleImportPhase::Evaluation;
        if !matches!(tok, TokenValue::Mul | TokenValue::LeftBrace) {
            if V8_FLAGS.js_source_phase_imports.to_value()
                && self.peek_contextual_keyword(self.ast_value_factory().source_string())
                && Token::is_any_identifier(self.peek_ahead())
                && matches!(self.peek_ahead_ahead(), TokenValue::Identifier)
            {
                self.consume(TokenValue::Identifier);
                import_phase = ModuleImportPhase::Source;
            } else if V8_FLAGS.js_defer_import_eval.to_value()
                && self.peek_contextual_keyword(self.ast_value_factory().defer_string())
                && matches!(self.peek_ahead(), TokenValue::Mul)
                && matches!(self.peek_ahead_ahead(), TokenValue::Identifier)
            {
                self.consume(TokenValue::Identifier);
                import_phase = ModuleImportPhase::Defer;
            }
            // 'import defer' is only allowed with namespaced import
            if !matches!(import_phase, ModuleImportPhase::Defer) {
                import_default_binding = self.parse_non_restricted_identifier();
                import_default_binding_loc = *self.scanner().location();
                self.declare_unbound_variable(
                    import_default_binding,
                    VariableMode::Const,
                    InitializationFlag::NeedsInitialization,
                    pos,
                );
            }
        }
        // Parse NameSpaceImport or NamedImports if present.
        let mut module_namespace_binding: Ptr<AstRawString> = Ptr::null();
        let mut module_namespace_binding_loc = ScannerLocation::new();
        let mut named_imports: Ptr<ZoneList<Ptr<NamedImport>>> = Ptr::null();
        if !matches!(import_phase, ModuleImportPhase::Source)
            && (import_default_binding.is_null() || self.check(TokenValue::Comma))
        {
            match self.peek() {
                TokenValue::Mul => {
                    self.consume(TokenValue::Mul);
                    self.expect_contextual_keyword(self.ast_value_factory().as_string(), Ptr::null(), -1);
                    module_namespace_binding = self.parse_non_restricted_identifier();
                    module_namespace_binding_loc = *self.scanner().location();
                    self.declare_unbound_variable(
                        module_namespace_binding,
                        VariableMode::Const,
                        InitializationFlag::CreatedInitialized,
                        pos,
                    );
                }
                TokenValue::LeftBrace => {
                    if matches!(import_phase, ModuleImportPhase::Defer) {
                        self.report_unexpected_token(self.scanner().current_token());
                        return;
                    }
                    named_imports = self.parse_named_imports(pos);
                }
                _ => {
                    self.report_unexpected_token(self.scanner().current_token());
                    return;
                }
            }
        }
        self.expect_contextual_keyword(self.ast_value_factory().from_string(), Ptr::null(), -1);
        let specifier_loc = *self.scanner().peek_location();
        let module_specifier = self.parse_module_specifier();
        // TODO(42204365): Enable import attributes with source phase import once
        // specified.
        let import_attributes: Ptr<ImportAttributes> = if !matches!(import_phase, ModuleImportPhase::Source) {
            self.parse_import_with_or_assert_clause()
        } else {
            self.zone().make_import_attributes(self.zone())
        };
        self.expect_semicolon();
        // Now that we have all the information, we can make the appropriate
        // declarations.

        // TODO(neis): Would prefer to call declare_variable for each case below rather
        // than above and in parse_named_imports, but then a possible error message
        // would point to the wrong location.  Maybe have a DeclareAt version of
        // Declare that takes a location?

        if !module_namespace_binding.is_null() {
            rt::dcheck!(matches!(import_phase, ModuleImportPhase::Evaluation | ModuleImportPhase::Defer));
            self.module().add_star_import(
                module_namespace_binding,
                module_specifier,
                import_phase,
                import_attributes,
                module_namespace_binding_loc,
                specifier_loc,
                self.zone(),
            );
            // DCHECK_IMPLIES(!is_new, has_error());
        }
        if !import_default_binding.is_null() {
            // DCHECK_IMPLIES(import_phase == ModuleImportPhase::Source, v8_flags.js_source_phase_imports);
            self.module().add_import(
                self.ast_value_factory().default_string(),
                import_default_binding,
                module_specifier,
                import_phase,
                import_attributes,
                import_default_binding_loc,
                specifier_loc,
                self.zone(),
            );
            // DCHECK_IMPLIES(!is_new, has_error());
        }
        if !named_imports.is_null() {
            rt::dcheck!(matches!(import_phase, ModuleImportPhase::Evaluation));
            if named_imports.length() == 0 {
                self.module().add_empty_import(module_specifier, import_attributes, specifier_loc, self.zone());
            } else {
                for import in rt::values(named_imports.begin(), named_imports.end()) {
                    self.module().add_import(
                        import.import_name,
                        import.local_name,
                        module_specifier,
                        import_phase,
                        import_attributes,
                        import.location,
                        specifier_loc,
                        self.zone(),
                    );
                    // DCHECK_IMPLIES(!is_new, has_error());
                }
            }
        }
    }

    pub unsafe fn parse_export_default(&self) -> Ptr<Statement> {
        //  Supports the following productions, starting after the 'default' token:
        //    'export' 'default' HoistableDeclaration
        //    'export' 'default' ClassDeclaration
        //    'export' 'default' AssignmentExpression[In] ';'

        self.expect(TokenValue::Default);
        let default_loc = *self.scanner().location();
        let mut local_names = ZoneList::<Ptr<AstRawString>>::new(1, self.zone());
        let mut result: Ptr<Statement> = Ptr::null();
        let on = self.peek();
        match on {
            TokenValue::Function => {
                result = self.parse_hoistable_declaration::<Ptr<Statement>>(local_names.p(), true);
            }
            TokenValue::Class => {
                self.consume(TokenValue::Class);
                result = self.parse_class_declaration(local_names.p(), true);
            }
            _ => 'switch: {
                if on == TokenValue::Async {
                    if matches!(self.peek_ahead(), TokenValue::Function)
                        && !self.scanner().has_line_terminator_after_next()
                    {
                        self.consume(TokenValue::Async);
                        result = self.parse_async_function_declaration::<Ptr<Statement>>(local_names.p(), true);
                        break 'switch;
                    }
                }
                let pos = self.position();
                let value = self.parse_assignment_expression::<Ptr<Expression>>();
                self.set_function_name(value, self.ast_value_factory().default_string(), Ptr::null());
                let local_name = self.ast_value_factory().dot_default_string();
                local_names.add_2(local_name, self.zone());
                // It's fine to declare this as VariableMode::kConst because the user has
                // no way of writing to it.
                let proxy = self.declare_bound_variable(local_name, VariableMode::Const, pos);
                proxy.var().set_initializer_position(self.position());
                let assignment =
                    self.factory().new_assignment(TokenValue::Init, proxy.cast(), value, NO_SOURCE_POSITION);
                result = self
                    .ignore_completion(
                        self.factory().new_expression_statement(assignment.cast(), NO_SOURCE_POSITION).cast(),
                    )
                    .base
                    .base
                    .p();
                self.expect_semicolon();
            }
        }
        if !result.is_null() {
            // DCHECK_EQ(local_names.length(), 1);
            self.module().add_export(
                *local_names.first(),
                self.ast_value_factory().default_string(),
                default_loc,
                self.zone(),
            );
        }
        result
    }

    /// Generate the next internal variable name for binding an exported namespace
    /// object (used to implement the "export * as" syntax).
    pub unsafe fn next_internal_namespace_export_name(&self) -> Ptr<AstRawString> {
        let prefix = c".ns-export".p();
        rt::scoped!(string, s = string::with_value(prefix, rt::zeroed!(allocator<i8>)));
        {
            rt::temp!(t, string);
            s.append({
                let v = self.number_of_named_namespace_exports;
                self.m().number_of_named_namespace_exports = v.wrapping_add(1);
                to_string(t.p().raw(), v);
                t.live()
            });
        }
        self.ast_value_factory().get_one_byte_string_str(s.c_str())
    }

    pub unsafe fn parse_export_star(&self) {
        let pos = self.position();
        self.consume(TokenValue::Mul);
        if !self.peek_contextual_keyword(self.ast_value_factory().as_string()) {
            // 'export' '*' 'from' ModuleSpecifier ';'
            let loc = *self.scanner().location();
            self.expect_contextual_keyword(self.ast_value_factory().from_string(), Ptr::null(), -1);
            let specifier_loc = *self.scanner().peek_location();
            let module_specifier = self.parse_module_specifier();
            let import_attributes = self.parse_import_with_or_assert_clause();
            self.expect_semicolon();
            self.module().add_star_export(module_specifier, import_attributes, loc, specifier_loc, self.zone());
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

        self.expect_contextual_keyword(self.ast_value_factory().as_string(), Ptr::null(), -1);
        let export_name = self.parse_export_specifier_name();
        let export_name_loc = *self.scanner().location();
        let local_name = self.next_internal_namespace_export_name();
        let local_name_loc = ScannerLocation::invalid();
        self.declare_unbound_variable(local_name, VariableMode::Const, InitializationFlag::CreatedInitialized, pos);
        self.expect_contextual_keyword(self.ast_value_factory().from_string(), Ptr::null(), -1);
        let specifier_loc = *self.scanner().peek_location();
        let module_specifier = self.parse_module_specifier();
        let import_attributes = self.parse_import_with_or_assert_clause();
        self.expect_semicolon();
        self.module().add_star_import(
            local_name,
            module_specifier,
            ModuleImportPhase::Evaluation,
            import_attributes,
            local_name_loc,
            specifier_loc,
            self.zone(),
        );
        // DCHECK(is_new);
        self.module().add_export(local_name, export_name, export_name_loc, self.zone());
    }

    pub unsafe fn parse_export_declaration(&self) -> Ptr<Statement> {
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

        self.expect(TokenValue::Export);
        let mut result: Ptr<Statement> = Ptr::null();
        let mut names = ZoneList::<Ptr<AstRawString>>::new(1, self.zone());
        let mut loc = *self.scanner().peek_location();
        let on = self.peek();
        match on {
            TokenValue::Default => return self.parse_export_default(),
            TokenValue::Mul => {
                self.parse_export_star();
                return self.factory().empty_statement().cast();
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
                rt::local!(SmallZoneVector<ExportClauseData, 8>, export_data = self.parse_export_clause(reserved_loc.p(), string_literal_local_name_loc.p()));
                if self.check_contextual_keyword(self.ast_value_factory().from_string()) {
                    let specifier_loc = *self.scanner().peek_location();
                    let module_specifier = self.parse_module_specifier();
                    let import_attributes = self.parse_import_with_or_assert_clause();
                    self.expect_semicolon();
                    if export_data.empty() {
                        self.module().add_empty_import(module_specifier, import_attributes, specifier_loc, self.zone());
                    } else {
                        for data in rt::each(export_data.begin_mut(), export_data.end_mut()) {
                            self.module().add_export_ast_raw_string(
                                data.local_name,
                                data.export_name,
                                module_specifier,
                                import_attributes,
                                data.location,
                                specifier_loc,
                                self.zone(),
                            );
                        }
                    }
                } else {
                    if reserved_loc.is_valid() {
                        // No FromClause, so reserved words are invalid in ExportClause.
                        self.report_message_at_parser(reserved_loc, MessageTemplate::UnexpectedReserved);
                        return Ptr::null();
                    } else if string_literal_local_name_loc.is_valid() {
                        self.report_message_at_parser(
                            string_literal_local_name_loc,
                            MessageTemplate::ModuleExportNameWithoutFromClause,
                        );
                        return Ptr::null();
                    }
                    self.expect_semicolon();
                    for data in rt::each(export_data.begin_mut(), export_data.end_mut()) {
                        self.module().add_export(data.local_name, data.export_name, data.location, self.zone());
                    }
                }
                return self.factory().empty_statement().cast();
            }
            TokenValue::Function => {
                result = self.parse_hoistable_declaration::<Ptr<Statement>>(names.p(), false);
            }
            TokenValue::Class => {
                self.consume(TokenValue::Class);
                result = self.parse_class_declaration(names.p(), false);
            }
            TokenValue::Var | TokenValue::Let | TokenValue::Const => {
                result = self.parse_variable_statement(VariableDeclarationContext::StatementListItem, names.p());
            }
            _ => 'switch: {
                if on == TokenValue::Async {
                    self.consume(TokenValue::Async);
                    if matches!(self.peek(), TokenValue::Function) && !self.scanner().has_line_terminator_before_next()
                    {
                        result = self.parse_async_function_declaration::<Ptr<Statement>>(names.p(), false);
                        break 'switch;
                    }
                }
                self.report_unexpected_token(self.scanner().current_token());
                return Ptr::null();
            }
        }
        loc.end_pos = self.scanner().location().end_pos;
        let descriptor = self.module();
        for name in rt::values(names.begin_mut(), names.end_mut()) {
            descriptor.add_export(name, name, loc, self.zone());
        }
        result
    }

    pub unsafe fn declare_unbound_variable(
        &self,
        name: Ptr<AstRawString>,
        mode: VariableMode,
        init: InitializationFlag,
        pos: i32,
    ) {
        let mut was_added = false;
        self.declare_variable(
            name,
            VariableKind::NORMAL_VARIABLE,
            mode,
            init,
            self.scope(),
            was_added.p(),
            pos,
            self.end_position(),
        );
        // The variable will be added to the declarations list, but since we are not
        // binding it to anything, we can simply ignore it here.
    }

    pub unsafe fn declare_bound_variable(
        &self,
        name: Ptr<AstRawString>,
        mode: VariableMode,
        pos: i32,
    ) -> Ptr<VariableProxy> {
        rt::dcheck!(!name.is_null());
        let proxy =
            self.factory().new_variable_proxy_ast_raw_string(name, VariableKind::NORMAL_VARIABLE, self.position());
        let mut was_added = false;
        let var = self.declare_variable(
            name,
            VariableKind::NORMAL_VARIABLE,
            mode,
            Variable::default_initialization_flag(mode),
            self.scope(),
            was_added.p(),
            pos,
            self.end_position(),
        );
        proxy.bind_to(var, BindingMode::MarkUse);
        proxy
    }

    pub unsafe fn declare_and_bind_variable(
        &self,
        proxy: Ptr<VariableProxy>,
        kind: VariableKind,
        mode: VariableMode,
        scope: Ptr<Scope>,
        was_added: Ptr<bool>,
        initializer_position: i32,
        binding_mode: BindingMode,
    ) {
        let var = self.declare_variable(
            proxy.raw_name(),
            kind,
            mode,
            Variable::default_initialization_flag(mode),
            scope,
            was_added,
            proxy.position(),
            NO_SOURCE_POSITION,
        );
        var.set_initializer_position(initializer_position);
        proxy.bind_to(var, binding_mode);
    }

    pub unsafe fn declare_variable(
        &self,
        name: Ptr<AstRawString>,
        kind: VariableKind,
        mode: VariableMode,
        init: InitializationFlag,
        scope: Ptr<Scope>,
        was_added: Ptr<bool>,
        begin: i32,
        end: i32,
    ) -> Ptr<Variable> {
        let declaration: Ptr<Declaration> = if matches!(mode, VariableMode::Var) && !scope.is_declaration_scope() {
            self.factory().new_nested_variable_declaration(scope, begin).base.base.p()
        } else {
            self.factory().new_variable_declaration(begin).cast()
        };
        self.declare(declaration, name, kind, mode, init, scope, was_added, begin, end);
        declaration.var()
    }

    pub unsafe fn declare(
        &self,
        declaration: Ptr<Declaration>,
        name: Ptr<AstRawString>,
        variable_kind: VariableKind,
        mode: VariableMode,
        init: InitializationFlag,
        scope: Ptr<Scope>,
        was_added: Ptr<bool>,
        var_begin_pos: i32,
        var_end_pos: i32,
    ) {
        let mut local_ok = true;
        let mut sloppy_mode_block_scope_function_redefinition = false;
        scope.declare_variable(
            declaration,
            name,
            var_begin_pos,
            mode,
            variable_kind,
            init,
            was_added,
            sloppy_mode_block_scope_function_redefinition.p(),
            local_ok.p(),
        );
        if !local_ok {
            // If we only have the start position of a proxy, we can't highlight the
            // whole variable name.  Pretend its length is 1 so that we highlight at
            // least the first character.
            let loc = ScannerLocation::with_beg_pos(
                var_begin_pos,
                if var_end_pos != NO_SOURCE_POSITION { var_end_pos } else { var_begin_pos.wrapping_add(1) },
            );
            if matches!(variable_kind, VariableKind::PARAMETER_VARIABLE) {
                self.report_message_at_parser(loc, MessageTemplate::ParamDupe);
            } else {
                self.report_message_at::<AstRawString>(
                    loc,
                    MessageTemplate::VarRedeclaration,
                    declaration.var().raw_name(),
                );
            }
        } else if sloppy_mode_block_scope_function_redefinition {
            let p = self.use_counts[UseCounterFeature::SloppyModeBlockScopedFunctionRedefinition as usize].p();
            *p.m() = (*p).wrapping_add(1);
        }
    }

    pub unsafe fn build_initialization_block(
        &self,
        parsing_result: Ptr<DeclarationParsingResult<Self, Ptr<Expression>>>,
    ) -> Ptr<Statement> {
        rt::scoped!(ScopedList<Ptr<Statement>>, statements = <ScopedList<Ptr<Statement>>>::new(self.pointer_buffer()));
        for declaration in
            rt::each(parsing_result.declarations.begin_mut().__i, parsing_result.declarations.end_mut().__i)
        {
            if declaration.initializer.is_null() {
                continue;
            }
            self.initialize_variables(statements.p(), parsing_result.descriptor.kind, declaration);
        }
        self.factory().new_block_bool_statement(true, statements.p()).base.base.p()
    }

    pub unsafe fn declare_function(
        &self,
        variable_name: Ptr<AstRawString>,
        function: Ptr<FunctionLiteral>,
        mode: VariableMode,
        kind: VariableKind,
        beg_pos: i32,
        end_pos: i32,
        names: Ptr<ZoneList<Ptr<AstRawString>>>,
    ) -> Ptr<Statement> {
        let declaration = self.factory().new_function_declaration(function, beg_pos).cast::<Declaration>();
        let mut was_added = false;
        self.declare(
            declaration,
            variable_name,
            kind,
            mode,
            InitializationFlag::CreatedInitialized,
            self.scope(),
            was_added.p(),
            beg_pos,
            NO_SOURCE_POSITION,
        );
        if self.info().flags().coverage_enabled() {
            // Force the function to be allocated when collecting source coverage, so
            // that even dead functions get source coverage data.
            declaration.var().set_is_used();
        }
        if !names.is_null() {
            (*names).add_2(variable_name, self.zone());
        }
        if matches!(kind, VariableKind::SLOPPY_BLOCK_FUNCTION_VARIABLE) {
            let init: TokenValue = if self.loop_nesting_depth() > 0 { TokenValue::Assign } else { TokenValue::Init };
            let statement = self.factory().new_sloppy_block_function_statement(end_pos, declaration.var(), init);
            self.get_declaration_scope().declare_sloppy_block_function(statement);
            return statement.cast();
        }
        self.factory().empty_statement().cast()
    }

    pub unsafe fn declare_class(
        &self,
        variable_name: Ptr<AstRawString>,
        value: Ptr<Expression>,
        names: Ptr<ZoneList<Ptr<AstRawString>>>,
        class_token_pos: i32,
        end_pos: i32,
    ) -> Ptr<Statement> {
        let proxy = self.declare_bound_variable(variable_name, VariableMode::Let, class_token_pos);
        proxy.var().set_initializer_position(end_pos);
        if !names.is_null() {
            (*names).add_2(variable_name, self.zone());
        }
        let assignment = self.factory().new_assignment(TokenValue::Init, proxy.cast(), value, class_token_pos);
        self.ignore_completion(self.factory().new_expression_statement(assignment.cast(), NO_SOURCE_POSITION).cast())
            .base
            .base
            .p()
    }

    pub unsafe fn declare_native(&self, name: Ptr<AstRawString>, pos: i32) -> Ptr<Statement> {
        // Make sure that the function containing the native declaration
        // isn't lazily compiled. The extension structures are only
        // accessible while parsing the first time not when reparsing
        // because of lazy compilation.
        self.get_closure_scope().force_eager_compilation_mut();
        // TODO(1240846): It's weird that native function declarations are
        // introduced dynamically when we meet their declarations, whereas
        // other functions are set up when entering the surrounding scope.
        let proxy = self.declare_bound_variable(name, VariableMode::Var, pos);
        let lit = self.factory().new_native_function_literal(name, self.extension(), NO_SOURCE_POSITION);
        self.factory()
            .new_expression_statement(
                self.factory().new_assignment(TokenValue::Init, proxy.cast(), lit.cast(), NO_SOURCE_POSITION).cast(),
                pos,
            )
            .cast()
    }

    pub unsafe fn ignore_completion(&self, statement: Ptr<Statement>) -> Ptr<Block> {
        let block = self.factory().new_block(1, true);
        (*block.statements()).add_2(statement, self.zone());
        block
    }

    pub unsafe fn rewrite_switch_statement(
        &self,
        switch_statement: Ptr<SwitchStatement>,
        scope: Ptr<Scope>,
    ) -> Ptr<Statement> {
        // In order to get the CaseClauses to execute in their own lexical scope,
        // but without requiring downstream code to have special scope handling
        // code for switch statements, desugar into blocks as follows:
        // {  // To group the statements--harmless to evaluate Expression in scope
        //   .tag_variable = Expression;
        //   {  // To give CaseClauses a scope
        //     switch (.tag_variable) { CaseClause* }
        //   }
        // }
        rt::dcheck!(!scope.is_null());
        rt::dcheck!(scope.is_block_scope());
        rt::dcheck!(switch_statement.base.base.base.position() < scope.start_position());
        rt::dcheck!(switch_statement.base.base.base.position() < scope.end_position());
        let switch_block = self.factory().new_block(2, false);
        let tag = switch_statement.tag();
        let tag_variable = self.new_temporary(self.ast_value_factory().dot_switch_tag_string());
        let tag_assign = self.factory().new_assignment(
            TokenValue::Assign,
            self.factory().new_variable_proxy(tag_variable, NO_SOURCE_POSITION).cast(),
            tag,
            tag.position(),
        );
        // Wrap with ignore_completion so the tag isn't returned as the completion
        // value, in case the switch statements don't have a value.
        let tag_statement = self
            .ignore_completion(self.factory().new_expression_statement(tag_assign.cast(), NO_SOURCE_POSITION).cast())
            .base
            .base
            .p();
        (*switch_block.statements()).add_2(tag_statement, self.zone());
        switch_statement.set_tag(self.factory().new_variable_proxy(tag_variable, NO_SOURCE_POSITION).cast());
        let cases_block = self.factory().new_block(1, false);
        (*cases_block.statements()).add_2(switch_statement.base.base.p(), self.zone());
        cases_block.set_scope(scope);
        (*switch_block.statements()).add_2(cases_block.base.base.p(), self.zone());
        switch_block.base.base.p()
    }

    pub unsafe fn initialize_variables(
        &self,
        statements: Ptr<ScopedList<Ptr<Statement>>>,
        kind: VariableKind,
        declaration: Ptr<DeclarationParsingResultDeclaration<Self, Ptr<Expression>>>,
    ) {
        if self.has_error() {
            return;
        }
        rt::dcheck!(!declaration.initializer.is_null());
        let mut pos = declaration.value_beg_pos;
        if pos == NO_SOURCE_POSITION {
            pos = declaration.initializer.position();
        }
        let assignment =
            self.factory().new_assignment(TokenValue::Init, declaration.pattern, declaration.initializer, pos);
        (*statements).add(self.factory().new_expression_statement(assignment.cast(), pos).cast());
    }

    pub unsafe fn rewrite_catch_pattern(&self, catch_info: Ptr<CatchInfo<Self, Ptr<Expression>>>) -> Ptr<Block> {
        rt::dcheck!(!catch_info.pattern.is_null());
        let mut decl = DeclarationParsingResultDeclaration::<Self, Ptr<Expression>>::new(
            catch_info.pattern,
            self.factory().new_variable_proxy(catch_info.variable, NO_SOURCE_POSITION).cast(),
        );
        rt::scoped!(
            ScopedList<Ptr<Statement>>,
            init_statements = <ScopedList<Ptr<Statement>>>::new(self.pointer_buffer())
        );
        self.initialize_variables(init_statements.p(), VariableKind::NORMAL_VARIABLE, decl.p());
        self.factory().new_block_bool_statement(true, init_statements.p())
    }

    pub unsafe fn report_var_redeclaration_in(&self, name: Ptr<AstRawString>, scope: Ptr<Scope>) {
        let range = scope.declarations();
        let begin = range.begin_mut();
        let end = range.end_mut();
        while !begin.eq(end) {
            let decl = *begin.deref();
            if decl.var().raw_name() == name {
                let position = decl.position();
                let location: ScannerLocation = if position == NO_SOURCE_POSITION {
                    ScannerLocation::invalid()
                } else {
                    ScannerLocation::with_beg_pos(position, position.wrapping_add(name.length()))
                };
                self.report_message_at::<AstRawString>(location, MessageTemplate::VarRedeclaration, name);
                return;
            }
            begin.inc();
        }
        unreachable!()
    }

    pub unsafe fn rewrite_try_statement(
        &self,
        mut try_block: Ptr<Block>,
        mut catch_block: Ptr<Block>,
        catch_range: Ptr<SourceRange>,
        finally_block: Ptr<Block>,
        finally_range: Ptr<SourceRange>,
        catch_info: Ptr<CatchInfo<Self, Ptr<Expression>>>,
        pos: i32,
    ) -> Ptr<Statement> {
        // Simplify the AST nodes by converting:
        //   'try B0 catch B1 finally B2'
        // to:
        //   'try { try B0 catch B1 } finally B2'

        if !catch_block.is_null() && !finally_block.is_null() {
            // If we have both, create an inner try/catch.
            let statement =
                self.factory().new_try_catch_statement(try_block, catch_info.scope, catch_block, NO_SOURCE_POSITION);
            self.record_try_catch_statement_source_range(statement, catch_range);
            try_block = self.factory().new_block(1, false);
            (*try_block.statements()).add_2(statement.base.base.p(), self.zone());
            catch_block = Ptr::null(); // Clear to indicate it's been handled.
        }
        if !catch_block.is_null() {
            rt::dcheck!(finally_block.is_null());
            let stmt = self.factory().new_try_catch_statement(try_block, catch_info.scope, catch_block, pos);
            self.record_try_catch_statement_source_range(stmt, catch_range);
            stmt.base.base.p()
        } else {
            rt::dcheck!(!finally_block.is_null());
            let stmt = self.factory().new_try_finally_statement(try_block, finally_block, pos);
            self.record_try_finally_statement_source_range(stmt, finally_range);
            stmt.base.base.p()
        }
    }

    pub unsafe fn parse_generator_function_body(
        &self,
        pos: i32,
        kind: FunctionKind,
        body: Ptr<ScopedList<Ptr<Statement>>>,
    ) {
        // For ES6 Generators, we just prepend the initial yield.
        let initial_yield = self.build_initial_yield(pos, kind);
        (*body).add(self.factory().new_expression_statement(initial_yield, NO_SOURCE_POSITION).cast());
        self.parse_statement_list(body, TokenValue::RightBrace);
    }

    pub unsafe fn parse_async_generator_function_body(
        &self,
        pos: i32,
        kind: FunctionKind,
        body: Ptr<ScopedList<Ptr<Statement>>>,
    ) {
        rt::dcheck!(is_async_generator_function(kind));
        let initial_yield = self.build_initial_yield(pos, kind);
        (*body).add(self.factory().new_expression_statement(initial_yield, NO_SOURCE_POSITION).cast());
        self.parse_statement_list(body, TokenValue::RightBrace);
    }

    pub unsafe fn declare_function_name_var(
        &self,
        function_name: Ptr<AstRawString>,
        function_syntax_kind: FunctionSyntaxKind,
        function_scope: Ptr<DeclarationScope>,
    ) {
        if matches!(function_syntax_kind, FunctionSyntaxKind::NamedExpression)
            && function_scope.lookup_local(function_name).is_null()
        {
            // DCHECK_EQ(function_scope, scope());
            function_scope.declare_function_var(function_name, Ptr::null());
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
    pub unsafe fn rewrite_for_var_in_legacy(&self, for_info: Ptr<ForInfo<Self, Ptr<Expression>>>) -> Ptr<Block> {
        let decl = for_info.parsing_result.declarations.index(0);
        if !is_lexical_variable_mode(for_info.parsing_result.descriptor.mode)
            && !decl.initializer.is_null()
            && decl.pattern.is_variable_proxy()
        {
            let p = self.use_counts[UseCounterFeature::ForInInitializer as usize].p();
            *p.m() = (*p).wrapping_add(1);
            let name = decl.pattern.as_variable_proxy_mut().raw_name();
            let single_var = self.new_unresolved(name);
            single_var.set_is_assigned();
            let init_block = self.factory().new_block(2, true);
            (*init_block.statements()).add_2(
                self.factory()
                    .new_expression_statement(
                        self.factory()
                            .new_assignment(TokenValue::Assign, single_var.cast(), decl.initializer, decl.value_beg_pos)
                            .cast(),
                        NO_SOURCE_POSITION,
                    )
                    .cast(),
                self.zone(),
            );
            return init_block;
        }
        Ptr::null()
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
        &self,
        for_info: Ptr<ForInfo<Self, Ptr<Expression>>>,
        body_block: Ptr<Ptr<Block>>,
        each_variable: Ptr<Ptr<Expression>>,
    ) {
        // DCHECK_EQ(1, for_info->parsing_result.declarations.size());
        let decl = for_info.parsing_result.declarations.index_mut(0);
        let temp = self.new_temporary(self.ast_value_factory().dot_for_string());
        rt::scoped!(
            ScopedList<Ptr<Statement>>,
            each_initialization_statements = <ScopedList<Ptr<Statement>>>::new(self.pointer_buffer())
        );
        // DCHECK_IMPLIES(!has_error(), decl.pattern != nullptr);
        decl.m().initializer = self.factory().new_variable_proxy(temp, for_info.position).cast();
        self.initialize_variables(each_initialization_statements.p(), VariableKind::NORMAL_VARIABLE, decl);
        *body_block.m() = self.factory().new_block(3, false);
        (*(*body_block).statements()).add_2(
            self.factory().new_block_bool_statement(true, each_initialization_statements.p()).base.base.p(),
            self.zone(),
        );
        *each_variable.m() = self.factory().new_variable_proxy(temp, for_info.position).cast();
    }

    /// Create a TDZ for any lexically-bound names in for in/of statements.
    pub unsafe fn create_for_each_statement_tdz(
        &self,
        mut init_block: Ptr<Block>,
        for_info: Ptr<ForInfo<Self, Ptr<Expression>>>,
    ) -> Ptr<Block> {
        if is_lexical_variable_mode(for_info.parsing_result.descriptor.mode) {
            rt::dcheck!(init_block.is_null());
            init_block = self.factory().new_block(1, false);
            for bound_name in rt::values(for_info.bound_names.begin(), for_info.bound_names.end()) {
                // TODO(adamk): This needs to be some sort of special
                // INTERNAL variable that's invisible to the debugger
                // but visible to everything else.
                let tdz_proxy = self.declare_bound_variable(bound_name, VariableMode::Let, NO_SOURCE_POSITION);
                tdz_proxy.var().set_initializer_position(self.position());
            }
        }
        init_block
    }

    pub unsafe fn desugar_let_bindings_in_for_statement(
        &self,
        loop_: Ptr<ForStatement>,
        init: Ptr<Statement>,
        cond: Ptr<Expression>,
        next: Ptr<Statement>,
        body: Ptr<Statement>,
        inner_scope: Ptr<Scope>,
        for_info: Ptr<ForInfo<Self, Ptr<Expression>>>,
    ) -> Ptr<Statement> {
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

        // DCHECK_GT(for_info.bound_names.length(), 0);
        rt::dcheck!(matches!(for_info.parsing_result.descriptor.mode, VariableMode::Let));
        rt::scoped!(ScopedList<Ptr<Variable>>, temps = <ScopedList<Ptr<Variable>>>::new(self.pointer_buffer()));
        let outer_block = self.factory().new_block(for_info.bound_names.length().wrapping_add(4), false);
        // Add statement: let x = i.
        (*outer_block.statements()).add_2(init, self.zone());
        let temp_name = self.ast_value_factory().dot_for_string();
        // For each let variable x:
        //   make statement: temp_x = x.
        for bound_name in rt::values(for_info.bound_names.begin(), for_info.bound_names.end()) {
            let proxy = self.new_unresolved(bound_name);
            let temp = self.new_temporary(temp_name);
            let temp_proxy = self.factory().new_variable_proxy(temp, NO_SOURCE_POSITION);
            let assignment =
                self.factory().new_assignment(TokenValue::Assign, temp_proxy.cast(), proxy.cast(), NO_SOURCE_POSITION);
            let assignment_statement =
                self.factory().new_expression_statement(assignment.cast(), NO_SOURCE_POSITION).cast::<Statement>();
            (*outer_block.statements()).add_2(assignment_statement, self.zone());
            temps.add(temp);
        }
        let mut first: Ptr<Variable> = Ptr::null();
        // Make statement: first = 1.
        if !next.is_null() {
            first = self.new_temporary(temp_name);
            let first_proxy = self.factory().new_variable_proxy(first, NO_SOURCE_POSITION);
            let const1 = self.factory().new_smi_literal(1, NO_SOURCE_POSITION).cast::<Expression>();
            let assignment =
                self.factory().new_assignment(TokenValue::Assign, first_proxy.cast(), const1, NO_SOURCE_POSITION);
            let assignment_statement =
                self.factory().new_expression_statement(assignment.cast(), NO_SOURCE_POSITION).cast::<Statement>();
            (*outer_block.statements()).add_2(assignment_statement, self.zone());
        }
        // make statement: undefined;
        (*outer_block.statements()).add_2(
            self.factory()
                .new_expression_statement(
                    self.factory().new_undefined_literal(NO_SOURCE_POSITION).cast(),
                    NO_SOURCE_POSITION,
                )
                .cast(),
            self.zone(),
        );
        // Make statement: outer: for (;;)
        // Note that we don't actually create the label, or set this loop up as an
        // explicit break target, instead handing it directly to those nodes that
        // need to know about it. This should be safe because we don't run any code
        // in this function that looks up break targets.
        let outer_loop = self.factory().new_for_statement(NO_SOURCE_POSITION);
        (*outer_block.statements()).add_2(outer_loop.base.base.base.p(), self.zone());
        outer_block.set_scope(self.scope());
        let inner_block = self.factory().new_block(3, false);
        {
            let _block_state = rt::scoped(ParserBaseBlockState::<Self>::new(self.scope.p(), inner_scope));
            let ignore_completion_block = self.factory().new_block(for_info.bound_names.length().wrapping_add(3), true);
            rt::scoped!(
                ScopedList<Ptr<Variable>>,
                inner_vars = <ScopedList<Ptr<Variable>>>::new(self.pointer_buffer())
            );
            // For each let variable x:
            //    make statement: let x = temp_x.
            let mut i: i32 = 0;
            while i < for_info.bound_names.length() {
                let proxy =
                    self.declare_bound_variable(*for_info.bound_names.index(i), VariableMode::Let, NO_SOURCE_POSITION);
                inner_vars.add(proxy.var());
                let temp_proxy = self.factory().new_variable_proxy(*temps.at_mut(i), NO_SOURCE_POSITION);
                let assignment = self.factory().new_assignment(
                    TokenValue::Init,
                    proxy.cast(),
                    temp_proxy.cast(),
                    NO_SOURCE_POSITION,
                );
                let assignment_statement =
                    self.factory().new_expression_statement(assignment.cast(), NO_SOURCE_POSITION).cast::<Statement>();
                let declaration_pos = for_info.parsing_result.descriptor.declaration_pos;
                rt::dcheck!(declaration_pos != NO_SOURCE_POSITION);
                proxy.var().set_initializer_position(declaration_pos);
                (*ignore_completion_block.statements()).add_2(assignment_statement, self.zone());
                i += 1;
            }
            // Make statement: if (first == 1) { first = 0; } else { next; }
            if !next.is_null() {
                rt::dcheck!(!first.is_null());
                // Make compare expression: first == 1.
                let const1 = self.factory().new_smi_literal(1, NO_SOURCE_POSITION).cast::<Expression>();
                let first_proxy = self.factory().new_variable_proxy(first, NO_SOURCE_POSITION);
                let compare = self
                    .factory()
                    .new_compare_operation(TokenValue::Eq, first_proxy.cast(), const1, NO_SOURCE_POSITION)
                    .cast::<Expression>();
                // Make statement: first = 0.
                let first_proxy = self.factory().new_variable_proxy(first, NO_SOURCE_POSITION);
                let const0 = self.factory().new_smi_literal(0, NO_SOURCE_POSITION).cast::<Expression>();
                let assignment =
                    self.factory().new_assignment(TokenValue::Assign, first_proxy.cast(), const0, NO_SOURCE_POSITION);
                let clear_first =
                    self.factory().new_expression_statement(assignment.cast(), NO_SOURCE_POSITION).cast::<Statement>();
                let clear_first_or_next =
                    self.factory().new_if_statement(compare, clear_first, next, NO_SOURCE_POSITION).cast::<Statement>();
                (*ignore_completion_block.statements()).add_2(clear_first_or_next, self.zone());
            }
            let flag = self.new_temporary(temp_name);
            // Make statement: flag = 1.
            let flag_proxy = self.factory().new_variable_proxy(flag, NO_SOURCE_POSITION);
            let const1 = self.factory().new_smi_literal(1, NO_SOURCE_POSITION).cast::<Expression>();
            let assignment =
                self.factory().new_assignment(TokenValue::Assign, flag_proxy.cast(), const1, NO_SOURCE_POSITION);
            let assignment_statement =
                self.factory().new_expression_statement(assignment.cast(), NO_SOURCE_POSITION).cast::<Statement>();
            (*ignore_completion_block.statements()).add_2(assignment_statement, self.zone());
            // Make statement: if (!cond) break.
            if !cond.is_null() {
                let stop =
                    self.factory().new_break_statement(outer_loop.base.base.p(), NO_SOURCE_POSITION).base.base.p();
                let noop = self.factory().empty_statement().cast::<Statement>();
                (*ignore_completion_block.statements())
                    .add_2(self.factory().new_if_statement(cond, noop, stop, cond.position()).cast(), self.zone());
            }
            (*inner_block.statements()).add_2(ignore_completion_block.base.base.p(), self.zone());
            // Make cond expression for main loop: flag == 1.
            let const1 = self.factory().new_smi_literal(1, NO_SOURCE_POSITION).cast::<Expression>();
            let flag_proxy = self.factory().new_variable_proxy(flag, NO_SOURCE_POSITION);
            let flag_cond = self
                .factory()
                .new_compare_operation(TokenValue::Eq, flag_proxy.cast(), const1, NO_SOURCE_POSITION)
                .cast::<Expression>();
            // Create chain of expressions "flag = 0, temp_x = x, ..."
            // Make expression: flag = 0.
            let flag_proxy = self.factory().new_variable_proxy(flag, NO_SOURCE_POSITION);
            let const0 = self.factory().new_smi_literal(0, NO_SOURCE_POSITION).cast::<Expression>();
            let mut compound_next = self
                .factory()
                .new_assignment(TokenValue::Assign, flag_proxy.cast(), const0, NO_SOURCE_POSITION)
                .cast::<Expression>();
            // Make the comma-separated list of temp_x = x assignments.
            let inner_var_proxy_pos = self.scanner().location().beg_pos;
            let mut i: i32 = 0;
            while i < for_info.bound_names.length() {
                let temp_proxy = self.factory().new_variable_proxy(*temps.at_mut(i), NO_SOURCE_POSITION);
                let proxy = self.factory().new_variable_proxy(*inner_vars.at_mut(i), inner_var_proxy_pos);
                let assignment = self.factory().new_assignment(
                    TokenValue::Assign,
                    temp_proxy.cast(),
                    proxy.cast(),
                    NO_SOURCE_POSITION,
                );
                compound_next = self
                    .factory()
                    .new_binary_operation(TokenValue::Comma, compound_next, assignment.cast(), NO_SOURCE_POSITION)
                    .cast();
                i += 1;
            }
            let compound_next_statement =
                self.factory().new_expression_statement(compound_next, NO_SOURCE_POSITION).cast::<Statement>();
            // Make statement: labels: for (; flag == 1; flag = 0, temp_x = x)
            // Note that we reuse the original loop node, which retains its labels
            // and ensures that any break or continue statements in body point to
            // the right place.
            loop_.initialize(Ptr::null(), flag_cond, compound_next_statement, body);
            (*inner_block.statements()).add_2(loop_.base.base.base.p(), self.zone());
            // Make statement: {{if (flag == 1) break;}}
            // Make compare expression: flag == 1.
            let const1 = self.factory().new_smi_literal(1, NO_SOURCE_POSITION).cast::<Expression>();
            let flag_proxy = self.factory().new_variable_proxy(flag, NO_SOURCE_POSITION);
            let compare = self
                .factory()
                .new_compare_operation(TokenValue::Eq, flag_proxy.cast(), const1, NO_SOURCE_POSITION)
                .cast::<Expression>();
            let stop = self.factory().new_break_statement(outer_loop.base.base.p(), NO_SOURCE_POSITION).base.base.p();
            let empty = self.factory().empty_statement().cast::<Statement>();
            let if_flag_break =
                self.factory().new_if_statement(compare, stop, empty, NO_SOURCE_POSITION).cast::<Statement>();
            (*inner_block.statements()).add_2(self.ignore_completion(if_flag_break).base.base.p(), self.zone());
            inner_block.set_scope(inner_scope);
        }
        outer_loop.initialize(Ptr::null(), Ptr::null(), Ptr::null(), inner_block.base.base.p());
        outer_block.base.base.p()
    }
}

impl ParserFormalParameters {
    pub unsafe fn validate_duplicate(&self, parser: Ptr<Parser>) {
        if self.has_duplicate() {
            parser.report_message_at_parser(self.duplicate_loc, MessageTemplate::ParamDupe);
        }
    }

    pub unsafe fn validate_strict_mode(&self, parser: Ptr<Parser>) {
        if self.strict_error_loc.is_valid() {
            parser.report_message_at_parser(self.strict_error_loc, self.strict_error_message);
        }
    }
}

impl Parser {
    pub unsafe fn add_arrow_function_formal_parameters(
        &self,
        parameters: Ptr<ParserFormalParameters>,
        mut expr: Ptr<Expression>,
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
        if expr.is_nary_operation() {
            let nary = expr.as_nary_operation();
            // The classifier has already run, so we know that the expression is a valid
            // arrow function formals production.
            rt::dcheck!(matches!(nary.op(), TokenValue::Comma));
            // Each op position is the end position of the *previous* expr, with the
            // second (i.e. first "subsequent") op position being the end position of
            // the first child expression.
            let mut next = nary.first();
            let mut i: usize = 0;
            while i < nary.subsequent_length() {
                self.add_arrow_function_formal_parameters(parameters, next, nary.subsequent_op_position(i));
                next = nary.subsequent(i);
                i += 1;
            }
            self.add_arrow_function_formal_parameters(parameters, next, end_pos);
            return;
        }
        // For the binary case, we recurse on the left-hand side of binary comma
        // expressions.
        if expr.is_binary_operation() {
            let binop = expr.as_binary_operation();
            // The classifier has already run, so we know that the expression is a valid
            // arrow function formals production.
            rt::dcheck!(matches!(binop.op(), TokenValue::Comma));
            let left = binop.left();
            let right = binop.right();
            let comma_pos = binop.position();
            self.add_arrow_function_formal_parameters(parameters, left, comma_pos);
            // LHS of comma expression should be unparenthesized.
            expr = right;
        }
        // Only the right-most expression may be a rest parameter.
        rt::dcheck!(!parameters.has_rest);
        let is_rest = expr.is_spread();
        if is_rest {
            expr = expr.as_spread().expression();
            parameters.m().has_rest = true;
        }
        rt::dcheck!(!parameters.is_simple || !is_rest);
        rt::dcheck!(!parameters.is_simple || expr.base.is_variable_proxy());
        let mut initializer: Ptr<Expression> = Ptr::null();
        if expr.is_assignment() {
            let assignment = expr.as_assignment();
            // DCHECK(!assignment->IsCompoundAssignment());
            initializer = assignment.value();
            expr = assignment.target();
        }
        self.add_formal_parameter(parameters, expr, initializer, end_pos, is_rest);
    }

    pub unsafe fn declare_arrow_function_formal_parameters(
        &self,
        parameters: Ptr<ParserFormalParameters>,
        expr: Ptr<Expression>,
        params_loc: Ptr<ScannerLocation>,
    ) {
        if expr.is_empty_parentheses() || self.has_error() {
            return;
        }
        self.add_arrow_function_formal_parameters(parameters, expr, params_loc.end_pos);
        // receiver
        if parameters.arity.wrapping_add(1) > Code::MAX_ARGUMENTS {
            self.report_message_at_parser(*params_loc, MessageTemplate::MalformedArrowFunParamList);
            return;
        }
        self.declare_formal_parameters(parameters);
        rt::dcheck!(!parameters.is_simple || parameters.scope.has_simple_parameters());
    }

    pub unsafe fn reindex_arrow_function_formal_parameters(
        &self,
        parameters: Ptr<ParserFormalParameters>,
        scope: Ptr<AllowReindexScope>,
    ) {
        // Make space for the arrow function above the formal parameters.
        rt::object!(reindexer = AstFunctionLiteralIdReindexer::construct(self.stack_limit, 1));
        let begin = parameters.params.begin_mut();
        let end = parameters.params.end_mut();
        while !begin.eq(end) {
            let p = *begin.deref();
            if !p.pattern.is_null() {
                reindexer.reindex(p.pattern, scope);
            }
            if !p.initializer().is_null() {
                reindexer.reindex(p.initializer(), scope);
            }
            if reindexer.has_stack_overflow() {
                reindexer.clear_stack_overflow();
                self.set_stack_overflow();
                return;
            }
            begin.inc();
        }
    }

    pub unsafe fn reindex_computed_member_name(&self, computed_name: Ptr<Expression>, scope: Ptr<AllowReindexScope>) {
        // Make space for the member initializer function above the computed property
        // name.
        rt::object!(reindexer = AstFunctionLiteralIdReindexer::construct(self.stack_limit, 1));
        reindexer.reindex(computed_name, scope);
        if reindexer.has_stack_overflow() {
            reindexer.clear_stack_overflow();
            self.set_stack_overflow();
        }
    }

    pub unsafe fn prepare_generator_variables(&self) {
        // Calling a generator returns a generator object.  That object is stored
        // in a temporary variable, a definition that is used by "yield"
        // expressions.
        self.function_state
            .scope()
            .declare_generator_object_var(self.ast_value_factory().dot_generator_object_string());
    }

    pub unsafe fn parse_function_literal(
        &self,
        mut function_name: Ptr<AstRawString>,
        function_name_location: ScannerLocation,
        function_name_validity: FunctionNameValidity,
        kind: FunctionKind,
        function_token_pos: i32,
        function_syntax_kind: FunctionSyntaxKind,
        mut language_mode: LanguageMode,
        arguments_for_wrapped_function: Ptr<ZoneList<Ptr<AstRawString>>>,
    ) -> Ptr<FunctionLiteral> {
        // Function ::
        //   '(' FormalParameterList? ')' '{' FunctionBody '}'
        //
        // Getter ::
        //   '(' ')' '{' FunctionBody '}'
        //
        // Setter ::
        //   '(' PropertySetParameterList ')' '{' FunctionBody '}'

        let is_wrapped = matches!(function_syntax_kind, FunctionSyntaxKind::Wrapped);
        rt::dcheck!(is_wrapped == !arguments_for_wrapped_function.is_null());
        let pos: i32 = if function_token_pos == NO_SOURCE_POSITION { self.peek_position() } else { function_token_pos };
        rt::dcheck!(NO_SOURCE_POSITION != pos);
        // Anonymous functions were passed either the empty symbol or a null
        // handle as the function name.  Remember if we were passed a non-empty
        // handle to decide whether to invoke function name inference.
        let should_infer_name = function_name.is_null();
        // We want a non-null handle as the function name by default. We will handle
        // the "function does not have a shared name" case later.
        if should_infer_name {
            function_name = self.ast_value_factory().empty_string();
        }
        let compile_hint_position = self.peek_position();
        let mut eager_compile_hint: EagerCompileHint = if self.function_state.next_function_is_likely_called()
            || is_wrapped
            || self.parsing_dynamic_function_declaration
            || (self.info().flags().compile_hints_magic_enabled()
                && self.scanner().saw_magic_comment_compile_hints_all())
            || (self.info().flags().compile_hints_per_function_magic_enabled()
                && self.scanner().has_per_function_compile_hint(compile_hint_position))
        {
            EagerCompileHint::ShouldEagerCompile
        } else {
            self.default_eager_compile_hint()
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
        rt::dcheck!(!self.parse_lazily() || self.info().flags().allow_lazy_compile());
        // DCHECK_IMPLIES(parse_lazily(), has_error() || allow_lazy);
        rt::dcheck!(!self.parse_lazily() || self.extension().is_null());
        eager_compile_hint = self.get_embedder_compile_hint(eager_compile_hint, compile_hint_position);
        let is_lazy = matches!(eager_compile_hint, EagerCompileHint::ShouldLazyCompile);
        let is_top_level = self.allows_lazy_parsing_without_unresolved_variables();
        let is_eager_top_level_function = !is_lazy && is_top_level;
        let timer = ElapsedTimer::new();
        if V8_FLAGS.log_function_events.to_value() {
            timer.start();
        }
        // Determine whether we can lazy parse the inner function. Lazy compilation
        // has to be enabled, which is either forced by overall parse flags or via a
        // ScopedModification.
        let can_preparse = self.parse_lazily();
        // Determine whether we can post any parallel compile tasks. Preparsing must
        // be possible, there has to be a dispatcher, and the character stream must be
        // cloneable.
        let can_post_parallel_task = can_preparse
            && !self.info().dispatcher().is_null()
            && self.scanner().stream().can_be_cloned_for_parallel_access();
        // If parallel compile tasks are enabled, and this isn't a re-parse, enable
        // parallel compile for the subset of functions as defined by flags.
        let mut should_post_parallel_task = can_post_parallel_task
            && !self.flags().is_reparse()
            && ((is_eager_top_level_function && self.flags().post_parallel_compile_tasks_for_eager_toplevel())
                || (is_lazy && self.flags().post_parallel_compile_tasks_for_lazy()));
        // Determine whether we should lazy parse the inner function. This will be
        // when either the function is lazy by inspection, or when we force it to be
        // preparsed now so that we can then post a parallel full parse & compile task
        // for it.
        let should_preparse = can_preparse && (is_lazy || should_post_parallel_task);
        rt::scoped!(ScopedList<Ptr<Statement>>, body = <ScopedList<Ptr<Statement>>>::new(self.pointer_buffer()));
        let mut expected_property_count: i32 = 0;
        let mut suspend_count: i32 = -1;
        let mut num_parameters: i32 = -1;
        let mut function_length: i32 = -1;
        let mut has_duplicate_parameters = false;
        let function_literal_id = self.get_next_info_id();
        let mut produced_preparse_data: Ptr<ProducedPreparseData> = Ptr::null();
        // Inner functions will be parsed using a temporary Zone. After parsing, we
        // will migrate unresolved variable into a Scope in the main Zone.
        let parse_zone: Ptr<Zone> = if should_preparse { self.preparser_zone.p() } else { self.zone() };
        // This Scope lives in the main zone. We'll migrate data into that zone later.
        let scope = self.new_function_scope(kind, parse_zone);
        self.set_language_mode(scope.cast(), language_mode);
        if matches!(function_syntax_kind, FunctionSyntaxKind::Declaration) {
            if self.flags().is_reparse() && !self.flags().is_toplevel() && scope.outer_scope() == self.original_scope {
                scope.set_is_hoisted_in_context(self.flags().is_hoisted_in_context());
            } else {
                scope.set_is_hoisted_in_context(true);
            }
        }
        if is_wrapped {
            scope.set_is_wrapped_function();
        }
        if !is_wrapped && !self.check(TokenValue::LeftParen) {
            self.report_unexpected_token(self.next());
            return Ptr::null();
        }
        scope.set_start_position(self.position());
        // Eager or lazy parse? If is_lazy_top_level_function, we'll parse
        // lazily. We'll call skip_function, which may decide to
        // abort lazy parsing if it suspects that wasn't a good idea. If so (in
        // which case the parser is expected to have backtracked), or if we didn't
        // try to lazy parse in the first place, we'll have to parse eagerly.
        let did_preparse_successfully = should_preparse
            && self.skip_function(
                function_literal_id,
                function_name,
                kind,
                function_syntax_kind,
                scope,
                num_parameters.p(),
                function_length.p(),
                produced_preparse_data.p(),
            );
        if !did_preparse_successfully {
            // If skipping aborted, it rewound the scanner until before the lparen.
            // Consume it in that case.
            if should_preparse {
                self.consume(TokenValue::LeftParen);
            }
            should_post_parallel_task = false;
            self.parse_function_statement(
                body.p(),
                function_name,
                pos,
                kind,
                function_syntax_kind,
                scope,
                num_parameters.p(),
                function_length.p(),
                has_duplicate_parameters.p(),
                expected_property_count.p(),
                suspend_count.p(),
                arguments_for_wrapped_function,
            );
            if should_preparse {
                check!(self.has_error(), c"has_error()");
                return Ptr::null();
            }
        }
        if V8_FLAGS.log_function_events.to_value() {
            let ms = timer.elapsed().in_milliseconds_f();
            let event_name: Ptr<i8> = if should_preparse {
                if is_top_level { c"preparse-no-resolution".p() } else { c"preparse-resolution".p() }
            } else {
                c"full-parse".p()
            };
            self.v8_file_logger.function_event_str(
                event_name,
                self.flags().script_id(),
                ms,
                scope.start_position(),
                scope.end_position(),
                function_name.raw_data().cast(),
                function_name.byte_length() as usize,
                function_name.is_one_byte(),
            );
        }
        // Validate function name. We can do this only after parsing the function,
        // since the function can declare itself strict.
        language_mode = scope.language_mode();
        self.check_function_name(language_mode, function_name, function_name_validity, function_name_location.p());
        if is_strict(language_mode) {
            self.check_strict_octal_literal(scope.start_position(), scope.end_position());
        }
        let duplicate_parameters: ParameterFlag = if has_duplicate_parameters {
            ParameterFlag::HasDuplicateParameters
        } else {
            ParameterFlag::NoDuplicateParameters
        };
        // Note that the FunctionLiteral needs to be created in the main Zone again.
        let function_literal = self.factory().new_function_literal(
            function_name,
            scope,
            body.p(),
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
        function_literal.set_function_token_position(function_token_pos);
        function_literal.set_suspend_count(suspend_count);
        self.record_function_literal_source_range(function_literal);
        if should_post_parallel_task && !self.has_error() {
            function_literal.set_should_parallel_compile();
        }
        if should_infer_name {
            self.fni.add_function(function_literal);
        }
        function_literal
    }

    /// Whether the body of an arrow function inside of another function can be
    /// skipped, if it's a block.
    pub unsafe fn can_skip_inner_arrow_function(
        &self,
        parameters: Ptr<ParserFormalParameters>,
        can_preparse: bool,
    ) -> bool {
        // Functions in the head were parsed before it was clear that they are part of
        // this function, so its preparse data would lack them.
        if !can_preparse || !parameters.is_simple {
            return false;
        }
        // If there is preparse data, PreParser::parse_arrow_function_literal has decided
        // this already.
        if self.consumed_preparse_data.is_null() {
            return true;
        }
        rt::object!(unparked_scope = UnparkedScopeIfOnBackground::construct(self.local_isolate));
        self.consumed_preparse_data.has_skippable_function_at(parameters.scope.start_position())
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
        &self,
        function_literal_id: i32,
        function_name: Ptr<AstRawString>,
        kind: FunctionKind,
        function_syntax_kind: FunctionSyntaxKind,
        function_scope: Ptr<DeclarationScope>,
        num_parameters: Ptr<i32>,
        function_length: Ptr<i32>,
        produced_preparse_data: Ptr<Ptr<ProducedPreparseData>>,
    ) -> bool {
        rt::object!(
            function_state = ParserBaseFunctionState::<Self, Ptr<BreakableStatement>>::construct(
                self.function_state.p(),
                self.scope.p(),
                function_scope
            )
        );
        function_scope.set_zone(self.preparser_zone.p());
        rt::dcheck!(NO_SOURCE_POSITION != Scope::start_position(&*function_scope));
        rt::dcheck!(NO_SOURCE_POSITION == self.parameters_end_pos);
        // DCHECK_IMPLIES(is_arrow_function(kind), scanner()->current_token() == Token::Arrow);
        // FIXME(marja): There are 2 ways to skip functions now. Unify them.
        if !self.consumed_preparse_data.is_null() {
            let mut end_position: i32 = 0;
            let mut language_mode = LanguageMode::Sloppy;
            let mut num_inner_infos: i32 = 0;
            let mut uses_super_property = false;
            if self.stack_overflow() {
                return true;
            }
            {
                rt::object!(unparked_scope = UnparkedScopeIfOnBackground::construct(self.local_isolate));
                *produced_preparse_data.m() = self.consumed_preparse_data.get_data_for_skippable_function(
                    self.main_zone(),
                    function_scope.start_position(),
                    end_position.p(),
                    num_parameters,
                    function_length,
                    num_inner_infos.p(),
                    uses_super_property.p(),
                    language_mode.p(),
                );
            }
            function_scope.outer_scope().set_must_use_preparse_data();
            function_scope.set_is_skipped_function(true);
            function_scope.set_end_position(end_position);
            self.scanner().seek_forward(end_position.wrapping_sub(1));
            self.expect(TokenValue::RightBrace);
            self.set_language_mode(function_scope.cast(), language_mode);
            if uses_super_property {
                function_scope.record_outer_super_property_usage();
            }
            self.skip_infos(num_inner_infos);
            function_scope.reset_after_preparsing(self.ast_value_factory, false);
            return true;
        }
        if !self.parallel_preparser.is_null()
            && self.skip_function_of_other_thread(
                function_name,
                kind,
                function_syntax_kind,
                function_scope,
                num_parameters,
                function_length,
                produced_preparse_data,
            )
        {
            return true;
        }
        let bookmark = BookmarkScope::new(self.scanner());
        bookmark.set(function_scope.start_position() as usize);
        let mut unresolved_private_tail = ThreadedListBaseIterator::<VariableProxy, UnresolvedNext>::new();
        rt::local!(private_name_scope_iter = PrivateNameScopeIterator::construct(function_scope.cast()));
        if !private_name_scope_iter.done() {
            unresolved_private_tail = private_name_scope_iter.get_scope().get_unresolved_private_name_tail();
        }
        // With no cached data, we partially parse the function, without building an
        // AST. This gathers the data needed to build a lazy function.
        self.reusable_preparser().set_max_drift(self.max_drift());
        let result = self.reusable_preparser().pre_parse_function_i32(
            function_literal_id,
            function_name,
            kind,
            function_syntax_kind,
            function_scope,
            self.use_counts.p().cast(),
            produced_preparse_data,
        );
        if matches!(result, PreParseResult::PreParseStackOverflow) {
            // Propagate stack overflow.
            self.set_stack_overflow();
        } else if self.pending_error_handler_mut().has_error_unidentifiable_by_preparser() {
            // Make sure we don't re-preparse inner functions of the aborted function.
            // The error might be in an inner function.
            self.m().allow_lazy = false;
            self.m().mode = ParserMode::PARSE_EAGERLY;
            // DCHECK(!pending_error_handler()->stack_overflow());
            // If we encounter an error that the preparser can not identify we reset to
            // the state before preparsing. The caller may then fully parse the function
            // to identify the actual error.
            bookmark.apply();
            if !private_name_scope_iter.done() {
                private_name_scope_iter.get_scope().reset_unresolved_private_name_tail(unresolved_private_tail);
            }
            function_scope.reset_after_preparsing(self.ast_value_factory, true);
            self.pending_error_handler_mut().clear_unidentifiable_error();
            return false;
        } else if !self.pending_error_handler_mut().has_pending_error() {
            // DCHECK(!pending_error_handler()->stack_overflow());
            // The preparser doesn't know of tagged templates that the parser has seen.
            if !self.reusable_preparser().allow_eval_cache() {
                self.set_allow_eval_cache(false);
            }
            let logger = self.reusable_preparser().logger();
            function_scope.set_end_position(logger.end());
            self.expect(TokenValue::RightBrace);
            self.m().total_preparse_skipped = self
                .total_preparse_skipped
                .wrapping_add(function_scope.end_position().wrapping_sub(function_scope.start_position()));
            *num_parameters.m() = logger.num_parameters();
            *function_length.m() = logger.function_length();
            self.skip_infos(logger.num_inner_infos());
            if !private_name_scope_iter.done() {
                private_name_scope_iter
                    .get_scope()
                    .migrate_unresolved_private_name_tail(self.factory(), unresolved_private_tail);
            }
            function_scope.analyze_partially(self.p(), self.factory(), self.maybe_parsing_arrowhead());
        }
        true
    }

    /// The same if another thread has preparsed the function. Otherwise returns
    /// false and doesn't change anything.
    pub unsafe fn skip_function_of_other_thread(
        &self,
        function_name: Ptr<AstRawString>,
        kind: FunctionKind,
        function_syntax_kind: FunctionSyntaxKind,
        function_scope: Ptr<DeclarationScope>,
        num_parameters: Ptr<i32>,
        function_length: Ptr<i32>,
        produced_preparse_data: Ptr<Ptr<ProducedPreparseData>>,
    ) -> bool {
        let function = self.parallel_preparser.find(
            Ptr::to(&mut PreparsedFunctionStart {
                position: function_scope.start_position(),
                kind,
                syntax_kind: function_syntax_kind,
                language_mode: function_scope.language_mode(),
            }),
            function_name,
        );
        if function.is_null() || !function.fits_into(function_scope.outer_scope()) {
            return false;
        }
        function_scope.set_end_position(function.end_position);
        self.scanner().seek_forward(function.end_position.wrapping_sub(1));
        self.expect(TokenValue::RightBrace);
        self.m().total_preparse_skipped = self
            .total_preparse_skipped
            .wrapping_add(function_scope.end_position().wrapping_sub(function_scope.start_position()));
        *num_parameters.m() = function.num_parameters;
        *function_length.m() = function.function_length;
        *produced_preparse_data.m() = function.produced_preparse_data;
        self.skip_infos(function.num_inner_infos);
        function_scope.set_language_mode(function.language_mode);
        if function.uses_super_property {
            function_scope.record_super_property_usage();
        }
        if function.uses_outer_this {
            function_scope.record_outer_this_usage();
        }
        if function.needs_private_name_context_chain_recalc {
            function_scope.record_needs_private_name_context_chain_recalc();
        }
        if !function.allow_eval_cache {
            self.set_allow_eval_cache(false);
            self.reusable_preparser().set_allow_eval_cache(false);
        }
        for feature in rt::values(function.use_counters.begin(), function.use_counters.end()) {
            self.count_usage(feature);
        }
        if !function.private_names.empty() {
            rt::local!(private_name_scope_iter = PrivateNameScopeIterator::construct(function_scope.cast()));
            for reference in rt::each(function.private_names.begin(), function.private_names.end()) {
                private_name_scope_iter.add_unresolved_private_name(
                    self.new_raw_variable(self.ast_value_factory().copy(reference.name), reference.position),
                );
            }
        }
        if !function_scope.outer_scope().is_script_scope() || self.maybe_parsing_arrowhead() {
            for reference in rt::each(function.free_variables.begin(), function.free_variables.end()) {
                (*self.free_variables()).add_free_variables_reference(FreeVariablesReference {
                    name: self.ast_value_factory().copy(reference.name),
                    position: reference.position,
                    is_assigned: reference.is_assigned,
                });
            }
        }
        function_scope.analyze_partially(self.p(), self.factory(), self.maybe_parsing_arrowhead());
        true
    }

    /// Lets other threads preparse functions of the script {source}, if it's large
    /// enough. There can't be a garbage collection before they are stopped.
    pub unsafe fn start_parallel_preparser(&self, info: Ptr<ParseInfo>, source: TaggedObject) {
        if !self.allow_lazy || self.has_error() {
            return;
        }
        info.set_parallel_preparser(ParallelPreparser::start(
            info,
            cast::<String, Object, _, _>(source),
            self.has_module_in_scope_chain(),
        ));
        self.m().parallel_preparser = info.parallel_preparser();
    }

    pub unsafe fn stop_parallel_preparser(&self) {
        if self.parallel_preparser.is_null() {
            return;
        }
        self.parallel_preparser.stop();
        self.m().parallel_preparser = Ptr::null();
        if !self.reusable_preparser.is_null() {
            self.reusable_preparser.set_parallel_preparser(Ptr::null());
        }
    }

    pub unsafe fn build_parameter_initialization_block(&self, parameters: Ptr<ParserFormalParameters>) -> Ptr<Block> {
        rt::dcheck!(!parameters.is_simple);
        // DCHECK(scope()->is_function_scope());
        // DCHECK_EQ(scope(), parameters.scope);
        rt::scoped!(
            ScopedList<Ptr<Statement>>,
            init_statements = <ScopedList<Ptr<Statement>>>::new(self.pointer_buffer())
        );
        let mut index: i32 = 0;
        let begin = parameters.params.begin();
        let end = parameters.params.end();
        while !begin.eq(end) {
            {
                let parameter = begin.deref();
                let mut initial_value = self
                    .factory()
                    .new_variable_proxy(parameters.scope.parameter(index), NO_SOURCE_POSITION)
                    .cast::<Expression>();
                if !parameter.initializer().is_null() {
                    // IS_UNDEFINED($param) ? initializer : $param

                    let condition = self.factory().new_compare_operation(
                        TokenValue::EqStrict,
                        self.factory().new_variable_proxy(parameters.scope.parameter(index), NO_SOURCE_POSITION).cast(),
                        self.factory().new_undefined_literal(NO_SOURCE_POSITION).cast(),
                        NO_SOURCE_POSITION,
                    );
                    initial_value = self
                        .factory()
                        .new_conditional(condition.cast(), parameter.initializer(), initial_value, NO_SOURCE_POSITION)
                        .cast();
                }
                let _block_state = rt::scoped(ParserBaseBlockState::<Self>::new(
                    self.scope.p(),
                    self.scope().as_declaration_scope_mut().cast(),
                ));
                let mut decl =
                    DeclarationParsingResultDeclaration::<Self, Ptr<Expression>>::new(parameter.pattern, initial_value);
                self.initialize_variables(init_statements.p(), VariableKind::PARAMETER_VARIABLE, decl.p());
                index = index.wrapping_add(1);
            }
            begin.inc();
        }
        self.factory().new_parameter_initialization_block(init_statements.p())
    }

    pub unsafe fn build_initial_yield(&self, pos: i32, kind: FunctionKind) -> Ptr<Expression> {
        let yield_result = self
            .factory()
            .new_variable_proxy(self.function_state.scope().generator_object_var(), NO_SOURCE_POSITION)
            .cast::<Expression>();
        // The position of the yield is important for reporting the exception
        // caused by calling the .throw method on a generator suspended at the
        // initial yield (i.e. right after generator instantiation).
        self.function_state.add_suspend();
        self.factory().new_yield(yield_result, self.scope().start_position(), OnAbruptResume::OnExceptionThrow).cast()
    }

    pub unsafe fn parse_function_statement(
        &self,
        body: Ptr<ScopedList<Ptr<Statement>>>,
        function_name: Ptr<AstRawString>,
        pos: i32,
        kind: FunctionKind,
        function_syntax_kind: FunctionSyntaxKind,
        function_scope: Ptr<DeclarationScope>,
        num_parameters: Ptr<i32>,
        function_length: Ptr<i32>,
        has_duplicate_parameters: Ptr<bool>,
        expected_property_count: Ptr<i32>,
        suspend_count: Ptr<i32>,
        arguments_for_wrapped_function: Ptr<ZoneList<Ptr<AstRawString>>>,
    ) {
        let _function_parsing_scope = rt::scoped(<FunctionParsingScope<Self>>::new(self.p()));
        let _mode_scope = rt::scoped(ScopedModification::<ParserMode>::new(
            self.mode.p(),
            if self.allow_lazy { ParserMode::PARSE_LAZILY } else { ParserMode::PARSE_EAGERLY },
        ));
        rt::object!(
            function_state = ParserBaseFunctionState::<Self, Ptr<BreakableStatement>>::construct(
                self.function_state.p(),
                self.scope.p(),
                function_scope
            )
        );
        let is_wrapped = matches!(function_syntax_kind, FunctionSyntaxKind::Wrapped);
        let expected_parameters_end_pos = self.parameters_end_pos;
        if self.parsing_dynamic_function_declaration {
            // This is the first function encountered in a create_dynamic_function eval.
            self.m().parameters_end_pos = NO_SOURCE_POSITION;
            self.m().parsing_dynamic_function_declaration = false;
            // The function name should have been ignored, giving us the empty string
            // here.
            // DCHECK_EQ(function_name, ast_value_factory()->empty_string());
        }
        rt::local!(formals = ParserFormalParameters::construct(function_scope));
        {
            rt::object!(
                formals_scope = ParameterDeclarationParsingScope::<ParserTypesParser, Self>::construct(self.p())
            );
            if is_wrapped {
                // For a function implicitly wrapped in function header and footer, the
                // function arguments are provided separately to the source, and are
                // declared directly here.
                for arg in
                    rt::values(arguments_for_wrapped_function.begin_mut(), arguments_for_wrapped_function.end_mut())
                {
                    let is_rest = false;
                    let argument = self
                        .expression_from_identifier(arg, NO_SOURCE_POSITION, InferName::new(true))
                        .cast::<Expression>();
                    self.add_formal_parameter(formals, argument, Ptr::null(), NO_SOURCE_POSITION, is_rest);
                }
                // DCHECK_EQ(arguments_for_wrapped_function->length(), formals.num_parameters());
                self.declare_formal_parameters(formals);
            } else {
                // For a regular function, the function arguments are parsed from source.
                rt::dcheck!(arguments_for_wrapped_function.is_null());
                self.parse_formal_parameter_list(formals);
                if expected_parameters_end_pos != NO_SOURCE_POSITION {
                    // Check for '(' or ')' shenanigans in the parameter string for dynamic
                    // functions.
                    let position = self.peek_position();
                    if position < expected_parameters_end_pos {
                        self.report_message_at_parser(
                            ScannerLocation::with_beg_pos(position, position + 1),
                            MessageTemplate::ArgStringTerminatesParametersEarly,
                        );
                        return;
                    } else if position > expected_parameters_end_pos {
                        self.report_message_at_parser(
                            ScannerLocation::with_beg_pos(
                                expected_parameters_end_pos.wrapping_sub(2),
                                expected_parameters_end_pos,
                            ),
                            MessageTemplate::UnexpectedEndOfArgString,
                        );
                        return;
                    }
                }
                self.expect(TokenValue::RightParen);
                let formals_end_position = self.end_position();
                self.check_arity_restrictions(
                    formals.arity,
                    kind,
                    formals.has_rest,
                    function_scope.start_position(),
                    formals_end_position,
                );
                self.expect(TokenValue::LeftBrace);
            }
            formals.m().duplicate_loc = *formals_scope.duplicate_location();
        }
        *num_parameters.m() = formals.num_parameters();
        *function_length.m() = formals.function_length;
        self.parse_function_body(
            body,
            function_name,
            pos,
            formals,
            kind,
            function_syntax_kind,
            FunctionBodyType::Block,
        );
        *has_duplicate_parameters.m() = formals.has_duplicate();
        *expected_property_count.m() = function_state.expected_property_count();
        *suspend_count.m() = function_state.suspend_count();
    }

    pub unsafe fn declare_class_variable(
        &self,
        scope: Ptr<ClassScope>,
        name: Ptr<AstRawString>,
        class_info: Ptr<ClassInfoParser>,
        class_token_pos: i32,
    ) {
        rt::dcheck!(!self.is_empty_identifier(name) || class_info.is_anonymous());
        // Declare a special class variable for anonymous classes with the dot
        // if we need to save it for static private method access.
        let class_variable = scope.declare_class_variable(self.ast_value_factory(), name, class_token_pos);
        let declaration = self.factory().new_variable_declaration(class_token_pos).cast::<Declaration>();
        (*scope.declarations()).add(declaration);
        declaration.set_var(class_variable);
    }

    pub unsafe fn create_synthetic_context_variable_proxy(
        &self,
        scope: Ptr<ClassScope>,
        class_info: Ptr<ClassInfoParser>,
        name: Ptr<AstRawString>,
        is_static: bool,
    ) -> Ptr<VariableProxy> {
        if scope.from_scope_info() {
            let declaration_scope: Ptr<DeclarationScope> =
                if is_static { class_info.static_elements_scope } else { class_info.instance_members_scope };
            return declaration_scope.new_unresolved(
                self.factory().ast_node_factory(),
                name,
                self.position(),
                VariableKind::NORMAL_VARIABLE,
            );
        }
        let proxy = self.declare_bound_variable(name, VariableMode::Const, NO_SOURCE_POSITION);
        proxy.var().force_context_allocation();
        proxy
    }

    pub unsafe fn create_private_name_variable(
        &self,
        scope: Ptr<ClassScope>,
        mode: VariableMode,
        is_static_flag: IsStaticFlag,
        name: Ptr<AstRawString>,
    ) -> Ptr<VariableProxy> {
        rt::dcheck!(!name.is_null());
        let begin = self.position();
        let end = self.end_position();
        let mut was_added = false;
        rt::dcheck!(is_immutable_lexical_or_private_variable_mode(mode));
        let var = scope.declare_private_name(name, mode, is_static_flag, was_added.p());
        if !was_added {
            let loc = ScannerLocation::with_beg_pos(begin, end);
            self.report_message_at::<AstRawString>(loc, MessageTemplate::VarRedeclaration, var.raw_name());
        }
        self.factory().new_variable_proxy(var, begin)
    }

    pub unsafe fn add_instance_field_or_static_element(
        &self,
        property: Ptr<ClassLiteralProperty>,
        class_info: Ptr<ClassInfoParser>,
        is_static: bool,
    ) {
        if is_static {
            (*class_info.static_elements).add_2(self.factory().new_class_literal_static_element(property), self.zone());
            return;
        }
        (*class_info.instance_fields).add_2(property, self.zone());
    }

    pub unsafe fn declare_public_class_field(
        &self,
        scope: Ptr<ClassScope>,
        property: Ptr<ClassLiteralProperty>,
        is_static: bool,
        is_computed_name: bool,
        class_info: Ptr<ClassInfoParser>,
    ) {
        self.add_instance_field_or_static_element(property, class_info, is_static);
        if is_computed_name {
            // We create a synthetic variable name here so that scope
            // analysis doesn't dedupe the vars.
            let name = self.class_field_variable_name(self.ast_value_factory(), class_info.computed_field_count);
            let proxy = self.create_synthetic_context_variable_proxy(scope, class_info, name, is_static);
            property.set_computed_name_proxy(proxy);
            (*class_info.public_members).add_2(property, self.zone());
        }
    }

    pub unsafe fn declare_private_class_member(
        &self,
        scope: Ptr<ClassScope>,
        property_name: Ptr<AstRawString>,
        property: Ptr<ClassLiteralProperty>,
        kind: ClassLiteralPropertyKind,
        is_static: bool,
        class_info: Ptr<ClassInfoParser>,
    ) {
        if matches!(kind, ClassLiteralPropertyKind::FIELD | ClassLiteralPropertyKind::AUTO_ACCESSOR) {
            self.add_instance_field_or_static_element(property, class_info, is_static);
        }
        (*class_info.private_members).add_2(property, self.zone());
        let proxy: Ptr<VariableProxy>;
        if scope.from_scope_info() {
            rt::local!(private_name_scope_iter = PrivateNameScopeIterator::construct(scope.cast()));
            proxy = self.expression_from_private_name(private_name_scope_iter, property_name, self.position());
        } else {
            proxy = self.create_private_name_variable(
                scope,
                self.get_variable_mode(kind),
                if is_static { IsStaticFlag::Static } else { IsStaticFlag::NotStatic },
                property_name,
            );
            let mut pos = property.value().position();
            if pos == NO_SOURCE_POSITION {
                pos = property.key().position();
            }
            proxy.var().set_initializer_position(pos);
        }
        property.set_private_name_proxy(proxy);
    }

    /// This method declares a property of the given class.  It updates the
    /// following fields of class_info, as appropriate:
    ///   - constructor
    ///   - properties
    pub unsafe fn declare_public_class_method(
        &self,
        class_name: Ptr<AstRawString>,
        property: Ptr<ClassLiteralProperty>,
        is_constructor: bool,
        class_info: Ptr<ClassInfoParser>,
    ) {
        if is_constructor {
            rt::dcheck!(class_info.constructor.is_null());
            class_info.m().constructor = property.value().as_function_literal_mut();
            rt::dcheck!(!class_info.constructor.is_null());
            class_info.constructor.set_raw_name(if !class_name.is_null() {
                self.ast_value_factory().new_cons_string_with_str(class_name)
            } else {
                Ptr::null()
            });
            return;
        }
        (*class_info.public_members).add_2(property, self.zone());
    }

    pub unsafe fn add_class_static_block(&self, block: Ptr<Block>, class_info: Ptr<ClassInfoParser>) {
        // DCHECK(class_info->has_static_elements());
        (*class_info.static_elements).add_2(self.factory().new_class_literal_static_element_block(block), self.zone());
    }

    pub unsafe fn create_initializer_function(
        &self,
        class_name: Ptr<AstRawString>,
        scope: Ptr<DeclarationScope>,
        function_literal_id: i32,
        initializer_stmt: Ptr<Statement>,
    ) -> Ptr<FunctionLiteral> {
        rt::dcheck!(is_class_initializer_function(scope.function_kind()));
        // function() { .. class fields initializer .. }
        rt::scoped!(ScopedList<Ptr<Statement>>, statements = <ScopedList<Ptr<Statement>>>::new(self.pointer_buffer()));
        statements.add(initializer_stmt);
        let result = self.factory().new_function_literal(
            class_name,
            scope,
            statements.p(),
            0,
            0,
            0,
            ParameterFlag::NoDuplicateParameters,
            FunctionSyntaxKind::AccessorOrMethod,
            EagerCompileHint::ShouldEagerCompile,
            scope.start_position(),
            false,
            function_literal_id,
            Ptr::null(),
        );
        self.record_function_literal_source_range(result);
        result
    }

    pub unsafe fn create_static_elements_initializer(
        &self,
        name: Ptr<AstRawString>,
        class_info: Ptr<ClassInfoParser>,
    ) -> Ptr<FunctionLiteral> {
        self.create_initializer_function(
            name,
            class_info.static_elements_scope,
            class_info.static_elements_function_id,
            self.factory()
                .new_initialize_class_static_elements_statement(class_info.static_elements, NO_SOURCE_POSITION)
                .cast(),
        )
    }

    pub unsafe fn create_instance_members_initializer(
        &self,
        name: Ptr<AstRawString>,
        class_info: Ptr<ClassInfoParser>,
    ) -> Ptr<FunctionLiteral> {
        self.create_initializer_function(
            name,
            class_info.instance_members_scope,
            class_info.instance_members_function_id,
            self.factory()
                .new_initialize_class_members_statement(class_info.instance_fields, NO_SOURCE_POSITION)
                .cast(),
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
        &self,
        block_scope: Ptr<ClassScope>,
        name: Ptr<AstRawString>,
        class_info: Ptr<ClassInfoParser>,
        pos: i32,
    ) -> Ptr<Expression> {
        rt::dcheck!(!block_scope.is_null());
        rt::dcheck!(matches!(Scope::scope_type(&*block_scope), ScopeType::CLASS_SCOPE));
        rt::dcheck!(matches!(Scope::language_mode(&*block_scope), LanguageMode::Strict));
        let has_extends = !class_info.extends.is_null();
        let has_default_constructor = class_info.constructor.is_null();
        let end_pos = block_scope.end_position();
        if has_default_constructor {
            class_info.m().constructor = self.default_constructor(name, has_extends, pos);
        }
        if !self.is_empty_identifier(name) {
            rt::dcheck!(!block_scope.class_variable().is_null());
            block_scope.class_variable().set_initializer_position(end_pos);
        }
        let mut static_initializer: Ptr<FunctionLiteral> = Ptr::null();
        if class_info.has_static_elements() {
            static_initializer = self.create_static_elements_initializer(name, class_info);
        }
        let mut instance_members_initializer_function: Ptr<FunctionLiteral> = Ptr::null();
        if class_info.has_instance_members() {
            instance_members_initializer_function = self.create_instance_members_initializer(name, class_info);
            class_info.constructor.set_requires_instance_members_initializer(true);
            class_info.constructor.add_expected_properties(class_info.instance_fields.length());
        }
        if class_info.requires_brand() {
            class_info.constructor.set_class_scope_has_private_brand(true);
        }
        if class_info.has_static_private_methods_or_accessors() {
            class_info.constructor.set_has_static_private_methods_or_accessors(true);
        }
        let class_literal = self.factory().new_class_literal(
            block_scope,
            class_info.extends,
            class_info.constructor,
            class_info.public_members,
            class_info.private_members,
            static_initializer,
            instance_members_initializer_function,
            pos,
            end_pos,
            class_info.has_static_computed_names(),
            class_info.is_anonymous(),
            class_info.home_object_variable,
            class_info.static_home_object_variable,
        );
        self.add_function_for_name_inference(class_info.constructor);
        class_literal.cast()
    }

    /// Insert initializer statements for var-bindings shadowing parameter bindings
    /// from a non-simple parameter list.
    pub unsafe fn insert_shadowing_var_binding_initializers(&self, inner_block: Ptr<Block>) {
        // For each var-binding that shadows a parameter, insert an assignment
        // initializing the variable with the parameter.
        let inner_scope = inner_block.scope();
        rt::dcheck!(inner_scope.is_declaration_scope());
        let function_scope = inner_scope.outer_scope();
        rt::dcheck!(function_scope.is_function_scope());
        let _block_state = rt::scoped(ParserBaseBlockState::<Self>::new(self.scope.p(), inner_scope));
        // According to https://tc39.es/ecma262/#sec-functiondeclarationinstantiation
        // If a variable's name conflicts with the names of both parameters and
        // functions, no bindings should be created for it. A set is used here
        // to record such variables.
        rt::object!(hoisted_func_vars = SetVariable::construct());
        rt::scoped!(VectorVariable, var_param_bindings = VectorVariable::new());
        let range = inner_scope.declarations();
        let begin = range.begin_mut();
        let end = range.end_mut();
        while !begin.eq(end) {
            'next: {
                let decl = *begin.deref();
                if !decl.is_variable_declaration() {
                    hoisted_func_vars.insert_move(Ptr::to(&mut decl.var()));
                    break 'next;
                } else if !matches!(decl.var().mode(), VariableMode::Var) {
                    break 'next;
                }
                let name = decl.var().raw_name();
                let parameter = function_scope.lookup_local(name);
                if parameter.is_null() {
                    break 'next;
                }
                var_param_bindings.push_back_move(pair::with_u1(decl.var(), parameter));
            }
            begin.inc();
        }
        for decl in rt::values(var_param_bindings.begin_mut().__i, var_param_bindings.end_mut().__i) {
            if ne_tree_const_iterator(hoisted_func_vars.find_mut(decl.first.p()), hoisted_func_vars.end_mut()) {
                continue;
            }
            let name = decl.first.raw_name();
            let to = self.new_unresolved(name);
            to.set_is_assigned();
            let from = self.factory().new_variable_proxy(decl.second, NO_SOURCE_POSITION);
            let assignment = self
                .factory()
                .new_assignment(TokenValue::Assign, to.cast(), from.cast(), NO_SOURCE_POSITION)
                .cast::<Expression>();
            let statement = self.factory().new_expression_statement(assignment, NO_SOURCE_POSITION).cast::<Statement>();
            inner_block.statements().insert_at(0, statement.p(), self.zone());
        }
    }

    /// Implement sloppy block-scoped functions, ES2015 Annex B 3.3
    pub unsafe fn insert_sloppy_block_function_var_bindings(&self, scope: Ptr<DeclarationScope>) {
        // For the outermost eval scope, we cannot hoist during parsing: let
        // declarations in the surrounding scope may prevent hoisting, but the
        // information is unaccessible during parsing. In this case, we hoist later in
        // DeclarationScope::Analyze.
        if scope.is_eval_scope() && scope.outer_scope() == self.original_scope {
            return;
        }
        scope.hoist_sloppy_block_functions(self.factory());
    }

    // ----------------------------------------------------------------------------
    // Parser support

    pub unsafe fn handle_debug_magic_comments(&self, isolate: Ptr<Isolate>, script: DirectHandle<Script>) {
        // On the main thread, the scanned source is the script source.
        let source = <DirectHandle<String>>::with_object(
            cast::<String, Union<String, Undefined>, _, Tagged<String>>(script.source()),
            isolate,
        );
        Self::set_debug_magic_comment_fields(isolate, script, source, self.scanner.debug_magic_comment_locations());
    }

    /// Sets the debug magic comment fields of {script} to the values in {source}
    /// at the given locations: the source map URL is a substring of {source}, the
    /// source URL and debug ID are sequential copies. Locations that are empty,
    /// invalid or out of bounds are ignored.
    pub unsafe fn set_debug_magic_comment_fields(
        isolate: Ptr<Isolate>,
        script: DirectHandle<Script>,
        mut source: DirectHandle<String>,
        locations: Ptr<DebugMagicCommentLocations>,
    ) {
        source = String::flatten_isolate_string_direct_handle(isolate, source, AllocationType::Young);
        let is_valid = {
            let source = source.p();
            move |location: ScannerLocation| {
                location.is_valid() && location.length() != 0 && location.end_pos as u32 <= source.length()
            }
        };
        if is_valid(locations.source_url) {
            // The source URL is used as the script name (e.g. in stack traces,
            // profiles and heap snapshots), so it is a sequential copy rather than a
            // substring of the source.
            let source_url = <DirectHandle<String>>::from_handle(isolate.factory().new_copied_substring(
                source,
                locations.source_url.beg_pos as u32,
                locations.source_url.length() as u32,
            ));
            script.set_source_url(TaggedUnion::from_tagged(source_url.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
        // The API can provide a source map URL and the API should take precedence.
        // Let's make sure we do not override the API with the magic comment.
        if is_undefined_object(script.source_mapping_url()) && is_valid(locations.source_mapping_url) {
            // The source map URL can be arbitrarily large (e.g. an inline source map),
            // so it is a substring of the source rather than a copy.
            let source_mapping_url = isolate.factory().new_sub_string_direct_handle(
                source,
                locations.source_mapping_url.beg_pos as u32,
                locations.source_mapping_url.end_pos as u32,
            );
            script.set_source_mapping_url(
                TaggedObject::from_tagged_impl(source_mapping_url.deref().base.base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        if is_valid(locations.debug_id) {
            // Debug IDs are short, so they are copied like the source URL.
            let debug_id = <DirectHandle<String>>::from_handle(isolate.factory().new_copied_substring(
                source,
                locations.debug_id.beg_pos as u32,
                locations.debug_id.length() as u32,
            ));
            script.set_debug_id(TaggedUnion::from_tagged(debug_id.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
    }

    /// Move statistics to Isolate
    pub unsafe fn update_statistics(&self, isolate: Ptr<Isolate>, script: DirectHandle<Script>) {
        check_not_null!(isolate, c"(isolate) != nullptr");
        // Move statistics to Isolate.
        for feature in 0..UseCounterFeature::UseCounterFeatureCount as i32 {
            if *self.use_counts.p().cast::<i32>().offset(feature as isize) > 0 {
                isolate.count_usage(UseCounterFeature::from_raw(feature as u32));
            }
        }
        if self.scanner.found_html_comment() {
            isolate.count_usage(UseCounterFeature::HtmlComment);
            if script.line_offset() == 0 && script.column_offset() == 0 {
                isolate.count_usage(UseCounterFeature::HtmlCommentInExternalScript);
            }
        }
        if self.scanner.saw_magic_comment_compile_hints_all() {
            isolate.count_usage(UseCounterFeature::CompileHintsMagicAll);
        }
        if self.scanner.saw_source_mapping_url_magic_comment_at_sign() {
            isolate.count_usage(UseCounterFeature::SourceMappingUrlMagicCommentAtSign);
        }
    }

    pub unsafe fn update_statistics_script(
        &self,
        script: DirectHandle<Script>,
        use_counts: Ptr<SmallVector<UseCounterFeature, 8>>,
        preparse_skipped: Ptr<i32>,
    ) {
        // Move statistics to Isolate.
        for feature in 0..UseCounterFeature::UseCounterFeatureCount as i32 {
            if *self.use_counts.p().cast::<i32>().offset(feature as isize) > 0 {
                use_counts.emplace_back(Ptr::to(&mut UseCounterFeature::from_raw(feature as u32)));
            }
        }
        if self.scanner.found_html_comment() {
            use_counts.emplace_back(Ptr::to(&mut UseCounterFeature::HtmlComment));
            if script.line_offset() == 0 && script.column_offset() == 0 {
                use_counts.emplace_back(Ptr::to(&mut UseCounterFeature::HtmlCommentInExternalScript));
            }
        }
        if self.scanner.saw_magic_comment_compile_hints_all() {
            use_counts.emplace_back(Ptr::to(&mut UseCounterFeature::CompileHintsMagicAll));
        }
        if self.scanner.saw_source_mapping_url_magic_comment_at_sign() {
            use_counts.emplace_back(Ptr::to(&mut UseCounterFeature::SourceMappingUrlMagicCommentAtSign));
        }
        *preparse_skipped.m() = self.total_preparse_skipped;
    }

    /// Sets the literal on |info| if parsing succeeded.
    pub unsafe fn parse_on_background(
        &self,
        isolate: Ptr<LocalIsolate>,
        info: Ptr<ParseInfo>,
        script: DirectHandle<Script>,
        start_position: i32,
        end_position: i32,
        function_literal_id: i32,
    ) {
        self.m().parsing_on_main_thread = false;
        rt::dcheck!(info.literal().is_null());
        let mut result: Ptr<FunctionLiteral> = Ptr::null();
        // We can park the isolate while parsing, it doesn't need to allocate or
        // access the main thread.
        let eval_from_position: i32 = if self.flags().is_toplevel() { script.eval_from_position() } else { 0 };
        isolate.park_if_on_background_and_execute_parse_on_background_closure(ParseOnBackgroundClosure {
            this_: self.p(),
            start_position,
            end_position,
            function_literal_id,
            info,
            eval_from_position,
            result: result.p(),
        });
        // We need to unpark by now though, to be able to internalize.
        if result.is_null() {
            return;
        }
        self.post_process_parse_result(isolate, info, result);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseOnBackgroundClosure {
    pub this_: Ptr<Parser>,
    pub start_position: i32,
    pub end_position: i32,
    pub function_literal_id: i32,
    pub info: Ptr<ParseInfo>,
    pub eval_from_position: i32,
    pub result: Ptr<Ptr<FunctionLiteral>>,
}

impl ParseOnBackgroundClosure {
    #[inline]
    pub unsafe fn call(&self) {
        self.this_.scanner.initialize();
        rt::dcheck!(!self.this_.original_scope.is_null());
        // When streaming, we don't know the length of the source until we have
        // parsed it. The raw data can be UTF-8, so we wouldn't know the source
        // length until we have decoded it anyway even if we knew the raw data
        // length (which we don't). We work around this by storing all the scopes
        // which need their end position set at the end of the script (the top scope
        // and possible eval scopes) and set their end position after we know the
        // script length.
        if self.this_.flags().is_toplevel() {
            rt::dcheck!(self.start_position == 0);
            rt::dcheck!(self.end_position == 0);
            rt::dcheck!(self.function_literal_id == FUNCTION_LITERAL_ID_TOP_LEVEL);
            *self.result.m() =
                self.this_.do_parse_program(/* isolate = */ Ptr::null(), self.info, self.eval_from_position);
        } else {
            rt::scoped!(OptionalHeritageParsingScope, heritage = OptionalHeritageParsingScope::new());
            if self.this_.flags().private_name_lookup_skips_outer_class() && self.this_.original_scope.is_class_scope()
            {
                // If the function skips the outer class and the outer scope is a class,
                // the function is in heritage position. Otherwise the function scope's
                // skip bit will be correctly inherited from the outer scope.
                heritage.emplace_with_arg_2::<Ptr<ClassScope>, Ptr<ClassScope>>(Ptr::to(
                    &mut self.this_.original_scope.as_class_scope_mut(),
                ));
            }
            *self.result.m() = self.this_.do_parse_function(
                /* isolate = */ Ptr::null(),
                self.info,
                self.start_position,
                self.end_position,
                self.function_literal_id,
                self.info.function_name(),
            );
        }
        if (*self.result).is_null() {
            return;
        }
        (*self.result).scope().set_is_hoisted_in_context(self.info.flags().is_hoisted_in_context());
        maybe_process_source_ranges(self.info, (*self.result).cast(), self.this_.stack_limit);
    }
}

impl Parser {
    pub unsafe fn open_template_literal(&self, pos: i32) -> Ptr<ParserTemplateLiteral> {
        self.zone().make(ParserTemplateLiteral::new(self.zone(), pos))
    }

    /// "should_cook" means that the span can be "cooked": in tagged template
    /// literals, both the raw and "cooked" representations are available to user
    /// code ("cooked" meaning that escape sequences are converted to their
    /// interpreted values). Invalid escape sequences cause the cooked span
    /// to be represented by undefined, instead of being a syntax error.
    /// "tail" indicates that this span is the last in the literal.
    pub unsafe fn add_template_span(&self, state: Ptr<Ptr<ParserTemplateLiteral>>, should_cook: bool, tail: bool) {
        let end = self.scanner().location().end_pos.wrapping_sub(if tail { 1 } else { 2 });
        let raw = self.scanner().current_raw_symbol(self.ast_value_factory());
        if should_cook {
            let cooked = self.scanner().current_symbol(self.ast_value_factory());
            (*state).add_template_span(cooked, raw, end, self.zone());
        } else {
            (*state).add_template_span(Ptr::null(), raw, end, self.zone());
        }
    }

    pub unsafe fn add_template_expression(&self, state: Ptr<Ptr<ParserTemplateLiteral>>, expression: Ptr<Expression>) {
        (*state).add_expression(expression, self.zone());
    }

    pub unsafe fn close_template_literal(
        &self,
        state: Ptr<Ptr<ParserTemplateLiteral>>,
        start: i32,
        tag: Ptr<Expression>,
    ) -> Ptr<Expression> {
        let lit = *state;
        let pos = lit.position();
        let cooked_strings = lit.cooked();
        let raw_strings = (*lit).raw();
        let expressions = lit.expressions();
        // DCHECK_EQ(cooked_strings->length(), raw_strings->length());
        // DCHECK_EQ(cooked_strings->length(), expressions->length() + 1);
        if tag.is_null() {
            if cooked_strings.length() == 1 {
                return self.factory().new_string_literal(*cooked_strings.first(), pos).cast();
            }
            self.factory().new_template_literal(cooked_strings, expressions, pos).cast()
        } else {
            // GetTemplateObject
            let template_object =
                self.factory().new_get_template_object(cooked_strings, raw_strings, pos).cast::<Expression>();
            // Call TagFn
            rt::scoped!(
                ScopedList<Ptr<Expression>>,
                call_args = <ScopedList<Ptr<Expression>>>::new(self.pointer_buffer())
            );
            call_args.add(template_object);
            call_args.add_all(expressions.to_const_vector());
            self.factory().new_tagged_template(tag, call_args.p(), pos).base.base.p()
        }
    }

    pub unsafe fn set_language_mode(&self, scope: Ptr<Scope>, mode: LanguageMode) {
        let mut feature = UseCounterFeature::UseAsm;
        if is_sloppy(mode) {
            feature = UseCounterFeature::SloppyMode;
        } else if is_strict(mode) {
            feature = UseCounterFeature::StrictMode;
        } else {
            unreachable!();
        }
        let p = self.use_counts.p().cast::<i32>().offset(feature as isize);
        *p.m() = (*p).wrapping_add(1);
        scope.set_language_mode(mode);
    }

    pub unsafe fn expression_list_to_expression(&self, args: Ptr<ScopedList<Ptr<Expression>>>) -> Ptr<Expression> {
        let expr = *args.at(0);
        if args.length() == 1 {
            return expr;
        }
        if args.length() == 2 {
            return self
                .factory()
                .new_binary_operation(TokenValue::Comma, expr, *args.at(1), (*args.at(1)).position())
                .cast();
        }
        let result = self.factory().new_nary_operation(TokenValue::Comma, expr, args.length().wrapping_sub(1) as usize);
        let mut i: i32 = 1;
        while i < args.length() {
            result.add_subsequent(*args.at(i), (*args.at(i)).position());
            i += 1;
        }
        result.cast()
    }

    pub unsafe fn set_function_name_from_property_name(
        &self,
        property: Ptr<LiteralProperty>,
        mut name: Ptr<AstRawString>,
        mut prefix: Ptr<AstRawString>,
    ) {
        if self.has_error() {
            return;
        }
        // Ensure that the function we are going to create has shared name iff
        // we are not going to set it later.
        if property.needs_set_function_name() {
            name = Ptr::null();
            prefix = Ptr::null();
        } else {
            // If the property value is an anonymous function or an anonymous class or
            // a concise method or an accessor function which doesn't require the name
            // to be set then the shared name must be provided.
            rt::dcheck!(
                !(property.value().is_anonymous_function_definition()
                    || property.value().is_concise_method_definition()
                    || property.value().is_accessor_function_definition())
                    || !name.is_null()
            );
        }
        let value = property.value();
        self.set_function_name(value, name, prefix);
    }

    pub unsafe fn set_function_name_from_property_name_object_literal_property(
        &self,
        property: Ptr<ObjectLiteralProperty>,
        name: Ptr<AstRawString>,
        prefix: Ptr<AstRawString>,
    ) {
        // Ignore "__proto__" as a name when it's being used to set the [[Prototype]]
        // of an object literal.
        // See
        // https://tc39.es/ecma262/#sec-__proto__-property-names-in-object-initializers.
        if property.is_prototype() || self.has_error() {
            return;
        }
        rt::dcheck!(
            !property.base.value().is_anonymous_function_definition()
                || matches!(property.kind(), ObjectLiteralPropertyKind::COMPUTED)
        );
        self.set_function_name_from_property_name(property.cast(), name, prefix);
    }

    pub unsafe fn set_function_name_from_identifier_ref(&self, value: Ptr<Expression>, identifier: Ptr<Expression>) {
        if !identifier.is_variable_proxy() {
            return;
        }
        // IsIdentifierRef of parenthesized expressions is false.
        if identifier.is_parenthesized() {
            return;
        }
        self.set_function_name(value, identifier.as_variable_proxy_mut().raw_name(), Ptr::null());
    }

    pub unsafe fn set_function_name(&self, value: Ptr<Expression>, name: Ptr<AstRawString>, prefix: Ptr<AstRawString>) {
        if !value.is_anonymous_function_definition()
            && !value.is_concise_method_definition()
            && !value.is_accessor_function_definition()
        {
            return;
        }
        let mut function = value.as_function_literal_mut();
        if value.is_class_literal() {
            function = value.as_class_literal_mut().constructor();
        }
        if !function.is_null() {
            let mut cons_name: Ptr<AstConsString> = Ptr::null();
            if !name.is_null() {
                if !prefix.is_null() {
                    cons_name = self.ast_value_factory().new_cons_string_with_str1(prefix, name);
                } else {
                    cons_name = self.ast_value_factory().new_cons_string_with_str(name);
                }
                // DCHECK_NULL(prefix);
            }
            function.set_raw_name(cons_name);
        }
    }
}
