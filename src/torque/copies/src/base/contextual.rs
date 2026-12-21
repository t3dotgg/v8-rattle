// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/contextual.h

use crate::lib::memory::allocator;
use crate::lib::optional::OptionalVisitResult;
use crate::lib::string::string;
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
use rt::{Place as _, Ptr, Text as _};

impl ContextualVariableScope<BuildFlags, BuildFlags> {
    #[inline]
    pub unsafe fn construct(&self) {
        self.value.construct();

        self.m().previous = *ContextualVariable::<BuildFlags, BuildFlags>::top();
        *ContextualVariable::<BuildFlags, BuildFlags>::top().m() = self.p();
    }

    #[inline]
    pub unsafe fn destroy_build_flags(&self) {
        // Ensure stack discipline.
        // DCHECK_EQ(this, Top());
        *ContextualVariable::<BuildFlags, BuildFlags>::top().m() = self.previous;
        self.value.destroy();
    }
}

impl ContextualVariableScope<CurrentAst, Ast> {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().value = rt::zeroed!(Ast);
        self.value.construct();

        self.m().previous = *ContextualVariable::<CurrentAst, Ast>::top();
        *ContextualVariable::<CurrentAst, Ast>::top().m() = self.p();
    }

    #[inline]
    pub unsafe fn destroy_current_ast(&self) {
        // Ensure stack discipline.
        // DCHECK_EQ(this, Top());
        *ContextualVariable::<CurrentAst, Ast>::top().m() = self.previous;
        self.value.destroy();
    }
}

impl ContextualVariableScope<CurrentCompilerOptions, TorqueCompilerOptions> {
    #[inline]
    pub unsafe fn construct(&self, args: Ptr<TorqueCompilerOptions>) {
        self.value.construct_copy(args);

        self.m().previous = *ContextualVariable::<CurrentCompilerOptions, TorqueCompilerOptions>::top();
        *ContextualVariable::<CurrentCompilerOptions, TorqueCompilerOptions>::top().m() = self.p();
    }

    #[inline]
    pub unsafe fn destroy_current_compiler_options(&self) {
        // Ensure stack discipline.
        // DCHECK_EQ(this, Top());
        *ContextualVariable::<CurrentCompilerOptions, TorqueCompilerOptions>::top().m() = self.previous;
        self.value.destroy();
    }
}

impl ContextualVariableScope<GlobalContext, GlobalContext> {
    #[inline]
    pub unsafe fn construct(&self, args: Ptr<Ast>) {
        {
            rt::temp!(t, Ast);
            self.value.construct({
                t.p().construct_move(args);
                t.live()
            });
        }

        self.m().previous = *ContextualVariable::<GlobalContext, GlobalContext>::top();
        *ContextualVariable::<GlobalContext, GlobalContext>::top().m() = self.p();
    }

    #[inline]
    pub unsafe fn destroy_global_context(&self) {
        // Ensure stack discipline.
        // DCHECK_EQ(this, Top());
        *ContextualVariable::<GlobalContext, GlobalContext>::top().m() = self.previous;
        self.value.destroy();
    }
}

impl ContextualVariableScope<KytheData, KytheData> {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().value = rt::zeroed!(KytheData);
        self.value.construct();

        self.m().previous = *ContextualVariable::<KytheData, KytheData>::top();
        *ContextualVariable::<KytheData, KytheData>::top().m() = self.p();
    }

    #[inline]
    pub unsafe fn destroy_kythe_data(&self) {
        // Ensure stack discipline.
        // DCHECK_EQ(this, Top());
        *ContextualVariable::<KytheData, KytheData>::top().m() = self.previous;
        self.value.destroy();
    }
}

impl ContextualVariableScope<LanguageServerData, LanguageServerData> {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().value = rt::zeroed!(LanguageServerData);
        self.value.construct();

        self.m().previous = *ContextualVariable::<LanguageServerData, LanguageServerData>::top();
        *ContextualVariable::<LanguageServerData, LanguageServerData>::top().m() = self.p();
    }

    #[inline]
    pub unsafe fn destroy_language_server_data(&self) {
        // Ensure stack discipline.
        // DCHECK_EQ(this, Top());
        *ContextualVariable::<LanguageServerData, LanguageServerData>::top().m() = self.previous;
        self.value.destroy();
    }
}

