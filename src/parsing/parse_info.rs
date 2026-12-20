// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/parsing/parse-info.cc, src/parsing/parse-info.h

use crate::include::v8_extension::Extension;
use crate::include::v8_message::ScriptOriginOptions;
use crate::include::v8_script::{ScriptType, script_type};
use crate::include::v8_source_location::SourceLocation;
use crate::src::ast::ast::FunctionLiteral;
use crate::src::ast::ast_source_ranges::SourceRangeMap;
use crate::src::ast::ast_value_factory::{AstRawString, AstStringConstants, AstValueFactory};
use crate::src::ast::scopes::DeclarationScope;
use crate::src::base::bit_field::{
    BitField_LanguageMode_4_1, BitField_ParseRestriction_5_1, BitField_bool_0_1, BitField_bool_10_1,
    BitField_bool_11_1, BitField_bool_12_1, BitField_bool_13_1, BitField_bool_14_1, BitField_bool_15_1,
    BitField_bool_16_1, BitField_bool_17_1, BitField_bool_18_1, BitField_bool_19_1, BitField_bool_1_1,
    BitField_bool_20_1, BitField_bool_21_1, BitField_bool_22_1, BitField_bool_23_1, BitField_bool_24_1,
    BitField_bool_25_1, BitField_bool_26_1, BitField_bool_2_1, BitField_bool_3_1, BitField_bool_6_1, BitField_bool_7_1,
    BitField_bool_8_1, BitField_bool_9_1,
};
use crate::src::common::globals::{
    EXTENSION_CODE, INSPECTOR_CODE, LanguageMode, NOT_NATIVES_CODE, NativesFlag, ONLY_SINGLE_FUNCTION_LITERAL,
    ParseRestriction, ParsingWhileDebugging, REPLMode, ScriptEventType, construct_repl_mode, kInvalidInfoId,
    kNoSourcePosition, parsing_while_debugging, repl_mode, script_event_type, stricter_language_mode,
};
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::LazyCompileDispatcher;
use crate::src::copies::lib::__memory::unique_ptr::{
    unique_ptr_AstValueFactory, unique_ptr_ConsumedPreparseData, unique_ptr_Utf16CharacterStream,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::execution::stack_guard::StackGuard;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{DirectHandle_String_, DirectHandle_Union_String__Undefined, Handle_Script};
use crate::src::handles::maybe_handles::MaybeDirectHandle_FixedArray;
use crate::src::heap::factory_base::{FactoryBase_Factory, FactoryBase_LocalFactory};
use crate::src::logging::counters::Counters;
use crate::src::logging::log::V8FileLogger;
use crate::src::logging::runtime_call_stats::RuntimeCallStats;
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::Cast_Script_HeapObject_Tagged;
use crate::src::objects::function_kind::{FunctionKind, function_kind};
use crate::src::objects::function_syntax_kind::{FunctionSyntaxKind, function_syntax_kind};
use crate::src::objects::objects::UPDATE_WRITE_BARRIER;
use crate::src::objects::script::{Script, script_compilation_kind};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::{Tagged_Script, Tagged_SharedFunctionInfo};
use crate::src::parsing::pending_compilation_error_handler::PendingCompilationErrorHandler;
use crate::src::parsing::preparse_data::ConsumedPreparseData;
use crate::src::parsing::scanner::Utf16CharacterStream;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;

impl UnoptimizedCompileFlags {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, script_id: i32) {
        (*this).flags_ = 0;
        (*this).script_id_ = script_id;
        (*this).function_kind_ = function_kind::kNormalFunction;
        (*this).function_syntax_kind_ = function_syntax_kind::kDeclaration;
        (*this).parsing_while_debugging_ = parsing_while_debugging::kNo;
        Self::set_coverage_enabled(this, Isolate::requires_bytecode_for_code_coverage(isolate));
        Self::set_block_coverage_enabled(this, Isolate::is_block_code_coverage(isolate));
        Self::set_allow_natives_syntax(this, (*v8_flags.p()).allow_natives_syntax.to_bool());
        Self::set_allow_lazy_compile(this, true);
        Self::set_collect_source_positions(
            this,
            !(*v8_flags.p()).enable_lazy_source_positions.to_bool()
                || Isolate::NeedsDetailedOptimizedCodeLineInfo(isolate),
        );
        Self::set_post_parallel_compile_tasks_for_eager_toplevel(
            this,
            (*v8_flags.p()).parallel_compile_tasks_for_eager_toplevel.to_bool(),
        );
        Self::set_post_parallel_compile_tasks_for_lazy(this, (*v8_flags.p()).parallel_compile_tasks_for_lazy.to_bool());
        Self::set_allow_heap_allocation(this, true);
    }

    // static
    pub unsafe fn ForFunctionCompile(isolate: *mut Isolate, shared: Tagged_SharedFunctionInfo) -> Self {
        let script = Cast_Script_HeapObject_Tagged(
            SharedFunctionInfo::script(shared.op_arrow()),
            SourceLocation::CurrentIfDebug(),
        );
        let mut flags = rt::room!(Self);
        Self::ctor(&raw mut flags, isolate, Script::id(script.op_arrow()));
        Self::SetFlagsFromFunction_Tagged_SharedFunctionInfo(&raw mut flags, shared);
        Self::SetFlagsForFunctionFromScript(&raw mut flags, script);
        if SharedFunctionInfo::HasBytecodeArray(shared.op_arrow()) {
            let bytecode = SharedFunctionInfo::GetBytecodeArray_Isolate(shared.op_arrow(), isolate);
            if !BytecodeArray::HasSourcePositionTable(bytecode.op_arrow()) {
                Self::set_coverage_enabled(
                    &raw mut flags,
                    BytecodeArray::coverage_enabled_for_source_positions(bytecode.op_arrow()),
                );
                Self::set_block_coverage_enabled(
                    &raw mut flags,
                    BytecodeArray::block_coverage_enabled_for_source_positions(bytecode.op_arrow()),
                );
            }
        }
        Self::set_allow_lazy_parsing(&raw mut flags, true);
        Self::set_is_lazy_compile(&raw mut flags, true);
        Self::set_is_repl_mode(&raw mut flags, Script::is_repl_mode(script.op_arrow()));
        Self::set_class_initializer_allows_await(
            &raw mut flags,
            SharedFunctionInfo::class_initializer_allows_await(shared.op_arrow()),
        );
        flags
    }

    // static
    pub unsafe fn ForScriptCompile(isolate: *mut Isolate, script: Tagged_Script) -> Self {
        let mut flags = rt::room!(Self);
        Self::ctor(&raw mut flags, isolate, Script::id(script.op_arrow()));
        Self::SetFlagsForToplevelCompile(
            &raw mut flags,
            Script::IsUserJavaScript(script.op_arrow()),
            Script::outer_language_mode(script.op_arrow()),
            construct_repl_mode(Script::is_repl_mode(script.op_arrow())),
            if Script::origin_options(script.op_arrow()).IsModule() {
                script_type::kModule
            } else {
                script_type::kClassic
            },
            (*v8_flags.p()).lazy.to_bool(),
        );
        Self::set_outer_language_mode(&raw mut flags, Script::outer_language_mode(script.op_arrow()));
        Self::SetFlagsForFunctionFromScript(&raw mut flags, script);
        if Script::is_wrapped(script.op_arrow()) {
            Self::set_function_syntax_kind(&raw mut flags, function_syntax_kind::kWrapped);
            Self::set_is_eval(&raw mut flags, true);
        }
        flags
    }

    // static
    pub unsafe fn ForToplevelCompile(
        isolate: *mut Isolate,
        is_user_javascript: bool,
        language_mode: LanguageMode,
        repl_mode: REPLMode,
        type_: ScriptType,
        lazy: bool,
    ) -> Self {
        let mut flags = rt::room!(Self);
        Self::ctor(&raw mut flags, isolate, Isolate::GetNextScriptId(isolate));
        Self::SetFlagsForToplevelCompile(&raw mut flags, is_user_javascript, language_mode, repl_mode, type_, lazy);
        if (*v8_flags.p()).log.to_bool() {
            V8FileLogger::ScriptEvent(
                Isolate::v8_file_logger(isolate),
                script_event_type::kReserveId,
                flags.script_id(),
            );
        }
        flags
    }

    // static
    pub unsafe fn ForToplevelFunction(toplevel_flags: Self, literal: *const FunctionLiteral) -> Self {
        // Replicate the toplevel flags, then setup the function-specific flags.
        let mut flags = toplevel_flags;
        Self::SetFlagsFromFunction_const_FunctionLiteral_ptr(&raw mut flags, literal);
        flags
    }

    // static
    pub unsafe fn ForTest(isolate: *mut Isolate) -> Self {
        let mut v_1 = rt::room!(Self);
        Self::ctor(&raw mut v_1, isolate, Script::kTemporaryScriptId);
        v_1
    }

    pub unsafe fn SetFlagsFromFunction_const_FunctionLiteral_ptr(this: *mut Self, function: *const FunctionLiteral) {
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

    pub unsafe fn SetFlagsFromFunction_Tagged_SharedFunctionInfo(this: *mut Self, function: Tagged_SharedFunctionInfo) {
        Self::set_outer_language_mode(this, SharedFunctionInfo::language_mode(function.op_arrow()));
        Self::set_function_kind(this, SharedFunctionInfo::kind(function.op_arrow()));
        Self::set_function_syntax_kind(this, SharedFunctionInfo::syntax_kind(function.op_arrow()));
        Self::set_requires_instance_members_initializer(
            this,
            SharedFunctionInfo::requires_instance_members_initializer(function.op_arrow()),
        );
        Self::set_class_scope_has_private_brand(
            this,
            SharedFunctionInfo::class_scope_has_private_brand(function.op_arrow()),
        );
        Self::set_has_static_private_methods_or_accessors(
            this,
            SharedFunctionInfo::has_static_private_methods_or_accessors(function.op_arrow()),
        );
        Self::set_private_name_lookup_skips_outer_class(
            this,
            SharedFunctionInfo::private_name_lookup_skips_outer_class(function.op_arrow()),
        );
        Self::set_is_toplevel(this, SharedFunctionInfo::is_toplevel(function.op_arrow()));
        Self::set_is_hoisted_in_context(this, SharedFunctionInfo::is_hoisted_in_context(function.op_arrow()));
    }

    pub unsafe fn SetFlagsForToplevelCompile(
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
        Self::set_is_repl_mode(this, repl_mode == repl_mode::kYes);
        Self::set_is_module(this, type_ == script_type::kModule);
        Self::set_block_coverage_enabled(this, (*this).block_coverage_enabled() && is_user_javascript);
    }

    pub unsafe fn SetFlagsForFunctionFromScript(this: *mut Self, script: Tagged_Script) {
        Self::set_is_eval(this, (*this).is_toplevel() && Script::has_eval_origin(script.op_arrow()));
        Self::set_is_module(this, Script::origin_options(script.op_arrow()).IsModule());
        Self::set_block_coverage_enabled(
            this,
            (*this).block_coverage_enabled() && Script::IsUserJavaScript(script.op_arrow()),
        );
        if (*this).is_toplevel()
            && Script::compilation_kind(script.op_arrow()) == script_compilation_kind::kFunctionConstructor
        {
            Self::set_parse_restriction(this, ONLY_SINGLE_FUNCTION_LITERAL);
        }
    }
}

impl ReusableUnoptimizedCompileState {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        (*this).hash_seed_ = HashSeed::new_Isolate_ptr(isolate);
        (*this).allocator_ = Isolate::allocator(isolate);
        (*this).v8_file_logger_ = Isolate::v8_file_logger(isolate);
        (*this).dispatcher_ = Isolate::lazy_compile_dispatcher(isolate);
        (*this).ast_string_constants_ = Isolate::ast_string_constants(isolate);
        Zone::ctor(
            &raw mut (*this).ast_raw_string_zone_,
            (*this).allocator_,
            c"unoptimized-compile-ast-raw-string-zone".as_ptr(),
        );
        Zone::ctor(&raw mut (*this).single_parse_zone_, (*this).allocator_, c"unoptimized-compile-parse-zone".as_ptr());
        let p_1 = rt::operator_new(size_of::<AstValueFactory>()) as *mut AstValueFactory;
        AstValueFactory::ctor_Zone_ptr(
            p_1,
            Self::ast_raw_string_zone(this),
            Self::single_parse_zone(this),
            Self::ast_string_constants(this),
            Self::hash_seed(this),
        );
        (*this).ast_value_factory_ = unique_ptr_AstValueFactory::new_default_delete_AstValueFactory_0(p_1);
    }

    pub unsafe fn ctor_LocalIsolate_ptr(this: *mut Self, isolate: *mut LocalIsolate) {
        (*this).hash_seed_ = HashSeed::new_LocalIsolate_ptr(isolate);
        (*this).allocator_ = LocalIsolate::allocator(isolate);
        (*this).v8_file_logger_ = LocalIsolate::main_thread_logger(isolate);
        (*this).dispatcher_ = LocalIsolate::lazy_compile_dispatcher(isolate);
        (*this).ast_string_constants_ = LocalIsolate::ast_string_constants(isolate);
        Zone::ctor(
            &raw mut (*this).ast_raw_string_zone_,
            (*this).allocator_,
            c"unoptimized-compile-ast-raw-string-zone".as_ptr(),
        );
        Zone::ctor(&raw mut (*this).single_parse_zone_, (*this).allocator_, c"unoptimized-compile-parse-zone".as_ptr());
        let p_1 = rt::operator_new(size_of::<AstValueFactory>()) as *mut AstValueFactory;
        AstValueFactory::ctor_Zone_ptr(
            p_1,
            Self::ast_raw_string_zone(this),
            Self::single_parse_zone(this),
            Self::ast_string_constants(this),
            Self::hash_seed(this),
        );
        (*this).ast_value_factory_ = unique_ptr_AstValueFactory::new_default_delete_AstValueFactory_0(p_1);
    }

    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_AstValueFactory::dtor(&raw mut (*this).ast_value_factory_);
        Zone::dtor(&raw mut (*this).single_parse_zone_);
        Zone::dtor(&raw mut (*this).ast_raw_string_zone_);
    }
}

