// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/contextual.h

use crate::lib::memory::allocator;
use crate::lib::optional::OptionalVisitResult;
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::src::base::contextual::{
    ContextualVariable, ContextualVariableDiagnosticsFiles, ContextualVariableScope,
    ContextualVariableScopeDiagnosticsFiles, ContextualVariableScopeTorqueFileList,
    ContextualVariableScopeTorqueMessages, ContextualVariableTorqueFileList, ContextualVariableTorqueMessages,
};
use crate::src::torque::ast::{Ast, CurrentAst};
use crate::src::torque::declarable::{Callable, CurrentScope, Scope};
use crate::src::torque::global_context::{GlobalContext, PerFileStreams, TargetArchitecture};
use crate::src::torque::implementation_visitor::{
    BindingsManager, CurrentCallable, CurrentFileStreams, CurrentReturnValue, LabelBindingsManager, LocalLabel,
    LocalValue, ValueBindingsManager,
};
use crate::src::torque::kythe_data::KytheData;
use crate::src::torque::ls::globals::Logger;
use crate::src::torque::rust_generator::RustBorder;
use crate::src::torque::server_data::LanguageServerData;
use crate::src::torque::source_positions::{
    CurrentSourceFile, CurrentSourcePosition, SourceFileMap, SourceId, SourcePosition,
};
use crate::src::torque::torque_compiler::{CurrentCompilerOptions, TorqueCompilerOptions};
use crate::src::torque::torque_parser::BuildFlags;
use crate::src::torque::type_oracle::TypeOracle;

impl ContextualVariableScope<CurrentCompilerOptions, TorqueCompilerOptions> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, args: *mut TorqueCompilerOptions) {
        TorqueCompilerOptions::construct_copy(&raw mut (*this).value, args);

        (*this).previous = *ContextualVariable::<CurrentCompilerOptions, TorqueCompilerOptions>::top();
        *ContextualVariable::<CurrentCompilerOptions, TorqueCompilerOptions>::top() = this;
    }
}

impl ContextualVariableScope<CurrentSourcePosition, SourcePosition> {
    #[inline]
    pub unsafe fn construct_from_source_position(this: *mut Self, args: *const SourcePosition) {
        (*this).value = *args;
        (*this).previous = *ContextualVariable::<CurrentSourcePosition, SourcePosition>::top();
        *ContextualVariable::<CurrentSourcePosition, SourcePosition>::top() = this;
    }
}

impl ContextualVariableScope<GlobalContext, GlobalContext> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, args: *mut Ast) {
        {
            rt::temp!(t, Ast);
            GlobalContext::construct(&raw mut (*this).value, {
                Ast::construct_move(t.p(), args);
                t.live()
            });
        }

        (*this).previous = *ContextualVariable::<GlobalContext, GlobalContext>::top();
        *ContextualVariable::<GlobalContext, GlobalContext>::top() = this;
    }
}

impl ContextualVariableScope<SourceFileMap, SourceFileMap> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, args: *const [i8; 1]) {
        (*this).value =
            { SourceFileMap::new(&mut rt::scoped(string::with_s(args as *const i8, rt::zeroed!(allocator<i8>))).0) };

        (*this).previous = *ContextualVariable::<SourceFileMap, SourceFileMap>::top();
        *ContextualVariable::<SourceFileMap, SourceFileMap>::top() = this;
    }

    #[inline]
    pub unsafe fn construct_from_string(this: *mut Self, args: *mut string) {
        (*this).value = { SourceFileMap::new(&mut rt::scoped(string::new_copy(args)).0) };

        (*this).previous = *ContextualVariable::<SourceFileMap, SourceFileMap>::top();
        *ContextualVariable::<SourceFileMap, SourceFileMap>::top() = this;
    }

    #[inline]
    pub unsafe fn construct_from_source_file_map(this: *mut Self, args: *mut SourceFileMap) {
        (*this).value = SourceFileMap::new_copy(args);

        (*this).previous = *ContextualVariable::<SourceFileMap, SourceFileMap>::top();
        *ContextualVariable::<SourceFileMap, SourceFileMap>::top() = this;
    }
}

impl ContextualVariableScope<TargetArchitecture, TargetArchitecture> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, args: bool) {
        TargetArchitecture::construct(&raw mut (*this).value, args);
        (*this).previous = *ContextualVariable::<TargetArchitecture, TargetArchitecture>::top();
        *ContextualVariable::<TargetArchitecture, TargetArchitecture>::top() = this;
    }
}

