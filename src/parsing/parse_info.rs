// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/parsing/parse-info.cc, src/parsing/parse-info.h

use crate::include::v8_extension::Extension;
use crate::include::v8_message::ScriptOriginOptions;
use crate::include::v8_script::ScriptType;
use crate::lib::memory::{default_delete, unique_ptr};
use crate::src::ast::ast::FunctionLiteral;
use crate::src::ast::ast_source_ranges::SourceRangeMap;
use crate::src::ast::ast_value_factory::{AstRawString, AstStringConstants, AstValueFactory};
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
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, DirectHandleString, Handle_2};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::logging::log::{V8FileLogger, log};
use crate::src::logging::runtime_call_stats::RuntimeCallStats;
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::script;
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
use crate::src::parsing::parallel_preparser::ParallelPreparser;
use crate::src::parsing::pending_compilation_error_handler::PendingCompilationErrorHandler;
use crate::src::parsing::preparse_data::ConsumedPreparseData;
use crate::src::parsing::scanner::Utf16CharacterStream;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn set_allow_heap_allocation(&self, value: bool) -> Ptr<Self> {
        self.m().flags =
            <BitField<bool, 26, 1>>::update::<{ <BitField<bool, 26, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_26 }>(
                self.flags, value,
            );
        self.p()
    }

    #[inline]
    pub unsafe fn set_allow_lazy_compile(&self, value: bool) -> Ptr<Self> {
        self.m().flags =
            <BitField<bool, 16, 1>>::update::<{ <BitField<bool, 16, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_16 }>(
                self.flags, value,
            );
        self.p()
    }

    #[inline]
    pub unsafe fn set_allow_lazy_parsing(&self, value: bool) -> Ptr<Self> {
        self.m().flags =
            <BitField<bool, 7, 1>>::update::<{ <BitField<bool, 7, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_7 }>(
                self.flags, value,
            );
        self.p()
    }

    #[inline]
    pub unsafe fn set_allow_natives_syntax(&self, value: bool) -> Ptr<Self> {
        self.m().flags =
            <BitField<bool, 15, 1>>::update::<{ <BitField<bool, 15, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_15 }>(
                self.flags, value,
            );
        self.p()
    }

    #[inline]
    pub unsafe fn set_block_coverage_enabled(&self, value: bool) -> Ptr<Self> {
        self.m().flags =
            <BitField<bool, 10, 1>>::update::<{ <BitField<bool, 10, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_10 }>(
                self.flags, value,
            );
        self.p()
    }

    #[inline]
    pub unsafe fn set_class_initializer_allows_await(&self, value: bool) -> Ptr<Self> {
        self.m().flags =
            <BitField<bool, 25, 1>>::update::<{ <BitField<bool, 25, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_25 }>(
                self.flags, value,
            );
        self.p()
    }

    #[inline]
    pub unsafe fn set_class_scope_has_private_brand(&self, value: bool) -> Ptr<Self> {
        self.m().flags =
            <BitField<bool, 11, 1>>::update::<{ <BitField<bool, 11, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_11 }>(
                self.flags, value,
            );
        self.p()
    }

    #[inline]
    pub unsafe fn set_collect_source_positions(&self, value: bool) -> Ptr<Self> {
        self.m().flags =
            <BitField<bool, 19, 1>>::update::<{ <BitField<bool, 19, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_19 }>(
                self.flags, value,
            );
        self.p()
    }

    #[inline]
    pub unsafe fn set_compile_hints_magic_enabled(&self, value: bool) -> Ptr<Self> {
        self.m().flags =
            <BitField<bool, 22, 1>>::update::<{ <BitField<bool, 22, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_22 }>(
                self.flags, value,
            );
        self.p()
    }

    #[inline]
    pub unsafe fn set_compile_hints_per_function_magic_enabled(&self, value: bool) -> Ptr<Self> {
        self.m().flags =
            <BitField<bool, 23, 1>>::update::<{ <BitField<bool, 23, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_23 }>(
                self.flags, value,
            );
        self.p()
    }

    #[inline]
    pub unsafe fn set_coverage_enabled(&self, value: bool) -> Ptr<Self> {
        self.m().flags =
            <BitField<bool, 9, 1>>::update::<{ <BitField<bool, 9, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_9 }>(
                self.flags, value,
            );
        self.p()
    }

    #[inline]
    pub unsafe fn set_has_static_private_methods_or_accessors(&self, value: bool) -> Ptr<Self> {
        self.m().flags =
            <BitField<bool, 14, 1>>::update::<{ <BitField<bool, 14, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_14 }>(
                self.flags, value,
            );
        self.p()
    }

    #[inline]
    pub unsafe fn set_is_eager(&self, value: bool) -> Ptr<Self> {
        self.m().flags =
            <BitField<bool, 1, 1>>::update::<{ <BitField<bool, 1, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_1 }>(
                self.flags, value,
            );
        self.p()
    }

    #[inline]
    pub unsafe fn set_is_eval(&self, value: bool) -> Ptr<Self> {
        self.m().flags =
            <BitField<bool, 2, 1>>::update::<{ <BitField<bool, 2, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_2 }>(
                self.flags, value,
            );
        self.p()
    }

    #[inline]
    pub unsafe fn set_is_hoisted_in_context(&self, value: bool) -> Ptr<Self> {
        self.m().flags =
            <BitField<bool, 24, 1>>::update::<{ <BitField<bool, 24, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_24 }>(
                self.flags, value,
            );
        self.p()
    }

    #[inline]
    pub unsafe fn set_is_lazy_compile(&self, value: bool) -> Ptr<Self> {
        self.m().flags =
            <BitField<bool, 8, 1>>::update::<{ <BitField<bool, 8, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_8 }>(
                self.flags, value,
            );
        self.p()
    }

    #[inline]
    pub unsafe fn set_is_module(&self, value: bool) -> Ptr<Self> {
        self.m().flags =
            <BitField<bool, 6, 1>>::update::<{ <BitField<bool, 6, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_6 }>(
                self.flags, value,
            );
        self.p()
    }

    #[inline]
    pub unsafe fn set_is_reparse(&self, value: bool) -> Ptr<Self> {
        self.m().flags =
            <BitField<bool, 3, 1>>::update::<{ <BitField<bool, 3, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_3 }>(
                self.flags, value,
            );
        self.p()
    }

    #[inline]
    pub unsafe fn set_is_repl_mode(&self, value: bool) -> Ptr<Self> {
        self.m().flags =
            <BitField<bool, 20, 1>>::update::<{ <BitField<bool, 20, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_20 }>(
                self.flags, value,
            );
        self.p()
    }

    #[inline]
    pub unsafe fn set_is_toplevel(&self, value: bool) -> Ptr<Self> {
        self.m().flags =
            <BitField<bool, 0, 1>>::update::<{ <BitField<bool, 0, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_0 }>(
                self.flags, value,
            );
        self.p()
    }

    #[inline]
    pub unsafe fn set_outer_language_mode(&self, value: LanguageMode) -> Ptr<Self> {
        self.m().flags = <BitField<LanguageMode, 4, 1>>::update::<
            { <BitField<LanguageMode, 4, 1>>::MASK_LANGUAGE_MODE },
            0,
            { BIT_FIELD_SHIFT_4 },
        >(self.flags, value);
        self.p()
    }

    #[inline]
    pub unsafe fn set_parse_restriction(&self, value: ParseRestriction) -> Ptr<Self> {
        self.m().flags = <BitField<ParseRestriction, 5, 1>>::update::<
            { <BitField<ParseRestriction, 5, 1>>::MASK_PARSE_RESTRICTION },
            0,
            0,
        >(self.flags, value);
        self.p()
    }

    #[inline]
    pub unsafe fn set_post_parallel_compile_tasks_for_eager_toplevel(&self, value: bool) -> Ptr<Self> {
        self.m().flags =
            <BitField<bool, 17, 1>>::update::<{ <BitField<bool, 17, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_17 }>(
                self.flags, value,
            );
        self.p()
    }

    #[inline]
    pub unsafe fn set_post_parallel_compile_tasks_for_lazy(&self, value: bool) -> Ptr<Self> {
        self.m().flags =
            <BitField<bool, 18, 1>>::update::<{ <BitField<bool, 18, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_18 }>(
                self.flags, value,
            );
        self.p()
    }

    #[inline]
    pub unsafe fn set_private_name_lookup_skips_outer_class(&self, value: bool) -> Ptr<Self> {
        self.m().flags =
            <BitField<bool, 12, 1>>::update::<{ <BitField<bool, 12, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_12 }>(
                self.flags, value,
            );
        self.p()
    }

    #[inline]
    pub unsafe fn set_produce_compile_hints(&self, value: bool) -> Ptr<Self> {
        self.m().flags =
            <BitField<bool, 21, 1>>::update::<{ <BitField<bool, 21, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_21 }>(
                self.flags, value,
            );
        self.p()
    }

    #[inline]
    pub unsafe fn set_requires_instance_members_initializer(&self, value: bool) -> Ptr<Self> {
        self.m().flags =
            <BitField<bool, 13, 1>>::update::<{ <BitField<bool, 13, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_13 }>(
                self.flags, value,
            );
        self.p()
    }

    #[inline]
    pub unsafe fn script_id(self) -> i32 { self.script_id }

    #[inline]
    pub unsafe fn set_script_id(&self, value: i32) -> Ptr<Self> {
        self.m().script_id = value;
        self.p()
    }

    #[inline]
    pub unsafe fn function_kind(self) -> FunctionKind { self.function_kind }

    #[inline]
    pub unsafe fn set_function_kind(&self, value: FunctionKind) -> Ptr<Self> {
        self.m().function_kind = value;
        self.p()
    }

    #[inline]
    pub unsafe fn function_syntax_kind(self) -> FunctionSyntaxKind { self.function_syntax_kind }

    #[inline]
    pub unsafe fn set_function_syntax_kind(&self, value: FunctionSyntaxKind) -> Ptr<Self> {
        self.m().function_syntax_kind = value;
        self.p()
    }

    #[inline]
    pub unsafe fn parsing_while_debugging(self) -> ParsingWhileDebugging { self.parsing_while_debugging }

    #[inline]
    pub unsafe fn set_parsing_while_debugging(&self, value: ParsingWhileDebugging) -> Ptr<Self> {
        self.m().parsing_while_debugging = value;
        self.p()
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
    pub unsafe fn destroy(&self) { self.pending_error_handler.destroy(); }

    #[inline]
    pub unsafe fn pending_error_handler(&self) -> Ptr<PendingCompilationErrorHandler> { self.pending_error_handler.p() }

    #[inline]
    pub unsafe fn pending_error_handler_mut(&self) -> Ptr<PendingCompilationErrorHandler> {
        self.pending_error_handler.p()
    }
}