impl ContextualVariableScope<Logger, Logger> {
    #[inline]
    pub unsafe fn construct(&self) {
        self.value.construct();

        self.m().previous = *ContextualVariable::<Logger, Logger>::top();
        *ContextualVariable::<Logger, Logger>::top().m() = self.p();
    }

    #[inline]
    pub unsafe fn destroy_logger(&self) {
        // Ensure stack discipline.
        // DCHECK_EQ(this, Top());
        *ContextualVariable::<Logger, Logger>::top().m() = self.previous;
        self.value.destroy();
    }
}

impl ContextualVariableScope<RustBorder, RustBorder> {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().value = rt::zeroed!(RustBorder);
        self.value.construct();

        self.m().previous = *ContextualVariable::<RustBorder, RustBorder>::top();
        *ContextualVariable::<RustBorder, RustBorder>::top().m() = self.p();
    }

    #[inline]
    pub unsafe fn destroy_rust_border(&self) {
        // Ensure stack discipline.
        // DCHECK_EQ(this, Top());
        *ContextualVariable::<RustBorder, RustBorder>::top().m() = self.previous;
        self.value.destroy();
    }
}

impl ContextualVariableScope<SourceFileMap, SourceFileMap> {
    #[inline]
    pub unsafe fn construct(&self, args: Ptr<[i8; 1]>) {
        self.m().value = {
            SourceFileMap::new(Ptr::to(&mut rt::scoped(string::with_value(args.cast(), rt::zeroed!(allocator<i8>))).0))
        };

        self.m().previous = *ContextualVariable::<SourceFileMap, SourceFileMap>::top();
        *ContextualVariable::<SourceFileMap, SourceFileMap>::top().m() = self.p();
    }

    #[inline]
    pub unsafe fn construct_from_string(&self, args: Ptr<string>) {
        self.m().value = { SourceFileMap::new(Ptr::to(&mut rt::scoped(string::new_copy(args)).0)) };

        self.m().previous = *ContextualVariable::<SourceFileMap, SourceFileMap>::top();
        *ContextualVariable::<SourceFileMap, SourceFileMap>::top().m() = self.p();
    }

    #[inline]
    pub unsafe fn construct_from_source_file_map(&self, args: Ptr<SourceFileMap>) {
        self.m().value = SourceFileMap::new_copy(args);

        self.m().previous = *ContextualVariable::<SourceFileMap, SourceFileMap>::top();
        *ContextualVariable::<SourceFileMap, SourceFileMap>::top().m() = self.p();
    }

    #[inline]
    pub unsafe fn destroy_source_file_map(&self) {
        // Ensure stack discipline.
        // DCHECK_EQ(this, Top());
        *ContextualVariable::<SourceFileMap, SourceFileMap>::top().m() = self.previous;
        self.value.destroy();
    }
}

impl ContextualVariableScope<TargetArchitecture, TargetArchitecture> {
    #[inline]
    pub unsafe fn construct(&self, args: bool) {
        self.value.construct(args);
        self.m().previous = *ContextualVariable::<TargetArchitecture, TargetArchitecture>::top();
        *ContextualVariable::<TargetArchitecture, TargetArchitecture>::top().m() = self.p();
    }
}

impl ContextualVariableScope<TypeOracle, TypeOracle> {
    #[inline]
    pub unsafe fn construct(&self) {
        self.value.construct();

        self.m().previous = *ContextualVariable::<TypeOracle, TypeOracle>::top();
        *ContextualVariable::<TypeOracle, TypeOracle>::top().m() = self.p();
    }

    #[inline]
    pub unsafe fn destroy_type_oracle(&self) {
        // Ensure stack discipline.
        // DCHECK_EQ(this, Top());
        *ContextualVariable::<TypeOracle, TypeOracle>::top().m() = self.previous;
        self.value.destroy();
    }
}

impl ContextualVariableScopeDiagnosticsFiles {
    #[inline]
    pub unsafe fn destroy_diagnostics_files(&self) {
        // Ensure stack discipline.
        // DCHECK_EQ(this, Top());
        *ContextualVariableDiagnosticsFiles::top().m() = self.previous;
        self.value.destroy_3();
    }
}

impl ContextualVariableScope<CurrentReturnValue, OptionalVisitResult> {
    #[inline]
    pub unsafe fn destroy_current_return_value(&self) {
        // Ensure stack discipline.
        // DCHECK_EQ(this, Top());
        *ContextualVariable::<CurrentReturnValue, OptionalVisitResult>::top().m() = self.previous;
        self.value.destroy();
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
        ContextualVariableScope::<BuildFlags, BuildFlags>::destroy_build_flags(&*this)
    }
}