impl ContextualVariableScopeDiagnosticsFiles {
    #[inline]
    pub unsafe fn destroy_diagnostics_files(this: *mut Self) {
        // Ensure stack discipline.
        *ContextualVariableDiagnosticsFiles::top() = (*this).previous;
        vector::<SourceId, allocator<SourceId>>::destroy_3(&raw mut (*this).value);
    }
}

/// A {Scope} contains a new object of type {VarType} and gives
/// ContextualVariable::Get() access to it. Upon destruction, the contextual
/// variable is restored to the state before the {Scope} was created. Scopes
/// have to follow a stack discipline:  A {Scope} has to be destructed before
/// any older scope is destructed.
impl rt::Destroy for ContextualVariableScope<BuildFlags, BuildFlags> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariableScope<BuildFlags, BuildFlags>) {
        ContextualVariableScope::<BuildFlags, BuildFlags>::destroy(this)
    }
}

impl rt::Destroy for ContextualVariableScope<CurrentAst, Ast> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariableScope<CurrentAst, Ast>) {
        ContextualVariableScope::<CurrentAst, Ast>::destroy(this)
    }
}

impl rt::Destroy for ContextualVariableScope<CurrentCompilerOptions, TorqueCompilerOptions> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariableScope<CurrentCompilerOptions, TorqueCompilerOptions>) {
        ContextualVariableScope::<CurrentCompilerOptions, TorqueCompilerOptions>::destroy(this)
    }
}

impl rt::Destroy for ContextualVariableScope<CurrentScope, *mut Scope> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariableScope<CurrentScope, *mut Scope>) {
        ContextualVariableScope::<CurrentScope, *mut Scope>::destroy_2(this)
    }
}

impl rt::Destroy for ContextualVariableScope<CurrentSourceFile, SourceId> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariableScope<CurrentSourceFile, SourceId>) {
        ContextualVariableScope::<CurrentSourceFile, SourceId>::destroy_2(this)
    }
}

impl rt::Destroy for ContextualVariableScope<CurrentSourcePosition, SourcePosition> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariableScope<CurrentSourcePosition, SourcePosition>) {
        ContextualVariableScope::<CurrentSourcePosition, SourcePosition>::destroy_2(this)
    }
}

impl rt::Destroy for ContextualVariableScopeDiagnosticsFiles {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariableScopeDiagnosticsFiles) {
        ContextualVariableScopeDiagnosticsFiles::destroy_diagnostics_files(this)
    }
}

impl rt::Destroy for ContextualVariableScope<GlobalContext, GlobalContext> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariableScope<GlobalContext, GlobalContext>) {
        ContextualVariableScope::<GlobalContext, GlobalContext>::destroy(this)
    }
}

impl rt::Destroy for ContextualVariableScope<CurrentCallable, *mut Callable> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariableScope<CurrentCallable, *mut Callable>) {
        ContextualVariableScope::<CurrentCallable, *mut Callable>::destroy_2(this)
    }
}

impl rt::Destroy for ContextualVariableScope<CurrentFileStreams, *mut PerFileStreams> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariableScope<CurrentFileStreams, *mut PerFileStreams>) {
        ContextualVariableScope::<CurrentFileStreams, *mut PerFileStreams>::destroy_2(this)
    }
}

impl rt::Destroy for ContextualVariableScope<CurrentReturnValue, OptionalVisitResult> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariableScope<CurrentReturnValue, OptionalVisitResult>) {
        ContextualVariableScope::<CurrentReturnValue, OptionalVisitResult>::destroy(this)
    }
}

impl rt::Destroy for ContextualVariableScope<LabelBindingsManager, BindingsManager<LocalLabel>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariableScope<LabelBindingsManager, BindingsManager<LocalLabel>>) {
        ContextualVariableScope::<LabelBindingsManager, BindingsManager<LocalLabel>>::destroy(this)
    }
}

impl rt::Destroy for ContextualVariableScope<ValueBindingsManager, BindingsManager<LocalValue>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariableScope<ValueBindingsManager, BindingsManager<LocalValue>>) {
        ContextualVariableScope::<ValueBindingsManager, BindingsManager<LocalValue>>::destroy(this)
    }
}

