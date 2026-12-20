// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/fuzztests/modules-fuzztest.cc

use crate::include::v8_internal::KB;
use crate::lib::initializer_list::initializer_list;
use crate::lib::list::{
    ListElementOfImplCorpusTypeAllocator, ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType,
    ListElementOfImplCorpusTypeTupleAllocatorU8, ListU8TupleAllocator, ListU8TupleListTupleAllocator,
};
use crate::lib::map::{MapExportSnapshot, __map_const_iterator, __map_iterator, eq, ne, ne_tree_const_iterator};
use crate::lib::memory::{UniquePtrStringValueTypeTreeNodeExportSnapshot, allocator};
use crate::lib::optional::optional;
use crate::lib::ostream::{basic_ostream, print_str, print_string};
use crate::lib::sstream::basic_ostringstream;
use crate::lib::string::{
    add_move, add_move_move, add_move_str, add_str, add_str_move, add_str_string, basic_string, eq_str,
};
use crate::lib::tree::{TreeIteratorExportSnapshot, __tree_node};
use crate::lib::tuple::TupleElementOfImplCorpusTypeListU8;
use crate::lib::utility::{
    PairStringBasicStringConstExportSnapshot, PairStringValueTypeTreeIteratorMapIteratorExportSnapshot,
};
use crate::lib::vector::{
    VectorDriverActionSpecAllocator, VectorEdgeSpecAllocator, VectorSourceModuleSpecAllocator, VectorStmtSpecAllocator,
    VectorStringAllocator, VectorSyntheticModuleKindAllocator,
};
use crate::opaque::ValueTypeExportSnapshot;
use crate::src::base::logging::{check, check_eq, unreachable, v8_fatal};
use crate::src::base::macros::{Use, use_, use_2};
use crate::src::base::platform::platform::Stack;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
use crate::third_party::libc__::src::src::string::to_string_usize;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{Test, TestSetupShouldBeSpelledSetUp};
#[cfg(feature = "unittests")]
use crate::lib::map::MapModuleStringBasicString;
#[cfg(feature = "unittests")]
use crate::lib::memory::UniquePtrStringValueTypeTreeNodeModule;
#[cfg(feature = "unittests")]
use crate::lib::tree::{TreeConstIteratorStringValueTypeModule, TreeIteratorModuleStringValueType};
#[cfg(feature = "unittests")]
use crate::lib::utility::PairStringBasicStringConstModule;
#[cfg(feature = "unittests")]
use crate::lib::vector::VectorStringLocalAllocator;
#[cfg(feature = "unittests")]
use crate::opaque::ValueTypeModuleStringBasicString;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::base::logging::cmp_ne_impl_module_status;
#[cfg(feature = "unittests")]
use crate::test_::unittests::test_utils::{
    WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin, WithIsolateScopeMixinVtable,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::domain_core::{
    arbitrary, element_of, in_range, struct_of_2, struct_of_module_graph_spec, struct_of_source_module_spec,
    struct_of_stmt_spec, struct_of_then_export_spec, vector_of, vector_of_2,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::googletest_fixture_adapter::{
    GoogleTestFixtureAdapterVtable, GoogleTestFixtureAdapterVtable_2,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplDriverActionKind, AggregateOfImplEdgeSpec, AggregateOfImplSourceModuleSpec,
    AggregateOfImplThenSettleKind, AggregateOfImplU8ArbitraryImpl, AggregateOfImplWrapperKind,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::ArbitraryImpl;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    ContainerOfImplBaseDriverActionSpec, ContainerOfImplBaseEdgeSpec, ContainerOfImplBaseOpKind,
    ContainerOfImplBaseSyntheticModuleKind, ContainerOfImplBaseU8InRangeImpl, SequenceContainerOfImplDriverActionSpec,
    SequenceContainerOfImplEdgeSpec, SequenceContainerOfImplSourceModuleSpec, SequenceContainerOfImplStmtSpec,
    SequenceContainerOfImplSyntheticModuleKind,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImpl;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::fixture_driver::{PerFuzzTestFixture, PerFuzzTestFixtureVtable};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::registration::{
    DefaultRegistrationBase_2, RegistrationModuleGraphSpecDefaultRegistrationBase,
    RegistrationModuleGraphSpecRegistrationWithDomainsBase, get_registration_with_fixture,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::registry::RegistrationToken;
#[cfg(feature = "v8")]
use crate::include::v8_microtask_queue;
#[cfg(feature = "v8")]
use crate::include::v8_callbacks::ModuleImportPhase;
#[cfg(feature = "v8")]
use crate::include::v8_container::Array;
#[cfg(feature = "v8")]
use crate::include::v8_context::{Context, ContextScope, ExtensionConfiguration};
#[cfg(feature = "v8")]
use crate::include::v8_data::{Data, FixedArray};
#[cfg(feature = "v8")]
use crate::include::v8_exception::{Exception, TryCatch};
#[cfg(feature = "v8")]
use crate::include::v8_fast_api_calls::CFunction;
#[cfg(feature = "v8")]
use crate::include::v8_function::Function;
#[cfg(feature = "v8")]
use crate::include::v8_function_callback::FunctionCallbackInfo;
#[cfg(feature = "v8")]
use crate::include::v8_isolate::Isolate;
#[cfg(feature = "v8")]
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
#[cfg(feature = "v8")]
use crate::include::v8_maybe::Maybe;
#[cfg(feature = "v8")]
use crate::include::v8_message::ScriptOrigin;
#[cfg(feature = "v8")]
use crate::include::v8_object::{NONE, Object, SideEffectType};
#[cfg(feature = "v8")]
use crate::include::v8_persistent_handle::{Global, PersistentBase};
#[cfg(feature = "v8")]
use crate::include::v8_primitive::{
    Boolean, Int32, Integer, Name, NewStringType, Number, String, Utf8Value, null, undefined,
};
#[cfg(feature = "v8")]
use crate::include::v8_promise::{Promise, PromiseResolver};
#[cfg(feature = "v8")]
use crate::include::v8_script::{
    CachedData, ConsumeCodeCacheTask, Module, ModuleStatus, NoCacheReason, Script, ScriptCompiler, ScriptCompilerSource,
};
#[cfg(feature = "v8")]
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
#[cfg(feature = "v8")]
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, ObjectTemplate, Signature, Template};
#[cfg(feature = "v8")]
use crate::include::v8_value::Value;
#[cfg(feature = "v8")]
use crate::lib::absl::strings::str_format::FormatSink;
#[cfg(feature = "v8")]
use crate::lib::span::SpanStringLocalConst;
#[cfg(feature = "v8")]
use crate::lib::utility::PairModuleLocalVector;
#[cfg(feature = "v8")]
use crate::src::api::api::Utils;
#[cfg(feature = "v8")]
use crate::src::execution::isolate;
#[cfg(feature = "v8")]
use crate::src::execution::microtask_queue::MicrotaskQueue;
#[cfg(feature = "v8")]
use crate::src::objects::module;
#[cfg(feature = "v8")]
use crate::src::objects::casting::cast;
#[cfg(feature = "v8")]
use crate::src::objects::cell::Cell;
#[cfg(feature = "v8")]
use crate::src::objects::hash_table::HashTableBase;
#[cfg(feature = "v8")]
use crate::src::objects::heap_object::is_js_module_namespace;
#[cfg(feature = "v8")]
use crate::src::objects::oddball::Undefined;
#[cfg(feature = "v8")]
use crate::src::objects::oddball_predicates::is_undefined;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{Tagged, TaggedCellUnion};
#[cfg(feature = "v8")]
use crate::src::objects::union::Union;
use rt::offset_of;

/// Provide operator<< and AbslStringify for domain structs that implement
/// Print(std::ostream&), matching test/unittests/wasm/*-fuzztest.cc.
pub unsafe fn print_driver_action_spec<T: Copy>(os: *mut basic_ostream, t: *const T) -> *mut basic_ostream
where
    T: Print,
{
    <T as Print>::print(t, os);
    os
}

#[cfg(feature = "unittests")]
pub unsafe fn absl_stringify<T: Copy>(sink: *mut FormatSink, t: *const T)
where
    T: Print,
{
    rt::object!(os = basic_ostringstream::construct());
    <T as Print>::print(t, os as *mut basic_ostream);
    {
        rt::temp!(t_2, basic_string<i8>);
        basic_ostringstream::str(t_2.p(), os);
        FormatSink::append(sink, <basic_string<i8>>::to_string_view(t_2.live()));
    }
}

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
    pub const fn edge_kind(number: u8) -> Self {
        if !matches!(number, 0..=15) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub unsafe fn edge_kind_name(kind: EdgeKind) -> *const i8 {
    match kind {
        EdgeKind::StaticNamed => c"import{val}".as_ptr(),
        EdgeKind::StaticLet => c"import{l_val}".as_ptr(),
        EdgeKind::StaticDefault => c"import def".as_ptr(),
        EdgeKind::StaticNamespace => c"import*as ns".as_ptr(),
        EdgeKind::StaticDefaultAndNamespace => c"import def,*as ns".as_ptr(),
        EdgeKind::StaticDefaultAndNamed => c"import def,{val}".as_ptr(),
        EdgeKind::StaticEmpty => c"import{}".as_ptr(),
        EdgeKind::StaticQuoted => c"import{'quoted name'}".as_ptr(),
        EdgeKind::StaticBare => c"import".as_ptr(),
        EdgeKind::DeferNamespace => c"import defer*as ns".as_ptr(),
        EdgeKind::SourceStatic => c"import source".as_ptr(),
        EdgeKind::ExportStar => c"export*".as_ptr(),
        EdgeKind::ExportNamed => c"export{val}".as_ptr(),
        EdgeKind::ExportNamespace => c"export*as ns".as_ptr(),
        EdgeKind::ExportMissing => c"export{missing}".as_ptr(),
        EdgeKind::ExportCircular => c"export{circular_x}".as_ptr(),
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
    pub unsafe fn print(this: *const Self, os: *mut basic_ostream) {
        basic_ostream::shl_i32(
            print_str(print_str(os, edge_kind_name((*this).kind)), c"->".as_ptr()),
            (*this).target as i32,
        );
    }
}

pub trait Print: Sized {
    unsafe fn print(this: *const Self, os: *mut basic_ostream);
}

impl Print for EdgeSpec {
    #[inline(always)]
    unsafe fn print(this: *const Self, os: *mut basic_ostream) { EdgeSpec::print(this, os) }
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
    pub const fn default_export_kind(number: u8) -> Self {
        if !matches!(number, 0..=7) {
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
    pub const fn wrapper_kind(number: u8) -> Self {
        if !matches!(number, 0..=13) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub unsafe fn wrapper_kind_name(kind: WrapperKind) -> *const i8 {
    match kind {
        WrapperKind::None => c"bare".as_ptr(),
        WrapperKind::TryCatch => c"try_catch".as_ptr(),
        WrapperKind::TryFinally => c"try_finally".as_ptr(),
        WrapperKind::TryCatchFinally => c"try_catch_finally".as_ptr(),
        WrapperKind::Using => c"using".as_ptr(),
        WrapperKind::AwaitUsing => c"await_using".as_ptr(),
        WrapperKind::Microtask => c"microtask".as_ptr(),
        WrapperKind::ForAwait => c"for_await".as_ptr(),
        WrapperKind::OptimizedFn => c"opt_fn".as_ptr(),
        WrapperKind::StaticBlock => c"static_block".as_ptr(),
        WrapperKind::Eval => c"eval".as_ptr(),
        WrapperKind::PrepareStackTrace => c"prepare_stack_trace".as_ptr(),
        WrapperKind::ObjectProtoThen => c"object_proto_then".as_ptr(),
        WrapperKind::PromiseThenPatch => c"promise_then_patch".as_ptr(),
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
    pub const fn op_kind(number: u8) -> Self {
        if !matches!(number, 0..=22) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub unsafe fn op_kind_name(kind: OpKind) -> *const i8 {
    match kind {
        OpKind::Nop => c"nop".as_ptr(),
        OpKind::AwaitZero => c"await_0".as_ptr(),
        OpKind::AwaitPromiseResolve => c"await_resolve".as_ptr(),
        OpKind::AwaitPromiseReject => c"await_reject".as_ptr(),
        OpKind::AwaitPending => c"await_pending".as_ptr(),
        OpKind::AwaitResumable => c"await_resumable".as_ptr(),
        OpKind::AwaitThenable => c"await_thenable".as_ptr(),
        OpKind::AwaitDynamicImport => c"await_import".as_ptr(),
        OpKind::AwaitDynamicImportDefer => c"await_import_defer".as_ptr(),
        OpKind::ThrowError => c"throw".as_ptr(),
        OpKind::ThrowDefaultFlag => c"throw_default_flag".as_ptr(),
        OpKind::Terminate => c"terminate".as_ptr(),
        OpKind::StackOverflow => c"stack_overflow".as_ptr(),
        OpKind::DynamicImport => c"import()".as_ptr(),
        OpKind::DynamicImportDefer => c"import.defer()".as_ptr(),
        OpKind::DynamicImportSource => c"import.source()".as_ptr(),
        OpKind::BadDynamicImport => c"bad_import()".as_ptr(),
        OpKind::NsGetVal => c"ns.val".as_ptr(),
        OpKind::NsReflectAndKeys => c"ns_keys".as_ptr(),
        OpKind::NsMutateAndIntegrity => c"ns_mutate".as_ptr(),
        OpKind::NsSpreadAndProxy => c"ns_proxy".as_ptr(),
        OpKind::ImportMeta => c"import.meta".as_ptr(),
        OpKind::TriggerGC => c"gc()".as_ptr(),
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
    pub unsafe fn print(this: *const Self, os: *mut basic_ostream) {
        print_str(
            basic_ostream::shl_i32(
                print_str(
                    print_str(
                        print_str(
                            print_str(
                                print_str(print_str(os, wrapper_kind_name((*this).wrapper)), c"(".as_ptr()),
                                op_kind_name((*this).primary_op),
                            ),
                            c", ".as_ptr(),
                        ),
                        op_kind_name((*this).secondary_op),
                    ),
                    c", tgt=".as_ptr(),
                ),
                (*this).target as i32,
            ),
            c")".as_ptr(),
        );
    }
}

impl Print for StmtSpec {
    #[inline(always)]
    unsafe fn print(this: *const Self, os: *mut basic_ostream) { StmtSpec::print(this, os) }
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
    pub const fn then_settle_kind(number: u8) -> Self {
        if !matches!(number, 0..=3) {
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
    pub unsafe fn print(this: *const Self, os: *mut basic_ostream) {
        if matches!((*this).settle, ThenSettleKind::None) {
            print_str(os, c"no_then".as_ptr());
            return;
        }
        print_str(
            basic_ostream::shl_i32(
                print_str(
                    print_str(
                        print_str(
                            basic_ostream::shl_i32(print_str(os, c"then(settle=".as_ptr()), (*this).settle as i32),
                            c", op=".as_ptr(),
                        ),
                        op_kind_name((*this).side_effect),
                    ),
                    c", tgt=".as_ptr(),
                ),
                (*this).target as i32,
            ),
            c")".as_ptr(),
        );
    }
}

impl Print for ThenExportSpec {
    #[inline(always)]
    unsafe fn print(this: *const Self, os: *mut basic_ostream) { ThenExportSpec::print(this, os) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceModuleSpec {
    pub edges: VectorEdgeSpecAllocator,
    pub default_export: DefaultExportKind,
    pub extra_export_flags: u8,
    pub then_export: ThenExportSpec,
    pub statements: VectorStmtSpecAllocator,
}

pub trait New<T, const N: bool, U, V, W, const M: bool>: Sized {
    unsafe fn new(zone: T) -> Self;
}

impl SourceModuleSpec {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self {
            edges: VectorEdgeSpecAllocator::new_move(&raw mut (*p1).edges),
            default_export: (*p1).default_export,
            extra_export_flags: (*p1).extra_export_flags,
            then_export: (*p1).then_export,
            statements: VectorStmtSpecAllocator::new_move(&raw mut (*p1).statements),
        }
    }
}

pub trait AssignMove<T, U, V>: Sized {
    unsafe fn assign_move(this: *mut Self, __u: T) -> *mut Self;
}

impl SourceModuleSpec {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        VectorEdgeSpecAllocator::assign_move(&raw mut (*this).edges, &raw mut (*p1).edges);
        (*this).default_export = (*p1).default_export;
        (*this).extra_export_flags = (*p1).extra_export_flags;
        (*this).then_export = (*p1).then_export;
        VectorStmtSpecAllocator::assign_move(&raw mut (*this).statements, &raw mut (*p1).statements);
        this
    }
}

pub trait Destroy<T, U, V, const N: usize, const M: isize, const K: u32>: Sized {
    unsafe fn destroy(this: *mut Self);
}

impl SourceModuleSpec {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorStmtSpecAllocator::destroy(&raw mut (*this).statements);
        VectorEdgeSpecAllocator::destroy(&raw mut (*this).edges);
    }
}

#[cfg(feature = "unittests")]
impl New<*mut SourceModuleSpec, false, (), (), (), false> for SourceModuleSpec {
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { SourceModuleSpec::new_move(p1) }
}

#[cfg(feature = "unittests")]
impl AssignMove<*mut SourceModuleSpec, (), ()> for SourceModuleSpec {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self { SourceModuleSpec::assign_move(this, p1) }
}

#[cfg(feature = "unittests")]
impl Destroy<(), (), (), 0, 0, 0> for SourceModuleSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { SourceModuleSpec::destroy(this) }
}

impl SourceModuleSpec {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn print(this: *const Self, os: *mut basic_ostream) {
        print_str(os, c"Mod{edges=[".as_ptr());
        let mut i: usize = 0;
        while i < VectorEdgeSpecAllocator::size(&raw const (*this).edges) {
            if i > 0 {
                print_str(os, c", ".as_ptr());
            }
            EdgeSpec::print(VectorEdgeSpecAllocator::index_const(&raw const (*this).edges, i), os);
            i += 1;
        }
        print_str(
            basic_ostream::shl_i32(
                print_str(
                    basic_ostream::shl_i32(print_str(os, c"], def=".as_ptr()), (*this).default_export as i32),
                    c", extra=".as_ptr(),
                ),
                (*this).extra_export_flags as i32,
            ),
            c", ".as_ptr(),
        );
        ThenExportSpec::print(&raw const (*this).then_export, os);
        print_str(os, c", stmts=[".as_ptr());
        let mut i: usize = 0;
        while i < VectorStmtSpecAllocator::size(&raw const (*this).statements) {
            if i > 0 {
                print_str(os, c", ".as_ptr());
            }
            StmtSpec::print(VectorStmtSpecAllocator::index_const(&raw const (*this).statements, i), os);
            i += 1;
        }
        print_str(os, c"]}".as_ptr());
    }
}

#[cfg(feature = "unittests")]
impl rt::Destroy for SourceModuleSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut SourceModuleSpec) { SourceModuleSpec::destroy(this) }
}

#[cfg(feature = "unittests")]
impl Print for SourceModuleSpec {
    #[inline(always)]
    unsafe fn print(this: *const Self, os: *mut basic_ostream) { SourceModuleSpec::print(this, os) }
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
    pub const fn synthetic_module_kind(number: u8) -> Self {
        if !matches!(number, 0..=3) {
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
    pub const fn driver_action_kind(number: u8) -> Self {
        if !matches!(number, 0..=12) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub unsafe fn driver_action_kind_name(kind: DriverActionKind) -> *const i8 {
    match kind {
        DriverActionKind::Instantiate => c"Instantiate".as_ptr(),
        DriverActionKind::Evaluate => c"Evaluate".as_ptr(),
        DriverActionKind::EvaluateForImportDefer => c"EvaluateForImportDefer".as_ptr(),
        DriverActionKind::EvaluateWithMicrotaskTerminate => c"EvaluateWithMicrotaskTerminate".as_ptr(),
        DriverActionKind::GetNamespaceAndAccess => c"GetNamespaceAndAccess".as_ptr(),
        DriverActionKind::GetDeferNamespaceAndAccess => c"GetDeferNamespaceAndAccess".as_ptr(),
        DriverActionKind::GetDeferNamespaceAndAccessWithTerminate => {
            c"GetDeferNamespaceAndAccessWithTerminate".as_ptr()
        }
        DriverActionKind::DynamicImportJS => c"DynamicImportJS".as_ptr(),
        DriverActionKind::DynamicImportDeferJS => c"DynamicImportDeferJS".as_ptr(),
        DriverActionKind::DynamicImportSourceJS => c"DynamicImportSourceJS".as_ptr(),
        DriverActionKind::ResumeTla => c"ResumeTla".as_ptr(),
        DriverActionKind::DrainMicrotasks => c"DrainMicrotasks".as_ptr(),
        DriverActionKind::CheckStalledTlaAndGC => c"CheckStalledTlaAndGC".as_ptr(),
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
    pub unsafe fn print(this: *const Self, os: *mut basic_ostream) {
        print_str(
            basic_ostream::shl_i32(
                print_str(print_str(os, driver_action_kind_name((*this).kind)), c"(".as_ptr()),
                (*this).target as i32,
            ),
            c")".as_ptr(),
        );
    }
}

impl Print for DriverActionSpec {
    #[inline(always)]
    unsafe fn print(this: *const Self, os: *mut basic_ostream) { DriverActionSpec::print(this, os) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleGraphSpec {
    pub source_modules: VectorSourceModuleSpecAllocator,
    pub synthetic_modules: VectorSyntheticModuleKindAllocator,
    pub actions: VectorDriverActionSpecAllocator,
}

impl ModuleGraphSpec {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self {
            source_modules: VectorSourceModuleSpecAllocator::new_move(&raw mut (*p1).source_modules),
            synthetic_modules: VectorSyntheticModuleKindAllocator::new_move(&raw mut (*p1).synthetic_modules),
            actions: VectorDriverActionSpecAllocator::new_move(&raw mut (*p1).actions),
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorDriverActionSpecAllocator::destroy(&raw mut (*this).actions);
        VectorSyntheticModuleKindAllocator::destroy(&raw mut (*this).synthetic_modules);
        VectorSourceModuleSpecAllocator::destroy_2(&raw mut (*this).source_modules);
    }
}

#[cfg(feature = "unittests")]
impl New<*mut ModuleGraphSpec, false, (), (), (), false> for ModuleGraphSpec {
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { ModuleGraphSpec::new_move(p1) }
}

#[cfg(feature = "unittests")]
impl Destroy<(), (), (), 0, 0, 0> for ModuleGraphSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ModuleGraphSpec::destroy(this) }
}

impl ModuleGraphSpec {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn print(this: *const Self, os: *mut basic_ostream) {
        print_str(os, c"ModuleGraphSpec{\n".as_ptr());
        let mut i: usize = 0;
        while i < VectorSourceModuleSpecAllocator::size(&raw const (*this).source_modules) {
            print_str(
                print_driver_action_spec::<SourceModuleSpec>(
                    print_str(basic_ostream::shl_usize(print_str(os, c"  ./m".as_ptr()), i), c".mjs: ".as_ptr()),
                    VectorSourceModuleSpecAllocator::index_const(&raw const (*this).source_modules, i),
                ),
                c"\n".as_ptr(),
            );
            i += 1;
        }
        let mut i: usize = 0;
        while i < VectorSyntheticModuleKindAllocator::size(&raw const (*this).synthetic_modules) {
            print_str(
                basic_ostream::shl_i32(
                    print_str(basic_ostream::shl_usize(print_str(os, c"  ./s".as_ptr()), i), c".syn: kind=".as_ptr()),
                    *VectorSyntheticModuleKindAllocator::index_const(&raw const (*this).synthetic_modules, i) as i32,
                ),
                c"\n".as_ptr(),
            );
            i += 1;
        }
        print_str(os, c"  actions: [".as_ptr());
        let mut i: usize = 0;
        while i < VectorDriverActionSpecAllocator::size(&raw const (*this).actions) {
            if i > 0 {
                print_str(os, c", ".as_ptr());
            }
            print_driver_action_spec::<DriverActionSpec>(
                os,
                VectorDriverActionSpecAllocator::index_const(&raw const (*this).actions, i),
            );
            i += 1;
        }
        print_str(os, c"]\n}".as_ptr());
    }
}

#[cfg(feature = "unittests")]
impl rt::Destroy for ModuleGraphSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut ModuleGraphSpec) { ModuleGraphSpec::destroy(this) }
}

#[cfg(feature = "unittests")]
impl Print for ModuleGraphSpec {
    #[inline(always)]
    unsafe fn print(this: *const Self, os: *mut basic_ostream) { ModuleGraphSpec::print(this, os) }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleGraphTest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin>,
    pub allow_terminate: bool,
    pub dynamic_import_count: i32,
    pub module_names: VectorStringAllocator,
    pub module_map: MapModuleStringBasicString,
    pub export_snapshots: MapExportSnapshot,
}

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

#[cfg(feature = "unittests")]
impl ModuleGraphTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin>::construct(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin>);
        *(this as *mut *const rt::Table) = &raw const MODULE_GRAPH_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).allow_terminate = false;
        (*this).dynamic_import_count = 0;
        (*this).module_names = VectorStringAllocator::new();
        MapModuleStringBasicString::construct(&raw mut (*this).module_map);
        MapExportSnapshot::construct(&raw mut (*this).export_snapshots);
        // Centipede has a default stack limit of 128kB. Lower V8's stack limit so
        // stack overflows are caught by V8's stack guard before Centipede crashes.
        Isolate::set_stack_limit(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin>), Stack::get_stack_start().to_usize().wrapping_sub((100 * KB) as usize));
        Isolate::set_host_import_module_dynamically_callback(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin>), Some(Self::host_import_module_dynamically_callback_plain));
        Isolate::set_host_import_module_with_phase_dynamically_callback(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin>), Some(Self::host_import_module_with_phase_dynamically_callback_plain));
        Isolate::set_host_initialize_import_meta_object_callback(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin>), Some(Self::host_initialize_import_meta_object_callback_plain));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const MODULE_GRAPH_TEST_VTABLE.0.0.slots as *const rt::Table;
        MapModuleStringBasicString::clear(&raw mut (*this).module_map);
        if *ACTIVE_INSTANCE.p() == this {
            *ACTIVE_INSTANCE.p() = std::ptr::null_mut::<Self>();
        }
        MapExportSnapshot::destroy_7(&raw mut (*this).export_snapshots);
        MapModuleStringBasicString::destroy_3(&raw mut (*this).module_map);
        VectorStringAllocator::destroy_2(&raw mut (*this).module_names);
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
            >,
        );
    }

    pub const MAX_DYNAMIC_IMPORTS_PER_ITERATION: i32 = 16;

    #[inline]
    pub unsafe fn target_name(ret: *mut basic_string<i8>, this: *const Self, idx: u8) {
        if VectorStringAllocator::empty(&raw const (*this).module_names) {
            <basic_string<i8>>::construct_with_s(ret, c"./m0.mjs".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        <basic_string<i8>>::construct_copy(
            ret,
            VectorStringAllocator::index_const(
                &raw const (*this).module_names,
                rt::rem(idx as usize, VectorStringAllocator::size(&raw const (*this).module_names)),
            ),
        );
    }

    #[inline]
    pub unsafe fn source_target_name(ret: *mut basic_string<i8>, this: *const Self, idx: u8, num_source: usize) {
        if num_source == 0 {
            <basic_string<i8>>::construct_with_s(ret, c"./m0.mjs".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            add_str_move(t_2.p(), c"./m".as_ptr(), {
                to_string_usize(t.p(), idx as usize % num_source);
                t.live()
            });
            add_move_str(ret, t_2.live(), c".mjs".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn has_unsupported_import_attributes(
        isolate: *mut Isolate,
        import_attributes: Local<FixedArray>,
    ) -> bool {
        if import_attributes.base.base.is_empty()
            || FixedArray::length(Local::<FixedArray>::arrow(&raw const import_attributes)) == 0
        {
            return false;
        }
        rt::object!(
            key = Utf8Value::construct(
                isolate,
                FixedArray::get(Local::<FixedArray>::arrow(&raw const import_attributes), 0).as_value()
            )
        );
        rt::object!(
            val = Utf8Value::construct(
                isolate,
                FixedArray::get(Local::<FixedArray>::arrow(&raw const import_attributes), 1).as_value()
            )
        );
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            (!Utf8Value::deref(key).is_null()
                && !eq_str(
                    {
                        <basic_string<i8>>::construct_with_s(t.p(), Utf8Value::deref(key), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                    c"type".as_ptr(),
                ))
                || (!Utf8Value::deref(val).is_null()
                    && !eq_str(
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_2.p(),
                                Utf8Value::deref(val),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_2.live()
                        },
                        c"json".as_ptr(),
                    ))
        }
    }

    #[inline]
    pub unsafe fn terminate_callback(info: *const FunctionCallbackInfo<Value>) {
        if !(*ACTIVE_INSTANCE.p()).is_null() && (**ACTIVE_INSTANCE.p()).allow_terminate {
            isolate::Isolate::terminate_execution(
                FunctionCallbackInfo::<Value>::get_isolate(info) as *mut isolate::Isolate
            );
        }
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
            ModuleImportPhase::module_import_phase(p4),
            rt::same_bytes(p5),
        )
    }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static MODULE_GRAPH_TEST_VTABLE: rt::Const<(rt::VTable<ModuleGraphTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ModuleGraphTestVtable {
        destroy: ModuleGraphTest::destroy,
        delete: |p0| unsafe {
            ModuleGraphTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub trait Construct_2: Sized {
    unsafe fn construct(this: *mut Self);
}

#[cfg(feature = "unittests")]
impl Construct_2 for ModuleGraphTest {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { ModuleGraphTest::construct(this) }
}

pub trait Destroy_2: Sized {
    unsafe fn destroy(this: *mut Self);
}

#[cfg(feature = "unittests")]
impl Destroy_2 for ModuleGraphTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ModuleGraphTest::destroy(this) }
}

#[cfg(feature = "unittests")]
pub static ACTIVE_INSTANCE: rt::Global<*mut ModuleGraphTest> = rt::Global::new(std::ptr::null_mut::<ModuleGraphTest>());

#[cfg(feature = "unittests")]
impl ModuleGraphTest {
    pub unsafe fn resolve_module_callback(
        context: Local<Context>,
        specifier: Local<String>,
        import_attributes: Local<FixedArray>,
        referrer: Local<Module>,
    ) -> MaybeLocal<Module> {
        let isolate = Isolate::get_current();
        if (*ACTIVE_INSTANCE.p()).is_null() {
            Isolate::throw_error::<19, 19>(isolate, rt::literal(b"No active instance\0"));
            return MaybeLocal::new();
        }
        if Self::has_unsupported_import_attributes(isolate, import_attributes) {
            Isolate::throw_error::<29, 29>(isolate, rt::literal(b"Unsupported import attribute\0"));
            return MaybeLocal::new();
        }
        rt::object!(spec_utf8 = Utf8Value::construct(isolate, Local::<Value>::from_local(specifier)));
        rt::object!(
            basic_string<i8>,
            key = <basic_string<i8>>::construct_with_s(
                if !Utf8Value::deref(spec_utf8).is_null() { Utf8Value::deref(spec_utf8) } else { rt::EMPTY.as_ptr() },
                rt::zeroed!(allocator<i8>)
            )
        );
        let it = MapModuleStringBasicString::find(&raw mut (**ACTIVE_INSTANCE.p()).module_map, key);
        if eq::<
            basic_string<i8>,
            Global<Module>,
            __tree_node<ValueTypeModuleStringBasicString, PairStringBasicStringConstModule>,
        >(it, MapModuleStringBasicString::end(&raw mut (**ACTIVE_INSTANCE.p()).module_map))
        {
            Isolate::throw_error::<17, 17>(isolate, rt::literal(b"Module not found\0"));
            return MaybeLocal::new();
        }
        MaybeLocal::from_local(PersistentBase::<Module>::get(
            &raw mut (*__map_iterator::<TreeIteratorModuleStringValueType>::arrow(&raw const it)).second
                as *const PersistentBase<Module>,
            isolate,
        ))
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
            Isolate::throw_error::<29, 29>(isolate, rt::literal(b"Unsupported import attribute\0"));
            return MaybeLocal::new();
        }
        rt::object!(spec_utf8 = Utf8Value::construct(isolate, Local::<Value>::from_local(specifier)));
        rt::object!(
            basic_string<i8>,
            key = <basic_string<i8>>::construct_with_s(
                if !Utf8Value::deref(spec_utf8).is_null() { Utf8Value::deref(spec_utf8) } else { rt::EMPTY.as_ptr() },
                rt::zeroed!(allocator<i8>)
            )
        );
        if <basic_string<i8>>::find_str(key, c".syn".as_ptr(), 0) != usize::MAX
            || eq::<
                basic_string<i8>,
                Global<Module>,
                __tree_node<ValueTypeModuleStringBasicString, PairStringBasicStringConstModule>,
            >(
                MapModuleStringBasicString::find(&raw mut (**ACTIVE_INSTANCE.p()).module_map, key),
                MapModuleStringBasicString::end(&raw mut (**ACTIVE_INSTANCE.p()).module_map),
            )
        {
            Isolate::throw_exception(
                isolate,
                Exception::syntax_error(
                    String::new_from_utf8_literal_with_type::<27, 27>(
                        isolate,
                        rt::literal(b"Source phase not supported\0"),
                        NewStringType::Normal,
                    ),
                    Local::<Value>::new(),
                ),
            );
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
        let url_key =
            String::new_from_utf8_literal_with_type::<4, 4>(isolate, rt::literal(b"url\0"), NewStringType::Normal);
        use_2!(Use::new::<Maybe<bool>>(&mut Object::create_data_property(
            Local::<Object>::arrow(&raw const meta),
            context,
            Local::<Name>::from_local(url_key),
            Module::get_resource_name(Local::<Module>::arrow(&raw const module))
        )));
    }

    pub unsafe fn module_resolution_success_callback(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Isolate::get_current_context(isolate);
        let data = FunctionCallbackInfo::<Value>::data_v2(info).as_value().as_array();
        let mut resolver_val = Local::<Value>::new();
        let mut ns_val = Local::<Value>::new();
        if !MaybeLocal::<Value>::to_local(
            &Object::get_u32(Local::<Array>::arrow(&raw const data) as *mut Object, context, 0),
            &raw mut resolver_val,
        ) || !MaybeLocal::<Value>::to_local(
            &Object::get_u32(Local::<Array>::arrow(&raw const data) as *mut Object, context, 1),
            &raw mut ns_val,
        ) {
            return;
        }
        use_2!(Use::new::<Maybe<bool>>(&mut PromiseResolver::resolve(
            Local::<PromiseResolver>::arrow(&resolver_val.as_promise_resolver()),
            context,
            ns_val
        )));
    }

    pub unsafe fn module_resolution_failure_callback(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Isolate::get_current_context(isolate);
        let data = FunctionCallbackInfo::<Value>::data_v2(info).as_value().as_array();
        let mut resolver_val = Local::<Value>::new();
        if !MaybeLocal::<Value>::to_local(
            &Object::get_u32(Local::<Array>::arrow(&raw const data) as *mut Object, context, 0),
            &raw mut resolver_val,
        ) {
            return;
        }
        let reason: Local<Value> = if FunctionCallbackInfo::<Value>::length(info) > 0 {
            FunctionCallbackInfo::<Value>::index(info, 0)
        } else {
            undefined(isolate).as_value()
        };
        use_2!(Use::new::<Maybe<bool>>(&mut PromiseResolver::reject(
            Local::<PromiseResolver>::arrow(&resolver_val.as_promise_resolver()),
            context,
            reason
        )));
    }

    pub unsafe fn do_dynamic_import_microtask(info: *const FunctionCallbackInfo<Value>) {
        let mut isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        if (*ACTIVE_INSTANCE.p()).is_null() || Isolate::is_execution_terminating(isolate) {
            return;
        }
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut context = Isolate::get_current_context(isolate);
        let data = FunctionCallbackInfo::<Value>::data_v2(info).as_value().as_array();
        let mut spec_val = Local::<Value>::new();
        let mut phase_val = Local::<Value>::new();
        let mut invalid_attrs_val = Local::<Value>::new();
        let mut resolver_val = Local::<Value>::new();
        if !MaybeLocal::<Value>::to_local(
            &Object::get_u32(Local::<Array>::arrow(&raw const data) as *mut Object, context, 0),
            &raw mut spec_val,
        ) || !MaybeLocal::<Value>::to_local(
            &Object::get_u32(Local::<Array>::arrow(&raw const data) as *mut Object, context, 1),
            &raw mut phase_val,
        ) || !MaybeLocal::<Value>::to_local(
            &Object::get_u32(Local::<Array>::arrow(&raw const data) as *mut Object, context, 2),
            &raw mut invalid_attrs_val,
        ) || !MaybeLocal::<Value>::to_local(
            &Object::get_u32(Local::<Array>::arrow(&raw const data) as *mut Object, context, 3),
            &raw mut resolver_val,
        ) {
            return;
        }
        let mut resolver = resolver_val.as_promise_resolver();
        let phase = ModuleImportPhase::module_import_phase(Int32::value(Local::<Int32>::arrow(&phase_val.as_int32())));
        let invalid_attrs = Value::boolean_value(Local::<Value>::arrow(&raw const invalid_attrs_val), isolate);
        if invalid_attrs {
            use_!(Use::new::<Maybe<bool>>(&mut PromiseResolver::reject(
                Local::<PromiseResolver>::arrow(&raw const resolver),
                context,
                Exception::error(
                    String::new_from_utf8_literal_with_type::<29, 29>(
                        isolate,
                        rt::literal(b"Unsupported import attribute\0"),
                        NewStringType::Normal
                    ),
                    Local::<Value>::new()
                )
            )));
            return;
        }
        let mut i_isolate = isolate as *mut isolate::Isolate;
        rt::object!(try_catch = TryCatch::construct(isolate));
        let reject_from_try_catch = DoDynamicImportMicrotaskClosure {
            isolate: &raw mut isolate,
            i_isolate: &raw mut i_isolate,
            try_catch,
            resolver: &raw mut resolver,
            context: &raw mut context,
        };
        if matches!(phase, ModuleImportPhase::Source) {
            let mut source_obj = Local::<Object>::new();
            if !MaybeLocal::<Object>::to_local(
                &Self::resolve_module_source_callback(
                    context,
                    spec_val.as_string(),
                    Local::<FixedArray>::new(),
                    Local::<Module>::new(),
                ),
                &raw mut source_obj,
            ) {
                DoDynamicImportMicrotaskClosure::call(&raw const reject_from_try_catch);
                return;
            }
            use_!(Use::new::<Maybe<bool>>(&mut PromiseResolver::resolve(
                Local::<PromiseResolver>::arrow(&raw const resolver),
                context,
                Local::<Value>::from_local_object(source_obj)
            )));
            return;
        }
        let mut root_module = Local::<Module>::new();
        if !MaybeLocal::<Module>::to_local(
            &Self::resolve_module_callback(
                context,
                spec_val.as_string(),
                Local::<FixedArray>::new(),
                Local::<Module>::new(),
            ),
            &raw mut root_module,
        ) {
            DoDynamicImportMicrotaskClosure::call(&raw const reject_from_try_catch);
            return;
        }
        if !Module::instantiate_module_2(
            Local::<Module>::arrow(&raw const root_module),
            context,
            Some(Self::resolve_module_callback_plain),
            Some(Self::resolve_module_source_callback_plain),
        )
        .from_maybe(&false)
        {
            DoDynamicImportMicrotaskClosure::call(&raw const reject_from_try_catch);
            return;
        }
        let mut maybe_result_promise = MaybeLocal::<Promise>::new();
        if matches!(phase, ModuleImportPhase::Evaluation) {
            maybe_result_promise = Module::evaluate(Local::<Module>::arrow(&raw const root_module), context);
        } else if !Isolate::is_execution_terminating(isolate) {
            maybe_result_promise =
                Module::evaluate_for_import_defer(Local::<Module>::arrow(&raw const root_module), context);
        }
        let mut result_promise = Local::<Promise>::new();
        if !MaybeLocal::<Promise>::to_local(&raw const maybe_result_promise, &raw mut result_promise) {
            DoDynamicImportMicrotaskClosure::call(&raw const reject_from_try_catch);
            return;
        }
        let module_ns = Module::get_module_namespace(Local::<Module>::arrow(&raw const root_module), phase);
        let resolution_data = Array::make(isolate, 2);
        if Object::set_prototype(
            Local::<Array>::arrow(&raw const resolution_data) as *mut Object,
            context,
            Local::<Value>::from_local_primitive(null(isolate)),
        )
        .is_nothing()
            || Object::set_u32(
                Local::<Array>::arrow(&raw const resolution_data) as *mut Object,
                context,
                0,
                Local::<Value>::from_local_promise_resolver(resolver),
            )
            .is_nothing()
            || Object::set_u32(Local::<Array>::arrow(&raw const resolution_data) as *mut Object, context, 1, module_ns)
                .is_nothing()
        {
            if Isolate::is_execution_terminating(isolate) {
                isolate::Isolate::terminate_execution(i_isolate);
            }
            return;
        }
        let mut callback_success = Local::<Function>::new();
        let mut callback_failure = Local::<Function>::new();
        if !MaybeLocal::<Function>::to_local(
            &Function::make(
                context,
                Some(Self::module_resolution_success_callback),
                Local::<Data>::from_local_array(resolution_data),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
            ),
            &raw mut callback_success,
        ) || !MaybeLocal::<Function>::to_local(
            &Function::make(
                context,
                Some(Self::module_resolution_failure_callback),
                Local::<Data>::from_local_array(resolution_data),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
            ),
            &raw mut callback_failure,
        ) || Promise::then_with_on_rejected(
            Local::<Promise>::arrow(&raw const result_promise),
            context,
            callback_success,
            callback_failure,
        )
        .is_empty()
        {
            DoDynamicImportMicrotaskClosure::call(&raw const reject_from_try_catch);
        }
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoDynamicImportMicrotaskClosure {
    pub isolate: *mut *mut Isolate,
    pub i_isolate: *mut *mut isolate::Isolate,
    pub try_catch: *mut TryCatch,
    pub resolver: *mut Local<PromiseResolver>,
    pub context: *mut Local<Context>,
}

#[cfg(feature = "unittests")]
impl DoDynamicImportMicrotaskClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if Isolate::is_execution_terminating(*(*this).isolate) {
            isolate::Isolate::terminate_execution(*(*this).i_isolate);
        } else if TryCatch::has_caught((*this).try_catch) {
            let exception = TryCatch::exception((*this).try_catch);
            TryCatch::reset((*this).try_catch);
            use_2!(Use::new::<Maybe<bool>>(&mut PromiseResolver::reject(
                Local::<PromiseResolver>::arrow((*this).resolver),
                *(*this).context,
                exception
            )));
        }
    }
}

#[cfg(feature = "unittests")]
impl ModuleGraphTest {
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
        if Isolate::is_execution_terminating(isolate) {
            return MaybeLocal::new();
        }
        let mut resolver = Local::<PromiseResolver>::new();
        if !MaybeLocal::<PromiseResolver>::to_local(&PromiseResolver::make(context), &raw mut resolver) {
            return MaybeLocal::new();
        }
        if (*ACTIVE_INSTANCE.p()).is_null() || {
            let p = &raw mut (**ACTIVE_INSTANCE.p()).dynamic_import_count;
            *p = (*p).wrapping_add(1);
            *p
        } > Self::MAX_DYNAMIC_IMPORTS_PER_ITERATION
        {
            use_!(Use::new::<Maybe<bool>>(&mut PromiseResolver::reject(
                Local::<PromiseResolver>::arrow(&raw const resolver),
                context,
                Exception::error(
                    String::new_from_utf8_literal_with_type::<29, 29>(
                        isolate,
                        rt::literal(b"Dynamic import limit reached\0"),
                        NewStringType::Normal
                    ),
                    Local::<Value>::new()
                )
            )));
            return MaybeLocal::from_local(PromiseResolver::get_promise(Local::<PromiseResolver>::arrow(
                &raw const resolver,
            )));
        }
        let invalid_attrs = Self::has_unsupported_import_attributes(isolate, import_attributes);
        let data = Array::make(isolate, 4);
        if Object::set_prototype(
            Local::<Array>::arrow(&raw const data) as *mut Object,
            context,
            Local::<Value>::from_local_primitive(null(isolate)),
        )
        .is_nothing()
            || Object::set_u32(
                Local::<Array>::arrow(&raw const data) as *mut Object,
                context,
                0,
                Local::<Value>::from_local(specifier),
            )
            .is_nothing()
            || Object::set_u32(
                Local::<Array>::arrow(&raw const data) as *mut Object,
                context,
                1,
                Local::<Value>::from_local_integer(Integer::make(isolate, phase as i32)),
            )
            .is_nothing()
            || Object::set_u32(
                Local::<Array>::arrow(&raw const data) as *mut Object,
                context,
                2,
                Local::<Value>::from_local_boolean(Boolean::make(isolate, invalid_attrs)),
            )
            .is_nothing()
            || Object::set_u32(
                Local::<Array>::arrow(&raw const data) as *mut Object,
                context,
                3,
                Local::<Value>::from_local_promise_resolver(resolver),
            )
            .is_nothing()
        {
            return MaybeLocal::new();
        }
        let mut microtask_fn = Local::<Function>::new();
        if !MaybeLocal::<Function>::to_local(
            &Function::make(
                context,
                Some(Self::do_dynamic_import_microtask),
                Local::<Data>::from_local_array(data),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
            ),
            &raw mut microtask_fn,
        ) {
            return MaybeLocal::new();
        }
        let object = Context::get_microtask_queue(Local::<Context>::arrow(&raw const context));
        MicrotaskQueue::enqueue_microtask_isolate(object as *mut MicrotaskQueue, isolate, microtask_fn);
        MaybeLocal::from_local(PromiseResolver::get_promise(Local::<PromiseResolver>::arrow(&raw const resolver)))
    }

    pub unsafe fn synthetic_module_evaluation_steps(
        mut context: Local<Context>,
        module: Local<Module>,
    ) -> MaybeLocal<Promise> {
        let mut isolate = Isolate::get_current();
        let i_isolate = isolate as *mut isolate::Isolate;
        let mut kind = SyntheticModuleKind::Fulfill;
        let host_options = Module::get_synthetic_module_host_defined_options(Local::<Module>::arrow(&raw const module));
        if !host_options.base.base.is_empty()
            && Data::is_value(Local::<Data>::arrow(&raw const host_options))
            && Value::is_int32(Local::<Value>::arrow(&host_options.as_value()))
        {
            kind = SyntheticModuleKind::synthetic_module_kind(Int32::value(Local::<Int32>::arrow(
                &host_options.as_int32(),
            )) as u8);
        }
        let default_name =
            String::new_from_utf8_literal_with_type::<8, 8>(isolate, rt::literal(b"default\0"), NewStringType::Normal);
        let val_name =
            String::new_from_utf8_literal_with_type::<4, 4>(isolate, rt::literal(b"val\0"), NewStringType::Normal);
        use_!(Use::new::<Maybe<bool>>(&mut Module::set_synthetic_module_export(
            Local::<Module>::arrow(&raw const module),
            isolate,
            default_name,
            Local::<Value>::from_local_number(Number::make_i32(isolate, 42))
        )));
        use_!(Use::new::<Maybe<bool>>(&mut Module::set_synthetic_module_export(
            Local::<Module>::arrow(&raw const module),
            isolate,
            val_name,
            Local::<Value>::from_local_number(Number::make_i32(isolate, 42))
        )));
        let resolve_undefined =
            SyntheticModuleEvaluationStepsClosure { context: &raw mut context, isolate: &raw mut isolate };
        match kind {
            SyntheticModuleKind::Fulfill => SyntheticModuleEvaluationStepsClosure::call(&raw const resolve_undefined),
            SyntheticModuleKind::Throw => {
                Isolate::throw_exception(
                    isolate,
                    Exception::error(
                        String::new_from_utf8_literal_with_type::<16, 16>(
                            isolate,
                            rt::literal(b"synthetic throw\0"),
                            NewStringType::Normal,
                        ),
                        Local::<Value>::new(),
                    ),
                );
                MaybeLocal::<Promise>::new()
            }
            SyntheticModuleKind::Terminate => {
                if !(*ACTIVE_INSTANCE.p()).is_null() && (**ACTIVE_INSTANCE.p()).allow_terminate {
                    isolate::Isolate::terminate_execution(i_isolate);
                    return MaybeLocal::new();
                }
                SyntheticModuleEvaluationStepsClosure::call(&raw const resolve_undefined)
            }
            SyntheticModuleKind::ReentrantDeferAccess => {
                if !(*ACTIVE_INSTANCE.p()).is_null() {
                    let it = MapModuleStringBasicString::find_less::<[i8; 9]>(
                        &raw mut (**ACTIVE_INSTANCE.p()).module_map,
                        rt::literal(b"./m0.mjs\0"),
                    );
                    if ne::<
                        basic_string<i8>,
                        Global<Module>,
                        __tree_node<ValueTypeModuleStringBasicString, PairStringBasicStringConstModule>,
                    >(
                        it, MapModuleStringBasicString::end(&raw mut (**ACTIVE_INSTANCE.p()).module_map)
                    ) {
                        let m0 = PersistentBase::<Module>::get(
                            &raw mut (*__map_iterator::<TreeIteratorModuleStringValueType>::arrow(&raw const it)).second
                                as *const PersistentBase<Module>,
                            isolate,
                        );
                        if Module::get_status(Local::<Module>::arrow(&raw const m0)) as i32
                            >= ModuleStatus::Instantiated as i32
                            && !matches!(
                                Module::get_status(Local::<Module>::arrow(&raw const m0)),
                                ModuleStatus::Evaluating
                            )
                        {
                            let ns = Module::get_module_namespace(
                                Local::<Module>::arrow(&raw const m0),
                                ModuleImportPhase::Defer,
                            );
                            rt::object!(tc = TryCatch::construct(isolate));
                            use_!(Use::new::<MaybeLocal<Value>>(&mut Object::get(
                                Local::<Object>::arrow(&ns.as_()),
                                context,
                                Local::<Value>::from_local(val_name)
                            )));
                            if Isolate::is_execution_terminating(isolate) {
                                isolate::Isolate::terminate_execution(i_isolate);
                                return MaybeLocal::new();
                            }
                        }
                    }
                }
                SyntheticModuleEvaluationStepsClosure::call(&raw const resolve_undefined)
            }
        }
    }

    pub unsafe fn synthetic_module_evaluation_steps_plain(p0: usize, p1: usize) -> MaybeLocal<Promise> {
        Self::synthetic_module_evaluation_steps(rt::same_bytes(p0), rt::same_bytes(p1))
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SyntheticModuleEvaluationStepsClosure {
    pub context: *mut Local<Context>,
    pub isolate: *mut *mut Isolate,
}

#[cfg(feature = "unittests")]
impl SyntheticModuleEvaluationStepsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> MaybeLocal<Promise> {
        let mut resolver = Local::<PromiseResolver>::new();
        if !MaybeLocal::<PromiseResolver>::to_local(&PromiseResolver::make(*(*this).context), &raw mut resolver) {
            return MaybeLocal::new();
        }
        use_!(Use::new::<Maybe<bool>>(&mut PromiseResolver::resolve(
            Local::<PromiseResolver>::arrow(&raw const resolver),
            *(*this).context,
            Local::<Value>::from_local_primitive(undefined(*(*this).isolate))
        )));
        MaybeLocal::from_local(PromiseResolver::get_promise(Local::<PromiseResolver>::arrow(&raw const resolver)))
    }
}

#[cfg(feature = "unittests")]
impl ModuleGraphTest {
    pub unsafe fn emit_op(
        ret: *mut basic_string<i8>,
        this: *const Self,
        op: OpKind,
        mod_idx: usize,
        stmt_id: usize,
        target: u8,
        ns_vars: *const VectorStringAllocator,
        mut allow_await: bool,
    ) {
        let mut tgt = rt::room!(basic_string<i8>);
        Self::target_name(&raw mut tgt, this, target);
        let _tgt = rt::guard(&raw mut tgt);
        let mut ns = rt::room!(basic_string<i8>);
        if VectorStringAllocator::empty(ns_vars) {
            <basic_string<i8>>::construct_with_s(&raw mut ns, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        } else {
            <basic_string<i8>>::construct_copy(
                &raw mut ns,
                VectorStringAllocator::index_const(
                    ns_vars,
                    rt::rem(target as usize, VectorStringAllocator::size(ns_vars)),
                ),
            );
        }
        let _ns = rt::guard(&raw mut ns);
        // Helper to emit an expression with `await` when in an async/top-level
        // context, or as a detached promise reaction in a synchronous context.
        let maybe_await = EmitOpClosure { allow_await: &raw mut allow_await };
        match op {
            OpKind::Nop => {
                <basic_string<i8>>::construct_with_s(ret, c";".as_ptr(), rt::zeroed!(allocator<i8>));
            }
            OpKind::AwaitZero => {
                <basic_string<i8>>::construct_with_s(
                    ret,
                    if allow_await { c"await 0;".as_ptr() } else { c"Promise.resolve(0);".as_ptr() },
                    rt::zeroed!(allocator<i8>),
                );
            }
            OpKind::AwaitPromiseResolve => {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"Promise.resolve(1)".as_ptr(), rt::zeroed!(allocator<i8>));
                EmitOpClosure::call(ret, &raw const maybe_await, t.live());
            }
            OpKind::AwaitPromiseReject => {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Promise.reject(new Error('reject'))".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                EmitOpClosure::call(ret, &raw const maybe_await, t.live());
            }
            OpKind::AwaitPending => {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"new Promise(() => {})".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                EmitOpClosure::call(ret, &raw const maybe_await, t.live());
            }
            OpKind::AwaitResumable => {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"new Promise(r => { (globalThis.__resumables ??= []).push(r); })".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                EmitOpClosure::call(ret, &raw const maybe_await, t.live());
            }
            OpKind::AwaitThenable => {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"({ then(r) { terminate(); r(1); } })".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                EmitOpClosure::call(ret, &raw const maybe_await, t.live());
            }
            OpKind::AwaitDynamicImport => {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                add_move_str(
                    t_2.p(),
                    {
                        add_str(t.p(), c"import('".as_ptr(), &raw const tgt);
                        t.live()
                    },
                    c"')".as_ptr(),
                );
                EmitOpClosure::call(ret, &raw const maybe_await, t_2.live());
            }
            OpKind::AwaitDynamicImportDefer => {
                if allow_await {
                    {
                        rt::temp!(t, basic_string<i8>);
                        add_str(t.p(), c"{ const d = await import.defer('".as_ptr(), &raw const tgt);
                        add_move_str(ret, t.live(), c"'); d.then; d.val; }".as_ptr());
                    }
                    return;
                }
                {
                    rt::temp!(t, basic_string<i8>);
                    add_str(t.p(), c"import.defer('".as_ptr(), &raw const tgt);
                    add_move_str(ret, t.live(), c"').then(d => { try { d.val; } catch (e) {} }, e => {});".as_ptr());
                }
            }
            OpKind::ThrowError => {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                add_str_move(t_2.p(), c"throw new Error('boom_m".as_ptr(), {
                    to_string_usize(t.p(), mod_idx);
                    t.live()
                });
                add_move_str(ret, t_2.live(), c"');".as_ptr());
            }
            OpKind::ThrowDefaultFlag => {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"globalThis.__throwDef = 1; ".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                add_move_str(ret, t.live(), if allow_await { c"await 0;".as_ptr() } else { rt::EMPTY.as_ptr() });
            }
            OpKind::Terminate => {
                <basic_string<i8>>::construct_with_s(ret, c"terminate();".as_ptr(), rt::zeroed!(allocator<i8>));
            }
            OpKind::StackOverflow => {
                <basic_string<i8>>::construct_with_s(
                    ret,
                    c"(function overflow(a) { return overflow(a + 1); })(0);".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
            }
            OpKind::DynamicImport => {
                rt::temp!(t, basic_string<i8>);
                add_str(t.p(), c"import('".as_ptr(), &raw const tgt);
                add_move_str(ret, t.live(), c"').then(x => x.val, e => {});".as_ptr());
            }
            OpKind::DynamicImportDefer => {
                rt::temp!(t, basic_string<i8>);
                add_str(t.p(), c"import.defer('".as_ptr(), &raw const tgt);
                add_move_str(ret, t.live(), c"').then(x => { try { x.val; } catch (e) {} }, e => {});".as_ptr());
            }
            OpKind::DynamicImportSource => {
                rt::temp!(t, basic_string<i8>);
                add_str(t.p(), c"import.source('".as_ptr(), &raw const tgt);
                add_move_str(ret, t.live(), c"').then(() => {}, e => {});".as_ptr());
            }
            OpKind::BadDynamicImport => {
                rt::temp!(t, basic_string<i8>);
                add_str(
                    t.p(),
                    c"import({ toString() { throw new Error('spec'); } }).then(() => {}, e => {}); import('".as_ptr(),
                    &raw const tgt,
                );
                add_move_str(ret, t.live(), c"', { with: { unsupported: 'x' } }).then(() => {}, e => {}); import('./does_not_exist.mjs').then(() => {}, e => {});".as_ptr());
            }
            OpKind::NsGetVal => {
                if <basic_string<i8>>::empty(&raw const ns) {
                    <basic_string<i8>>::construct_with_s(ret, c";".as_ptr(), rt::zeroed!(allocator<i8>));
                    return;
                }
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_6, basic_string<i8>);
                    add_move(
                        t_6.p(),
                        {
                            add_move_str(
                                t_5.p(),
                                {
                                    add_move_move(
                                        t_4.p(),
                                        {
                                            add_move_str(
                                                t_2.p(),
                                                {
                                                    add_str(t.p(), c"if (typeof globalThis.__accessNs === 'function') globalThis.__accessNs(".as_ptr(), &raw const ns);
                                                    t.live()
                                                },
                                                c", 'mod".as_ptr(),
                                            );
                                            t_2.live()
                                        },
                                        {
                                            to_string_usize(t_3.p(), mod_idx);
                                            t_3.live()
                                        },
                                    );
                                    t_4.live()
                                },
                                c"_".as_ptr(),
                            );
                            t_5.live()
                        },
                        &raw const ns,
                    );
                    add_move_str(ret, t_6.live(), c"');".as_ptr());
                }
            }
            OpKind::NsReflectAndKeys => {
                if <basic_string<i8>>::empty(&raw const ns) {
                    <basic_string<i8>>::construct_with_s(ret, c";".as_ptr(), rt::zeroed!(allocator<i8>));
                    return;
                }
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_6, basic_string<i8>);
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_9, basic_string<i8>);
                    rt::temp!(t_10, basic_string<i8>);
                    rt::temp!(t_11, basic_string<i8>);
                    rt::temp!(t_12, basic_string<i8>);
                    rt::temp!(t_13, basic_string<i8>);
                    rt::temp!(t_14, basic_string<i8>);
                    rt::temp!(t_15, basic_string<i8>);
                    add_move(
                        t_15.p(),
                        {
                            add_move_str(
                                t_14.p(),
                                {
                                    add_move(
                                        t_13.p(),
                                        {
                                            add_move_str(
                                                t_12.p(),
                                                {
                                                    add_move(
                                                        t_11.p(),
                                                        {
                                                            add_move_str(
                                                                t_10.p(),
                                                                {
                                                                    add_move(
                                                                        t_9.p(),
                                                                        {
                                                                            add_move_str(t_8.p(), {
                                                    add_move(t_7.p(), {
                                                        add_move_str(t_6.p(), {
                                                            add_move(t_5.p(), {
                                                                add_move_str(t_4.p(), {
                                                                    add_move(t_3.p(), {
                                                                        add_move_str(t_2.p(), {
                                                                            add_str(t.p(), c"Object.keys(".as_ptr(), &raw const ns);
                                                                            t.live()
                                                                        }, c"); for (const k of Reflect.ownKeys(".as_ptr());
                                                                        t_2.live()
                                                                    }, &raw const ns);
                                                                    t_3.live()
                                                                }, c")) { try { ".as_ptr());
                                                                t_4.live()
                                                            }, &raw const ns);
                                                            t_5.live()
                                                        }, c"[k]; } catch (e) {} try { Object.getOwnPropertyDescriptor(".as_ptr());
                                                        t_6.live()
                                                    }, &raw const ns);
                                                    t_7.live()
                                                }, c", k); } catch (e) {} } Reflect.getOwnPropertyDescriptor(".as_ptr());
                                                                            t_8.live()
                                                                        },
                                                                        &raw const ns,
                                                                    );
                                                                    t_9.live()
                                                                },
                                                                c", 'val'); Reflect.getOwnPropertyDescriptor(".as_ptr(),
                                                            );
                                                            t_10.live()
                                                        },
                                                        &raw const ns,
                                                    );
                                                    t_11.live()
                                                },
                                                c", 'then'); Reflect.getOwnPropertyDescriptor(".as_ptr(),
                                            );
                                            t_12.live()
                                        },
                                        &raw const ns,
                                    );
                                    t_13.live()
                                },
                                c", Symbol.toStringTag); for (const k in ".as_ptr(),
                            );
                            t_14.live()
                        },
                        &raw const ns,
                    );
                    add_move_str(ret, t_15.live(), c") break;".as_ptr());
                }
            }
            OpKind::NsMutateAndIntegrity => {
                if <basic_string<i8>>::empty(&raw const ns) {
                    <basic_string<i8>>::construct_with_s(ret, c";".as_ptr(), rt::zeroed!(allocator<i8>));
                    return;
                }
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_6, basic_string<i8>);
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_9, basic_string<i8>);
                    rt::temp!(t_10, basic_string<i8>);
                    rt::temp!(t_11, basic_string<i8>);
                    rt::temp!(t_12, basic_string<i8>);
                    rt::temp!(t_13, basic_string<i8>);
                    rt::temp!(t_14, basic_string<i8>);
                    rt::temp!(t_15, basic_string<i8>);
                    rt::temp!(t_16, basic_string<i8>);
                    rt::temp!(t_17, basic_string<i8>);
                    rt::temp!(t_18, basic_string<i8>);
                    rt::temp!(t_19, basic_string<i8>);
                    add_move(
                        t_19.p(),
                        {
                            add_move_str(
                                t_18.p(),
                                {
                                    add_move(
                                        t_17.p(),
                                        {
                                            add_move_str(
                                                t_16.p(),
                                                {
                                                    add_move(
                                                        t_15.p(),
                                                        {
                                                            add_move_str(
                                                                t_14.p(),
                                                                {
                                                                    add_move(
                                                                        t_13.p(),
                                                                        {
                                                                            add_move_str(t_12.p(), {
                                                    add_move(t_11.p(), {
                                                        add_move_str(t_10.p(), {
                                                            add_move(t_9.p(), {
                                                                add_move_str(t_8.p(), {
                                                                    add_move(t_7.p(), {
                                                                        add_move_str(t_6.p(), {
                                                                            add_move(t_5.p(), {
                                                                                add_move_str(t_4.p(), {
                                                                                    add_move(t_3.p(), {
                                                                                        add_move_str(t_2.p(), {
                                                                                            add_str(t.p(), c"try { Object.defineProperty(".as_ptr(), &raw const ns);
                                                                                            t.live()
                                                                                        }, c", 'val', { value: ".as_ptr());
                                                                                        t_2.live()
                                                                                    }, &raw const ns);
                                                                                    t_3.live()
                                                                                }, c".val }); } catch (e) {} try { Object.defineProperty(".as_ptr());
                                                                                t_4.live()
                                                                            }, &raw const ns);
                                                                            t_5.live()
                                                                        }, c", 'val', { value: -1 }); } catch (e) {} try { delete ".as_ptr());
                                                                        t_6.live()
                                                                    }, &raw const ns);
                                                                    t_7.live()
                                                                }, c".val; delete ".as_ptr());
                                                                t_8.live()
                                                            }, &raw const ns);
                                                            t_9.live()
                                                        }, c".nope; Reflect.set(".as_ptr());
                                                        t_10.live()
                                                    }, &raw const ns);
                                                    t_11.live()
                                                }, c", 'val', 1); } catch (e) {} try { Object.preventExtensions(".as_ptr());
                                                                            t_12.live()
                                                                        },
                                                                        &raw const ns,
                                                                    );
                                                                    t_13.live()
                                                                },
                                                                c"); Object.isFrozen(".as_ptr(),
                                                            );
                                                            t_14.live()
                                                        },
                                                        &raw const ns,
                                                    );
                                                    t_15.live()
                                                },
                                                c"); Object.isSealed(".as_ptr(),
                                            );
                                            t_16.live()
                                        },
                                        &raw const ns,
                                    );
                                    t_17.live()
                                },
                                c"); Object.setPrototypeOf(".as_ptr(),
                            );
                            t_18.live()
                        },
                        &raw const ns,
                    );
                    add_move_str(ret, t_19.live(), c", null); } catch (e) {}".as_ptr());
                }
            }
            OpKind::NsSpreadAndProxy => {
                if <basic_string<i8>>::empty(&raw const ns) {
                    <basic_string<i8>>::construct_with_s(ret, c";".as_ptr(), rt::zeroed!(allocator<i8>));
                    return;
                }
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_6, basic_string<i8>);
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_9, basic_string<i8>);
                    rt::temp!(t_10, basic_string<i8>);
                    rt::temp!(t_11, basic_string<i8>);
                    add_move(
                        t_11.p(),
                        {
                            add_move_str(
                                t_10.p(),
                                {
                                    add_move(
                                        t_9.p(),
                                        {
                                            add_move_str(
                                                t_8.p(),
                                                {
                                                    add_move(
                                                        t_7.p(),
                                                        {
                                                            add_move_str(t_6.p(), {
                                            add_move(t_5.p(), {
                                                add_move_str(t_4.p(), {
                                                    add_move(t_3.p(), {
                                                        add_move_str(t_2.p(), {
                                                            add_str(t.p(), c"try { JSON.stringify(".as_ptr(), &raw const ns);
                                                            t.live()
                                                        }, c"); ({ ...".as_ptr());
                                                        t_2.live()
                                                    }, &raw const ns);
                                                    t_3.live()
                                                }, c" }); new Proxy(".as_ptr());
                                                t_4.live()
                                            }, &raw const ns);
                                            t_5.live()
                                        }, c", { get: (t, k) => Reflect.get(t, k) }).val; 'then' in ".as_ptr());
                                                            t_6.live()
                                                        },
                                                        &raw const ns,
                                                    );
                                                    t_7.live()
                                                },
                                                c"; 'val' in ".as_ptr(),
                                            );
                                            t_8.live()
                                        },
                                        &raw const ns,
                                    );
                                    t_9.live()
                                },
                                c"; ".as_ptr(),
                            );
                            t_10.live()
                        },
                        &raw const ns,
                    );
                    add_move_str(ret, t_11.live(), c"[Symbol.toStringTag]; } catch (e) {}".as_ptr());
                }
            }
            OpKind::ImportMeta => {
                <basic_string<i8>>::construct_with_s(
                    ret,
                    c"import.meta.url; Object.keys(import.meta); import.meta.x = 1;".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
            }
            OpKind::TriggerGC => {
                <basic_string<i8>>::construct_with_s(
                    ret,
                    c"if (typeof gc === 'function') gc();".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmitOpClosure {
    pub allow_await: *mut bool,
}

impl EmitOpClosure {
    #[inline]
    pub unsafe fn call(ret: *mut basic_string<i8>, this: *const Self, promise_expr: *const basic_string<i8>) {
        if *(*this).allow_await {
            {
                rt::temp!(t, basic_string<i8>);
                add_str(t.p(), c"await ".as_ptr(), promise_expr);
                add_move_str(ret, t.live(), c";".as_ptr());
            }
            return;
        }
        add_str_string(ret, promise_expr, c".then(() => {}, e => {});".as_ptr());
    }
}

#[cfg(feature = "unittests")]
impl ModuleGraphTest {
    pub unsafe fn emit_stmt(
        ret: *mut basic_string<i8>,
        this: *const Self,
        stmt: *const StmtSpec,
        mod_idx: usize,
        stmt_id: usize,
        ns_vars: *const VectorStringAllocator,
    ) {
        rt::object!(out = basic_ostringstream::construct());
        match (*stmt).wrapper {
            WrapperKind::None => {
                {
                    rt::temp!(t, basic_string<i8>);
                    Self::emit_op(
                        t.p(),
                        this,
                        (*stmt).primary_op,
                        mod_idx,
                        stmt_id,
                        (*stmt).target,
                        ns_vars,
                        /* allow_await= */ true,
                    );
                    print_str(print_string(out as *mut basic_ostream, t.live()), c"\n".as_ptr());
                }
            }
            WrapperKind::TryCatch => {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    print_str(
                        print_string(
                            print_str(
                                print_string(print_str(out as *mut basic_ostream, c"try { ".as_ptr()), {
                                    Self::emit_op(
                                        t.p(),
                                        this,
                                        (*stmt).primary_op,
                                        mod_idx,
                                        stmt_id,
                                        (*stmt).target,
                                        ns_vars,
                                        /* allow_await= */ true,
                                    );
                                    t.live()
                                }),
                                c" } catch (e) { ".as_ptr(),
                            ),
                            {
                                Self::emit_op(
                                    t_2.p(),
                                    this,
                                    (*stmt).secondary_op,
                                    mod_idx,
                                    stmt_id,
                                    (*stmt).target,
                                    ns_vars,
                                    /* allow_await= */ true,
                                );
                                t_2.live()
                            },
                        ),
                        c" }\n".as_ptr(),
                    );
                }
            }
            WrapperKind::TryFinally => {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    print_str(
                        print_string(
                            print_str(
                                print_string(print_str(out as *mut basic_ostream, c"try { ".as_ptr()), {
                                    Self::emit_op(
                                        t.p(),
                                        this,
                                        (*stmt).primary_op,
                                        mod_idx,
                                        stmt_id,
                                        (*stmt).target,
                                        ns_vars,
                                        /* allow_await= */ true,
                                    );
                                    t.live()
                                }),
                                c" } finally { ".as_ptr(),
                            ),
                            {
                                Self::emit_op(
                                    t_2.p(),
                                    this,
                                    (*stmt).secondary_op,
                                    mod_idx,
                                    stmt_id,
                                    (*stmt).target,
                                    ns_vars,
                                    /* allow_await= */ true,
                                );
                                t_2.live()
                            },
                        ),
                        c" }\n".as_ptr(),
                    );
                }
            }
            WrapperKind::TryCatchFinally => {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    print_str(
                        print_string(
                            print_str(
                                print_string(print_str(out as *mut basic_ostream, c"try { ".as_ptr()), {
                                    Self::emit_op(
                                        t.p(),
                                        this,
                                        (*stmt).primary_op,
                                        mod_idx,
                                        stmt_id,
                                        (*stmt).target,
                                        ns_vars,
                                        /* allow_await= */ true,
                                    );
                                    t.live()
                                }),
                                c" } catch (e) {} finally { ".as_ptr(),
                            ),
                            {
                                Self::emit_op(
                                    t_2.p(),
                                    this,
                                    (*stmt).secondary_op,
                                    mod_idx,
                                    stmt_id,
                                    (*stmt).target,
                                    ns_vars,
                                    /* allow_await= */ true,
                                );
                                t_2.live()
                            },
                        ),
                        c" }\n".as_ptr(),
                    );
                }
            }
            WrapperKind::Using => {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    print_str(
                        print_string(
                            print_str(
                                print_string(
                                    print_str(
                                        basic_ostream::shl_usize(
                                            print_str(out as *mut basic_ostream, c"{ using u_".as_ptr()),
                                            stmt_id,
                                        ),
                                        c" = { [Symbol.dispose]() { ".as_ptr(),
                                    ),
                                    {
                                        Self::emit_op(
                                            t.p(),
                                            this,
                                            (*stmt).secondary_op,
                                            mod_idx,
                                            stmt_id,
                                            (*stmt).target,
                                            ns_vars,
                                            /* allow_await= */ false,
                                        );
                                        t.live()
                                    },
                                ),
                                c" } }; ".as_ptr(),
                            ),
                            {
                                Self::emit_op(
                                    t_2.p(),
                                    this,
                                    (*stmt).primary_op,
                                    mod_idx,
                                    stmt_id,
                                    (*stmt).target,
                                    ns_vars,
                                    /* allow_await= */ true,
                                );
                                t_2.live()
                            },
                        ),
                        c" }\n".as_ptr(),
                    );
                }
            }
            WrapperKind::AwaitUsing => {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    print_str(
                        print_string(
                            print_str(
                                print_string(
                                    print_str(
                                        basic_ostream::shl_usize(
                                            print_str(out as *mut basic_ostream, c"{ await using u_".as_ptr()),
                                            stmt_id,
                                        ),
                                        c" = { async [Symbol.asyncDispose]() { ".as_ptr(),
                                    ),
                                    {
                                        Self::emit_op(
                                            t.p(),
                                            this,
                                            (*stmt).secondary_op,
                                            mod_idx,
                                            stmt_id,
                                            (*stmt).target,
                                            ns_vars,
                                            /* allow_await= */ true,
                                        );
                                        t.live()
                                    },
                                ),
                                c" } }; ".as_ptr(),
                            ),
                            {
                                Self::emit_op(
                                    t_2.p(),
                                    this,
                                    (*stmt).primary_op,
                                    mod_idx,
                                    stmt_id,
                                    (*stmt).target,
                                    ns_vars,
                                    /* allow_await= */ true,
                                );
                                t_2.live()
                            },
                        ),
                        c" }\n".as_ptr(),
                    );
                }
            }
            WrapperKind::Microtask => {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    print_str(
                        print_string(
                            print_str(
                                print_string(
                                    print_str(
                                        out as *mut basic_ostream,
                                        c"Promise.resolve().then(async () => { ".as_ptr(),
                                    ),
                                    {
                                        Self::emit_op(
                                            t.p(),
                                            this,
                                            (*stmt).primary_op,
                                            mod_idx,
                                            stmt_id,
                                            (*stmt).target,
                                            ns_vars,
                                            /* allow_await= */ true,
                                        );
                                        t.live()
                                    },
                                ),
                                c" }); ".as_ptr(),
                            ),
                            {
                                Self::emit_op(
                                    t_2.p(),
                                    this,
                                    (*stmt).secondary_op,
                                    mod_idx,
                                    stmt_id,
                                    (*stmt).target,
                                    ns_vars,
                                    /* allow_await= */ true,
                                );
                                t_2.live()
                            },
                        ),
                        c"\n".as_ptr(),
                    );
                }
            }
            WrapperKind::ForAwait => {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    print_str(
                        print_string(
                            print_str(
                                print_string(
                                    print_str(
                                        out as *mut basic_ostream,
                                        c"for await (const x of (async function* () { yield 1; ".as_ptr(),
                                    ),
                                    {
                                        Self::emit_op(
                                            t.p(),
                                            this,
                                            (*stmt).primary_op,
                                            mod_idx,
                                            stmt_id,
                                            (*stmt).target,
                                            ns_vars,
                                            /* allow_await= */ true,
                                        );
                                        t.live()
                                    },
                                ),
                                c" })()) { ".as_ptr(),
                            ),
                            {
                                Self::emit_op(
                                    t_2.p(),
                                    this,
                                    (*stmt).secondary_op,
                                    mod_idx,
                                    stmt_id,
                                    (*stmt).target,
                                    ns_vars,
                                    /* allow_await= */ true,
                                );
                                t_2.live()
                            },
                        ),
                        c" }\n".as_ptr(),
                    );
                }
            }
            WrapperKind::OptimizedFn => {
                let mut fn_ = rt::room!(basic_string<i8>);
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_4, basic_string<i8>);
                    add_move_str(
                        t_3.p(),
                        {
                            add_str_move(t_2.p(), c"opt_m".as_ptr(), {
                                to_string_usize(t.p(), mod_idx);
                                t.live()
                            });
                            t_2.live()
                        },
                        c"_".as_ptr(),
                    );
                    add_move_move(&raw mut fn_, t_3.live(), {
                        to_string_usize(t_4.p(), stmt_id);
                        t_4.live()
                    });
                }
                let _fn = rt::guard(&raw mut fn_);
                {
                    rt::temp!(t, basic_string<i8>);
                    print_str(print_string(print_str(print_string(print_str(print_string(print_str(print_string(print_str(print_string(print_str(print_string(print_str(print_string(print_str(out as *mut basic_ostream, c"function ".as_ptr()), &raw const fn_), c"() { try { ".as_ptr()), {
                        Self::emit_op(t.p(), this, (*stmt).primary_op, mod_idx, stmt_id, (*stmt).target, ns_vars, /* allow_await= */ false);
                        t.live()
                    }), c" } catch (e) { return e; } } %PrepareFunctionForOptimization(".as_ptr()), &raw const fn_), c"); ".as_ptr()), &raw const fn_), c"(); ".as_ptr()), &raw const fn_), c"(); %OptimizeFunctionOnNextCall(".as_ptr()), &raw const fn_), c"); ".as_ptr()), &raw const fn_), c"();\n".as_ptr());
                }
            }
            WrapperKind::StaticBlock => {
                {
                    rt::temp!(t, basic_string<i8>);
                    print_str(
                        print_string(
                            print_str(
                                basic_ostream::shl_usize(
                                    print_str(out as *mut basic_ostream, c"class C_".as_ptr()),
                                    stmt_id,
                                ),
                                c" { static { ".as_ptr(),
                            ),
                            {
                                Self::emit_op(
                                    t.p(),
                                    this,
                                    (*stmt).primary_op,
                                    mod_idx,
                                    stmt_id,
                                    (*stmt).target,
                                    ns_vars,
                                    /* allow_await= */ false,
                                );
                                t.live()
                            },
                        ),
                        c" } }\n".as_ptr(),
                    );
                }
            }
            WrapperKind::Eval => {
                let mut tgt = rt::room!(basic_string<i8>);
                Self::target_name(&raw mut tgt, this, (*stmt).target);
                let _tgt = rt::guard(&raw mut tgt);
                {
                    rt::temp!(t, basic_string<i8>);
                    print_str(
                        print_string(
                            print_str(
                                print_string(
                                    print_str(out as *mut basic_ostream, c"(0, eval)(\"import('".as_ptr()),
                                    &raw const tgt,
                                ),
                                c"').then(m => m.val, e => {})\"); try { eval(\"import.meta\"); } catch (e) {} "
                                    .as_ptr(),
                            ),
                            {
                                Self::emit_op(
                                    t.p(),
                                    this,
                                    (*stmt).primary_op,
                                    mod_idx,
                                    stmt_id,
                                    (*stmt).target,
                                    ns_vars,
                                    /* allow_await= */ true,
                                );
                                t.live()
                            },
                        ),
                        c"\n".as_ptr(),
                    );
                }
            }
            WrapperKind::PrepareStackTrace => {
                {
                    rt::temp!(t, basic_string<i8>);
                    print_str(print_string(print_str(out as *mut basic_ostream, c"{ Error.prepareStackTrace = (e, s) => { if (!globalThis.__pst) { globalThis.__pst = 1; try { ".as_ptr()), {
                        Self::emit_op(t.p(), this, (*stmt).primary_op, mod_idx, stmt_id, (*stmt).target, ns_vars, /* allow_await= */ false);
                        t.live()
                    }), c" } catch (e) {} finally { globalThis.__pst = 0; } } return s.length; }; try { new Error('x').stack; } finally { delete Error.prepareStackTrace; } }\n".as_ptr());
                }
            }
            WrapperKind::ObjectProtoThen => {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    print_str(print_string(print_str(print_string(print_str(out as *mut basic_ostream, c"try { Object.defineProperty(Object.prototype, 'then', { configurable: true, get() { delete Object.prototype.then; try { ".as_ptr()), {
                        Self::emit_op(t.p(), this, (*stmt).primary_op, mod_idx, stmt_id, (*stmt).target, ns_vars, /* allow_await= */ false);
                        t.live()
                    }), c" } catch (e) {} return undefined; } }); await {}; ".as_ptr()), {
                        Self::emit_op(t_2.p(), this, (*stmt).secondary_op, mod_idx, stmt_id, (*stmt).target, ns_vars, /* allow_await= */ true);
                        t_2.live()
                    }), c" } finally { delete Object.prototype.then; }\n".as_ptr());
                }
            }
            WrapperKind::PromiseThenPatch => {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    print_str(print_string(print_str(print_string(print_str(out as *mut basic_ostream, c"{ const __origThen = Promise.prototype.then; try { Promise.prototype.then = function(a, b) { Promise.prototype.then = __origThen; try { ".as_ptr()), {
                        Self::emit_op(t.p(), this, (*stmt).primary_op, mod_idx, stmt_id, (*stmt).target, ns_vars, /* allow_await= */ false);
                        t.live()
                    }), c" } catch (e) {} return __origThen.call(this, a, b); }; ".as_ptr()), {
                        Self::emit_op(t_2.p(), this, (*stmt).secondary_op, mod_idx, stmt_id, (*stmt).target, ns_vars, /* allow_await= */ true);
                        t_2.live()
                    }), c" } finally { Promise.prototype.then = __origThen; } }\n".as_ptr());
                }
            }
        }
        basic_ostringstream::str(ret, out);
    }

    pub unsafe fn build_module_source(
        ret: *mut basic_string<i8>,
        this: *const Self,
        mod_idx: usize,
        m: *const SourceModuleSpec,
        num_source: usize,
    ) {
        rt::object!(head = basic_ostringstream::construct());
        rt::object!(body = basic_ostringstream::construct());
        rt::scoped!(VectorStringAllocator, ns_vars = VectorStringAllocator::new());
        print_str(
            basic_ostream::shl_usize(
                print_str(
                    basic_ostream::shl_usize(
                        print_str(head as *mut basic_ostream, c"export const m".as_ptr()),
                        mod_idx,
                    ),
                    c"_val = ".as_ptr(),
                ),
                mod_idx.wrapping_add(1),
            ),
            c";\n".as_ptr(),
        );
        if ((*m).extra_export_flags as i32 & ExtraExportFlags::OmitBaseValExports as i32) != 0 {
            print_str(
                basic_ostream::shl_usize(
                    print_str(head as *mut basic_ostream, c"const val = ".as_ptr()),
                    mod_idx.wrapping_add(1),
                ),
                c";\n".as_ptr(),
            );
            print_str(
                basic_ostream::shl_usize(
                    print_str(head as *mut basic_ostream, c"let l_val = ".as_ptr()),
                    mod_idx.wrapping_add(10),
                ),
                c";\n".as_ptr(),
            );
            print_str(head as *mut basic_ostream, c"function fn() { return l_val; }\n".as_ptr());
            {
                rt::temp!(t, basic_string<i8>);
                print_str(
                    print_string(print_str(head as *mut basic_ostream, c"export * from '".as_ptr()), {
                        Self::source_target_name(t.p(), this, mod_idx.wrapping_add(1) as u8, num_source);
                        t.live()
                    }),
                    c"';\n".as_ptr(),
                );
            }
        } else {
            print_str(
                basic_ostream::shl_usize(
                    print_str(head as *mut basic_ostream, c"export const val = ".as_ptr()),
                    mod_idx.wrapping_add(1),
                ),
                c";\n".as_ptr(),
            );
            print_str(
                basic_ostream::shl_usize(
                    print_str(head as *mut basic_ostream, c"export let l_val = ".as_ptr()),
                    mod_idx.wrapping_add(10),
                ),
                c";\n".as_ptr(),
            );
            print_str(head as *mut basic_ostream, c"export function fn() { return l_val; }\n".as_ptr());
            print_str(
                head as *mut basic_ostream,
                c"export { val as \"quoted name\", l_val as \"another one\" };\n".as_ptr(),
            );
        }
        // Edges (must be generated first so ns_vars is populated for
        // then/statements).
        let mut eid: usize = 0;
        let mut has_circular_export = false;
        for edge in rt::each(
            VectorEdgeSpecAllocator::begin_const(&raw const (*m).edges).__i,
            VectorEdgeSpecAllocator::end_const(&raw const (*m).edges).__i,
        ) {
            eid = eid.wrapping_add(1);
            let mut dst = rt::room!(basic_string<i8>);
            Self::target_name(&raw mut dst, this, (*edge).target);
            let _dst = rt::guard(&raw mut dst);
            let is_synthetic = <basic_string<i8>>::find_str(&raw const dst, c".syn".as_ptr(), 0) != usize::MAX;
            match (*edge).kind {
                EdgeKind::StaticNamed => {
                    print_str(
                        print_string(
                            print_str(
                                basic_ostream::shl_usize(
                                    print_str(head as *mut basic_ostream, c"import { val as val_".as_ptr()),
                                    eid,
                                ),
                                c" } from '".as_ptr(),
                            ),
                            &raw const dst,
                        ),
                        c"';\n".as_ptr(),
                    );
                    print_str(
                        basic_ostream::shl_usize(print_str(body as *mut basic_ostream, c"try { val_".as_ptr()), eid),
                        c"; } catch (e) {}\n".as_ptr(),
                    );
                }
                EdgeKind::StaticLet => {
                    if is_synthetic {
                        print_str(
                            print_string(
                                print_str(
                                    basic_ostream::shl_usize(
                                        print_str(head as *mut basic_ostream, c"import { val as lv_".as_ptr()),
                                        eid,
                                    ),
                                    c" } from '".as_ptr(),
                                ),
                                &raw const dst,
                            ),
                            c"';\n".as_ptr(),
                        );
                    } else {
                        print_str(
                            print_string(
                                print_str(
                                    basic_ostream::shl_usize(
                                        print_str(head as *mut basic_ostream, c"import { l_val as lv_".as_ptr()),
                                        eid,
                                    ),
                                    c" } from '".as_ptr(),
                                ),
                                &raw const dst,
                            ),
                            c"';\n".as_ptr(),
                        );
                    }
                    print_str(
                        basic_ostream::shl_usize(print_str(body as *mut basic_ostream, c"try { lv_".as_ptr()), eid),
                        c"; } catch (e) {}\n".as_ptr(),
                    );
                }
                EdgeKind::StaticDefault => {
                    print_str(
                        print_string(
                            print_str(
                                basic_ostream::shl_usize(
                                    print_str(head as *mut basic_ostream, c"import def_".as_ptr()),
                                    eid,
                                ),
                                c" from '".as_ptr(),
                            ),
                            &raw const dst,
                        ),
                        c"';\n".as_ptr(),
                    );
                    print_str(
                        basic_ostream::shl_usize(
                            print_str(
                                basic_ostream::shl_usize(
                                    print_str(
                                        basic_ostream::shl_usize(
                                            print_str(body as *mut basic_ostream, c"try { typeof def_".as_ptr()),
                                            eid,
                                        ),
                                        c" === 'function' ? def_".as_ptr(),
                                    ),
                                    eid,
                                ),
                                c"() : def_".as_ptr(),
                            ),
                            eid,
                        ),
                        c"; } catch (e) {}\n".as_ptr(),
                    );
                }
                EdgeKind::StaticNamespace => {
                    print_str(
                        print_string(
                            print_str(
                                basic_ostream::shl_usize(
                                    print_str(head as *mut basic_ostream, c"import * as ns_".as_ptr()),
                                    eid,
                                ),
                                c" from '".as_ptr(),
                            ),
                            &raw const dst,
                        ),
                        c"';\n".as_ptr(),
                    );
                    {
                        rt::temp!(t, basic_string<i8>);
                        rt::temp!(t_2, basic_string<i8>);
                        add_str_move(t_2.p(), c"ns_".as_ptr(), {
                            to_string_usize(t.p(), eid);
                            t.live()
                        });
                        VectorStringAllocator::push_back_move_string_basic_string(&raw mut ns_vars, t_2.live());
                    }
                }
                EdgeKind::StaticDefaultAndNamespace => {
                    print_str(
                        print_string(
                            print_str(
                                basic_ostream::shl_usize(
                                    print_str(
                                        basic_ostream::shl_usize(
                                            print_str(head as *mut basic_ostream, c"import def_".as_ptr()),
                                            eid,
                                        ),
                                        c", * as ns_".as_ptr(),
                                    ),
                                    eid,
                                ),
                                c" from '".as_ptr(),
                            ),
                            &raw const dst,
                        ),
                        c"';\n".as_ptr(),
                    );
                    {
                        rt::temp!(t, basic_string<i8>);
                        rt::temp!(t_2, basic_string<i8>);
                        add_str_move(t_2.p(), c"ns_".as_ptr(), {
                            to_string_usize(t.p(), eid);
                            t.live()
                        });
                        VectorStringAllocator::push_back_move_string_basic_string(&raw mut ns_vars, t_2.live());
                    }
                    print_str(
                        basic_ostream::shl_usize(print_str(body as *mut basic_ostream, c"try { def_".as_ptr()), eid),
                        c"; } catch (e) {}\n".as_ptr(),
                    );
                }
                EdgeKind::StaticDefaultAndNamed => {
                    if is_synthetic {
                        print_str(
                            print_string(
                                print_str(
                                    basic_ostream::shl_usize(
                                        print_str(
                                            basic_ostream::shl_usize(
                                                print_str(head as *mut basic_ostream, c"import def_".as_ptr()),
                                                eid,
                                            ),
                                            c", { val as val_".as_ptr(),
                                        ),
                                        eid,
                                    ),
                                    c" } from '".as_ptr(),
                                ),
                                &raw const dst,
                            ),
                            c"';\n".as_ptr(),
                        );
                        print_str(
                            basic_ostream::shl_usize(
                                print_str(body as *mut basic_ostream, c"try { val_".as_ptr()),
                                eid,
                            ),
                            c"; } catch (e) {}\n".as_ptr(),
                        );
                    } else {
                        print_str(
                            print_string(
                                print_str(
                                    basic_ostream::shl_usize(
                                        print_str(
                                            basic_ostream::shl_usize(
                                                print_str(
                                                    basic_ostream::shl_usize(
                                                        print_str(head as *mut basic_ostream, c"import def_".as_ptr()),
                                                        eid,
                                                    ),
                                                    c", { val as val_".as_ptr(),
                                                ),
                                                eid,
                                            ),
                                            c", fn as fn_".as_ptr(),
                                        ),
                                        eid,
                                    ),
                                    c" } from '".as_ptr(),
                                ),
                                &raw const dst,
                            ),
                            c"';\n".as_ptr(),
                        );
                        print_str(
                            basic_ostream::shl_usize(
                                print_str(
                                    basic_ostream::shl_usize(
                                        print_str(body as *mut basic_ostream, c"try { fn_".as_ptr()),
                                        eid,
                                    ),
                                    c"(); val_".as_ptr(),
                                ),
                                eid,
                            ),
                            c"; } catch (e) {}\n".as_ptr(),
                        );
                    }
                }
                EdgeKind::StaticEmpty => {
                    print_str(
                        print_string(
                            print_str(head as *mut basic_ostream, c"import {} from '".as_ptr()),
                            &raw const dst,
                        ),
                        c"';\n".as_ptr(),
                    );
                }
                EdgeKind::StaticQuoted => {
                    if is_synthetic {
                        print_str(
                            print_string(
                                print_str(
                                    basic_ostream::shl_usize(
                                        print_str(head as *mut basic_ostream, c"import { val as q_".as_ptr()),
                                        eid,
                                    ),
                                    c" } from '".as_ptr(),
                                ),
                                &raw const dst,
                            ),
                            c"';\n".as_ptr(),
                        );
                        print_str(
                            basic_ostream::shl_usize(print_str(body as *mut basic_ostream, c"try { q_".as_ptr()), eid),
                            c"; } catch (e) {}\n".as_ptr(),
                        );
                    } else {
                        print_str(
                            print_string(
                                print_str(
                                    basic_ostream::shl_usize(
                                        print_str(
                                            basic_ostream::shl_usize(
                                                print_str(
                                                    head as *mut basic_ostream,
                                                    c"import { \"quoted name\" as q_".as_ptr(),
                                                ),
                                                eid,
                                            ),
                                            c", \"another one\" as q2_".as_ptr(),
                                        ),
                                        eid,
                                    ),
                                    c" } from '".as_ptr(),
                                ),
                                &raw const dst,
                            ),
                            c"';\n".as_ptr(),
                        );
                        print_str(
                            basic_ostream::shl_usize(
                                print_str(
                                    basic_ostream::shl_usize(
                                        print_str(body as *mut basic_ostream, c"try { q_".as_ptr()),
                                        eid,
                                    ),
                                    c"; q2_".as_ptr(),
                                ),
                                eid,
                            ),
                            c"; } catch (e) {}\n".as_ptr(),
                        );
                    }
                }
                EdgeKind::StaticBare => {
                    print_str(
                        print_string(print_str(head as *mut basic_ostream, c"import '".as_ptr()), &raw const dst),
                        c"';\n".as_ptr(),
                    );
                }
                EdgeKind::DeferNamespace => {
                    print_str(
                        print_string(
                            print_str(
                                basic_ostream::shl_usize(
                                    print_str(head as *mut basic_ostream, c"import defer * as defNs_".as_ptr()),
                                    eid,
                                ),
                                c" from '".as_ptr(),
                            ),
                            &raw const dst,
                        ),
                        c"';\n".as_ptr(),
                    );
                    {
                        rt::temp!(t, basic_string<i8>);
                        rt::temp!(t_2, basic_string<i8>);
                        add_str_move(t_2.p(), c"defNs_".as_ptr(), {
                            to_string_usize(t.p(), eid);
                            t.live()
                        });
                        VectorStringAllocator::push_back_move_string_basic_string(&raw mut ns_vars, t_2.live());
                    }
                }
                EdgeKind::SourceStatic => {
                    {
                        rt::temp!(t, basic_string<i8>);
                        print_str(
                            print_string(
                                print_str(
                                    basic_ostream::shl_usize(
                                        print_str(head as *mut basic_ostream, c"import source src_".as_ptr()),
                                        eid,
                                    ),
                                    c" from '".as_ptr(),
                                ),
                                {
                                    if ((*edge).target & 7) == 7 {
                                        <basic_string<i8>>::construct_copy(t.p(), &raw const dst);
                                    } else {
                                        Self::source_target_name(t.p(), this, (*edge).target, num_source);
                                    }
                                    t.live()
                                },
                            ),
                            c"';\n".as_ptr(),
                        );
                    }
                    print_str(
                        basic_ostream::shl_usize(print_str(body as *mut basic_ostream, c"try { src_".as_ptr()), eid),
                        c"; } catch (e) {}\n".as_ptr(),
                    );
                }
                EdgeKind::ExportStar => {
                    print_str(
                        print_string(
                            print_str(head as *mut basic_ostream, c"export * from '".as_ptr()),
                            &raw const dst,
                        ),
                        c"';\n".as_ptr(),
                    );
                }
                EdgeKind::ExportNamed => {
                    print_str(
                        print_string(
                            print_str(
                                basic_ostream::shl_usize(
                                    print_str(head as *mut basic_ostream, c"export { val as re_val_".as_ptr()),
                                    eid,
                                ),
                                c" } from '".as_ptr(),
                            ),
                            &raw const dst,
                        ),
                        c"';\n".as_ptr(),
                    );
                }
                EdgeKind::ExportNamespace => {
                    print_str(
                        print_string(
                            print_str(
                                basic_ostream::shl_usize(
                                    print_str(head as *mut basic_ostream, c"export * as re_ns_".as_ptr()),
                                    eid,
                                ),
                                c" from '".as_ptr(),
                            ),
                            &raw const dst,
                        ),
                        c"';\n".as_ptr(),
                    );
                }
                EdgeKind::ExportMissing => {
                    if ((*edge).target & 3) == 0 {
                        print_str(
                            print_string(
                                print_str(
                                    basic_ostream::shl_usize(
                                        print_str(head as *mut basic_ostream, c"export { missing_symbol_".as_ptr()),
                                        eid,
                                    ),
                                    c" } from '".as_ptr(),
                                ),
                                &raw const dst,
                            ),
                            c"';\n".as_ptr(),
                        );
                    } else {
                        print_str(
                            print_string(
                                print_str(
                                    basic_ostream::shl_usize(
                                        print_str(head as *mut basic_ostream, c"export { default as re_def_".as_ptr()),
                                        eid,
                                    ),
                                    c" } from '".as_ptr(),
                                ),
                                &raw const dst,
                            ),
                            c"';\n".as_ptr(),
                        );
                    }
                }
                EdgeKind::ExportCircular => {
                    if !has_circular_export {
                        has_circular_export = true;
                        {
                            rt::temp!(t, basic_string<i8>);
                            print_str(
                                print_string(
                                    print_str(head as *mut basic_ostream, c"export { circular_x } from '".as_ptr()),
                                    {
                                        Self::source_target_name(t.p(), this, (*edge).target, num_source);
                                        t.live()
                                    },
                                ),
                                c"';\n".as_ptr(),
                            );
                        }
                    } else {
                        print_str(
                            print_string(
                                print_str(
                                    basic_ostream::shl_usize(
                                        print_str(head as *mut basic_ostream, c"export { val as re_val_".as_ptr()),
                                        eid,
                                    ),
                                    c" } from '".as_ptr(),
                                ),
                                &raw const dst,
                            ),
                            c"';\n".as_ptr(),
                        );
                    }
                }
            }
        }
        if !has_circular_export && ((*m).extra_export_flags as i32 & ExtraExportFlags::OmitBaseValExports as i32) == 0 {
            print_str(
                basic_ostream::shl_usize(
                    print_str(head as *mut basic_ostream, c"export const circular_x = ".as_ptr()),
                    mod_idx.wrapping_add(1),
                ),
                c";\n".as_ptr(),
            );
        }
        // Composable thenable namespace export.
        if !matches!((*m).then_export.settle, ThenSettleKind::None) {
            {
                rt::temp!(t, basic_string<i8>);
                print_str(
                    print_string(
                        print_str(
                            print_str(head as *mut basic_ostream, c"export function then(resolve, reject) { ".as_ptr()),
                            c"if ((globalThis.__thenDepth = (globalThis.__thenDepth || 0) + 1) <= 4) { try { ".as_ptr(),
                        ),
                        {
                            Self::emit_op(
                                t.p(),
                                this,
                                (*m).then_export.side_effect,
                                mod_idx,
                                0,
                                (*m).then_export.target,
                                &raw const ns_vars,
                                /* allow_await= */ false,
                            );
                            t.live()
                        },
                    ),
                    c" } finally { --globalThis.__thenDepth; } } else { --globalThis.__thenDepth; } ".as_ptr(),
                );
            }
            match (*m).then_export.settle {
                ThenSettleKind::None => {
                    unreachable!();
                }
                ThenSettleKind::Resolve => {
                    print_str(
                        head as *mut basic_ostream,
                        c"if (typeof resolve === 'function') resolve(42); }\n".as_ptr(),
                    );
                }
                ThenSettleKind::Reject => {
                    print_str(
                        head as *mut basic_ostream,
                        c"if (typeof reject === 'function') reject(new Error('then rejects')); }\n".as_ptr(),
                    );
                }
                ThenSettleKind::AsyncResolve => {
                    print_str(
                        head as *mut basic_ostream,
                        c"Promise.resolve().then(() => { if (typeof resolve === 'function') resolve(42); }); }\n"
                            .as_ptr(),
                    );
                }
            }
        }
        // Default export.
        match (*m).default_export {
            DefaultExportKind::Function => {
                print_str(
                    basic_ostream::shl_usize(
                        print_str(
                            head as *mut basic_ostream,
                            c"export default function defFn() { return 'default_m".as_ptr(),
                        ),
                        mod_idx,
                    ),
                    c"'; }\n".as_ptr(),
                );
            }
            DefaultExportKind::Class => {
                print_str(head as *mut basic_ostream, c"export default class { static v = 1; }\n".as_ptr());
            }
            DefaultExportKind::AsyncFunction => {
                print_str(
                    head as *mut basic_ostream,
                    c"export default async function () { await 0; return 1; }\n".as_ptr(),
                );
            }
            DefaultExportKind::Generator => {
                print_str(head as *mut basic_ostream, c"export default function* () { yield 1; }\n".as_ptr());
            }
            DefaultExportKind::IIFE => {
                print_str(head as *mut basic_ostream, c"export default (() => ({ defVal: 99 }))();\n".as_ptr());
            }
            DefaultExportKind::ConditionalThrowIIFE => {
                print_str(head as *mut basic_ostream, c"export default (() => { if (globalThis.__throwDef) throw new Error('default throws'); return 1; })();\n".as_ptr());
            }
            DefaultExportKind::AliasFn => {
                print_str(head as *mut basic_ostream, c"export { fn as default };\n".as_ptr());
            }
            DefaultExportKind::ObjectLiteral => {
                print_str(head as *mut basic_ostream, c"export default { defVal: 99 };\n".as_ptr());
            }
        }
        // Extra export declarations.
        if ((*m).extra_export_flags as i32 & ExtraExportFlags::ExtraQuotedNames as i32) != 0 {
            print_str(head as *mut basic_ostream, c"export { fn as \"extra quoted\" };\n".as_ptr());
        }
        if ((*m).extra_export_flags as i32 & ExtraExportFlags::ExtraHoistedAndClass as i32) != 0 {
            print_str(
                head as *mut basic_ostream,
                c"export var hoisted = 1;\nexport class Klass { static s = 1; }\n".as_ptr(),
            );
        }
        if ((*m).extra_export_flags as i32 & ExtraExportFlags::ExtraAsyncAndGenerator as i32) != 0 {
            print_str(
                print_str(head as *mut basic_ostream, c"export async function afn() { await 0; }\n".as_ptr()),
                c"export function* gen() { yield 1; }\n".as_ptr(),
            );
        }
        if ((*m).extra_export_flags as i32 & ExtraExportFlags::ExtraLateLetAndDestructuring as i32) != 0 {
            print_str(
                print_str(head as *mut basic_ostream, c"export let late; late = 1;\n".as_ptr()),
                c"export const { d1, d2 = 2 } = { d1: 1 };\n".as_ptr(),
            );
        }
        // Composable statements.
        let mut i: usize = 0;
        while i < VectorStmtSpecAllocator::size(&raw const (*m).statements) {
            {
                rt::temp!(t, basic_string<i8>);
                Self::emit_stmt(
                    t.p(),
                    this,
                    VectorStmtSpecAllocator::index_const(&raw const (*m).statements, i),
                    mod_idx,
                    i + 1,
                    &raw const ns_vars,
                );
                print_string(body as *mut basic_ostream, t.live());
            }
            i += 1;
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            basic_ostringstream::str(t.p(), head);
            add_move_move(ret, t.live(), {
                basic_ostringstream::str(t_2.p(), body);
                t_2.live()
            });
        }
    }

    pub unsafe fn ensure_instantiated_and_bind_namespace(
        this: *mut Self,
        context: Local<Context>,
        target_mod: Local<Module>,
        phase: ModuleImportPhase,
        global_name: *const i8,
    ) -> bool {
        rt::object!(
            try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
                >
            ))
        );
        if (Module::get_status(Local::<Module>::arrow(&raw const target_mod)) as i32)
            < ModuleStatus::Instantiated as i32
        {
            use_2!(Use::new::<Maybe<bool>>(&mut Module::instantiate_module_2(
                Local::<Module>::arrow(&raw const target_mod),
                context,
                Some(Self::resolve_module_callback_plain),
                Some(Self::resolve_module_source_callback_plain)
            )));
        }
        if (Module::get_status(Local::<Module>::arrow(&raw const target_mod)) as i32)
            < ModuleStatus::Instantiated as i32
            || Isolate::is_execution_terminating(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
                >,
            ))
        {
            return false;
        }
        let ns = Module::get_module_namespace(Local::<Module>::arrow(&raw const target_mod), phase);
        let key =
            MaybeLocal::<String>::to_local_checked(
                &mut String::new_from_utf8(
                    WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
                    >::isolate(
                        this as *const WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
                        >,
                    ),
                    global_name,
                    NewStringType::Normal,
                    -1,
                ),
            );
        Object::set(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
            context,
            Local::<Value>::from_local(key),
            ns,
        )
        .from_maybe(&false)
            && !Isolate::is_execution_terminating(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
                >,
            ))
    }

    pub unsafe fn verify_all_modules(this: *const Self) {
        let mut any_new_ns = false;
        let mut begin = MapModuleStringBasicString::begin_const(&raw const (*this).module_map);
        let end = MapModuleStringBasicString::end_const(&raw const (*this).module_map);
        while ne_tree_const_iterator::<
            basic_string<i8>,
            Global<Module>,
            __tree_node<ValueTypeModuleStringBasicString, PairStringBasicStringConstModule>,
        >(begin, end)
        {
            'next: {
                let pair = __map_const_iterator::<TreeConstIteratorStringValueTypeModule>::deref(&raw const begin);
                let mod_ = PersistentBase::<Module>::get(
                    &raw const (*pair).second as *const PersistentBase<Module>,
                    WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
                    >::isolate(
                        this as *const WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
                        >,
                    ),
                );
                let i_mod = Utils::open_direct_handle_module(Local::<Module>::deref(&raw const mod_));
                if (module::Module::status(i_mod.arrow().arrow().arrow()) as i32) < module::ModuleStatus::Linked as i32
                {
                    break 'next;
                }
                let has_eval_ns = !is_undefined(module::Module::module_namespace(i_mod.arrow().arrow().arrow()).base)
                    && is_js_module_namespace(Cell::value(
                        cast::<TaggedCellUnion, Tagged<Cell>, Cell, Union<Cell, Undefined>>(
                            module::Module::module_namespace(i_mod.arrow().arrow().arrow()),
                        )
                        .arrow(),
                    ));
                let has_defer_ns =
                    !is_undefined(module::Module::deferred_module_namespace(i_mod.arrow().arrow().arrow()).base)
                        && is_js_module_namespace(Cell::value(
                            cast::<TaggedCellUnion, Tagged<Cell>, Cell, Union<Cell, Undefined>>(
                                module::Module::deferred_module_namespace(i_mod.arrow().arrow().arrow()),
                            )
                            .arrow(),
                        ));
                let it =
                    MapExportSnapshot::find(&raw mut (*(this as *mut Self)).export_snapshots, &raw const (*pair).first);
                if eq::<
                    basic_string<i8>,
                    ExportSnapshot,
                    __tree_node<ValueTypeExportSnapshot, PairStringBasicStringConstExportSnapshot>,
                >(it, MapExportSnapshot::end(&raw mut (*(this as *mut Self)).export_snapshots))
                {
                    if has_eval_ns || has_defer_ns {
                        any_new_ns = true;
                    }
                } else if (has_eval_ns
                    && !(*__map_iterator::<TreeIteratorExportSnapshot>::arrow(&raw const it)).second.has_eval_ns)
                    || (has_defer_ns
                        && !(*__map_iterator::<TreeIteratorExportSnapshot>::arrow(&raw const it)).second.has_defer_ns)
                {
                    any_new_ns = true;
                }
            }
            __map_const_iterator::<TreeConstIteratorStringValueTypeModule>::inc(&raw mut begin);
        }
        let mut begin_2 = MapModuleStringBasicString::begin_const(&raw const (*this).module_map);
        let end_2 = MapModuleStringBasicString::end_const(&raw const (*this).module_map);
        while ne_tree_const_iterator::<
            basic_string<i8>,
            Global<Module>,
            __tree_node<ValueTypeModuleStringBasicString, PairStringBasicStringConstModule>,
        >(begin_2, end_2)
        {
            let pair = __map_const_iterator::<TreeConstIteratorStringValueTypeModule>::deref(&raw const begin_2);
            let mod_ =
                PersistentBase::<Module>::get(
                    &raw const (*pair).second as *const PersistentBase<Module>,
                    WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
                    >::isolate(
                        this as *const WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
                        >,
                    ),
                );
            let status = Module::get_status(Local::<Module>::arrow(&raw const mod_));
            let _cmp = cmp_ne_impl_module_status(status, ModuleStatus::Instantiating);
            rt::check!(_cmp, v8_fatal, c"status != v8::Module::kInstantiating");
            if matches!(status, ModuleStatus::Errored) {
                check!(
                    !Module::get_exception(Local::<Module>::arrow(&raw const mod_)).base.base.is_empty(),
                    c"!mod->GetException().IsEmpty()"
                );
            }
            let i_mod = Utils::open_direct_handle_module(Local::<Module>::deref(&raw const mod_));
            if module::Module::status(i_mod.arrow().arrow().arrow()) as i32 >= module::ModuleStatus::Linked as i32 {
                let nof = HashTableBase::number_of_elements(
                    module::Module::exports(i_mod.arrow().arrow().arrow()).arrow() as *const HashTableBase,
                ) as i32;
                let has_eval_ns = !is_undefined(module::Module::module_namespace(i_mod.arrow().arrow().arrow()).base)
                    && is_js_module_namespace(Cell::value(
                        cast::<TaggedCellUnion, Tagged<Cell>, Cell, Union<Cell, Undefined>>(
                            module::Module::module_namespace(i_mod.arrow().arrow().arrow()),
                        )
                        .arrow(),
                    ));
                let has_defer_ns =
                    !is_undefined(module::Module::deferred_module_namespace(i_mod.arrow().arrow().arrow()).base)
                        && is_js_module_namespace(Cell::value(
                            cast::<TaggedCellUnion, Tagged<Cell>, Cell, Union<Cell, Undefined>>(
                                module::Module::deferred_module_namespace(i_mod.arrow().arrow().arrow()),
                            )
                            .arrow(),
                        ));
                let PairStringValueTypeTreeIteratorMapIteratorExportSnapshot { first: it, second: inserted } =
                    MapExportSnapshot::emplace::<
                        *const basic_string<i8>,
                        *mut ExportSnapshot,
                        __tree_node<ValueTypeExportSnapshot, PairStringBasicStringConstExportSnapshot>,
                        *const basic_string<i8>,
                        ExportSnapshot,
                        (),
                        (),
                        UniquePtrStringValueTypeTreeNodeExportSnapshot,
                    >(
                        &raw mut (*(this as *mut Self)).export_snapshots,
                        &raw const (*pair).first,
                        &mut ExportSnapshot { num_elements: nof, has_eval_ns, has_defer_ns },
                    );
                if !inserted {
                    if (*__map_iterator::<TreeIteratorExportSnapshot>::arrow(&raw const it)).second.finalized()
                        || !any_new_ns
                    {
                        check_eq!(
                            nof,
                            (*__map_iterator::<TreeIteratorExportSnapshot>::arrow(&raw const it)).second.num_elements,
                            c"nof == it->second.num_elements"
                        );
                    }
                    (*__map_iterator::<TreeIteratorExportSnapshot>::arrow(&raw const it)).second.num_elements = nof;
                    (*__map_iterator::<TreeIteratorExportSnapshot>::arrow(&raw const it)).second.has_eval_ns =
                        (*__map_iterator::<TreeIteratorExportSnapshot>::arrow(&raw const it)).second.has_eval_ns
                            || has_eval_ns;
                    (*__map_iterator::<TreeIteratorExportSnapshot>::arrow(&raw const it)).second.has_defer_ns =
                        (*__map_iterator::<TreeIteratorExportSnapshot>::arrow(&raw const it)).second.has_defer_ns
                            || has_defer_ns;
                }
            }
            __map_const_iterator::<TreeConstIteratorStringValueTypeModule>::inc(&raw mut begin_2);
        }
    }

    pub unsafe fn run_script_ignoring_exceptions(
        this: *mut Self,
        context: Local<Context>,
        source: *const basic_string<i8>,
    ) {
        if Isolate::is_execution_terminating(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
            >,
        )) {
            return;
        }
        rt::object!(
            try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
                >
            ))
        );
        let mut src_str = Local::<String>::new();
        if !MaybeLocal::<String>::to_local(&String::new_from_utf8(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin>), <basic_string<i8>>::c_str(source), NewStringType::Normal, -1), &raw mut src_str) {
            return;
        }
        if Isolate::is_execution_terminating(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
            >,
        )) {
            return;
        }
        let mut script = Local::<Script>::new();
        if !MaybeLocal::<Script>::to_local(
            &Script::compile(context, src_str, std::ptr::null_mut::<ScriptOrigin>()),
            &raw mut script,
        ) {
            return;
        }
        if Isolate::is_execution_terminating(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
            >,
        )) {
            return;
        }
        use_2!(Use::new::<MaybeLocal<Value>>(&mut Script::run(Local::<Script>::arrow(&raw const script), context)));
    }

    pub unsafe fn fuzz_module_graph(this: *mut Self, spec_: *const ModuleGraphSpec) {
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
            >,
        )));
        *ACTIVE_INSTANCE.p() = this;
        (*this).allow_terminate = true;
        (*this).dynamic_import_count = 0;
        VectorStringAllocator::clear_2(&raw mut (*this).module_names);
        MapModuleStringBasicString::clear(&raw mut (*this).module_map);
        MapExportSnapshot::clear_3(&raw mut (*this).export_snapshots);
        let global_template = ObjectTemplate::make(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin>), Local::<FunctionTemplate>::new());
        Template::set_isolate(Local::<ObjectTemplate>::arrow(&raw const global_template) as *mut Template, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin>), c"terminate".as_ptr(), Local::<Data>::from_local_function_template(FunctionTemplate::make(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin>), Some(Self::terminate_callback), Local::<Data>::new(), Local::<Signature>::new(), 0, ConstructorBehavior::Allow, SideEffectType::HasSideEffect, std::ptr::null::<CFunction>(), 0, 0, 0)), NONE);
        let context = Context::make(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin>), std::ptr::null_mut::<ExtensionConfiguration>(), MaybeLocal::<ObjectTemplate>::from_local(global_template), MaybeLocal::<Value>::new(), DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()), std::ptr::null_mut::<v8_microtask_queue::MicrotaskQueue>(), DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()), DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()));
        rt::object!(context_scope = ContextScope::construct(context));
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"globalThis.__nsReaders = {};globalThis.__accessNs = function(ns, id) {  const fn = (globalThis.__nsReaders[id] ??= new Function('ns',    'for (let i = 0; i < 4; i++) {' +    '  try { ns.val; } catch (e) {}' +    '  try { ns.l_val; } catch (e) {}' +    '  try { ns.fn; } catch (e) {}' +    '  try { ns.default; } catch (e) {}' +    '  try { ns.then; } catch (e) {}' +    '  try { ns[\"quoted name\"]; } catch (e) {}' +    '  try { ns[\"another one\"]; } catch (e) {}' +    '  try { ns.hoisted; } catch (e) {}' +    '  try { ns.Klass; } catch (e) {}' +    '  try { ns.afn; } catch (e) {}' +    '  try { ns.gen; } catch (e) {}' +    '  try { ns.late; } catch (e) {}' +    '  try { ns.d1; } catch (e) {}' +    '  try { ns.d2; } catch (e) {}' +    '}'));  fn(ns);  for (let i = 0; i < 4; i++) {    try { ns.val; } catch (e) {}    try { ns.l_val; } catch (e) {}    try { ns.default; } catch (e) {}    try { ns.then; } catch (e) {}    try { ns['quoted name']; } catch (e) {}    try { ns.hoisted; } catch (e) {}  }};".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::run_script_ignoring_exceptions(this, context, t.live());
        }
        let num_source = VectorSourceModuleSpecAllocator::size(&raw const (*spec_).source_modules);
        let num_synth = VectorSyntheticModuleKindAllocator::size(&raw const (*spec_).synthetic_modules);
        if num_source == 0 {
            return;
        }
        for i in 0..num_source {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                add_move_str(
                    t_2.p(),
                    {
                        add_str_move(t_3.p(), c"./m".as_ptr(), {
                            to_string_usize(t.p(), i);
                            t.live()
                        });
                        t_3.live()
                    },
                    c".mjs".as_ptr(),
                );
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*this).module_names, t_2.live());
            }
        }
        for j in 0..num_synth {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                add_move_str(
                    t_3.p(),
                    {
                        add_str_move(t_2.p(), c"./s".as_ptr(), {
                            to_string_usize(t.p(), j);
                            t.live()
                        });
                        t_2.live()
                    },
                    c".syn".as_ptr(),
                );
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*this).module_names, t_3.live());
            }
        }
        // 1. Compile all source text modules.
        for i in 0..num_source {
            let mut name = rt::room!(basic_string<i8>);
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                add_str_move(t_2.p(), c"./m".as_ptr(), {
                    to_string_usize(t.p(), i);
                    t.live()
                });
                add_move_str(&raw mut name, t_2.live(), c".mjs".as_ptr());
            }
            let _name = rt::guard(&raw mut name);
            rt::object!(
                basic_string<i8>,
                source_code = Self::build_module_source(
                    this,
                    i,
                    VectorSourceModuleSpecAllocator::index_const(&raw const (*spec_).source_modules, i),
                    num_source
                )
            );
            rt::object!(
                try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
                    >
                ))
            );
            let url_str =
                MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
                    WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
                    >::isolate(
                        this as *const WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
                        >,
                    ),
                    <basic_string<i8>>::c_str(&raw const name),
                    NewStringType::Normal,
                    -1,
                ));
            let mut src_str = Local::<String>::new();
            if !MaybeLocal::<String>::to_local(
                &String::new_from_utf8(
                    WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
                    >::isolate(
                        this as *const WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
                        >,
                    ),
                    <basic_string<i8>>::c_str(source_code),
                    NewStringType::Normal,
                    -1,
                ),
                &raw mut src_str,
            ) {
                continue;
            }
            rt::local!(
                origin = ScriptOrigin::construct(
                    Local::<Value>::from_local(url_str),
                    0,
                    0,
                    false,
                    -1,
                    Local::<Value>::new(),
                    false,
                    false,
                    true,
                    Local::<Data>::new()
                )
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(
                    src_str,
                    origin,
                    std::ptr::null_mut::<CachedData>(),
                    std::ptr::null_mut::<ConsumeCodeCacheTask>()
                )
            );
            let mut mod_ = Local::<Module>::new();
            if MaybeLocal::<Module>::to_local(
                &ScriptCompiler::compile_module(
                    WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
                    >::isolate(
                        this as *const WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
                        >,
                    ),
                    &raw mut source,
                    ScriptCompiler::NO_COMPILE_OPTIONS,
                    NoCacheReason::NoCacheNoReason,
                ),
                &raw mut mod_,
            ) {
                MapModuleStringBasicString::emplace::<
                    *mut basic_string<i8>,
                    *mut Global<Module>,
                    __tree_node<ValueTypeModuleStringBasicString, PairStringBasicStringConstModule>,
                    *mut basic_string<i8>,
                    Global<Module>,
                    (),
                    (),
                    UniquePtrStringValueTypeTreeNodeModule,
                >(
                    &raw mut (*this).module_map,
                    &raw mut name,
                    &mut rt::scoped(Global::<Module>::with_isolate(
                        WithIsolateScopeMixinVtable::<
                            WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
                        >::isolate(
                            this as *const WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
                            >,
                        ),
                        mod_,
                    ))
                    .0,
                );
            }
        }
        // 2. Create synthetic modules.
        let default_export_name = String::new_from_utf8_literal_with_type::<8, 8>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin>), rt::literal(b"default\0"), NewStringType::Normal);
        let val_export_name = String::new_from_utf8_literal_with_type::<4, 4>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin>), rt::literal(b"val\0"), NewStringType::Normal);
        rt::object!(
            synth_exports = VectorStringLocalAllocator::construct_from_initializer_list(initializer_list::<
                Local<String>,
            > {
                __begin: &[default_export_name, val_export_name] as *const [Local<String>; 2] as *const Local<String>,
                __size: 2
            })
        );
        for j in 0..num_synth {
            let mut name = rt::room!(basic_string<i8>);
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                add_str_move(t_2.p(), c"./s".as_ptr(), {
                    to_string_usize(t.p(), j);
                    t.live()
                });
                add_move_str(&raw mut name, t_2.live(), c".syn".as_ptr());
            }
            let _name = rt::guard(&raw mut name);
            let name_str =
                MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
                    WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
                    >::isolate(
                        this as *const WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
                        >,
                    ),
                    <basic_string<i8>>::c_str(&raw const name),
                    NewStringType::Normal,
                    -1,
                ));
            let host_options =
                Local::<Data>::from_local_integer(Integer::make(
                    WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
                    >::isolate(
                        this as *const WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
                        >,
                    ),
                    *VectorSyntheticModuleKindAllocator::index_const(&raw const (*spec_).synthetic_modules, j) as i32,
                ));
            let synth =
                Module::create_synthetic_module(
                    WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
                    >::isolate(
                        this as *const WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
                        >,
                    ),
                    name_str,
                    &SpanStringLocalConst::from_r_vector_ref(synth_exports),
                    Some(Self::synthetic_module_evaluation_steps_plain),
                    host_options,
                );
            MapModuleStringBasicString::emplace::<
                *mut basic_string<i8>,
                *mut Global<Module>,
                __tree_node<ValueTypeModuleStringBasicString, PairStringBasicStringConstModule>,
                *mut basic_string<i8>,
                Global<Module>,
                (),
                (),
                UniquePtrStringValueTypeTreeNodeModule,
            >(
                &raw mut (*this).module_map,
                &raw mut name,
                &mut rt::scoped(Global::<Module>::with_isolate(
                    WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
                    >::isolate(
                        this as *const WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
                        >,
                    ),
                    synth,
                ))
                .0,
            );
        }
        if MapModuleStringBasicString::empty(&raw const (*this).module_map) {
            return;
        }
        // 3. Execute multi-step driver actions.
        for action in rt::each(
            VectorDriverActionSpecAllocator::begin_const(&raw const (*spec_).actions).__i,
            VectorDriverActionSpecAllocator::end_const(&raw const (*spec_).actions).__i,
        ) {
            let mut target_name = rt::room!(basic_string<i8>);
            Self::target_name(&raw mut target_name, this, (*action).target);
            let _target_name = rt::guard(&raw mut target_name);
            let it = MapModuleStringBasicString::find(&raw mut (*this).module_map, &raw const target_name);
            if eq::<
                basic_string<i8>,
                Global<Module>,
                __tree_node<ValueTypeModuleStringBasicString, PairStringBasicStringConstModule>,
            >(it, MapModuleStringBasicString::end(&raw mut (*this).module_map))
            {
                continue;
            }
            let target_mod =
                PersistentBase::<Module>::get(
                    &raw mut (*__map_iterator::<TreeIteratorModuleStringValueType>::arrow(&raw const it)).second
                        as *const PersistentBase<Module>,
                    WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
                    >::isolate(
                        this as *const WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
                        >,
                    ),
                );
            match (*action).kind {
                DriverActionKind::Instantiate => {
                    rt::object!(
                        try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                            WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
                        >::isolate(
                            this as *const WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
                            >
                        ))
                    );
                    use_!(Use::new::<Maybe<bool>>(&mut Module::instantiate_module_2(
                        Local::<Module>::arrow(&raw const target_mod),
                        context,
                        Some(Self::resolve_module_callback_plain),
                        Some(Self::resolve_module_source_callback_plain)
                    )));
                }
                DriverActionKind::Evaluate => {
                    rt::object!(
                        try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                            WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
                        >::isolate(
                            this as *const WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
                            >
                        ))
                    );
                    if Module::instantiate_module_2(
                        Local::<Module>::arrow(&raw const target_mod),
                        context,
                        Some(Self::resolve_module_callback_plain),
                        Some(Self::resolve_module_source_callback_plain),
                    )
                    .from_maybe(&false)
                        && !Isolate::is_execution_terminating(WithIsolateScopeMixinVtable::<
                            WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
                        >::isolate(
                            this as *const WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
                            >,
                        ))
                    {
                        use_2!(Use::new::<MaybeLocal<Promise>>(&mut Module::evaluate(
                            Local::<Module>::arrow(&raw const target_mod),
                            context
                        )));
                    }
                }
                DriverActionKind::EvaluateForImportDefer => {
                    rt::object!(
                        try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                            WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
                        >::isolate(
                            this as *const WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
                            >
                        ))
                    );
                    if Module::instantiate_module_2(
                        Local::<Module>::arrow(&raw const target_mod),
                        context,
                        Some(Self::resolve_module_callback_plain),
                        Some(Self::resolve_module_source_callback_plain),
                    )
                    .from_maybe(&false)
                        && !Isolate::is_execution_terminating(WithIsolateScopeMixinVtable::<
                            WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
                        >::isolate(
                            this as *const WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
                            >,
                        ))
                    {
                        use_2!(Use::new::<MaybeLocal<Promise>>(&mut Module::evaluate_for_import_defer(
                            Local::<Module>::arrow(&raw const target_mod),
                            context
                        )));
                    }
                }
                DriverActionKind::EvaluateWithMicrotaskTerminate => {
                    rt::object!(
                        try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                            WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
                        >::isolate(
                            this as *const WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
                            >
                        ))
                    );
                    if Module::instantiate_module_2(
                        Local::<Module>::arrow(&raw const target_mod),
                        context,
                        Some(Self::resolve_module_callback_plain),
                        Some(Self::resolve_module_source_callback_plain),
                    )
                    .from_maybe(&false)
                        && !Isolate::is_execution_terminating(WithIsolateScopeMixinVtable::<
                            WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
                        >::isolate(
                            this as *const WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
                            >,
                        ))
                    {
                        {
                            rt::temp!(t, basic_string<i8>);
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
                                c"Promise.resolve().then(() => { terminate(); });".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            Self::run_script_ignoring_exceptions(this, context, t.live());
                        }
                        if !Isolate::is_execution_terminating(WithIsolateScopeMixinVtable::<
                            WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
                        >::isolate(
                            this as *const WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
                            >,
                        )) {
                            use_2!(Use::new::<MaybeLocal<Promise>>(&mut Module::evaluate(
                                Local::<Module>::arrow(&raw const target_mod),
                                context
                            )));
                        }
                    }
                }
                DriverActionKind::GetNamespaceAndAccess => {
                    if Self::ensure_instantiated_and_bind_namespace(
                        this,
                        context,
                        target_mod,
                        ModuleImportPhase::Evaluation,
                        c"__ns".as_ptr(),
                    ) {
                        {
                            rt::temp!(t, basic_string<i8>);
                            rt::temp!(t_2, basic_string<i8>);
                            add_move_str(t_2.p(), {
                                add_str(t.p(), c"try { globalThis.__accessNs(__ns, '".as_ptr(), &raw const target_name);
                                t.live()
                            }, c"'); } catch (e) {} try { for (const k of Reflect.ownKeys(__ns)) { try { __ns[k]; } catch (e) {} try { Object.getOwnPropertyDescriptor(__ns, k); } catch (e) {} } } catch (e) {} try { Object.keys(__ns); } catch (e) {}".as_ptr());
                            Self::run_script_ignoring_exceptions(this, context, t_2.live());
                        }
                    }
                }
                DriverActionKind::GetDeferNamespaceAndAccess => {
                    if Self::ensure_instantiated_and_bind_namespace(
                        this,
                        context,
                        target_mod,
                        ModuleImportPhase::Defer,
                        c"__def_ns".as_ptr(),
                    ) {
                        {
                            rt::temp!(t, basic_string<i8>);
                            rt::temp!(t_2, basic_string<i8>);
                            add_move_str(t_2.p(), {
                                add_str(t.p(), c"try { __def_ns.then; } catch (e) {} try { __def_ns[Symbol.toStringTag]; } catch (e) {} try { globalThis.__accessNs(__def_ns, 'defer_".as_ptr(), &raw const target_name);
                                t.live()
                            }, c"'); } catch (e) {} try { for (const k of Reflect.ownKeys(__def_ns)) { try { __def_ns[k]; } catch (e) {} try { Object.getOwnPropertyDescriptor(__def_ns, k); } catch (e) {} } } catch (e) {} try { Object.keys(__def_ns); } catch (e) {}".as_ptr());
                            Self::run_script_ignoring_exceptions(this, context, t_2.live());
                        }
                    }
                }
                DriverActionKind::GetDeferNamespaceAndAccessWithTerminate => {
                    if Self::ensure_instantiated_and_bind_namespace(
                        this,
                        context,
                        target_mod,
                        ModuleImportPhase::Defer,
                        c"__def_ns".as_ptr(),
                    ) {
                        {
                            rt::temp!(t, basic_string<i8>);
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
                                c"Promise.resolve().then(() => { terminate(); }); try { __def_ns.val; } catch (e) {}"
                                    .as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            Self::run_script_ignoring_exceptions(this, context, t.live());
                        }
                    }
                }
                DriverActionKind::DynamicImportJS => {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    add_move_str(
                        t_2.p(),
                        {
                            add_str(t.p(), c"import('".as_ptr(), &raw const target_name);
                            t.live()
                        },
                        c"').then(m => m.val, e => {});".as_ptr(),
                    );
                    Self::run_script_ignoring_exceptions(this, context, t_2.live());
                }
                DriverActionKind::DynamicImportDeferJS => {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    add_move_str(
                        t_2.p(),
                        {
                            add_str(t.p(), c"try { import.defer('".as_ptr(), &raw const target_name);
                            t.live()
                        },
                        c"').then(d => { try { d.val; } catch (e) {} }, e => {}); } catch (e) {}".as_ptr(),
                    );
                    Self::run_script_ignoring_exceptions(this, context, t_2.live());
                }
                DriverActionKind::DynamicImportSourceJS => {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    add_move_str(
                        t_2.p(),
                        {
                            add_str(t.p(), c"try { import.source('".as_ptr(), &raw const target_name);
                            t.live()
                        },
                        c"').then(() => {}, e => {}); } catch (e) {}".as_ptr(),
                    );
                    Self::run_script_ignoring_exceptions(this, context, t_2.live());
                }
                DriverActionKind::ResumeTla => {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(t.p(), c"if (Array.isArray(globalThis.__resumables)) { for (const r of globalThis.__resumables.splice(0)) { try { r(); } catch (e) {} } }".as_ptr(), rt::zeroed!(allocator<i8>));
                    Self::run_script_ignoring_exceptions(this, context, t.live());
                }
                DriverActionKind::DrainMicrotasks => {
                    rt::object!(
                        try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                            WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
                        >::isolate(
                            this as *const WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
                            >
                        ))
                    );
                    Isolate::perform_microtask_checkpoint(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
                    >::isolate(
                        this as *const WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
                        >,
                    ));
                }
                DriverActionKind::CheckStalledTlaAndGC => {
                    if Module::is_source_text_module(Local::<Module>::arrow(&raw const target_mod))
                        && Module::get_status(Local::<Module>::arrow(&raw const target_mod)) as i32
                            >= ModuleStatus::Instantiated as i32
                    {
                        {
                            rt::temp!(t, PairModuleLocalVector);
                            Module::get_stalled_top_level_await_messages(
                                t.p(),
                                Local::<Module>::arrow(&raw const target_mod),
                                WithIsolateScopeMixinVtable::<
                                    WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
                                >::isolate(
                                    this as *const WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
                                    >,
                                ),
                            );
                            [Use::new::<PairModuleLocalVector>(t.live())];
                        }
                    }
                    WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
                    >::invoke_minor_gc(
                        this as *mut WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
                        >,
                        std::ptr::null_mut::<isolate::Isolate>(),
                    );
                    WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
                    >::invoke_major_gc(
                        this as *mut WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
                        >,
                        std::ptr::null_mut::<isolate::Isolate>(),
                    );
                }
            }
            Isolate::cancel_terminate_execution(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
                >,
            ));
            Self::verify_all_modules(this);
        }
        // Final cleanup: disable termination and drain any remaining microtasks.
        (*this).allow_terminate = false;
        Isolate::cancel_terminate_execution(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
            >,
        ));
        {
            rt::object!(
                try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
                    >
                ))
            );
            Isolate::perform_microtask_checkpoint(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
                >,
            ));
        }
        Isolate::cancel_terminate_execution(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
            >,
        ));
        Self::verify_all_modules(this);
        MapModuleStringBasicString::clear(&raw mut (*this).module_map);
    }
}