impl ParseInfo {
    pub unsafe fn ctor_UnoptimizedCompileFlags(
        this: *mut Self,
        flags: UnoptimizedCompileFlags,
        state: *mut UnoptimizedCompileState,
        reusable_state: *mut ReusableUnoptimizedCompileState,
        stack_limit: usize,
        runtime_call_stats: *mut RuntimeCallStats,
    ) {
        (*this).flags_ = flags;
        (*this).state_ = state;
        (*this).reusable_state_ = reusable_state;
        (*this).extension_ = std::ptr::null_mut::<Extension>();
        (*this).script_scope_ = std::ptr::null_mut::<DeclarationScope>();
        (*this).stack_limit_ = stack_limit;
        (*this).parameters_end_pos_ = kNoSourcePosition;
        (*this).max_info_id_ = kInvalidInfoId;
        (*this).compile_hint_callback_ = None;
        (*this).compile_hint_callback_data_ = std::ptr::null_mut::<rt::c_void>();
        (*this).character_stream_ = unique_ptr_Utf16CharacterStream::new_4b4f(std::ptr::null_mut::<rt::c_void>());
        (*this).consumed_preparse_data_ = unique_ptr_ConsumedPreparseData::new_55eb();
        (*this).function_name_ = std::ptr::null::<AstRawString>();
        (*this).runtime_call_stats_ = runtime_call_stats;
        (*this).source_range_map_ = std::ptr::null_mut::<SourceRangeMap>();
        (*this).literal_ = std::ptr::null_mut::<FunctionLiteral>();
        (*this).bits = 0;
        (*this).set_language_mode_(flags.outer_language_mode());
        (*this).set_is_background_compilation_(false);
        (*this).set_is_streaming_compilation_(false);
        (*this).set_has_module_in_scope_chain_(flags.is_module());
        if flags.block_coverage_enabled() {
            Self::AllocateSourceRangeMap(this);
        }
    }

    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        flags: UnoptimizedCompileFlags,
        state: *mut UnoptimizedCompileState,
        reusable_state: *mut ReusableUnoptimizedCompileState,
    ) {
        Self::ctor_UnoptimizedCompileFlags(
            this,
            flags,
            state,
            reusable_state,
            StackGuard::real_climit(Isolate::stack_guard(isolate)),
            Counters::runtime_call_stats(Isolate::counters(isolate)),
        );
    }

    pub unsafe fn ctor_LocalIsolate_ptr(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        flags: UnoptimizedCompileFlags,
        state: *mut UnoptimizedCompileState,
        reusable_state: *mut ReusableUnoptimizedCompileState,
        stack_limit: usize,
    ) {
        Self::ctor_UnoptimizedCompileFlags(
            this,
            flags,
            state,
            reusable_state,
            stack_limit,
            LocalIsolate::runtime_call_stats(isolate),
        );
    }

    pub unsafe fn dtor(this: *mut Self) {
        ReusableUnoptimizedCompileState::NotifySingleParseCompleted((*this).reusable_state_);
        unique_ptr_ConsumedPreparseData::dtor(&raw mut (*this).consumed_preparse_data_);
        unique_ptr_Utf16CharacterStream::dtor(&raw mut (*this).character_stream_);
    }

    pub unsafe fn scope(this: *const Self) -> *mut DeclarationScope { FunctionLiteral::scope(Self::literal(this)) }

    pub unsafe fn CreateScript_Isolate(
        this: *mut Self,
        isolate: *mut Isolate,
        source: DirectHandle_String_,
        maybe_wrapped_arguments: MaybeDirectHandle_FixedArray,
        origin_options: ScriptOriginOptions,
        natives: NativesFlag,
    ) -> Handle_Script {
        let mut event: ScriptEventType = script_event_type::kCreate;
        if Self::is_streaming_compilation(this) {
            event = if Self::is_background_compilation(this) {
                script_event_type::kStreamingCompileBackground
            } else {
                script_event_type::kStreamingCompileForeground
            };
        } else if Self::is_background_compilation(this) {
            event = script_event_type::kBackgroundCompile;
        }
        let script = FactoryBase_Factory::NewScriptWithId(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            DirectHandle_Union_String__Undefined::new_String__DirectHandle_String_(source),
            (*Self::flags(this)).script_id(),
            event,
        );
        let raw_script: Tagged_Script = script.op_deref();
        match natives {
            EXTENSION_CODE => {
                Script::set_type(raw_script.op_arrow(), crate::src::objects::script::script_type::kExtension);
            }
            INSPECTOR_CODE => {
                Script::set_type(raw_script.op_arrow(), crate::src::objects::script::script_type::kInspector);
            }
            NOT_NATIVES_CODE => {}
            _ => {}
        }
        Script::set_origin_options(raw_script.op_arrow(), origin_options);
        Script::set_is_repl_mode(raw_script.op_arrow(), (*Self::flags(this)).is_repl_mode());
        Script::set_outer_language_mode(raw_script.op_arrow(), (*Self::flags(this)).outer_language_mode());
        if Self::is_wrapped_as_function(this) {
            Script::set_compilation_kind(raw_script.op_arrow(), script_compilation_kind::kWrapped);
            Script::set_wrapped_arguments(
                raw_script.op_arrow(),
                maybe_wrapped_arguments.ToHandleChecked().op_deref(),
                UPDATE_WRITE_BARRIER,
            );
        } else if (*Self::flags(this)).is_eval() {
            Script::set_compilation_kind(raw_script.op_arrow(), script_compilation_kind::kDirectEval);
        }
        Self::CheckFlagsForToplevelCompileFromScript(this, raw_script);
        script
    }

    pub unsafe fn CreateScript_LocalIsolate(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        source: DirectHandle_String_,
        maybe_wrapped_arguments: MaybeDirectHandle_FixedArray,
        origin_options: ScriptOriginOptions,
        natives: NativesFlag,
    ) -> Handle_Script {
        let mut event: ScriptEventType = script_event_type::kCreate;
        if Self::is_streaming_compilation(this) {
            event = if Self::is_background_compilation(this) {
                script_event_type::kStreamingCompileBackground
            } else {
                script_event_type::kStreamingCompileForeground
            };
        } else if Self::is_background_compilation(this) {
            event = script_event_type::kBackgroundCompile;
        }
        let script = FactoryBase_LocalFactory::NewScriptWithId(
            LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
            DirectHandle_Union_String__Undefined::new_String__DirectHandle_String_(source),
            (*Self::flags(this)).script_id(),
            event,
        );
        let raw_script: Tagged_Script = script.op_deref();
        match natives {
            EXTENSION_CODE => {
                Script::set_type(raw_script.op_arrow(), crate::src::objects::script::script_type::kExtension);
            }
            INSPECTOR_CODE => {
                Script::set_type(raw_script.op_arrow(), crate::src::objects::script::script_type::kInspector);
            }
            NOT_NATIVES_CODE => {}
            _ => {}
        }
        Script::set_origin_options(raw_script.op_arrow(), origin_options);
        Script::set_is_repl_mode(raw_script.op_arrow(), (*Self::flags(this)).is_repl_mode());
        Script::set_outer_language_mode(raw_script.op_arrow(), (*Self::flags(this)).outer_language_mode());
        if Self::is_wrapped_as_function(this) {
            Script::set_compilation_kind(raw_script.op_arrow(), script_compilation_kind::kWrapped);
            Script::set_wrapped_arguments(
                raw_script.op_arrow(),
                maybe_wrapped_arguments.ToHandleChecked().op_deref(),
                UPDATE_WRITE_BARRIER,
            );
        } else if (*Self::flags(this)).is_eval() {
            Script::set_compilation_kind(raw_script.op_arrow(), script_compilation_kind::kDirectEval);
        }
        Self::CheckFlagsForToplevelCompileFromScript(this, raw_script);
        script
    }

    pub unsafe fn AllocateSourceRangeMap(this: *mut Self) {
        Self::set_source_range_map(this, Zone::New_SourceRangeMap_Zone_ptr(Self::zone(this), &mut Self::zone(this)));
    }

    pub unsafe fn ResetCharacterStream(this: *mut Self) {
        unique_ptr_Utf16CharacterStream::reset(
            &raw mut (*this).character_stream_,
            std::ptr::null_mut::<Utf16CharacterStream>(),
        );
    }

    pub unsafe fn set_character_stream(this: *mut Self, mut character_stream: unique_ptr_Utf16CharacterStream) {
        let _character_stream = rt::guard(&raw mut character_stream);
        unique_ptr_Utf16CharacterStream::swap(&raw mut (*this).character_stream_, &raw mut character_stream);
    }

    pub unsafe fn CheckFlagsForToplevelCompileFromScript(this: *mut Self, script: Tagged_Script) {
        Self::CheckFlagsForFunctionFromScript(this, script);
        if Script::is_wrapped(script.op_arrow()) {}
    }

    pub unsafe fn CheckFlagsForFunctionFromScript(this: *mut Self, script: Tagged_Script) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnoptimizedCompileFlags {
    pub flags_: u32,
    pub script_id_: i32,
    pub function_kind_: FunctionKind,
    pub function_syntax_kind_: FunctionSyntaxKind,
    pub parsing_while_debugging_: ParsingWhileDebugging,
}