impl rt::Destroy for ContextualVariableScope<KytheData, KytheData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariableScope<KytheData, KytheData>) {
        ContextualVariableScope::<KytheData, KytheData>::destroy(this)
    }
}

impl rt::Destroy for ContextualVariableScope<LanguageServerData, LanguageServerData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariableScope<LanguageServerData, LanguageServerData>) {
        ContextualVariableScope::<LanguageServerData, LanguageServerData>::destroy(this)
    }
}

impl rt::Destroy for ContextualVariableScope<Logger, Logger> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariableScope<Logger, Logger>) {
        ContextualVariableScope::<Logger, Logger>::destroy(this)
    }
}

impl rt::Destroy for ContextualVariableScope<RustBorder, RustBorder> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariableScope<RustBorder, RustBorder>) {
        ContextualVariableScope::<RustBorder, RustBorder>::destroy(this)
    }
}

impl rt::Destroy for ContextualVariableScope<SourceFileMap, SourceFileMap> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariableScope<SourceFileMap, SourceFileMap>) {
        ContextualVariableScope::<SourceFileMap, SourceFileMap>::destroy(this)
    }
}

impl rt::Destroy for ContextualVariableScope<TargetArchitecture, TargetArchitecture> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariableScope<TargetArchitecture, TargetArchitecture>) {
        ContextualVariableScope::<TargetArchitecture, TargetArchitecture>::destroy_2(this)
    }
}

impl rt::Destroy for ContextualVariableScopeTorqueFileList {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariableScopeTorqueFileList) {
        ContextualVariableScopeTorqueFileList::destroy_3(this)
    }
}

impl rt::Destroy for ContextualVariableScopeTorqueMessages {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariableScopeTorqueMessages) {
        ContextualVariableScopeTorqueMessages::destroy_3(this)
    }
}

impl rt::Destroy for ContextualVariableScope<TypeOracle, TypeOracle> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariableScope<TypeOracle, TypeOracle>) {
        ContextualVariableScope::<TypeOracle, TypeOracle>::destroy(this)
    }
}

rt::thread_local! { pub static CONTEXTUAL_VARIABLE_TOP_BUILD_FLAGS: *mut ContextualVariableScope<BuildFlags, BuildFlags>; }

rt::thread_local! { pub static CONTEXTUAL_VARIABLE_TOP_CURRENT_AST: *mut ContextualVariableScope<CurrentAst, Ast>; }

rt::thread_local! { pub static CONTEXTUAL_VARIABLE_TOP_CURRENT_COMPILER_OPTIONS: *mut ContextualVariableScope<CurrentCompilerOptions, TorqueCompilerOptions>; }

rt::thread_local! { pub static CONTEXTUAL_VARIABLE_TOP_CURRENT_SCOPE: *mut ContextualVariableScope<CurrentScope, *mut Scope>; }

rt::thread_local! { pub static CONTEXTUAL_VARIABLE_TOP_CURRENT_SOURCE_FILE: *mut ContextualVariableScope<CurrentSourceFile, SourceId>; }

rt::thread_local! { pub static CONTEXTUAL_VARIABLE_TOP_CURRENT_SOURCE_POSITION: *mut ContextualVariableScope<CurrentSourcePosition, SourcePosition>; }

rt::thread_local! { pub static CONTEXTUAL_VARIABLE_TOP_DIAGNOSTICS_FILES: *mut ContextualVariableScopeDiagnosticsFiles; }

rt::thread_local! { pub static CONTEXTUAL_VARIABLE_TOP_GLOBAL_CONTEXT: *mut ContextualVariableScope<GlobalContext, GlobalContext>; }

rt::thread_local! { pub static CONTEXTUAL_VARIABLE_TOP_CURRENT_CALLABLE: *mut ContextualVariableScope<CurrentCallable, *mut Callable>; }

rt::thread_local! { pub static CONTEXTUAL_VARIABLE_TOP_CURRENT_FILE_STREAMS: *mut ContextualVariableScope<CurrentFileStreams, *mut PerFileStreams>; }

rt::thread_local! { pub static CONTEXTUAL_VARIABLE_TOP_CURRENT_RETURN_VALUE: *mut ContextualVariableScope<CurrentReturnValue, OptionalVisitResult>; }

rt::thread_local! { pub static CONTEXTUAL_VARIABLE_TOP_LABEL_BINDINGS_MANAGER: *mut ContextualVariableScope<LabelBindingsManager, BindingsManager<LocalLabel>>; }

