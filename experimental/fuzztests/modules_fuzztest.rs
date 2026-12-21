// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/fuzztests/modules-fuzztest.cc

use std::ptr;
use crate::include::v8_callbacks::ModuleImportPhase;
use crate::include::v8_container::Array;
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_data::{Data, FixedArray};
use crate::include::v8_exception::{Exception, TryCatch};
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_internal::KB;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, LocalVector, MaybeLocal};
use crate::include::v8_maybe::NewWithZone;
use crate::include::v8_message::{Message, ScriptOrigin};
use crate::include::v8_object::{NONE, Object, SideEffectType};
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_primitive::{Boolean, Integer, Name, NewStringType, Number, String, Utf8Value, null, undefined};
use crate::include::v8_promise::{Promise, PromiseResolver};
use crate::include::v8_script::{Module, ModuleStatus, NoCacheReason, Script, ScriptCompiler, ScriptCompilerSource};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, ObjectTemplate};
use crate::include::v8_value::Value;
use crate::lib::absl::strings::internal::str_format::arg::AbslStringify;
use crate::lib::absl::strings::str_format::FormatSink;
use crate::lib::initializer_list::initializer_list;
use crate::lib::list::{ListElementOfImplCorpusType, list};
use crate::lib::map::{MapExportSnapshot, MapModuleStringBasicString, eq, ne, ne_tree_const_iterator};
use crate::lib::memory::allocator;
use crate::lib::optional::optional_2;
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::span::span;
use crate::lib::sstream::ostringstream;
use crate::lib::string::{
    add_str, add_str_copy, add_string, add_string_copy, add_string_string, add_string_string_copy, eq_str, string,
};
use crate::lib::tree::{TreeNodeExportSnapshot, TreeNodeModule};
use crate::lib::tuple::{TupleAggregateOfImpl, TupleU8ListU8};
use crate::lib::utility::pair;
use crate::lib::vector::{VectorStringLocal, vector};
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, check_eq, unreachable, v8_fatal};
use crate::src::base::macros::{Use, use_, use_2};
use crate::src::base::platform::platform::Stack;
use crate::src::execution::isolate;
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::flags::save_flags::SaveFlags;
use crate::src::objects::module;
use crate::src::objects::casting::cast;
use crate::src::objects::cell::Cell;
use crate::src::objects::heap_object::is_js_module_namespace;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::is_undefined;
use crate::src::objects::tagged::Tagged;
use crate::src::objects::union::Union;
use crate::test_::unittests::copies::lib::tuple::{
    TupleElementOfImplCorpusTypeU8, TupleModuleGraphSpec, TupleU8ElementOfImplCorpusType, TupleU8Tuple,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::AggregateOfImplU8InRangeImplSourceModuleSpec;
use crate::test_::unittests::test_utils::{CountersMode, WithDefaultPlatformMixin, WithIsolateMixin, WithIsolateScopeMixin};
use crate::third_party::fuzztest::src::fuzztest::domain_core::{
    arbitrary, element_of, in_range, struct_of_driver_action_spec, struct_of_edge_spec, struct_of_module_graph_spec,
    struct_of_source_module_spec, struct_of_stmt_spec, struct_of_then_export_spec, vector_of,
    vector_of_synthetic_module_kind,
};
use crate::third_party::fuzztest::src::fuzztest::googletest_fixture_adapter::{
    GoogleTestFixtureAdapter, GoogleTestFixtureAdapterVtable,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplDriverActionKind, AggregateOfImplDriverActionSpec, AggregateOfImplOpKind, AggregateOfImplU8,
    AggregateOfImplU8ArbitraryImpl,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::ArbitraryImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    ContainerOfImplBaseDriverActionSpec, ContainerOfImplBaseEdgeSpec, ContainerOfImplBaseOpKind,
    ContainerOfImplBaseSyntheticModuleKind, ContainerOfImplBaseU8InRangeImpl, SequenceContainerOfImplDriverActionSpec,
    SequenceContainerOfImplEdgeSpec, SequenceContainerOfImplSourceModuleSpec, SequenceContainerOfImplStmtSpec,
    SequenceContainerOfImplSyntheticModuleKind,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::fixture_driver::{PerFuzzTestFixture, PerFuzzTestFixtureVtable};
use crate::third_party::fuzztest::src::fuzztest::internal::registration::{
    DefaultRegistrationBase1, Registration, RegistrationDefaultRegistrationBase, RegistrationWithDomainsBase,
    get_registration_with_fixture,
};
use crate::third_party::fuzztest::src::fuzztest::internal::registry::RegistrationToken;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{Test, TestSetupShouldBeSpelledSetUp};
use crate::third_party::libc__::src::src::string::to_string_usize;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

/// Provide operator<< and AbslStringify for domain structs that implement
/// Print(std::ostream&), matching test/unittests/wasm/*-fuzztest.cc.
pub unsafe fn print_driver_action_spec(os: Ptr<ostream>, t: Ptr<DriverActionSpec>) -> Ptr<ostream> {
    t.print(os);
    os
}

pub unsafe fn print_source_module_spec(os: Ptr<ostream>, t: Ptr<SourceModuleSpec>) -> Ptr<ostream> {
    t.print(os);
    os
}

pub unsafe fn absl_stringify_driver_action_spec(sink: Ptr<FormatSink>, t: Ptr<DriverActionSpec>) {
    rt::object!(os = ostringstream::construct());
    t.print(os.cast());
    rt::object!(string, t_2 = os.str());
    sink.append(t_2.to_basic_string_view());
}

pub unsafe fn absl_stringify_edge_spec(sink: Ptr<FormatSink>, t: Ptr<EdgeSpec>) {
    rt::object!(os = ostringstream::construct());
    t.print(os.cast());
    rt::object!(string, t_2 = os.str());
    sink.append(t_2.to_basic_string_view());
}

pub unsafe fn absl_stringify_module_graph_spec(sink: Ptr<FormatSink>, t: Ptr<ModuleGraphSpec>) {
    rt::object!(os = ostringstream::construct());
    t.print(os.cast());
    rt::object!(string, t_2 = os.str());
    sink.append(t_2.to_basic_string_view());
}

pub unsafe fn absl_stringify_source_module_spec(sink: Ptr<FormatSink>, t: Ptr<SourceModuleSpec>) {
    rt::object!(os = ostringstream::construct());
    t.print(os.cast());
    rt::object!(string, t_2 = os.str());
    sink.append(t_2.to_basic_string_view());
}

pub unsafe fn absl_stringify_stmt_spec(sink: Ptr<FormatSink>, t: Ptr<StmtSpec>) {
    rt::object!(os = ostringstream::construct());
    t.print(os.cast());
    rt::object!(string, t_2 = os.str());
    sink.append(t_2.to_basic_string_view());
}

pub unsafe fn absl_stringify_then_export_spec(sink: Ptr<FormatSink>, t: Ptr<ThenExportSpec>) {
    rt::object!(os = ostringstream::construct());
    t.print(os.cast());
    rt::object!(string, t_2 = os.str());
    sink.append(t_2.to_basic_string_view());
}

rt::forward!(Ptr<FormatSink> as AbslStringify<DriverActionSpec>: absl_stringify(sink: Self, t: Ptr<DriverActionSpec>) = absl_stringify_driver_action_spec);
rt::forward!(Ptr<FormatSink> as AbslStringify<EdgeSpec>: absl_stringify(sink: Self, t: Ptr<EdgeSpec>) = absl_stringify_edge_spec);
rt::forward!(Ptr<FormatSink> as AbslStringify<ModuleGraphSpec>: absl_stringify(sink: Self, t: Ptr<ModuleGraphSpec>) = absl_stringify_module_graph_spec);
rt::forward!(Ptr<FormatSink> as AbslStringify<SourceModuleSpec>: absl_stringify(sink: Self, t: Ptr<SourceModuleSpec>) = absl_stringify_source_module_spec);
rt::forward!(Ptr<FormatSink> as AbslStringify<StmtSpec>: absl_stringify(sink: Self, t: Ptr<StmtSpec>) = absl_stringify_stmt_spec);
rt::forward!(Ptr<FormatSink> as AbslStringify<ThenExportSpec>: absl_stringify(sink: Self, t: Ptr<ThenExportSpec>) = absl_stringify_then_export_spec);

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EdgeKind {
    StaticNamed,
    StaticLet,
    StaticDefault,
    StaticNamespace,
    StaticDefaultAndNamespace,
    StaticDefaultAndNamed,
    StaticEmpty,
    StaticQuoted,
    StaticBare,
    DeferNamespace,
    SourceStatic,
    ExportStar,
    ExportNamed,
    ExportNamespace,
    ExportMissing,
    ExportCircular,
}

impl EdgeKind {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::ExportCircular as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub unsafe fn edge_kind_name(kind: EdgeKind) -> Ptr<i8> {
    match kind {
        EdgeKind::StaticNamed => c"import{val}".p(),
        EdgeKind::StaticLet => c"import{l_val}".p(),
        EdgeKind::StaticDefault => c"import def".p(),
        EdgeKind::StaticNamespace => c"import*as ns".p(),
        EdgeKind::StaticDefaultAndNamespace => c"import def,*as ns".p(),
        EdgeKind::StaticDefaultAndNamed => c"import def,{val}".p(),
        EdgeKind::StaticEmpty => c"import{}".p(),
        EdgeKind::StaticQuoted => c"import{'quoted name'}".p(),
        EdgeKind::StaticBare => c"import".p(),
        EdgeKind::DeferNamespace => c"import defer*as ns".p(),
        EdgeKind::SourceStatic => c"import source".p(),
        EdgeKind::ExportStar => c"export*".p(),
        EdgeKind::ExportNamed => c"export{val}".p(),
        EdgeKind::ExportNamespace => c"export*as ns".p(),
        EdgeKind::ExportMissing => c"export{missing}".p(),
        EdgeKind::ExportCircular => c"export{circular_x}".p(),
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EdgeSpec {
    pub target: u8,
    pub kind: EdgeKind,
}

impl EdgeSpec {
    #[inline]
    pub unsafe fn print(&self, os: Ptr<ostream>) {
        print_str(print_str(os, edge_kind_name(self.kind)), c"->".p()).shl_i32(self.target as i32);
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DefaultExportKind {
    Function,
    Class,
    AsyncFunction,
    Generator,
    IIFE,
    ConditionalThrowIIFE,
    AliasFn,
    ObjectLiteral,
}

impl DefaultExportKind {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::ObjectLiteral as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ExtraExportFlags {
    NoExtraExports = 0,
    ExtraQuotedNames = 1 << 0,
    ExtraHoistedAndClass = 1 << 1,
    ExtraAsyncAndGenerator = 1 << 2,
    ExtraLateLetAndDestructuring = 1 << 3,
    OmitBaseValExports = 1 << 4,
}

/// Orthogonal control-flow / scope wrapper around statements in a module body.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WrapperKind {
    None,
    TryCatch,
    TryFinally,
    TryCatchFinally,
    Using,
    AwaitUsing,
    Microtask,
    ForAwait,
    OptimizedFn,
    StaticBlock,
    Eval,
    PrepareStackTrace,
    ObjectProtoThen,
    PromiseThenPatch,
}

impl WrapperKind {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::PromiseThenPatch as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub unsafe fn wrapper_kind_name(kind: WrapperKind) -> Ptr<i8> {
    match kind {
        WrapperKind::None => c"bare".p(),
        WrapperKind::TryCatch => c"try_catch".p(),
        WrapperKind::TryFinally => c"try_finally".p(),
        WrapperKind::TryCatchFinally => c"try_catch_finally".p(),
        WrapperKind::Using => c"using".p(),
        WrapperKind::AwaitUsing => c"await_using".p(),
        WrapperKind::Microtask => c"microtask".p(),
        WrapperKind::ForAwait => c"for_await".p(),
        WrapperKind::OptimizedFn => c"opt_fn".p(),
        WrapperKind::StaticBlock => c"static_block".p(),
        WrapperKind::Eval => c"eval".p(),
        WrapperKind::PrepareStackTrace => c"prepare_stack_trace".p(),
        WrapperKind::ObjectProtoThen => c"object_proto_then".p(),
        WrapperKind::PromiseThenPatch => c"promise_then_patch".p(),
    }
}

/// Orthogonal atomic operations that can be placed inside any wrapper, handler,
/// disposer, or thenable export.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OpKind {
    Nop,
    AwaitZero,
    AwaitPromiseResolve,
    AwaitPromiseReject,
    AwaitPending,
    AwaitResumable,
    AwaitThenable,
    AwaitDynamicImport,
    AwaitDynamicImportDefer,
    ThrowError,
    ThrowDefaultFlag,
    Terminate,
    StackOverflow,
    DynamicImport,
    DynamicImportDefer,
    DynamicImportSource,
    BadDynamicImport,
    NsGetVal,
    NsReflectAndKeys,
    NsMutateAndIntegrity,
    NsSpreadAndProxy,
    ImportMeta,
    TriggerGC,
}

impl OpKind {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::TriggerGC as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub unsafe fn op_kind_name(kind: OpKind) -> Ptr<i8> {
    match kind {
        OpKind::Nop => c"nop".p(),
        OpKind::AwaitZero => c"await_0".p(),
        OpKind::AwaitPromiseResolve => c"await_resolve".p(),
        OpKind::AwaitPromiseReject => c"await_reject".p(),
        OpKind::AwaitPending => c"await_pending".p(),
        OpKind::AwaitResumable => c"await_resumable".p(),
        OpKind::AwaitThenable => c"await_thenable".p(),
        OpKind::AwaitDynamicImport => c"await_import".p(),
        OpKind::AwaitDynamicImportDefer => c"await_import_defer".p(),
        OpKind::ThrowError => c"throw".p(),
        OpKind::ThrowDefaultFlag => c"throw_default_flag".p(),
        OpKind::Terminate => c"terminate".p(),
        OpKind::StackOverflow => c"stack_overflow".p(),
        OpKind::DynamicImport => c"import()".p(),
        OpKind::DynamicImportDefer => c"import.defer()".p(),
        OpKind::DynamicImportSource => c"import.source()".p(),
        OpKind::BadDynamicImport => c"bad_import()".p(),
        OpKind::NsGetVal => c"ns.val".p(),
        OpKind::NsReflectAndKeys => c"ns_keys".p(),
        OpKind::NsMutateAndIntegrity => c"ns_mutate".p(),
        OpKind::NsSpreadAndProxy => c"ns_proxy".p(),
        OpKind::ImportMeta => c"import.meta".p(),
        OpKind::TriggerGC => c"gc()".p(),
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StmtSpec {
    pub wrapper: WrapperKind,
    pub primary_op: OpKind,
    pub secondary_op: OpKind,
    pub target: u8,
}

impl StmtSpec {
    #[inline]
    pub unsafe fn print(&self, os: Ptr<ostream>) {
        print_str(
            print_str(
                print_str(
                    print_str(
                        print_str(
                            print_str(print_str(os, wrapper_kind_name(self.wrapper)), c"(".p()),
                            op_kind_name(self.primary_op),
                        ),
                        c", ".p(),
                    ),
                    op_kind_name(self.secondary_op),
                ),
                c", tgt=".p(),
            )
            .shl_i32(self.target as i32),
            c")".p(),
        );
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ThenSettleKind {
    None,
    Resolve,
    Reject,
    AsyncResolve,
}

impl ThenSettleKind {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::AsyncResolve as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThenExportSpec {
    pub settle: ThenSettleKind,
    pub side_effect: OpKind,
    pub target: u8,
}

impl ThenExportSpec {
    #[inline]
    pub unsafe fn print(&self, os: Ptr<ostream>) {
        if matches!(self.settle, ThenSettleKind::None) {
            print_str(os, c"no_then".p());
            return;
        }
        print_str(
            print_str(
                print_str(
                    print_str(print_str(os, c"then(settle=".p()).shl_i32(self.settle as i32), c", op=".p()),
                    op_kind_name(self.side_effect),
                ),
                c", tgt=".p(),
            )
            .shl_i32(self.target as i32),
            c")".p(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceModuleSpec {
    pub edges: vector<EdgeSpec, allocator<EdgeSpec>>,
    pub default_export: DefaultExportKind,
    pub extra_export_flags: u8,
    pub then_export: ThenExportSpec,
    pub statements: vector<StmtSpec, allocator<StmtSpec>>,
}

impl SourceModuleSpec {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            edges: vector::new_move(other.edges.p()),
            default_export: other.default_export,
            extra_export_flags: other.extra_export_flags,
            then_export: other.then_export,
            statements: vector::new_move(other.statements.p()),
        }
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.edges.assign_move(other.edges.p());
        self.m().default_export = other.default_export;
        self.m().extra_export_flags = other.extra_export_flags;
        self.m().then_export = other.then_export;
        self.statements.assign_move(other.statements.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.statements.destroy();
        self.edges.destroy();
    }
}

rt::forward!(SourceModuleSpec as NewWithZone<Ptr<SourceModuleSpec>, false, (), (), (), false>: new(other: Ptr<SourceModuleSpec>) -> Self = Self::new_move);

impl SourceModuleSpec {
    #[inline]
    pub unsafe fn print(&self, os: Ptr<ostream>) {
        print_str(os, c"Mod{edges=[".p());
        let mut i: usize = 0;
        while i < self.edges.size() {
            if i > 0 {
                print_str(os, c", ".p());
            }
            self.edges.index(i).print(os);
            i += 1;
        }
        print_str(
            print_str(print_str(os, c"], def=".p()).shl_i32(self.default_export as i32), c", extra=".p())
                .shl_i32(self.extra_export_flags as i32),
            c", ".p(),
        );
        self.then_export.print(os);
        print_str(os, c", stmts=[".p());
        let mut i: usize = 0;
        while i < self.statements.size() {
            if i > 0 {
                print_str(os, c", ".p());
            }
            self.statements.index(i).print(os);
            i += 1;
        }
        print_str(os, c"]}".p());
    }
}

impl rt::Destroy for SourceModuleSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut SourceModuleSpec) { SourceModuleSpec::destroy(&*this) }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SyntheticModuleKind {
    Fulfill,
    Throw,
    Terminate,
    ReentrantDeferAccess,
}

impl SyntheticModuleKind {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::ReentrantDeferAccess as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DriverActionKind {
    Instantiate,
    Evaluate,
    EvaluateForImportDefer,
    EvaluateWithMicrotaskTerminate,
    GetNamespaceAndAccess,
    GetDeferNamespaceAndAccess,
    GetDeferNamespaceAndAccessWithTerminate,
    DynamicImportJS,
    DynamicImportDeferJS,
    DynamicImportSourceJS,
    ResumeTla,
    DrainMicrotasks,
    CheckStalledTlaAndGC,
}

impl DriverActionKind {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::CheckStalledTlaAndGC as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub unsafe fn driver_action_kind_name(kind: DriverActionKind) -> Ptr<i8> {
    match kind {
        DriverActionKind::Instantiate => c"Instantiate".p(),
        DriverActionKind::Evaluate => c"Evaluate".p(),
        DriverActionKind::EvaluateForImportDefer => c"EvaluateForImportDefer".p(),
        DriverActionKind::EvaluateWithMicrotaskTerminate => c"EvaluateWithMicrotaskTerminate".p(),
        DriverActionKind::GetNamespaceAndAccess => c"GetNamespaceAndAccess".p(),
        DriverActionKind::GetDeferNamespaceAndAccess => c"GetDeferNamespaceAndAccess".p(),
        DriverActionKind::GetDeferNamespaceAndAccessWithTerminate => c"GetDeferNamespaceAndAccessWithTerminate".p(),
        DriverActionKind::DynamicImportJS => c"DynamicImportJS".p(),
        DriverActionKind::DynamicImportDeferJS => c"DynamicImportDeferJS".p(),
        DriverActionKind::DynamicImportSourceJS => c"DynamicImportSourceJS".p(),
        DriverActionKind::ResumeTla => c"ResumeTla".p(),
        DriverActionKind::DrainMicrotasks => c"DrainMicrotasks".p(),
        DriverActionKind::CheckStalledTlaAndGC => c"CheckStalledTlaAndGC".p(),
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DriverActionSpec {
    pub kind: DriverActionKind,
    pub target: u8,
}

impl DriverActionSpec {
    #[inline]
    pub unsafe fn print(&self, os: Ptr<ostream>) {
        print_str(
            print_str(print_str(os, driver_action_kind_name(self.kind)), c"(".p()).shl_i32(self.target as i32),
            c")".p(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleGraphSpec {
    pub source_modules: vector<SourceModuleSpec, allocator<SourceModuleSpec>>,
    pub synthetic_modules: vector<SyntheticModuleKind, allocator<SyntheticModuleKind>>,
    pub actions: vector<DriverActionSpec, allocator<DriverActionSpec>>,
}

impl ModuleGraphSpec {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            source_modules: vector::new_move(other.source_modules.p()),
            synthetic_modules: vector::new_move(other.synthetic_modules.p()),
            actions: vector::new_move(other.actions.p()),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.actions.destroy();
        self.synthetic_modules.destroy();
        self.source_modules.destroy_2();
    }
}

rt::forward!(ModuleGraphSpec as NewWithZone<Ptr<ModuleGraphSpec>, false, (), (), (), false>: new(other: Ptr<ModuleGraphSpec>) -> Self = Self::new_move);

impl ModuleGraphSpec {
    #[inline]
    pub unsafe fn print(&self, os: Ptr<ostream>) {
        print_str(os, c"ModuleGraphSpec{\n".p());
        let mut i: usize = 0;
        while i < self.source_modules.size() {
            print_str(
                print_source_module_spec(
                    print_str(print_str(os, c"  ./m".p()).shl_usize(i), c".mjs: ".p()),
                    self.source_modules.index(i),
                ),
                c"\n".p(),
            );
            i += 1;
        }
        let mut i: usize = 0;
        while i < self.synthetic_modules.size() {
            print_str(
                print_str(print_str(os, c"  ./s".p()).shl_usize(i), c".syn: kind=".p())
                    .shl_i32(*self.synthetic_modules.index(i) as i32),
                c"\n".p(),
            );
            i += 1;
        }
        print_str(os, c"  actions: [".p());
        let mut i: usize = 0;
        while i < self.actions.size() {
            if i > 0 {
                print_str(os, c", ".p());
            }
            print_driver_action_spec(os, self.actions.index(i));
            i += 1;
        }
        print_str(os, c"]\n}".p());
    }
}

impl rt::Destroy for ModuleGraphSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut ModuleGraphSpec) { ModuleGraphSpec::destroy(&*this) }
}

/// Enable required harmony flags before TestWithIsolate initializes the Isolate
/// so Genesis registers the corresponding intrinsics on the context.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithModuleFeatureFlagsMixin {
    pub base: Test,
    pub save_flags: SaveFlags,
}

rt::derives!(WithModuleFeatureFlagsMixin, base: Test);

impl WithModuleFeatureFlagsMixin {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(WITH_MODULE_FEATURE_FLAGS_MIXIN_VTABLE));
        self.save_flags.destroy();
        Test::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WITH_MODULE_FEATURE_FLAGS_MIXIN_VTABLE));
        self.save_flags.construct();
        V8_FLAGS.js_defer_import_eval.set(true);
        V8_FLAGS.js_source_phase_imports.set(true);
        V8_FLAGS.expose_gc.set(true);
        V8_FLAGS.allow_natives_syntax.set(true);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithModuleFeatureFlagsMixinVtable {
    pub destroy: unsafe fn(*mut WithModuleFeatureFlagsMixin),
    pub delete: unsafe fn(*mut WithModuleFeatureFlagsMixin),
    pub set_up: unsafe fn(*mut WithModuleFeatureFlagsMixin),
    pub tear_down: unsafe fn(*mut WithModuleFeatureFlagsMixin),
    pub test_body: unsafe fn(*mut WithModuleFeatureFlagsMixin),
    pub setup: unsafe fn(*mut WithModuleFeatureFlagsMixin) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WITH_MODULE_FEATURE_FLAGS_MIXIN_VTABLE: rt::Const<(rt::VTable<WithModuleFeatureFlagsMixinVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WithModuleFeatureFlagsMixinVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleGraphTest {
    pub base: WithIsolateScopeMixin<
        WithIsolateMixin<WithDefaultPlatformMixin<WithModuleFeatureFlagsMixin>, { CountersMode::NoCounters as u32 }>,
    >,
    pub allow_terminate: bool,
    pub dynamic_import_count: i32,
    pub module_names: vector<string, allocator<string>>,
    pub module_map: MapModuleStringBasicString,
    pub export_snapshots: MapExportSnapshot,
}

rt::derives!(ModuleGraphTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithDefaultPlatformMixin<WithModuleFeatureFlagsMixin>, { CountersMode::NoCounters as u32 }>>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExportSnapshot {
    pub num_elements: i32,
    pub has_eval_ns: bool,
    pub has_defer_ns: bool,
}

impl ExportSnapshot {
    #[inline]
    pub unsafe fn finalized(self) -> bool { self.has_eval_ns || self.has_defer_ns }
}

impl ModuleGraphTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<
            WithIsolateMixin<
                WithDefaultPlatformMixin<WithModuleFeatureFlagsMixin>,
                { CountersMode::NoCounters as u32 },
            >,
        >::construct_test_with_module_feature_flags_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MODULE_GRAPH_TEST_VTABLE));
        self.m().allow_terminate = false;
        self.m().dynamic_import_count = 0;
        self.m().module_names = vector::<string, allocator<string>>::new();
        self.module_map.construct();
        self.export_snapshots.construct();
        // Centipede has a default stack limit of 128kB. Lower V8's stack limit so
        // stack overflows are caught by V8's stack guard before Centipede crashes.
        self.isolate().set_stack_limit(Stack::get_stack_start().to_usize().wrapping_sub((100 * KB) as usize));
        self.isolate()
            .set_host_import_module_dynamically_callback(Some(Self::host_import_module_dynamically_callback_plain));
        self.isolate().set_host_import_module_with_phase_dynamically_callback(Some(
            Self::host_import_module_with_phase_dynamically_callback_plain,
        ));
        self.isolate().set_host_initialize_import_meta_object_callback(Some(
            Self::host_initialize_import_meta_object_callback_plain,
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MODULE_GRAPH_TEST_VTABLE));
        self.module_map.clear();
        if *ACTIVE_INSTANCE.p() == self.p() {
            *ACTIVE_INSTANCE.p().m() = Ptr::null();
        }
        self.export_snapshots.destroy();
        self.module_map.destroy();
        self.module_names.destroy_2();
        WithIsolateScopeMixin::<
            WithIsolateMixin<
                WithDefaultPlatformMixin<WithModuleFeatureFlagsMixin>,
                { CountersMode::NoCounters as u32 },
            >,
        >::destroy_test_with_module_feature_flags_mixin(self);
    }

    pub unsafe fn fuzz_module_graph_plain(p0: *mut Self, p1: *const ModuleGraphSpec) {
        (*p0).fuzz_module_graph(Ptr::new(p1))
    }

    pub const MAX_DYNAMIC_IMPORTS_PER_ITERATION: i32 = 16;

    #[inline]
    pub unsafe fn target_name(&self, ret: Ptr<string>, idx: u8) {
        if self.module_names.empty() {
            *ret.m() = string::with_value(c"./m0.mjs".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        *ret.m() = string::new_copy(self.module_names.index(rt::rem(idx as usize, self.module_names.size())));
    }

    #[inline]
    pub unsafe fn source_target_name(&self, ret: Ptr<string>, idx: u8, num_source: usize) {
        if num_source == 0 {
            *ret.m() = string::with_value(c"./m0.mjs".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        rt::temp!(t, string);
        to_string_usize(t.p().raw(), idx as usize % num_source);
        rt::object!(string, t_2 = add_str(c"./m".p(), t.live()));
        add_string(ret, t_2, c".mjs".p());
    }

    #[inline]
    pub unsafe fn has_unsupported_import_attributes(
        isolate: Ptr<Isolate>,
        import_attributes: Local<FixedArray>,
    ) -> bool {
        if import_attributes.base.is_empty() || import_attributes.length() == 0 {
            return false;
        }
        rt::object!(key = Utf8Value::construct(isolate, import_attributes.get(0).as_value()));
        rt::object!(val = Utf8Value::construct(isolate, import_attributes.get(1).as_value()));
        rt::temp!(t, string);
        (!(*key).deref_mut().is_null()
            && !eq_str(
                {
                    *t.p().m() = string::with_value((*key).deref_mut(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                c"type".p(),
            ))
            || (!(*val).deref_mut().is_null() && {
                rt::scoped!(string, t_2 = string::with_value((*val).deref_mut(), rt::zeroed!(allocator<i8>)));
                !eq_str(t_2.p(), c"json".p())
            })
    }

    #[inline]
    pub unsafe fn terminate_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
        if !(*ACTIVE_INSTANCE.p()).is_null() && (*ACTIVE_INSTANCE.p()).allow_terminate {
            info.get_isolate().cast::<isolate::Isolate>().terminate_execution();
        }
    }

    pub unsafe fn terminate_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::terminate_callback(Ptr::new(p0))
    }

    pub unsafe fn host_initialize_import_meta_object_callback_plain(p0: usize, p1: usize, p2: usize) {
        Self::host_initialize_import_meta_object_callback(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn host_import_module_dynamically_callback_plain(
        p0: usize,
        p1: usize,
        p2: usize,
        p3: usize,
        p4: usize,
    ) -> MaybeLocal<Promise> {
        Self::host_import_module_dynamically_callback(
            rt::same_bytes(p0),
            rt::same_bytes(p1),
            rt::same_bytes(p2),
            rt::same_bytes(p3),
            rt::same_bytes(p4),
        )
    }

    pub unsafe fn host_import_module_with_phase_dynamically_callback_plain(
        p0: usize,
        p1: usize,
        p2: usize,
        p3: usize,
        p4: i32,
        p5: usize,
    ) -> MaybeLocal<Promise> {
        Self::host_import_module_with_phase_dynamically_callback(
            rt::same_bytes(p0),
            rt::same_bytes(p1),
            rt::same_bytes(p2),
            rt::same_bytes(p3),
            ModuleImportPhase::from_raw(p4),
            rt::same_bytes(p5),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleGraphTestVtable {
    pub destroy: unsafe fn(*mut ModuleGraphTest),
    pub delete: unsafe fn(*mut ModuleGraphTest),
    pub set_up: unsafe fn(*mut ModuleGraphTest),
    pub tear_down: unsafe fn(*mut ModuleGraphTest),
    pub test_body: unsafe fn(*mut ModuleGraphTest),
    pub setup: unsafe fn(*mut ModuleGraphTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MODULE_GRAPH_TEST_VTABLE: rt::Const<(rt::VTable<ModuleGraphTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ModuleGraphTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

pub static ACTIVE_INSTANCE: rt::Global<Ptr<ModuleGraphTest>> = rt::Global::new(Ptr::null());

impl ModuleGraphTest {
    pub unsafe fn resolve_module_callback(
        context: Local<Context>,
        specifier: Local<String>,
        import_attributes: Local<FixedArray>,
        referrer: Local<Module>,
    ) -> MaybeLocal<Module> {
        let isolate = Isolate::get_current();
        if (*ACTIVE_INSTANCE.p()).is_null() {
            isolate.throw_error::<19, 19>(Ptr::new(rt::literal(b"No active instance\0")));
            return MaybeLocal::new();
        }
        if Self::has_unsupported_import_attributes(isolate, import_attributes) {
            isolate.throw_error::<29, 29>(Ptr::new(rt::literal(b"Unsupported import attribute\0")));
            return MaybeLocal::new();
        }
        rt::object!(spec_utf8 = Utf8Value::construct(isolate, Local::from_local(specifier)));
        rt::scoped!(
            string,
            key = string::with_value(
                if !(*spec_utf8).deref_mut().is_null() {
                    (*spec_utf8).deref_mut()
                } else {
                    Ptr::new(rt::EMPTY.as_ptr())
                },
                rt::zeroed!(allocator<i8>)
            )
        );
        let it = (*ACTIVE_INSTANCE.p()).module_map.find_mut(key.p());
        if eq(it, (*ACTIVE_INSTANCE.p()).module_map.end_mut()) {
            isolate.throw_error::<17, 17>(Ptr::new(rt::literal(b"Module not found\0")));
            return MaybeLocal::new();
        }
        MaybeLocal::from_local(it.second.get(isolate))
    }

    pub unsafe fn resolve_module_callback_plain(p0: usize, p1: usize, p2: usize, p3: usize) -> MaybeLocal<Module> {
        Self::resolve_module_callback(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn resolve_module_source_callback(
        context: Local<Context>,
        specifier: Local<String>,
        import_attributes: Local<FixedArray>,
        referrer: Local<Module>,
    ) -> MaybeLocal<Object> {
        let isolate = Isolate::get_current();
        if (*ACTIVE_INSTANCE.p()).is_null() || Self::has_unsupported_import_attributes(isolate, import_attributes) {
            isolate.throw_error::<29, 29>(Ptr::new(rt::literal(b"Unsupported import attribute\0")));
            return MaybeLocal::new();
        }
        rt::object!(spec_utf8 = Utf8Value::construct(isolate, Local::from_local(specifier)));
        rt::scoped!(
            string,
            key = string::with_value(
                if !(*spec_utf8).deref_mut().is_null() {
                    (*spec_utf8).deref_mut()
                } else {
                    Ptr::new(rt::EMPTY.as_ptr())
                },
                rt::zeroed!(allocator<i8>)
            )
        );
        if key.find_str(c".syn".p(), 0) != usize::MAX
            || eq((*ACTIVE_INSTANCE.p()).module_map.find_mut(key.p()), (*ACTIVE_INSTANCE.p()).module_map.end_mut())
        {
            isolate.throw_exception(Exception::syntax_error(
                String::new_from_utf8_literal_with_type::<27, 27>(
                    isolate,
                    Ptr::new(rt::literal(b"Source phase not supported\0")),
                    NewStringType::Normal,
                ),
                Local::new(),
            ));
            return MaybeLocal::new();
        }
        MaybeLocal::from_local(Object::make(isolate))
    }

    pub unsafe fn resolve_module_source_callback_plain(
        p0: usize,
        p1: usize,
        p2: usize,
        p3: usize,
    ) -> MaybeLocal<Object> {
        Self::resolve_module_source_callback(
            rt::same_bytes(p0),
            rt::same_bytes(p1),
            rt::same_bytes(p2),
            rt::same_bytes(p3),
        )
    }

    pub unsafe fn host_initialize_import_meta_object_callback(
        context: Local<Context>,
        module: Local<Module>,
        meta: Local<Object>,
    ) {
        let isolate = Isolate::get_current();
        let url_key = String::new_from_utf8_literal_with_type::<4, 4>(
            isolate,
            Ptr::new(rt::literal(b"url\0")),
            NewStringType::Normal,
        );
        use_!(Use::new(Ptr::to(&mut meta.create_data_property(
            context,
            Local::<Name>::from_local(url_key),
            module.get_resource_name()
        ))));
    }

    pub unsafe fn module_resolution_success_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
        let isolate = info.get_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = isolate.get_current_context();
        let data = info.data_v2().as_value().as_array_();
        let mut resolver_val = Local::<Value>::new();
        let mut ns_val = Local::<Value>::new();
        if !data.get_u32(context, 0).to_local(resolver_val.p()) || !data.get_u32(context, 1).to_local(ns_val.p()) {
            return;
        }
        use_!(Use::new(Ptr::to(&mut resolver_val.as_promise_resolver().resolve(context, ns_val))));
    }

    pub unsafe fn module_resolution_success_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::module_resolution_success_callback(Ptr::new(p0))
    }

    pub unsafe fn module_resolution_failure_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
        let isolate = info.get_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = isolate.get_current_context();
        let data = info.data_v2().as_value().as_array_();
        let mut resolver_val = Local::<Value>::new();
        if !data.get_u32(context, 0).to_local(resolver_val.p()) {
            return;
        }
        let reason: Local<Value> = if info.length() > 0 { info.index(0) } else { undefined(isolate).as_value() };
        use_!(Use::new(Ptr::to(&mut resolver_val.as_promise_resolver().reject(context, reason))));
    }

    pub unsafe fn module_resolution_failure_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::module_resolution_failure_callback(Ptr::new(p0))
    }

    pub unsafe fn do_dynamic_import_microtask(info: Ptr<FunctionCallbackInfo<Value>>) {
        let isolate = info.get_isolate();
        if (*ACTIVE_INSTANCE.p()).is_null() || isolate.is_execution_terminating() {
            return;
        }
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = isolate.get_current_context();
        let data = info.data_v2().as_value().as_array_();
        let mut spec_val = Local::<Value>::new();
        let mut phase_val = Local::<Value>::new();
        let mut invalid_attrs_val = Local::<Value>::new();
        let mut resolver_val = Local::<Value>::new();
        if !data.get_u32(context, 0).to_local(spec_val.p())
            || !data.get_u32(context, 1).to_local(phase_val.p())
            || !data.get_u32(context, 2).to_local(invalid_attrs_val.p())
            || !data.get_u32(context, 3).to_local(resolver_val.p())
        {
            return;
        }
        let mut resolver = resolver_val.as_promise_resolver();
        let phase = ModuleImportPhase::from_raw(phase_val.as_int32().value());
        let invalid_attrs = invalid_attrs_val.boolean_value(isolate);
        if invalid_attrs {
            use_2!(Use::new(Ptr::to(&mut resolver.reject(
                context,
                Exception::error(
                    String::new_from_utf8_literal_with_type::<29, 29>(
                        isolate,
                        Ptr::new(rt::literal(b"Unsupported import attribute\0")),
                        NewStringType::Normal
                    ),
                    Local::new()
                )
            ))));
            return;
        }
        let i_isolate = isolate.cast::<isolate::Isolate>();
        rt::object!(try_catch = TryCatch::construct(isolate));
        let reject_from_try_catch = {
            let resolver = resolver.p();
            move || {
                if isolate.is_execution_terminating() {
                    i_isolate.terminate_execution();
                } else if try_catch.has_caught() {
                    let exception = try_catch.exception();
                    try_catch.reset();
                    use_!(Use::new(Ptr::to(&mut resolver.reject(context, exception))));
                }
            }
        };
        if matches!(phase, ModuleImportPhase::Source) {
            let mut source_obj = Local::<Object>::new();
            if !Self::resolve_module_source_callback(context, spec_val.as_string(), Local::new(), Local::new())
                .to_local(source_obj.p())
            {
                reject_from_try_catch();
                return;
            }
            use_2!(Use::new(Ptr::to(&mut resolver.resolve(context, Local::<Value>::from_local_object(source_obj)))));
            return;
        }
        let mut root_module = Local::<Module>::new();
        if !Self::resolve_module_callback(context, spec_val.as_string(), Local::new(), Local::new())
            .to_local(root_module.p())
        {
            reject_from_try_catch();
            return;
        }
        if !root_module
            .instantiate_module_2(
                context,
                Some(Self::resolve_module_callback_plain),
                Some(Self::resolve_module_source_callback_plain),
            )
            .from_maybe(Ptr::to(&mut false))
        {
            reject_from_try_catch();
            return;
        }
        let mut maybe_result_promise = MaybeLocal::<Promise>::new();
        if matches!(phase, ModuleImportPhase::Evaluation) {
            maybe_result_promise = root_module.evaluate(context);
        } else if !isolate.is_execution_terminating() {
            maybe_result_promise = root_module.evaluate_for_import_defer(context);
        }
        let mut result_promise = Local::<Promise>::new();
        if !maybe_result_promise.to_local(result_promise.p()) {
            reject_from_try_catch();
            return;
        }
        let module_ns = root_module.get_module_namespace(phase);
        let resolution_data = Array::make(isolate, 2);
        if resolution_data.set_prototype(context, Local::from_local_primitive(null(isolate))).is_nothing()
            || resolution_data.set_u32(context, 0, Local::from_local_promise_resolver(resolver)).is_nothing()
            || resolution_data.set_u32(context, 1, module_ns).is_nothing()
        {
            if isolate.is_execution_terminating() {
                i_isolate.terminate_execution();
            }
            return;
        }
        let mut callback_success = Local::<Function>::new();
        let mut callback_failure = Local::<Function>::new();
        if !Function::make(
            context,
            Some(Self::module_resolution_success_callback_plain),
            Local::from_local_array(resolution_data),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
        )
        .to_local(callback_success.p())
            || !Function::make(
                context,
                Some(Self::module_resolution_failure_callback_plain),
                Local::from_local_array(resolution_data),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
            )
            .to_local(callback_failure.p())
            || result_promise.then_with_on_rejected(context, callback_success, callback_failure).is_empty()
        {
            reject_from_try_catch();
        }
    }

    pub unsafe fn do_dynamic_import_microtask_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::do_dynamic_import_microtask(Ptr::new(p0))
    }

    pub unsafe fn host_import_module_dynamically_callback(
        context: Local<Context>,
        host_defined_options: Local<Data>,
        resource_name: Local<Value>,
        specifier: Local<String>,
        import_attributes: Local<FixedArray>,
    ) -> MaybeLocal<Promise> {
        Self::host_import_module_with_phase_dynamically_callback(
            context,
            host_defined_options,
            resource_name,
            specifier,
            ModuleImportPhase::Evaluation,
            import_attributes,
        )
    }

    pub unsafe fn host_import_module_with_phase_dynamically_callback(
        context: Local<Context>,
        host_defined_options: Local<Data>,
        resource_name: Local<Value>,
        specifier: Local<String>,
        phase: ModuleImportPhase,
        import_attributes: Local<FixedArray>,
    ) -> MaybeLocal<Promise> {
        let isolate = Isolate::get_current();
        if isolate.is_execution_terminating() {
            return MaybeLocal::new();
        }
        let mut resolver = Local::<PromiseResolver>::new();
        if !PromiseResolver::make(context).to_local(resolver.p()) {
            return MaybeLocal::new();
        }
        if (*ACTIVE_INSTANCE.p()).is_null() || {
            let p = (*ACTIVE_INSTANCE.p()).dynamic_import_count.p();
            *p.m() = (*p).wrapping_add(1);
            *p
        } > Self::MAX_DYNAMIC_IMPORTS_PER_ITERATION
        {
            use_2!(Use::new(Ptr::to(&mut resolver.reject(
                context,
                Exception::error(
                    String::new_from_utf8_literal_with_type::<29, 29>(
                        isolate,
                        Ptr::new(rt::literal(b"Dynamic import limit reached\0")),
                        NewStringType::Normal
                    ),
                    Local::new()
                )
            ))));
            return MaybeLocal::from_local(resolver.get_promise());
        }
        let invalid_attrs = Self::has_unsupported_import_attributes(isolate, import_attributes);
        let data = Array::make(isolate, 4);
        if data.set_prototype(context, Local::from_local_primitive(null(isolate))).is_nothing()
            || data.set_u32(context, 0, Local::from_local(specifier)).is_nothing()
            || data.set_u32(context, 1, Local::from_local_integer(Integer::make(isolate, phase as i32))).is_nothing()
            || data.set_u32(context, 2, Local::from_local_boolean(Boolean::make(isolate, invalid_attrs))).is_nothing()
            || data.set_u32(context, 3, Local::from_local_promise_resolver(resolver)).is_nothing()
        {
            return MaybeLocal::new();
        }
        let mut microtask_fn = Local::<Function>::new();
        if !Function::make(
            context,
            Some(Self::do_dynamic_import_microtask_plain),
            Local::from_local_array(data),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
        )
        .to_local(microtask_fn.p())
        {
            return MaybeLocal::new();
        }
        context.get_microtask_queue().cast::<MicrotaskQueue>().enqueue_microtask_isolate(isolate, microtask_fn);
        MaybeLocal::from_local(resolver.get_promise())
    }

    pub unsafe fn synthetic_module_evaluation_steps(
        context: Local<Context>,
        module: Local<Module>,
    ) -> MaybeLocal<Promise> {
        let isolate = Isolate::get_current();
        let i_isolate = isolate.cast::<isolate::Isolate>();
        let mut kind = SyntheticModuleKind::Fulfill;
        let host_options = module.get_synthetic_module_host_defined_options();
        if !host_options.base.is_empty() && host_options.is_value() && host_options.as_value().is_int32() {
            kind = SyntheticModuleKind::from_raw(host_options.as_int32().value() as u8);
        }
        let default_name = String::new_from_utf8_literal_with_type::<8, 8>(
            isolate,
            Ptr::new(rt::literal(b"default\0")),
            NewStringType::Normal,
        );
        let val_name = String::new_from_utf8_literal_with_type::<4, 4>(
            isolate,
            Ptr::new(rt::literal(b"val\0")),
            NewStringType::Normal,
        );
        use_2!(Use::new(Ptr::to(&mut module.set_synthetic_module_export(
            isolate,
            default_name,
            Local::<Value>::from_local_number(Number::make_i32(isolate, 42))
        ))));
        use_2!(Use::new(Ptr::to(&mut module.set_synthetic_module_export(
            isolate,
            val_name,
            Local::<Value>::from_local_number(Number::make_i32(isolate, 42))
        ))));
        let resolve_undefined = move || -> MaybeLocal<Promise> {
            let mut resolver = Local::<PromiseResolver>::new();
            if !PromiseResolver::make(context).to_local(resolver.p()) {
                return MaybeLocal::new();
            }
            use_2!(Use::new(Ptr::to(
                &mut resolver.resolve(context, Local::<Value>::from_local_primitive(undefined(isolate)))
            )));
            MaybeLocal::from_local(resolver.get_promise())
        };
        match kind {
            SyntheticModuleKind::Fulfill => resolve_undefined(),
            SyntheticModuleKind::Throw => {
                isolate.throw_exception(Exception::error(
                    String::new_from_utf8_literal_with_type::<16, 16>(
                        isolate,
                        Ptr::new(rt::literal(b"synthetic throw\0")),
                        NewStringType::Normal,
                    ),
                    Local::new(),
                ));
                MaybeLocal::<Promise>::new()
            }
            SyntheticModuleKind::Terminate => {
                if !(*ACTIVE_INSTANCE.p()).is_null() && (*ACTIVE_INSTANCE.p()).allow_terminate {
                    i_isolate.terminate_execution();
                    return MaybeLocal::new();
                }
                resolve_undefined()
            }
            SyntheticModuleKind::ReentrantDeferAccess => {
                if !(*ACTIVE_INSTANCE.p()).is_null() {
                    let it = (*ACTIVE_INSTANCE.p())
                        .module_map
                        .find_mut_less::<[i8; 9]>(Ptr::new(rt::literal(b"./m0.mjs\0")));
                    if ne(it, (*ACTIVE_INSTANCE.p()).module_map.end_mut()) {
                        let m0 = it.second.get(isolate);
                        if m0.get_status() as i32 >= ModuleStatus::Instantiated as i32
                            && !matches!(m0.get_status(), ModuleStatus::Evaluating)
                        {
                            let ns = m0.get_module_namespace(ModuleImportPhase::Defer);
                            rt::object!(tc = TryCatch::construct(isolate));
                            use_2!(Use::new(Ptr::to(&mut ns.as_().get(context, Local::<Value>::from_local(val_name)))));
                            if isolate.is_execution_terminating() {
                                i_isolate.terminate_execution();
                                return MaybeLocal::new();
                            }
                        }
                    }
                }
                resolve_undefined()
            }
        }
    }

    pub unsafe fn synthetic_module_evaluation_steps_plain(p0: usize, p1: usize) -> MaybeLocal<Promise> {
        Self::synthetic_module_evaluation_steps(rt::same_bytes(p0), rt::same_bytes(p1))
    }

    pub unsafe fn emit_op(
        &self,
        ret: Ptr<string>,
        op: OpKind,
        mod_idx: usize,
        stmt_id: usize,
        target: u8,
        ns_vars: Ptr<vector<string, allocator<string>>>,
        allow_await: bool,
    ) {
        rt::object!(string, mut tgt = self.target_name(target));
        rt::scoped!(
            string,
            ns = if ns_vars.empty() {
                string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>))
            } else {
                string::new_copy(ns_vars.index(rt::rem(target as usize, ns_vars.size())))
            }
        );
        // Helper to emit an expression with `await` when in an async/top-level
        // context, or as a detached promise reaction in a synchronous context.
        let maybe_await = move |ret: Ptr<string>, promise_expr: Ptr<string>| {
            if allow_await {
                {
                    rt::object!(string, t = add_str_copy(c"await ".p(), promise_expr));
                    add_string(ret, t, c";".p());
                }
                return;
            }
            add_string_copy(ret, promise_expr, c".then(() => {}, e => {});".p());
        };
        match op {
            OpKind::Nop => {
                *ret.m() = string::with_value(c";".p(), rt::zeroed!(allocator<i8>));
            }
            OpKind::AwaitZero => {
                *ret.m() = string::with_value(
                    if allow_await { c"await 0;".p() } else { c"Promise.resolve(0);".p() },
                    rt::zeroed!(allocator<i8>),
                );
            }
            OpKind::AwaitPromiseResolve => {
                maybe_await(
                    ret,
                    Ptr::to(
                        &mut rt::scoped(string::with_value(c"Promise.resolve(1)".p(), rt::zeroed!(allocator<i8>))).0,
                    ),
                );
            }
            OpKind::AwaitPromiseReject => {
                maybe_await(
                    ret,
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"Promise.reject(new Error('reject'))".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                );
            }
            OpKind::AwaitPending => {
                maybe_await(
                    ret,
                    Ptr::to(
                        &mut rt::scoped(string::with_value(c"new Promise(() => {})".p(), rt::zeroed!(allocator<i8>))).0,
                    ),
                );
            }
            OpKind::AwaitResumable => {
                maybe_await(
                    ret,
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"new Promise(r => { (globalThis.__resumables ??= []).push(r); })".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                );
            }
            OpKind::AwaitThenable => {
                maybe_await(
                    ret,
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"({ then(r) { terminate(); r(1); } })".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                );
            }
            OpKind::AwaitDynamicImport => {
                rt::object!(string, t = add_str_copy(c"import('".p(), tgt.p()));
                rt::object!(string, t_2 = add_string(t, c"')".p()));
                maybe_await(ret, t_2);
            }
            OpKind::AwaitDynamicImportDefer => {
                if allow_await {
                    {
                        rt::object!(string, t = add_str_copy(c"{ const d = await import.defer('".p(), tgt.p()));
                        add_string(ret, t, c"'); d.then; d.val; }".p());
                    }
                    return;
                }
                {
                    rt::object!(string, t = add_str_copy(c"import.defer('".p(), tgt.p()));
                    add_string(ret, t, c"').then(d => { try { d.val; } catch (e) {} }, e => {});".p());
                }
            }
            OpKind::ThrowError => {
                rt::temp!(t, string);
                to_string_usize(t.p().raw(), mod_idx);
                rt::object!(string, t_2 = add_str(c"throw new Error('boom_m".p(), t.live()));
                add_string(ret, t_2, c"');".p());
            }
            OpKind::ThrowDefaultFlag => {
                add_string(
                    ret,
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"globalThis.__throwDef = 1; ".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    if allow_await { c"await 0;".p() } else { Ptr::new(rt::EMPTY.as_ptr()) },
                );
            }
            OpKind::Terminate => {
                *ret.m() = string::with_value(c"terminate();".p(), rt::zeroed!(allocator<i8>));
            }
            OpKind::StackOverflow => {
                *ret.m() = string::with_value(
                    c"(function overflow(a) { return overflow(a + 1); })(0);".p(),
                    rt::zeroed!(allocator<i8>),
                );
            }
            OpKind::DynamicImport => {
                rt::object!(string, t = add_str_copy(c"import('".p(), tgt.p()));
                add_string(ret, t, c"').then(x => x.val, e => {});".p());
            }
            OpKind::DynamicImportDefer => {
                rt::object!(string, t = add_str_copy(c"import.defer('".p(), tgt.p()));
                add_string(ret, t, c"').then(x => { try { x.val; } catch (e) {} }, e => {});".p());
            }
            OpKind::DynamicImportSource => {
                rt::object!(string, t = add_str_copy(c"import.source('".p(), tgt.p()));
                add_string(ret, t, c"').then(() => {}, e => {});".p());
            }
            OpKind::BadDynamicImport => {
                rt::object!(
                    string,
                    t = add_str_copy(
                        c"import({ toString() { throw new Error('spec'); } }).then(() => {}, e => {}); import('".p(),
                        tgt.p()
                    )
                );
                add_string(ret, t, c"', { with: { unsupported: 'x' } }).then(() => {}, e => {}); import('./does_not_exist.mjs').then(() => {}, e => {});".p());
            }
            OpKind::NsGetVal => {
                if ns.empty() {
                    *ret.m() = string::with_value(c";".p(), rt::zeroed!(allocator<i8>));
                    return;
                }
                {
                    rt::object!(
                        string,
                        t = add_str_copy(
                            c"if (typeof globalThis.__accessNs === 'function') globalThis.__accessNs(".p(),
                            ns.p()
                        )
                    );
                    rt::object!(string, t_2 = add_string(t, c", 'mod".p()));
                    rt::temp!(t_3, string);
                    rt::object!(
                        string,
                        t_4 = add_string_string(t_2, {
                            to_string_usize(t_3.p().raw(), mod_idx);
                            t_3.live()
                        })
                    );
                    rt::object!(string, t_5 = add_string(t_4, c"_".p()));
                    rt::object!(string, t_6 = add_string_string_copy(t_5, ns.p()));
                    add_string(ret, t_6, c"');".p());
                }
            }
            OpKind::NsReflectAndKeys => {
                if ns.empty() {
                    *ret.m() = string::with_value(c";".p(), rt::zeroed!(allocator<i8>));
                    return;
                }
                {
                    rt::object!(string, t = add_str_copy(c"Object.keys(".p(), ns.p()));
                    rt::object!(string, t_2 = add_string(t, c"); for (const k of Reflect.ownKeys(".p()));
                    rt::object!(string, t_3 = add_string_string_copy(t_2, ns.p()));
                    rt::object!(string, t_4 = add_string(t_3, c")) { try { ".p()));
                    rt::object!(string, t_5 = add_string_string_copy(t_4, ns.p()));
                    rt::object!(
                        string,
                        t_6 = add_string(t_5, c"[k]; } catch (e) {} try { Object.getOwnPropertyDescriptor(".p())
                    );
                    rt::object!(string, t_7 = add_string_string_copy(t_6, ns.p()));
                    rt::object!(
                        string,
                        t_8 = add_string(t_7, c", k); } catch (e) {} } Reflect.getOwnPropertyDescriptor(".p())
                    );
                    rt::object!(string, t_9 = add_string_string_copy(t_8, ns.p()));
                    rt::object!(string, t_10 = add_string(t_9, c", 'val'); Reflect.getOwnPropertyDescriptor(".p()));
                    rt::object!(string, t_11 = add_string_string_copy(t_10, ns.p()));
                    rt::object!(string, t_12 = add_string(t_11, c", 'then'); Reflect.getOwnPropertyDescriptor(".p()));
                    rt::object!(string, t_13 = add_string_string_copy(t_12, ns.p()));
                    rt::object!(string, t_14 = add_string(t_13, c", Symbol.toStringTag); for (const k in ".p()));
                    rt::object!(string, t_15 = add_string_string_copy(t_14, ns.p()));
                    add_string(ret, t_15, c") break;".p());
                }
            }
            OpKind::NsMutateAndIntegrity => {
                if ns.empty() {
                    *ret.m() = string::with_value(c";".p(), rt::zeroed!(allocator<i8>));
                    return;
                }
                {
                    rt::object!(string, t = add_str_copy(c"try { Object.defineProperty(".p(), ns.p()));
                    rt::object!(string, t_2 = add_string(t, c", 'val', { value: ".p()));
                    rt::object!(string, t_3 = add_string_string_copy(t_2, ns.p()));
                    rt::object!(
                        string,
                        t_4 = add_string(t_3, c".val }); } catch (e) {} try { Object.defineProperty(".p())
                    );
                    rt::object!(string, t_5 = add_string_string_copy(t_4, ns.p()));
                    rt::object!(
                        string,
                        t_6 = add_string(t_5, c", 'val', { value: -1 }); } catch (e) {} try { delete ".p())
                    );
                    rt::object!(string, t_7 = add_string_string_copy(t_6, ns.p()));
                    rt::object!(string, t_8 = add_string(t_7, c".val; delete ".p()));
                    rt::object!(string, t_9 = add_string_string_copy(t_8, ns.p()));
                    rt::object!(string, t_10 = add_string(t_9, c".nope; Reflect.set(".p()));
                    rt::object!(string, t_11 = add_string_string_copy(t_10, ns.p()));
                    rt::object!(
                        string,
                        t_12 = add_string(t_11, c", 'val', 1); } catch (e) {} try { Object.preventExtensions(".p())
                    );
                    rt::object!(string, t_13 = add_string_string_copy(t_12, ns.p()));
                    rt::object!(string, t_14 = add_string(t_13, c"); Object.isFrozen(".p()));
                    rt::object!(string, t_15 = add_string_string_copy(t_14, ns.p()));
                    rt::object!(string, t_16 = add_string(t_15, c"); Object.isSealed(".p()));
                    rt::object!(string, t_17 = add_string_string_copy(t_16, ns.p()));
                    rt::object!(string, t_18 = add_string(t_17, c"); Object.setPrototypeOf(".p()));
                    rt::object!(string, t_19 = add_string_string_copy(t_18, ns.p()));
                    add_string(ret, t_19, c", null); } catch (e) {}".p());
                }
            }
            OpKind::NsSpreadAndProxy => {
                if ns.empty() {
                    *ret.m() = string::with_value(c";".p(), rt::zeroed!(allocator<i8>));
                    return;
                }
                {
                    rt::object!(string, t = add_str_copy(c"try { JSON.stringify(".p(), ns.p()));
                    rt::object!(string, t_2 = add_string(t, c"); ({ ...".p()));
                    rt::object!(string, t_3 = add_string_string_copy(t_2, ns.p()));
                    rt::object!(string, t_4 = add_string(t_3, c" }); new Proxy(".p()));
                    rt::object!(string, t_5 = add_string_string_copy(t_4, ns.p()));
                    rt::object!(
                        string,
                        t_6 = add_string(t_5, c", { get: (t, k) => Reflect.get(t, k) }).val; 'then' in ".p())
                    );
                    rt::object!(string, t_7 = add_string_string_copy(t_6, ns.p()));
                    rt::object!(string, t_8 = add_string(t_7, c"; 'val' in ".p()));
                    rt::object!(string, t_9 = add_string_string_copy(t_8, ns.p()));
                    rt::object!(string, t_10 = add_string(t_9, c"; ".p()));
                    rt::object!(string, t_11 = add_string_string_copy(t_10, ns.p()));
                    add_string(ret, t_11, c"[Symbol.toStringTag]; } catch (e) {}".p());
                }
            }
            OpKind::ImportMeta => {
                *ret.m() = string::with_value(
                    c"import.meta.url; Object.keys(import.meta); import.meta.x = 1;".p(),
                    rt::zeroed!(allocator<i8>),
                );
            }
            OpKind::TriggerGC => {
                *ret.m() = string::with_value(c"if (typeof gc === 'function') gc();".p(), rt::zeroed!(allocator<i8>));
            }
        }
    }

    pub unsafe fn emit_stmt(
        &self,
        ret: Ptr<string>,
        stmt: Ptr<StmtSpec>,
        mod_idx: usize,
        stmt_id: usize,
        ns_vars: Ptr<vector<string, allocator<string>>>,
    ) {
        rt::object!(out = ostringstream::construct());
        match stmt.wrapper {
            WrapperKind::None => {
                rt::object!(
                    string,
                    t = self.emit_op(
                        stmt.primary_op,
                        mod_idx,
                        stmt_id,
                        stmt.target,
                        ns_vars,
                        /* allow_await= */ true
                    )
                );
                print_str(print_string(out.cast(), t), c"\n".p());
            }
            WrapperKind::TryCatch => {
                let a = print_str(out.cast(), c"try { ".p());
                rt::object!(
                    string,
                    t = self.emit_op(
                        stmt.primary_op,
                        mod_idx,
                        stmt_id,
                        stmt.target,
                        ns_vars,
                        /* allow_await= */ true
                    )
                );
                let a_2 = print_str(print_string(a, t), c" } catch (e) { ".p());
                rt::object!(
                    string,
                    t_2 = self.emit_op(
                        stmt.secondary_op,
                        mod_idx,
                        stmt_id,
                        stmt.target,
                        ns_vars,
                        /* allow_await= */ true
                    )
                );
                print_str(print_string(a_2, t_2), c" }\n".p());
            }
            WrapperKind::TryFinally => {
                let a = print_str(out.cast(), c"try { ".p());
                rt::object!(
                    string,
                    t = self.emit_op(
                        stmt.primary_op,
                        mod_idx,
                        stmt_id,
                        stmt.target,
                        ns_vars,
                        /* allow_await= */ true
                    )
                );
                let a_2 = print_str(print_string(a, t), c" } finally { ".p());
                rt::object!(
                    string,
                    t_2 = self.emit_op(
                        stmt.secondary_op,
                        mod_idx,
                        stmt_id,
                        stmt.target,
                        ns_vars,
                        /* allow_await= */ true
                    )
                );
                print_str(print_string(a_2, t_2), c" }\n".p());
            }
            WrapperKind::TryCatchFinally => {
                let a = print_str(out.cast(), c"try { ".p());
                rt::object!(
                    string,
                    t = self.emit_op(
                        stmt.primary_op,
                        mod_idx,
                        stmt_id,
                        stmt.target,
                        ns_vars,
                        /* allow_await= */ true
                    )
                );
                let a_2 = print_str(print_string(a, t), c" } catch (e) {} finally { ".p());
                rt::object!(
                    string,
                    t_2 = self.emit_op(
                        stmt.secondary_op,
                        mod_idx,
                        stmt_id,
                        stmt.target,
                        ns_vars,
                        /* allow_await= */ true
                    )
                );
                print_str(print_string(a_2, t_2), c" }\n".p());
            }
            WrapperKind::Using => {
                let a = print_str(
                    print_str(out.cast(), c"{ using u_".p()).shl_usize(stmt_id),
                    c" = { [Symbol.dispose]() { ".p(),
                );
                rt::object!(
                    string,
                    t = self.emit_op(
                        stmt.secondary_op,
                        mod_idx,
                        stmt_id,
                        stmt.target,
                        ns_vars,
                        /* allow_await= */ false
                    )
                );
                let a_2 = print_str(print_string(a, t), c" } }; ".p());
                rt::object!(
                    string,
                    t_2 = self.emit_op(
                        stmt.primary_op,
                        mod_idx,
                        stmt_id,
                        stmt.target,
                        ns_vars,
                        /* allow_await= */ true
                    )
                );
                print_str(print_string(a_2, t_2), c" }\n".p());
            }
            WrapperKind::AwaitUsing => {
                let a = print_str(
                    print_str(out.cast(), c"{ await using u_".p()).shl_usize(stmt_id),
                    c" = { async [Symbol.asyncDispose]() { ".p(),
                );
                rt::object!(
                    string,
                    t = self.emit_op(
                        stmt.secondary_op,
                        mod_idx,
                        stmt_id,
                        stmt.target,
                        ns_vars,
                        /* allow_await= */ true
                    )
                );
                let a_2 = print_str(print_string(a, t), c" } }; ".p());
                rt::object!(
                    string,
                    t_2 = self.emit_op(
                        stmt.primary_op,
                        mod_idx,
                        stmt_id,
                        stmt.target,
                        ns_vars,
                        /* allow_await= */ true
                    )
                );
                print_str(print_string(a_2, t_2), c" }\n".p());
            }
            WrapperKind::Microtask => {
                let a = print_str(out.cast(), c"Promise.resolve().then(async () => { ".p());
                rt::object!(
                    string,
                    t = self.emit_op(
                        stmt.primary_op,
                        mod_idx,
                        stmt_id,
                        stmt.target,
                        ns_vars,
                        /* allow_await= */ true
                    )
                );
                let a_2 = print_str(print_string(a, t), c" }); ".p());
                rt::object!(
                    string,
                    t_2 = self.emit_op(
                        stmt.secondary_op,
                        mod_idx,
                        stmt_id,
                        stmt.target,
                        ns_vars,
                        /* allow_await= */ true
                    )
                );
                print_str(print_string(a_2, t_2), c"\n".p());
            }
            WrapperKind::ForAwait => {
                let a = print_str(out.cast(), c"for await (const x of (async function* () { yield 1; ".p());
                rt::object!(
                    string,
                    t = self.emit_op(
                        stmt.primary_op,
                        mod_idx,
                        stmt_id,
                        stmt.target,
                        ns_vars,
                        /* allow_await= */ true
                    )
                );
                let a_2 = print_str(print_string(a, t), c" })()) { ".p());
                rt::object!(
                    string,
                    t_2 = self.emit_op(
                        stmt.secondary_op,
                        mod_idx,
                        stmt_id,
                        stmt.target,
                        ns_vars,
                        /* allow_await= */ true
                    )
                );
                print_str(print_string(a_2, t_2), c" }\n".p());
            }
            WrapperKind::OptimizedFn => {
                let mut fn_ = rt::room!(string);
                {
                    rt::temp!(t, string);
                    to_string_usize(t.p().raw(), mod_idx);
                    rt::object!(string, t_2 = add_str(c"opt_m".p(), t.live()));
                    rt::object!(string, t_3 = add_string(t_2, c"_".p()));
                    rt::temp!(t_4, string);
                    add_string_string(fn_.p(), t_3, {
                        to_string_usize(t_4.p().raw(), stmt_id);
                        t_4.live()
                    });
                }
                let _fn = rt::guard(fn_.p());
                let a = print_str(print_string(print_str(out.cast(), c"function ".p()), fn_.p()), c"() { try { ".p());
                rt::object!(
                    string,
                    t = self.emit_op(
                        stmt.primary_op,
                        mod_idx,
                        stmt_id,
                        stmt.target,
                        ns_vars,
                        /* allow_await= */ false
                    )
                );
                print_str(print_string(print_str(print_string(print_str(print_string(print_str(print_string(print_str(print_string(print_str(print_string(a, t), c" } catch (e) { return e; } } %PrepareFunctionForOptimization(".p()), fn_.p()), c"); ".p()), fn_.p()), c"(); ".p()), fn_.p()), c"(); %OptimizeFunctionOnNextCall(".p()), fn_.p()), c"); ".p()), fn_.p()), c"();\n".p());
            }
            WrapperKind::StaticBlock => {
                let a = print_str(print_str(out.cast(), c"class C_".p()).shl_usize(stmt_id), c" { static { ".p());
                rt::object!(
                    string,
                    t = self.emit_op(
                        stmt.primary_op,
                        mod_idx,
                        stmt_id,
                        stmt.target,
                        ns_vars,
                        /* allow_await= */ false
                    )
                );
                print_str(print_string(a, t), c" } }\n".p());
            }
            WrapperKind::Eval => {
                rt::object!(string, mut tgt = self.target_name(stmt.target));
                let a = print_str(
                    print_string(print_str(out.cast(), c"(0, eval)(\"import('".p()), tgt.p()),
                    c"').then(m => m.val, e => {})\"); try { eval(\"import.meta\"); } catch (e) {} ".p(),
                );
                rt::object!(
                    string,
                    t = self.emit_op(
                        stmt.primary_op,
                        mod_idx,
                        stmt_id,
                        stmt.target,
                        ns_vars,
                        /* allow_await= */ true
                    )
                );
                print_str(print_string(a, t), c"\n".p());
            }
            WrapperKind::PrepareStackTrace => {
                let a = print_str(
                    out.cast(),
                    c"{ Error.prepareStackTrace = (e, s) => { if (!globalThis.__pst) { globalThis.__pst = 1; try { "
                        .p(),
                );
                rt::object!(
                    string,
                    t = self.emit_op(
                        stmt.primary_op,
                        mod_idx,
                        stmt_id,
                        stmt.target,
                        ns_vars,
                        /* allow_await= */ false
                    )
                );
                print_str(print_string(a, t), c" } catch (e) {} finally { globalThis.__pst = 0; } } return s.length; }; try { new Error('x').stack; } finally { delete Error.prepareStackTrace; } }\n".p());
            }
            WrapperKind::ObjectProtoThen => {
                let a = print_str(out.cast(), c"try { Object.defineProperty(Object.prototype, 'then', { configurable: true, get() { delete Object.prototype.then; try { ".p());
                rt::object!(
                    string,
                    t = self.emit_op(
                        stmt.primary_op,
                        mod_idx,
                        stmt_id,
                        stmt.target,
                        ns_vars,
                        /* allow_await= */ false
                    )
                );
                let a_2 = print_str(print_string(a, t), c" } catch (e) {} return undefined; } }); await {}; ".p());
                rt::object!(
                    string,
                    t_2 = self.emit_op(
                        stmt.secondary_op,
                        mod_idx,
                        stmt_id,
                        stmt.target,
                        ns_vars,
                        /* allow_await= */ true
                    )
                );
                print_str(print_string(a_2, t_2), c" } finally { delete Object.prototype.then; }\n".p());
            }
            WrapperKind::PromiseThenPatch => {
                let a = print_str(out.cast(), c"{ const __origThen = Promise.prototype.then; try { Promise.prototype.then = function(a, b) { Promise.prototype.then = __origThen; try { ".p());
                rt::object!(
                    string,
                    t = self.emit_op(
                        stmt.primary_op,
                        mod_idx,
                        stmt_id,
                        stmt.target,
                        ns_vars,
                        /* allow_await= */ false
                    )
                );
                let a_2 = print_str(print_string(a, t), c" } catch (e) {} return __origThen.call(this, a, b); }; ".p());
                rt::object!(
                    string,
                    t_2 = self.emit_op(
                        stmt.secondary_op,
                        mod_idx,
                        stmt_id,
                        stmt.target,
                        ns_vars,
                        /* allow_await= */ true
                    )
                );
                print_str(print_string(a_2, t_2), c" } finally { Promise.prototype.then = __origThen; } }\n".p());
            }
        }
        out.str(ret);
    }

    pub unsafe fn build_module_source(
        &self,
        ret: Ptr<string>,
        mod_idx: usize,
        m: Ptr<SourceModuleSpec>,
        num_source: usize,
    ) {
        rt::object!(head = ostringstream::construct());
        rt::object!(body = ostringstream::construct());
        rt::scoped!(vector<string, allocator<string>>, ns_vars = vector::<string, allocator<string>>::new());
        print_str(
            print_str(print_str(head.cast(), c"export const m".p()).shl_usize(mod_idx), c"_val = ".p())
                .shl_usize(mod_idx.wrapping_add(1)),
            c";\n".p(),
        );
        if (m.extra_export_flags as i32 & ExtraExportFlags::OmitBaseValExports as i32) != 0 {
            print_str(print_str(head.cast(), c"const val = ".p()).shl_usize(mod_idx.wrapping_add(1)), c";\n".p());
            print_str(print_str(head.cast(), c"let l_val = ".p()).shl_usize(mod_idx.wrapping_add(10)), c";\n".p());
            print_str(head.cast(), c"function fn() { return l_val; }\n".p());
            let a = print_str(head.cast(), c"export * from '".p());
            rt::object!(string, t = self.source_target_name(mod_idx.wrapping_add(1) as u8, num_source));
            print_str(print_string(a, t), c"';\n".p());
        } else {
            print_str(
                print_str(head.cast(), c"export const val = ".p()).shl_usize(mod_idx.wrapping_add(1)),
                c";\n".p(),
            );
            print_str(
                print_str(head.cast(), c"export let l_val = ".p()).shl_usize(mod_idx.wrapping_add(10)),
                c";\n".p(),
            );
            print_str(head.cast(), c"export function fn() { return l_val; }\n".p());
            print_str(head.cast(), c"export { val as \"quoted name\", l_val as \"another one\" };\n".p());
        }
        // Edges (must be generated first so ns_vars is populated for
        // then/statements).
        let mut eid: usize = 0;
        let mut has_circular_export = false;
        for edge in rt::each(m.edges.begin().__i, m.edges.end().__i) {
            eid = eid.wrapping_add(1);
            rt::object!(string, mut dst = self.target_name(edge.target));
            let is_synthetic = dst.find_str(c".syn".p(), 0) != usize::MAX;
            match edge.kind {
                EdgeKind::StaticNamed => {
                    print_str(
                        print_string(
                            print_str(
                                print_str(head.cast(), c"import { val as val_".p()).shl_usize(eid),
                                c" } from '".p(),
                            ),
                            dst.p(),
                        ),
                        c"';\n".p(),
                    );
                    print_str(print_str(body.cast(), c"try { val_".p()).shl_usize(eid), c"; } catch (e) {}\n".p());
                }
                EdgeKind::StaticLet => {
                    if is_synthetic {
                        print_str(
                            print_string(
                                print_str(
                                    print_str(head.cast(), c"import { val as lv_".p()).shl_usize(eid),
                                    c" } from '".p(),
                                ),
                                dst.p(),
                            ),
                            c"';\n".p(),
                        );
                    } else {
                        print_str(
                            print_string(
                                print_str(
                                    print_str(head.cast(), c"import { l_val as lv_".p()).shl_usize(eid),
                                    c" } from '".p(),
                                ),
                                dst.p(),
                            ),
                            c"';\n".p(),
                        );
                    }
                    print_str(print_str(body.cast(), c"try { lv_".p()).shl_usize(eid), c"; } catch (e) {}\n".p());
                }
                EdgeKind::StaticDefault => {
                    print_str(
                        print_string(
                            print_str(print_str(head.cast(), c"import def_".p()).shl_usize(eid), c" from '".p()),
                            dst.p(),
                        ),
                        c"';\n".p(),
                    );
                    print_str(
                        print_str(
                            print_str(
                                print_str(body.cast(), c"try { typeof def_".p()).shl_usize(eid),
                                c" === 'function' ? def_".p(),
                            )
                            .shl_usize(eid),
                            c"() : def_".p(),
                        )
                        .shl_usize(eid),
                        c"; } catch (e) {}\n".p(),
                    );
                }
                EdgeKind::StaticNamespace => {
                    print_str(
                        print_string(
                            print_str(print_str(head.cast(), c"import * as ns_".p()).shl_usize(eid), c" from '".p()),
                            dst.p(),
                        ),
                        c"';\n".p(),
                    );
                    rt::temp!(t, string);
                    to_string_usize(t.p().raw(), eid);
                    rt::object!(string, t_2 = add_str(c"ns_".p(), t.live()));
                    ns_vars.push_back(t_2);
                }
                EdgeKind::StaticDefaultAndNamespace => {
                    print_str(
                        print_string(
                            print_str(
                                print_str(print_str(head.cast(), c"import def_".p()).shl_usize(eid), c", * as ns_".p())
                                    .shl_usize(eid),
                                c" from '".p(),
                            ),
                            dst.p(),
                        ),
                        c"';\n".p(),
                    );
                    {
                        rt::temp!(t, string);
                        to_string_usize(t.p().raw(), eid);
                        rt::object!(string, t_2 = add_str(c"ns_".p(), t.live()));
                        ns_vars.push_back(t_2);
                    }
                    print_str(print_str(body.cast(), c"try { def_".p()).shl_usize(eid), c"; } catch (e) {}\n".p());
                }
                EdgeKind::StaticDefaultAndNamed => {
                    if is_synthetic {
                        print_str(
                            print_string(
                                print_str(
                                    print_str(
                                        print_str(head.cast(), c"import def_".p()).shl_usize(eid),
                                        c", { val as val_".p(),
                                    )
                                    .shl_usize(eid),
                                    c" } from '".p(),
                                ),
                                dst.p(),
                            ),
                            c"';\n".p(),
                        );
                        print_str(print_str(body.cast(), c"try { val_".p()).shl_usize(eid), c"; } catch (e) {}\n".p());
                    } else {
                        print_str(
                            print_string(
                                print_str(
                                    print_str(
                                        print_str(
                                            print_str(head.cast(), c"import def_".p()).shl_usize(eid),
                                            c", { val as val_".p(),
                                        )
                                        .shl_usize(eid),
                                        c", fn as fn_".p(),
                                    )
                                    .shl_usize(eid),
                                    c" } from '".p(),
                                ),
                                dst.p(),
                            ),
                            c"';\n".p(),
                        );
                        print_str(
                            print_str(print_str(body.cast(), c"try { fn_".p()).shl_usize(eid), c"(); val_".p())
                                .shl_usize(eid),
                            c"; } catch (e) {}\n".p(),
                        );
                    }
                }
                EdgeKind::StaticEmpty => {
                    print_str(print_string(print_str(head.cast(), c"import {} from '".p()), dst.p()), c"';\n".p());
                }
                EdgeKind::StaticQuoted => {
                    if is_synthetic {
                        print_str(
                            print_string(
                                print_str(
                                    print_str(head.cast(), c"import { val as q_".p()).shl_usize(eid),
                                    c" } from '".p(),
                                ),
                                dst.p(),
                            ),
                            c"';\n".p(),
                        );
                        print_str(print_str(body.cast(), c"try { q_".p()).shl_usize(eid), c"; } catch (e) {}\n".p());
                    } else {
                        print_str(
                            print_string(
                                print_str(
                                    print_str(
                                        print_str(head.cast(), c"import { \"quoted name\" as q_".p()).shl_usize(eid),
                                        c", \"another one\" as q2_".p(),
                                    )
                                    .shl_usize(eid),
                                    c" } from '".p(),
                                ),
                                dst.p(),
                            ),
                            c"';\n".p(),
                        );
                        print_str(
                            print_str(print_str(body.cast(), c"try { q_".p()).shl_usize(eid), c"; q2_".p())
                                .shl_usize(eid),
                            c"; } catch (e) {}\n".p(),
                        );
                    }
                }
                EdgeKind::StaticBare => {
                    print_str(print_string(print_str(head.cast(), c"import '".p()), dst.p()), c"';\n".p());
                }
                EdgeKind::DeferNamespace => {
                    print_str(
                        print_string(
                            print_str(
                                print_str(head.cast(), c"import defer * as defNs_".p()).shl_usize(eid),
                                c" from '".p(),
                            ),
                            dst.p(),
                        ),
                        c"';\n".p(),
                    );
                    rt::temp!(t, string);
                    to_string_usize(t.p().raw(), eid);
                    rt::object!(string, t_2 = add_str(c"defNs_".p(), t.live()));
                    ns_vars.push_back(t_2);
                }
                EdgeKind::SourceStatic => {
                    {
                        rt::temp!(t, string);
                        print_str(
                            print_string(
                                print_str(
                                    print_str(head.cast(), c"import source src_".p()).shl_usize(eid),
                                    c" from '".p(),
                                ),
                                {
                                    if (edge.target & 7) == 7 {
                                        *t.p().m() = string::new_copy(dst.p());
                                    } else {
                                        self.source_target_name(t.p(), edge.target, num_source);
                                    }
                                    t.live()
                                },
                            ),
                            c"';\n".p(),
                        );
                    }
                    print_str(print_str(body.cast(), c"try { src_".p()).shl_usize(eid), c"; } catch (e) {}\n".p());
                }
                EdgeKind::ExportStar => {
                    print_str(print_string(print_str(head.cast(), c"export * from '".p()), dst.p()), c"';\n".p());
                }
                EdgeKind::ExportNamed => {
                    print_str(
                        print_string(
                            print_str(
                                print_str(head.cast(), c"export { val as re_val_".p()).shl_usize(eid),
                                c" } from '".p(),
                            ),
                            dst.p(),
                        ),
                        c"';\n".p(),
                    );
                }
                EdgeKind::ExportNamespace => {
                    print_str(
                        print_string(
                            print_str(print_str(head.cast(), c"export * as re_ns_".p()).shl_usize(eid), c" from '".p()),
                            dst.p(),
                        ),
                        c"';\n".p(),
                    );
                }
                EdgeKind::ExportMissing => {
                    if (edge.target & 3) == 0 {
                        print_str(
                            print_string(
                                print_str(
                                    print_str(head.cast(), c"export { missing_symbol_".p()).shl_usize(eid),
                                    c" } from '".p(),
                                ),
                                dst.p(),
                            ),
                            c"';\n".p(),
                        );
                    } else {
                        print_str(
                            print_string(
                                print_str(
                                    print_str(head.cast(), c"export { default as re_def_".p()).shl_usize(eid),
                                    c" } from '".p(),
                                ),
                                dst.p(),
                            ),
                            c"';\n".p(),
                        );
                    }
                }
                EdgeKind::ExportCircular => {
                    if !has_circular_export {
                        has_circular_export = true;
                        let a = print_str(head.cast(), c"export { circular_x } from '".p());
                        rt::object!(string, t = self.source_target_name(edge.target, num_source));
                        print_str(print_string(a, t), c"';\n".p());
                    } else {
                        print_str(
                            print_string(
                                print_str(
                                    print_str(head.cast(), c"export { val as re_val_".p()).shl_usize(eid),
                                    c" } from '".p(),
                                ),
                                dst.p(),
                            ),
                            c"';\n".p(),
                        );
                    }
                }
            }
        }
        if !has_circular_export && (m.extra_export_flags as i32 & ExtraExportFlags::OmitBaseValExports as i32) == 0 {
            print_str(
                print_str(head.cast(), c"export const circular_x = ".p()).shl_usize(mod_idx.wrapping_add(1)),
                c";\n".p(),
            );
        }
        // Composable thenable namespace export.
        if !matches!(m.then_export.settle, ThenSettleKind::None) {
            {
                let a = print_str(
                    print_str(head.cast(), c"export function then(resolve, reject) { ".p()),
                    c"if ((globalThis.__thenDepth = (globalThis.__thenDepth || 0) + 1) <= 4) { try { ".p(),
                );
                rt::object!(
                    string,
                    t = self.emit_op(
                        m.then_export.side_effect,
                        mod_idx,
                        0,
                        m.then_export.target,
                        ns_vars.p(),
                        /* allow_await= */ false
                    )
                );
                print_str(
                    print_string(a, t),
                    c" } finally { --globalThis.__thenDepth; } } else { --globalThis.__thenDepth; } ".p(),
                );
            }
            match m.then_export.settle {
                ThenSettleKind::None => {
                    unreachable!();
                }
                ThenSettleKind::Resolve => {
                    print_str(head.cast(), c"if (typeof resolve === 'function') resolve(42); }\n".p());
                }
                ThenSettleKind::Reject => {
                    print_str(
                        head.cast(),
                        c"if (typeof reject === 'function') reject(new Error('then rejects')); }\n".p(),
                    );
                }
                ThenSettleKind::AsyncResolve => {
                    print_str(
                        head.cast(),
                        c"Promise.resolve().then(() => { if (typeof resolve === 'function') resolve(42); }); }\n".p(),
                    );
                }
            }
        }
        // Default export.
        match m.default_export {
            DefaultExportKind::Function => {
                print_str(
                    print_str(head.cast(), c"export default function defFn() { return 'default_m".p())
                        .shl_usize(mod_idx),
                    c"'; }\n".p(),
                );
            }
            DefaultExportKind::Class => {
                print_str(head.cast(), c"export default class { static v = 1; }\n".p());
            }
            DefaultExportKind::AsyncFunction => {
                print_str(head.cast(), c"export default async function () { await 0; return 1; }\n".p());
            }
            DefaultExportKind::Generator => {
                print_str(head.cast(), c"export default function* () { yield 1; }\n".p());
            }
            DefaultExportKind::IIFE => {
                print_str(head.cast(), c"export default (() => ({ defVal: 99 }))();\n".p());
            }
            DefaultExportKind::ConditionalThrowIIFE => {
                print_str(head.cast(), c"export default (() => { if (globalThis.__throwDef) throw new Error('default throws'); return 1; })();\n".p());
            }
            DefaultExportKind::AliasFn => {
                print_str(head.cast(), c"export { fn as default };\n".p());
            }
            DefaultExportKind::ObjectLiteral => {
                print_str(head.cast(), c"export default { defVal: 99 };\n".p());
            }
        }
        // Extra export declarations.
        if (m.extra_export_flags as i32 & ExtraExportFlags::ExtraQuotedNames as i32) != 0 {
            print_str(head.cast(), c"export { fn as \"extra quoted\" };\n".p());
        }
        if (m.extra_export_flags as i32 & ExtraExportFlags::ExtraHoistedAndClass as i32) != 0 {
            print_str(head.cast(), c"export var hoisted = 1;\nexport class Klass { static s = 1; }\n".p());
        }
        if (m.extra_export_flags as i32 & ExtraExportFlags::ExtraAsyncAndGenerator as i32) != 0 {
            print_str(
                print_str(head.cast(), c"export async function afn() { await 0; }\n".p()),
                c"export function* gen() { yield 1; }\n".p(),
            );
        }
        if (m.extra_export_flags as i32 & ExtraExportFlags::ExtraLateLetAndDestructuring as i32) != 0 {
            print_str(
                print_str(head.cast(), c"export let late; late = 1;\n".p()),
                c"export const { d1, d2 = 2 } = { d1: 1 };\n".p(),
            );
        }
        // Composable statements.
        let mut i: usize = 0;
        while i < m.statements.size() {
            {
                rt::object!(string, t = self.emit_stmt(m.statements.index(i), mod_idx, i + 1, ns_vars.p()));
                print_string(body.cast(), t);
            }
            i += 1;
        }
        rt::object!(string, t = head.str());
        rt::object!(string, t_2 = body.str());
        add_string_string(ret, t, t_2);
    }

    pub unsafe fn ensure_instantiated_and_bind_namespace(
        &self,
        context: Local<Context>,
        target_mod: Local<Module>,
        phase: ModuleImportPhase,
        global_name: Ptr<i8>,
    ) -> bool {
        rt::object!(try_catch = TryCatch::construct(self.isolate()));
        if (target_mod.get_status() as i32) < ModuleStatus::Instantiated as i32 {
            use_!(Use::new(Ptr::to(&mut target_mod.instantiate_module_2(
                context,
                Some(Self::resolve_module_callback_plain),
                Some(Self::resolve_module_source_callback_plain)
            ))));
        }
        if (target_mod.get_status() as i32) < ModuleStatus::Instantiated as i32
            || self.isolate().is_execution_terminating()
        {
            return false;
        }
        let ns = target_mod.get_module_namespace(phase);
        let key = Ptr::to(&mut String::new_from_utf8(self.isolate(), global_name, NewStringType::Normal, -1))
            .to_local_checked();
        context.global().set(context, Local::from_local(key), ns).from_maybe(Ptr::to(&mut false))
            && !self.isolate().is_execution_terminating()
    }

    pub unsafe fn verify_all_modules(&self) {
        let mut any_new_ns = false;
        let begin = self.module_map.begin();
        let end = self.module_map.end();
        while ne_tree_const_iterator(begin, end) {
            'next: {
                let pair = begin.deref();
                let mod_ = pair.second.get(self.isolate());
                let i_mod = Utils::open_direct_handle_module(mod_.deref());
                if (i_mod.status() as i32) < module::ModuleStatus::Linked as i32 {
                    break 'next;
                }
                let has_eval_ns = !is_undefined(i_mod.module_namespace().base)
                    && is_js_module_namespace(
                        cast::<Cell, Union<Cell, Undefined>, _, Tagged<Cell>>(i_mod.module_namespace()).value(),
                    );
                let has_defer_ns = !is_undefined(i_mod.deferred_module_namespace().base)
                    && is_js_module_namespace(
                        cast::<Cell, Union<Cell, Undefined>, _, Tagged<Cell>>(i_mod.deferred_module_namespace())
                            .value(),
                    );
                let it = self.export_snapshots.find_mut(pair.first.p());
                if eq(it, self.export_snapshots.end_mut()) {
                    if has_eval_ns || has_defer_ns {
                        any_new_ns = true;
                    }
                } else if (has_eval_ns && !it.arrow().second.has_eval_ns)
                    || (has_defer_ns && !it.arrow().second.has_defer_ns)
                {
                    any_new_ns = true;
                }
            }
            begin.inc();
        }
        let begin_2 = self.module_map.begin();
        let end_2 = self.module_map.end();
        while ne_tree_const_iterator(begin_2, end_2) {
            let pair = begin_2.deref();
            let mod_ = pair.second.get(self.isolate());
            let status = mod_.get_status();
            let _cmp = !matches!(status, ModuleStatus::Instantiating);
            rt::check!(_cmp, v8_fatal, c"status != v8::Module::kInstantiating");
            if matches!(status, ModuleStatus::Errored) {
                check!(!mod_.get_exception().base.is_empty(), c"!mod->GetException().IsEmpty()");
            }
            let i_mod = Utils::open_direct_handle_module(mod_.deref());
            if i_mod.status() as i32 >= module::ModuleStatus::Linked as i32 {
                let nof = i_mod.exports().number_of_elements() as i32;
                let has_eval_ns = !is_undefined(i_mod.module_namespace().base)
                    && is_js_module_namespace(
                        cast::<Cell, Union<Cell, Undefined>, _, Tagged<Cell>>(i_mod.module_namespace()).value(),
                    );
                let has_defer_ns = !is_undefined(i_mod.deferred_module_namespace().base)
                    && is_js_module_namespace(
                        cast::<Cell, Union<Cell, Undefined>, _, Tagged<Cell>>(i_mod.deferred_module_namespace())
                            .value(),
                    );
                let pair { first: it, second: inserted } = self.export_snapshots.emplace::<Ptr<string>, ExportSnapshot, _, TreeNodeExportSnapshot, allocator<TreeNodeExportSnapshot>>(pair.first.p(), Ptr::to(&mut ExportSnapshot { num_elements: nof, has_eval_ns, has_defer_ns }));
                if !inserted {
                    if it.arrow().second.finalized() || !any_new_ns {
                        check_eq!(nof, it.arrow().second.num_elements, c"nof == it->second.num_elements");
                    }
                    it.arrow().m().second.num_elements = nof;
                    it.arrow().m().second.has_eval_ns = it.arrow().second.has_eval_ns || has_eval_ns;
                    it.arrow().m().second.has_defer_ns = it.arrow().second.has_defer_ns || has_defer_ns;
                }
            }
            begin_2.inc();
        }
    }

    pub unsafe fn run_script_ignoring_exceptions(&self, context: Local<Context>, source: Ptr<string>) {
        if self.isolate().is_execution_terminating() {
            return;
        }
        rt::object!(try_catch = TryCatch::construct(self.isolate()));
        let mut src_str = Local::<String>::new();
        if !String::new_from_utf8(self.isolate(), source.c_str(), NewStringType::Normal, -1).to_local(src_str.p()) {
            return;
        }
        if self.isolate().is_execution_terminating() {
            return;
        }
        let mut script = Local::<Script>::new();
        if !Script::compile(context, src_str, Ptr::null()).to_local(script.p()) {
            return;
        }
        if self.isolate().is_execution_terminating() {
            return;
        }
        use_!(Use::new(Ptr::to(&mut script.run(context))));
    }

    pub unsafe fn fuzz_module_graph(&self, spec_: Ptr<ModuleGraphSpec>) {
        let _handle_scope = rt::scoped(HandleScope::new(self.isolate()));
        *ACTIVE_INSTANCE.p().m() = self.p();
        self.m().allow_terminate = true;
        self.m().dynamic_import_count = 0;
        self.module_names.clear_2();
        self.module_map.clear();
        self.export_snapshots.clear();
        let global_template = ObjectTemplate::make(self.isolate(), Local::new());
        global_template.set_isolate(
            self.isolate(),
            c"terminate".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                self.isolate(),
                Some(Self::terminate_callback_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        let context = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::from_local(global_template),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        self.run_script_ignoring_exceptions(context, Ptr::to(&mut rt::scoped(string::with_value(c"globalThis.__nsReaders = {};globalThis.__accessNs = function(ns, id) {  const fn = (globalThis.__nsReaders[id] ??= new Function('ns',    'for (let i = 0; i < 4; i++) {' +    '  try { ns.val; } catch (e) {}' +    '  try { ns.l_val; } catch (e) {}' +    '  try { ns.fn; } catch (e) {}' +    '  try { ns.default; } catch (e) {}' +    '  try { ns.then; } catch (e) {}' +    '  try { ns[\"quoted name\"]; } catch (e) {}' +    '  try { ns[\"another one\"]; } catch (e) {}' +    '  try { ns.hoisted; } catch (e) {}' +    '  try { ns.Klass; } catch (e) {}' +    '  try { ns.afn; } catch (e) {}' +    '  try { ns.gen; } catch (e) {}' +    '  try { ns.late; } catch (e) {}' +    '  try { ns.d1; } catch (e) {}' +    '  try { ns.d2; } catch (e) {}' +    '}'));  fn(ns);  for (let i = 0; i < 4; i++) {    try { ns.val; } catch (e) {}    try { ns.l_val; } catch (e) {}    try { ns.default; } catch (e) {}    try { ns.then; } catch (e) {}    try { ns['quoted name']; } catch (e) {}    try { ns.hoisted; } catch (e) {}  }};".p(), rt::zeroed!(allocator<i8>))).0));
        let num_source = spec_.source_modules.size();
        let num_synth = spec_.synthetic_modules.size();
        if num_source == 0 {
            return;
        }
        for i in 0..num_source {
            rt::temp!(t, string);
            to_string_usize(t.p().raw(), i);
            rt::object!(string, t_2 = add_str(c"./m".p(), t.live()));
            rt::object!(string, t_3 = add_string(t_2, c".mjs".p()));
            self.module_names.push_back(t_3);
        }
        for j in 0..num_synth {
            rt::temp!(t, string);
            to_string_usize(t.p().raw(), j);
            rt::object!(string, t_2 = add_str(c"./s".p(), t.live()));
            rt::object!(string, t_3 = add_string(t_2, c".syn".p()));
            self.module_names.push_back(t_3);
        }
        // 1. Compile all source text modules.
        for i in 0..num_source {
            let mut name = rt::room!(string);
            {
                rt::temp!(t, string);
                to_string_usize(t.p().raw(), i);
                rt::object!(string, t_2 = add_str(c"./m".p(), t.live()));
                add_string(name.p(), t_2, c".mjs".p());
            }
            let _name = rt::guard(name.p());
            rt::object!(string, source_code = self.build_module_source(i, spec_.source_modules.index(i), num_source));
            rt::object!(try_catch = TryCatch::construct(self.isolate()));
            let url_str = Ptr::to(&mut String::new_from_utf8(self.isolate(), name.c_str(), NewStringType::Normal, -1))
                .to_local_checked();
            let mut src_str = Local::<String>::new();
            if !String::new_from_utf8(self.isolate(), source_code.c_str(), NewStringType::Normal, -1)
                .to_local(src_str.p())
            {
                continue;
            }
            rt::local!(
                origin = ScriptOrigin::construct(
                    Local::from_local(url_str),
                    0,
                    0,
                    false,
                    -1,
                    Local::new(),
                    false,
                    false,
                    true,
                    Local::new()
                )
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(src_str, origin, Ptr::null(), Ptr::null())
            );
            let mut mod_ = Local::<Module>::new();
            if ScriptCompiler::compile_module(
                self.isolate(),
                source.p(),
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            )
            .to_local(mod_.p())
            {
                self.module_map.emplace::<Ptr<string>, Global<Module>, _, TreeNodeModule, allocator<TreeNodeModule>>(
                    name.p(),
                    Ptr::to(&mut rt::scoped(Global::with_isolate(self.isolate(), mod_)).0),
                );
            }
        }
        // 2. Create synthetic modules.
        let default_export_name = String::new_from_utf8_literal_with_type::<8, 8>(
            self.isolate(),
            Ptr::new(rt::literal(b"default\0")),
            NewStringType::Normal,
        );
        let val_export_name = String::new_from_utf8_literal_with_type::<4, 4>(
            self.isolate(),
            Ptr::new(rt::literal(b"val\0")),
            NewStringType::Normal,
        );
        rt::scoped!(
            VectorStringLocal,
            synth_exports =
                VectorStringLocal::from_initializer_list(initializer_list::of(&[default_export_name, val_export_name]))
        );
        for j in 0..num_synth {
            let mut name = rt::room!(string);
            {
                rt::temp!(t, string);
                to_string_usize(t.p().raw(), j);
                rt::object!(string, t_2 = add_str(c"./s".p(), t.live()));
                add_string(name.p(), t_2, c".syn".p());
            }
            let _name = rt::guard(name.p());
            let name_str = Ptr::to(&mut String::new_from_utf8(self.isolate(), name.c_str(), NewStringType::Normal, -1))
                .to_local_checked();
            let host_options = Local::<Data>::from_local_integer(Integer::make(
                self.isolate(),
                *spec_.synthetic_modules.index(j) as i32,
            ));
            let synth = Module::create_synthetic_module(
                self.isolate(),
                name_str,
                Ptr::to(&mut span::from_value_vector_ref(synth_exports.p())),
                Some(Self::synthetic_module_evaluation_steps_plain),
                host_options,
            );
            self.module_map.emplace::<Ptr<string>, Global<Module>, _, TreeNodeModule, allocator<TreeNodeModule>>(
                name.p(),
                Ptr::to(&mut rt::scoped(Global::with_isolate(self.isolate(), synth)).0),
            );
        }
        if self.module_map.empty() {
            return;
        }
        // 3. Execute multi-step driver actions.
        for action in rt::each(spec_.actions.begin().__i, spec_.actions.end().__i) {
            rt::object!(string, mut target_name = self.target_name(action.target));
            let it = self.module_map.find_mut(target_name.p());
            if eq(it, self.module_map.end_mut()) {
                continue;
            }
            let target_mod = it.second.get(self.isolate());
            match action.kind {
                DriverActionKind::Instantiate => {
                    rt::object!(try_catch = TryCatch::construct(self.isolate()));
                    use_!(Use::new(Ptr::to(&mut target_mod.instantiate_module_2(
                        context,
                        Some(Self::resolve_module_callback_plain),
                        Some(Self::resolve_module_source_callback_plain)
                    ))));
                }
                DriverActionKind::Evaluate => {
                    rt::object!(try_catch = TryCatch::construct(self.isolate()));
                    if target_mod
                        .instantiate_module_2(
                            context,
                            Some(Self::resolve_module_callback_plain),
                            Some(Self::resolve_module_source_callback_plain),
                        )
                        .from_maybe(Ptr::to(&mut false))
                        && !self.isolate().is_execution_terminating()
                    {
                        use_!(Use::new(Ptr::to(&mut target_mod.evaluate(context))));
                    }
                }
                DriverActionKind::EvaluateForImportDefer => {
                    rt::object!(try_catch = TryCatch::construct(self.isolate()));
                    if target_mod
                        .instantiate_module_2(
                            context,
                            Some(Self::resolve_module_callback_plain),
                            Some(Self::resolve_module_source_callback_plain),
                        )
                        .from_maybe(Ptr::to(&mut false))
                        && !self.isolate().is_execution_terminating()
                    {
                        use_!(Use::new(Ptr::to(&mut target_mod.evaluate_for_import_defer(context))));
                    }
                }
                DriverActionKind::EvaluateWithMicrotaskTerminate => {
                    rt::object!(try_catch = TryCatch::construct(self.isolate()));
                    if target_mod
                        .instantiate_module_2(
                            context,
                            Some(Self::resolve_module_callback_plain),
                            Some(Self::resolve_module_source_callback_plain),
                        )
                        .from_maybe(Ptr::to(&mut false))
                        && !self.isolate().is_execution_terminating()
                    {
                        self.run_script_ignoring_exceptions(
                            context,
                            Ptr::to(
                                &mut rt::scoped(string::with_value(
                                    c"Promise.resolve().then(() => { terminate(); });".p(),
                                    rt::zeroed!(allocator<i8>),
                                ))
                                .0,
                            ),
                        );
                        if !self.isolate().is_execution_terminating() {
                            use_!(Use::new(Ptr::to(&mut target_mod.evaluate(context))));
                        }
                    }
                }
                DriverActionKind::GetNamespaceAndAccess => {
                    if self.ensure_instantiated_and_bind_namespace(
                        context,
                        target_mod,
                        ModuleImportPhase::Evaluation,
                        c"__ns".p(),
                    ) {
                        rt::object!(
                            string,
                            t = add_str_copy(c"try { globalThis.__accessNs(__ns, '".p(), target_name.p())
                        );
                        rt::object!(string, t_2 = add_string(t, c"'); } catch (e) {} try { for (const k of Reflect.ownKeys(__ns)) { try { __ns[k]; } catch (e) {} try { Object.getOwnPropertyDescriptor(__ns, k); } catch (e) {} } } catch (e) {} try { Object.keys(__ns); } catch (e) {}".p()));
                        self.run_script_ignoring_exceptions(context, t_2);
                    }
                }
                DriverActionKind::GetDeferNamespaceAndAccess => {
                    if self.ensure_instantiated_and_bind_namespace(
                        context,
                        target_mod,
                        ModuleImportPhase::Defer,
                        c"__def_ns".p(),
                    ) {
                        rt::object!(string, t = add_str_copy(c"try { __def_ns.then; } catch (e) {} try { __def_ns[Symbol.toStringTag]; } catch (e) {} try { globalThis.__accessNs(__def_ns, 'defer_".p(), target_name.p()));
                        rt::object!(string, t_2 = add_string(t, c"'); } catch (e) {} try { for (const k of Reflect.ownKeys(__def_ns)) { try { __def_ns[k]; } catch (e) {} try { Object.getOwnPropertyDescriptor(__def_ns, k); } catch (e) {} } } catch (e) {} try { Object.keys(__def_ns); } catch (e) {}".p()));
                        self.run_script_ignoring_exceptions(context, t_2);
                    }
                }
                DriverActionKind::GetDeferNamespaceAndAccessWithTerminate => {
                    if self.ensure_instantiated_and_bind_namespace(
                        context,
                        target_mod,
                        ModuleImportPhase::Defer,
                        c"__def_ns".p(),
                    ) {
                        self.run_script_ignoring_exceptions(context, Ptr::to(&mut rt::scoped(string::with_value(c"Promise.resolve().then(() => { terminate(); }); try { __def_ns.val; } catch (e) {}".p(), rt::zeroed!(allocator<i8>))).0));
                    }
                }
                DriverActionKind::DynamicImportJS => {
                    rt::object!(string, t = add_str_copy(c"import('".p(), target_name.p()));
                    rt::object!(string, t_2 = add_string(t, c"').then(m => m.val, e => {});".p()));
                    self.run_script_ignoring_exceptions(context, t_2);
                }
                DriverActionKind::DynamicImportDeferJS => {
                    rt::object!(string, t = add_str_copy(c"try { import.defer('".p(), target_name.p()));
                    rt::object!(
                        string,
                        t_2 = add_string(
                            t,
                            c"').then(d => { try { d.val; } catch (e) {} }, e => {}); } catch (e) {}".p()
                        )
                    );
                    self.run_script_ignoring_exceptions(context, t_2);
                }
                DriverActionKind::DynamicImportSourceJS => {
                    rt::object!(string, t = add_str_copy(c"try { import.source('".p(), target_name.p()));
                    rt::object!(string, t_2 = add_string(t, c"').then(() => {}, e => {}); } catch (e) {}".p()));
                    self.run_script_ignoring_exceptions(context, t_2);
                }
                DriverActionKind::ResumeTla => {
                    self.run_script_ignoring_exceptions(context, Ptr::to(&mut rt::scoped(string::with_value(c"if (Array.isArray(globalThis.__resumables)) { for (const r of globalThis.__resumables.splice(0)) { try { r(); } catch (e) {} } }".p(), rt::zeroed!(allocator<i8>))).0));
                }
                DriverActionKind::DrainMicrotasks => {
                    rt::object!(try_catch = TryCatch::construct(self.isolate()));
                    self.isolate().perform_microtask_checkpoint();
                }
                DriverActionKind::CheckStalledTlaAndGC => {
                    if target_mod.is_source_text_module()
                        && target_mod.get_status() as i32 >= ModuleStatus::Instantiated as i32
                    {
                        rt::temp!(t, pair<LocalVector<Module>, LocalVector<Message>>);
                        target_mod.get_stalled_top_level_await_messages(t.p(), self.isolate());
                        [Use::new::<pair<LocalVector<Module>, LocalVector<Message>>>(t.live())];
                    }
                    self.invoke_minor_gc(Ptr::null());
                    self.invoke_major_gc(Ptr::null());
                }
            }
            self.isolate().cancel_terminate_execution();
            self.verify_all_modules();
        }
        // Final cleanup: disable termination and drain any remaining microtasks.
        self.m().allow_terminate = false;
        self.isolate().cancel_terminate_execution();
        {
            rt::object!(try_catch = TryCatch::construct(self.isolate()));
            self.isolate().perform_microtask_checkpoint();
        }
        self.isolate().cancel_terminate_execution();
        self.verify_all_modules();
        self.module_map.clear();
    }
}

// FuzzTest domain construction.

pub unsafe fn any_edge_kind(ret: Ptr<ElementOfImpl<EdgeKind>>) {
    element_of(
        ret,
        initializer_list::of(&[
            EdgeKind::StaticNamed,
            EdgeKind::StaticLet,
            EdgeKind::StaticDefault,
            EdgeKind::StaticNamespace,
            EdgeKind::StaticDefaultAndNamespace,
            EdgeKind::StaticDefaultAndNamed,
            EdgeKind::StaticEmpty,
            EdgeKind::StaticQuoted,
            EdgeKind::StaticBare,
            EdgeKind::DeferNamespace,
            EdgeKind::SourceStatic,
            EdgeKind::ExportStar,
            EdgeKind::ExportNamed,
            EdgeKind::ExportNamespace,
            EdgeKind::ExportMissing,
            EdgeKind::ExportCircular,
        ]),
    );
}

pub unsafe fn any_edge_spec(ret: Ptr<AggregateOfImplU8>) {
    rt::object!(ArbitraryImpl<u8>, t = arbitrary::<u8>());
    rt::object!(ElementOfImpl<EdgeKind>, t_2 = any_edge_kind());
    struct_of_edge_spec(ret, t, t_2);
}

pub unsafe fn any_default_export_kind(ret: Ptr<ElementOfImpl<DefaultExportKind>>) {
    element_of(
        ret,
        initializer_list::of(&[
            DefaultExportKind::Function,
            DefaultExportKind::Class,
            DefaultExportKind::AsyncFunction,
            DefaultExportKind::Generator,
            DefaultExportKind::IIFE,
            DefaultExportKind::ConditionalThrowIIFE,
            DefaultExportKind::AliasFn,
            DefaultExportKind::ObjectLiteral,
        ]),
    );
}

pub unsafe fn any_extra_export_flags(ret: Ptr<InRangeImpl<u8>>) {
    in_range(
        ret,
        0,
        ExtraExportFlags::ExtraQuotedNames as u8
            | ExtraExportFlags::ExtraHoistedAndClass as u8
            | ExtraExportFlags::ExtraAsyncAndGenerator as u8
            | ExtraExportFlags::ExtraLateLetAndDestructuring as u8
            | ExtraExportFlags::OmitBaseValExports as u8,
    );
}

pub unsafe fn any_wrapper_kind(ret: Ptr<ElementOfImpl<WrapperKind>>) {
    element_of(
        ret,
        initializer_list::of(&[
            WrapperKind::None,
            WrapperKind::TryCatch,
            WrapperKind::TryFinally,
            WrapperKind::TryCatchFinally,
            WrapperKind::Using,
            WrapperKind::AwaitUsing,
            WrapperKind::Microtask,
            WrapperKind::ForAwait,
            WrapperKind::OptimizedFn,
            WrapperKind::StaticBlock,
            WrapperKind::Eval,
            WrapperKind::PrepareStackTrace,
            WrapperKind::ObjectProtoThen,
            WrapperKind::PromiseThenPatch,
        ]),
    );
}

pub unsafe fn any_op_kind(ret: Ptr<ElementOfImpl<OpKind>>) {
    element_of(
        ret,
        initializer_list::of(&[
            OpKind::Nop,
            OpKind::AwaitZero,
            OpKind::AwaitPromiseResolve,
            OpKind::AwaitPromiseReject,
            OpKind::AwaitPending,
            OpKind::AwaitResumable,
            OpKind::AwaitThenable,
            OpKind::AwaitDynamicImport,
            OpKind::AwaitDynamicImportDefer,
            OpKind::ThrowError,
            OpKind::ThrowDefaultFlag,
            OpKind::Terminate,
            OpKind::StackOverflow,
            OpKind::DynamicImport,
            OpKind::DynamicImportDefer,
            OpKind::DynamicImportSource,
            OpKind::BadDynamicImport,
            OpKind::NsGetVal,
            OpKind::NsReflectAndKeys,
            OpKind::NsMutateAndIntegrity,
            OpKind::NsSpreadAndProxy,
            OpKind::ImportMeta,
            OpKind::TriggerGC,
        ]),
    );
}

pub unsafe fn any_stmt_spec(ret: Ptr<AggregateOfImplOpKind>) {
    rt::object!(ElementOfImpl<WrapperKind>, t = any_wrapper_kind());
    rt::object!(ElementOfImpl<OpKind>, t_2 = any_op_kind());
    rt::object!(ElementOfImpl<OpKind>, t_3 = any_op_kind());
    rt::object!(ArbitraryImpl<u8>, t_4 = arbitrary::<u8>());
    struct_of_stmt_spec(ret, t, t_2, t_3, t_4);
}

pub unsafe fn any_then_export_spec(ret: Ptr<AggregateOfImplU8ArbitraryImpl>) {
    let mut t: [ThenSettleKind; 4] =
        [ThenSettleKind::None, ThenSettleKind::Resolve, ThenSettleKind::Reject, ThenSettleKind::AsyncResolve];
    rt::object!(
        ElementOfImpl<ThenSettleKind>,
        t_4 = element_of::<ThenSettleKind>(initializer_list::<ThenSettleKind>::of(t.p().raw()))
    );
    rt::object!(ElementOfImpl<OpKind>, t_2 = any_op_kind());
    rt::object!(ArbitraryImpl<u8>, t_3 = arbitrary::<u8>());
    struct_of_then_export_spec(ret, t_4, t_2, t_3);
}

pub unsafe fn any_source_module_spec(ret: Ptr<AggregateOfImplU8InRangeImplSourceModuleSpec>) {
    rt::object!(AggregateOfImplU8, t = any_edge_spec());
    rt::object!(
        SequenceContainerOfImplEdgeSpec,
        t_2 = vector_of::<
            AggregateOfImplU8,
            EdgeSpec,
            list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>,
            bool,
            optional_2<bool>,
        >(t)
    );
    rt::object!(
        t_3 = SequenceContainerOfImplEdgeSpec::construct_copy(ContainerOfImplBaseEdgeSpec::with_max_size(
            &*ContainerOfImplBaseEdgeSpec::with_min_size(&*t_2, 0),
            4
        ))
    );
    rt::object!(ElementOfImpl<DefaultExportKind>, t_4 = any_default_export_kind());
    rt::object!(InRangeImpl<u8>, t_5 = any_extra_export_flags());
    rt::object!(AggregateOfImplU8ArbitraryImpl, t_6 = any_then_export_spec());
    rt::object!(AggregateOfImplOpKind, t_9 = any_stmt_spec());
    rt::object!(
        SequenceContainerOfImplStmtSpec,
        t_8 = vector_of::<AggregateOfImplOpKind, StmtSpec, ListElementOfImplCorpusType, bool, optional_2<bool>>(t_9)
    );
    rt::object!(
        t_7 = SequenceContainerOfImplStmtSpec::construct_copy(ContainerOfImplBaseOpKind::with_max_size(
            &*ContainerOfImplBaseOpKind::with_min_size(&*t_8, 1),
            4
        ))
    );
    struct_of_source_module_spec(ret, t_3, t_4, t_5, t_6, t_7);
}

pub unsafe fn any_synthetic_module_kind(ret: Ptr<ElementOfImpl<SyntheticModuleKind>>) {
    element_of(
        ret,
        initializer_list::of(&[
            SyntheticModuleKind::Fulfill,
            SyntheticModuleKind::Throw,
            SyntheticModuleKind::Terminate,
            SyntheticModuleKind::ReentrantDeferAccess,
        ]),
    );
}

pub unsafe fn any_driver_action_spec(ret: Ptr<AggregateOfImplDriverActionKind>) {
    let mut t: [DriverActionKind; 13] = [
        DriverActionKind::Instantiate,
        DriverActionKind::Evaluate,
        DriverActionKind::EvaluateForImportDefer,
        DriverActionKind::EvaluateWithMicrotaskTerminate,
        DriverActionKind::GetNamespaceAndAccess,
        DriverActionKind::GetDeferNamespaceAndAccess,
        DriverActionKind::GetDeferNamespaceAndAccessWithTerminate,
        DriverActionKind::DynamicImportJS,
        DriverActionKind::DynamicImportDeferJS,
        DriverActionKind::DynamicImportSourceJS,
        DriverActionKind::ResumeTla,
        DriverActionKind::DrainMicrotasks,
        DriverActionKind::CheckStalledTlaAndGC,
    ];
    rt::object!(
        ElementOfImpl<DriverActionKind>,
        t_3 = element_of::<DriverActionKind>(initializer_list::<DriverActionKind>::of(t.p().raw()))
    );
    rt::object!(ArbitraryImpl<u8>, t_2 = arbitrary::<u8>());
    struct_of_driver_action_spec(ret, t_3, t_2);
}

pub unsafe fn any_module_graph_spec(ret: Ptr<AggregateOfImplDriverActionSpec>) {
    rt::object!(AggregateOfImplU8InRangeImplSourceModuleSpec, t = any_source_module_spec());
    rt::object!(
        SequenceContainerOfImplSourceModuleSpec,
        t_2 = vector_of::<
            AggregateOfImplU8InRangeImplSourceModuleSpec,
            SourceModuleSpec,
            list<TupleU8ListU8, allocator<TupleU8ListU8>>,
            bool,
            optional_2<bool>,
        >(t)
    );
    rt::object!(
        t_3 = SequenceContainerOfImplSourceModuleSpec::construct_copy(ContainerOfImplBaseU8InRangeImpl::with_max_size(
            &*ContainerOfImplBaseU8InRangeImpl::with_min_size(&*t_2, 2),
            8
        ))
    );
    rt::object!(ElementOfImpl<SyntheticModuleKind>, t_6 = any_synthetic_module_kind());
    rt::object!(SequenceContainerOfImplSyntheticModuleKind, t_5 = vector_of_synthetic_module_kind(t_6));
    rt::object!(
        t_4 = SequenceContainerOfImplSyntheticModuleKind::construct_copy(
            ContainerOfImplBaseSyntheticModuleKind::with_max_size(
                &*ContainerOfImplBaseSyntheticModuleKind::with_min_size(&*t_5, 0),
                2
            )
        )
    );
    rt::object!(AggregateOfImplDriverActionKind, t_9 = any_driver_action_spec());
    rt::object!(
        SequenceContainerOfImplDriverActionSpec,
        t_8 = vector_of::<
            AggregateOfImplDriverActionKind,
            DriverActionSpec,
            list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>,
            bool,
            optional_2<bool>,
        >(t_9)
    );
    rt::object!(
        t_7 = SequenceContainerOfImplDriverActionSpec::construct_copy(
            ContainerOfImplBaseDriverActionSpec::with_max_size(
                &*ContainerOfImplBaseDriverActionSpec::with_min_size(&*t_8, 1),
                6
            )
        )
    );
    struct_of_module_graph_spec(ret, t_3, t_4, t_7);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleGraphFuzzTest {
    pub base_fixture: ModuleGraphTest,
    pub base_instantiation_type: PerFuzzTestFixture,
}

rt::derives!(ModuleGraphFuzzTest, base_fixture: ModuleGraphTest);

impl ModuleGraphFuzzTest {
    #[inline]
    pub unsafe fn construct(&self) {
        *self.p().cast::<u8>().add(offset_of!(Self, base_instantiation_type)).cast::<PerFuzzTestFixture>().m() =
            PerFuzzTestFixture::new();
        self.construct_base(MODULE_GRAPH_FUZZ_TEST_VTT.p().cast());
    }

    #[inline]
    pub unsafe fn construct_base(&self, vtt: Ptr<Ptr<rt::Table>>) {
        self.p().cast::<GoogleTestFixtureAdapter<ModuleGraphTest>>().construct_base(vtt.add(1));
        *self.p().cast::<Ptr<rt::Table>>().m() = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(3);
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ModuleGraphFuzzTestVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.destroy_base(MODULE_GRAPH_FUZZ_TEST_VTT.p().cast());
        self.p().cast::<u8>().add(offset_of!(Self, base_instantiation_type)).cast::<PerFuzzTestFixture>().destroy();
    }

    #[inline]
    pub unsafe fn destroy_base(&self, vtt: Ptr<Ptr<rt::Table>>) {
        self.p().cast::<GoogleTestFixtureAdapter<ModuleGraphTest>>().destroy_base(vtt.add(1));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleGraphFuzzTestVtable {
    pub destroy: unsafe fn(*mut ModuleGraphFuzzTest),
    pub delete: unsafe fn(*mut ModuleGraphFuzzTest),
    pub set_up: unsafe fn(*mut ModuleGraphFuzzTest),
    pub tear_down: unsafe fn(*mut ModuleGraphFuzzTest),
    pub test_body: unsafe fn(*mut ModuleGraphFuzzTest),
    pub setup: unsafe fn(*mut ModuleGraphFuzzTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MODULE_GRAPH_FUZZ_TEST_VTABLE: rt::Const<(
    rt::VTableOf<ModuleGraphFuzzTestVtable, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(ModuleGraphFuzzTest, base_instantiation_type) as isize],
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ModuleGraphFuzzTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut GoogleTestFixtureAdapter<ModuleGraphTest>).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut GoogleTestFixtureAdapter<ModuleGraphTest>).tear_down() },
            test_body: |p0| unsafe { Ptr::new(p0 as *mut GoogleTestFixtureAdapter<ModuleGraphTest>).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },
    rt::VTableOf {
        offsets: [
            -(offset_of!(ModuleGraphFuzzTest, base_instantiation_type) as isize),
            -(offset_of!(ModuleGraphFuzzTest, base_instantiation_type) as isize),
            -(offset_of!(ModuleGraphFuzzTest, base_instantiation_type) as isize),
        ],
        offset_to_top: -(offset_of!(ModuleGraphFuzzTest, base_instantiation_type) as isize),
        type_info: ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(ModuleGraphFuzzTest, base_instantiation_type))
                    .cast::<ModuleGraphFuzzTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(ModuleGraphFuzzTest, base_instantiation_type))
                    .cast::<ModuleGraphFuzzTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(ModuleGraphFuzzTest, base_instantiation_type))
                        .cast::<rt::c_void>(),
                );
            },
            set_up: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(2424).cast::<GoogleTestFixtureAdapter<ModuleGraphTest>>().set_up()
            },
            tear_down: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(2424).cast::<GoogleTestFixtureAdapter<ModuleGraphTest>>().tear_down()
            },
        },
    },
));

static MODULE_GRAPH_FUZZ_TEST_VTT_TABLES: rt::Const<(
    rt::VTableOf<GoogleTestFixtureAdapterVtable<ModuleGraphTest>, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [2424],
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: GoogleTestFixtureAdapterVtable::<ModuleGraphTest> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { (*p0).set_up() },
            tear_down: |p0| unsafe { (*p0).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },
    rt::VTableOf {
        offsets: [-2424, -2424, -2424],
        offset_to_top: -2424,
        type_info: ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(GoogleTestFixtureAdapter<ModuleGraphTest>, base_instantiation_type))
                    .cast::<GoogleTestFixtureAdapter<ModuleGraphTest>>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(GoogleTestFixtureAdapter<ModuleGraphTest>, base_instantiation_type))
                    .cast::<GoogleTestFixtureAdapter<ModuleGraphTest>>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(GoogleTestFixtureAdapter<ModuleGraphTest>, base_instantiation_type))
                        .cast::<rt::c_void>(),
                );
            },
            set_up: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(GoogleTestFixtureAdapter<ModuleGraphTest>, base_instantiation_type))
                    .cast::<GoogleTestFixtureAdapter<ModuleGraphTest>>()
                    .set_up()
            },
            tear_down: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(GoogleTestFixtureAdapter<ModuleGraphTest>, base_instantiation_type))
                    .cast::<GoogleTestFixtureAdapter<ModuleGraphTest>>()
                    .tear_down()
            },
        },
    },
));
pub static MODULE_GRAPH_FUZZ_TEST_VTT: rt::Const<[Ptr<rt::Table>; 4]> = rt::Const::new([
    Ptr::new(rt::table!(MODULE_GRAPH_FUZZ_TEST_VTABLE)),
    Ptr::new(rt::table!(MODULE_GRAPH_FUZZ_TEST_VTT_TABLES)),
    Ptr::new(rt::table!(MODULE_GRAPH_FUZZ_TEST_VTT_TABLES, 1)),
    Ptr::new(rt::table!(MODULE_GRAPH_FUZZ_TEST_VTABLE, 1)),
]);

pub static FUZZTEST_REG_MODULE_GRAPH_FUZZ_TEST_FUZZ_MODULE_GRAPH: rt::Global<RegistrationToken> = rt::Global::zeroed();

pub unsafe fn start_fuzztest_reg_module_graph_fuzz_test_fuzz_module_graph() {
    _ = {
        rt::temp!(t, string);
        rt::temp!(t_4, string);
        rt::temp!(t_5, string);
        rt::temp!(t_2, RegistrationDefaultRegistrationBase<ModuleGraphFuzzTest, rt::MemberFn, DefaultRegistrationBase1<ModuleGraphSpec>>);
        rt::temp!(t_3, AggregateOfImplDriverActionSpec);
        rt::temp!(t_6, Registration<ModuleGraphFuzzTest, rt::MemberFn, RegistrationWithDomainsBase<TupleModuleGraphSpec>>);
        *Ptr::to(&mut RegistrationToken { _empty: 0 }).assign_module_graph_spec({
            *t.p().m() = string::with_value(c"ModuleGraphFuzzTest".p(), rt::zeroed!(allocator<i8>));
            let a = t.live();
            *t_4.p().m() = string::with_value(c"FuzzModuleGraph".p(), rt::zeroed!(allocator<i8>));
            let a_2 = t_4.live();
            *t_5.p().m() = string::with_value(c"../../experimental/fuzztests/modules-fuzztest.cc".p(), rt::zeroed!(allocator<i8>));
            get_registration_with_fixture::<ModuleGraphFuzzTest, DefaultRegistrationBase1<ModuleGraphSpec>>(t_2.p(), a, a_2, t_5.live(), 1844, rt::MemberFn::new(ModuleGraphTest::fuzz_module_graph_plain as unsafe fn(*mut ModuleGraphTest, *const ModuleGraphSpec)));
            t_2.live().with_domains_move::<AggregateOfImplDriverActionSpec, TupleModuleGraphSpec, TupleU8Tuple, TupleAggregateOfImpl<AggregateOfImplDriverActionSpec>>(t_6.p(), {
                any_module_graph_spec(t_3.p());
                t_3.live()
            });
            t_6.live()
        })
    };
}