impl UnoptimizedCompileFlags {
    #[inline]
    pub unsafe fn allow_heap_allocation(self) -> bool { BitField_bool_26_1::decode(self.flags_) }

    #[inline]
    pub unsafe fn allow_lazy_compile(self) -> bool { BitField_bool_16_1::decode(self.flags_) }

    #[inline]
    pub unsafe fn allow_lazy_parsing(self) -> bool { BitField_bool_7_1::decode(self.flags_) }

    #[inline]
    pub unsafe fn allow_natives_syntax(self) -> bool { BitField_bool_15_1::decode(self.flags_) }

    #[inline]
    pub unsafe fn block_coverage_enabled(self) -> bool { BitField_bool_10_1::decode(self.flags_) }

    #[inline]
    pub unsafe fn class_initializer_allows_await(self) -> bool { BitField_bool_25_1::decode(self.flags_) }

    #[inline]
    pub unsafe fn class_scope_has_private_brand(self) -> bool { BitField_bool_11_1::decode(self.flags_) }

    #[inline]
    pub unsafe fn collect_source_positions(self) -> bool { BitField_bool_19_1::decode(self.flags_) }

    #[inline]
    pub unsafe fn compile_hints_magic_enabled(self) -> bool { BitField_bool_22_1::decode(self.flags_) }