rt::thread_local! { pub static CONTEXTUAL_VARIABLE_TOP_VALUE_BINDINGS_MANAGER: *mut ContextualVariableScope<ValueBindingsManager, BindingsManager<LocalValue>>; }

rt::thread_local! { pub static CONTEXTUAL_VARIABLE_TOP_KYTHE_DATA: *mut ContextualVariableScope<KytheData, KytheData>; }

rt::thread_local! { pub static CONTEXTUAL_VARIABLE_TOP_LANGUAGE_SERVER_DATA: *mut ContextualVariableScope<LanguageServerData, LanguageServerData>; }

rt::thread_local! { pub static CONTEXTUAL_VARIABLE_TOP_LOGGER: *mut ContextualVariableScope<Logger, Logger>; }

rt::thread_local! { pub static CONTEXTUAL_VARIABLE_TOP_RUST_BORDER: *mut ContextualVariableScope<RustBorder, RustBorder>; }

rt::thread_local! { pub static CONTEXTUAL_VARIABLE_TOP_SOURCE_FILE_MAP: *mut ContextualVariableScope<SourceFileMap, SourceFileMap>; }

rt::thread_local! { pub static CONTEXTUAL_VARIABLE_TOP_TARGET_ARCHITECTURE: *mut ContextualVariableScope<TargetArchitecture, TargetArchitecture>; }

rt::thread_local! { pub static CONTEXTUAL_VARIABLE_TOP_TORQUE_FILE_LIST: *mut ContextualVariableScopeTorqueFileList; }

rt::thread_local! { pub static CONTEXTUAL_VARIABLE_TOP_TORQUE_MESSAGES: *mut ContextualVariableScopeTorqueMessages; }

rt::thread_local! { pub static CONTEXTUAL_VARIABLE_TOP_TYPE_ORACLE: *mut ContextualVariableScope<TypeOracle, TypeOracle>; }

impl ContextualVariable<BuildFlags, BuildFlags> {
    #[inline]
    pub unsafe fn top() -> *mut *mut ContextualVariableScope<BuildFlags, BuildFlags> {
        CONTEXTUAL_VARIABLE_TOP_BUILD_FLAGS.p()
    }
}

impl ContextualVariable<CurrentAst, Ast> {
    #[inline]
    pub unsafe fn top() -> *mut *mut ContextualVariableScope<CurrentAst, Ast> {
        CONTEXTUAL_VARIABLE_TOP_CURRENT_AST.p()
    }
}

impl ContextualVariable<CurrentCompilerOptions, TorqueCompilerOptions> {
    #[inline]
    pub unsafe fn top() -> *mut *mut ContextualVariableScope<CurrentCompilerOptions, TorqueCompilerOptions> {
        CONTEXTUAL_VARIABLE_TOP_CURRENT_COMPILER_OPTIONS.p()
    }
}

impl ContextualVariable<CurrentScope, *mut Scope> {
    #[inline]
    pub unsafe fn top() -> *mut *mut ContextualVariableScope<CurrentScope, *mut Scope> {
        CONTEXTUAL_VARIABLE_TOP_CURRENT_SCOPE.p()
    }
}

impl ContextualVariable<CurrentSourceFile, SourceId> {
    #[inline]
    pub unsafe fn top() -> *mut *mut ContextualVariableScope<CurrentSourceFile, SourceId> {
        CONTEXTUAL_VARIABLE_TOP_CURRENT_SOURCE_FILE.p()
    }
}

impl ContextualVariable<CurrentSourcePosition, SourcePosition> {
    #[inline]
    pub unsafe fn top() -> *mut *mut ContextualVariableScope<CurrentSourcePosition, SourcePosition> {
        CONTEXTUAL_VARIABLE_TOP_CURRENT_SOURCE_POSITION.p()
    }
}

impl ContextualVariableDiagnosticsFiles {
    #[inline]
    pub unsafe fn top() -> *mut *mut ContextualVariableScopeDiagnosticsFiles {
        CONTEXTUAL_VARIABLE_TOP_DIAGNOSTICS_FILES.p()
    }
}

impl ContextualVariable<GlobalContext, GlobalContext> {
    #[inline]
    pub unsafe fn top() -> *mut *mut ContextualVariableScope<GlobalContext, GlobalContext> {
        CONTEXTUAL_VARIABLE_TOP_GLOBAL_CONTEXT.p()
    }
}

