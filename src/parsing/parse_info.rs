// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/parsing/parse-info.cc, src/parsing/parse-info.h

use std::ptr;
use crate::include::v8_extension::Extension;
use crate::include::v8_maybe::Dtor;
use crate::include::v8_message::ScriptOriginOptions;
use crate::include::v8_script::ScriptType;
use crate::lib::memory::{ConstructWithIsolate, default_delete, unique_ptr};
use crate::src::ast::ast::FunctionLiteral;
use crate::src::ast::ast_source_ranges::SourceRangeMap;
use crate::src::ast::ast_value_factory::{AstRawString, AstStringConstants, AstValueFactory, Factory};
use crate::src::ast::scopes::DeclarationScope;
use crate::src::base::bit_field::{
    BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_1, BIT_FIELD_SHIFT_10, BIT_FIELD_SHIFT_11, BIT_FIELD_SHIFT_12,
    BIT_FIELD_SHIFT_13, BIT_FIELD_SHIFT_14, BIT_FIELD_SHIFT_15, BIT_FIELD_SHIFT_16, BIT_FIELD_SHIFT_17,
    BIT_FIELD_SHIFT_18, BIT_FIELD_SHIFT_19, BIT_FIELD_SHIFT_2, BIT_FIELD_SHIFT_20, BIT_FIELD_SHIFT_21,
    BIT_FIELD_SHIFT_22, BIT_FIELD_SHIFT_23, BIT_FIELD_SHIFT_24, BIT_FIELD_SHIFT_25, BIT_FIELD_SHIFT_26,
    BIT_FIELD_SHIFT_3, BIT_FIELD_SHIFT_4, BIT_FIELD_SHIFT_6, BIT_FIELD_SHIFT_7, BIT_FIELD_SHIFT_8, BIT_FIELD_SHIFT_9,
    BitField,
};
use crate::src::common::globals::{
    INVALID_INFO_ID, LanguageMode, NO_SOURCE_POSITION, NativesFlag, ParseRestriction, ParsingWhileDebugging, REPLMode,
    ScriptEventType, construct_repl_mode, stricter_language_mode,
};
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::LazyCompileDispatcher;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::execution::stack_guard::StackGuard;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory_base;
use crate::src::heap::factory_base::{AllocateRaw, FactoryBase, IndirectHandle, ProcessNewScript, ReadOnlyRoots};
use crate::src::logging::counters::Counters;
use crate::src::logging::log::{V8FileLogger, log};
use crate::src::logging::runtime_call_stats::RuntimeCallStats;
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::script;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::cast;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::function_kind::FunctionKind;
use crate::src::objects::function_syntax_kind::FunctionSyntaxKind;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::script::{CompilationKind, Script};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::String;
use crate::src::objects::tagged::Tagged;
use crate::src::parsing::pending_compilation_error_handler::PendingCompilationErrorHandler;
use crate::src::parsing::preparse_data::ConsumedPreparseData;
use crate::src::parsing::scanner::Utf16CharacterStream;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnoptimizedCompileFlags {
    pub flags: u32,
    pub script_id: i32,
    pub function_kind: FunctionKind,
    pub function_syntax_kind: FunctionSyntaxKind,
    pub parsing_while_debugging: ParsingWhileDebugging,
}