    #[inline]
    pub unsafe fn compile_hints_per_function_magic_enabled(self) -> bool { BitField_bool_23_1::decode(self.flags_) }

    #[inline]
    pub unsafe fn coverage_enabled(self) -> bool { BitField_bool_9_1::decode(self.flags_) }

    #[inline]
    pub unsafe fn has_static_private_methods_or_accessors(self) -> bool { BitField_bool_14_1::decode(self.flags_) }

    #[inline]
    pub unsafe fn is_eager(self) -> bool { BitField_bool_1_1::decode(self.flags_) }

    #[inline]
    pub unsafe fn is_eval(self) -> bool { BitField_bool_2_1::decode(self.flags_) }

    #[inline]
    pub unsafe fn is_hoisted_in_context(self) -> bool { BitField_bool_24_1::decode(self.flags_) }

    #[inline]
    pub unsafe fn is_lazy_compile(self) -> bool { BitField_bool_8_1::decode(self.flags_) }

    #[inline]
    pub unsafe fn is_module(self) -> bool { BitField_bool_6_1::decode(self.flags_) }

    #[inline]
    pub unsafe fn is_reparse(self) -> bool { BitField_bool_3_1::decode(self.flags_) }

    #[inline]
    pub unsafe fn is_repl_mode(self) -> bool { BitField_bool_20_1::decode(self.flags_) }