impl rt::Destroy for UnoptimizedCompileState {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnoptimizedCompileState) { UnoptimizedCompileState::destroy(&*this) }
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
    pub allocator: Ptr<AccountingAllocator>,
    pub v8_file_logger: Ptr<V8FileLogger>,
    pub dispatcher: Ptr<LazyCompileDispatcher>,
    pub ast_string_constants: Ptr<AstStringConstants>,
    pub ast_raw_string_zone: Zone,
    pub single_parse_zone: Zone,
    pub ast_value_factory: unique_ptr<AstValueFactory, default_delete<AstValueFactory>>,
}

impl ReusableUnoptimizedCompileState {
    /// The AstRawString Zone stores the AstRawStrings in the AstValueFactory that
    /// can be reused across parses, and thereforce should stay alive between
    /// parses that reuse this reusable state and its AstValueFactory.
    #[inline]
    pub unsafe fn ast_raw_string_zone(&self) -> Ptr<Zone> { self.ast_raw_string_zone.p() }

    /// The single parse Zone stores the data of a single parse, and can be cleared
    /// when that parse completes.
    ///
    /// This is in "reusable" state despite being wiped per-parse, because it
    /// allows us to reuse the Zone itself, and e.g. keep the same single parse
    /// Zone pointer in the AstValueFactory.
    #[inline]
    pub unsafe fn single_parse_zone(&self) -> Ptr<Zone> { self.single_parse_zone.p() }