impl UnoptimizedCompileFlags {
    #[inline]
    pub unsafe fn allow_heap_allocation(self) -> bool {
        <BitField<bool, 26, 1>>::decode::<{ <BitField<bool, 26, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn allow_lazy_compile(self) -> bool {
        <BitField<bool, 16, 1>>::decode::<{ <BitField<bool, 16, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn allow_lazy_parsing(self) -> bool {
        <BitField<bool, 7, 1>>::decode::<{ <BitField<bool, 7, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn allow_natives_syntax(self) -> bool {
        <BitField<bool, 15, 1>>::decode::<{ <BitField<bool, 15, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn block_coverage_enabled(self) -> bool {
        <BitField<bool, 10, 1>>::decode::<{ <BitField<bool, 10, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn class_initializer_allows_await(self) -> bool {
        <BitField<bool, 25, 1>>::decode::<{ <BitField<bool, 25, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn class_scope_has_private_brand(self) -> bool {
        <BitField<bool, 11, 1>>::decode::<{ <BitField<bool, 11, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn collect_source_positions(self) -> bool {
        <BitField<bool, 19, 1>>::decode::<{ <BitField<bool, 19, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn compile_hints_magic_enabled(self) -> bool {
        <BitField<bool, 22, 1>>::decode::<{ <BitField<bool, 22, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn compile_hints_per_function_magic_enabled(self) -> bool {
        <BitField<bool, 23, 1>>::decode::<{ <BitField<bool, 23, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn coverage_enabled(self) -> bool {
        <BitField<bool, 9, 1>>::decode::<{ <BitField<bool, 9, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn has_static_private_methods_or_accessors(self) -> bool {
        <BitField<bool, 14, 1>>::decode::<{ <BitField<bool, 14, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn is_eager(self) -> bool {
        <BitField<bool, 1, 1>>::decode::<{ <BitField<bool, 1, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn is_eval(self) -> bool {
        <BitField<bool, 2, 1>>::decode::<{ <BitField<bool, 2, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn is_hoisted_in_context(self) -> bool {
        <BitField<bool, 24, 1>>::decode::<{ <BitField<bool, 24, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn is_lazy_compile(self) -> bool {
        <BitField<bool, 8, 1>>::decode::<{ <BitField<bool, 8, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn is_module(self) -> bool {
        <BitField<bool, 6, 1>>::decode::<{ <BitField<bool, 6, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn is_reparse(self) -> bool {
        <BitField<bool, 3, 1>>::decode::<{ <BitField<bool, 3, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn is_repl_mode(self) -> bool {
        <BitField<bool, 20, 1>>::decode::<{ <BitField<bool, 20, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn is_toplevel(self) -> bool {
        <BitField<bool, 0, 1>>::decode::<{ <BitField<bool, 0, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn outer_language_mode(self) -> LanguageMode {
        <BitField<LanguageMode, 4, 1>>::decode::<{ <BitField<LanguageMode, 4, 1>>::MASK_LANGUAGE_MODE }>(self.flags)
    }

    #[inline]
    pub unsafe fn parse_restriction(self) -> ParseRestriction { <BitField<ParseRestriction, 5, 1>>::decode(self.flags) }

    #[inline]
    pub unsafe fn post_parallel_compile_tasks_for_eager_toplevel(self) -> bool {
        <BitField<bool, 17, 1>>::decode::<{ <BitField<bool, 17, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn post_parallel_compile_tasks_for_lazy(self) -> bool {
        <BitField<bool, 18, 1>>::decode::<{ <BitField<bool, 18, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn private_name_lookup_skips_outer_class(self) -> bool {
        <BitField<bool, 12, 1>>::decode::<{ <BitField<bool, 12, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn produce_compile_hints(self) -> bool {
        <BitField<bool, 21, 1>>::decode::<{ <BitField<bool, 21, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn requires_instance_members_initializer(self) -> bool {
        <BitField<bool, 13, 1>>::decode::<{ <BitField<bool, 13, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn set_allow_heap_allocation(this: *mut Self, value: bool) -> *mut Self {
        (*this).flags = <BitField<bool, 26, 1>>::update::<
            { <BitField<bool, 26, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_26 },
            0,
        >((*this).flags, value);
        this
    }

    #[inline]
    pub unsafe fn set_allow_lazy_compile(this: *mut Self, value: bool) -> *mut Self {
        (*this).flags = <BitField<bool, 16, 1>>::update::<
            { <BitField<bool, 16, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_16 },
            0,
        >((*this).flags, value);
        this
    }

    #[inline]
    pub unsafe fn set_allow_lazy_parsing(this: *mut Self, value: bool) -> *mut Self {
        (*this).flags = <BitField<bool, 7, 1>>::update::<{ <BitField<bool, 7, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_7 }, 0>(
            (*this).flags,
            value,
        );
        this
    }

    #[inline]
    pub unsafe fn set_allow_natives_syntax(this: *mut Self, value: bool) -> *mut Self {
        (*this).flags = <BitField<bool, 15, 1>>::update::<
            { <BitField<bool, 15, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_15 },
            0,
        >((*this).flags, value);
        this
    }

    #[inline]
    pub unsafe fn set_block_coverage_enabled(this: *mut Self, value: bool) -> *mut Self {
        (*this).flags = <BitField<bool, 10, 1>>::update::<
            { <BitField<bool, 10, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_10 },
            0,
        >((*this).flags, value);
        this
    }

    #[inline]
    pub unsafe fn set_class_initializer_allows_await(this: *mut Self, value: bool) -> *mut Self {
        (*this).flags = <BitField<bool, 25, 1>>::update::<
            { <BitField<bool, 25, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_25 },
            0,
        >((*this).flags, value);
        this
    }

    #[inline]
    pub unsafe fn set_class_scope_has_private_brand(this: *mut Self, value: bool) -> *mut Self {
        (*this).flags = <BitField<bool, 11, 1>>::update::<
            { <BitField<bool, 11, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_11 },
            0,
        >((*this).flags, value);
        this
    }

    #[inline]
    pub unsafe fn set_collect_source_positions(this: *mut Self, value: bool) -> *mut Self {
        (*this).flags = <BitField<bool, 19, 1>>::update::<
            { <BitField<bool, 19, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_19 },
            0,
        >((*this).flags, value);
        this
    }

    #[inline]
    pub unsafe fn set_compile_hints_magic_enabled(this: *mut Self, value: bool) -> *mut Self {
        (*this).flags = <BitField<bool, 22, 1>>::update::<
            { <BitField<bool, 22, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_22 },
            0,
        >((*this).flags, value);
        this
    }

    #[inline]
    pub unsafe fn set_compile_hints_per_function_magic_enabled(this: *mut Self, value: bool) -> *mut Self {
        (*this).flags = <BitField<bool, 23, 1>>::update::<
            { <BitField<bool, 23, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_23 },
            0,
        >((*this).flags, value);
        this
    }

    #[inline]
    pub unsafe fn set_coverage_enabled(this: *mut Self, value: bool) -> *mut Self {
        (*this).flags = <BitField<bool, 9, 1>>::update::<{ <BitField<bool, 9, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_9 }, 0>(
            (*this).flags,
            value,
        );
        this
    }

    #[inline]
    pub unsafe fn set_has_static_private_methods_or_accessors(this: *mut Self, value: bool) -> *mut Self {
        (*this).flags = <BitField<bool, 14, 1>>::update::<
            { <BitField<bool, 14, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_14 },
            0,
        >((*this).flags, value);
        this
    }

    #[inline]
    pub unsafe fn set_is_eager(this: *mut Self, value: bool) -> *mut Self {
        (*this).flags = <BitField<bool, 1, 1>>::update::<{ <BitField<bool, 1, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_1 }, 0>(
            (*this).flags,
            value,
        );
        this
    }

    #[inline]
    pub unsafe fn set_is_eval(this: *mut Self, value: bool) -> *mut Self {
        (*this).flags = <BitField<bool, 2, 1>>::update::<{ <BitField<bool, 2, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_2 }, 0>(
            (*this).flags,
            value,
        );
        this
    }

    #[inline]
    pub unsafe fn set_is_hoisted_in_context(this: *mut Self, value: bool) -> *mut Self {
        (*this).flags = <BitField<bool, 24, 1>>::update::<
            { <BitField<bool, 24, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_24 },
            0,
        >((*this).flags, value);
        this
    }

    #[inline]
    pub unsafe fn set_is_lazy_compile(this: *mut Self, value: bool) -> *mut Self {
        (*this).flags = <BitField<bool, 8, 1>>::update::<{ <BitField<bool, 8, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_8 }, 0>(
            (*this).flags,
            value,
        );
        this
    }

    #[inline]
    pub unsafe fn set_is_module(this: *mut Self, value: bool) -> *mut Self {
        (*this).flags = <BitField<bool, 6, 1>>::update::<{ <BitField<bool, 6, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_6 }, 0>(
            (*this).flags,
            value,
        );
        this
    }

    #[inline]
    pub unsafe fn set_is_reparse(this: *mut Self, value: bool) -> *mut Self {
        (*this).flags = <BitField<bool, 3, 1>>::update::<{ <BitField<bool, 3, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_3 }, 0>(
            (*this).flags,
            value,
        );
        this
    }

    #[inline]
    pub unsafe fn set_is_repl_mode(this: *mut Self, value: bool) -> *mut Self {
        (*this).flags = <BitField<bool, 20, 1>>::update::<
            { <BitField<bool, 20, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_20 },
            0,
        >((*this).flags, value);
        this
    }

    #[inline]
    pub unsafe fn set_is_toplevel(this: *mut Self, value: bool) -> *mut Self {
        (*this).flags = <BitField<bool, 0, 1>>::update::<{ <BitField<bool, 0, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_0 }, 0>(
            (*this).flags,
            value,
        );
        this
    }

    #[inline]
    pub unsafe fn set_outer_language_mode(this: *mut Self, value: LanguageMode) -> *mut Self {
        (*this).flags = <BitField<LanguageMode, 4, 1>>::update_language_mode::<
            { <BitField<LanguageMode, 4, 1>>::MASK_LANGUAGE_MODE },
            { BIT_FIELD_SHIFT_4 },
        >((*this).flags, value);
        this
    }

    #[inline]
    pub unsafe fn set_parse_restriction(this: *mut Self, value: ParseRestriction) -> *mut Self {
        (*this).flags = <BitField<ParseRestriction, 5, 1>>::update_5((*this).flags, value);
        this
    }

    #[inline]
    pub unsafe fn set_post_parallel_compile_tasks_for_eager_toplevel(this: *mut Self, value: bool) -> *mut Self {
        (*this).flags = <BitField<bool, 17, 1>>::update::<
            { <BitField<bool, 17, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_17 },
            0,
        >((*this).flags, value);
        this
    }

    #[inline]
    pub unsafe fn set_post_parallel_compile_tasks_for_lazy(this: *mut Self, value: bool) -> *mut Self {
        (*this).flags = <BitField<bool, 18, 1>>::update::<
            { <BitField<bool, 18, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_18 },
            0,
        >((*this).flags, value);
        this
    }

    #[inline]
    pub unsafe fn set_private_name_lookup_skips_outer_class(this: *mut Self, value: bool) -> *mut Self {
        (*this).flags = <BitField<bool, 12, 1>>::update::<
            { <BitField<bool, 12, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_12 },
            0,
        >((*this).flags, value);
        this
    }

    #[inline]
    pub unsafe fn set_produce_compile_hints(this: *mut Self, value: bool) -> *mut Self {
        (*this).flags = <BitField<bool, 21, 1>>::update::<
            { <BitField<bool, 21, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_21 },
            0,
        >((*this).flags, value);
        this
    }

    #[inline]
    pub unsafe fn set_requires_instance_members_initializer(this: *mut Self, value: bool) -> *mut Self {
        (*this).flags = <BitField<bool, 13, 1>>::update::<
            { <BitField<bool, 13, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_13 },
            0,
        >((*this).flags, value);
        this
    }

    #[inline]
    pub unsafe fn script_id(self) -> i32 { self.script_id }

    #[inline]
    pub unsafe fn set_script_id(this: *mut Self, value: i32) -> *mut Self {
        (*this).script_id = value;
        this
    }

    #[inline]
    pub unsafe fn function_kind(self) -> FunctionKind { self.function_kind }

    #[inline]
    pub unsafe fn set_function_kind(this: *mut Self, value: FunctionKind) -> *mut Self {
        (*this).function_kind = value;
        this
    }

    #[inline]
    pub unsafe fn function_syntax_kind(self) -> FunctionSyntaxKind { self.function_syntax_kind }

    #[inline]
    pub unsafe fn set_function_syntax_kind(this: *mut Self, value: FunctionSyntaxKind) -> *mut Self {
        (*this).function_syntax_kind = value;
        this
    }

    #[inline]
    pub unsafe fn parsing_while_debugging(self) -> ParsingWhileDebugging { self.parsing_while_debugging }

    #[inline]
    pub unsafe fn set_parsing_while_debugging(this: *mut Self, value: ParsingWhileDebugging) -> *mut Self {
        (*this).parsing_while_debugging = value;
        this
    }
}

/// The mutable state for a parse + unoptimized compile operation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnoptimizedCompileState {
    pub pending_error_handler: PendingCompilationErrorHandler,
}

impl UnoptimizedCompileState {
    #[inline]
    pub unsafe fn new() -> Self { Self { pending_error_handler: PendingCompilationErrorHandler::new() } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        PendingCompilationErrorHandler::destroy(&raw mut (*this).pending_error_handler);
    }
}

rt::forward!(UnoptimizedCompileState as Dtor<(), (), (), 0, 0, 0>: dtor(this: *mut Self) = Self::destroy);

impl UnoptimizedCompileState {
    #[inline]
    pub unsafe fn pending_error_handler(this: *const Self) -> *const PendingCompilationErrorHandler {
        &raw const (*this).pending_error_handler
    }

    #[inline]
    pub unsafe fn pending_error_handler_mut(this: *mut Self) -> *mut PendingCompilationErrorHandler {
        &raw mut (*this).pending_error_handler
    }
}

impl rt::Destroy for UnoptimizedCompileState {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnoptimizedCompileState) { UnoptimizedCompileState::destroy(this) }
}

/// A container for ParseInfo fields that are reusable across multiple parses and
/// unoptimized compiles.
///
/// Note that this is different from UnoptimizedCompileState, which has mutable
/// state for a single compilation that is not reusable across multiple
/// compilations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReusableUnoptimizedCompileState {
    pub hash_seed: HashSeed,
    pub allocator: *mut AccountingAllocator,
    pub v8_file_logger: *mut V8FileLogger,
    pub dispatcher: *mut LazyCompileDispatcher,
    pub ast_string_constants: *const AstStringConstants,
    pub ast_raw_string_zone: Zone,
    pub single_parse_zone: Zone,
    pub ast_value_factory: unique_ptr<AstValueFactory, default_delete<AstValueFactory>>,
}

impl ReusableUnoptimizedCompileState {
    /// The AstRawString Zone stores the AstRawStrings in the AstValueFactory that
    /// can be reused across parses, and thereforce should stay alive between
    /// parses that reuse this reusable state and its AstValueFactory.
    #[inline]
    pub unsafe fn ast_raw_string_zone(this: *mut Self) -> *mut Zone { &raw mut (*this).ast_raw_string_zone }

    /// The single parse Zone stores the data of a single parse, and can be cleared
    /// when that parse completes.
    ///
    /// This is in "reusable" state despite being wiped per-parse, because it
    /// allows us to reuse the Zone itself, and e.g. keep the same single parse
    /// Zone pointer in the AstValueFactory.
    #[inline]
    pub unsafe fn single_parse_zone(this: *mut Self) -> *mut Zone { &raw mut (*this).single_parse_zone }

    #[inline]
    pub unsafe fn notify_single_parse_completed(this: *mut Self) { Zone::reset(&raw mut (*this).single_parse_zone); }

    #[inline]
    pub unsafe fn ast_value_factory(this: *const Self) -> *mut AstValueFactory { (*this).ast_value_factory.get() }

    #[inline]
    pub unsafe fn hash_seed(this: *const Self) -> HashSeed { (*this).hash_seed }

    #[inline]
    pub unsafe fn allocator(this: *const Self) -> *mut AccountingAllocator { (*this).allocator }

    #[inline]
    pub unsafe fn ast_string_constants(this: *const Self) -> *const AstStringConstants { (*this).ast_string_constants }

    /// TODO(cbruni): Switch this back to the main logger.
    #[inline]
    pub unsafe fn v8_file_logger(this: *const Self) -> *mut V8FileLogger { (*this).v8_file_logger }

    #[inline]
    pub unsafe fn dispatcher(this: *const Self) -> *mut LazyCompileDispatcher { (*this).dispatcher }
}

impl rt::Destroy for ReusableUnoptimizedCompileState {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReusableUnoptimizedCompileState) { ReusableUnoptimizedCompileState::destroy(this) }
}

#[cfg(not(feature = "libv8.so"))]
/// A container for the inputs, configuration options, and outputs of parsing.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseInfo {
    /// ------------- Inputs to parsing and scope analysis -----------------------
    pub flags: UnoptimizedCompileFlags,
    pub state: *mut UnoptimizedCompileState,
    pub reusable_state: *mut ReusableUnoptimizedCompileState,
    pub extension: *mut Extension,
    pub script_scope: *mut DeclarationScope,
    pub stack_limit: usize,
    pub parameters_end_pos: i32,
    pub max_info_id: i32,
    pub compile_hint_callback: Option<unsafe fn(i32, *mut rt::c_void) -> bool>,
    pub compile_hint_callback_data: *mut rt::c_void,
    /// ----------- Inputs+Outputs of parsing and scope analysis -----------------
    pub character_stream: unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>,
    pub consumed_preparse_data: unique_ptr<ConsumedPreparseData, default_delete<ConsumedPreparseData>>,
    pub function_name: *const AstRawString,
    pub runtime_call_stats: *mut RuntimeCallStats,
    /// Used when block coverage is enabled.
    pub source_range_map: *mut SourceRangeMap,
    /// ----------- Output of parsing and scope analysis ------------------------
    pub literal: *mut FunctionLiteral,
    pub bits: u8,
}

impl ParseInfo {
    #[inline(always)]
    pub unsafe fn allow_eval_cache_bit(&self) -> bool { rt::bits_get(&raw const self.bits, 0, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_allow_eval_cache_bits(&mut self, value: bool) {
        rt::bits_set(&raw mut self.bits, 0, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn language_mode_bit(&self) -> LanguageMode {
        LanguageMode::from_raw(rt::bits_get(&raw const self.bits, 1, 1) as u8)
    }

    #[inline(always)]
    pub unsafe fn set_language_mode_bits(&mut self, value: LanguageMode) {
        rt::bits_set(&raw mut self.bits, 1, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn is_background_compilation_bit(&self) -> bool { rt::bits_get(&raw const self.bits, 2, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_is_background_compilation_bits(&mut self, value: bool) {
        rt::bits_set(&raw mut self.bits, 2, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn is_streaming_compilation_bit(&self) -> bool { rt::bits_get(&raw const self.bits, 3, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_is_streaming_compilation_bits(&mut self, value: bool) {
        rt::bits_set(&raw mut self.bits, 3, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn has_module_in_scope_chain_bit(&self) -> bool { rt::bits_get(&raw const self.bits, 4, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_has_module_in_scope_chain_bits(&mut self, value: bool) {
        rt::bits_set(&raw mut self.bits, 4, 1, value as u8)
    }
}

impl ParseInfo {
    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone {
        ReusableUnoptimizedCompileState::single_parse_zone((*this).reusable_state)
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> *const UnoptimizedCompileFlags { &raw const (*this).flags }

    #[inline]
    pub unsafe fn ast_string_constants(this: *const Self) -> *const AstStringConstants {
        ReusableUnoptimizedCompileState::ast_string_constants((*this).reusable_state)
    }

    #[inline]
    pub unsafe fn v8_file_logger(this: *const Self) -> *mut V8FileLogger {
        ReusableUnoptimizedCompileState::v8_file_logger((*this).reusable_state)
    }

    #[inline]
    pub unsafe fn dispatcher(this: *const Self) -> *mut LazyCompileDispatcher {
        ReusableUnoptimizedCompileState::dispatcher((*this).reusable_state)
    }

    #[inline]
    pub unsafe fn state(this: *const Self) -> *const UnoptimizedCompileState { (*this).state }

    /// Getters for state.
    #[inline]
    pub unsafe fn pending_error_handler(this: *mut Self) -> *mut PendingCompilationErrorHandler {
        UnoptimizedCompileState::pending_error_handler_mut((*this).state)
    }

    /// Accessors for per-thread state.
    #[inline]
    pub unsafe fn stack_limit(this: *const Self) -> usize { (*this).stack_limit }

    #[inline]
    pub unsafe fn runtime_call_stats(this: *const Self) -> *mut RuntimeCallStats { (*this).runtime_call_stats }

    /// Accessor methods for output flags.
    #[inline]
    pub unsafe fn allow_eval_cache(this: *const Self) -> bool { (*this).allow_eval_cache_bit() }

    #[inline]
    pub unsafe fn set_allow_eval_cache(this: *mut Self, value: bool) { (*this).set_allow_eval_cache_bits(value); }

    #[inline]
    pub unsafe fn language_mode(this: *const Self) -> LanguageMode { (*this).language_mode_bit() }

    #[inline]
    pub unsafe fn set_language_mode(this: *mut Self, value: LanguageMode) { (*this).set_language_mode_bits(value); }

    #[inline]
    pub unsafe fn character_stream(this: *const Self) -> *mut Utf16CharacterStream { (*this).character_stream.get() }

    #[inline]
    pub unsafe fn extension(this: *const Self) -> *mut Extension { (*this).extension }

    #[inline]
    pub unsafe fn set_extension(this: *mut Self, extension: *mut Extension) { (*this).extension = extension; }

    #[inline]
    pub unsafe fn set_consumed_preparse_data(
        this: *mut Self,
        mut data: unique_ptr<ConsumedPreparseData, default_delete<ConsumedPreparseData>>,
    ) {
        let _data = rt::guard(&raw mut data);
        unique_ptr::swap(&raw mut (*this).consumed_preparse_data, &raw mut data);
    }

    #[inline]
    pub unsafe fn consumed_preparse_data(this: *mut Self) -> *mut ConsumedPreparseData {
        (*this).consumed_preparse_data.get()
    }

    #[inline]
    pub unsafe fn script_scope(this: *const Self) -> *mut DeclarationScope { (*this).script_scope }

    #[inline]
    pub unsafe fn set_script_scope(this: *mut Self, script_scope: *mut DeclarationScope) {
        (*this).script_scope = script_scope;
    }

    #[inline]
    pub unsafe fn ast_value_factory(this: *const Self) -> *mut AstValueFactory {
        ReusableUnoptimizedCompileState::ast_value_factory((*this).reusable_state)
    }

    #[inline]
    pub unsafe fn function_name(this: *const Self) -> *const AstRawString { (*this).function_name }

    #[inline]
    pub unsafe fn set_function_name(this: *mut Self, function_name: *const AstRawString) {
        (*this).function_name = function_name;
    }

    #[inline]
    pub unsafe fn literal(this: *const Self) -> *mut FunctionLiteral { (*this).literal }

    #[inline]
    pub unsafe fn set_literal(this: *mut Self, literal: *mut FunctionLiteral) { (*this).literal = literal; }

    #[inline]
    pub unsafe fn parameters_end_pos(this: *const Self) -> i32 { (*this).parameters_end_pos }

    #[inline]
    pub unsafe fn set_parameters_end_pos(this: *mut Self, parameters_end_pos: i32) {
        (*this).parameters_end_pos = parameters_end_pos;
    }

    #[inline]
    pub unsafe fn is_wrapped_as_function(this: *const Self) -> bool {
        matches!((*Self::flags(this)).function_syntax_kind(), FunctionSyntaxKind::Wrapped)
    }

    #[inline]
    pub unsafe fn max_info_id(this: *const Self) -> i32 { (*this).max_info_id }

    #[inline]
    pub unsafe fn set_max_info_id(this: *mut Self, max_info_id: i32) { (*this).max_info_id = max_info_id; }

    #[inline]
    pub unsafe fn source_range_map(this: *const Self) -> *mut SourceRangeMap { (*this).source_range_map }

    #[inline]
    pub unsafe fn set_source_range_map(this: *mut Self, source_range_map: *mut SourceRangeMap) {
        (*this).source_range_map = source_range_map;
    }

    #[inline]
    pub unsafe fn is_background_compilation(this: *const Self) -> bool { (*this).is_background_compilation_bit() }

    #[inline]
    pub unsafe fn is_streaming_compilation(this: *const Self) -> bool { (*this).is_streaming_compilation_bit() }

    #[inline]
    pub unsafe fn set_is_streaming_compilation(this: *mut Self) { (*this).set_is_streaming_compilation_bits(true); }

    #[inline]
    pub unsafe fn has_module_in_scope_chain(this: *const Self) -> bool { (*this).has_module_in_scope_chain_bit() }

    #[inline]
    pub unsafe fn set_has_module_in_scope_chain(this: *mut Self) { (*this).set_has_module_in_scope_chain_bits(true); }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn set_compile_hint_callback_and_data(
        this: *mut Self,
        callback: Option<unsafe fn(i32, *mut rt::c_void) -> bool>,
        data: *mut rt::c_void,
    ) {
        rt::dcheck!((*this).compile_hint_callback.is_none());
        rt::dcheck!((*this).compile_hint_callback_data.is_null());
        (*this).compile_hint_callback = callback;
        (*this).compile_hint_callback_data = data;
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn compile_hint_callback(this: *const Self) -> Option<unsafe fn(i32, *mut rt::c_void) -> bool> {
        (*this).compile_hint_callback
    }

    #[inline]
    pub unsafe fn compile_hint_callback_data(this: *const Self) -> *mut rt::c_void {
        (*this).compile_hint_callback_data
    }
}

impl rt::Destroy for ParseInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParseInfo) { ParseInfo::destroy(this) }
}

impl UnoptimizedCompileFlags {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, script_id: i32) {
        (*this).flags = 0;
        (*this).script_id = script_id;
        (*this).function_kind = FunctionKind::NormalFunction;
        (*this).function_syntax_kind = FunctionSyntaxKind::Declaration;
        (*this).parsing_while_debugging = ParsingWhileDebugging::No;
        Self::set_coverage_enabled(this, Isolate::requires_bytecode_for_code_coverage(isolate));
        Self::set_block_coverage_enabled(this, Isolate::is_block_code_coverage(isolate));
        Self::set_allow_natives_syntax(this, V8_FLAGS.allow_natives_syntax.to_value());
        Self::set_allow_lazy_compile(this, true);
        Self::set_collect_source_positions(
            this,
            !V8_FLAGS.enable_lazy_source_positions.to_value()
                || Isolate::needs_detailed_optimized_code_line_info(isolate),
        );
        Self::set_post_parallel_compile_tasks_for_eager_toplevel(
            this,
            V8_FLAGS.parallel_compile_tasks_for_eager_toplevel.to_value(),
        );
        Self::set_post_parallel_compile_tasks_for_lazy(this, V8_FLAGS.parallel_compile_tasks_for_lazy.to_value());
        Self::set_allow_heap_allocation(this, true);
    }

    /// Set-up flags for a compiling a particular function (either a lazy compile
    /// or a recompile).
    pub unsafe fn for_function_compile(isolate: *mut Isolate, shared: Tagged<SharedFunctionInfo>) -> Self {
        let script = cast::<Script, HeapObject, _, Tagged<Script>>(SharedFunctionInfo::script(shared.arrow()));
        rt::local!(flags = Self::construct(isolate, Script::id(script.arrow())));
        Self::set_flags_from_function_shared_function_info(flags, shared);
        Self::set_flags_for_function_from_script(flags, script);
        if SharedFunctionInfo::has_bytecode_array(shared.arrow()) {
            let bytecode = SharedFunctionInfo::get_bytecode_array_isolate(shared.arrow(), isolate);
            if !BytecodeArray::has_source_position_table(bytecode.arrow()) {
                Self::set_coverage_enabled(
                    flags,
                    BytecodeArray::coverage_enabled_for_source_positions(bytecode.arrow()),
                );
                Self::set_block_coverage_enabled(
                    flags,
                    BytecodeArray::block_coverage_enabled_for_source_positions(bytecode.arrow()),
                );
            }
        }
        Self::set_allow_lazy_parsing(flags, true);
        Self::set_is_lazy_compile(flags, true);
        Self::set_is_repl_mode(flags, Script::is_repl_mode(script.arrow()));
        Self::set_class_initializer_allows_await(
            flags,
            SharedFunctionInfo::class_initializer_allows_await(shared.arrow()),
        );
        // Do not support re-parsing top-level function of a wrapped script.
        // DCHECK_IMPLIES(flags.is_toplevel(), !script->is_wrapped());
        *flags
    }

    /// Set-up flags for a full compilation of a given script.
    pub unsafe fn for_script_compile(isolate: *mut Isolate, script: Tagged<Script>) -> Self {
        rt::local!(flags = Self::construct(isolate, Script::id(script.arrow())));
        Self::set_flags_for_toplevel_compile(
            flags,
            Script::is_user_java_script(script.arrow()),
            Script::outer_language_mode(script.arrow()),
            construct_repl_mode(Script::is_repl_mode(script.arrow())),
            if Script::origin_options(script.arrow()).is_module() { ScriptType::Module } else { ScriptType::Classic },
            V8_FLAGS.lazy.to_value(),
        );
        Self::set_outer_language_mode(flags, Script::outer_language_mode(script.arrow()));
        Self::set_flags_for_function_from_script(flags, script);
        if Script::is_wrapped(script.arrow()) {
            Self::set_function_syntax_kind(flags, FunctionSyntaxKind::Wrapped);
            Self::set_is_eval(flags, true);
        }
        *flags
    }

    /// Set-up flags for a toplevel compilation.
    pub unsafe fn for_toplevel_compile(
        isolate: *mut Isolate,
        is_user_javascript: bool,
        language_mode: LanguageMode,
        repl_mode: REPLMode,
        type_: ScriptType,
        lazy: bool,
    ) -> Self {
        rt::local!(flags = Self::construct(isolate, Isolate::get_next_script_id(isolate)));
        Self::set_flags_for_toplevel_compile(flags, is_user_javascript, language_mode, repl_mode, type_, lazy);
        log!(isolate, script_event(ScriptEventType::ReserveId, (*flags).script_id()));
        *flags
    }

    /// Set-up flags for a parallel toplevel function compilation, based on the
    /// flags of an existing toplevel compilation.
    pub unsafe fn for_toplevel_function(toplevel_flags: Self, literal: *const FunctionLiteral) -> Self {
        rt::dcheck!(toplevel_flags.is_toplevel());
        rt::dcheck!(!FunctionLiteral::is_toplevel(literal));
        // Replicate the toplevel flags, then setup the function-specific flags.
        let mut flags = toplevel_flags;
        Self::set_flags_from_function_function_literal(&raw mut flags, literal);
        flags
    }

    /// Create flags for a test.
    pub unsafe fn for_test(isolate: *mut Isolate) -> Self {
        rt::local!(v = Self::construct(isolate, Script::TEMPORARY_SCRIPT_ID));
        *v
    }

    /// Set function info flags based on those in either FunctionLiteral or
    /// SharedFunctionInfo |function|
    pub unsafe fn set_flags_from_function_function_literal(this: *mut Self, function: *const FunctionLiteral) {
        Self::set_outer_language_mode(this, FunctionLiteral::language_mode(function));
        Self::set_function_kind(this, FunctionLiteral::kind(function));
        Self::set_function_syntax_kind(this, FunctionLiteral::syntax_kind(function));
        Self::set_requires_instance_members_initializer(
            this,
            FunctionLiteral::requires_instance_members_initializer(function),
        );
        Self::set_class_scope_has_private_brand(this, FunctionLiteral::class_scope_has_private_brand(function));
        Self::set_has_static_private_methods_or_accessors(
            this,
            FunctionLiteral::has_static_private_methods_or_accessors(function),
        );
        Self::set_private_name_lookup_skips_outer_class(
            this,
            FunctionLiteral::private_name_lookup_skips_outer_class(function),
        );
        Self::set_is_toplevel(this, FunctionLiteral::is_toplevel(function));
        Self::set_is_hoisted_in_context(this, FunctionLiteral::is_hoisted_in_context(function));
    }

    pub unsafe fn set_flags_from_function_shared_function_info(this: *mut Self, function: Tagged<SharedFunctionInfo>) {
        Self::set_outer_language_mode(this, SharedFunctionInfo::language_mode(function.arrow()));
        Self::set_function_kind(this, SharedFunctionInfo::kind(function.arrow()));
        Self::set_function_syntax_kind(this, SharedFunctionInfo::syntax_kind(function.arrow()));
        Self::set_requires_instance_members_initializer(
            this,
            SharedFunctionInfo::requires_instance_members_initializer(function.arrow()),
        );
        Self::set_class_scope_has_private_brand(
            this,
            SharedFunctionInfo::class_scope_has_private_brand(function.arrow()),
        );
        Self::set_has_static_private_methods_or_accessors(
            this,
            SharedFunctionInfo::has_static_private_methods_or_accessors(function.arrow()),
        );
        Self::set_private_name_lookup_skips_outer_class(
            this,
            SharedFunctionInfo::private_name_lookup_skips_outer_class(function.arrow()),
        );
        Self::set_is_toplevel(this, SharedFunctionInfo::is_toplevel(function.arrow()));
        Self::set_is_hoisted_in_context(this, SharedFunctionInfo::is_hoisted_in_context(function.arrow()));
    }

    pub unsafe fn set_flags_for_toplevel_compile(
        this: *mut Self,
        is_user_javascript: bool,
        language_mode: LanguageMode,
        repl_mode: REPLMode,
        type_: ScriptType,
        lazy: bool,
    ) {
        Self::set_is_toplevel(this, true);
        Self::set_allow_lazy_parsing(this, lazy);
        Self::set_allow_lazy_compile(this, lazy);
        Self::set_outer_language_mode(this, stricter_language_mode((*this).outer_language_mode(), language_mode));
        Self::set_is_repl_mode(this, matches!(repl_mode, REPLMode::Yes));
        Self::set_is_module(this, matches!(type_, ScriptType::Module));
        rt::dcheck!(!(*this).is_eval() || !(*this).is_module());
        Self::set_block_coverage_enabled(this, (*this).block_coverage_enabled() && is_user_javascript);
    }

    pub unsafe fn set_flags_for_function_from_script(this: *mut Self, script: Tagged<Script>) {
        // DCHECK_EQ(script_id(), script->id());
        Self::set_is_eval(this, (*this).is_toplevel() && Script::has_eval_origin(script.arrow()));
        Self::set_is_module(this, Script::origin_options(script.arrow()).is_module());
        rt::dcheck!(!(*this).is_eval() || !(*this).is_module());
        Self::set_block_coverage_enabled(
            this,
            (*this).block_coverage_enabled() && Script::is_user_java_script(script.arrow()),
        );
        if (*this).is_toplevel()
            && matches!(Script::compilation_kind(script.arrow()), CompilationKind::FunctionConstructor)
        {
            Self::set_parse_restriction(this, ParseRestriction::ONLY_SINGLE_FUNCTION_LITERAL);
        }
    }
}

impl ReusableUnoptimizedCompileState {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        (*this).hash_seed = HashSeed::from_isolate(isolate);
        (*this).allocator = Isolate::allocator(isolate);
        (*this).v8_file_logger = Isolate::v8_file_logger(isolate);
        (*this).dispatcher = Isolate::lazy_compile_dispatcher(isolate);
        (*this).ast_string_constants = Isolate::ast_string_constants(isolate);
        Zone::construct(
            &raw mut (*this).ast_raw_string_zone,
            (*this).allocator,
            c"unoptimized-compile-ast-raw-string-zone".as_ptr(),
        );
        Zone::construct(
            &raw mut (*this).single_parse_zone,
            (*this).allocator,
            c"unoptimized-compile-parse-zone".as_ptr(),
        );
        let p = rt::operator_new(size_of::<AstValueFactory>()) as *mut AstValueFactory;
        AstValueFactory::construct_with_single_parse_zone(
            p,
            Self::ast_raw_string_zone(this),
            Self::single_parse_zone(this),
            Self::ast_string_constants(this),
            Self::hash_seed(this),
        );
        (*this).ast_value_factory = unique_ptr::with_ptr(p);
    }
}

rt::forward!(ReusableUnoptimizedCompileState as ConstructWithIsolate<Isolate>: construct(this: *mut Self, isolate: *mut Isolate) = Self::construct);

impl ReusableUnoptimizedCompileState {
    pub unsafe fn construct_from_local_isolate(this: *mut Self, isolate: *mut LocalIsolate) {
        (*this).hash_seed = HashSeed::from_local_isolate(isolate);
        (*this).allocator = LocalIsolate::allocator(isolate);
        (*this).v8_file_logger = LocalIsolate::main_thread_logger(isolate);
        (*this).dispatcher = LocalIsolate::lazy_compile_dispatcher(isolate);
        (*this).ast_string_constants = LocalIsolate::ast_string_constants(isolate);
        Zone::construct(
            &raw mut (*this).ast_raw_string_zone,
            (*this).allocator,
            c"unoptimized-compile-ast-raw-string-zone".as_ptr(),
        );
        Zone::construct(
            &raw mut (*this).single_parse_zone,
            (*this).allocator,
            c"unoptimized-compile-parse-zone".as_ptr(),
        );
        let p = rt::operator_new(size_of::<AstValueFactory>()) as *mut AstValueFactory;
        AstValueFactory::construct_with_single_parse_zone(
            p,
            Self::ast_raw_string_zone(this),
            Self::single_parse_zone(this),
            Self::ast_string_constants(this),
            Self::hash_seed(this),
        );
        (*this).ast_value_factory = unique_ptr::with_ptr(p);
    }

    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<AstValueFactory, default_delete<AstValueFactory>>::destroy_2::<()>(
            &raw mut (*this).ast_value_factory,
        );
        Zone::destroy(&raw mut (*this).single_parse_zone);
        Zone::destroy(&raw mut (*this).ast_raw_string_zone);
    }
}

rt::forward!(ReusableUnoptimizedCompileState as Dtor<(), (), (), 0, 0, 0>: dtor(this: *mut Self) = Self::destroy);

impl ParseInfo {
    pub unsafe fn construct_with_flags(
        this: *mut Self,
        flags: UnoptimizedCompileFlags,
        state: *mut UnoptimizedCompileState,
        reusable_state: *mut ReusableUnoptimizedCompileState,
        stack_limit: usize,
        runtime_call_stats: *mut RuntimeCallStats,
    ) {
        (*this).flags = flags;
        (*this).state = state;
        (*this).reusable_state = reusable_state;
        (*this).extension = ptr::null_mut();
        (*this).script_scope = ptr::null_mut();
        (*this).stack_limit = stack_limit;
        (*this).parameters_end_pos = NO_SOURCE_POSITION;
        (*this).max_info_id = INVALID_INFO_ID;
        (*this).compile_hint_callback = None;
        (*this).compile_hint_callback_data = ptr::null_mut();
        (*this).character_stream = unique_ptr::from_mutrtcvoid(ptr::null_mut());
        (*this).consumed_preparse_data = unique_ptr::new();
        (*this).function_name = ptr::null();
        (*this).runtime_call_stats = runtime_call_stats;
        (*this).source_range_map = ptr::null_mut();
        (*this).literal = ptr::null_mut();
        (*this).bits = 0;
        (*this).set_language_mode_bits(flags.outer_language_mode());
        (*this).set_is_background_compilation_bits(false);
        (*this).set_is_streaming_compilation_bits(false);
        (*this).set_has_module_in_scope_chain_bits(flags.is_module());
        if flags.block_coverage_enabled() {
            Self::allocate_source_range_map(this);
        }
    }

    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        flags: UnoptimizedCompileFlags,
        state: *mut UnoptimizedCompileState,
        reusable_state: *mut ReusableUnoptimizedCompileState,
    ) {
        Self::construct_with_flags(
            this,
            flags,
            state,
            reusable_state,
            StackGuard::real_climit(Isolate::stack_guard(isolate)),
            Counters::runtime_call_stats(Isolate::counters(isolate)),
        );
    }

    pub unsafe fn construct_local_isolate(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        flags: UnoptimizedCompileFlags,
        state: *mut UnoptimizedCompileState,
        reusable_state: *mut ReusableUnoptimizedCompileState,
        stack_limit: usize,
    ) {
        Self::construct_with_flags(
            this,
            flags,
            state,
            reusable_state,
            stack_limit,
            LocalIsolate::runtime_call_stats(isolate),
        );
    }

    pub unsafe fn destroy(this: *mut Self) {
        ReusableUnoptimizedCompileState::notify_single_parse_completed((*this).reusable_state);
        unique_ptr::destroy::<(), (), ()>(&raw mut (*this).consumed_preparse_data);
        unique_ptr::destroy::<(), (), ()>(&raw mut (*this).character_stream);
    }
}

rt::forward!(ParseInfo as Dtor<(), (), (), 0, 0, 0>: dtor(this: *mut Self) = Self::destroy);

impl ParseInfo {
    pub unsafe fn scope(this: *const Self) -> *mut DeclarationScope { FunctionLiteral::scope(Self::literal(this)) }

    pub unsafe fn create_script<IsolateT: Copy, T: Copy>(
        this: *mut Self,
        isolate: *mut IsolateT,
        source: DirectHandle<String>,
        maybe_wrapped_arguments: MaybeDirectHandle<FixedArray>,
        origin_options: ScriptOriginOptions,
        natives: NativesFlag,
    ) -> Handle<Script>
    where
        DirectHandle<Script>: IndirectHandle<IsolateT, Script>,
        T: AllocateRaw + ProcessNewScript,
        FactoryBase<T>: ReadOnlyRoots + factory_base::Isolate<IsolateT>,
        *const Script: factory_base::DirectHandle<IsolateT, Script>,
        IsolateT: Factory<T>,
    {
        // Create a script object describing the script to be compiled.
        // DCHECK(flags().script_id() >= 0 || flags().script_id() == Script::TEMPORARY_SCRIPT_ID);
        let mut event = ScriptEventType::Create;
        if Self::is_streaming_compilation(this) {
            event = if Self::is_background_compilation(this) {
                ScriptEventType::StreamingCompileBackground
            } else {
                ScriptEventType::StreamingCompileForeground
            };
        } else if Self::is_background_compilation(this) {
            event = ScriptEventType::BackgroundCompile;
        }
        let script = FactoryBase::<T>::new_script_with_id::<IsolateT>(
            <IsolateT as Factory<T>>::factory(isolate) as *mut FactoryBase<T>,
            DirectHandle::from_direct_handle(source),
            (*Self::flags(this)).script_id(),
            event,
        );
        let raw_script = script.deref();
        match natives {
            NativesFlag::EXTENSION_CODE => {
                Script::set_type(raw_script.arrow(), script::ScriptType::Extension);
            }
            NativesFlag::INSPECTOR_CODE => {
                Script::set_type(raw_script.arrow(), script::ScriptType::Inspector);
            }
            NativesFlag::NOT_NATIVES_CODE => {}
        }
        Script::set_origin_options(raw_script.arrow(), origin_options);
        Script::set_is_repl_mode(raw_script.arrow(), (*Self::flags(this)).is_repl_mode());
        Script::set_outer_language_mode(raw_script.arrow(), (*Self::flags(this)).outer_language_mode());
        // DCHECK_EQ(is_wrapped_as_function(), !maybe_wrapped_arguments.is_null());
        if Self::is_wrapped_as_function(this) {
            Script::set_compilation_kind(raw_script.arrow(), CompilationKind::Wrapped);
            Script::set_wrapped_arguments(
                raw_script.arrow(),
                maybe_wrapped_arguments.to_handle_checked().deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else if (*Self::flags(this)).is_eval() {
            Script::set_compilation_kind(raw_script.arrow(), CompilationKind::DirectEval);
        }
        Self::check_flags_for_toplevel_compile_from_script(this, raw_script);
        script
    }

    pub unsafe fn allocate_source_range_map(this: *mut Self) {
        rt::dcheck!((*Self::flags(this)).block_coverage_enabled());
        rt::dcheck!(Self::source_range_map(this).is_null());
        Self::set_source_range_map(this, Zone::make_zone::<SourceRangeMap>(Self::zone(this), Self::zone(this)));
    }

    pub unsafe fn reset_character_stream(this: *mut Self) {
        unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::reset_ptr::<(), (), ()>(
            &raw mut (*this).character_stream,
            ptr::null_mut(),
        );
    }

    pub unsafe fn set_character_stream(
        this: *mut Self,
        mut character_stream: unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>,
    ) {
        let _character_stream = rt::guard(&raw mut character_stream);
        // DCHECK_NULL(character_stream);
        unique_ptr::swap(&raw mut (*this).character_stream, &raw mut character_stream);
    }

    pub unsafe fn check_flags_for_toplevel_compile_from_script(this: *mut Self, script: Tagged<Script>) {
        Self::check_flags_for_function_from_script(this, script);
        rt::dcheck!((*Self::flags(this)).is_toplevel());
        // DCHECK_EQ(flags().is_repl_mode(), script->is_repl_mode());
        // DCHECK_EQ(flags().function_syntax_kind(), FunctionSyntaxKind::Wrapped);
        Script::is_wrapped(script.arrow());
    }

    pub unsafe fn check_flags_for_function_from_script(this: *mut Self, script: Tagged<Script>) {
        // DCHECK_EQ(flags().script_id(), script->id());
        // We set "is_eval" for wrapped scripts to get an outer declaration scope.
        // This is a bit hacky, but ok since we can't be both eval and wrapped.
        // DCHECK_EQ(flags().is_eval() && !script->is_wrapped(), flags().is_toplevel() && script->has_eval_origin());
        // DCHECK_EQ(flags().is_module(), script->origin_options().is_module());
        // DCHECK_IMPLIES(flags().block_coverage_enabled() && script->is_user_java_script(), source_range_map() !=
        //     nullptr);
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/parsing/parse_info.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