impl rt::Destroy for ContextualVariableScope<CurrentAst, Ast> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariableScope<CurrentAst, Ast>) {
        ContextualVariableScope::<CurrentAst, Ast>::destroy_current_ast(&*this)
    }
}

impl rt::Destroy for ContextualVariableScope<CurrentCompilerOptions, TorqueCompilerOptions> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariableScope<CurrentCompilerOptions, TorqueCompilerOptions>) {
        ContextualVariableScope::<CurrentCompilerOptions, TorqueCompilerOptions>::destroy_current_compiler_options(
            &*this,
        )
    }
}

impl rt::Destroy for ContextualVariableScope<CurrentScope, Ptr<Scope>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariableScope<CurrentScope, Ptr<Scope>>) {
        ContextualVariableScope::<CurrentScope, Ptr<Scope>>::destroy(&*this)
    }
}

impl rt::Destroy for ContextualVariableScope<CurrentSourceFile, SourceId> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariableScope<CurrentSourceFile, SourceId>) {
        ContextualVariableScope::<CurrentSourceFile, SourceId>::destroy(&*this)
    }
}

impl rt::Destroy for ContextualVariableScope<CurrentSourcePosition, SourcePosition> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariableScope<CurrentSourcePosition, SourcePosition>) {
        ContextualVariableScope::<CurrentSourcePosition, SourcePosition>::destroy(&*this)
    }
}

impl rt::Destroy for ContextualVariableScopeDiagnosticsFiles {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariableScopeDiagnosticsFiles) {
        ContextualVariableScopeDiagnosticsFiles::destroy_diagnostics_files(&*this)
    }
}

impl rt::Destroy for ContextualVariableScope<GlobalContext, GlobalContext> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariableScope<GlobalContext, GlobalContext>) {
        ContextualVariableScope::<GlobalContext, GlobalContext>::destroy_global_context(&*this)
    }
}

impl rt::Destroy for ContextualVariableScope<CurrentCallable, Ptr<Callable>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariableScope<CurrentCallable, Ptr<Callable>>) {
        ContextualVariableScope::<CurrentCallable, Ptr<Callable>>::destroy(&*this)
    }
}

impl rt::Destroy for ContextualVariableScope<CurrentFileStreams, Ptr<PerFileStreams>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariableScope<CurrentFileStreams, Ptr<PerFileStreams>>) {
        ContextualVariableScope::<CurrentFileStreams, Ptr<PerFileStreams>>::destroy(&*this)
    }
}

impl rt::Destroy for ContextualVariableScope<CurrentReturnValue, OptionalVisitResult> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariableScope<CurrentReturnValue, OptionalVisitResult>) {
        ContextualVariableScope::<CurrentReturnValue, OptionalVisitResult>::destroy_current_return_value(&*this)
    }
}

impl rt::Destroy for ContextualVariableScope<LabelBindingsManager, BindingsManager<LocalLabel>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariableScope<LabelBindingsManager, BindingsManager<LocalLabel>>) {
        ContextualVariableScope::<LabelBindingsManager, BindingsManager<LocalLabel>>::destroy_2(&*this)
    }
}

impl rt::Destroy for ContextualVariableScope<ValueBindingsManager, BindingsManager<LocalValue>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariableScope<ValueBindingsManager, BindingsManager<LocalValue>>) {
        ContextualVariableScope::<ValueBindingsManager, BindingsManager<LocalValue>>::destroy_2(&*this)
    }
}

impl rt::Destroy for ContextualVariableScope<KytheData, KytheData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariableScope<KytheData, KytheData>) {
        ContextualVariableScope::<KytheData, KytheData>::destroy_kythe_data(&*this)
    }
}

impl rt::Destroy for ContextualVariableScope<LanguageServerData, LanguageServerData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariableScope<LanguageServerData, LanguageServerData>) {
        ContextualVariableScope::<LanguageServerData, LanguageServerData>::destroy_language_server_data(&*this)
    }
}

impl rt::Destroy for ContextualVariableScope<Logger, Logger> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariableScope<Logger, Logger>) {
        ContextualVariableScope::<Logger, Logger>::destroy_logger(&*this)
    }
}