    #[inline]
    pub unsafe fn is_toplevel(self) -> bool { BitField_bool_0_1::decode(self.flags_) }

    #[inline]
    pub unsafe fn outer_language_mode(self) -> LanguageMode { BitField_LanguageMode_4_1::decode(self.flags_) }

    #[inline]
    pub unsafe fn parse_restriction(self) -> ParseRestriction { BitField_ParseRestriction_5_1::decode(self.flags_) }

    #[inline]
    pub unsafe fn post_parallel_compile_tasks_for_eager_toplevel(self) -> bool {
        BitField_bool_17_1::decode(self.flags_)
    }

    #[inline]
    pub unsafe fn post_parallel_compile_tasks_for_lazy(self) -> bool { BitField_bool_18_1::decode(self.flags_) }

    #[inline]
    pub unsafe fn private_name_lookup_skips_outer_class(self) -> bool { BitField_bool_12_1::decode(self.flags_) }

    #[inline]
    pub unsafe fn produce_compile_hints(self) -> bool { BitField_bool_21_1::decode(self.flags_) }

    #[inline]
    pub unsafe fn requires_instance_members_initializer(self) -> bool { BitField_bool_13_1::decode(self.flags_) }

    #[inline]
    pub unsafe fn set_allow_heap_allocation(this: *mut Self, value: bool) -> *mut Self {
        (*this).flags_ = BitField_bool_26_1::update((*this).flags_, value);
        this
    }

    #[inline]
    pub unsafe fn set_allow_lazy_compile(this: *mut Self, value: bool) -> *mut Self {
        (*this).flags_ = BitField_bool_16_1::update((*this).flags_, value);
        this
    }

    #[inline]
    pub unsafe fn set_allow_lazy_parsing(this: *mut Self, value: bool) -> *mut Self {
        (*this).flags_ = BitField_bool_7_1::update((*this).flags_, value);
        this
    }

    #[inline]
    pub unsafe fn set_allow_natives_syntax(this: *mut Self, value: bool) -> *mut Self {
        (*this).flags_ = BitField_bool_15_1::update((*this).flags_, value);
        this
    }

    #[inline]
    pub unsafe fn set_block_coverage_enabled(this: *mut Self, value: bool) -> *mut Self {
        (*this).flags_ = BitField_bool_10_1::update((*this).flags_, value);
        this
    }

    #[inline]
    pub unsafe fn set_class_initializer_allows_await(this: *mut Self, value: bool) -> *mut Self {
        (*this).flags_ = BitField_bool_25_1::update((*this).flags_, value);
        this
    }

    #[inline]
    pub unsafe fn set_class_scope_has_private_brand(this: *mut Self, value: bool) -> *mut Self {
        (*this).flags_ = BitField_bool_11_1::update((*this).flags_, value);
        this
    }

    #[inline]
    pub unsafe fn set_collect_source_positions(this: *mut Self, value: bool) -> *mut Self {
        (*this).flags_ = BitField_bool_19_1::update((*this).flags_, value);
        this
    }

    #[inline]
    pub unsafe fn set_compile_hints_magic_enabled(this: *mut Self, value: bool) -> *mut Self {
        (*this).flags_ = BitField_bool_22_1::update((*this).flags_, value);
        this
    }

    #[inline]
    pub unsafe fn set_compile_hints_per_function_magic_enabled(this: *mut Self, value: bool) -> *mut Self {
        (*this).flags_ = BitField_bool_23_1::update((*this).flags_, value);
        this
    }