impl ContextualVariable<CurrentCallable, *mut Callable> {
    #[inline]
    pub unsafe fn top() -> *mut *mut ContextualVariableScope<CurrentCallable, *mut Callable> {
        CONTEXTUAL_VARIABLE_TOP_CURRENT_CALLABLE.p()
    }
}

impl ContextualVariable<CurrentFileStreams, *mut PerFileStreams> {
    #[inline]
    pub unsafe fn top() -> *mut *mut ContextualVariableScope<CurrentFileStreams, *mut PerFileStreams> {
        CONTEXTUAL_VARIABLE_TOP_CURRENT_FILE_STREAMS.p()
    }
}

impl ContextualVariable<CurrentReturnValue, OptionalVisitResult> {
    #[inline]
    pub unsafe fn top() -> *mut *mut ContextualVariableScope<CurrentReturnValue, OptionalVisitResult> {
        CONTEXTUAL_VARIABLE_TOP_CURRENT_RETURN_VALUE.p()
    }
}

impl ContextualVariable<LabelBindingsManager, BindingsManager<LocalLabel>> {
    #[inline]
    pub unsafe fn top() -> *mut *mut ContextualVariableScope<LabelBindingsManager, BindingsManager<LocalLabel>> {
        CONTEXTUAL_VARIABLE_TOP_LABEL_BINDINGS_MANAGER.p()
    }
}

impl ContextualVariable<ValueBindingsManager, BindingsManager<LocalValue>> {
    #[inline]
    pub unsafe fn top() -> *mut *mut ContextualVariableScope<ValueBindingsManager, BindingsManager<LocalValue>> {
        CONTEXTUAL_VARIABLE_TOP_VALUE_BINDINGS_MANAGER.p()
    }
}

impl ContextualVariable<KytheData, KytheData> {
    #[inline]
    pub unsafe fn top() -> *mut *mut ContextualVariableScope<KytheData, KytheData> {
        CONTEXTUAL_VARIABLE_TOP_KYTHE_DATA.p()
    }
}

impl ContextualVariable<LanguageServerData, LanguageServerData> {
    #[inline]
    pub unsafe fn top() -> *mut *mut ContextualVariableScope<LanguageServerData, LanguageServerData> {
        CONTEXTUAL_VARIABLE_TOP_LANGUAGE_SERVER_DATA.p()
    }
}

impl ContextualVariable<Logger, Logger> {
    #[inline]
    pub unsafe fn top() -> *mut *mut ContextualVariableScope<Logger, Logger> { CONTEXTUAL_VARIABLE_TOP_LOGGER.p() }
}

impl ContextualVariable<RustBorder, RustBorder> {
    #[inline]
    pub unsafe fn top() -> *mut *mut ContextualVariableScope<RustBorder, RustBorder> {
        CONTEXTUAL_VARIABLE_TOP_RUST_BORDER.p()
    }
}

impl ContextualVariable<SourceFileMap, SourceFileMap> {
    #[inline]
    pub unsafe fn top() -> *mut *mut ContextualVariableScope<SourceFileMap, SourceFileMap> {
        CONTEXTUAL_VARIABLE_TOP_SOURCE_FILE_MAP.p()
    }
}

impl ContextualVariable<TargetArchitecture, TargetArchitecture> {
    #[inline]
    pub unsafe fn top() -> *mut *mut ContextualVariableScope<TargetArchitecture, TargetArchitecture> {
        CONTEXTUAL_VARIABLE_TOP_TARGET_ARCHITECTURE.p()
    }
}

impl ContextualVariableTorqueFileList {
    #[inline]
    pub unsafe fn top() -> *mut *mut ContextualVariableScopeTorqueFileList {
        CONTEXTUAL_VARIABLE_TOP_TORQUE_FILE_LIST.p()
    }
}

impl ContextualVariableTorqueMessages {
    #[inline]
    pub unsafe fn top() -> *mut *mut ContextualVariableScopeTorqueMessages {
        CONTEXTUAL_VARIABLE_TOP_TORQUE_MESSAGES.p()
    }
}

impl ContextualVariable<TypeOracle, TypeOracle> {
    #[inline]
    pub unsafe fn top() -> *mut *mut ContextualVariableScope<TypeOracle, TypeOracle> {
        CONTEXTUAL_VARIABLE_TOP_TYPE_ORACLE.p()
    }
}