impl rt::Destroy for ContextualVariableScope<RustBorder, RustBorder> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariableScope<RustBorder, RustBorder>) {
        ContextualVariableScope::<RustBorder, RustBorder>::destroy_rust_border(&*this)
    }
}

impl rt::Destroy for ContextualVariableScope<SourceFileMap, SourceFileMap> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariableScope<SourceFileMap, SourceFileMap>) {
        ContextualVariableScope::<SourceFileMap, SourceFileMap>::destroy_source_file_map(&*this)
    }
}

impl rt::Destroy for ContextualVariableScope<TargetArchitecture, TargetArchitecture> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariableScope<TargetArchitecture, TargetArchitecture>) {
        ContextualVariableScope::<TargetArchitecture, TargetArchitecture>::destroy(&*this)
    }
}

impl rt::Destroy for ContextualVariableScopeTorqueFileList {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariableScopeTorqueFileList) {
        ContextualVariableScopeTorqueFileList::destroy_2(&*this)
    }
}

impl rt::Destroy for ContextualVariableScopeTorqueMessages {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariableScopeTorqueMessages) {
        ContextualVariableScopeTorqueMessages::destroy_2(&*this)
    }
}

impl rt::Destroy for ContextualVariableScope<TypeOracle, TypeOracle> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariableScope<TypeOracle, TypeOracle>) {
        ContextualVariableScope::<TypeOracle, TypeOracle>::destroy_type_oracle(&*this)
    }
}

rt::thread_local! { pub static CONTEXTUAL_VARIABLE_TOP_BUILD_FLAGS: Ptr<ContextualVariableScope<BuildFlags, BuildFlags>>; }

rt::thread_local! { pub static CONTEXTUAL_VARIABLE_TOP_CURRENT_AST: Ptr<ContextualVariableScope<CurrentAst, Ast>>; }

rt::thread_local! { pub static CONTEXTUAL_VARIABLE_TOP_CURRENT_COMPILER_OPTIONS: Ptr<ContextualVariableScope<CurrentCompilerOptions, TorqueCompilerOptions>>; }

rt::thread_local! { pub static CONTEXTUAL_VARIABLE_TOP_CURRENT_SCOPE: Ptr<ContextualVariableScope<CurrentScope, Ptr<Scope>>>; }

rt::thread_local! { pub static CONTEXTUAL_VARIABLE_TOP_CURRENT_SOURCE_FILE: Ptr<ContextualVariableScope<CurrentSourceFile, SourceId>>; }

rt::thread_local! { pub static CONTEXTUAL_VARIABLE_TOP_CURRENT_SOURCE_POSITION: Ptr<ContextualVariableScope<CurrentSourcePosition, SourcePosition>>; }

rt::thread_local! { pub static CONTEXTUAL_VARIABLE_TOP_DIAGNOSTICS_FILES: Ptr<ContextualVariableScopeDiagnosticsFiles>; }

rt::thread_local! { pub static CONTEXTUAL_VARIABLE_TOP_GLOBAL_CONTEXT: Ptr<ContextualVariableScope<GlobalContext, GlobalContext>>; }

rt::thread_local! { pub static CONTEXTUAL_VARIABLE_TOP_CURRENT_CALLABLE: Ptr<ContextualVariableScope<CurrentCallable, Ptr<Callable>>>; }

rt::thread_local! { pub static CONTEXTUAL_VARIABLE_TOP_CURRENT_FILE_STREAMS: Ptr<ContextualVariableScope<CurrentFileStreams, Ptr<PerFileStreams>>>; }

rt::thread_local! { pub static CONTEXTUAL_VARIABLE_TOP_CURRENT_RETURN_VALUE: Ptr<ContextualVariableScope<CurrentReturnValue, OptionalVisitResult>>; }

rt::thread_local! { pub static CONTEXTUAL_VARIABLE_TOP_LABEL_BINDINGS_MANAGER: Ptr<ContextualVariableScope<LabelBindingsManager, BindingsManager<LocalLabel>>>; }

rt::thread_local! { pub static CONTEXTUAL_VARIABLE_TOP_VALUE_BINDINGS_MANAGER: Ptr<ContextualVariableScope<ValueBindingsManager, BindingsManager<LocalValue>>>; }

rt::thread_local! { pub static CONTEXTUAL_VARIABLE_TOP_KYTHE_DATA: Ptr<ContextualVariableScope<KytheData, KytheData>>; }