    #[inline]
    pub unsafe fn set_coverage_enabled(this: *mut Self, value: bool) -> *mut Self {
        (*this).flags_ = BitField_bool_9_1::update((*this).flags_, value);
        this
    }

    #[inline]
    pub unsafe fn set_has_static_private_methods_or_accessors(this: *mut Self, value: bool) -> *mut Self {
        (*this).flags_ = BitField_bool_14_1::update((*this).flags_, value);
        this
    }

    #[inline]
    pub unsafe fn set_is_eager(this: *mut Self, value: bool) -> *mut Self {
        (*this).flags_ = BitField_bool_1_1::update((*this).flags_, value);
        this
    }

    #[inline]
    pub unsafe fn set_is_eval(this: *mut Self, value: bool) -> *mut Self {
        (*this).flags_ = BitField_bool_2_1::update((*this).flags_, value);
        this
    }

    #[inline]
    pub unsafe fn set_is_hoisted_in_context(this: *mut Self, value: bool) -> *mut Self {
        (*this).flags_ = BitField_bool_24_1::update((*this).flags_, value);
        this
    }

    #[inline]
    pub unsafe fn set_is_lazy_compile(this: *mut Self, value: bool) -> *mut Self {
        (*this).flags_ = BitField_bool_8_1::update((*this).flags_, value);
        this
    }

    #[inline]
    pub unsafe fn set_is_module(this: *mut Self, value: bool) -> *mut Self {
        (*this).flags_ = BitField_bool_6_1::update((*this).flags_, value);
        this
    }

    #[inline]
    pub unsafe fn set_is_reparse(this: *mut Self, value: bool) -> *mut Self {
        (*this).flags_ = BitField_bool_3_1::update((*this).flags_, value);
        this
    }

    #[inline]
    pub unsafe fn set_is_repl_mode(this: *mut Self, value: bool) -> *mut Self {
        (*this).flags_ = BitField_bool_20_1::update((*this).flags_, value);
        this
    }

    #[inline]
    pub unsafe fn set_is_toplevel(this: *mut Self, value: bool) -> *mut Self {
        (*this).flags_ = BitField_bool_0_1::update((*this).flags_, value);
        this
    }

    #[inline]
    pub unsafe fn set_outer_language_mode(this: *mut Self, value: LanguageMode) -> *mut Self {
        (*this).flags_ = BitField_LanguageMode_4_1::update((*this).flags_, value);
        this
    }

    #[inline]
    pub unsafe fn set_parse_restriction(this: *mut Self, value: ParseRestriction) -> *mut Self {
        (*this).flags_ = BitField_ParseRestriction_5_1::update((*this).flags_, value);
        this
    }

    #[inline]
    pub unsafe fn set_post_parallel_compile_tasks_for_eager_toplevel(this: *mut Self, value: bool) -> *mut Self {
        (*this).flags_ = BitField_bool_17_1::update((*this).flags_, value);
        this
    }

    #[inline]
    pub unsafe fn set_post_parallel_compile_tasks_for_lazy(this: *mut Self, value: bool) -> *mut Self {
        (*this).flags_ = BitField_bool_18_1::update((*this).flags_, value);
        this
    }

    #[inline]
    pub unsafe fn set_private_name_lookup_skips_outer_class(this: *mut Self, value: bool) -> *mut Self {
        (*this).flags_ = BitField_bool_12_1::update((*this).flags_, value);
        this
    }

    #[inline]
    pub unsafe fn set_produce_compile_hints(this: *mut Self, value: bool) -> *mut Self {
        (*this).flags_ = BitField_bool_21_1::update((*this).flags_, value);
        this
    }

    #[inline]
    pub unsafe fn set_requires_instance_members_initializer(this: *mut Self, value: bool) -> *mut Self {
        (*this).flags_ = BitField_bool_13_1::update((*this).flags_, value);
        this
    }

    #[inline]
    pub unsafe fn script_id(self) -> i32 { self.script_id_ }

    #[inline]
    pub unsafe fn set_script_id(this: *mut Self, value: i32) -> *mut Self {
        (*this).script_id_ = value;
        this
    }

    #[inline]
    pub unsafe fn function_kind(self) -> FunctionKind { self.function_kind_ }

    #[inline]
    pub unsafe fn set_function_kind(this: *mut Self, value: FunctionKind) -> *mut Self {
        (*this).function_kind_ = value;
        this
    }

    #[inline]
    pub unsafe fn function_syntax_kind(self) -> FunctionSyntaxKind { self.function_syntax_kind_ }

    #[inline]
    pub unsafe fn set_function_syntax_kind(this: *mut Self, value: FunctionSyntaxKind) -> *mut Self {
        (*this).function_syntax_kind_ = value;
        this
    }

    #[inline]
    pub unsafe fn parsing_while_debugging(self) -> ParsingWhileDebugging { self.parsing_while_debugging_ }

    #[inline]
    pub unsafe fn set_parsing_while_debugging(this: *mut Self, value: ParsingWhileDebugging) -> *mut Self {
        (*this).parsing_while_debugging_ = value;
        this
    }
}

// The mutable state for a parse + unoptimized compile operation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnoptimizedCompileState {
    pub pending_error_handler_: PendingCompilationErrorHandler,
}

impl rt::Destroy for UnoptimizedCompileState {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnoptimizedCompileState) { UnoptimizedCompileState::dtor(this) }
}