    #[inline]
    pub unsafe fn notify_single_parse_completed(&self) { self.single_parse_zone.reset(); }

    #[inline]
    pub unsafe fn ast_value_factory(&self) -> Ptr<AstValueFactory> { self.ast_value_factory.get() }

    #[inline]
    pub unsafe fn hash_seed(&self) -> HashSeed { self.hash_seed }

    #[inline]
    pub unsafe fn allocator(&self) -> Ptr<AccountingAllocator> { self.allocator }

    #[inline]
    pub unsafe fn ast_string_constants(&self) -> Ptr<AstStringConstants> { self.ast_string_constants }

    /// TODO(cbruni): Switch this back to the main logger.
    #[inline]
    pub unsafe fn v8_file_logger(&self) -> Ptr<V8FileLogger> { self.v8_file_logger }

    #[inline]
    pub unsafe fn dispatcher(&self) -> Ptr<LazyCompileDispatcher> { self.dispatcher }
}

impl rt::Destroy for ReusableUnoptimizedCompileState {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReusableUnoptimizedCompileState) { ReusableUnoptimizedCompileState::destroy(&*this) }
}

#[cfg(not(feature = "libv8.so"))]
/// A container for the inputs, configuration options, and outputs of parsing.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseInfo {
    /// ------------- Inputs to parsing and scope analysis -----------------------
    pub flags: UnoptimizedCompileFlags,
    pub state: Ptr<UnoptimizedCompileState>,
    pub reusable_state: Ptr<ReusableUnoptimizedCompileState>,
    pub extension: Ptr<Extension>,
    pub script_scope: Ptr<DeclarationScope>,
    pub stack_limit: usize,
    pub parameters_end_pos: i32,
    pub max_info_id: i32,
    pub compile_hint_callback: Option<unsafe fn(i32, *mut rt::c_void) -> bool>,
    pub compile_hint_callback_data: Ptr<rt::c_void>,
    /// ----------- Inputs+Outputs of parsing and scope analysis -----------------
    pub character_stream: unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>,
    pub consumed_preparse_data: unique_ptr<ConsumedPreparseData, default_delete<ConsumedPreparseData>>,
    pub parallel_preparser: unique_ptr<ParallelPreparser, default_delete<ParallelPreparser>>,
    pub function_name: Ptr<AstRawString>,
    pub runtime_call_stats: Ptr<RuntimeCallStats>,
    /// Used when block coverage is enabled.
    pub source_range_map: Ptr<SourceRangeMap>,
    /// ----------- Output of parsing and scope analysis ------------------------
    pub literal: Ptr<FunctionLiteral>,
    pub bits: u8,
}