rt::thread_local! { pub static CONTEXTUAL_VARIABLE_TOP_LANGUAGE_SERVER_DATA: Ptr<ContextualVariableScope<LanguageServerData, LanguageServerData>>; }

rt::thread_local! { pub static CONTEXTUAL_VARIABLE_TOP_LOGGER: Ptr<ContextualVariableScope<Logger, Logger>>; }

rt::thread_local! { pub static CONTEXTUAL_VARIABLE_TOP_RUST_BORDER: Ptr<ContextualVariableScope<RustBorder, RustBorder>>; }

rt::thread_local! { pub static CONTEXTUAL_VARIABLE_TOP_SOURCE_FILE_MAP: Ptr<ContextualVariableScope<SourceFileMap, SourceFileMap>>; }

rt::thread_local! { pub static CONTEXTUAL_VARIABLE_TOP_TARGET_ARCHITECTURE: Ptr<ContextualVariableScope<TargetArchitecture, TargetArchitecture>>; }

rt::thread_local! { pub static CONTEXTUAL_VARIABLE_TOP_TORQUE_FILE_LIST: Ptr<ContextualVariableScopeTorqueFileList>; }

rt::thread_local! { pub static CONTEXTUAL_VARIABLE_TOP_TORQUE_MESSAGES: Ptr<ContextualVariableScopeTorqueMessages>; }

rt::thread_local! { pub static CONTEXTUAL_VARIABLE_TOP_TYPE_ORACLE: Ptr<ContextualVariableScope<TypeOracle, TypeOracle>>; }

impl ContextualVariable<BuildFlags, BuildFlags> {
    #[inline]
    pub unsafe fn top() -> Ptr<Ptr<ContextualVariableScope<BuildFlags, BuildFlags>>> {
        CONTEXTUAL_VARIABLE_TOP_BUILD_FLAGS.p()
    }
}

impl ContextualVariable<CurrentAst, Ast> {
    #[inline]
    pub unsafe fn top() -> Ptr<Ptr<ContextualVariableScope<CurrentAst, Ast>>> {
        CONTEXTUAL_VARIABLE_TOP_CURRENT_AST.p()
    }
}

impl ContextualVariable<CurrentCompilerOptions, TorqueCompilerOptions> {
    #[inline]
    pub unsafe fn top() -> Ptr<Ptr<ContextualVariableScope<CurrentCompilerOptions, TorqueCompilerOptions>>> {
        CONTEXTUAL_VARIABLE_TOP_CURRENT_COMPILER_OPTIONS.p()
    }
}

impl ContextualVariable<CurrentScope, Ptr<Scope>> {
    #[inline]
    pub unsafe fn top() -> Ptr<Ptr<ContextualVariableScope<CurrentScope, Ptr<Scope>>>> {
        CONTEXTUAL_VARIABLE_TOP_CURRENT_SCOPE.p()
    }
}

impl ContextualVariable<CurrentSourceFile, SourceId> {
    #[inline]
    pub unsafe fn top() -> Ptr<Ptr<ContextualVariableScope<CurrentSourceFile, SourceId>>> {
        CONTEXTUAL_VARIABLE_TOP_CURRENT_SOURCE_FILE.p()
    }
}

impl ContextualVariable<CurrentSourcePosition, SourcePosition> {
    #[inline]
    pub unsafe fn top() -> Ptr<Ptr<ContextualVariableScope<CurrentSourcePosition, SourcePosition>>> {
        CONTEXTUAL_VARIABLE_TOP_CURRENT_SOURCE_POSITION.p()
    }
}

impl ContextualVariableDiagnosticsFiles {
    #[inline]
    pub unsafe fn top() -> Ptr<Ptr<ContextualVariableScopeDiagnosticsFiles>> {
        CONTEXTUAL_VARIABLE_TOP_DIAGNOSTICS_FILES.p()
    }
}

impl ContextualVariable<GlobalContext, GlobalContext> {
    #[inline]
    pub unsafe fn top() -> Ptr<Ptr<ContextualVariableScope<GlobalContext, GlobalContext>>> {
        CONTEXTUAL_VARIABLE_TOP_GLOBAL_CONTEXT.p()
    }
}

impl ContextualVariable<CurrentCallable, Ptr<Callable>> {
    #[inline]
    pub unsafe fn top() -> Ptr<Ptr<ContextualVariableScope<CurrentCallable, Ptr<Callable>>>> {
        CONTEXTUAL_VARIABLE_TOP_CURRENT_CALLABLE.p()
    }
}