impl UnoptimizedCompileState {
    #[inline]
    pub unsafe fn new() -> Self { Self { pending_error_handler_: PendingCompilationErrorHandler::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        PendingCompilationErrorHandler::dtor(&raw mut (*this).pending_error_handler_);
    }

    #[inline]
    pub unsafe fn pending_error_handler_const(this: *const Self) -> *const PendingCompilationErrorHandler {
        &raw const (*this).pending_error_handler_
    }

    #[inline]
    pub unsafe fn pending_error_handler(this: *mut Self) -> *mut PendingCompilationErrorHandler {
        &raw mut (*this).pending_error_handler_
    }
}

// A container for ParseInfo fields that are reusable across multiple parses and
// unoptimized compiles.
//
// Note that this is different from UnoptimizedCompileState, which has mutable
// state for a single compilation that is not reusable across multiple
// compilations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReusableUnoptimizedCompileState {
    pub hash_seed_: HashSeed,
    pub allocator_: *mut AccountingAllocator,
    pub v8_file_logger_: *mut V8FileLogger,
    pub dispatcher_: *mut LazyCompileDispatcher,
    pub ast_string_constants_: *const AstStringConstants,
    pub ast_raw_string_zone_: Zone,
    pub single_parse_zone_: Zone,
    pub ast_value_factory_: unique_ptr_AstValueFactory,
}

impl rt::Destroy for ReusableUnoptimizedCompileState {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReusableUnoptimizedCompileState) { ReusableUnoptimizedCompileState::dtor(this) }
}

impl ReusableUnoptimizedCompileState {
    // The AstRawString Zone stores the AstRawStrings in the AstValueFactory that
    // can be reused across parses, and thereforce should stay alive between
    // parses that reuse this reusable state and its AstValueFactory.
    #[inline]
    pub unsafe fn ast_raw_string_zone(this: *mut Self) -> *mut Zone { &raw mut (*this).ast_raw_string_zone_ }

    // The single parse Zone stores the data of a single parse, and can be cleared
    // when that parse completes.
    //
    // This is in "reusable" state despite being wiped per-parse, because it
    // allows us to reuse the Zone itself, and e.g. keep the same single parse
    // Zone pointer in the AstValueFactory.
    #[inline]
    pub unsafe fn single_parse_zone(this: *mut Self) -> *mut Zone { &raw mut (*this).single_parse_zone_ }

    #[inline]
    pub unsafe fn NotifySingleParseCompleted(this: *mut Self) { Zone::Reset(&raw mut (*this).single_parse_zone_); }

    #[inline]
    pub unsafe fn ast_value_factory(this: *const Self) -> *mut AstValueFactory { (*this).ast_value_factory_.get() }

    #[inline]
    pub unsafe fn hash_seed(this: *const Self) -> HashSeed { (*this).hash_seed_ }

    #[inline]
    pub unsafe fn allocator(this: *const Self) -> *mut AccountingAllocator { (*this).allocator_ }

    #[inline]
    pub unsafe fn ast_string_constants(this: *const Self) -> *const AstStringConstants { (*this).ast_string_constants_ }

    // TODO(cbruni): Switch this back to the main logger.
    #[inline]
    pub unsafe fn v8_file_logger(this: *const Self) -> *mut V8FileLogger { (*this).v8_file_logger_ }

    #[inline]
    pub unsafe fn dispatcher(this: *const Self) -> *mut LazyCompileDispatcher { (*this).dispatcher_ }
}

// A container for the inputs, configuration options, and outputs of parsing.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseInfo {
    // ------------- Inputs to parsing and scope analysis -----------------------
    pub flags_: UnoptimizedCompileFlags,
    pub state_: *mut UnoptimizedCompileState,
    pub reusable_state_: *mut ReusableUnoptimizedCompileState,
    pub extension_: *mut Extension,
    pub script_scope_: *mut DeclarationScope,
    pub stack_limit_: usize,
    pub parameters_end_pos_: i32,
    pub max_info_id_: i32,
    pub compile_hint_callback_: Option<unsafe fn(i32, *mut rt::c_void) -> bool>,
    pub compile_hint_callback_data_: *mut rt::c_void,
    // ----------- Inputs+Outputs of parsing and scope analysis -----------------
    pub character_stream_: unique_ptr_Utf16CharacterStream,
    pub consumed_preparse_data_: unique_ptr_ConsumedPreparseData,
    pub function_name_: *const AstRawString,
    pub runtime_call_stats_: *mut RuntimeCallStats,
    pub source_range_map_: *mut SourceRangeMap,
    // ----------- Output of parsing and scope analysis ------------------------
    pub literal_: *mut FunctionLiteral,
    pub bits: u8,
}