// FuzzTest domain construction.

#[cfg(feature = "unittests")]
pub unsafe fn any_edge_kind(ret: *mut ElementOfImpl<EdgeKind>) {
    element_of::<EdgeKind>(
        ret,
        initializer_list::<EdgeKind> {
            __begin: &[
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
            ] as *const [EdgeKind; 16] as *const EdgeKind,
            __size: 16,
        },
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn any_edge_spec(ret: *mut AggregateOfImplU8ArbitraryImpl) {
    {
        rt::temp!(t, ArbitraryImpl<u8>);
        rt::temp!(t_2, ElementOfImpl<EdgeKind>);
        arbitrary::<u8>(t.p());
        struct_of_2::<EdgeSpec, ArbitraryImpl<u8>, ElementOfImpl<EdgeKind>, u8, ElementOfImplCorpusType>(
            ret,
            t.live(),
            {
                any_edge_kind(t_2.p());
                t_2.live()
            },
        );
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn any_default_export_kind(ret: *mut ElementOfImpl<DefaultExportKind>) {
    element_of::<DefaultExportKind>(
        ret,
        initializer_list::<DefaultExportKind> {
            __begin: &[
                DefaultExportKind::Function,
                DefaultExportKind::Class,
                DefaultExportKind::AsyncFunction,
                DefaultExportKind::Generator,
                DefaultExportKind::IIFE,
                DefaultExportKind::ConditionalThrowIIFE,
                DefaultExportKind::AliasFn,
                DefaultExportKind::ObjectLiteral,
            ] as *const [DefaultExportKind; 8] as *const DefaultExportKind,
            __size: 8,
        },
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn any_extra_export_flags(ret: *mut InRangeImpl<u8>) {
    in_range::<u8>(
        ret,
        0,
        ExtraExportFlags::ExtraQuotedNames as u8
            | ExtraExportFlags::ExtraHoistedAndClass as u8
            | ExtraExportFlags::ExtraAsyncAndGenerator as u8
            | ExtraExportFlags::ExtraLateLetAndDestructuring as u8
            | ExtraExportFlags::OmitBaseValExports as u8,
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn any_wrapper_kind(ret: *mut ElementOfImpl<WrapperKind>) {
    element_of::<WrapperKind>(
        ret,
        initializer_list::<WrapperKind> {
            __begin: &[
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
            ] as *const [WrapperKind; 14] as *const WrapperKind,
            __size: 14,
        },
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn any_op_kind(ret: *mut ElementOfImpl<OpKind>) {
    element_of::<OpKind>(
        ret,
        initializer_list::<OpKind> {
            __begin: &[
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
            ] as *const [OpKind; 23] as *const OpKind,
            __size: 23,
        },
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn any_stmt_spec(ret: *mut AggregateOfImplWrapperKind) {
    {
        rt::temp!(t, ElementOfImpl<WrapperKind>);
        rt::temp!(t_2, ElementOfImpl<OpKind>);
        rt::temp!(t_3, ElementOfImpl<OpKind>);
        rt::temp!(t_4, ArbitraryImpl<u8>);
        any_wrapper_kind(t.p());
        struct_of_stmt_spec(
            ret,
            t.live(),
            {
                any_op_kind(t_2.p());
                t_2.live()
            },
            {
                any_op_kind(t_3.p());
                t_3.live()
            },
            {
                arbitrary::<u8>(t_4.p());
                t_4.live()
            },
        );
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn any_then_export_spec(ret: *mut AggregateOfImplThenSettleKind) {
    {
        let mut t = rt::room!([ThenSettleKind; 4]);
        rt::temp!(t_4, ElementOfImpl<ThenSettleKind>);
        rt::temp!(t_2, ElementOfImpl<OpKind>);
        rt::temp!(t_3, ArbitraryImpl<u8>);
        element_of::<ThenSettleKind>(
            t_4.p(),
            initializer_list::<ThenSettleKind> {
                __begin: {
                    t = [
                        ThenSettleKind::None,
                        ThenSettleKind::Resolve,
                        ThenSettleKind::Reject,
                        ThenSettleKind::AsyncResolve,
                    ];
                    &raw const t
                } as *const ThenSettleKind,
                __size: 4,
            },
        );
        struct_of_then_export_spec(
            ret,
            t_4.live(),
            {
                any_op_kind(t_2.p());
                t_2.live()
            },
            {
                arbitrary::<u8>(t_3.p());
                t_3.live()
            },
        );
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn any_source_module_spec(ret: *mut AggregateOfImplEdgeSpec) {
    {
        rt::temp!(t, AggregateOfImplU8ArbitraryImpl);
        rt::temp!(t_2, SequenceContainerOfImplEdgeSpec);
        rt::temp!(t_3, SequenceContainerOfImplEdgeSpec);
        rt::temp!(t_4, ElementOfImpl<DefaultExportKind>);
        rt::temp!(t_5, InRangeImpl<u8>);
        rt::temp!(t_6, AggregateOfImplThenSettleKind);
        rt::temp!(t_9, AggregateOfImplWrapperKind);
        rt::temp!(t_8, SequenceContainerOfImplStmtSpec);
        rt::temp!(t_7, SequenceContainerOfImplStmtSpec);
        SequenceContainerOfImplEdgeSpec::construct_copy(
            t_3.p(),
            ContainerOfImplBaseEdgeSpec::with_max_size(
                ContainerOfImplBaseEdgeSpec::with_min_size(
                    {
                        vector_of::<EdgeSpec, AggregateOfImplU8ArbitraryImpl, ListU8TupleAllocator, bool, optional<bool>>(
                            t_2.p(),
                            {
                                any_edge_spec(t.p());
                                t.live()
                            },
                        );
                        t_2.live()
                    } as *mut ContainerOfImplBaseEdgeSpec,
                    0,
                ) as *mut ContainerOfImplBaseEdgeSpec,
                4,
            ),
        );
        struct_of_source_module_spec(
            ret,
            t_3.live(),
            {
                any_default_export_kind(t_4.p());
                t_4.live()
            },
            {
                any_extra_export_flags(t_5.p());
                t_5.live()
            },
            {
                any_then_export_spec(t_6.p());
                t_6.live()
            },
            {
                SequenceContainerOfImplStmtSpec::construct_copy(
                    t_7.p(),
                    ContainerOfImplBaseOpKind::with_max_size(
                        ContainerOfImplBaseOpKind::with_min_size(
                            {
                                vector_of::<
                                    StmtSpec,
                                    AggregateOfImplWrapperKind,
                                    ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType,
                                    bool,
                                    optional<bool>,
                                >(t_8.p(), {
                                    any_stmt_spec(t_9.p());
                                    t_9.live()
                                });
                                t_8.live()
                            } as *mut ContainerOfImplBaseOpKind,
                            1,
                        ) as *mut ContainerOfImplBaseOpKind,
                        4,
                    ),
                );
                t_7.live()
            },
        );
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn any_synthetic_module_kind(ret: *mut ElementOfImpl<SyntheticModuleKind>) {
    element_of::<SyntheticModuleKind>(
        ret,
        initializer_list::<SyntheticModuleKind> {
            __begin: &[
                SyntheticModuleKind::Fulfill,
                SyntheticModuleKind::Throw,
                SyntheticModuleKind::Terminate,
                SyntheticModuleKind::ReentrantDeferAccess,
            ] as *const [SyntheticModuleKind; 4] as *const SyntheticModuleKind,
            __size: 4,
        },
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn any_driver_action_spec(ret: *mut AggregateOfImplDriverActionKind) {
    {
        let mut t = rt::room!([DriverActionKind; 13]);
        rt::temp!(t_3, ElementOfImpl<DriverActionKind>);
        rt::temp!(t_2, ArbitraryImpl<u8>);
        element_of::<DriverActionKind>(
            t_3.p(),
            initializer_list::<DriverActionKind> {
                __begin: {
                    t = [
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
                    &raw const t
                } as *const DriverActionKind,
                __size: 13,
            },
        );
        struct_of_2::<DriverActionSpec, ElementOfImpl<DriverActionKind>, ArbitraryImpl<u8>, ElementOfImplCorpusType, u8>(
            ret,
            t_3.live(),
            {
                arbitrary::<u8>(t_2.p());
                t_2.live()
            },
        );
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn any_module_graph_spec(ret: *mut AggregateOfImplSourceModuleSpec) {
    {
        rt::temp!(t, AggregateOfImplEdgeSpec);
        rt::temp!(t_2, SequenceContainerOfImplSourceModuleSpec);
        rt::temp!(t_3, SequenceContainerOfImplSourceModuleSpec);
        rt::temp!(t_6, ElementOfImpl<SyntheticModuleKind>);
        rt::temp!(t_5, SequenceContainerOfImplSyntheticModuleKind);
        rt::temp!(t_4, SequenceContainerOfImplSyntheticModuleKind);
        rt::temp!(t_9, AggregateOfImplDriverActionKind);
        rt::temp!(t_8, SequenceContainerOfImplDriverActionSpec);
        rt::temp!(t_7, SequenceContainerOfImplDriverActionSpec);
        SequenceContainerOfImplSourceModuleSpec::construct_copy(
            t_3.p(),
            ContainerOfImplBaseU8InRangeImpl::with_max_size(
                ContainerOfImplBaseU8InRangeImpl::with_min_size(
                    {
                        vector_of::<
                            SourceModuleSpec,
                            AggregateOfImplEdgeSpec,
                            ListU8TupleListTupleAllocator,
                            bool,
                            optional<bool>,
                        >(t_2.p(), {
                            any_source_module_spec(t.p());
                            t.live()
                        });
                        t_2.live()
                    } as *mut ContainerOfImplBaseU8InRangeImpl,
                    2,
                ) as *mut ContainerOfImplBaseU8InRangeImpl,
                8,
            ),
        );
        struct_of_module_graph_spec(
            ret,
            t_3.live(),
            {
                SequenceContainerOfImplSyntheticModuleKind::construct_copy(
                    t_4.p(),
                    ContainerOfImplBaseSyntheticModuleKind::with_max_size(
                        ContainerOfImplBaseSyntheticModuleKind::with_min_size(
                            {
                                vector_of_2::<
                                    SyntheticModuleKind,
                                    ElementOfImpl<SyntheticModuleKind>,
                                    ListElementOfImplCorpusTypeAllocator,
                                    bool,
                                    optional<bool>,
                                >(t_5.p(), {
                                    any_synthetic_module_kind(t_6.p());
                                    t_6.live()
                                });
                                t_5.live()
                            } as *mut ContainerOfImplBaseSyntheticModuleKind,
                            0,
                        ) as *mut ContainerOfImplBaseSyntheticModuleKind,
                        2,
                    ),
                );
                t_4.live()
            },
            {
                SequenceContainerOfImplDriverActionSpec::construct_copy(
                    t_7.p(),
                    ContainerOfImplBaseDriverActionSpec::with_max_size(
                        ContainerOfImplBaseDriverActionSpec::with_min_size(
                            {
                                vector_of::<
                                    DriverActionSpec,
                                    AggregateOfImplDriverActionKind,
                                    ListElementOfImplCorpusTypeTupleAllocatorU8,
                                    bool,
                                    optional<bool>,
                                >(t_8.p(), {
                                    any_driver_action_spec(t_9.p());
                                    t_9.live()
                                });
                                t_8.live()
                            } as *mut ContainerOfImplBaseDriverActionSpec,
                            1,
                        ) as *mut ContainerOfImplBaseDriverActionSpec,
                        6,
                    ),
                );
                t_7.live()
            },
        );
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleGraphFuzzTest {
    pub base_fixture: ModuleGraphTest,
    pub base_instantiation_type: PerFuzzTestFixture,
}

pub trait Construct: Sized {
    unsafe fn construct(this: *mut Self);
}

#[cfg(feature = "unittests")]
impl ModuleGraphFuzzTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *((this as *mut u8).add(offset_of!(Self, base_instantiation_type)) as *mut PerFuzzTestFixture) =
            PerFuzzTestFixture::new();
        Self::construct_base(this, MODULE_GRAPH_FUZZ_TEST_VTT.p() as *const *const rt::Table);
    }

    #[inline]
    pub unsafe fn construct_base(this: *mut Self, vtt: *const *const rt::Table) {
        GoogleTestFixtureAdapterVtable::<ModuleGraphTest>::construct_base(
            this as *mut GoogleTestFixtureAdapterVtable<ModuleGraphTest>,
            vtt.add(1),
        );
        *(this as *mut *const rt::Table) = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Self::destroy_base(this, MODULE_GRAPH_FUZZ_TEST_VTT.p() as *const *const rt::Table);
        PerFuzzTestFixture::destroy(
            (this as *mut u8).add(offset_of!(Self, base_instantiation_type)) as *mut PerFuzzTestFixture
        );
    }

    #[inline]
    pub unsafe fn destroy_base(this: *mut Self, vtt: *const *const rt::Table) {
        GoogleTestFixtureAdapterVtable::<ModuleGraphTest>::destroy_base(
            this as *mut GoogleTestFixtureAdapterVtable<ModuleGraphTest>,
            vtt.add(1),
        );
    }
}

#[cfg(feature = "unittests")]
impl Construct for ModuleGraphFuzzTest {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { ModuleGraphFuzzTest::construct(this) }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static MODULE_GRAPH_FUZZ_TEST_VTABLE: rt::Const<(
    rt::VTableOf<ModuleGraphFuzzTestVtable, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(ModuleGraphFuzzTest, base_instantiation_type) as isize],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ModuleGraphFuzzTestVtable {
            destroy: ModuleGraphFuzzTest::destroy,
            delete: |p0| unsafe {
                ModuleGraphFuzzTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapterVtable::<ModuleGraphTest>::set_up(
                    p0 as *mut GoogleTestFixtureAdapterVtable<ModuleGraphTest>,
                )
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapterVtable::<ModuleGraphTest>::tear_down(
                    p0 as *mut GoogleTestFixtureAdapterVtable<ModuleGraphTest>,
                )
            },
            test_body: |p0| unsafe {
                GoogleTestFixtureAdapterVtable::<ModuleGraphTest>::test_body(
                    p0 as *mut GoogleTestFixtureAdapterVtable<ModuleGraphTest>,
                )
            },
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTableOf {
        offsets: [
            -(offset_of!(ModuleGraphFuzzTest, base_instantiation_type) as isize),
            -(offset_of!(ModuleGraphFuzzTest, base_instantiation_type) as isize),
            -(offset_of!(ModuleGraphFuzzTest, base_instantiation_type) as isize),
        ],
        offset_to_top: -(offset_of!(ModuleGraphFuzzTest, base_instantiation_type) as isize),
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                ModuleGraphFuzzTest::destroy(
                    (p0 as *mut u8).sub(offset_of!(ModuleGraphFuzzTest, base_instantiation_type))
                        as *mut ModuleGraphFuzzTest,
                )
            },
            delete: |p0| unsafe {
                ModuleGraphFuzzTest::destroy(
                    (p0 as *mut u8).sub(offset_of!(ModuleGraphFuzzTest, base_instantiation_type))
                        as *mut ModuleGraphFuzzTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(ModuleGraphFuzzTest, base_instantiation_type)) as *mut rt::c_void
                );
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapterVtable::<ModuleGraphTest>::set_up(
                    (p0 as *mut u8).sub(2360) as *mut GoogleTestFixtureAdapterVtable<ModuleGraphTest>
                )
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapterVtable::<ModuleGraphTest>::tear_down(
                    (p0 as *mut u8).sub(2360) as *mut GoogleTestFixtureAdapterVtable<ModuleGraphTest>
                )
            },
        },
    },
));

#[cfg(feature = "unittests")]
static MODULE_GRAPH_FUZZ_TEST_VTT_TABLES: rt::Const<(
    rt::VTableOf<GoogleTestFixtureAdapterVtable_2<ModuleGraphTest>, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [2360],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GoogleTestFixtureAdapterVtable_2::<ModuleGraphTest> {
            destroy: GoogleTestFixtureAdapterVtable::<ModuleGraphTest>::destroy,
            delete: |p0| unsafe {
                GoogleTestFixtureAdapterVtable::<ModuleGraphTest>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: GoogleTestFixtureAdapterVtable::<ModuleGraphTest>::set_up,
            tear_down: GoogleTestFixtureAdapterVtable::<ModuleGraphTest>::tear_down,
            test_body: GoogleTestFixtureAdapterVtable::<ModuleGraphTest>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTableOf {
        offsets: [-2360, -2360, -2360],
        offset_to_top: -2360,
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                GoogleTestFixtureAdapterVtable::<ModuleGraphTest>::destroy(
                    (p0 as *mut u8)
                        .sub(offset_of!(GoogleTestFixtureAdapterVtable<ModuleGraphTest>, base_instantiation_type))
                        as *mut GoogleTestFixtureAdapterVtable<ModuleGraphTest>,
                )
            },
            delete: |p0| unsafe {
                GoogleTestFixtureAdapterVtable::<ModuleGraphTest>::destroy(
                    (p0 as *mut u8)
                        .sub(offset_of!(GoogleTestFixtureAdapterVtable<ModuleGraphTest>, base_instantiation_type))
                        as *mut GoogleTestFixtureAdapterVtable<ModuleGraphTest>,
                );
                rt::operator_delete(
                    (p0 as *mut u8)
                        .sub(offset_of!(GoogleTestFixtureAdapterVtable<ModuleGraphTest>, base_instantiation_type))
                        as *mut rt::c_void,
                );
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapterVtable::<ModuleGraphTest>::set_up(
                    (p0 as *mut u8)
                        .sub(offset_of!(GoogleTestFixtureAdapterVtable<ModuleGraphTest>, base_instantiation_type))
                        as *mut GoogleTestFixtureAdapterVtable<ModuleGraphTest>,
                )
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapterVtable::<ModuleGraphTest>::tear_down(
                    (p0 as *mut u8)
                        .sub(offset_of!(GoogleTestFixtureAdapterVtable<ModuleGraphTest>, base_instantiation_type))
                        as *mut GoogleTestFixtureAdapterVtable<ModuleGraphTest>,
                )
            },
        },
    },
));
#[cfg(feature = "unittests")]
pub static MODULE_GRAPH_FUZZ_TEST_VTT: rt::Const<[*const rt::Table; 4]> = rt::Const::new([
    &raw const MODULE_GRAPH_FUZZ_TEST_VTABLE.0.0.slots as *const rt::Table,
    &raw const MODULE_GRAPH_FUZZ_TEST_VTT_TABLES.0.0.slots as *const rt::Table,
    &raw const MODULE_GRAPH_FUZZ_TEST_VTT_TABLES.0.1.slots as *const rt::Table,
    &raw const MODULE_GRAPH_FUZZ_TEST_VTABLE.0.1.slots as *const rt::Table,
]);

#[cfg(feature = "unittests")]
pub static FUZZTEST_REG_MODULE_GRAPH_FUZZ_TEST_FUZZ_MODULE_GRAPH: rt::Global<RegistrationToken> = rt::Global::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_fuzztest_reg_module_graph_fuzz_test_fuzz_module_graph() {
    _ = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_2, RegistrationModuleGraphSpecDefaultRegistrationBase);
        rt::temp!(t_5, AggregateOfImplSourceModuleSpec);
        rt::temp!(t_6, RegistrationModuleGraphSpecRegistrationWithDomainsBase);
        *RegistrationToken::assign_module_graph_spec(&mut RegistrationToken { _empty: 0 }, {
            RegistrationModuleGraphSpecDefaultRegistrationBase::with_domains_move::<
                AggregateOfImplSourceModuleSpec,
                TupleElementOfImplCorpusTypeListU8,
            >(
                t_6.p(),
                {
                    get_registration_with_fixture::<ModuleGraphFuzzTest, DefaultRegistrationBase_2<ModuleGraphSpec>>(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
                                c"ModuleGraphFuzzTest".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        },
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"FuzzModuleGraph".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../experimental/fuzztests/modules-fuzztest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        1844,
                        rt::MemberFn::new(
                            ModuleGraphTest::fuzz_module_graph
                                as unsafe fn(*mut ModuleGraphTest, *const ModuleGraphSpec),
                        ),
                    );
                    t_2.live()
                },
                {
                    any_module_graph_spec(t_5.p());
                    t_5.live()
                },
            );
            t_6.live()
        })
    };
}