impl ContextualVariable<CurrentFileStreams, Ptr<PerFileStreams>> {
    #[inline]
    pub unsafe fn top() -> Ptr<Ptr<ContextualVariableScope<CurrentFileStreams, Ptr<PerFileStreams>>>> {
        CONTEXTUAL_VARIABLE_TOP_CURRENT_FILE_STREAMS.p()
    }
}

impl ContextualVariable<CurrentReturnValue, OptionalVisitResult> {
    #[inline]
    pub unsafe fn top() -> Ptr<Ptr<ContextualVariableScope<CurrentReturnValue, OptionalVisitResult>>> {
        CONTEXTUAL_VARIABLE_TOP_CURRENT_RETURN_VALUE.p()
    }
}

impl ContextualVariable<LabelBindingsManager, BindingsManager<LocalLabel>> {
    #[inline]
    pub unsafe fn top() -> Ptr<Ptr<ContextualVariableScope<LabelBindingsManager, BindingsManager<LocalLabel>>>> {
        CONTEXTUAL_VARIABLE_TOP_LABEL_BINDINGS_MANAGER.p()
    }
}

impl ContextualVariable<ValueBindingsManager, BindingsManager<LocalValue>> {
    #[inline]
    pub unsafe fn top() -> Ptr<Ptr<ContextualVariableScope<ValueBindingsManager, BindingsManager<LocalValue>>>> {
        CONTEXTUAL_VARIABLE_TOP_VALUE_BINDINGS_MANAGER.p()
    }
}

impl ContextualVariable<KytheData, KytheData> {
    #[inline]
    pub unsafe fn top() -> Ptr<Ptr<ContextualVariableScope<KytheData, KytheData>>> {
        CONTEXTUAL_VARIABLE_TOP_KYTHE_DATA.p()
    }
}

impl ContextualVariable<LanguageServerData, LanguageServerData> {
    #[inline]
    pub unsafe fn top() -> Ptr<Ptr<ContextualVariableScope<LanguageServerData, LanguageServerData>>> {
        CONTEXTUAL_VARIABLE_TOP_LANGUAGE_SERVER_DATA.p()
    }
}

impl ContextualVariable<Logger, Logger> {
    #[inline]
    pub unsafe fn top() -> Ptr<Ptr<ContextualVariableScope<Logger, Logger>>> { CONTEXTUAL_VARIABLE_TOP_LOGGER.p() }
}

impl ContextualVariable<RustBorder, RustBorder> {
    #[inline]
    pub unsafe fn top() -> Ptr<Ptr<ContextualVariableScope<RustBorder, RustBorder>>> {
        CONTEXTUAL_VARIABLE_TOP_RUST_BORDER.p()
    }
}

impl ContextualVariable<SourceFileMap, SourceFileMap> {
    #[inline]
    pub unsafe fn top() -> Ptr<Ptr<ContextualVariableScope<SourceFileMap, SourceFileMap>>> {
        CONTEXTUAL_VARIABLE_TOP_SOURCE_FILE_MAP.p()
    }
}

impl ContextualVariable<TargetArchitecture, TargetArchitecture> {
    #[inline]
    pub unsafe fn top() -> Ptr<Ptr<ContextualVariableScope<TargetArchitecture, TargetArchitecture>>> {
        CONTEXTUAL_VARIABLE_TOP_TARGET_ARCHITECTURE.p()
    }
}

impl ContextualVariableTorqueFileList {
    #[inline]
    pub unsafe fn top() -> Ptr<Ptr<ContextualVariableScopeTorqueFileList>> {
        CONTEXTUAL_VARIABLE_TOP_TORQUE_FILE_LIST.p()
    }
}

impl ContextualVariableTorqueMessages {
    #[inline]
    pub unsafe fn top() -> Ptr<Ptr<ContextualVariableScopeTorqueMessages>> {
        CONTEXTUAL_VARIABLE_TOP_TORQUE_MESSAGES.p()
    }
}

impl ContextualVariable<TypeOracle, TypeOracle> {
    #[inline]
    pub unsafe fn top() -> Ptr<Ptr<ContextualVariableScope<TypeOracle, TypeOracle>>> {
        CONTEXTUAL_VARIABLE_TOP_TYPE_ORACLE.p()
    }
}