impl ParseInfo {
    #[inline(always)]
    pub unsafe fn allow_eval_cache_(&self) -> bool { rt::bits_get(&raw const self.bits, 0, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_allow_eval_cache_(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 0, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn language_mode_(&self) -> LanguageMode { rt::bits_get(&raw const self.bits, 1, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_language_mode_(&mut self, value: LanguageMode) {
        rt::bits_set(&raw mut self.bits, 1, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn is_background_compilation_(&self) -> bool { rt::bits_get(&raw const self.bits, 2, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_is_background_compilation_(&mut self, value: bool) {
        rt::bits_set(&raw mut self.bits, 2, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn is_streaming_compilation_(&self) -> bool { rt::bits_get(&raw const self.bits, 3, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_is_streaming_compilation_(&mut self, value: bool) {
        rt::bits_set(&raw mut self.bits, 3, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn has_module_in_scope_chain_(&self) -> bool { rt::bits_get(&raw const self.bits, 4, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_has_module_in_scope_chain_(&mut self, value: bool) {
        rt::bits_set(&raw mut self.bits, 4, 1, value as u8)
    }
}

impl rt::Destroy for ParseInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParseInfo) { ParseInfo::dtor(this) }
}

impl ParseInfo {
    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone {
        ReusableUnoptimizedCompileState::single_parse_zone((*this).reusable_state_)
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> *const UnoptimizedCompileFlags { &raw const (*this).flags_ }

    #[inline]
    pub unsafe fn ast_string_constants(this: *const Self) -> *const AstStringConstants {
        ReusableUnoptimizedCompileState::ast_string_constants((*this).reusable_state_)
    }

    #[inline]
    pub unsafe fn v8_file_logger(this: *const Self) -> *mut V8FileLogger {
        ReusableUnoptimizedCompileState::v8_file_logger((*this).reusable_state_)
    }

    #[inline]
    pub unsafe fn dispatcher(this: *const Self) -> *mut LazyCompileDispatcher {
        ReusableUnoptimizedCompileState::dispatcher((*this).reusable_state_)
    }

    #[inline]
    pub unsafe fn state(this: *const Self) -> *const UnoptimizedCompileState { (*this).state_ }

    // Getters for state.
    #[inline]
    pub unsafe fn pending_error_handler(this: *mut Self) -> *mut PendingCompilationErrorHandler {
        UnoptimizedCompileState::pending_error_handler((*this).state_)
    }

    // Accessors for per-thread state.
    #[inline]
    pub unsafe fn stack_limit(this: *const Self) -> usize { (*this).stack_limit_ }

    #[inline]
    pub unsafe fn runtime_call_stats(this: *const Self) -> *mut RuntimeCallStats { (*this).runtime_call_stats_ }

    // Accessor methods for output flags.
    #[inline]
    pub unsafe fn allow_eval_cache(this: *const Self) -> bool { (*this).allow_eval_cache_() }

    #[inline]
    pub unsafe fn set_allow_eval_cache(this: *mut Self, value: bool) { (*this).set_allow_eval_cache_(value); }

    #[inline]
    pub unsafe fn language_mode(this: *const Self) -> LanguageMode { (*this).language_mode_() }

    #[inline]
    pub unsafe fn set_language_mode(this: *mut Self, value: LanguageMode) { (*this).set_language_mode_(value); }

    #[inline]
    pub unsafe fn character_stream(this: *const Self) -> *mut Utf16CharacterStream { (*this).character_stream_.get() }

    #[inline]
    pub unsafe fn extension(this: *const Self) -> *mut Extension { (*this).extension_ }

    #[inline]
    pub unsafe fn set_extension(this: *mut Self, extension: *mut Extension) { (*this).extension_ = extension; }

    #[inline]
    pub unsafe fn set_consumed_preparse_data(this: *mut Self, mut data: unique_ptr_ConsumedPreparseData) {
        let _data = rt::guard(&raw mut data);
        unique_ptr_ConsumedPreparseData::swap(&raw mut (*this).consumed_preparse_data_, &raw mut data);
    }

    #[inline]
    pub unsafe fn consumed_preparse_data(this: *mut Self) -> *mut ConsumedPreparseData {
        (*this).consumed_preparse_data_.get()
    }

    #[inline]
    pub unsafe fn script_scope(this: *const Self) -> *mut DeclarationScope { (*this).script_scope_ }

    #[inline]
    pub unsafe fn set_script_scope(this: *mut Self, script_scope: *mut DeclarationScope) {
        (*this).script_scope_ = script_scope;
    }

    #[inline]
    pub unsafe fn ast_value_factory(this: *const Self) -> *mut AstValueFactory {
        ReusableUnoptimizedCompileState::ast_value_factory((*this).reusable_state_)
    }

    #[inline]
    pub unsafe fn function_name(this: *const Self) -> *const AstRawString { (*this).function_name_ }

    #[inline]
    pub unsafe fn set_function_name(this: *mut Self, function_name: *const AstRawString) {
        (*this).function_name_ = function_name;
    }

    #[inline]
    pub unsafe fn literal(this: *const Self) -> *mut FunctionLiteral { (*this).literal_ }

    #[inline]
    pub unsafe fn set_literal(this: *mut Self, literal: *mut FunctionLiteral) { (*this).literal_ = literal; }

    #[inline]
    pub unsafe fn parameters_end_pos(this: *const Self) -> i32 { (*this).parameters_end_pos_ }

    #[inline]
    pub unsafe fn set_parameters_end_pos(this: *mut Self, parameters_end_pos: i32) {
        (*this).parameters_end_pos_ = parameters_end_pos;
    }

    #[inline]
    pub unsafe fn is_wrapped_as_function(this: *const Self) -> bool {
        (*Self::flags(this)).function_syntax_kind() == function_syntax_kind::kWrapped
    }

    #[inline]
    pub unsafe fn max_info_id(this: *const Self) -> i32 { (*this).max_info_id_ }

    #[inline]
    pub unsafe fn set_max_info_id(this: *mut Self, max_info_id: i32) { (*this).max_info_id_ = max_info_id; }

    #[inline]
    pub unsafe fn source_range_map(this: *const Self) -> *mut SourceRangeMap { (*this).source_range_map_ }

    #[inline]
    pub unsafe fn set_source_range_map(this: *mut Self, source_range_map: *mut SourceRangeMap) {
        (*this).source_range_map_ = source_range_map;
    }

    #[inline]
    pub unsafe fn is_background_compilation(this: *const Self) -> bool { (*this).is_background_compilation_() }

    #[inline]
    pub unsafe fn is_streaming_compilation(this: *const Self) -> bool { (*this).is_streaming_compilation_() }

    #[inline]
    pub unsafe fn set_is_streaming_compilation(this: *mut Self) { (*this).set_is_streaming_compilation_(true); }

    #[inline]
    pub unsafe fn has_module_in_scope_chain(this: *const Self) -> bool { (*this).has_module_in_scope_chain_() }

    #[inline]
    pub unsafe fn set_has_module_in_scope_chain(this: *mut Self) { (*this).set_has_module_in_scope_chain_(true); }

    #[inline]
    pub unsafe fn SetCompileHintCallbackAndData(
        this: *mut Self,
        callback: Option<unsafe fn(i32, *mut rt::c_void) -> bool>,
        data: *mut rt::c_void,
    ) {
        (*this).compile_hint_callback_ = callback;
        (*this).compile_hint_callback_data_ = data;
    }

    #[inline]
    pub unsafe fn compile_hint_callback(this: *const Self) -> Option<unsafe fn(i32, *mut rt::c_void) -> bool> {
        (*this).compile_hint_callback_
    }

    #[inline]
    pub unsafe fn compile_hint_callback_data(this: *const Self) -> *mut rt::c_void {
        (*this).compile_hint_callback_data_
    }
}