impl ParseInfo {
    #[inline(always)]
    pub unsafe fn allow_eval_cache_bit(&self) -> bool { rt::bits_get(&raw const self.bits, 0, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_allow_eval_cache_bits(&self, value: bool) {
        rt::bits_set((&raw const self.bits).cast_mut(), 0, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn language_mode_bit(&self) -> LanguageMode {
        LanguageMode::from_raw(rt::bits_get(&raw const self.bits, 1, 1) as u8)
    }

    #[inline(always)]
    pub unsafe fn set_language_mode_bits(&self, value: LanguageMode) {
        rt::bits_set((&raw const self.bits).cast_mut(), 1, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn is_background_compilation_bit(&self) -> bool { rt::bits_get(&raw const self.bits, 2, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_is_background_compilation_bits(&self, value: bool) {
        rt::bits_set((&raw const self.bits).cast_mut(), 2, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn is_streaming_compilation_bit(&self) -> bool { rt::bits_get(&raw const self.bits, 3, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_is_streaming_compilation_bits(&self, value: bool) {
        rt::bits_set((&raw const self.bits).cast_mut(), 3, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn has_module_in_scope_chain_bit(&self) -> bool { rt::bits_get(&raw const self.bits, 4, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_has_module_in_scope_chain_bits(&self, value: bool) {
        rt::bits_set((&raw const self.bits).cast_mut(), 4, 1, value as u8)
    }
}

impl ParseInfo {
    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.reusable_state.single_parse_zone() }

    #[inline]
    pub unsafe fn flags(&self) -> Ptr<UnoptimizedCompileFlags> { self.flags.p() }

    /// Getters for reusable state.
    #[inline]
    pub unsafe fn hash_seed(&self) -> HashSeed { self.reusable_state.hash_seed() }

    #[inline]
    pub unsafe fn allocator(&self) -> Ptr<AccountingAllocator> { self.reusable_state.allocator() }

    #[inline]
    pub unsafe fn ast_string_constants(&self) -> Ptr<AstStringConstants> { self.reusable_state.ast_string_constants() }

    #[inline]
    pub unsafe fn v8_file_logger(&self) -> Ptr<V8FileLogger> { self.reusable_state.v8_file_logger() }

    #[inline]
    pub unsafe fn dispatcher(&self) -> Ptr<LazyCompileDispatcher> { self.reusable_state.dispatcher() }

    #[inline]
    pub unsafe fn state(&self) -> Ptr<UnoptimizedCompileState> { self.state }

    /// Getters for state.
    #[inline]
    pub unsafe fn pending_error_handler(&self) -> Ptr<PendingCompilationErrorHandler> {
        self.state.pending_error_handler_mut()
    }

    /// Accessors for per-thread state.
    #[inline]
    pub unsafe fn stack_limit(&self) -> usize { self.stack_limit }

    #[inline]
    pub unsafe fn runtime_call_stats(&self) -> Ptr<RuntimeCallStats> { self.runtime_call_stats }

    /// Accessor methods for output flags.
    #[inline]
    pub unsafe fn allow_eval_cache(&self) -> bool { self.allow_eval_cache_bit() }

    #[inline]
    pub unsafe fn set_allow_eval_cache(&self, value: bool) { self.set_allow_eval_cache_bits(value); }

    #[inline]
    pub unsafe fn language_mode(&self) -> LanguageMode { self.language_mode_bit() }

    #[inline]
    pub unsafe fn set_language_mode(&self, value: LanguageMode) { self.set_language_mode_bits(value); }

    #[inline]
    pub unsafe fn character_stream(&self) -> Ptr<Utf16CharacterStream> { self.character_stream.get() }

    #[inline]
    pub unsafe fn extension(&self) -> Ptr<Extension> { self.extension }

    #[inline]
    pub unsafe fn set_extension(&self, extension: Ptr<Extension>) { self.m().extension = extension; }

    #[inline]
    pub unsafe fn set_consumed_preparse_data(
        &self,
        mut data: unique_ptr<ConsumedPreparseData, default_delete<ConsumedPreparseData>>,
    ) {
        let _data = rt::guard(data.p());
        self.consumed_preparse_data.swap(data.p());
    }

    #[inline]
    pub unsafe fn consumed_preparse_data(&self) -> Ptr<ConsumedPreparseData> { self.consumed_preparse_data.get() }

    /// The preparse data of the functions in the literal can be in there.
    #[inline]
    pub unsafe fn parallel_preparser(&self) -> Ptr<ParallelPreparser> { self.parallel_preparser.get() }

    #[inline]
    pub unsafe fn script_scope(&self) -> Ptr<DeclarationScope> { self.script_scope }

    #[inline]
    pub unsafe fn set_script_scope(&self, script_scope: Ptr<DeclarationScope>) { self.m().script_scope = script_scope; }

    #[inline]
    pub unsafe fn ast_value_factory(&self) -> Ptr<AstValueFactory> { self.reusable_state.ast_value_factory() }

    #[inline]
    pub unsafe fn function_name(&self) -> Ptr<AstRawString> { self.function_name }

    #[inline]
    pub unsafe fn set_function_name(&self, function_name: Ptr<AstRawString>) { self.m().function_name = function_name; }

    #[inline]
    pub unsafe fn literal(&self) -> Ptr<FunctionLiteral> { self.literal }

    #[inline]
    pub unsafe fn set_literal(&self, literal: Ptr<FunctionLiteral>) { self.m().literal = literal; }

    #[inline]
    pub unsafe fn parameters_end_pos(&self) -> i32 { self.parameters_end_pos }

    #[inline]
    pub unsafe fn set_parameters_end_pos(&self, parameters_end_pos: i32) {
        self.m().parameters_end_pos = parameters_end_pos;
    }

    #[inline]
    pub unsafe fn is_wrapped_as_function(&self) -> bool {
        matches!(self.flags().function_syntax_kind(), FunctionSyntaxKind::Wrapped)
    }

    #[inline]
    pub unsafe fn max_info_id(&self) -> i32 { self.max_info_id }

    #[inline]
    pub unsafe fn set_max_info_id(&self, max_info_id: i32) { self.m().max_info_id = max_info_id; }

    #[inline]
    pub unsafe fn source_range_map(&self) -> Ptr<SourceRangeMap> { self.source_range_map }

    #[inline]
    pub unsafe fn set_source_range_map(&self, source_range_map: Ptr<SourceRangeMap>) {
        self.m().source_range_map = source_range_map;
    }

    #[inline]
    pub unsafe fn is_background_compilation(&self) -> bool { self.is_background_compilation_bit() }

    #[inline]
    pub unsafe fn is_streaming_compilation(&self) -> bool { self.is_streaming_compilation_bit() }

    #[inline]
    pub unsafe fn set_is_streaming_compilation(&self) { self.set_is_streaming_compilation_bits(true); }

    #[inline]
    pub unsafe fn has_module_in_scope_chain(&self) -> bool { self.has_module_in_scope_chain_bit() }

    #[inline]
    pub unsafe fn set_has_module_in_scope_chain(&self) { self.set_has_module_in_scope_chain_bits(true); }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn set_compile_hint_callback_and_data(
        &self,
        callback: Option<unsafe fn(i32, *mut rt::c_void) -> bool>,
        data: Ptr<rt::c_void>,
    ) {
        rt::dcheck!(self.compile_hint_callback.is_none());
        rt::dcheck!(self.compile_hint_callback_data.is_null());
        self.m().compile_hint_callback = callback;
        self.m().compile_hint_callback_data = data;
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn compile_hint_callback(&self) -> Option<unsafe fn(i32, *mut rt::c_void) -> bool> {
        self.compile_hint_callback
    }

    #[inline]
    pub unsafe fn compile_hint_callback_data(&self) -> Ptr<rt::c_void> { self.compile_hint_callback_data }
}

impl rt::Destroy for ParseInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParseInfo) { ParseInfo::destroy(&*this) }
}

impl UnoptimizedCompileFlags {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, script_id: i32) {
        self.m().flags = 0;
        self.m().script_id = script_id;
        self.m().function_kind = FunctionKind::NormalFunction;
        self.m().function_syntax_kind = FunctionSyntaxKind::Declaration;
        self.m().parsing_while_debugging = ParsingWhileDebugging::No;
        self.set_coverage_enabled(isolate.requires_bytecode_for_code_coverage());
        self.set_block_coverage_enabled(isolate.is_block_code_coverage());
        self.set_allow_natives_syntax(V8_FLAGS.allow_natives_syntax.to_value());
        self.set_allow_lazy_compile(true);
        self.set_collect_source_positions(
            !V8_FLAGS.enable_lazy_source_positions.to_value() || isolate.needs_detailed_optimized_code_line_info(),
        );
        self.set_post_parallel_compile_tasks_for_eager_toplevel(
            V8_FLAGS.parallel_compile_tasks_for_eager_toplevel.to_value(),
        );
        self.set_post_parallel_compile_tasks_for_lazy(V8_FLAGS.parallel_compile_tasks_for_lazy.to_value());
        self.set_allow_heap_allocation(true);
    }

    /// Set-up flags for a compiling a particular function (either a lazy compile
    /// or a recompile).
    pub unsafe fn for_function_compile(isolate: Ptr<Isolate>, shared: Tagged<SharedFunctionInfo>) -> Self {
        let script = cast::<Script, HeapObject, _, Tagged<Script>>(shared.script());
        rt::local!(flags = Self::construct(isolate, script.id()));
        flags.set_flags_from_function_shared_function_info(shared);
        flags.set_flags_for_function_from_script(script);
        if shared.has_bytecode_array() {
            let bytecode = shared.get_bytecode_array_isolate(isolate);
            if !bytecode.has_source_position_table() {
                flags.set_coverage_enabled(bytecode.coverage_enabled_for_source_positions());
                flags.set_block_coverage_enabled(bytecode.block_coverage_enabled_for_source_positions());
            }
        }
        flags.set_allow_lazy_parsing(true);
        flags.set_is_lazy_compile(true);
        flags.set_is_repl_mode(script.is_repl_mode());
        flags.set_class_initializer_allows_await(shared.class_initializer_allows_await());
        // Do not support re-parsing top-level function of a wrapped script.
        // DCHECK_IMPLIES(flags.is_toplevel(), !script->is_wrapped());
        *flags
    }

    /// Set-up flags for a full compilation of a given script.
    pub unsafe fn for_script_compile(isolate: Ptr<Isolate>, script: Tagged<Script>) -> Self {
        rt::local!(flags = Self::construct(isolate, script.id()));
        flags.set_flags_for_toplevel_compile(
            script.is_user_java_script(),
            script.outer_language_mode(),
            construct_repl_mode(script.is_repl_mode()),
            if script.origin_options().is_module() { ScriptType::Module } else { ScriptType::Classic },
            V8_FLAGS.lazy.to_value(),
        );
        flags.set_outer_language_mode(script.outer_language_mode());
        flags.set_flags_for_function_from_script(script);
        if script.is_wrapped() {
            flags.set_function_syntax_kind(FunctionSyntaxKind::Wrapped);
            flags.set_is_eval(true);
        }
        *flags
    }

    /// Set-up flags for a toplevel compilation.
    pub unsafe fn for_toplevel_compile(
        isolate: Ptr<Isolate>,
        is_user_javascript: bool,
        language_mode: LanguageMode,
        repl_mode: REPLMode,
        type_: ScriptType,
        lazy: bool,
    ) -> Self {
        rt::local!(flags = Self::construct(isolate, isolate.get_next_script_id()));
        flags.set_flags_for_toplevel_compile(is_user_javascript, language_mode, repl_mode, type_, lazy);
        log!(isolate, script_event(ScriptEventType::ReserveId, flags.script_id()));
        *flags
    }

    /// Set-up flags for a parallel toplevel function compilation, based on the
    /// flags of an existing toplevel compilation.
    pub unsafe fn for_toplevel_function(toplevel_flags: Self, literal: Ptr<FunctionLiteral>) -> Self {
        rt::dcheck!(toplevel_flags.is_toplevel());
        rt::dcheck!(!literal.is_toplevel());
        // Replicate the toplevel flags, then setup the function-specific flags.
        let flags = toplevel_flags;
        flags.set_flags_from_function_function_literal(literal);
        flags
    }

    /// Create flags for a test.
    pub unsafe fn for_test(isolate: Ptr<Isolate>) -> Self {
        rt::local!(v = Self::construct(isolate, Script::TEMPORARY_SCRIPT_ID));
        *v
    }

    /// Set function info flags based on those in either FunctionLiteral or
    /// SharedFunctionInfo |function|
    pub unsafe fn set_flags_from_function_function_literal(&self, function: Ptr<FunctionLiteral>) {
        self.set_outer_language_mode(function.language_mode());
        self.set_function_kind(function.kind());
        self.set_function_syntax_kind(function.syntax_kind());
        self.set_requires_instance_members_initializer(function.requires_instance_members_initializer());
        self.set_class_scope_has_private_brand(function.class_scope_has_private_brand());
        self.set_has_static_private_methods_or_accessors(function.has_static_private_methods_or_accessors());
        self.set_private_name_lookup_skips_outer_class(function.private_name_lookup_skips_outer_class());
        self.set_is_toplevel(function.is_toplevel());
        self.set_is_hoisted_in_context(function.is_hoisted_in_context());
    }

    pub unsafe fn set_flags_from_function_shared_function_info(&self, function: Tagged<SharedFunctionInfo>) {
        self.set_outer_language_mode(function.language_mode());
        self.set_function_kind(function.kind());
        self.set_function_syntax_kind(function.syntax_kind());
        self.set_requires_instance_members_initializer(function.requires_instance_members_initializer());
        self.set_class_scope_has_private_brand(function.class_scope_has_private_brand());
        self.set_has_static_private_methods_or_accessors(function.has_static_private_methods_or_accessors());
        self.set_private_name_lookup_skips_outer_class(function.private_name_lookup_skips_outer_class());
        self.set_is_toplevel(function.is_toplevel());
        self.set_is_hoisted_in_context(function.is_hoisted_in_context());
    }

    pub unsafe fn set_flags_for_toplevel_compile(
        &self,
        is_user_javascript: bool,
        language_mode: LanguageMode,
        repl_mode: REPLMode,
        type_: ScriptType,
        lazy: bool,
    ) {
        self.set_is_toplevel(true);
        self.set_allow_lazy_parsing(lazy);
        self.set_allow_lazy_compile(lazy);
        self.set_outer_language_mode(stricter_language_mode(self.outer_language_mode(), language_mode));
        self.set_is_repl_mode(matches!(repl_mode, REPLMode::Yes));
        self.set_is_module(matches!(type_, ScriptType::Module));
        rt::dcheck!(!self.is_eval() || !self.is_module());
        self.set_block_coverage_enabled(self.block_coverage_enabled() && is_user_javascript);
    }

    pub unsafe fn set_flags_for_function_from_script(&self, script: Tagged<Script>) {
        // DCHECK_EQ(script_id(), script->id());
        self.set_is_eval(self.is_toplevel() && script.has_eval_origin());
        self.set_is_module(script.origin_options().is_module());
        rt::dcheck!(!self.is_eval() || !self.is_module());
        self.set_block_coverage_enabled(self.block_coverage_enabled() && script.is_user_java_script());
        if self.is_toplevel() && matches!(script.compilation_kind(), CompilationKind::FunctionConstructor) {
            self.set_parse_restriction(ParseRestriction::ONLY_SINGLE_FUNCTION_LITERAL);
        }
    }
}

impl ReusableUnoptimizedCompileState {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.m().hash_seed = HashSeed::from_isolate(isolate);
        self.m().allocator = isolate.allocator();
        self.m().v8_file_logger = isolate.v8_file_logger();
        self.m().dispatcher = isolate.lazy_compile_dispatcher();
        self.m().ast_string_constants = isolate.ast_string_constants();
        self.ast_raw_string_zone.construct(self.allocator, c"unoptimized-compile-ast-raw-string-zone".p());
        self.single_parse_zone.construct(self.allocator, c"unoptimized-compile-parse-zone".p());
        let p = rt::operator_new(size_of::<AstValueFactory>()).cast::<AstValueFactory>();
        p.construct_with_single_parse_zone(
            self.ast_raw_string_zone(),
            self.single_parse_zone(),
            self.ast_string_constants(),
            self.hash_seed(),
        );
        self.m().ast_value_factory = unique_ptr::<AstValueFactory, default_delete<AstValueFactory>>::with_ptr(p);
    }

    pub unsafe fn construct_from_local_isolate(&self, isolate: Ptr<LocalIsolate>) {
        self.m().hash_seed = HashSeed::from_local_isolate(isolate);
        self.m().allocator = isolate.allocator();
        self.m().v8_file_logger = isolate.main_thread_logger();
        self.m().dispatcher = isolate.lazy_compile_dispatcher();
        self.m().ast_string_constants = isolate.ast_string_constants();
        self.ast_raw_string_zone.construct(self.allocator, c"unoptimized-compile-ast-raw-string-zone".p());
        self.single_parse_zone.construct(self.allocator, c"unoptimized-compile-parse-zone".p());
        let p = rt::operator_new(size_of::<AstValueFactory>()).cast::<AstValueFactory>();
        p.construct_with_single_parse_zone(
            self.ast_raw_string_zone(),
            self.single_parse_zone(),
            self.ast_string_constants(),
            self.hash_seed(),
        );
        self.m().ast_value_factory = unique_ptr::<AstValueFactory, default_delete<AstValueFactory>>::with_ptr(p);
    }

    pub unsafe fn destroy(&self) {
        self.ast_value_factory.destroy::<(), (), (), ()>();
        self.single_parse_zone.destroy();
        self.ast_raw_string_zone.destroy();
    }
}

impl ParseInfo {
    pub unsafe fn construct_with_flags(
        &self,
        flags: UnoptimizedCompileFlags,
        state: Ptr<UnoptimizedCompileState>,
        reusable_state: Ptr<ReusableUnoptimizedCompileState>,
        stack_limit: usize,
        runtime_call_stats: Ptr<RuntimeCallStats>,
    ) {
        self.m().flags = flags;
        self.m().state = state;
        self.m().reusable_state = reusable_state;
        self.m().extension = Ptr::null();
        self.m().script_scope = Ptr::null();
        self.m().stack_limit = stack_limit;
        self.m().parameters_end_pos = NO_SOURCE_POSITION;
        self.m().max_info_id = INVALID_INFO_ID;
        self.m().compile_hint_callback = None;
        self.m().compile_hint_callback_data = Ptr::null();
        self.m().character_stream =
            unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::from_ptrrtcvoid(Ptr::null());
        self.m().consumed_preparse_data =
            unique_ptr::<ConsumedPreparseData, default_delete<ConsumedPreparseData>>::new();
        self.m().parallel_preparser = unique_ptr::<ParallelPreparser, default_delete<ParallelPreparser>>::new();
        self.m().function_name = Ptr::null();
        self.m().runtime_call_stats = runtime_call_stats;
        self.m().source_range_map = Ptr::null();
        self.m().literal = Ptr::null();
        self.m().bits = 0;
        self.set_language_mode_bits(flags.outer_language_mode());
        self.set_is_background_compilation_bits(false);
        self.set_is_streaming_compilation_bits(false);
        self.set_has_module_in_scope_chain_bits(flags.is_module());
        if flags.block_coverage_enabled() {
            self.allocate_source_range_map();
        }
    }

    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        flags: UnoptimizedCompileFlags,
        state: Ptr<UnoptimizedCompileState>,
        reusable_state: Ptr<ReusableUnoptimizedCompileState>,
    ) {
        self.construct_with_flags(
            flags,
            state,
            reusable_state,
            isolate.stack_guard().real_climit(),
            isolate.counters().runtime_call_stats(),
        );
    }

    pub unsafe fn construct_local_isolate(
        &self,
        isolate: Ptr<LocalIsolate>,
        flags: UnoptimizedCompileFlags,
        state: Ptr<UnoptimizedCompileState>,
        reusable_state: Ptr<ReusableUnoptimizedCompileState>,
        stack_limit: usize,
    ) {
        self.construct_with_flags(flags, state, reusable_state, stack_limit, isolate.runtime_call_stats());
    }

    pub unsafe fn destroy(&self) {
        self.reusable_state.notify_single_parse_completed();
        self.parallel_preparser.destroy::<(), (), (), ()>();
        self.consumed_preparse_data.destroy::<(), (), (), ()>();
        self.character_stream.destroy::<(), (), (), ()>();
    }

    pub unsafe fn scope(&self) -> Ptr<DeclarationScope> { self.literal().scope() }

    pub unsafe fn create_script_isolate(
        &self,
        isolate: Ptr<Isolate>,
        source: DirectHandle<String>,
        maybe_wrapped_arguments: MaybeDirectHandle<FixedArray>,
        origin_options: ScriptOriginOptions,
        natives: NativesFlag,
    ) -> Handle_2<Script> {
        // Create a script object describing the script to be compiled.
        // DCHECK(flags().script_id() >= 0 || flags().script_id() == Script::TEMPORARY_SCRIPT_ID);
        let mut event = ScriptEventType::Create;
        if self.is_streaming_compilation() {
            event = if self.is_background_compilation() {
                ScriptEventType::StreamingCompileBackground
            } else {
                ScriptEventType::StreamingCompileForeground
            };
        } else if self.is_background_compilation() {
            event = ScriptEventType::BackgroundCompile;
        }
        let script = isolate.factory().new_script_with_id(
            DirectHandleString::from_direct_handle(source),
            self.flags().script_id(),
            event,
        );
        let raw_script = script.deref();
        match natives {
            NativesFlag::EXTENSION_CODE => {
                raw_script.set_type(script::ScriptType::Extension);
            }
            NativesFlag::INSPECTOR_CODE => {
                raw_script.set_type(script::ScriptType::Inspector);
            }
            NativesFlag::NOT_NATIVES_CODE => {}
        }
        raw_script.set_origin_options(origin_options);
        raw_script.set_is_repl_mode(self.flags().is_repl_mode());
        raw_script.set_outer_language_mode(self.flags().outer_language_mode());
        // DCHECK_EQ(is_wrapped_as_function(), !maybe_wrapped_arguments.is_null());
        if self.is_wrapped_as_function() {
            raw_script.set_compilation_kind(CompilationKind::Wrapped);
            raw_script.set_wrapped_arguments(
                maybe_wrapped_arguments.to_handle_checked().deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else if self.flags().is_eval() {
            raw_script.set_compilation_kind(CompilationKind::DirectEval);
        }
        self.check_flags_for_toplevel_compile_from_script(raw_script);
        script
    }

    pub unsafe fn create_script_local_isolate(
        &self,
        isolate: Ptr<LocalIsolate>,
        source: DirectHandle<String>,
        maybe_wrapped_arguments: MaybeDirectHandle<FixedArray>,
        origin_options: ScriptOriginOptions,
        natives: NativesFlag,
    ) -> Handle_2<Script> {
        // Create a script object describing the script to be compiled.
        // DCHECK(flags().script_id() >= 0 || flags().script_id() == Script::TEMPORARY_SCRIPT_ID);
        let mut event = ScriptEventType::Create;
        if self.is_streaming_compilation() {
            event = if self.is_background_compilation() {
                ScriptEventType::StreamingCompileBackground
            } else {
                ScriptEventType::StreamingCompileForeground
            };
        } else if self.is_background_compilation() {
            event = ScriptEventType::BackgroundCompile;
        }
        let script = isolate.factory().new_script_with_id(
            DirectHandleString::from_direct_handle(source),
            self.flags().script_id(),
            event,
        );
        let raw_script = script.deref();
        match natives {
            NativesFlag::EXTENSION_CODE => {
                raw_script.set_type(script::ScriptType::Extension);
            }
            NativesFlag::INSPECTOR_CODE => {
                raw_script.set_type(script::ScriptType::Inspector);
            }
            NativesFlag::NOT_NATIVES_CODE => {}
        }
        raw_script.set_origin_options(origin_options);
        raw_script.set_is_repl_mode(self.flags().is_repl_mode());
        raw_script.set_outer_language_mode(self.flags().outer_language_mode());
        // DCHECK_EQ(is_wrapped_as_function(), !maybe_wrapped_arguments.is_null());
        if self.is_wrapped_as_function() {
            raw_script.set_compilation_kind(CompilationKind::Wrapped);
            raw_script.set_wrapped_arguments(
                maybe_wrapped_arguments.to_handle_checked().deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else if self.flags().is_eval() {
            raw_script.set_compilation_kind(CompilationKind::DirectEval);
        }
        self.check_flags_for_toplevel_compile_from_script(raw_script);
        script
    }

    pub unsafe fn allocate_source_range_map(&self) {
        rt::dcheck!(self.flags().block_coverage_enabled());
        rt::dcheck!(self.source_range_map().is_null());
        self.set_source_range_map(self.zone().make_source_range_map(self.zone()));
    }

    pub unsafe fn reset_character_stream(&self) { self.character_stream.reset::<(), (), (), ()>(Ptr::null()); }

    pub unsafe fn set_character_stream(
        &self,
        mut character_stream: unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>,
    ) {
        let _character_stream = rt::guard(character_stream.p());
        // DCHECK_NULL(character_stream);
        self.character_stream.swap(character_stream.p());
    }

    pub unsafe fn set_parallel_preparser(
        &self,
        mut parallel_preparser: unique_ptr<ParallelPreparser, default_delete<ParallelPreparser>>,
    ) {
        let _parallel_preparser = rt::guard(parallel_preparser.p());
        // DCHECK_NULL(parallel_preparser);
        self.parallel_preparser.assign_move::<(), (), ()>(parallel_preparser.p());
    }

    pub unsafe fn check_flags_for_toplevel_compile_from_script(&self, script: Tagged<Script>) {
        self.check_flags_for_function_from_script(script);
        rt::dcheck!(self.flags().is_toplevel());
        // DCHECK_EQ(flags().is_repl_mode(), script->is_repl_mode());
        // DCHECK_EQ(flags().function_syntax_kind(), FunctionSyntaxKind::Wrapped);
        script.is_wrapped();
    }

    pub unsafe fn check_flags_for_function_from_script(&self, script: Tagged<Script>) {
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
